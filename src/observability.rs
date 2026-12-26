//! Passive upstream rate-limit header capture, client normalization,
//! unified 80%/90% quota alert evaluation, and terminal formatting helpers.
//!
//! Security: never records raw headers outside known rate-limit/window fields,
//! never logs API keys, OAuth tokens, or request/response bodies.

use std::{collections::BTreeMap, sync::Mutex};

use axum::http::HeaderMap;
use serde::{Deserialize, Serialize};

use crate::{
    ledger::UsageLedger,
    registry::Registry,
    share::{days_from_civil, now_unix_ms},
    upstream_quota::UpstreamQuotaResult,
};

/// Normalized user-facing client categories for `--by-client` and telemetry.
pub fn normalize_client(agent: &str, user_agent: Option<&str>) -> &'static str {
    let a = agent.trim().to_ascii_lowercase();
    match a.as_str() {
        "claude" | "claude-code" | "claude code" => return "Claude Code",
        "codex" | "codex-cli" => return "Codex",
        "opencode" | "open-code" => return "OpenCode",
        "gemini" | "gemini-cli" => return "Gemini",
        _ => {}
    }
    if let Some(ua) = user_agent {
        let lower = ua.to_ascii_lowercase();
        if lower.contains("claude") {
            return "Claude Code";
        }
        if lower.contains("codex") {
            return "Codex";
        }
        if lower.contains("opencode") {
            return "OpenCode";
        }
        if lower.contains("gemini") {
            return "Gemini";
        }
    }
    "Generic"
}

/// A single passively-captured upstream rate-limit or subscription window.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RateLimitWindow {
    pub provider: String,
    pub window: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remaining: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub used_percent: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reset_unix_ms: Option<u128>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reset_in_seconds: Option<u64>,
    pub captured_unix_ms: u128,
}

impl RateLimitWindow {
    pub fn with_dynamic_countdown(&self, now_ms: u128) -> Self {
        let mut out = self.clone();
        out.reset_in_seconds = out
            .reset_unix_ms
            .map(|reset| (reset.saturating_sub(now_ms).div_ceil(1_000)) as u64);
        out
    }

    pub fn is_expired(&self, now_ms: u128) -> bool {
        self.reset_unix_ms.is_some_and(|reset| reset <= now_ms)
    }
}

const MAX_TRACKED_PROVIDERS: usize = 64;
const MAX_COOLDOWN_ENTRIES: usize = 256;
/// Upper bound on HTTP 429 `Retry-After` cooldowns (1 hour) so a huge or
/// malformed header cannot permanently blackhole an account.
pub const MAX_COOLDOWN_SECS: u64 = 3_600;
const MAX_COOLDOWN_MS: u64 = MAX_COOLDOWN_SECS * 1_000;

/// Active 429 `Retry-After` cooldown entry for a provider or key slot.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CooldownStatus {
    pub key: String,
    pub provider: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    pub reason: String,
    pub retry_after_seconds: u64,
    pub remaining_seconds: u64,
    pub until_unix_ms: u128,
    pub started_unix_ms: u128,
}

impl CooldownStatus {
    fn with_remaining(&self, now_ms: u128) -> Option<Self> {
        if self.until_unix_ms <= now_ms {
            return None;
        }
        let rem_ms = self.until_unix_ms.saturating_sub(now_ms);
        let mut out = self.clone();
        out.remaining_seconds = (rem_ms.div_ceil(1_000) as u64).max(1);
        Some(out)
    }
}

/// Canonical cooldown key for a provider or multi-key slot.
pub fn cooldown_key(provider: &str, key_slot: Option<(usize, usize)>) -> String {
    match key_slot {
        Some((slot, total)) => format!("{provider}#key{slot}/{total}"),
        None => provider.to_owned(),
    }
}

fn parse_http_month(mon: &str) -> Option<u32> {
    match mon {
        "Jan" => Some(1),
        "Feb" => Some(2),
        "Mar" => Some(3),
        "Apr" => Some(4),
        "May" => Some(5),
        "Jun" => Some(6),
        "Jul" => Some(7),
        "Aug" => Some(8),
        "Sep" => Some(9),
        "Oct" => Some(10),
        "Nov" => Some(11),
        "Dec" => Some(12),
        _ => None,
    }
}

fn parse_hms(s: &str) -> Option<(i64, i64, i64)> {
    let mut parts = s.split(':');
    let hh: i64 = parts.next()?.parse().ok()?;
    let mm: i64 = parts.next()?.parse().ok()?;
    let ss: i64 = parts.next()?.parse().ok()?;
    if parts.next().is_some()
        || !(0..24).contains(&hh)
        || !(0..60).contains(&mm)
        || !(0..=60).contains(&ss)
    {
        return None;
    }
    Some((hh, mm, ss))
}

