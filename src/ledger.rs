//! Persistent usage & quota ledger across providers, routing groups, and agents.
//!
//! Records every forwarded attempt and final response into:
//! - `<config_dir>/usage.jsonl`: append-only JSONL event log (never includes prompts or keys)
//! - `<config_dir>/usage-state.json`: aggregated counters for fast `quota` & `/api/status` queries

use std::{
    collections::{BTreeMap, VecDeque},
    fs::{self, OpenOptions},
    io::{self, IsTerminal, Write},
    net::SocketAddr,
    path::{Path, PathBuf},
    sync::{Mutex, MutexGuard},
    time::{Duration, Instant},
};

use clap::{Args, ValueEnum};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::{
    observability::{self, AlertSeverity, CooldownStatus, QuotaAlert, RateLimitWindow},
    pricing, setup,
    upstream_quota::UpstreamQuotaResult,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TimeWindow {
    Today,
    Days7,
    Days30,
    #[default]
    All,
}

impl TimeWindow {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Today => "today",
            Self::Days7 => "7d",
            Self::Days30 => "30d",
            Self::All => "all",
        }
    }

    pub fn from_query(raw: Option<&str>) -> Self {
        match raw.map(str::trim).map(str::to_ascii_lowercase).as_deref() {
            Some("today" | "1d") => Self::Today,
            Some("7d" | "week") => Self::Days7,
            Some("30d" | "month") => Self::Days30,
            _ => Self::All,
        }
    }

    pub fn since_ms(self, now_ms: u128) -> Option<u128> {
        match self {
            Self::Today => Some(crate::share::utc_day_window(now_ms).0),
            Self::Days7 => Some(now_ms.saturating_sub(7 * 86_400 * 1_000)),
            Self::Days30 => Some(now_ms.saturating_sub(30 * 86_400 * 1_000)),
            Self::All => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum ExportFormat {
    Csv,
    Json,
}

#[derive(Debug, Clone, Args, Default)]
pub struct QuotaArgs {
    /// Print machine-readable JSON (backward-compatible with additive observability fields).
    #[arg(long)]
    pub json: bool,
    /// Clear the persisted local usage ledger.
    #[arg(long)]
    pub reset: bool,
    /// Skip live upstream quotaGroup queries and show only local usage + cached headers.
    #[arg(long, alias = "no-upstream")]
    pub offline: bool,
    /// Filter ledger to today (since 00:00 UTC).
    #[arg(long, conflicts_with_all = ["days_7", "days_30"])]
    pub today: bool,
    /// Filter ledger to the last 7 days.
    #[arg(long = "7d", conflicts_with_all = ["today", "days_30"])]
    pub days_7: bool,
    /// Filter ledger to the last 30 days.
    #[arg(long = "30d", conflicts_with_all = ["today", "days_7"])]
    pub days_30: bool,
    /// Emphasize / export breakdown by model.
    #[arg(long)]
    pub by_model: bool,
    /// Emphasize / export breakdown by client (Claude Code / Codex / OpenCode / Gemini / Generic).
    #[arg(long)]
    pub by_client: bool,
    /// Emphasize / export breakdown by provider/account slot.
    #[arg(long)]
    pub by_account: bool,
    /// Export usage report as `csv` or `json` (for billing/reimbursement).
    #[arg(long, value_enum)]
    pub export: Option<ExportFormat>,
    /// Live in-place terminal monitoring dashboard refreshing every `--interval` seconds.
    #[arg(long)]
    pub watch: bool,
    /// Refresh interval in seconds for `--watch` (default 2s, minimum 0.5s).
    #[arg(long, default_value_t = 2.0)]
    pub interval: f64,
    /// Stop `--watch` after N refreshes (hidden, primarily for automated testing).
    #[arg(long, hide = true)]
    pub iterations: Option<u32>,
}

impl QuotaArgs {
    pub fn window(&self) -> TimeWindow {
        if self.today {
            TimeWindow::Today
        } else if self.days_7 {
            TimeWindow::Days7
        } else if self.days_30 {
            TimeWindow::Days30
        } else {
            TimeWindow::All
        }
    }
}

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
    #[serde(default)]
    pub cache_read_tokens: u64,
    #[serde(default)]
    pub cache_write_tokens: u64,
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
    pub cache_saved_usd: f64,
    #[serde(default)]
    pub unpriced_requests: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_seen_unix_ms: Option<u128>,
}

impl Bucket {
    pub fn client_requests(&self) -> u64 {
        self.requests.saturating_sub(self.failovers)
    }

    pub fn display_cost(&self) -> String {
        if self.unpriced_requests == 0 {
            pricing::format_usd(self.cost_usd)
        } else if self.cost_usd == 0.0 {
            "Unpriced".to_owned()
        } else {
            format!("{} + Unpriced", pricing::format_usd(self.cost_usd))
        }
    }

    pub fn cache_hit_rate_pct(&self) -> f64 {
        if self.input_tokens == 0 {
            return 0.0;
        }
        let pct = (self.cache_read_tokens as f64 / self.input_tokens as f64) * 100.0;
        ((pct.clamp(0.0, 100.0)) * 10.0).round() / 10.0
    }

    pub fn total_tokens(&self) -> u64 {
        self.input_tokens.saturating_add(self.output_tokens)
    }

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
        self.cache_read_tokens = self.cache_read_tokens.saturating_add(ev.cache_read_tokens);
        self.cache_write_tokens = self
            .cache_write_tokens
            .saturating_add(ev.cache_write_tokens);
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
        self.cache_saved_usd += ev.cache_saved_usd;
        if ev.is_unpriced_usage() {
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
    pub by_model: BTreeMap<String, Bucket>,
    #[serde(default)]
    pub by_client: BTreeMap<String, Bucket>,
    #[serde(default)]
    pub by_account: BTreeMap<String, Bucket>,
    #[serde(default)]
    pub by_target: BTreeMap<String, Bucket>,
    #[serde(default)]
    pub by_caller: BTreeMap<String, Bucket>,
    /// Byte length of `usage.jsonl` when this snapshot was persisted, allowing
    /// O(1) exact staleness detection after a crash even within the same mtime tick.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) jsonl_bytes: Option<u64>,
}

impl LedgerSnapshot {
    pub fn apply(&mut self, ev: &UsageEvent) {
        self.totals.apply_event(ev);
        if !ev.provider.is_empty() {
            self.by_provider
                .entry(ev.provider.clone())
                .or_default()
                .apply_event(ev);
            let account_key = match ev.account.as_deref().filter(|s| !s.is_empty()) {
                Some(acct) => format!("{} ({acct})", ev.provider),
                None => ev.provider.clone(),
            };
            self.by_account
                .entry(account_key)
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
        if let Some(model) = ev.model.as_deref().filter(|s| !s.is_empty()) {
            self.by_model
                .entry(model.to_owned())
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
        let client_label = if ev.client.is_empty() {
            observability::normalize_client(&ev.agent, None).to_owned()
        } else {
            ev.client.clone()
        };
        self.by_client
            .entry(client_label)
            .or_default()
            .apply_event(ev);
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
    #[serde(default)]
    pub client: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caller: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_model: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    pub route: String,
    pub status: u16,
    pub failed: bool,
    pub failover: bool,
    pub input_bytes: u64,
    pub output_bytes: u64,
    pub input_tokens: u64,
    pub output_tokens: u64,
    #[serde(default)]
    pub cache_read_tokens: u64,
    #[serde(default)]
    pub cache_write_tokens: u64,
    pub estimated_input_tokens: u64,
    pub estimated_output_tokens: u64,
    #[serde(default)]
    pub estimated: bool,
    #[serde(default)]
    pub cost_usd: f64,
    #[serde(default)]
    pub cache_saved_usd: f64,
    #[serde(default)]
    pub priced: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ttfb_ms: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration_ms: Option<f64>,
}

impl UsageEvent {
    fn is_unpriced_usage(&self) -> bool {
        !self.priced
            && (200..300).contains(&self.status)
            && !self.failed
            && (self.input_tokens > 0 || self.output_tokens > 0)
    }
}

#[derive(Debug, Clone)]
pub struct RecordContext {
    pub provider: String,
    pub group: Option<String>,
    pub agent: String,
    pub client: String,
    pub caller: Option<String>,
    pub model: Option<String>,
    pub request_model: Option<String>,
    pub account: Option<String>,
    pub route: String,
    pub input_bytes: u64,
    pub price: Option<pricing::ModelPrice>,
    pub ttfb_ms: Option<f64>,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct RecordedUsage {
    pub priced: bool,
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub cache_read_tokens: u64,
    pub cache_write_tokens: u64,
    pub cost_usd: f64,
    pub cache_saved_usd: f64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BurnRate {
    pub window_minutes: u64,
    #[serde(default)]
    pub observed_seconds: u64,
    #[serde(default)]
    pub samples: u64,
    #[serde(default)]
    pub unpriced_requests: u64,
    pub usd_per_hour: f64,
    pub tokens_per_minute: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub estimated_daily_limit_eta_seconds: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub estimated_daily_limit_target: Option<String>,
}

impl BurnRate {
    fn display_rate(&self) -> String {
        if self.samples < 2 && self.observed_seconds < 60 {
            return "—".to_owned();
        }
        let cost = if self.unpriced_requests > 0 && self.usd_per_hour == 0.0 {
            "Unpriced".to_owned()
        } else {
            let suffix = if self.unpriced_requests > 0 {
                " + Unpriced"
            } else {
                ""
            };
            format!("{}/hr{suffix}", pricing::format_usd(self.usd_per_hour))
        };
        format!("{cost} · {:.1} tok/min", self.tokens_per_minute)
    }
}

/// Estimates tokens from byte length (~4 bytes per token) when upstream omits usage.
pub fn estimate_tokens(bytes: u64) -> u64 {
    if bytes == 0 { 0 } else { bytes.div_ceil(4) }
}

const MAX_PENDING_JSONL: usize = 4_096;
const MAX_WINDOW_EVENTS: usize = 8_192;
/// Coalesce atomic `usage-state.json` rewrites under burst load while keeping
/// `usage.jsonl` immediately durable on every event and flushing `usage-state.json`
/// immediately on first write, post-reset, status/quota reads, and shutdown.
const STATE_FLUSH_INTERVAL: Duration = Duration::from_millis(100);

struct FileLockGuard<'a>(&'a fs::File);

impl<'a> FileLockGuard<'a> {
    fn lock_exclusive(file: &'a fs::File) -> io::Result<Self> {
        fs2::FileExt::lock_exclusive(file)?;
        Ok(Self(file))
    }
}

impl Drop for FileLockGuard<'_> {
    fn drop(&mut self) {
        let _ = fs2::FileExt::unlock(self.0);
    }
}

struct LazyFileLockGuard<'a>(MutexGuard<'a, Option<fs::File>>);

impl<'a> LazyFileLockGuard<'a> {
    fn acquire(slot: &'a Mutex<Option<fs::File>>, lock_path: Option<&Path>) -> Option<Self> {
        let mut guard = slot.lock().ok()?;
        if guard.is_none()
            && let Some(path) = lock_path
            && let Ok(file) = open_lock_file(path)
        {
            *guard = Some(file);
        }
        let file = guard.as_ref()?;
        fs2::FileExt::lock_exclusive(file).ok()?;
        Some(Self(guard))
    }
}

impl Drop for LazyFileLockGuard<'_> {
    fn drop(&mut self) {
        if let Some(file) = self.0.as_ref() {
            let _ = fs2::FileExt::unlock(file);
        }
    }
}

fn open_lock_file(path: &Path) -> io::Result<fs::File> {
    let resolved = crate::paths::resolve_for_write(path)?;
    let file = OpenOptions::new()
        .create(!resolved.exists)
        .truncate(false)
        .read(true)
        .write(true)
        .open(resolved.write_path)?;
    #[cfg(unix)]
    if !resolved.is_symlink {
        use std::os::unix::fs::PermissionsExt;
        let _ = file.set_permissions(fs::Permissions::from_mode(0o600));
    }
    Ok(file)
}

fn read_reset_epoch(path: Option<&Path>) -> u64 {
    path.and_then(|p| fs::read_to_string(p).ok())
        .and_then(|s| s.trim().parse::<u64>().ok())
        .unwrap_or(0)
}

fn write_reset_epoch(path: &Path, epoch: u64) -> io::Result<()> {
    crate::paths::write_atomic(path, format!("{epoch}\n").as_bytes(), false, Some(0o600))
}

fn open_jsonl_for_append(path: &Path) -> io::Result<fs::File> {
    let resolved = crate::paths::resolve_file(path)?;
    if resolved.is_symlink {
        crate::paths::ensure_writable(&resolved.write_path)?;
    }
    OpenOptions::new()
        .create(!resolved.exists)
        .append(true)
        .open(resolved.write_path)
}

/// Atomically clears persisted usage ledger files and bumps the reset epoch under
/// `usage.lock` so any running gateway resets its in-memory ledger before applying
/// subsequent events or serving status/quota reads.
pub fn reset_ledger_dir(dir: &Path) -> Result<(), String> {
    if !dir.exists() {
        return Ok(());
    }
    let lock_path = dir.join("usage.lock");
    let epoch_path = dir.join("usage-reset.epoch");
    let jsonl_path = dir.join("usage.jsonl");
    let state_path = dir.join("usage-state.json");

    let lock_file = open_lock_file(&lock_path)
        .map_err(|e| format!("cannot lock {}: {e}", lock_path.display()))?;
    let _guard = FileLockGuard::lock_exclusive(&lock_file).map_err(|e| {
        format!(
            "cannot acquire exclusive lock on {}: {e}",
            lock_path.display()
        )
    })?;

    // Check both data files before committing the epoch. A failed reset must
    // not tell a live gateway to discard its counters for an invalid target.
    let check = |path: &Path| {
        crate::paths::resolve_for_write(path)
            .map_err(|e| format!("cannot reset {}: {e}", path.display()))
    };
    let jsonl = check(&jsonl_path)?;
    let state = check(&state_path)?;
    let next_epoch = read_reset_epoch(Some(&epoch_path)).saturating_add(1);
    write_reset_epoch(&epoch_path, next_epoch)
        .map_err(|e| format!("cannot write {}: {e}", epoch_path.display()))?;

    if jsonl.is_symlink {
        crate::paths::write_atomic(&jsonl_path, b"", false, Some(0o600))
            .map_err(|e| format!("cannot clear {}: {e}", jsonl_path.display()))?;
    } else if jsonl.exists {
        fs::remove_file(&jsonl_path)
            .map_err(|e| format!("cannot remove {}: {e}", jsonl_path.display()))?;
    }
    if state.is_symlink {
        write_snapshot(&state_path, &LedgerSnapshot::default())
            .map_err(|e| format!("cannot clear {}: {e}", state_path.display()))?;
    } else if state.exists {
        fs::remove_file(&state_path)
            .map_err(|e| format!("cannot remove {}: {e}", state_path.display()))?;
    }
    Ok(())
}

#[derive(Default)]
struct LedgerState {
    snapshot: LedgerSnapshot,
    window_events: VecDeque<UsageEvent>,
    seen_epoch: u64,
    pending_jsonl: VecDeque<String>,
    state_dirty: bool,
    last_state_flush: Option<Instant>,
    jsonl_bytes_on_disk: Option<u64>,
}

pub struct UsageLedger {
    jsonl_path: Option<PathBuf>,
    state_path: Option<PathBuf>,
    epoch_path: Option<PathBuf>,
    lock_path: Option<PathBuf>,
    lock_file: Mutex<Option<fs::File>>,
    state: Mutex<LedgerState>,
}

impl UsageLedger {
    pub fn open(config_dir: Option<PathBuf>) -> Self {
        let (jsonl_path, state_path, epoch_path, lock_path, lock_file) = match config_dir {
            Some(dir) if dir_usable(&dir) => {
                let lock_path = dir.join("usage.lock");
                let lock_file = open_lock_file(&lock_path).ok();
                (
                    Some(dir.join("usage.jsonl")),
                    Some(dir.join("usage-state.json")),
                    Some(dir.join("usage-reset.epoch")),
                    Some(lock_path),
                    lock_file,
                )
            }
            _ => (None, None, None, None, None),
        };
        let lock_file = Mutex::new(lock_file);
        let _guard = LazyFileLockGuard::acquire(&lock_file, lock_path.as_deref());
        let seen_epoch = read_reset_epoch(epoch_path.as_deref());
        let snapshot = load_snapshot(state_path.as_deref(), jsonl_path.as_deref());
        let window_events = load_window_events(jsonl_path.as_deref());
        let jsonl_bytes_on_disk = jsonl_path
            .as_deref()
            .and_then(|p| fs::metadata(p).ok())
            .map(|m| m.len());
        drop(_guard);
        Self {
            jsonl_path,
            state_path,
            epoch_path,
            lock_path,
            lock_file,
            state: Mutex::new(LedgerState {
                snapshot,
                window_events,
                seen_epoch,
                pending_jsonl: VecDeque::new(),
                state_dirty: false,
                last_state_flush: None,
                jsonl_bytes_on_disk,
            }),
        }
    }

    fn apply_reset_if_epoch_changed(&self, state: &mut LedgerState) {
        let disk_epoch = read_reset_epoch(self.epoch_path.as_deref());
        if disk_epoch != state.seen_epoch {
            state.snapshot = LedgerSnapshot::default();
            state.window_events.clear();
            state.pending_jsonl.clear();
            state.state_dirty = false;
            state.last_state_flush = None;
            state.jsonl_bytes_on_disk = Some(0);
            state.seen_epoch = disk_epoch;
        }
    }

    fn persist_state(
        &self,
        state: &mut LedgerState,
        new_line: Option<String>,
        log_errors: bool,
        force_state_flush: bool,
    ) {
        let had_new = new_line.is_some();
        if let Some(jsonl) = &self.jsonl_path {
            if let Some(line) = new_line {
                if state.pending_jsonl.len() >= MAX_PENDING_JSONL {
                    state.pending_jsonl.pop_front();
                }
                state.pending_jsonl.push_back(line);
            }
            if !state.pending_jsonl.is_empty() {
                match open_jsonl_for_append(jsonl) {
                    Ok(mut file) => {
                        while let Some(line) = state.pending_jsonl.front() {
                            let orig_len = file.metadata().map(|m| m.len()).ok();
                            let mut buf = Vec::with_capacity(line.len() + 1);
                            buf.extend_from_slice(line.as_bytes());
                            buf.push(b'\n');
                            match file.write_all(&buf).and_then(|()| file.flush()) {
                                Ok(()) => {
                                    state.pending_jsonl.pop_front();
                                    if let Some(len) = orig_len {
                                        state.jsonl_bytes_on_disk =
                                            Some(len.saturating_add(buf.len() as u64));
                                    }
                                }
                                Err(err) => {
                                    // Roll back any partial write (e.g. ENOSPC crossing a block
                                    // boundary) so `usage.jsonl` never ends with a truncated line.
                                    if let Some(len) = orig_len {
                                        let _ = file.set_len(len);
                                        state.jsonl_bytes_on_disk = Some(len);
                                    }
                                    state.state_dirty = true;
                                    if log_errors {
                                        crate::paths::write_stderr_line(json!({
                                            "event": "usage_ledger_write_failed",
                                            "file": "usage.jsonl",
                                            "path": jsonl.display().to_string(),
                                            "error": err.to_string(),
                                            "pending_events": state.pending_jsonl.len(),
                                        }));
                                    }
                                    break;
                                }
                            }
                        }
                    }
                    Err(err) => {
                        state.state_dirty = true;
                        if log_errors {
                            crate::paths::write_stderr_line(json!({
                                "event": "usage_ledger_write_failed",
                                "file": "usage.jsonl",
                                "path": jsonl.display().to_string(),
                                "error": err.to_string(),
                                "pending_events": state.pending_jsonl.len(),
                            }));
                        }
                    }
                }
            }
        }
        if had_new {
            state.state_dirty = true;
        }
        let due_for_flush = force_state_flush
            || state
                .last_state_flush
                .is_none_or(|last| last.elapsed() >= STATE_FLUSH_INTERVAL);
        if let Some(state_path) = &self.state_path
            && state.state_dirty
            && due_for_flush
        {
            state.snapshot.jsonl_bytes = state.jsonl_bytes_on_disk;
            match write_snapshot(state_path, &state.snapshot) {
                Ok(()) => {
                    state.state_dirty = false;
                    state.last_state_flush = Some(Instant::now());
                }
                Err(err) => {
                    state.state_dirty = true;
                    if log_errors {
                        crate::paths::write_stderr_line(json!({
                            "event": "usage_ledger_write_failed",
                            "file": "usage-state.json",
                            "path": state_path.display().to_string(),
                            "error": err.to_string(),
                        }));
                    }
                }
            }
        }
    }

    fn sync_epoch_only(&self, state: &mut LedgerState) {
        let disk_epoch = read_reset_epoch(self.epoch_path.as_deref());
        if disk_epoch != state.seen_epoch {
            let _guard = LazyFileLockGuard::acquire(&self.lock_file, self.lock_path.as_deref());
            self.apply_reset_if_epoch_changed(state);
        }
    }

    fn sync_for_read(&self, state: &mut LedgerState) {
        let disk_epoch = read_reset_epoch(self.epoch_path.as_deref());
        let needs_flush = !state.pending_jsonl.is_empty() || state.state_dirty;
        if disk_epoch != state.seen_epoch || needs_flush {
            let _guard = LazyFileLockGuard::acquire(&self.lock_file, self.lock_path.as_deref());
            self.apply_reset_if_epoch_changed(state);
            if !state.pending_jsonl.is_empty() || state.state_dirty {
                self.persist_state(state, None, false, true);
            }
        }
    }

    pub fn record_failover(&self, ctx: &RecordContext, status: u16) {
        let client = if ctx.client.is_empty() {
            observability::normalize_client(&ctx.agent, None).to_owned()
        } else {
            ctx.client.clone()
        };
        let ev = UsageEvent {
            time_unix_ms: now_ms(),
            provider: ctx.provider.clone(),
            group: ctx.group.clone(),
            agent: ctx.agent.clone(),
            client,
            caller: ctx.caller.clone(),
            model: ctx.model.clone(),
            request_model: ctx.request_model.clone(),
            account: ctx.account.clone(),
            route: ctx.route.clone(),
            status,
            failed: true,
            failover: true,
            input_bytes: ctx.input_bytes,
            output_bytes: 0,
            input_tokens: 0,
            output_tokens: 0,
            cache_read_tokens: 0,
            cache_write_tokens: 0,
            estimated_input_tokens: 0,
            estimated_output_tokens: 0,
            estimated: false,
            cost_usd: 0.0,
            cache_saved_usd: 0.0,
            priced: true,
            ttfb_ms: ctx.ttfb_ms,
            duration_ms: ctx.ttfb_ms,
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
        let _ = self.record_completion_detailed(
            ctx,
            status,
            failed,
            output_bytes,
            reported_input,
            reported_output,
            None,
            None,
            None,
        );
    }

    #[allow(clippy::too_many_arguments)]
    pub fn record_completion_detailed(
        &self,
        ctx: &RecordContext,
        status: u16,
        failed: bool,
        output_bytes: u64,
        reported_input: Option<u64>,
        reported_output: Option<u64>,
        reported_cache_read: Option<u64>,
        reported_cache_write: Option<u64>,
        duration_ms: Option<f64>,
    ) -> RecordedUsage {
        let completed_ok = (200..300).contains(&status) && !failed;
        let (input_tokens, estimated_input_tokens) = if completed_ok {
            match reported_input {
                Some(n) => (n, 0),
                None => {
                    let est = estimate_tokens(ctx.input_bytes);
                    (est, est)
                }
            }
        } else {
            (0, 0)
        };
        let (output_tokens, estimated_output_tokens) = if completed_ok {
            match reported_output {
                Some(n) => (n, 0),
                None => {
                    let est = estimate_tokens(output_bytes);
                    (est, est)
                }
            }
        } else {
            (0, 0)
        };
        let cache_read_tokens = if completed_ok {
            reported_cache_read.unwrap_or(0).min(input_tokens)
        } else {
            0
        };
        let cache_write_tokens = if completed_ok {
            reported_cache_write
                .unwrap_or(0)
                .min(input_tokens.saturating_sub(cache_read_tokens))
        } else {
            0
        };
        let estimated = estimated_input_tokens > 0 || estimated_output_tokens > 0;
        let (cost_usd, cache_saved_usd, priced) = if completed_ok
            && (input_tokens > 0 || output_tokens > 0)
        {
            match ctx.price {
                Some(p) => {
                    let (rm, wm) = pricing::cache_multipliers(&ctx.provider, ctx.model.as_deref());
                    let (cost, saved) = p.cost_with_cache(
                        input_tokens,
                        output_tokens,
                        cache_read_tokens,
                        cache_write_tokens,
                        rm,
                        wm,
                    );
                    (cost, saved, true)
                }
                None => (0.0, 0.0, false),
            }
        } else {
            (0.0, 0.0, true)
        };
        let client = if ctx.client.is_empty() {
            observability::normalize_client(&ctx.agent, None).to_owned()
        } else {
            ctx.client.clone()
        };
        let ev = UsageEvent {
            time_unix_ms: now_ms(),
            provider: ctx.provider.clone(),
            group: ctx.group.clone(),
            agent: ctx.agent.clone(),
            client,
            caller: ctx.caller.clone(),
            model: ctx.model.clone(),
            request_model: ctx.request_model.clone(),
            account: ctx.account.clone(),
            route: ctx.route.clone(),
            status,
            failed,
            failover: false,
            input_bytes: ctx.input_bytes,
            output_bytes,
            input_tokens,
            output_tokens,
            cache_read_tokens,
            cache_write_tokens,
            estimated_input_tokens,
            estimated_output_tokens,
            estimated,
            cost_usd,
            cache_saved_usd,
            priced,
            ttfb_ms: ctx.ttfb_ms,
            duration_ms,
        };
        self.record_event(ev);
        RecordedUsage {
            priced,
            input_tokens,
            output_tokens,
            cache_read_tokens,
            cache_write_tokens,
            cost_usd,
            cache_saved_usd,
        }
    }

    /// Returns `(total_tokens, total_requests)` for `<provider>/<model>` (used by `usage` routing).
    pub fn target_usage(&self, provider: &str, model: &str) -> (u64, u64) {
        let mut state = self.state.lock().expect("usage ledger poisoned");
        self.sync_epoch_only(&mut state);
        let key = format!("{provider}/{model}");
        if let Some(b) = state.snapshot.by_target.get(&key) {
            return (b.total_tokens(), b.requests);
        }
        (0, 0)
    }

    /// Returns total tokens consumed by `provider` since `window_start_ms` (used by `pace` routing).
    pub fn provider_window_usage(&self, provider: &str, window_start_ms: u128) -> u64 {
        let mut state = self.state.lock().expect("usage ledger poisoned");
        self.sync_epoch_only(&mut state);
        state
            .window_events
            .iter()
            .filter(|e| e.time_unix_ms >= window_start_ms && e.provider == provider)
            .fold(0u64, |acc, e| {
                acc.saturating_add(e.input_tokens.saturating_add(e.output_tokens))
            })
    }

    /// Returns `(total_tokens, total_cost_usd)` consumed by `caller` since `window_start_ms`.
    pub fn caller_window_usage(&self, caller: &str, window_start_ms: u128) -> (u64, f64) {
        let mut state = self.state.lock().expect("usage ledger poisoned");
        self.sync_epoch_only(&mut state);
        let mut tokens = 0u64;
        let mut cost = 0.0f64;
        for e in &state.window_events {
            if e.time_unix_ms >= window_start_ms && e.caller.as_deref() == Some(caller) {
                tokens = tokens.saturating_add(e.input_tokens.saturating_add(e.output_tokens));
                cost += e.cost_usd;
            }
        }
        (tokens, cost)
    }

    fn record_event(&self, ev: UsageEvent) {
        let mut state = self.state.lock().expect("usage ledger poisoned");
        let _file_guard = LazyFileLockGuard::acquire(&self.lock_file, self.lock_path.as_deref());
        self.apply_reset_if_epoch_changed(&mut state);

        // Retain current month + 5-day buffer in bounded memory so today/7d/30d/burn-rate
        // queries stay instant without scanning disk on every poll.
        let cutoff = ev.time_unix_ms.saturating_sub(35 * 86_400 * 1_000);
        while state
            .window_events
            .front()
            .is_some_and(|e| e.time_unix_ms < cutoff)
        {
            state.window_events.pop_front();
        }
        if state.window_events.len() >= MAX_WINDOW_EVENTS {
            state.window_events.pop_front();
        }
        state.window_events.push_back(ev.clone());
        state.snapshot.apply(&ev);
        let new_line = serde_json::to_string(&ev).ok();
        self.persist_state(&mut state, new_line, true, false);
    }

    pub fn snapshot(&self) -> LedgerSnapshot {
        let mut state = self.state.lock().expect("usage ledger poisoned");
        self.sync_for_read(&mut state);
        state.snapshot.clone()
    }

    pub fn window_snapshot(&self, window: TimeWindow, now_ms: u128) -> LedgerSnapshot {
        let mut state = self.state.lock().expect("usage ledger poisoned");
        self.sync_for_read(&mut state);
        let Some(since) = window.since_ms(now_ms) else {
            return state.snapshot.clone();
        };
        let mut snap = LedgerSnapshot::default();
        for ev in &state.window_events {
            if ev.time_unix_ms >= since {
                snap.apply(ev);
            }
        }
        snap
    }

    pub fn windows_summary_json(&self, now_ms: u128) -> Value {
        let mut state = self.state.lock().expect("usage ledger poisoned");
        self.sync_for_read(&mut state);
        let summarize = |since: Option<u128>| -> Bucket {
            let Some(cutoff) = since else {
                return state.snapshot.totals.clone();
            };
            let mut b = Bucket::default();
            for ev in &state.window_events {
                if ev.time_unix_ms >= cutoff {
                    b.apply_event(ev);
                }
            }
            b
        };
        let today = summarize(TimeWindow::Today.since_ms(now_ms));
        let d7 = summarize(TimeWindow::Days7.since_ms(now_ms));
        let d30 = summarize(TimeWindow::Days30.since_ms(now_ms));
        let all = state.snapshot.totals.clone();
        json!({
            "today": bucket_with_cache_metrics(&today),
            "7d": bucket_with_cache_metrics(&d7),
            "30d": bucket_with_cache_metrics(&d30),
            "all": bucket_with_cache_metrics(&all),
        })
    }

    pub fn burn_rate(
        &self,
        reg: &crate::registry::Registry,
        upstream_quotas: &[UpstreamQuotaResult],
        now_ms: u128,
    ) -> BurnRate {
        let mut state = self.state.lock().expect("usage ledger poisoned");
        self.sync_for_read(&mut state);
        compute_burn_rate(state.window_events.iter(), reg, upstream_quotas, now_ms)
    }

    pub fn status_json(&self) -> Value {
        let snap = self.snapshot();
        json!({
            "totals": bucket_with_cache_metrics(&snap.totals),
            "by_provider": snap.by_provider,
            "by_group": snap.by_group,
            "by_agent": snap.by_agent,
            "by_model": snap.by_model,
            "by_client": snap.by_client,
            "by_account": snap.by_account,
            "by_target": snap.by_target,
            "by_caller": snap.by_caller,
            "cache": cache_summary_json(&snap.totals),
            "jsonl_path": self.jsonl_path.as_ref().map(|p| p.display().to_string()),
            "state_path": self.state_path.as_ref().map(|p| p.display().to_string()),
        })
    }
}

impl Drop for UsageLedger {
    fn drop(&mut self) {
        if let Ok(mut state) = self.state.lock()
            && (!state.pending_jsonl.is_empty() || state.state_dirty)
        {
            let _guard = LazyFileLockGuard::acquire(&self.lock_file, self.lock_path.as_deref());
            self.apply_reset_if_epoch_changed(&mut state);
            if !state.pending_jsonl.is_empty() || state.state_dirty {
                self.persist_state(&mut state, None, false, true);
            }
        }
    }
}

pub fn cache_summary_json(b: &Bucket) -> Value {
    json!({
        "cache_read_tokens": b.cache_read_tokens,
        "cache_write_tokens": b.cache_write_tokens,
        "hit_rate_pct": b.cache_hit_rate_pct(),
        "saved_usd": (b.cache_saved_usd * 1_000_000.0).round() / 1_000_000.0,
    })
}

pub(crate) fn bucket_with_cache_metrics(b: &Bucket) -> Value {
    let mut value = json!(b);
    value["client_requests"] = json!(b.client_requests());
    value["upstream_attempts"] = json!(b.requests);
    value["cache_hit_rate_pct"] = json!(b.cache_hit_rate_pct());
    value
}

pub fn compute_burn_rate<'a>(
    events: impl Iterator<Item = &'a UsageEvent>,
    reg: &crate::registry::Registry,
    upstream_quotas: &[UpstreamQuotaResult],
    now_ms: u128,
) -> BurnRate {
    const WINDOW_MINS: u64 = 60;
    let since_60m = now_ms.saturating_sub(u128::from(WINDOW_MINS) * 60_000);
    let day_start = crate::share::utc_day_window(now_ms).0;

    let mut recent_usd = 0.0f64;
    let mut samples = 0;
    let mut unpriced_requests = 0;
    let mut recent_tokens = 0u64;
    let mut earliest_recent_ms: Option<u128> = None;
    let mut provider_today_tokens: BTreeMap<String, u64> = BTreeMap::new();
    let mut caller_today_tokens: BTreeMap<String, u64> = BTreeMap::new();

    for ev in events {
        let toks = ev.input_tokens.saturating_add(ev.output_tokens);
        if ev.time_unix_ms >= since_60m {
            samples += u64::from(!ev.failover);
            if ev.is_unpriced_usage() {
                unpriced_requests += 1;
            }
            recent_usd += ev.cost_usd;
            recent_tokens = recent_tokens.saturating_add(toks);
            earliest_recent_ms = Some(match earliest_recent_ms {
                Some(prev) => prev.min(ev.time_unix_ms),
                None => ev.time_unix_ms,
            });
        }
        if ev.time_unix_ms >= day_start {
            if !ev.provider.is_empty() {
                *provider_today_tokens
                    .entry(ev.provider.clone())
                    .or_default() += toks;
            }
            if let Some(caller) = &ev.caller {
                *caller_today_tokens.entry(caller.clone()).or_default() += toks;
            }
        }
    }

    // A single short request is not a sustained rate. Keep the actual span
    // for display and use a one-minute floor for burst estimates.
    let elapsed_mins = match earliest_recent_ms {
        Some(first) => {
            let span_ms = now_ms.saturating_sub(first);
            (span_ms as f64 / 60_000.0).clamp(1.0, WINDOW_MINS as f64)
        }
        None => WINDOW_MINS as f64,
    };
    let observed_seconds = earliest_recent_ms.map_or(0, |first| {
        now_ms.saturating_sub(first).div_ceil(1000) as u64
    });
    let enough_data = samples >= 2 || observed_seconds >= 60;
    let tokens_per_minute = if enough_data && recent_tokens > 0 {
        ((recent_tokens as f64 / elapsed_mins) * 10.0).round() / 10.0
    } else {
        0.0
    };
    let usd_per_hour = if enough_data && recent_usd > 0.0 {
        (((recent_usd / elapsed_mins) * 60.0) * 10_000.0).round() / 10_000.0
    } else {
        0.0
    };

    // Estimate shortest time until any configured daily limit is hit at the current burn rate.
    let mut best_eta: Option<(u64, String)> = None;
    let mut consider = |eta_secs: u64, target: String| {
        if best_eta.as_ref().is_none_or(|(cur, _)| eta_secs < *cur) {
            best_eta = Some((eta_secs, target));
        }
    };

    if tokens_per_minute > 0.0 {
        for p in reg.providers.values().filter(|p| p.enabled) {
            if p.quota_reset == Some(crate::registry::QuotaReset::Daily)
                && let Some(limit) = p.quota_limit
            {
                let used = provider_today_tokens.get(&p.name).copied().unwrap_or(0);
                let rem = limit.saturating_sub(used);
                let eta = if rem == 0 {
                    0
                } else {
                    ((rem as f64 / tokens_per_minute) * 60.0).round() as u64
                };
                consider(eta, format!("provider:{}", p.name));
            }
        }
        for c in reg.caller_keys.values() {
            if let Some(limit) = c.daily_tokens {
                let used = caller_today_tokens.get(&c.name).copied().unwrap_or(0);
                let rem = limit.saturating_sub(used);
                let eta = if rem == 0 {
                    0
                } else {
                    ((rem as f64 / tokens_per_minute) * 60.0).round() as u64
                };
                consider(eta, format!("caller:{}", c.name));
            }
        }
    }
    if usd_per_hour > 0.0 {
        for q in upstream_quotas {
            if q.ok
                && q.unit
                    .as_deref()
                    .is_some_and(|u| u.eq_ignore_ascii_case("USD"))
                && let Some(rem) = q.remaining
            {
                let eta = if rem <= 0.0 {
                    0
                } else {
                    ((rem / usd_per_hour) * 3600.0).round() as u64
                };
                consider(eta, format!("{}/{}", q.provider, q.group));
            }
        }
    }

    BurnRate {
        window_minutes: WINDOW_MINS,
        samples,
        observed_seconds,
        unpriced_requests,
        usd_per_hour,
        tokens_per_minute,
        estimated_daily_limit_eta_seconds: best_eta.as_ref().map(|(s, _)| *s),
        estimated_daily_limit_target: best_eta.map(|(_, t)| t),
    }
}

fn csv_escape(field: &str) -> String {
    if field.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", field.replace('"', "\"\""))
    } else {
        field.to_owned()
    }
}

pub fn export_csv(
    window: TimeWindow,
    snap: &LedgerSnapshot,
    by_model: bool,
    by_client: bool,
    by_account: bool,
) -> String {
    let mut out = String::from(
        "window,dimension,name,requests,success,errors,status_429,status_503,failovers,input_tokens,output_tokens,cache_read_tokens,cache_write_tokens,cache_hit_rate_pct,cost_usd,cache_saved_usd\n",
    );
    let mut push_row = |dim: &str, name: &str, b: &Bucket| {
        use std::fmt::Write;
        let _ = writeln!(
            out,
            "{},{},{},{},{},{},{},{},{},{},{},{},{},{:.1},{:.6},{:.6}",
            window.as_str(),
            csv_escape(dim),
            csv_escape(name),
            b.requests,
            b.success,
            b.errors,
            b.status_429,
            b.status_503,
            b.failovers,
            b.input_tokens,
            b.output_tokens,
            b.cache_read_tokens,
            b.cache_write_tokens,
            b.cache_hit_rate_pct(),
            b.cost_usd,
            b.cache_saved_usd,
        );
    };
    let explicit_filter = by_model || by_client || by_account;
    if !explicit_filter {
        push_row("totals", "all", &snap.totals);
        for (k, v) in &snap.by_provider {
            push_row("provider", k, v);
        }
        for (k, v) in &snap.by_model {
            push_row("model", k, v);
        }
        for (k, v) in &snap.by_client {
            push_row("client", k, v);
        }
        for (k, v) in &snap.by_account {
            push_row("account", k, v);
        }
        for (k, v) in &snap.by_group {
            push_row("group", k, v);
        }
        for (k, v) in &snap.by_caller {
            push_row("caller", k, v);
        }
    } else {
        if by_model {
            for (k, v) in &snap.by_model {
                push_row("model", k, v);
            }
        }
        if by_client {
            for (k, v) in &snap.by_client {
                push_row("client", k, v);
            }
        }
        if by_account {
            for (k, v) in &snap.by_account {
                push_row("account", k, v);
            }
        }
    }
    out
}

/// Resolves the local gateway probe address from the active managed gateway lease,
/// `MAGPIE_RUST_LISTEN`, or `magpie.json`.
pub fn local_gateway_probe_addr() -> Option<SocketAddr> {
    let addr: SocketAddr = crate::background::active_managed_listen().or_else(|| {
        std::env::var("MAGPIE_RUST_LISTEN")
            .ok()
            .or_else(|| {
                crate::registry::load()
                    .ok()
                    .filter(|r| r.share.enabled)
                    .and_then(|r| r.share.listen)
            })
            .unwrap_or_else(|| "127.0.0.1:8787".into())
            .parse()
            .ok()
    })?;
    if addr.ip().is_unspecified() {
        Some(SocketAddr::from(([127, 0, 0, 1], addr.port())))
    } else if addr.ip().is_loopback() {
        Some(addr)
    } else {
        None
    }
}

/// Best-effort probe of running gateway's `/api/status` (also triggers live ledger flush).
pub fn query_live_status() -> Option<Value> {
    let probe_addr = local_gateway_probe_addr()?;
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .ok()?;
    let client = reqwest::Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_millis(350))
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
        serde_json::from_slice(&resp.bytes().await.ok()?).ok()
    })
}

