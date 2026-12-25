//! Generic upstream quota / balance probing (`quotaGroups`).
//!
//! Queries configured per-provider HTTP endpoints with a short timeout,
//! evaluates simple JSON paths (such as `$info.spend` and `$info.max_budget`),
//! and degrades gracefully on network or parse errors. Never logs or returns
//! API keys or raw upstream response bodies.

use std::{str::FromStr, time::Duration};

use reqwest::header::{AUTHORIZATION, HeaderMap, HeaderName, HeaderValue};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::registry::{Protocol, Provider, QuotaGroup, Registry};

const CONNECT_TIMEOUT: Duration = Duration::from_secs(3);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(4);
const MAX_QUOTA_BODY_BYTES: usize = 1024 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct UpstreamQuotaResult {
    pub provider: String,
    pub group: String,
    pub url: String,
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub used: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remaining: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub used_percent: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

/// Evaluates a simple JSON path expression such as `$info.spend`, `$.info.max_budget`,
/// `data.items[0].used`, or `info.spend`.
pub fn eval_json_path<'a>(root: &'a Value, expr: &str) -> Option<&'a Value> {
    let mut path = expr.trim();
    if path.is_empty() {
        return None;
    }
    if let Some(rest) = path.strip_prefix('$') {
        path = rest.strip_prefix('.').unwrap_or(rest);
    }
    if path.is_empty() {
        return Some(root);
    }

    let mut cur = root;
    let bytes = path.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'.' => {
                i += 1;
            }
            b'[' => {
                i += 1;
                let start = i;
                let quoted = i < bytes.len() && matches!(bytes[i], b'"' | b'\'');
                let segment = if quoted {
                    let quote = bytes[i];
                    i += 1;
                    let s = i;
                    while i < bytes.len() && bytes[i] != quote {
                        i += 1;
                    }
                    if i >= bytes.len() {
                        return None;
                    }
                    let inner = &path[s..i];
                    i += 1; // closing quote
                    if i >= bytes.len() || bytes[i] != b']' {
                        return None;
                    }
                    i += 1; // closing bracket
                    inner
                } else {
                    while i < bytes.len() && bytes[i] != b']' {
                        i += 1;
                    }
                    if i >= bytes.len() {
                        return None;
                    }
                    let inner = path[start..i].trim();
                    i += 1;
                    inner
                };
                cur = step_value(cur, segment)?;
            }
            _ => {
                let start = i;
                while i < bytes.len() && !matches!(bytes[i], b'.' | b'[') {
                    i += 1;
                }
                let segment = path[start..i].trim();
                if !segment.is_empty() {
                    cur = step_value(cur, segment)?;
                }
            }
        }
    }
    Some(cur)
}

fn step_value<'a>(cur: &'a Value, segment: &str) -> Option<&'a Value> {
    match cur {
        Value::Object(map) => map.get(segment),
        Value::Array(arr) => segment.parse::<usize>().ok().and_then(|idx| arr.get(idx)),
        _ => None,
    }
}

fn value_as_f64(val: &Value) -> Option<f64> {
    let n = match val {
        Value::Number(num) => num.as_f64()?,
        Value::String(s) => {
            let cleaned: String = s
                .trim()
                .trim_start_matches('$')
                .chars()
                .filter(|&c| c != ',' && !c.is_whitespace())
                .collect();
            cleaned.parse::<f64>().ok()?
        }
        _ => return None,
    };
    n.is_finite().then_some(n)
}

fn infer_unit(group: &QuotaGroup) -> Option<String> {
    if let Some(unit) = group
        .unit
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        return Some(unit.to_owned());
    }
    let hay = format!(
        "{} {} {} {}",
        group.name,
        group.used.as_deref().unwrap_or_default(),
        group.limit.as_deref().unwrap_or_default(),
        group.remaining.as_deref().unwrap_or_default()
    )
    .to_ascii_lowercase();
    if [
        "spend", "budget", "usd", "cost", "balance", "credit", "dollar",
    ]
    .iter()
    .any(|kw| hay.contains(kw))
    {
        return Some("USD".to_owned());
    }
    None
}

