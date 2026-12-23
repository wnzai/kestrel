//! Persistent usage & quota ledger across providers, routing groups, and agents.
//!
//! Records every forwarded attempt and final response into:
//! - `<config_dir>/usage.jsonl`: append-only JSONL event log (never includes prompts or keys)
//! - `<config_dir>/usage-state.json`: aggregated counters for fast `quota` & `/api/status` queries

use std::{
    collections::BTreeMap,
    fs::{self, OpenOptions},
    io::{self, Write},
    net::SocketAddr,
    path::{Path, PathBuf},
    sync::Mutex,
    time::Duration,
};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tempfile::NamedTempFile;

use crate::{pricing, setup};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Bucket {
    pub requests: u64,
    pub success: u64,
    pub errors: u64,
    pub status_429: u64,
    pub status_503: u64,
    pub failovers: u64,
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub estimated_input_tokens: u64,
    pub estimated_output_tokens: u64,
    #[serde(default)]
    pub estimated_requests: u64,
    #[serde(default)]
    pub estimated: bool,
    pub input_bytes: u64,
    pub output_bytes: u64,
    #[serde(default)]
    pub cost_usd: f64,
    #[serde(default)]
    pub unpriced_requests: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_seen_unix_ms: Option<u128>,
}

impl Bucket {
    fn apply_event(&mut self, ev: &UsageEvent) {
        self.requests = self.requests.saturating_add(1);
        if (200..300).contains(&ev.status) && !ev.failed {
            self.success = self.success.saturating_add(1);
        } else {
            self.errors = self.errors.saturating_add(1);
        }
        if ev.status == 429 {
            self.status_429 = self.status_429.saturating_add(1);
        }
        if ev.status == 503 {
            self.status_503 = self.status_503.saturating_add(1);
        }
        if ev.failover {
            self.failovers = self.failovers.saturating_add(1);
        }
        self.input_tokens = self.input_tokens.saturating_add(ev.input_tokens);
        self.output_tokens = self.output_tokens.saturating_add(ev.output_tokens);
        self.estimated_input_tokens = self
            .estimated_input_tokens
            .saturating_add(ev.estimated_input_tokens);
        self.estimated_output_tokens = self
            .estimated_output_tokens
            .saturating_add(ev.estimated_output_tokens);
        if ev.estimated || ev.estimated_input_tokens > 0 || ev.estimated_output_tokens > 0 {
            self.estimated_requests = self.estimated_requests.saturating_add(1);
            self.estimated = true;
        }
        self.input_bytes = self.input_bytes.saturating_add(ev.input_bytes);
        self.output_bytes = self.output_bytes.saturating_add(ev.output_bytes);
        self.cost_usd += ev.cost_usd;
        if !ev.priced
            && (200..300).contains(&ev.status)
            && !ev.failed
            && (ev.input_tokens > 0 || ev.output_tokens > 0)
        {
            self.unpriced_requests = self.unpriced_requests.saturating_add(1);
        }
        self.last_seen_unix_ms = Some(ev.time_unix_ms);
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LedgerSnapshot {
    pub totals: Bucket,
    pub by_provider: BTreeMap<String, Bucket>,
    pub by_group: BTreeMap<String, Bucket>,
    pub by_agent: BTreeMap<String, Bucket>,
    #[serde(default)]
    pub by_target: BTreeMap<String, Bucket>,
    #[serde(default)]
    pub by_caller: BTreeMap<String, Bucket>,
}

impl LedgerSnapshot {
    pub fn apply(&mut self, ev: &UsageEvent) {
        self.totals.apply_event(ev);
        if !ev.provider.is_empty() {
            self.by_provider
                .entry(ev.provider.clone())
                .or_default()
                .apply_event(ev);
            if let Some(model) = ev.model.as_deref().filter(|s| !s.is_empty()) {
                let target_key = format!("{}/{model}", ev.provider);
                self.by_target
                    .entry(target_key)
                    .or_default()
                    .apply_event(ev);
            }
        }
        if let Some(group) = ev.group.as_deref().filter(|s| !s.is_empty()) {
            self.by_group
                .entry(group.to_owned())
                .or_default()
                .apply_event(ev);
        }
        if !ev.agent.is_empty() {
            self.by_agent
                .entry(ev.agent.clone())
                .or_default()
                .apply_event(ev);
        }
        if let Some(caller) = ev.caller.as_deref().filter(|s| !s.is_empty()) {
            self.by_caller
                .entry(caller.to_owned())
                .or_default()
                .apply_event(ev);
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsageEvent {
    pub time_unix_ms: u128,
    pub provider: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    pub agent: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caller: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    pub route: String,
    pub status: u16,
    pub failed: bool,
    pub failover: bool,
    pub input_bytes: u64,
    pub output_bytes: u64,
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub estimated_input_tokens: u64,
    pub estimated_output_tokens: u64,
    #[serde(default)]
    pub estimated: bool,
    #[serde(default)]
    pub cost_usd: f64,
    #[serde(default)]
    pub priced: bool,
}

#[derive(Debug, Clone)]
pub struct RecordContext {
    pub provider: String,
    pub group: Option<String>,
    pub agent: String,
    pub caller: Option<String>,
    pub model: Option<String>,
    pub route: String,
    pub input_bytes: u64,
    pub price: Option<pricing::ModelPrice>,
}

/// Estimates tokens from byte length (~4 bytes per token) when upstream omits usage.
pub fn estimate_tokens(bytes: u64) -> u64 {
    if bytes == 0 { 0 } else { bytes.div_ceil(4) }
}

#[derive(Debug, Clone)]
struct WindowRecord {
    time_unix_ms: u128,
    provider: String,
    caller: Option<String>,
    tokens: u64,
    cost_usd: f64,
}

pub struct UsageLedger {
    jsonl_path: Option<PathBuf>,
    state_path: Option<PathBuf>,
    inner: Mutex<LedgerSnapshot>,
    window_events: Mutex<Vec<WindowRecord>>,
}

impl UsageLedger {
    pub fn open(config_dir: Option<PathBuf>) -> Self {
        let (jsonl_path, state_path) = match config_dir {
            Some(dir) if dir_usable(&dir) => (
                Some(dir.join("usage.jsonl")),
                Some(dir.join("usage-state.json")),
            ),
            _ => (None, None),
        };
        let snapshot = load_snapshot(state_path.as_deref(), jsonl_path.as_deref());
        let window_events = load_window_events(jsonl_path.as_deref());
        Self {
            jsonl_path,
            state_path,
            inner: Mutex::new(snapshot),
            window_events: Mutex::new(window_events),
        }
    }

    pub fn record_failover(&self, ctx: &RecordContext, status: u16) {
        let ev = UsageEvent {
            time_unix_ms: now_ms(),
            provider: ctx.provider.clone(),
            group: ctx.group.clone(),
            agent: ctx.agent.clone(),
            caller: ctx.caller.clone(),
            model: ctx.model.clone(),
            route: ctx.route.clone(),
            status,
            failed: true,
            failover: true,
            input_bytes: ctx.input_bytes,
            output_bytes: 0,
            input_tokens: 0,
            output_tokens: 0,
            estimated_input_tokens: 0,
            estimated_output_tokens: 0,
            estimated: false,
            cost_usd: 0.0,
            priced: true,
        };
        self.record_event(ev);
    }

    pub fn record_completion(
        &self,
        ctx: &RecordContext,
        status: u16,
        failed: bool,
        output_bytes: u64,
        reported_input: Option<u64>,
        reported_output: Option<u64>,
    ) {
        let should_estimate = (200..300).contains(&status) && !failed;
        let (input_tokens, estimated_input_tokens) = match reported_input {
            Some(n) => (n, 0),
            None if should_estimate => {
                let est = estimate_tokens(ctx.input_bytes);
                (est, est)
            }
            None => (0, 0),
        };
        let (output_tokens, estimated_output_tokens) = match reported_output {
            Some(n) => (n, 0),
            None if should_estimate => {
                let est = estimate_tokens(output_bytes);
                (est, est)
            }
            None => (0, 0),
        };
        let estimated = estimated_input_tokens > 0 || estimated_output_tokens > 0;
        let (cost_usd, priced) = if should_estimate && (input_tokens > 0 || output_tokens > 0) {
            match ctx.price {
                Some(p) => (p.cost_usd(input_tokens, output_tokens), true),
                None => (0.0, false),
            }
        } else {
            (0.0, true)
        };
        let ev = UsageEvent {
            time_unix_ms: now_ms(),
            provider: ctx.provider.clone(),
            group: ctx.group.clone(),
            agent: ctx.agent.clone(),
            caller: ctx.caller.clone(),
            model: ctx.model.clone(),
            route: ctx.route.clone(),
            status,
            failed,
            failover: false,
            input_bytes: ctx.input_bytes,
            output_bytes,
            input_tokens,
            output_tokens,
            estimated_input_tokens,
            estimated_output_tokens,
            estimated,
            cost_usd,
            priced,
        };
        self.record_event(ev);
    }

    /// Returns `(total_tokens, total_requests)` for `<provider>/<model>` (used by `usage` routing).
    pub fn target_usage(&self, provider: &str, model: &str) -> (u64, u64) {
        let guard = self.inner.lock().expect("usage ledger poisoned");
        let key = format!("{provider}/{model}");
        if let Some(b) = guard.by_target.get(&key) {
            return (b.input_tokens.saturating_add(b.output_tokens), b.requests);
        }
        (0, 0)
    }

    /// Returns total tokens consumed by `provider` since `window_start_ms` (used by `pace` routing).
    pub fn provider_window_usage(&self, provider: &str, window_start_ms: u128) -> u64 {
        let events = self.window_events.lock().expect("window events poisoned");
        events
            .iter()
            .filter(|e| e.time_unix_ms >= window_start_ms && e.provider == provider)
            .fold(0u64, |acc, e| acc.saturating_add(e.tokens))
    }

    /// Returns `(total_tokens, total_cost_usd)` consumed by `caller` since `window_start_ms`.
    pub fn caller_window_usage(&self, caller: &str, window_start_ms: u128) -> (u64, f64) {
        let events = self.window_events.lock().expect("window events poisoned");
        let mut tokens = 0u64;
        let mut cost = 0.0f64;
        for e in events.iter() {
            if e.time_unix_ms >= window_start_ms && e.caller.as_deref() == Some(caller) {
                tokens = tokens.saturating_add(e.tokens);
                cost += e.cost_usd;
            }
        }
        (tokens, cost)
    }

    fn record_event(&self, ev: UsageEvent) {
        let tokens = ev.input_tokens.saturating_add(ev.output_tokens);
        if tokens > 0 || ev.cost_usd > 0.0 {
            let mut w = self.window_events.lock().expect("window events poisoned");
            // Retain current month + 7-day buffer so weekly/monthly queries stay exact.
            let cutoff = ev.time_unix_ms.saturating_sub(35 * 86_400 * 1_000);
            if w.len() > 8_192 {
                w.retain(|rec| rec.time_unix_ms >= cutoff);
            }
            w.push(WindowRecord {
                time_unix_ms: ev.time_unix_ms,
                provider: ev.provider.clone(),
                caller: ev.caller.clone(),
                tokens,
                cost_usd: ev.cost_usd,
            });
        }
        let mut guard = self.inner.lock().expect("usage ledger poisoned");
        guard.apply(&ev);
        if let Some(jsonl) = &self.jsonl_path
            && let Ok(line) = serde_json::to_string(&ev)
            && let Ok(mut file) = OpenOptions::new().create(true).append(true).open(jsonl)
        {
            let _ = writeln!(file, "{line}");
        }
        if let Some(state_path) = &self.state_path {
            let _ = write_snapshot(state_path, &guard);
        }
    }

    pub fn snapshot(&self) -> LedgerSnapshot {
        self.inner.lock().expect("usage ledger poisoned").clone()
    }

    pub fn status_json(&self) -> Value {
        let snap = self.snapshot();
        json!({
            "totals": snap.totals,
            "by_provider": snap.by_provider,
            "by_group": snap.by_group,
            "by_agent": snap.by_agent,
            "by_target": snap.by_target,
            "by_caller": snap.by_caller,
            "jsonl_path": self.jsonl_path.as_ref().map(|p| p.display().to_string()),
            "state_path": self.state_path.as_ref().map(|p| p.display().to_string()),
        })
    }
}

/// Best-effort probe of running gateway's `/api/status` to read in-memory privacy stats.
pub fn query_live_privacy() -> Option<Value> {
    let addr: SocketAddr = std::env::var("MAGPIE_RUST_LISTEN")
        .unwrap_or_else(|_| "127.0.0.1:8787".into())
        .parse()
        .ok()?;
    let probe_addr = if addr.ip().is_unspecified() {
        SocketAddr::from(([127, 0, 0, 1], addr.port()))
    } else if addr.ip().is_loopback() {
        addr
    } else {
        return None;
    };
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .ok()?;
    let client = reqwest::Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_millis(250))
        .build()
        .ok()?;
    rt.block_on(async {
        let resp = client
            .get(format!("http://{probe_addr}/api/status"))
            .send()
            .await
            .ok()?
            .error_for_status()
            .ok()?;
        let data: Value = serde_json::from_slice(&resp.bytes().await.ok()?).ok()?;
        let privacy = data.get("privacy")?.clone();
        if privacy.is_object() {
            Some(privacy)
        } else {
            None
        }
    })
}

pub fn ledger_dir() -> Option<PathBuf> {
    let config = setup::config_path()?;
    Some(config.parent().unwrap_or(Path::new(".")).to_path_buf())
}

fn dir_usable(dir: &Path) -> bool {
    if dir.is_dir() {
        return true;
    }
    // Never create `/nonexistent` or unwritable roots used by isolated mock tests.
    if dir.file_name().is_some_and(|n| n == "nonexistent") {
        return false;
    }
    fs::create_dir_all(dir).is_ok()
}

fn load_snapshot(state_path: Option<&Path>, jsonl_path: Option<&Path>) -> LedgerSnapshot {
    if let Some(path) = state_path
        && let Ok(text) = fs::read_to_string(path)
        && let Ok(snap) = serde_json::from_str::<LedgerSnapshot>(&text)
    {
        return snap;
    }
    let mut snap = LedgerSnapshot::default();
    if let Some(path) = jsonl_path
        && let Ok(text) = fs::read_to_string(path)
    {
        for line in text.lines() {
            if let Ok(ev) = serde_json::from_str::<UsageEvent>(line) {
                snap.apply(&ev);
            }
        }
    }
    snap
}

fn write_snapshot(path: &Path, snap: &LedgerSnapshot) -> io::Result<()> {
    let dir = path.parent().unwrap_or(Path::new("."));
    let data = serde_json::to_vec_pretty(snap).map_err(io::Error::other)?;
    let mut tmp = NamedTempFile::new_in(dir)?;
    tmp.write_all(&data)?;
    tmp.write_all(b"\n")?;
    tmp.persist(path).map_err(|e| e.error)?;
    Ok(())
}

fn load_window_events(jsonl_path: Option<&Path>) -> Vec<WindowRecord> {
    let mut out = Vec::new();
    let cutoff = now_ms().saturating_sub(35 * 86_400 * 1_000);
    if let Some(path) = jsonl_path
        && let Ok(text) = fs::read_to_string(path)
    {
        for line in text.lines() {
            if let Ok(ev) = serde_json::from_str::<UsageEvent>(line) {
                let tokens = ev.input_tokens.saturating_add(ev.output_tokens);
                if ev.time_unix_ms >= cutoff && (tokens > 0 || ev.cost_usd > 0.0) {
                    out.push(WindowRecord {
                        time_unix_ms: ev.time_unix_ms,
                        provider: ev.provider,
                        caller: ev.caller,
                        tokens,
                        cost_usd: ev.cost_usd,
                    });
                }
            }
        }
    }
    out
}

fn now_ms() -> u128 {
    crate::share::now_unix_ms()
}

pub fn run_quota(as_json: bool, reset: bool) -> Result<(), String> {
    let reg = crate::registry::load()?;
    let dir = ledger_dir();
    let jsonl = dir.as_ref().map(|d| d.join("usage.jsonl"));
    let state = dir.as_ref().map(|d| d.join("usage-state.json"));
    if reset {
        for p in [jsonl.as_deref(), state.as_deref()].into_iter().flatten() {
            if p.exists() {
                fs::remove_file(p).map_err(|e| format!("cannot remove {}: {e}", p.display()))?;
            }
        }
        println!("Cleared local usage ledger.");
        return Ok(());
    }
    let snap = load_snapshot(state.as_deref(), jsonl.as_deref());
    let live_privacy = query_live_privacy();
    let privacy_json = live_privacy.clone().unwrap_or_else(|| {
        json!({
            "enabled": reg.privacy_enabled,
            "redacted_count": 0,
            "restored_count": 0,
            "unique_values": 0,
        })
    });
    if as_json {
        let out = json!({
            "totals": snap.totals,
            "by_provider": snap.by_provider,
            "by_group": snap.by_group,
            "by_agent": snap.by_agent,
            "by_target": snap.by_target,
            "by_caller": snap.by_caller,
            "privacy": privacy_json,
            "jsonl_path": jsonl.as_ref().map(|p| p.display().to_string()),
            "state_path": state.as_ref().map(|p| p.display().to_string()),
        });
        println!(
            "{}",
            serde_json::to_string_pretty(&out).map_err(|e| e.to_string())?
        );
        return Ok(());
    }

    let print_section = |title: &str, rows: Vec<(&str, &Bucket)>| {
        println!("{title}");
        println!(
            "  {:<20} {:>6} {:>6} {:>6} {:>5} {:>5} {:>8} {:>11} {:>11} {:>11} {:>5}",
            "NAME",
            "REQ",
            "OK",
            "ERR",
            "429",
            "503",
            "FAILOVER",
            "IN TOK",
            "OUT TOK",
            "COST",
            "EST"
        );
        if rows.is_empty() {
            println!("  (no traffic recorded)");
            return;
        }
        for (name, b) in rows {
            let in_tok = if b.estimated_input_tokens > 0 {
                format!("{}~", b.input_tokens)
            } else {
                b.input_tokens.to_string()
            };
            let out_tok = if b.estimated_output_tokens > 0 {
                format!("{}~", b.output_tokens)
            } else {
                b.output_tokens.to_string()
            };
            let cost_str = if b.unpriced_requests > 0 && b.cost_usd == 0.0 {
                "-".to_owned()
            } else if b.unpriced_requests > 0 {
                format!("{}*", pricing::format_usd(b.cost_usd))
            } else {
                pricing::format_usd(b.cost_usd)
            };
            let est_label = if b.estimated || b.estimated_requests > 0 {
                format!("{}", b.estimated_requests.max(1))
            } else {
                "-".to_owned()
            };
            println!(
                "  {:<20} {:>6} {:>6} {:>6} {:>5} {:>5} {:>8} {:>11} {:>11} {:>11} {:>5}",
                name,
                b.requests,
                b.success,
                b.errors,
                b.status_429,
                b.status_503,
                b.failovers,
                in_tok,
                out_tok,
                cost_str,
                est_label
            );
        }
    };

    print_section("Totals:", vec![("all", &snap.totals)]);
    println!();
    print_section(
        "By Provider:",
        snap.by_provider
            .iter()
            .map(|(k, v)| (k.as_str(), v))
            .collect(),
    );
    println!();
    print_section(
        "By Group:",
        snap.by_group.iter().map(|(k, v)| (k.as_str(), v)).collect(),
    );
    println!();
    print_section(
        "By Agent:",
        snap.by_agent.iter().map(|(k, v)| (k.as_str(), v)).collect(),
    );
    if !snap.by_caller.is_empty() {
        println!();
        print_section(
            "By Caller:",
            snap.by_caller
                .iter()
                .map(|(k, v)| (k.as_str(), v))
                .collect(),
        );
    }
    println!();
    let priv_enabled = privacy_json["enabled"].as_bool().unwrap_or(false);
    let priv_redacted = privacy_json["redacted_count"].as_u64().unwrap_or(0);
    let priv_restored = privacy_json["restored_count"].as_u64().unwrap_or(0);
    if priv_enabled {
        if live_privacy.is_some() {
            println!(
                "Privacy (this session): ON  ({priv_redacted} redacted, {priv_restored} restored; in-memory only)"
            );
        } else {
            println!("Privacy (this session): ON  (gateway stopped — start with `magpie-rust up`)");
        }
    } else {
        println!("Privacy (this session): OFF (enable with `magpie-rust privacy on`)");
    }
    if snap.totals.estimated || snap.totals.estimated_requests > 0 {
        println!("Note: ~ indicates bytes/4 estimated tokens where upstream omitted usage.");
    }
    if snap.totals.unpriced_requests > 0 {
        println!(
            "Note: * or - includes unpriced models. Override rates with `magpie-rust price set <provider/model> --input $/M --output $/M`."
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn persists_jsonl_and_aggregates_failovers_and_tokens() {
        let dir = tempfile::tempdir().unwrap();
        let ledger = UsageLedger::open(Some(dir.path().to_path_buf()));
        let fail_ctx = RecordContext {
            provider: "anthropic".into(),
            group: Some("opus-pool".into()),
            agent: "claude".into(),
            caller: Some("alice".into()),
            model: Some("claude-opus-5-5".into()),
            route: "/v1/messages".into(),
            input_bytes: 120,
            price: pricing::resolve_price(&BTreeMap::new(), "anthropic", Some("claude-opus-5-5")),
        };
        ledger.record_failover(&fail_ctx, 429);

        let ok_ctx = RecordContext {
            provider: "openai".into(),
            group: Some("opus-pool".into()),
            agent: "claude".into(),
            caller: Some("alice".into()),
            model: Some("gpt-5.2".into()),
            route: "/v1/messages".into(),
            input_bytes: 120,
            price: pricing::resolve_price(&BTreeMap::new(), "openai", Some("gpt-5.2")),
        };
        ledger.record_completion(&ok_ctx, 200, false, 400, Some(50), Some(120));

        // Reopen from disk to prove persistence.
        let reloaded = UsageLedger::open(Some(dir.path().to_path_buf())).snapshot();
        assert_eq!(reloaded.totals.requests, 2);
        assert_eq!(reloaded.totals.success, 1);
        assert_eq!(reloaded.totals.errors, 1);
        assert_eq!(reloaded.totals.status_429, 1);
        assert_eq!(reloaded.totals.failovers, 1);
        assert_eq!(reloaded.totals.input_tokens, 50);
        assert_eq!(reloaded.totals.output_tokens, 120);
        assert_eq!(reloaded.by_provider["anthropic"].status_429, 1);
        assert_eq!(reloaded.by_provider["openai"].success, 1);
        assert_eq!(reloaded.by_group["opus-pool"].failovers, 1);
        assert_eq!(reloaded.by_agent["claude"].output_tokens, 120);

        // Also test JSONL replay when state file is deleted.
        fs::remove_file(dir.path().join("usage-state.json")).unwrap();
        let replayed = UsageLedger::open(Some(dir.path().to_path_buf())).snapshot();
        assert_eq!(replayed.totals.requests, 2);
        assert_eq!(replayed.by_group["opus-pool"].failovers, 1);
    }
}