/// Best-effort probe of running gateway's `/api/status` to read in-memory privacy stats.
pub fn query_live_privacy() -> Option<Value> {
    let data = query_live_status()?;
    let privacy = data.get("privacy")?.clone();
    privacy.is_object().then_some(privacy)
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

fn replay_jsonl(jsonl_path: &Path) -> Option<LedgerSnapshot> {
    replay_jsonl_since(jsonl_path, None)
}

fn for_each_jsonl_event(jsonl_path: &Path, mut visit: impl FnMut(UsageEvent)) -> bool {
    let Ok(bytes) = fs::read(jsonl_path) else {
        return false;
    };
    for raw_line in bytes.split(|&b| b == b'\n') {
        let line = raw_line.strip_suffix(b"\r").unwrap_or(raw_line);
        if line.is_empty() {
            continue;
        }
        if let Ok(ev) = serde_json::from_slice::<UsageEvent>(line) {
            visit(ev);
        }
    }
    true
}

pub fn replay_jsonl_since(jsonl_path: &Path, since_ms: Option<u128>) -> Option<LedgerSnapshot> {
    let mut snap = LedgerSnapshot::default();
    if !for_each_jsonl_event(jsonl_path, |ev| {
        if since_ms.is_none_or(|cutoff| ev.time_unix_ms >= cutoff) {
            snap.apply(&ev);
        }
    }) {
        return None;
    }
    Some(snap)
}

pub fn load_recent_usage_events(jsonl_path: &Path, limit: usize) -> Vec<UsageEvent> {
    if limit == 0 {
        return Vec::new();
    }
    let mut buf = VecDeque::with_capacity(limit.min(512));
    for_each_jsonl_event(jsonl_path, |ev| {
        if buf.len() == limit {
            buf.pop_front();
        }
        buf.push_back(ev);
    });
    buf.into_iter().collect()
}

fn load_snapshot(state_path: Option<&Path>, jsonl_path: Option<&Path>) -> LedgerSnapshot {
    if let Some(path) = state_path
        && let Ok(text) = fs::read_to_string(path)
        && let Ok(snap) = serde_json::from_str::<LedgerSnapshot>(&text)
    {
        // If `usage.jsonl` grew after `usage-state.json` was written (e.g. burst coalescing
        // interrupted by SIGKILL, or atomic temp-file replacement failed in a read-only dir),
        // or if an older state file lacks `by_client`/`by_model` dimensions, replay `usage.jsonl`.
        if let Some(jsonl) = jsonl_path
            && let (Ok(state_meta), Ok(jsonl_meta)) = (fs::metadata(path), fs::metadata(jsonl))
        {
            let bytes_behind = snap
                .jsonl_bytes
                .is_some_and(|recorded| jsonl_meta.len() > recorded);
            let mtime_newer = state_meta
                .modified()
                .ok()
                .zip(jsonl_meta.modified().ok())
                .is_some_and(|(sm, jm)| jm > sm);
            let missing_new_dims = snap.totals.requests > 0 && snap.by_client.is_empty();
            if (bytes_behind || mtime_newer || missing_new_dims)
                && let Some(replayed) = replay_jsonl(jsonl)
                && replayed.totals.requests >= snap.totals.requests
            {
                return replayed;
            }
        }
        return snap;
    }
    jsonl_path.and_then(replay_jsonl).unwrap_or_default()
}

fn write_snapshot(path: &Path, snap: &LedgerSnapshot) -> io::Result<()> {
    let mut data = serde_json::to_vec_pretty(snap).map_err(io::Error::other)?;
    data.push(b'\n');
    crate::paths::write_atomic(path, &data, false, Some(0o600))
}

fn load_window_events(jsonl_path: Option<&Path>) -> VecDeque<UsageEvent> {
    let mut out = VecDeque::new();
    let cutoff = now_ms().saturating_sub(35 * 86_400 * 1_000);
    if let Some(path) = jsonl_path {
        for_each_jsonl_event(path, |ev| {
            if ev.time_unix_ms >= cutoff {
                if out.len() >= MAX_WINDOW_EVENTS {
                    out.pop_front();
                }
                out.push_back(ev);
            }
        });
    }
    out
}

fn now_ms() -> u128 {
    crate::share::now_unix_ms()
}

struct QuotaReport {
    window: TimeWindow,
    snap: LedgerSnapshot,
    today_totals: Bucket,
    burn_rate: BurnRate,
    upstream_quotas: Vec<UpstreamQuotaResult>,
    rate_limits: Vec<RateLimitWindow>,
    cooldowns: Vec<CooldownStatus>,
    alerts: Vec<QuotaAlert>,
    privacy_json: Value,
    live_privacy: bool,
    live_status: Option<Value>,
    jsonl: Option<PathBuf>,
    state: Option<PathBuf>,
}

fn collect_quota_report(
    reg: &crate::registry::Registry,
    window: TimeWindow,
    query_upstream: bool,
) -> QuotaReport {
    let now = now_ms();
    let dir = ledger_dir();
    let jsonl = dir.as_ref().map(|d| d.join("usage.jsonl"));
    let state = dir.as_ref().map(|d| d.join("usage-state.json"));

    let upstream_quotas = if query_upstream {
        crate::upstream_quota::fetch_all(reg)
    } else {
        Vec::new()
    };

    // Querying `/api/status` first lets a running gateway for this config dir
    // flush any disk-full buffered events and provide its live in-memory snapshot,
    // passively captured rate-limit headers, and recent requests.
    let live_status = query_live_status();
    let expected_state_path = state.as_ref().map(|p| p.display().to_string());
    let live_matches_home = live_status
        .as_ref()
        .and_then(|s| s.get("usage_ledger"))
        .is_some_and(|ul| {
            expected_state_path.is_some()
                && ul.get("state_path").and_then(Value::as_str) == expected_state_path.as_deref()
        });

    let all_snap = live_matches_home
        .then(|| {
            live_status
                .as_ref()
                .and_then(|s| s.get("usage_ledger"))
                .and_then(|ul| serde_json::from_value::<LedgerSnapshot>(ul.clone()).ok())
        })
        .flatten()
        .unwrap_or_else(|| {
            let lock_file = dir
                .as_deref()
                .filter(|d| d.is_dir())
                .and_then(|d| open_lock_file(&d.join("usage.lock")).ok());
            let _guard = lock_file
                .as_ref()
                .and_then(|f| FileLockGuard::lock_exclusive(f).ok());
            load_snapshot(state.as_deref(), jsonl.as_deref())
        });

    let window_events = load_window_events(jsonl.as_deref());
    let snap = if let Some(since) = window.since_ms(now) {
        if let Some(j) = jsonl.as_deref()
            && j.is_file()
        {
            replay_jsonl_since(j, Some(since)).unwrap_or_default()
        } else {
            let mut s = LedgerSnapshot::default();
            for ev in &window_events {
                if ev.time_unix_ms >= since {
                    s.apply(ev);
                }
            }
            s
        }
    } else {
        all_snap.clone()
    };

    let today_totals = if window == TimeWindow::Today {
        snap.totals.clone()
    } else if let Some(today_since) = TimeWindow::Today.since_ms(now) {
        let mut b = Bucket::default();
        for ev in &window_events {
            if ev.time_unix_ms >= today_since {
                b.apply_event(ev);
            }
        }
        b
    } else {
        all_snap.totals.clone()
    };

    let rate_limits: Vec<RateLimitWindow> = if live_matches_home {
        live_status
            .as_ref()
            .and_then(|s| s.get("rate_limits"))
            .and_then(|v| serde_json::from_value::<Vec<RateLimitWindow>>(v.clone()).ok())
            .unwrap_or_default()
    } else {
        Vec::new()
    };

    let cooldowns: Vec<CooldownStatus> = if live_matches_home {
        live_status
            .as_ref()
            .and_then(|s| s.get("cooldowns"))
            .and_then(|v| serde_json::from_value::<Vec<CooldownStatus>>(v.clone()).ok())
            .unwrap_or_default()
    } else {
        Vec::new()
    };

    let burn_rate = if live_matches_home
        && upstream_quotas.is_empty()
        && let Some(br) = live_status
            .as_ref()
            .and_then(|s| s.get("burn_rate"))
            .and_then(|v| serde_json::from_value::<BurnRate>(v.clone()).ok())
    {
        br
    } else {
        compute_burn_rate(window_events.iter(), reg, &upstream_quotas, now)
    };

    // Build a temporary ledger view only when local provider/caller limits exist so alerts
    // include local daily/weekly/monthly provider and caller budgets even when offline.
    let has_local_limits = reg
        .providers
        .values()
        .any(|p| p.enabled && p.quota_limit.is_some())
        || reg
            .caller_keys
            .values()
            .any(|c| c.daily_tokens.is_some() || c.monthly_usd.is_some());
    let local_ledger = has_local_limits.then(|| UsageLedger::open(dir.clone()));
    let alerts = observability::evaluate_alerts(
        reg,
        local_ledger.as_ref(),
        &upstream_quotas,
        &rate_limits,
        now,
    );

    let live_privacy_val = live_status
        .as_ref()
        .filter(|_| live_matches_home)
        .and_then(|s| s.get("privacy"))
        .filter(|p| p.is_object())
        .cloned();
    let live_privacy = live_privacy_val.is_some();
    let privacy_json = live_privacy_val.unwrap_or_else(|| {
        json!({
            "enabled": reg.privacy_enabled,
            "redacted_count": 0,
            "restored_count": 0,
            "unique_values": 0,
        })
    });

    QuotaReport {
        window,
        snap,
        today_totals,
        burn_rate,
        upstream_quotas,
        rate_limits,
        cooldowns,
        alerts,
        privacy_json,
        live_privacy,
        live_status: live_matches_home.then_some(live_status).flatten(),
        jsonl,
        state,
    }
}

pub fn run_quota(args: QuotaArgs) -> Result<(), String> {
    let reg = crate::registry::load()?;
    let dir = ledger_dir();
    if args.reset {
        if let Some(dir) = dir.as_deref() {
            reset_ledger_dir(dir)?;
        }
        println!("Cleared local usage ledger.");
        return Ok(());
    }
    if args.watch {
        return run_quota_watch(&args);
    }

    let window = args.window();
    let report = collect_quota_report(&reg, window, !args.offline);

    if let Some(ExportFormat::Csv) = args.export {
        print!(
            "{}",
            export_csv(
                window,
                &report.snap,
                args.by_model,
                args.by_client,
                args.by_account,
            )
        );
        return Ok(());
    }

    if args.json || matches!(args.export, Some(ExportFormat::Json)) {
        let out = json!({
            "window": report.window.as_str(),
            "totals": bucket_with_cache_metrics(&report.snap.totals),
            "by_provider": report.snap.by_provider,
            "by_group": report.snap.by_group,
            "by_agent": report.snap.by_agent,
            "by_model": report.snap.by_model,
            "by_client": report.snap.by_client,
            "by_account": report.snap.by_account,
            "by_target": report.snap.by_target,
            "by_caller": report.snap.by_caller,
            "cache": cache_summary_json(&report.snap.totals),
            "burn_rate": report.burn_rate,
            "upstream_quotas": report.upstream_quotas,
            "rate_limits": report.rate_limits,
            "cooldowns": report.cooldowns,
            "alerts": report.alerts,
            "privacy": report.privacy_json,
            "jsonl_path": report.jsonl.as_ref().map(|p| p.display().to_string()),
            "state_path": report.state.as_ref().map(|p| p.display().to_string()),
        });
        println!(
            "{}",
            serde_json::to_string_pretty(&out).map_err(|e| e.to_string())?
        );
        return Ok(());
    }

    print_quota_human(&report, &args);
    Ok(())
}

fn print_quota_human(report: &QuotaReport, args: &QuotaArgs) {
    let snap = &report.snap;
    let tty = io::stdout().is_terminal();

    if !report.alerts.is_empty() {
        for alert in &report.alerts {
            if tty {
                let color = if alert.severity == AlertSeverity::Critical {
                    "\x1b[31;1m"
                } else {
                    "\x1b[33;1m"
                };
                println!("{color}! {}\x1b[0m", alert.message);
            } else {
                println!("! {}", alert.message);
            }
        }
        println!();
    }

    let print_section = |title: &str, rows: Vec<(&str, &Bucket)>| {
        println!("{title}");
        println!(
            "  {:<22} {:>5} {:>5} {:>5} {:>4} {:>4} {:>8} {:>10} {:>10} {:>9} {:>9} {:>10} {:>9} {:>4}",
            "NAME",
            "ATTEMPTS",
            "OK",
            "ERR",
            "429",
            "503",
            "FAILOVER",
            "IN TOK",
            "OUT TOK",
            "CACHE RD",
            "CACHE WR",
            "COST",
            "SAVED",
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
            let cost_str = b.display_cost();
            let saved_str = if b.cache_saved_usd > 0.0 {
                pricing::format_usd(b.cache_saved_usd)
            } else {
                "-".to_owned()
            };
            let est_label = if b.estimated || b.estimated_requests > 0 {
                format!("{}", b.estimated_requests.max(1))
            } else {
                "-".to_owned()
            };
            println!(
                "  {:<22} {:>5} {:>5} {:>5} {:>4} {:>4} {:>8} {:>10} {:>10} {:>9} {:>9} {:>10} {:>9} {:>4}",
                name,
                b.requests,
                b.success,
                b.errors,
                b.status_429,
                b.status_503,
                b.failovers,
                in_tok,
                out_tok,
                b.cache_read_tokens,
                b.cache_write_tokens,
                cost_str,
                saved_str,
                est_label
            );
        }
    };

    let totals_title = match report.window {
        TimeWindow::Today => "Totals (today):",
        TimeWindow::Days7 => "Totals (7d):",
        TimeWindow::Days30 => "Totals (30d):",
        TimeWindow::All => "Totals:",
    };
    print_section(totals_title, vec![("all", &snap.totals)]);
    println!(
        "  {} client requests · {} upstream attempts",
        snap.totals.client_requests(),
        snap.totals.requests
    );
    println!("  Costs are estimates for reference only and may differ from actual billing.");
    println!(
        "  Prompt Cache: hit {:.1}%  ·  read {} / write {}  ·  est. saved {}",
        snap.totals.cache_hit_rate_pct(),
        observability::format_tokens_short(snap.totals.cache_read_tokens),
        observability::format_tokens_short(snap.totals.cache_write_tokens),
        pricing::format_usd(snap.totals.cache_saved_usd),
    );
    let eta_part = match (
        report.burn_rate.estimated_daily_limit_eta_seconds,
        report.burn_rate.estimated_daily_limit_target.as_deref(),
    ) {
        (Some(secs), Some(target)) => format!(
            "  ·  daily limit ETA: {} ({target})",
            observability::format_countdown(secs)
        ),
        _ => String::new(),
    };
    println!(
        "  Burn Rate (observed {}s): {}{eta_part}",
        report.burn_rate.observed_seconds,
        report.burn_rate.display_rate(),
    );

    let explicit_dim = args.by_model || args.by_client || args.by_account;
    if args.by_model || (!explicit_dim && !snap.by_model.is_empty()) {
        println!();
        print_section(
            "By Model:",
            snap.by_model.iter().map(|(k, v)| (k.as_str(), v)).collect(),
        );
    }
    if args.by_client || (!explicit_dim && !snap.by_client.is_empty()) {
        println!();
        print_section(
            "By Client:",
            snap.by_client
                .iter()
                .map(|(k, v)| (k.as_str(), v))
                .collect(),
        );
    }
    if args.by_account {
        println!();
        print_section(
            "By Provider / Account:",
            snap.by_account
                .iter()
                .map(|(k, v)| (k.as_str(), v))
                .collect(),
        );
    }
    if !explicit_dim {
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
    }
    if !report.upstream_quotas.is_empty() {
        println!();
        println!("Upstream Quotas:");
        println!(
            "  {:<20} {:<16} {:>12} {:>12} {:>12} {:>7} STATUS",
            "PROVIDER", "GROUP", "USED", "LIMIT", "REMAINING", "PCT"
        );
        for q in &report.upstream_quotas {
            let unit = q.unit.as_deref();
            let used = crate::upstream_quota::format_amount(q.used, unit);
            let limit = crate::upstream_quota::format_amount(q.limit, unit);
            let rem = crate::upstream_quota::format_amount(q.remaining, unit);
            let pct = q
                .used_percent
                .map(|p| format!("{p:.1}%"))
                .unwrap_or_else(|| "-".to_owned());
            let status = if q.ok {
                "ok".to_owned()
            } else {
                format!(
                    "unavailable ({})",
                    q.error.as_deref().unwrap_or("unknown error")
                )
            };
            println!(
                "  {:<20} {:<16} {:>12} {:>12} {:>12} {:>7} {}",
                q.provider, q.group, used, limit, rem, pct, status
            );
        }
    }
    if !report.rate_limits.is_empty() {
        println!();
        println!("Upstream Rate-Limit Windows (captured passively):");
        println!(
            "  {:<20} {:<16} {:>14} {:>7} {:>12} BAR",
            "PROVIDER", "WINDOW", "REMAINING", "USED%", "RESETS IN"
        );
        for w in &report.rate_limits {
            let rem = match (w.remaining, w.limit, w.unit.as_deref()) {
                (Some(r), Some(l), Some("%")) => format!("{r:.1}/{l:.0}%"),
                (Some(r), Some(l), _) => format!("{r:.0}/{l:.0}"),
                (Some(r), None, _) => format!("{r:.0}"),
                _ => "-".to_owned(),
            };
            let pct_val = w.used_percent.unwrap_or(0.0);
            let pct_str = w
                .used_percent
                .map(|p| format!("{p:.1}%"))
                .unwrap_or_else(|| "-".to_owned());
            let reset_str = w
                .reset_in_seconds
                .map(observability::format_countdown)
                .unwrap_or_else(|| "-".to_owned());
            println!(
                "  {:<20} {:<16} {:>14} {:>7} {:>12} {}",
                w.provider,
                w.window,
                rem,
                pct_str,
                reset_str,
                observability::ascii_bar(pct_val, 14)
            );
        }
    }
    if !report.cooldowns.is_empty() {
        println!();
        println!("Account Cooldowns (active 429 Retry-After backoff):");
        println!(
            "  {:<24} {:<16} {:<12} {:>12}",
            "ACCOUNT", "GROUP", "REASON", "REMAINING"
        );
        for cd in &report.cooldowns {
            println!(
                "  {:<24} {:<16} {:<12} {:>12}",
                cd.key,
                cd.group.as_deref().unwrap_or("-"),
                cd.reason,
                observability::format_countdown(cd.remaining_seconds),
            );
        }
    }
    println!();
    let priv_enabled = report.privacy_json["enabled"].as_bool().unwrap_or(false);
    let priv_redacted = report.privacy_json["redacted_count"].as_u64().unwrap_or(0);
    let priv_restored = report.privacy_json["restored_count"].as_u64().unwrap_or(0);
    if priv_enabled {
        if report.live_privacy {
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
            "Note: Unpriced models are excluded from the estimate. Override rates with `magpie-rust price set <provider/model> --input $/M --output $/M`."
        );
    }
}

fn render_watch_frame(report: &QuotaReport, interval_secs: f64) -> String {
    use std::fmt::Write;
    let mut out = String::with_capacity(2048);
    let tty = io::stdout().is_terminal();
    if tty {
        out.push_str("\x1b[2J\x1b[H");
    }
    let listen = report
        .live_status
        .as_ref()
        .and_then(|s| s["config"]["listen"].as_str())
        .unwrap_or("offline");
    let uptime = report
        .live_status
        .as_ref()
        .and_then(|s| s["uptime_s"].as_u64())
        .map(observability::format_countdown)
        .unwrap_or_else(|| "-".to_owned());
    let _ = writeln!(
        out,
        "Magpie-Rust Live Quota Monitor  |  {listen}  |  uptime {uptime}  |  refresh {interval_secs:.1}s  (Ctrl+C to exit)"
    );
    let _ = writeln!(out, "{}", "=".repeat(96));

    if !report.alerts.is_empty() {
        for alert in &report.alerts {
            if tty {
                let color = if alert.severity == AlertSeverity::Critical {
                    "\x1b[31;1m"
                } else {
                    "\x1b[33;1m"
                };
                let _ = writeln!(out, "{color}! {}\x1b[0m", alert.message);
            } else {
                let _ = writeln!(out, "! {}", alert.message);
            }
        }
        let _ = writeln!(out, "{}", "-".repeat(96));
    }

    let _ = writeln!(
        out,
        "Costs are estimates for reference only and may differ from actual billing."
    );
    let t = &report.today_totals;
    let a = &report.snap.totals;
    let _ = writeln!(
        out,
        "Today:  {} client requests / {} attempts ({} ok / {} err / {} 429)  |  in {}  out {}  cache {} ({:.1}%)  |  cost {}  saved {}",
        t.client_requests(),
        t.requests,
        t.success,
        t.errors,
        t.status_429,
        observability::format_tokens_short(t.input_tokens),
        observability::format_tokens_short(t.output_tokens),
        observability::format_tokens_short(t.cache_read_tokens),
        t.cache_hit_rate_pct(),
        t.display_cost(),
        pricing::format_usd(t.cache_saved_usd),
    );
    let _ = writeln!(
        out,
        "Total:  {} client requests / {} attempts  |  in {}  out {}  cache rd {} / wr {} ({:.1}%)  |  cost {}  saved {}",
        a.client_requests(),
        a.requests,
        observability::format_tokens_short(a.input_tokens),
        observability::format_tokens_short(a.output_tokens),
        observability::format_tokens_short(a.cache_read_tokens),
        observability::format_tokens_short(a.cache_write_tokens),
        a.cache_hit_rate_pct(),
        a.display_cost(),
        pricing::format_usd(a.cache_saved_usd),
    );
    let eta = match (
        report.burn_rate.estimated_daily_limit_eta_seconds,
        report.burn_rate.estimated_daily_limit_target.as_deref(),
    ) {
        (Some(secs), Some(target)) => format!(
            "  |  daily limit ETA: {} ({target})",
            observability::format_countdown(secs)
        ),
        _ => String::new(),
    };
    let _ = writeln!(
        out,
        "Burn (observed {}s): {}{eta}",
        report.burn_rate.observed_seconds,
        report.burn_rate.display_rate(),
    );

    if !report.cooldowns.is_empty() {
        let _ = writeln!(out, "\nActive Cooldowns (429 Retry-After):");
        for cd in &report.cooldowns {
            let grp = cd
                .group
                .as_deref()
                .map(|g| format!(" [group/{g}]"))
                .unwrap_or_default();
            let _ = writeln!(
                out,
                "  ! {:<22}{}  {}  ({} remaining)",
                cd.key,
                grp,
                cd.reason,
                observability::format_countdown(cd.remaining_seconds),
            );
        }
    }

    if !report.upstream_quotas.is_empty() || !report.rate_limits.is_empty() {
        let _ = writeln!(out, "\nQuotas & Rate-Limit Windows:");
        for q in &report.upstream_quotas {
            if !q.ok {
                continue;
            }
            let pct = q.used_percent.unwrap_or(0.0);
            let rem = crate::upstream_quota::format_amount(q.remaining, q.unit.as_deref());
            let _ = writeln!(
                out,
                "  {:<22} {} {:>5.1}%  ({rem} left)",
                format!("{}/{}", q.provider, q.group),
                observability::ascii_bar(pct, 18),
                pct,
            );
        }
        for w in &report.rate_limits {
            let pct = w.used_percent.unwrap_or(0.0);
            let reset = w
                .reset_in_seconds
                .map(|s| format!("resets in {}", observability::format_countdown(s)))
                .unwrap_or_default();
            let _ = writeln!(
                out,
                "  {:<22} {} {:>5.1}%  {reset}",
                format!("{} {}", w.provider, w.window),
                observability::ascii_bar(pct, 18),
                pct,
            );
        }
    }

    if let Some(recent) = report
        .live_status
        .as_ref()
        .and_then(|s| s["recent_requests"].as_array())
        && !recent.is_empty()
    {
        let _ = writeln!(out, "\nRecent Requests (last {}):", recent.len().min(8));
        for row in recent.iter().rev().take(8) {
            let _ = writeln!(out, "  {}", crate::status::format_trace_line(row));
        }
    }
    out
}

fn run_quota_watch(args: &QuotaArgs) -> Result<(), String> {
    let interval_secs = if args.interval.is_finite() {
        args.interval.max(0.5)
    } else {
        2.0
    };
    let sleep_dur = Duration::from_secs_f64(interval_secs);
    let window = args.window();
    let max_iters = args.iterations;
    let mut iter = 0u32;
    loop {
        let reg = crate::registry::load()?;
        let report = collect_quota_report(&reg, window, !args.offline);
        let frame = render_watch_frame(&report, interval_secs);
        let mut stdout = io::stdout().lock();
        let _ = stdout.write_all(frame.as_bytes());
        let _ = stdout.flush();
        iter += 1;
        if let Some(limit) = max_iters
            && iter >= limit
        {
            break;
        }
        std::thread::sleep(sleep_dur);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_ctx(
        provider: &str,
        group: Option<&str>,
        agent: &str,
        caller: Option<&str>,
        model: Option<&str>,
        price: Option<pricing::ModelPrice>,
    ) -> RecordContext {
        RecordContext {
            provider: provider.into(),
            group: group.map(str::to_owned),
            agent: agent.into(),
            client: observability::normalize_client(agent, None).into(),
            caller: caller.map(str::to_owned),
            model: model.map(str::to_owned),
            request_model: model.map(str::to_owned),
            account: None,
            route: "/v1/messages".into(),
            input_bytes: 120,
            price,
            ttfb_ms: Some(12.5),
        }
    }

    #[test]
    fn persists_jsonl_and_aggregates_failovers_and_tokens() {
        let dir = tempfile::tempdir().unwrap();
        let ledger = UsageLedger::open(Some(dir.path().to_path_buf()));
        let fail_ctx = test_ctx(
            "anthropic",
            Some("opus-pool"),
            "claude",
            Some("alice"),
            Some("claude-opus-5-5"),
            pricing::resolve_price(&BTreeMap::new(), "anthropic", Some("claude-opus-5-5")),
        );
        ledger.record_failover(&fail_ctx, 429);

        let ok_ctx = test_ctx(
            "openai",
            Some("opus-pool"),
            "claude",
            Some("alice"),
            Some("gpt-5.2"),
            pricing::resolve_price(&BTreeMap::new(), "openai", Some("gpt-5.2")),
        );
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
        assert_eq!(reloaded.by_client["Claude Code"].output_tokens, 120);
        assert_eq!(reloaded.by_model["gpt-5.2"].success, 1);

        // Also test JSONL replay when state file is deleted.
        fs::remove_file(dir.path().join("usage-state.json")).unwrap();
        let replayed = UsageLedger::open(Some(dir.path().to_path_buf())).snapshot();
        assert_eq!(replayed.totals.requests, 2);
        assert_eq!(replayed.by_group["opus-pool"].failovers, 1);
    }

    #[test]
    fn tracks_cache_savings_windows_burn_rate_and_csv_export() {
        let dir = tempfile::tempdir().unwrap();
        let ledger = UsageLedger::open(Some(dir.path().to_path_buf()));
        let mut ctx = test_ctx(
            "anthropic",
            None,
            "claude",
            None,
            Some("claude-sonnet-4-6"),
            pricing::resolve_price(&BTreeMap::new(), "anthropic", Some("claude-sonnet-4-6")),
        );
        ctx.account = Some("key1/2".into());
        // 100k total input, 80k cache_read, 10k cache_write, 5k output @ $3/$15 per M
        let rec = ledger.record_completion_detailed(
            &ctx,
            200,
            false,
            1024,
            Some(100_000),
            Some(5_000),
            Some(80_000),
            Some(10_000),
            Some(420.0),
        );
        // Baseline input cost: 0.1M * $3 = $0.30
        // Actual input cost: (10k + 80k*0.1 + 10k*1.25)/1M * $3 = 30.5k/1M * $3 = $0.0915
        // Saved: $0.30 - $0.0915 = $0.2085
        assert!(
            (rec.cache_saved_usd - 0.2085).abs() < 1e-6,
            "saved={}",
            rec.cache_saved_usd
        );

        let snap = ledger.snapshot();
        assert_eq!(snap.totals.cache_read_tokens, 80_000);
        assert_eq!(snap.totals.cache_write_tokens, 10_000);
        assert_eq!(snap.totals.cache_hit_rate_pct(), 80.0);
        assert!(snap.by_account.contains_key("anthropic (key1/2)"));

        let csv = export_csv(TimeWindow::Today, &snap, true, false, false);
        assert!(csv.starts_with("window,dimension,name,requests,"));
        assert!(
            csv.contains("today,model,claude-sonnet-4-6,1,1,0,0,0,0,100000,5000,80000,10000,80.0,")
        );
    }

    #[cfg(unix)]
    #[test]
    fn linked_ledger_preserves_targets_and_modes_through_record_and_reset() {
        use std::os::unix::fs::{PermissionsExt, symlink};

        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let targets = root.join("中文 路径");
        fs::create_dir(&targets).unwrap();
        let names = [
            "usage.lock",
            "usage.jsonl",
            "usage-state.json",
            "usage-reset.epoch",
        ];
        for name in names {
            let target = targets.join(name);
            fs::write(&target, b"").unwrap();
            fs::set_permissions(&target, fs::Permissions::from_mode(0o640)).unwrap();
            symlink(name, targets.join(format!("{name}.link"))).unwrap();
            symlink(format!("中文 路径/{name}.link"), root.join(name)).unwrap();
        }
        let ledger = UsageLedger::open(Some(root.to_path_buf()));
        let ctx = test_ctx("mock", None, "claude", None, Some("m"), None);
        ledger.record_completion(&ctx, 200, false, 32, Some(10), Some(5));
        assert_eq!(
            fs::read_to_string(targets.join("usage.jsonl"))
                .unwrap()
                .lines()
                .count(),
            1
        );
        assert_eq!(
            load_snapshot(Some(&targets.join("usage-state.json")), None)
                .totals
                .requests,
            1
        );

        reset_ledger_dir(root).unwrap();
        assert_eq!(
            fs::read_to_string(targets.join("usage-reset.epoch")).unwrap(),
            "1\n"
        );
        assert!(fs::read(targets.join("usage.jsonl")).unwrap().is_empty());
        assert_eq!(ledger.snapshot().totals.requests, 0);
        assert_eq!(
            UsageLedger::open(Some(root.to_path_buf()))
                .snapshot()
                .totals
                .requests,
            0
        );
        ledger.record_completion(&ctx, 200, false, 32, Some(10), Some(5));
        drop(ledger);
        assert_eq!(
            UsageLedger::open(Some(root.to_path_buf()))
                .snapshot()
                .totals
                .requests,
            1
        );
        for name in names {
            assert!(root.join(name).is_symlink());
            assert!(targets.join(format!("{name}.link")).is_symlink());
            assert_eq!(
                fs::metadata(targets.join(name))
                    .unwrap()
                    .permissions()
                    .mode()
                    & 0o777,
                0o640
            );
        }
    }

    #[cfg(unix)]
    #[test]
    fn reset_rejects_invalid_links_before_changing_any_ledger_data() {
        use std::os::unix::fs::{PermissionsExt, symlink};

        for name in [
            "usage.lock",
            "usage.jsonl",
            "usage-state.json",
            "usage-reset.epoch",
        ] {
            let dir = tempfile::tempdir().unwrap();
            let root = dir.path();
            let path = root.join(name);
            let target = root.join("target");
            symlink("target", &path).unwrap();
            for other in ["usage.jsonl", "usage-state.json", "usage-reset.epoch"] {
                if other != name {
                    fs::write(root.join(other), b"9\n").unwrap();
                }
            }
            for message in ["dangling symlink", "read-only"] {
                if message == "read-only" {
                    fs::write(&target, b"9\n").unwrap();
                    fs::set_permissions(&target, fs::Permissions::from_mode(0o444)).unwrap();
                }
                let err = reset_ledger_dir(root).unwrap_err();
                assert!(err.contains(message), "{err}");
                assert!(path.is_symlink());
                if name == "usage.jsonl" {
                    assert!(
                        open_jsonl_for_append(&path)
                            .unwrap_err()
                            .to_string()
                            .contains(message)
                    );
                }
                if name == "usage-state.json" {
                    assert!(
                        write_snapshot(&path, &LedgerSnapshot::default())
                            .unwrap_err()
                            .to_string()
                            .contains(message)
                    );
                }
                assert_eq!(target.exists(), message == "read-only");
                for other in ["usage.jsonl", "usage-state.json", "usage-reset.epoch"] {
                    if other != name || target.exists() {
                        assert_eq!(fs::read(root.join(other)).unwrap(), b"9\n");
                    }
                }
            }
        }
    }

    #[test]
    fn live_ledger_observes_external_reset_without_resurrecting_old_counts() {
        let dir = tempfile::tempdir().unwrap();
        let ledger = UsageLedger::open(Some(dir.path().to_path_buf()));
        let ctx = test_ctx(
            "anthropic",
            None,
            "claude",
            Some("bob"),
            Some("claude-opus-5-5"),
            None,
        );

        ledger.record_completion(&ctx, 502, true, 0, None, None);
        ledger.record_completion(&ctx, 502, true, 0, None, None);
        assert_eq!(ledger.snapshot().totals.requests, 2);
        assert_eq!(ledger.snapshot().totals.errors, 2);

        // External CLI `quota --reset` while ledger is alive.
        reset_ledger_dir(dir.path()).unwrap();
        assert_eq!(ledger.snapshot().totals.requests, 0);
        assert_eq!(ledger.target_usage("anthropic", "claude-opus-5-5"), (0, 0));
        assert_eq!(ledger.provider_window_usage("anthropic", 0), 0);
        assert_eq!(ledger.caller_window_usage("bob", 0), (0, 0.0));

        // Next event must start cleanly from 1 without resurrecting old errors.
        ledger.record_completion(&ctx, 200, false, 80, Some(10), Some(5));
        let snap = ledger.snapshot();
        assert_eq!(snap.totals.requests, 1);
        assert_eq!(snap.totals.success, 1);
        assert_eq!(snap.totals.errors, 0);
        assert_eq!(snap.totals.input_tokens, 10);
        assert_eq!(snap.totals.output_tokens, 5);
        assert_eq!(
            fs::read_to_string(dir.path().join("usage.jsonl"))
                .unwrap()
                .lines()
                .count(),
            1
        );
    }

    #[test]
    fn concurrent_records_interleaved_with_resets_stay_consistent() {
        use std::sync::Arc;
        let dir = tempfile::tempdir().unwrap();
        let ledger = Arc::new(UsageLedger::open(Some(dir.path().to_path_buf())));
        let ctx = test_ctx("mock", None, "claude", None, Some("m"), None);

        let mut handles = Vec::new();
        for _ in 0..8 {
            let l = Arc::clone(&ledger);
            let c = ctx.clone();
            handles.push(std::thread::spawn(move || {
                for _ in 0..25 {
                    l.record_completion(&c, 200, false, 32, Some(10), Some(5));
                }
            }));
        }
        let reset_dir = dir.path().to_path_buf();
        handles.push(std::thread::spawn(move || {
            for _ in 0..5 {
                reset_ledger_dir(&reset_dir).unwrap();
                std::thread::yield_now();
            }
        }));
        for h in handles {
            h.join().unwrap();
        }

        // Snapshot, usage-state.json, and usage.jsonl must all agree exactly.
        let mem = ledger.snapshot();
        let disk = load_snapshot(
            Some(&dir.path().join("usage-state.json")),
            Some(&dir.path().join("usage.jsonl")),
        );
        let jsonl_count = fs::read_to_string(dir.path().join("usage.jsonl"))
            .map(|s| s.lines().count() as u64)
            .unwrap_or(0);
        assert_eq!(mem.totals.requests, disk.totals.requests);
        assert_eq!(mem.totals.requests, jsonl_count);
        assert_eq!(mem.totals.input_tokens, mem.totals.requests * 10);
        assert_eq!(mem.totals.output_tokens, mem.totals.requests * 5);
    }

    #[cfg(unix)]
    #[test]
    fn read_only_dir_preserves_existing_files_and_recovers_pending_jsonl_and_lock() {
        use std::os::unix::fs::PermissionsExt;

        let dir = tempfile::tempdir().unwrap();
        let ctx = test_ctx("mock", None, "claude", None, Some("m"), None);

        // Case 1: Start ledger while directory is already read-only (555), no lock or jsonl yet.
        fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o555)).unwrap();
        let ledger = UsageLedger::open(Some(dir.path().to_path_buf()));
        ledger.record_completion(&ctx, 200, false, 32, Some(10), Some(5));
        assert_eq!(ledger.snapshot().totals.requests, 1);
        assert!(!dir.path().join("usage.lock").exists());

        // Restore write permission; next read or record must lazily acquire usage.lock and flush pending JSONL + state.
        fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o755)).unwrap();
        ledger.record_completion(&ctx, 200, false, 32, Some(10), Some(5));
        assert!(dir.path().join("usage.lock").exists());
        assert_eq!(
            fs::read_to_string(dir.path().join("usage.jsonl"))
                .unwrap()
                .lines()
                .count(),
            2
        );
        let disk = load_snapshot(
            Some(&dir.path().join("usage-state.json")),
            Some(&dir.path().join("usage.jsonl")),
        );
        assert_eq!(disk.totals.requests, 2);

        // External reset must now coordinate cleanly through the lazily-acquired lock.
        reset_ledger_dir(dir.path()).unwrap();
        ledger.record_completion(&ctx, 200, false, 32, Some(10), Some(5));
        assert_eq!(ledger.snapshot().totals.requests, 1);
        assert_eq!(
            fs::read_to_string(dir.path().join("usage.jsonl"))
                .unwrap()
                .lines()
                .count(),
            1
        );

        // Case 2: Existing directory & files become read-only mid-run; no corruption, full recovery on 755.
        let jsonl_path = dir.path().join("usage.jsonl");
        let state_path = dir.path().join("usage-state.json");
        let state_before = fs::read(&state_path).unwrap();
        let jsonl_before = fs::read(&jsonl_path).unwrap();

        fs::set_permissions(&jsonl_path, fs::Permissions::from_mode(0o444)).unwrap();
        fs::set_permissions(&state_path, fs::Permissions::from_mode(0o444)).unwrap();
        fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o555)).unwrap();

        ledger.record_completion(&ctx, 200, false, 32, Some(10), Some(5));
        assert_eq!(fs::read(&state_path).unwrap(), state_before);
        assert_eq!(fs::read(&jsonl_path).unwrap(), jsonl_before);

        fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o755)).unwrap();
        fs::set_permissions(&jsonl_path, fs::Permissions::from_mode(0o644)).unwrap();
        fs::set_permissions(&state_path, fs::Permissions::from_mode(0o644)).unwrap();

        // Even a read (`snapshot()`) heals pending disk writes immediately.
        let healed = ledger.snapshot();
        assert_eq!(healed.totals.requests, 2);
        assert_eq!(fs::read_to_string(&jsonl_path).unwrap().lines().count(), 2);
        let disk_healed = load_snapshot(Some(&state_path), Some(&jsonl_path));
        assert_eq!(disk_healed.totals.requests, 2);
    }

    #[test]
    fn burst_coalescing_recovers_exact_counts_from_jsonl_bytes_and_flushes_on_drop() {
        let dir = tempfile::tempdir().unwrap();
        let ctx = test_ctx(
            "anthropic",
            None,
            "claude",
            None,
            Some("claude-sonnet-4-6"),
            None,
        );
        let state_path = dir.path().join("usage-state.json");
        let jsonl_path = dir.path().join("usage.jsonl");

        {
            let ledger = UsageLedger::open(Some(dir.path().to_path_buf()));
            for _ in 0..50 {
                ledger.record_completion(&ctx, 200, false, 64, Some(10), Some(5));
            }
            // Even before `snapshot()` or `Drop`, `usage.jsonl` has all 50 events and
            // `load_snapshot` detects the byte-length delta and replays exact counts.
            assert_eq!(fs::read_to_string(&jsonl_path).unwrap().lines().count(), 50);
            let crash_recovered = load_snapshot(Some(&state_path), Some(&jsonl_path));
            assert_eq!(crash_recovered.totals.requests, 50);
            assert_eq!(crash_recovered.totals.input_tokens, 500);
            assert_eq!(crash_recovered.totals.output_tokens, 250);
        }

        // After `Drop`, `usage-state.json` itself must be flushed and up to date.
        let flushed: LedgerSnapshot =
            serde_json::from_str(&fs::read_to_string(&state_path).unwrap()).unwrap();
        assert_eq!(flushed.totals.requests, 50);
        assert_eq!(flushed.totals.input_tokens, 500);
        assert_eq!(flushed.totals.output_tokens, 250);
        assert_eq!(
            flushed.jsonl_bytes,
            Some(fs::metadata(&jsonl_path).unwrap().len())
        );
    }

    #[test]
    fn invalid_utf8_tail_bytes_preserve_all_valid_history_records() {
        let dir = tempfile::tempdir().unwrap();
        let ctx = test_ctx(
            "anthropic",
            None,
            "claude",
            None,
            Some("claude-sonnet-4-6"),
            None,
        );
        let state_path = dir.path().join("usage-state.json");
        let jsonl_path = dir.path().join("usage.jsonl");

        {
            let ledger = UsageLedger::open(Some(dir.path().to_path_buf()));
            for _ in 0..1000 {
                ledger.record_completion(&ctx, 200, false, 64, Some(10), Some(5));
            }
        }

        // Append invalid UTF-8 tail bytes and remove the snapshot cache.
        let mut f = fs::OpenOptions::new()
            .append(true)
            .open(&jsonl_path)
            .unwrap();
        f.write_all(b"\xff\xfe\x80\xc3\x28\x0a").unwrap();
        f.sync_all().unwrap();
        drop(f);
        fs::remove_file(&state_path).unwrap();

        let replayed = replay_jsonl_since(&jsonl_path, None).unwrap();
        assert_eq!(replayed.totals.requests, 1000);
        assert_eq!(replayed.totals.input_tokens, 10_000);
        assert_eq!(replayed.totals.output_tokens, 5_000);

        let today_start = TimeWindow::Today.since_ms(now_ms()).unwrap();
        let today = replay_jsonl_since(&jsonl_path, Some(today_start)).unwrap();
        assert_eq!(today.totals.requests, 1000);

        let recent = load_recent_usage_events(&jsonl_path, 5);
        assert_eq!(recent.len(), 5);

        let window = load_window_events(Some(&jsonl_path));
        assert_eq!(window.len(), 1000);

        let reopened = UsageLedger::open(Some(dir.path().to_path_buf()));
        let snap = reopened.snapshot();
        assert_eq!(snap.totals.requests, 1000);
        assert_eq!(snap.totals.input_tokens, 10_000);
    }
}