/// Parses RFC 9110 HTTP-date formats:
/// - IMF-fixdate: `Sun, 06 Nov 1994 08:49:37 GMT`
/// - RFC 850: `Sunday, 06-Nov-94 08:49:37 GMT`
/// - ANSI C `asctime()`: `Sun Nov  6 08:49:37 1994`
pub fn parse_http_date_ms(raw: &str) -> Option<u128> {
    let s = raw.trim();
    if s.is_empty() {
        return None;
    }
    let (year, month, day, hh, mm, ss) = if let Some((_, rest)) = s.split_once(',') {
        let tokens: Vec<&str> = rest.split_whitespace().collect();
        if tokens.len() == 5 && matches!(tokens[4], "GMT" | "UTC") {
            // IMF-fixdate: `06 Nov 1994 08:49:37 GMT`
            let day: u32 = tokens[0].parse().ok()?;
            let month = parse_http_month(tokens[1])?;
            let year: i64 = tokens[2].parse().ok()?;
            let (hh, mm, ss) = parse_hms(tokens[3])?;
            (year, month, day, hh, mm, ss)
        } else if tokens.len() == 3 && matches!(tokens[2], "GMT" | "UTC") {
            // RFC 850: `06-Nov-94 08:49:37 GMT`
            let mut dp = tokens[0].split('-');
            let day: u32 = dp.next()?.parse().ok()?;
            let month = parse_http_month(dp.next()?)?;
            let yy: i64 = dp.next()?.parse().ok()?;
            if dp.next().is_some() || !(0..=99).contains(&yy) {
                return None;
            }
            let year = if yy >= 70 { 1900 + yy } else { 2000 + yy };
            let (hh, mm, ss) = parse_hms(tokens[1])?;
            (year, month, day, hh, mm, ss)
        } else {
            return None;
        }
    } else {
        // ANSI C asctime: `Sun Nov  6 08:49:37 1994`
        let tokens: Vec<&str> = s.split_whitespace().collect();
        if tokens.len() != 5 {
            return None;
        }
        let month = parse_http_month(tokens[1])?;
        let day: u32 = tokens[2].parse().ok()?;
        let (hh, mm, ss) = parse_hms(tokens[3])?;
        let year: i64 = tokens[4].parse().ok()?;
        (year, month, day, hh, mm, ss)
    };
    if !(1..=31).contains(&day) || year < 1970 {
        return None;
    }
    let days = days_from_civil(year, month, day);
    let secs = days.checked_mul(86_400)? + hh * 3600 + mm * 60 + ss;
    if secs < 0 {
        return None;
    }
    Some((secs as u128) * 1_000)
}

/// Parses an HTTP `Retry-After` header value (delay-seconds or HTTP-date) into a
/// bounded cooldown duration in milliseconds (`1..=max_ms`). Returns `None` when
/// missing, malformed, zero, or already in the past.
pub fn parse_retry_after_ms(raw: &str, now_ms: u128, max_ms: u64) -> Option<u64> {
    let s = raw.trim();
    if s.is_empty() || max_ms == 0 {
        return None;
    }
    if let Ok(secs) = s.parse::<u64>() {
        if secs == 0 {
            return None;
        }
        return Some(secs.saturating_mul(1_000).min(max_ms));
    }
    if !s.starts_with('-')
        && let Ok(secs) = s.parse::<f64>()
        && secs.is_finite()
        && secs > 0.0
    {
        let ms = (secs * 1_000.0).ceil();
        let clamped = if ms >= max_ms as f64 {
            max_ms
        } else {
            (ms as u64).max(1)
        };
        return Some(clamped);
    }
    let target_ms = parse_http_date_ms(s).or_else(|| parse_rfc3339_utc_ms(s))?;
    if target_ms <= now_ms {
        return None;
    }
    let diff = target_ms.saturating_sub(now_ms).min(u128::from(max_ms)) as u64;
    Some(diff.max(1))
}

/// In-memory per-account HTTP 429 `Retry-After` cooldown tracker.
#[derive(Default)]
pub struct CooldownStore {
    entries: Mutex<BTreeMap<String, CooldownStatus>>,
}

impl CooldownStore {
    pub fn record_429(
        &self,
        key: &str,
        provider: &str,
        account: Option<&str>,
        group: Option<&str>,
        headers: &HeaderMap,
    ) -> Option<CooldownStatus> {
        self.record_429_at(key, provider, account, group, headers, now_unix_ms())
    }

    pub fn record_429_at(
        &self,
        key: &str,
        provider: &str,
        account: Option<&str>,
        group: Option<&str>,
        headers: &HeaderMap,
        now_ms: u128,
    ) -> Option<CooldownStatus> {
        let raw = header_str(headers, &["retry-after"])?;
        let dur_ms = parse_retry_after_ms(raw, now_ms, MAX_COOLDOWN_MS)?;
        let until_unix_ms = now_ms.saturating_add(u128::from(dur_ms));
        let retry_after_seconds = dur_ms.div_ceil(1_000).max(1);
        let entry = CooldownStatus {
            key: key.to_owned(),
            provider: provider.to_owned(),
            account: account.map(str::to_owned),
            group: group.map(str::to_owned),
            reason: "http_429".to_owned(),
            retry_after_seconds,
            remaining_seconds: retry_after_seconds,
            until_unix_ms,
            started_unix_ms: now_ms,
        };
        let mut map = self.entries.lock().expect("cooldown store poisoned");
        map.retain(|_, v| v.until_unix_ms > now_ms);
        if map.len() >= MAX_COOLDOWN_ENTRIES
            && !map.contains_key(key)
            && let Some(soonest) = map
                .iter()
                .min_by_key(|(_, v)| v.until_unix_ms)
                .map(|(k, _)| k.clone())
        {
            map.remove(&soonest);
        }
        map.insert(key.to_owned(), entry.clone());
        Some(entry)
    }

    pub fn remaining_ms(&self, key: &str) -> Option<u64> {
        self.remaining_ms_at(key, now_unix_ms())
    }

