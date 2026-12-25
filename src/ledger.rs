//! Persistent usage & quota ledger across providers, routing groups, and agents.
//!
//! Records every forwarded attempt and final response into:
//! - `<config_dir>/usage.jsonl`: append-only JSONL event log (never includes prompts or keys)
//! - `<config_dir>/usage-state.json`: aggregated counters for fast `quota` & `/api/status` queries

use std::{
    collections::{BTreeMap, VecDeque},
    fs::{self, OpenOptions},
    io::{self, Write},
    net::SocketAddr,
    path::{Path, PathBuf},
    sync::{Mutex, MutexGuard},
    time::{Duration, Instant},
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

const MAX_PENDING_JSONL: usize = 4_096;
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
    let file = OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(path)?;
    #[cfg(unix)]
    {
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
    let dir = path.parent().unwrap_or(Path::new("."));
    let mut tmp = NamedTempFile::new_in(dir).map_err(|e| crate::paths::strip_temp_path(&e))?;
    writeln!(tmp, "{epoch}")?;
    tmp.as_file().sync_all()?;
    tmp.persist(path)
        .map_err(|e| crate::paths::strip_temp_path(&e.error))?;
    Ok(())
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

    let next_epoch = read_reset_epoch(Some(&epoch_path)).saturating_add(1);
    write_reset_epoch(&epoch_path, next_epoch)
        .map_err(|e| format!("cannot write {}: {e}", epoch_path.display()))?;

    for p in [&jsonl_path, &state_path] {
        match fs::remove_file(p) {
            Ok(()) => {}
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => return Err(format!("cannot remove {}: {e}", p.display())),
        }
    }
    Ok(())
}

#[derive(Default)]
struct LedgerState {
    snapshot: LedgerSnapshot,
    window_events: Vec<WindowRecord>,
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
                match OpenOptions::new().create(true).append(true).open(jsonl) {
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
        let estimated = estimated_input_tokens > 0 || estimated_output_tokens > 0;
        let (cost_usd, priced) = if completed_ok && (input_tokens > 0 || output_tokens > 0) {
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
        let mut state = self.state.lock().expect("usage ledger poisoned");
        self.sync_epoch_only(&mut state);
        let key = format!("{provider}/{model}");
        if let Some(b) = state.snapshot.by_target.get(&key) {
            return (b.input_tokens.saturating_add(b.output_tokens), b.requests);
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
            .fold(0u64, |acc, e| acc.saturating_add(e.tokens))
    }

    /// Returns `(total_tokens, total_cost_usd)` consumed by `caller` since `window_start_ms`.
    pub fn caller_window_usage(&self, caller: &str, window_start_ms: u128) -> (u64, f64) {
        let mut state = self.state.lock().expect("usage ledger poisoned");
        self.sync_epoch_only(&mut state);
        let mut tokens = 0u64;
        let mut cost = 0.0f64;
        for e in &state.window_events {
            if e.time_unix_ms >= window_start_ms && e.caller.as_deref() == Some(caller) {
                tokens = tokens.saturating_add(e.tokens);
                cost += e.cost_usd;
            }
        }
        (tokens, cost)
    }

    fn record_event(&self, ev: UsageEvent) {
        let mut state = self.state.lock().expect("usage ledger poisoned");
        let _file_guard = LazyFileLockGuard::acquire(&self.lock_file, self.lock_path.as_deref());
        self.apply_reset_if_epoch_changed(&mut state);

        let tokens = ev.input_tokens.saturating_add(ev.output_tokens);
        if tokens > 0 || ev.cost_usd > 0.0 {
            // Retain current month + 7-day buffer so weekly/monthly queries stay exact.
            let cutoff = ev.time_unix_ms.saturating_sub(35 * 86_400 * 1_000);
            if state.window_events.len() > 8_192 {
                state.window_events.retain(|rec| rec.time_unix_ms >= cutoff);
            }
            state.window_events.push(WindowRecord {
                time_unix_ms: ev.time_unix_ms,
                provider: ev.provider.clone(),
                caller: ev.caller.clone(),
                tokens,
                cost_usd: ev.cost_usd,
            });
        }
        state.snapshot.apply(&ev);
        let new_line = serde_json::to_string(&ev).ok();
        self.persist_state(&mut state, new_line, true, false);
    }

    pub fn snapshot(&self) -> LedgerSnapshot {
        let mut state = self.state.lock().expect("usage ledger poisoned");
        self.sync_for_read(&mut state);
        state.snapshot.clone()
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

/// Best-effort probe of running gateway's `/api/status` (also triggers live ledger flush).
fn query_live_status() -> Option<Value> {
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
    let text = fs::read_to_string(jsonl_path).ok()?;
    let mut snap = LedgerSnapshot::default();
    for line in text.lines() {
        if let Ok(ev) = serde_json::from_str::<UsageEvent>(line) {
            snap.apply(&ev);
        }
    }
    Some(snap)
}

fn load_snapshot(state_path: Option<&Path>, jsonl_path: Option<&Path>) -> LedgerSnapshot {
    if let Some(path) = state_path
        && let Ok(text) = fs::read_to_string(path)
        && let Ok(snap) = serde_json::from_str::<LedgerSnapshot>(&text)
    {
        // If `usage.jsonl` grew after `usage-state.json` was written (e.g. burst coalescing
        // interrupted by SIGKILL, or atomic temp-file replacement failed in a read-only dir),
        // replay `usage.jsonl` so `quota` reflects every persisted event.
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
            if (bytes_behind || mtime_newer)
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
    let dir = path.parent().unwrap_or(Path::new("."));
    let data = serde_json::to_vec_pretty(snap).map_err(io::Error::other)?;
    let mut tmp = NamedTempFile::new_in(dir).map_err(|e| crate::paths::strip_temp_path(&e))?;
    tmp.write_all(&data)?;
    tmp.write_all(b"\n")?;
    tmp.persist(path)
        .map_err(|e| crate::paths::strip_temp_path(&e.error))?;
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

pub fn run_quota(as_json: bool, reset: bool, query_upstream: bool) -> Result<(), String> {
    let reg = crate::registry::load()?;
    let dir = ledger_dir();
    let jsonl = dir.as_ref().map(|d| d.join("usage.jsonl"));
    let state = dir.as_ref().map(|d| d.join("usage-state.json"));
    if reset {
        if let Some(dir) = dir.as_deref() {
            reset_ledger_dir(dir)?;
        }
        println!("Cleared local usage ledger.");
        return Ok(());
    }
    let upstream_quotas = if query_upstream {
        crate::upstream_quota::fetch_all(&reg)
    } else {
        Vec::new()
    };
    // Querying `/api/status` first lets a running gateway for this config dir
    // flush any disk-full buffered events and provide its live in-memory snapshot.
    let live_status = query_live_status();
    let expected_state_path = state.as_ref().map(|p| p.display().to_string());
    let live_snap = live_status
        .as_ref()
        .and_then(|s| s.get("usage_ledger"))
        .filter(|ul| {
            expected_state_path.is_some()
                && ul.get("state_path").and_then(Value::as_str) == expected_state_path.as_deref()
        })
        .and_then(|ul| serde_json::from_value::<LedgerSnapshot>(ul.clone()).ok());
    let snap = live_snap.unwrap_or_else(|| {
        let lock_file = dir
            .as_deref()
            .filter(|d| d.is_dir())
            .and_then(|d| open_lock_file(&d.join("usage.lock")).ok());
        let _guard = lock_file
            .as_ref()
            .and_then(|f| FileLockGuard::lock_exclusive(f).ok());
        load_snapshot(state.as_deref(), jsonl.as_deref())
    });
    let live_privacy = live_status
        .as_ref()
        .and_then(|s| s.get("privacy"))
        .filter(|p| p.is_object())
        .cloned();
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
            "upstream_quotas": upstream_quotas,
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
    if !upstream_quotas.is_empty() {
        println!();
        println!("Upstream Quotas:");
        println!(
            "  {:<20} {:<18} {:>12} {:>12} {:>12} {:>7} STATUS",
            "PROVIDER", "GROUP", "USED", "LIMIT", "REMAINING", "PCT"
        );
        for q in &upstream_quotas {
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
                "  {:<20} {:<18} {:>12} {:>12} {:>12} {:>7} {}",
                q.provider, q.group, used, limit, rem, pct, status
            );
        }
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

    #[test]
    fn live_ledger_observes_external_reset_without_resurrecting_old_counts() {
        let dir = tempfile::tempdir().unwrap();
        let ledger = UsageLedger::open(Some(dir.path().to_path_buf()));
        let ctx = RecordContext {
            provider: "anthropic".into(),
            group: None,
            agent: "claude".into(),
            caller: Some("bob".into()),
            model: Some("claude-opus-5-5".into()),
            route: "/v1/messages".into(),
            input_bytes: 100,
            price: None,
        };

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
        let ctx = RecordContext {
            provider: "mock".into(),
            group: None,
            agent: "claude".into(),
            caller: None,
            model: Some("m".into()),
            route: "/v1/messages".into(),
            input_bytes: 64,
            price: None,
        };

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
        let ctx = RecordContext {
            provider: "mock".into(),
            group: None,
            agent: "claude".into(),
            caller: None,
            model: Some("m".into()),
            route: "/v1/messages".into(),
            input_bytes: 64,
            price: None,
        };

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
        let ctx = RecordContext {
            provider: "anthropic".into(),
            group: None,
            agent: "claude".into(),
            caller: None,
            model: Some("claude-sonnet-4-6".into()),
            route: "/v1/messages".into(),
            input_bytes: 128,
            price: None,
        };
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
}