fn parse_quota_body(provider: &str, group: &QuotaGroup, body: &Value) -> UpstreamQuotaResult {
    let mut used = group
        .used
        .as_deref()
        .and_then(|p| eval_json_path(body, p))
        .and_then(value_as_f64);
    let limit = group
        .limit
        .as_deref()
        .and_then(|p| eval_json_path(body, p))
        .and_then(value_as_f64);
    let mut remaining = group
        .remaining
        .as_deref()
        .and_then(|p| eval_json_path(body, p))
        .and_then(value_as_f64);

    if remaining.is_none()
        && let (Some(u), Some(l)) = (used, limit)
    {
        remaining = Some((l - u).max(0.0));
    }
    if used.is_none()
        && let (Some(r), Some(l)) = (remaining, limit)
    {
        used = Some((l - r).max(0.0));
    }

    let used_percent = match (used, limit) {
        (Some(u), Some(l)) if l > 0.0 => Some(((u / l) * 1000.0).round() / 10.0),
        _ => None,
    };

    let has_any = used.is_some() || limit.is_some() || remaining.is_some();
    UpstreamQuotaResult {
        provider: provider.to_owned(),
        group: group.name.clone(),
        url: group.url.clone(),
        ok: has_any,
        used,
        limit,
        remaining,
        used_percent,
        unit: infer_unit(group),
        error: (!has_any).then(|| "configured JSON paths did not match numeric fields".to_owned()),
    }
}

fn sanitize_error(msg: String, secrets: &[String]) -> String {
    let mut out = msg;
    for secret in secrets {
        if secret.len() >= 4 {
            out = out.replace(secret, "[REDACTED]");
        }
    }
    out
}

fn build_headers(group: &QuotaGroup, key: Option<&str>, use_x_api_key: bool) -> HeaderMap {
    let mut headers = HeaderMap::new();
    let mut has_auth = false;
    let mut has_x_api = false;
    for (k, v) in &group.headers {
        if let (Ok(name), Ok(val)) = (HeaderName::from_str(k.trim()), HeaderValue::from_str(v)) {
            let lower = name.as_str();
            if lower == "authorization" {
                has_auth = true;
            } else if lower == "x-api-key" {
                has_x_api = true;
            }
            headers.insert(name, val);
        }
    }
    if let Some(k) = key.filter(|s| !s.is_empty()) {
        if use_x_api_key {
            if !has_x_api && let Ok(val) = HeaderValue::from_str(k) {
                headers.insert("x-api-key", val);
            }
        } else if !has_auth && let Ok(val) = HeaderValue::from_str(&format!("Bearer {k}")) {
            headers.insert(AUTHORIZATION, val);
        }
    }
    headers
}

async fn probe_one(
    client: &reqwest::Client,
    provider: &Provider,
    group: &QuotaGroup,
) -> UpstreamQuotaResult {
    let key = provider.resolve_api_key();
    let mut secrets: Vec<String> = provider.resolve_api_keys();
    for v in group.headers.values() {
        secrets.push(v.clone());
    }
    let fail = |err: String| UpstreamQuotaResult {
        provider: provider.name.clone(),
        group: group.name.clone(),
        url: group.url.clone(),
        ok: false,
        used: None,
        limit: None,
        remaining: None,
        used_percent: None,
        unit: infer_unit(group),
        error: Some(sanitize_error(err, &secrets)),
    };

    let method = match group.method.as_deref() {
        Some(m) => match reqwest::Method::from_str(m.trim()) {
            Ok(parsed) => parsed,
            Err(_) => return fail(format!("invalid HTTP method '{m}'")),
        },
        None => reqwest::Method::GET,
    };

    let send_once = |use_x_api_key: bool| {
        let headers = build_headers(group, key.as_deref(), use_x_api_key);
        client
            .request(method.clone(), &group.url)
            .headers(headers)
            .send()
    };

    let mut resp = match send_once(false).await {
        Ok(r) => r,
        Err(err) => {
            let reason = if err.is_timeout() {
                "timed out".to_owned()
            } else if err.is_connect() {
                "connection failed".to_owned()
            } else {
                "request failed".to_owned()
            };
            return fail(reason);
        }
    };

    // Anthropic-protocol endpoints sometimes expect `x-api-key` instead of `Authorization: Bearer`.
    if matches!(resp.status().as_u16(), 401 | 403)
        && provider.protocol == Protocol::Anthropic
        && key.is_some()
        && !group
            .headers
            .keys()
            .any(|k| k.eq_ignore_ascii_case("x-api-key"))
        && let Ok(retry_resp) = send_once(true).await
    {
        resp = retry_resp;
    }

    let status = resp.status();
    if !status.is_success() {
        return fail(format!("HTTP {}", status.as_u16()));
    }

    if resp
        .content_length()
        .is_some_and(|len| len > MAX_QUOTA_BODY_BYTES as u64)
    {
        return fail("response body too large (exceeds 1 MiB)".to_owned());
    }

    let mut bytes = Vec::new();
    while let Some(chunk) = match resp.chunk().await {
        Ok(c) => c,
        Err(err) => {
            return fail(if err.is_timeout() {
                "timed out".to_owned()
            } else {
                "failed reading response body".to_owned()
            });
        }
    } {
        if bytes.len().saturating_add(chunk.len()) > MAX_QUOTA_BODY_BYTES {
            return fail("response body too large (exceeds 1 MiB)".to_owned());
        }
        bytes.extend_from_slice(&chunk);
    }
    let parsed: Value = match serde_json::from_slice(&bytes) {
        Ok(v) => v,
        Err(_) => return fail("invalid JSON response".to_owned()),
    };
    parse_quota_body(&provider.name, group, &parsed)
}