    pub fn remaining_ms_at(&self, key: &str, now_ms: u128) -> Option<u64> {
        let mut map = self.entries.lock().expect("cooldown store poisoned");
        let until = map.get(key)?.until_unix_ms;
        if until <= now_ms {
            map.remove(key);
            return None;
        }
        Some(until.saturating_sub(now_ms).min(u128::from(u64::MAX)) as u64)
    }

    pub fn snapshot(&self) -> Vec<CooldownStatus> {
        self.snapshot_at(now_unix_ms())
    }

    pub fn snapshot_at(&self, now_ms: u128) -> Vec<CooldownStatus> {
        let mut map = self.entries.lock().expect("cooldown store poisoned");
        map.retain(|_, v| v.until_unix_ms > now_ms);
        map.values()
            .filter_map(|v| v.with_remaining(now_ms))
            .collect()
    }
}

#[derive(Default)]
pub struct RateLimitStore {
    windows: Mutex<BTreeMap<(String, String), RateLimitWindow>>,
}

impl RateLimitStore {
    pub fn observe_headers(&self, provider: &str, headers: &HeaderMap) {
        let now = now_unix_ms();
        let parsed = parse_rate_limit_headers(provider, headers, now);
        if parsed.is_empty() {
            return;
        }
        let mut map = self.windows.lock().expect("rate limit store poisoned");
        for win in parsed {
            if map.len() >= MAX_TRACKED_PROVIDERS * 8
                && !map.contains_key(&(win.provider.clone(), win.window.clone()))
            {
                // Drop oldest captured window to keep memory strictly bounded.
                if let Some(oldest_key) = map
                    .iter()
                    .min_by_key(|(_, w)| w.captured_unix_ms)
                    .map(|(k, _)| k.clone())
                {
                    map.remove(&oldest_key);
                }
            }
            map.insert((win.provider.clone(), win.window.clone()), win);
        }
    }

    pub fn snapshot(&self) -> Vec<RateLimitWindow> {
        self.snapshot_at(now_unix_ms())
    }

    fn snapshot_at(&self, now: u128) -> Vec<RateLimitWindow> {
        let mut map = self.windows.lock().expect("rate limit store poisoned");
        map.retain(|_, w| !w.is_expired(now));
        map.values()
            .map(|w| w.with_dynamic_countdown(now))
            .collect()
    }
}

fn header_str<'a>(headers: &'a HeaderMap, names: &[&str]) -> Option<&'a str> {
    names.iter().find_map(|name| {
        headers
            .get(*name)
            .and_then(|v| v.to_str().ok())
            .map(str::trim)
            .filter(|s| !s.is_empty())
    })
}

fn header_f64(headers: &HeaderMap, names: &[&str]) -> Option<f64> {
    header_str(headers, names)
        .and_then(|s| s.trim_end_matches('%').trim().parse::<f64>().ok())
        .filter(|v| v.is_finite())
}

/// Parses RFC 3339 (`YYYY-MM-DDTHH:MM:SSZ`), unix epoch seconds/millis, or duration
/// strings (`1m30s`, `450ms`, `2h5m`, `60s`, `60`) into a UNIX millisecond timestamp.
pub fn parse_reset_timestamp_ms(raw: &str, now_ms: u128) -> Option<u128> {
    let s = raw.trim();
    if s.is_empty() {
        return None;
    }
    if let Some(ts) = parse_rfc3339_utc_ms(s) {
        return Some(ts);
    }
    if let Ok(num) = s.parse::<f64>()
        && num.is_finite()
        && num >= 0.0
    {
        if num >= 1_000_000_000_000.0 {
            return Some(num as u128);
        }
        if num >= 1_000_000_000.0 {
            return Some((num * 1000.0) as u128);
        }
        return Some(now_ms.saturating_add((num * 1000.0).round() as u128));
    }
    parse_duration_ms(s).map(|dur| now_ms.saturating_add(dur))
}

fn parse_rfc3339_utc_ms(s: &str) -> Option<u128> {
    // Supports `YYYY-MM-DDTHH:MM:SSZ`, `YYYY-MM-DDTHH:MM:SS.sssZ`, and `+00:00`.
    let trimmed = s
        .strip_suffix('Z')
        .or_else(|| s.strip_suffix('z'))
        .or_else(|| s.strip_suffix("+00:00"))?;
    let (date, time_full) = trimmed
        .split_once('T')
        .or_else(|| trimmed.split_once('t'))?;
    let mut dp = date.split('-');
    let year: i64 = dp.next()?.parse().ok()?;
    let month: u32 = dp.next()?.parse().ok()?;
    let day: u32 = dp.next()?.parse().ok()?;
    if dp.next().is_some() || !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    let (time_hms, frac_ms) = match time_full.split_once('.') {
        Some((hms, frac)) => {
            let ms_str: String = frac.chars().take(3).collect();
            let padded = format!("{ms_str:0<3}");
            (hms, padded.parse::<u128>().ok().unwrap_or(0))
        }
        None => (time_full, 0),
    };
    let mut tp = time_hms.split(':');
    let hh: i64 = tp.next()?.parse().ok()?;
    let mm: i64 = tp.next()?.parse().ok()?;
    let ss: i64 = tp.next()?.parse().ok()?;
    if tp.next().is_some()
        || !(0..24).contains(&hh)
        || !(0..60).contains(&mm)
        || !(0..=60).contains(&ss)
    {
        return None;
    }
    let days = days_from_civil(year, month, day);
    let secs = days.checked_mul(86_400)? + hh * 3600 + mm * 60 + ss;
    if secs < 0 {
        return None;
    }
    Some((secs as u128) * 1_000 + frac_ms)
}

