//! Persistent usage & quota ledger across providers, routing groups, and agents.
//!
//! Records every forwarded attempt and final response into:
//! - `<config_dir>/usage.jsonl`: append-only JSONL event log (never includes prompts or keys)
//! - `<config_dir>/usage-state.json`: aggregated counters for fast `quota` & `/api/status` queries

use std::{
    collections::BTreeMap,
    fs::{self, OpenOptions},
    io::{self, Write},
    path::{Path, PathBuf},
    sync::Mutex,
    time::{SystemTime, UNIX_EPOCH},
};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tempfile::NamedTempFile;

use crate::setup;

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
        self.last_seen_unix_ms = Some(ev.time_unix_ms);
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LedgerSnapshot {
    pub totals: Bucket,
    pub by_provider: BTreeMap<String, Bucket>,
    pub by_group: BTreeMap<String, Bucket>,
    pub by_agent: BTreeMap<String, Bucket>,
}

impl LedgerSnapshot {
    pub fn apply(&mut self, ev: &UsageEvent) {
        self.totals.apply_event(ev);
        if !ev.provider.is_empty() {
            self.by_provider
                .entry(ev.provider.clone())
                .or_default()
                .apply_event(ev);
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
}

#[derive(Debug, Clone)]
pub struct RecordContext {
    pub provider: String,
    pub group: Option<String>,
    pub agent: String,
    pub model: Option<String>,
    pub route: String,
    pub input_bytes: u64,
}

/// Estimates tokens from byte length (~4 bytes per token) when upstream omits usage.
pub fn estimate_tokens(bytes: u64) -> u64 {
    if bytes == 0 { 0 } else { bytes.div_ceil(4) }
}

pub struct UsageLedger {
    jsonl_path: Option<PathBuf>,
    state_path: Option<PathBuf>,
    inner: Mutex<LedgerSnapshot>,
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
        Self {
            jsonl_path,
            state_path,
            inner: Mutex::new(snapshot),
        }
    }

    pub fn record_failover(&self, ctx: &RecordContext, status: u16) {
        let ev = UsageEvent {
            time_unix_ms: now_ms(),
            provider: ctx.provider.clone(),
            group: ctx.group.clone(),
            agent: ctx.agent.clone(),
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
        let ev = UsageEvent {
            time_unix_ms: now_ms(),
            provider: ctx.provider.clone(),
            group: ctx.group.clone(),
            agent: ctx.agent.clone(),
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
        };
        self.record_event(ev);
    }

    fn record_event(&self, ev: UsageEvent) {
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
            "jsonl_path": self.jsonl_path.as_ref().map(|p| p.display().to_string()),
            "state_path": self.state_path.as_ref().map(|p| p.display().to_string()),
        })
    }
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

fn now_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
}

pub fn run_quota(as_json: bool, reset: bool) -> Result<(), String> {
    crate::registry::load()?;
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
    if as_json {
        let out = json!({
            "totals": snap.totals,
            "by_provider": snap.by_provider,
            "by_group": snap.by_group,
            "by_agent": snap.by_agent,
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
            "  {:<20} {:>6} {:>6} {:>6} {:>5} {:>5} {:>8} {:>11} {:>11} {:>6}",
            "NAME", "REQ", "OK", "ERR", "429", "503", "FAILOVER", "IN TOK", "OUT TOK", "EST"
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
            let est_label = if b.estimated || b.estimated_requests > 0 {
                format!("{}", b.estimated_requests.max(1))
            } else {
                "-".to_owned()
            };
            println!(
                "  {:<20} {:>6} {:>6} {:>6} {:>5} {:>5} {:>8} {:>11} {:>11} {:>6}",
                name,
                b.requests,
                b.success,
                b.errors,
                b.status_429,
                b.status_503,
                b.failovers,
                in_tok,
                out_tok,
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
    if snap.totals.estimated || snap.totals.estimated_requests > 0 {
        println!();
        println!("Note: ~ indicates bytes/4 estimated tokens where upstream omitted usage.");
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
            model: Some("claude-opus-5-5".into()),
            route: "/v1/messages".into(),
            input_bytes: 120,
        };
        ledger.record_failover(&fail_ctx, 429);

        let ok_ctx = RecordContext {
            provider: "openai".into(),
            group: Some("opus-pool".into()),
            agent: "claude".into(),
            model: Some("gpt-5.2".into()),
            route: "/v1/messages".into(),
            input_bytes: 120,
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