/// Queries all configured `quota_groups` across enabled providers concurrently.
/// Returns an empty list immediately (without starting a runtime) if no provider
/// configures `quota_groups`.
pub fn fetch_all(reg: &Registry) -> Vec<UpstreamQuotaResult> {
    let mut providers: Vec<&Provider> = reg
        .providers
        .values()
        .filter(|p| p.enabled && !p.quota_groups.is_empty())
        .collect();
    if providers.is_empty() {
        return Vec::new();
    }
    providers.sort_by(|a, b| {
        a.priority
            .cmp(&b.priority)
            .then_with(|| a.name.cmp(&b.name))
    });
    let Ok(rt) = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    else {
        return Vec::new();
    };
    let Ok(client) = reqwest::Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(CONNECT_TIMEOUT)
        .timeout(REQUEST_TIMEOUT)
        .build()
    else {
        return Vec::new();
    };
    rt.block_on(async {
        let mut futs = Vec::new();
        for provider in &providers {
            for group in &provider.quota_groups {
                futs.push(probe_one(&client, provider, group));
            }
        }
        futures_util::future::join_all(futs).await
    })
}

pub fn format_amount(val: Option<f64>, unit: Option<&str>) -> String {
    let Some(v) = val else {
        return "-".to_owned();
    };
    if unit.is_some_and(|u| u.eq_ignore_ascii_case("USD")) {
        format!("${v:.2}")
    } else if let Some(u) = unit.filter(|u| !u.is_empty()) {
        format!("{v:.2} {u}")
    } else {
        format!("{v:.2}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::collections::BTreeMap;

    #[test]
    fn evaluates_magpie_dollar_paths_and_arrays() {
        let doc = json!({
            "info": {
                "spend": 107.3115,
                "max_budget": 300,
                "nested": [
                    {"used": "42.50"},
                    {"used": 99.0}
                ]
            }
        });
        assert_eq!(
            eval_json_path(&doc, "$info.spend").and_then(value_as_f64),
            Some(107.3115)
        );
        assert_eq!(
            eval_json_path(&doc, "$.info.max_budget").and_then(value_as_f64),
            Some(300.0)
        );
        assert_eq!(
            eval_json_path(&doc, "$info.nested[0].used").and_then(value_as_f64),
            Some(42.5)
        );
        assert_eq!(
            eval_json_path(&doc, "info.nested.1.used").and_then(value_as_f64),
            Some(99.0)
        );
        assert!(eval_json_path(&doc, "$info.missing").is_none());
    }

    #[test]
    fn parses_used_limit_remaining_percent_and_infers_usd() {
        let group = QuotaGroup {
            name: "DailyQuota".into(),
            url: "https://api.example.invalid/key/info".into(),
            used: Some("$info.spend".into()),
            limit: Some("$info.max_budget".into()),
            remaining: None,
            unit: None,
            method: None,
            headers: BTreeMap::new(),
        };
        let body = json!({"info": {"spend": 120.0, "max_budget": 300.0}});
        let res = parse_quota_body("mock-prov", &group, &body);
        assert!(res.ok);
        assert_eq!(res.used, Some(120.0));
        assert_eq!(res.limit, Some(300.0));
        assert_eq!(res.remaining, Some(180.0));
        assert_eq!(res.used_percent, Some(40.0));
        assert_eq!(res.unit.as_deref(), Some("USD"));
    }

    #[test]
    fn sanitize_error_redacts_secrets() {
        let msg = "failed with sk-secret-token-12345".to_owned();
        let redacted = sanitize_error(msg, &["sk-secret-token-12345".to_owned()]);
        assert!(!redacted.contains("sk-secret-token-12345"));
        assert!(redacted.contains("[REDACTED]"));
    }
}