fn parse_duration_ms(s: &str) -> Option<u128> {
    let bytes = s.as_bytes();
    let mut i = 0;
    let mut total_ms: f64 = 0.0;
    let mut matched_any = false;
    while i < bytes.len() {
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }
        let num_start = i;
        while i < bytes.len() && (bytes[i].is_ascii_digit() || bytes[i] == b'.') {
            i += 1;
        }
        if i == num_start {
            return None;
        }
        let val: f64 = s[num_start..i].parse().ok()?;
        let unit_start = i;
        while i < bytes.len() && bytes[i].is_ascii_alphabetic() {
            i += 1;
        }
        let unit = &s[unit_start..i];
        let mult_ms = match unit {
            "ms" => 1.0,
            "s" => 1_000.0,
            "m" => 60_000.0,
            "h" => 3_600_000.0,
            "d" => 86_400_000.0,
            _ => return None,
        };
        total_ms += val * mult_ms;
        matched_any = true;
    }
    matched_any.then_some(total_ms.round() as u128)
}

fn compute_used_percent(limit: Option<f64>, remaining: Option<f64>) -> Option<f64> {
    match (limit, remaining) {
        (Some(l), Some(r)) if l > 0.0 => {
            let pct = (((l - r).max(0.0) / l) * 100.0).clamp(0.0, 100.0);
            Some((pct * 10.0).round() / 10.0)
        }
        _ => None,
    }
}

/// Passively parses well-known upstream rate-limit and subscription headers.
pub fn parse_rate_limit_headers(
    provider: &str,
    headers: &HeaderMap,
    now_ms: u128,
) -> Vec<RateLimitWindow> {
    let mut out = Vec::new();
    let mut push_pair =
        |window: &str, unit: &str, limit_hdrs: &[&str], rem_hdrs: &[&str], reset_hdrs: &[&str]| {
            let limit = header_f64(headers, limit_hdrs);
            let remaining = header_f64(headers, rem_hdrs);
            let reset_unix_ms =
                header_str(headers, reset_hdrs).and_then(|v| parse_reset_timestamp_ms(v, now_ms));
            if limit.is_some() || remaining.is_some() {
                let used_percent = compute_used_percent(limit, remaining);
                let reset_in_seconds =
                    reset_unix_ms.map(|r| (r.saturating_sub(now_ms) / 1_000) as u64);
                out.push(RateLimitWindow {
                    provider: provider.to_owned(),
                    window: window.to_owned(),
                    limit,
                    remaining,
                    used_percent,
                    unit: Some(unit.to_owned()),
                    reset_unix_ms,
                    reset_in_seconds,
                    captured_unix_ms: now_ms,
                });
            }
        };

    // Anthropic + OpenAI / Generic requests & tokens windows
    push_pair(
        "requests",
        "requests",
        &[
            "anthropic-ratelimit-requests-limit",
            "x-ratelimit-limit-requests",
            "x-ratelimit-requests-limit",
        ],
        &[
            "anthropic-ratelimit-requests-remaining",
            "x-ratelimit-remaining-requests",
            "x-ratelimit-requests-remaining",
        ],
        &[
            "anthropic-ratelimit-requests-reset",
            "x-ratelimit-reset-requests",
            "x-ratelimit-requests-reset",
            "retry-after",
        ],
    );
    push_pair(
        "tokens",
        "tokens",
        &[
            "anthropic-ratelimit-tokens-limit",
            "x-ratelimit-limit-tokens",
            "x-ratelimit-tokens-limit",
        ],
        &[
            "anthropic-ratelimit-tokens-remaining",
            "x-ratelimit-remaining-tokens",
            "x-ratelimit-tokens-remaining",
        ],
        &[
            "anthropic-ratelimit-tokens-reset",
            "x-ratelimit-reset-tokens",
            "x-ratelimit-tokens-reset",
            "retry-after",
        ],
    );
    push_pair(
        "input_tokens",
        "tokens",
        &["anthropic-ratelimit-input-tokens-limit"],
        &["anthropic-ratelimit-input-tokens-remaining"],
        &["anthropic-ratelimit-input-tokens-reset"],
    );
    push_pair(
        "output_tokens",
        "tokens",
        &["anthropic-ratelimit-output-tokens-limit"],
        &["anthropic-ratelimit-output-tokens-remaining"],
        &["anthropic-ratelimit-output-tokens-reset"],
    );

    // Anthropic unified subscription windows (5h / 7d utilization 0.0..=1.0 or 0..=100)
    for (window, util_hdr, reset_hdr) in [
        (
            "unified_5h",
            "anthropic-ratelimit-unified-5h-utilization",
            "anthropic-ratelimit-unified-5h-reset",
        ),
        (
            "unified_7d",
            "anthropic-ratelimit-unified-7d-utilization",
            "anthropic-ratelimit-unified-7d-reset",
        ),
    ] {
        if let Some(raw_util) = header_f64(headers, &[util_hdr]) {
            let pct = if raw_util <= 1.0 {
                raw_util * 100.0
            } else {
                raw_util
            }
            .clamp(0.0, 100.0);
            let pct = (pct * 10.0).round() / 10.0;
            let reset_unix_ms =
                header_str(headers, &[reset_hdr]).and_then(|v| parse_reset_timestamp_ms(v, now_ms));
            out.push(RateLimitWindow {
                provider: provider.to_owned(),
                window: window.to_owned(),
                limit: Some(100.0),
                remaining: Some(((100.0 - pct) * 10.0).round() / 10.0),
                used_percent: Some(pct),
                unit: Some("%".to_owned()),
                reset_unix_ms,
                reset_in_seconds: reset_unix_ms.map(|r| (r.saturating_sub(now_ms) / 1_000) as u64),
                captured_unix_ms: now_ms,
            });
        }
    }

    // Codex / ChatGPT subscription headers (x-codex-primary-*, x-codex-secondary-*)
    for (window, pct_hdr, reset_hdrs) in [
        (
            "codex_primary",
            "x-codex-primary-used-percent",
            &[
                "x-codex-primary-reset-at",
                "x-codex-primary-reset-after-seconds",
                "x-codex-primary-reset",
            ][..],
        ),
        (
            "codex_secondary",
            "x-codex-secondary-used-percent",
            &[
                "x-codex-secondary-reset-at",
                "x-codex-secondary-reset-after-seconds",
                "x-codex-secondary-reset",
            ][..],
        ),
    ] {
        if let Some(raw_pct) = header_f64(headers, &[pct_hdr]) {
            let pct = ((raw_pct.clamp(0.0, 100.0)) * 10.0).round() / 10.0;
            let reset_unix_ms =
                header_str(headers, reset_hdrs).and_then(|v| parse_reset_timestamp_ms(v, now_ms));
            out.push(RateLimitWindow {
                provider: provider.to_owned(),
                window: window.to_owned(),
                limit: Some(100.0),
                remaining: Some(((100.0 - pct) * 10.0).round() / 10.0),
                used_percent: Some(pct),
                unit: Some("%".to_owned()),
                reset_unix_ms,
                reset_in_seconds: reset_unix_ms.map(|r| (r.saturating_sub(now_ms) / 1_000) as u64),
                captured_unix_ms: now_ms,
            });
        }
    }

    out
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AlertSeverity {
    Critical,
    Warning,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct QuotaAlert {
    pub severity: AlertSeverity,
    pub threshold_percent: u8,
    pub source: String,
    pub provider: String,
    pub scope: String,
    pub used_percent: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub used: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remaining: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reset_unix_ms: Option<u128>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reset_in_seconds: Option<u64>,
    pub message: String,
}

fn classify_threshold(used_percent: f64) -> Option<(AlertSeverity, u8)> {
    if used_percent >= 90.0 {
        Some((AlertSeverity::Critical, 90))
    } else if used_percent >= 80.0 {
        Some((AlertSeverity::Warning, 80))
    } else {
        None
    }
}

/// Evaluates unified 80% warning / 90% critical alerts across:
/// - Upstream `quotaGroups`
/// - Passively captured upstream rate-limit / subscription windows
/// - Local per-provider `quota_limit` (`daily`/`weekly`/`monthly`)
/// - Local per-caller `daily_tokens` and `monthly_usd` budgets
pub fn evaluate_alerts(
    reg: &Registry,
    ledger: Option<&UsageLedger>,
    upstream_quotas: &[UpstreamQuotaResult],
    rate_limits: &[RateLimitWindow],
    now_ms: u128,
) -> Vec<QuotaAlert> {
    let mut alerts = Vec::new();

    // 1. Upstream quotaGroups
    for q in upstream_quotas {
        if !q.ok {
            continue;
        }
        let Some(pct) = q.used_percent else { continue };
        let Some((severity, threshold_percent)) = classify_threshold(pct) else {
            continue;
        };
        let rem_str = crate::upstream_quota::format_amount(q.remaining, q.unit.as_deref());
        let label = if severity == AlertSeverity::Critical {
            "CRITICAL"
        } else {
            "WARN"
        };
        alerts.push(QuotaAlert {
            severity,
            threshold_percent,
            source: "upstream_quota".to_owned(),
            provider: q.provider.clone(),
            scope: q.group.clone(),
            used_percent: pct,
            used: q.used,
            limit: q.limit,
            remaining: q.remaining,
            unit: q.unit.clone(),
            reset_unix_ms: None,
            reset_in_seconds: None,
            message: format!(
                "[{label}] {}/{} quota at {pct:.1}% ({rem_str} left)",
                q.provider, q.group
            ),
        });
    }

    // 2. Passively captured rate-limit / subscription windows (skip already-reset windows)
    for w in rate_limits {
        if w.is_expired(now_ms) {
            continue;
        }
        let Some(pct) = w.used_percent else { continue };
        let Some((severity, threshold_percent)) = classify_threshold(pct) else {
            continue;
        };
        let reset_in = w
            .reset_unix_ms
            .map(|r| r.saturating_sub(now_ms).div_ceil(1_000) as u64);
        let reset_suffix = reset_in
            .map(|s| format!(", resets in {}", format_countdown(s)))
            .unwrap_or_default();
        let label = if severity == AlertSeverity::Critical {
            "CRITICAL"
        } else {
            "WARN"
        };
        let used = match (w.limit, w.remaining) {
            (Some(l), Some(r)) => Some((l - r).max(0.0)),
            _ => None,
        };
        alerts.push(QuotaAlert {
            severity,
            threshold_percent,
            source: "rate_limit".to_owned(),
            provider: w.provider.clone(),
            scope: w.window.clone(),
            used_percent: pct,
            used,
            limit: w.limit,
            remaining: w.remaining,
            unit: w.unit.clone(),
            reset_unix_ms: w.reset_unix_ms,
            reset_in_seconds: reset_in,
            message: format!(
                "[{label}] {} {} window at {pct:.1}%{reset_suffix}",
                w.provider, w.window
            ),
        });
    }

    // 3. Local provider quota_limit + caller budgets (when ledger available)
    if let Some(ledger) = ledger {
        for p in reg.providers.values().filter(|p| p.enabled) {
            if let (Some(limit), Some(reset)) = (p.quota_limit, p.quota_reset)
                && limit > 0
            {
                let (win_start, win_end) = reset.window(now_ms);
                let used = ledger.provider_window_usage(&p.name, win_start);
                let pct = (((used as f64 / limit as f64) * 100.0) * 10.0).round() / 10.0;
                if let Some((severity, threshold_percent)) = classify_threshold(pct) {
                    let rem = limit.saturating_sub(used);
                    let reset_in = (win_end.saturating_sub(now_ms) / 1_000) as u64;
                    let label = if severity == AlertSeverity::Critical {
                        "CRITICAL"
                    } else {
                        "WARN"
                    };
                    alerts.push(QuotaAlert {
                        severity,
                        threshold_percent,
                        source: "provider_quota".to_owned(),
                        provider: p.name.clone(),
                        scope: format!("{}_tokens", reset.as_str()),
                        used_percent: pct,
                        used: Some(used as f64),
                        limit: Some(limit as f64),
                        remaining: Some(rem as f64),
                        unit: Some("tokens".to_owned()),
                        reset_unix_ms: Some(win_end),
                        reset_in_seconds: Some(reset_in),
                        message: format!(
                            "[{label}] {} {} budget at {pct:.1}% ({} left, resets in {})",
                            p.name,
                            reset.as_str(),
                            format_tokens_short(rem),
                            format_countdown(reset_in)
                        ),
                    });
                }
            }
        }

        let (day_start, day_end) = crate::share::utc_day_window(now_ms);
        let (month_start, month_end) = crate::share::utc_month_window(now_ms);
        for caller in reg.caller_keys.values() {
            if let Some(daily_limit) = caller.daily_tokens
                && daily_limit > 0
            {
                let (used_tok, _) = ledger.caller_window_usage(&caller.name, day_start);
                let pct = (((used_tok as f64 / daily_limit as f64) * 100.0) * 10.0).round() / 10.0;
                if let Some((severity, threshold_percent)) = classify_threshold(pct) {
                    let rem = daily_limit.saturating_sub(used_tok);
                    let reset_in = (day_end.saturating_sub(now_ms) / 1_000) as u64;
                    let label = if severity == AlertSeverity::Critical {
                        "CRITICAL"
                    } else {
                        "WARN"
                    };
                    alerts.push(QuotaAlert {
                        severity,
                        threshold_percent,
                        source: "caller_daily_tokens".to_owned(),
                        provider: format!("caller:{}", caller.name),
                        scope: "daily_tokens".to_owned(),
                        used_percent: pct,
                        used: Some(used_tok as f64),
                        limit: Some(daily_limit as f64),
                        remaining: Some(rem as f64),
                        unit: Some("tokens".to_owned()),
                        reset_unix_ms: Some(day_end),
                        reset_in_seconds: Some(reset_in),
                        message: format!(
                            "[{label}] caller '{}' daily tokens at {pct:.1}% ({} left, resets in {})",
                            caller.name,
                            format_tokens_short(rem),
                            format_countdown(reset_in)
                        ),
                    });
                }
            }
            if let Some(monthly_limit) = caller.monthly_usd
                && monthly_limit > 0.0
            {
                let (_, used_usd) = ledger.caller_window_usage(&caller.name, month_start);
                let pct = (((used_usd / monthly_limit) * 100.0) * 10.0).round() / 10.0;
                if let Some((severity, threshold_percent)) = classify_threshold(pct) {
                    let rem = (monthly_limit - used_usd).max(0.0);
                    let reset_in = (month_end.saturating_sub(now_ms) / 1_000) as u64;
                    let label = if severity == AlertSeverity::Critical {
                        "CRITICAL"
                    } else {
                        "WARN"
                    };
                    alerts.push(QuotaAlert {
                        severity,
                        threshold_percent,
                        source: "caller_monthly_usd".to_owned(),
                        provider: format!("caller:{}", caller.name),
                        scope: "monthly_usd".to_owned(),
                        used_percent: pct,
                        used: Some((used_usd * 10_000.0).round() / 10_000.0),
                        limit: Some(monthly_limit),
                        remaining: Some((rem * 10_000.0).round() / 10_000.0),
                        unit: Some("USD".to_owned()),
                        reset_unix_ms: Some(month_end),
                        reset_in_seconds: Some(reset_in),
                        message: format!(
                            "[{label}] caller '{}' monthly USD at {pct:.1}% (${rem:.2} left, resets in {})",
                            caller.name,
                            format_countdown(reset_in)
                        ),
                    });
                }
            }
        }
    }

    alerts.sort_by(|a, b| {
        a.severity
            .cmp(&b.severity)
            .then_with(|| b.used_percent.total_cmp(&a.used_percent))
            .then_with(|| a.provider.cmp(&b.provider))
    });
    alerts
}

/// Formats seconds as compact countdown (`4d 2h`, `2h 15m`, `4m 12s`, `38s`).
pub fn format_countdown(secs: u64) -> String {
    if secs >= 86_400 {
        let d = secs / 86_400;
        let h = (secs % 86_400) / 3_600;
        format!("{d}d {h}h")
    } else if secs >= 3_600 {
        let h = secs / 3_600;
        let m = (secs % 3_600) / 60;
        format!("{h}h {m}m")
    } else if secs >= 60 {
        let m = secs / 60;
        let s = secs % 60;
        format!("{m}m {s}s")
    } else {
        format!("{secs}s")
    }
}

/// Formats token counts compactly (`1.25M`, `42.5k`, `850`).
pub fn format_tokens_short(n: u64) -> String {
    if n >= 1_000_000 {
        format!("{:.2}M", n as f64 / 1_000_000.0)
    } else if n >= 1_000 {
        format!("{:.1}k", n as f64 / 1_000.0)
    } else {
        n.to_string()
    }
}

/// Builds an ASCII progress bar `[████████░░]` of width `width`.
pub fn ascii_bar(pct: f64, width: usize) -> String {
    let clamped = pct.clamp(0.0, 100.0);
    let filled = ((clamped / 100.0) * width as f64).round() as usize;
    let filled = filled.min(width);
    let mut s = String::with_capacity(width + 2);
    s.push('[');
    for _ in 0..filled {
        s.push('#');
    }
    for _ in filled..width {
        s.push('-');
    }
    s.push(']');
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::HeaderValue;

    #[test]
    fn parses_anthropic_openai_and_codex_rate_limit_headers() {
        let now = 1_798_200_000_000u128; // fixed timestamp
        let mut h = HeaderMap::new();
        h.insert(
            "anthropic-ratelimit-requests-limit",
            HeaderValue::from_static("100"),
        );
        h.insert(
            "anthropic-ratelimit-requests-remaining",
            HeaderValue::from_static("15"),
        );
        h.insert(
            "anthropic-ratelimit-requests-reset",
            HeaderValue::from_static("2026-12-25T12:10:00Z"),
        );
        h.insert(
            "anthropic-ratelimit-tokens-limit",
            HeaderValue::from_static("100000"),
        );
        h.insert(
            "anthropic-ratelimit-tokens-remaining",
            HeaderValue::from_static("8000"),
        );
        h.insert(
            "anthropic-ratelimit-tokens-reset",
            HeaderValue::from_static("45s"),
        );
        h.insert(
            "x-codex-primary-used-percent",
            HeaderValue::from_static("84.5"),
        );
        h.insert(
            "x-codex-primary-reset-after-seconds",
            HeaderValue::from_static("300"),
        );
        h.insert(
            "x-codex-secondary-used-percent",
            HeaderValue::from_static("92"),
        );
        h.insert(
            "x-codex-secondary-reset-after-seconds",
            HeaderValue::from_static("3600"),
        );
        h.insert(
            "anthropic-ratelimit-unified-5h-utilization",
            HeaderValue::from_static("0.88"),
        );
        h.insert(
            "anthropic-ratelimit-unified-5h-reset",
            HeaderValue::from_static("1m30s"),
        );

        let wins = parse_rate_limit_headers("anthropic", &h, now);
        let by_name: BTreeMap<_, _> = wins.into_iter().map(|w| (w.window.clone(), w)).collect();

        assert_eq!(by_name["requests"].used_percent, Some(85.0));
        assert_eq!(by_name["tokens"].used_percent, Some(92.0));
        assert_eq!(by_name["tokens"].reset_in_seconds, Some(45));
        assert_eq!(by_name["codex_primary"].used_percent, Some(84.5));
        assert_eq!(by_name["codex_primary"].reset_in_seconds, Some(300));
        assert_eq!(by_name["codex_secondary"].used_percent, Some(92.0));
        assert_eq!(by_name["unified_5h"].used_percent, Some(88.0));
        assert_eq!(by_name["unified_5h"].reset_in_seconds, Some(90));
    }

    #[test]
    fn evaluates_80_and_90_percent_alerts_in_severity_order() {
        let now = 1_798_200_000_000u128;
        let reg = Registry::default();
        let uq = vec![
            UpstreamQuotaResult {
                provider: "prov-a".into(),
                group: "DailyUSD".into(),
                url: "https://example.invalid/q".into(),
                ok: true,
                used: Some(85.0),
                limit: Some(100.0),
                remaining: Some(15.0),
                used_percent: Some(85.0),
                unit: Some("USD".into()),
                error: None,
            },
            UpstreamQuotaResult {
                provider: "prov-b".into(),
                group: "MonthlyUSD".into(),
                url: "https://example.invalid/q".into(),
                ok: true,
                used: Some(50.0),
                limit: Some(100.0),
                remaining: Some(50.0),
                used_percent: Some(50.0),
                unit: Some("USD".into()),
                error: None,
            },
        ];
        let rl = vec![
            RateLimitWindow {
                provider: "codex-oauth".into(),
                window: "codex_primary".into(),
                limit: Some(100.0),
                remaining: Some(8.0),
                used_percent: Some(92.0),
                unit: Some("%".into()),
                reset_unix_ms: Some(now + 120_000),
                reset_in_seconds: Some(120),
                captured_unix_ms: now,
            },
            // Expired window must not trigger alert.
            RateLimitWindow {
                provider: "old".into(),
                window: "tokens".into(),
                limit: Some(100.0),
                remaining: Some(1.0),
                used_percent: Some(99.0),
                unit: Some("tokens".into()),
                reset_unix_ms: Some(now - 5_000),
                reset_in_seconds: Some(0),
                captured_unix_ms: now - 60_000,
            },
        ];

        let alerts = evaluate_alerts(&reg, None, &uq, &rl, now);
        assert_eq!(alerts.len(), 2);
        assert_eq!(alerts[0].severity, AlertSeverity::Critical);
        assert_eq!(alerts[0].threshold_percent, 90);
        assert_eq!(alerts[0].provider, "codex-oauth");
        assert_eq!(alerts[1].severity, AlertSeverity::Warning);
        assert_eq!(alerts[1].threshold_percent, 80);
        assert_eq!(alerts[1].provider, "prov-a");
    }

    #[test]
    fn normalizes_clients_cleanly() {
        assert_eq!(normalize_client("claude", None), "Claude Code");
        assert_eq!(normalize_client("codex", None), "Codex");
        assert_eq!(normalize_client("opencode", None), "OpenCode");
        assert_eq!(normalize_client("gemini", None), "Gemini");
        assert_eq!(
            normalize_client("unknown", Some("claude-code/1.0")),
            "Claude Code"
        );
        assert_eq!(normalize_client("unknown", Some("curl/8.7.1")), "Generic");
    }

    #[test]
    fn parses_retry_after_seconds_http_dates_and_enforces_cap() {
        // 2026-12-25T12:00:00Z in unix ms
        let now = parse_rfc3339_utc_ms("2026-12-25T12:00:00Z").unwrap();
        assert_eq!(
            parse_retry_after_ms("60", now, MAX_COOLDOWN_MS),
            Some(60_000)
        );
        assert_eq!(parse_retry_after_ms("0", now, MAX_COOLDOWN_MS), None);
        assert_eq!(parse_retry_after_ms("-10", now, MAX_COOLDOWN_MS), None);
        assert_eq!(
            parse_retry_after_ms("999999", now, MAX_COOLDOWN_MS),
            Some(MAX_COOLDOWN_MS)
        );
        // IMF-fixdate 90s in the future
        assert_eq!(
            parse_retry_after_ms("Fri, 25 Dec 2026 12:01:30 GMT", now, MAX_COOLDOWN_MS),
            Some(90_000)
        );
        // RFC 850 45s in the future
        assert_eq!(
            parse_retry_after_ms("Friday, 25-Dec-26 12:00:45 GMT", now, MAX_COOLDOWN_MS),
            Some(45_000)
        );
        // ANSI C asctime 30s in the future
        assert_eq!(
            parse_retry_after_ms("Fri Dec 25 12:00:30 2026", now, MAX_COOLDOWN_MS),
            Some(30_000)
        );
        // Past HTTP-date -> None
        assert_eq!(
            parse_retry_after_ms("Fri, 25 Dec 2026 11:59:00 GMT", now, MAX_COOLDOWN_MS),
            None
        );
        // Far-future HTTP-date -> capped at MAX_COOLDOWN_MS
        assert_eq!(
            parse_retry_after_ms("Sat, 26 Dec 2026 12:00:00 GMT", now, MAX_COOLDOWN_MS),
            Some(MAX_COOLDOWN_MS)
        );
    }

    #[test]
    fn rate_limit_windows_expire_without_new_headers() {
        let store = RateLimitStore::default();
        let mut h = HeaderMap::new();
        h.insert("x-ratelimit-reset-requests", "2s".parse().unwrap());
        h.insert("x-ratelimit-remaining-requests", "0".parse().unwrap());
        h.insert("x-ratelimit-limit-requests", "10".parse().unwrap());
        store.observe_headers("mock", &h);
        let reset = store.snapshot()[0].reset_unix_ms.unwrap();
        assert_eq!(store.snapshot_at(reset - 1)[0].reset_in_seconds, Some(1));
        assert!(store.snapshot_at(reset).is_empty());
        assert!(store.windows.lock().unwrap().is_empty());
    }

    #[test]
    fn cooldown_store_tracks_and_auto_recovers_on_expiry() {
        let store = CooldownStore::default();
        let now = 1_798_200_000_000u128;
        let mut h = HeaderMap::new();
        h.insert("retry-after", HeaderValue::from_static("60"));

        let rec = store
            .record_429_at("acct-a", "acct-a", None, Some("pool"), &h, now)
            .expect("cooldown recorded");
        assert_eq!(rec.retry_after_seconds, 60);
        assert_eq!(store.remaining_ms_at("acct-a", now + 15_000), Some(45_000));
        let snap = store.snapshot_at(now + 15_000);
        assert_eq!(snap.len(), 1);
        assert_eq!(snap[0].remaining_seconds, 45);

        // Automatically recovers once deadline passes.
        assert_eq!(store.remaining_ms_at("acct-a", now + 60_000), None);
        assert!(store.snapshot_at(now + 60_000).is_empty());
    }
}
