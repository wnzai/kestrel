//! Read-only local status, quota, live request trace ring buffer, SSE events,
//! and built-in local dashboard:
//! - `GET /api/status`
//! - `GET /api/quota` (`?window=today|7d|30d|all&format=json|csv&offline=true|false`)
//! - `GET /api/recent` (`?limit=20&after=<seq>&errors_only=true`)
//! - `GET /api/events` (SSE stream when `Accept: text/event-stream` or `?stream=true`, else JSON)
//! - `GET /dashboard`
//!
//! All endpoints enforce the exact same loopback + Host + LAN caller-key rules.
//! Never exposes API keys, OAuth tokens, request/response bodies, or sensitive domains.

use std::{
    collections::VecDeque,
    convert::Infallible,
    io::{self, Write},
    net::SocketAddr,
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering},
    },
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use axum::{
    Json,
    extract::{ConnectInfo, Query, State},
    http::{HeaderMap, StatusCode, header},
    response::{
        Html, IntoResponse, Response,
        sse::{Event, KeepAlive, Sse},
    },
};
use clap::Args;
use futures_util::{Stream, StreamExt};
use reqwest::Url;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tokio::sync::broadcast;

use crate::{
    Gateway,
    ledger::{self, TimeWindow},
    observability, pricing,
};

/// Requests kept in the in-memory ring buffer (`recent_requests` & `/api/events`), newest last.
pub const RECENT: usize = 200;

/// Marks a response Magpie-Rust produced itself, so the request log can tell a
/// block from an upstream answer.
#[derive(Clone, Copy)]
pub struct Rejected(pub &'static str);

/// Marker inserted on a `Response` when `proxy()` already created a ring-buffer
/// trace entry (so `logged_proxy()` won't double-insert).
#[derive(Clone, Copy)]
pub struct TraceRecorded;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TraceEntry {
    pub seq: u64,
    pub time_unix_ms: u128,
    pub method: String,
    pub path: String,
    pub client: String,
    pub agent: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_model: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub routed_model: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    pub status: u16,
    pub ttfb_ms: f64,
    pub duration_ms: f64,
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub cache_read_tokens: u64,
    pub cache_write_tokens: u64,
    pub cost_usd: f64,
    #[serde(default = "default_priced")]
    pub priced: bool,
    pub cache_saved_usd: f64,
    pub blocked: bool,
    #[serde(default)]
    pub reason: Option<String>,
    #[serde(default)]
    pub task: Option<String>,
    #[serde(default)]
    pub flags: Vec<String>,
}

fn default_priced() -> bool {
    true
}

impl TraceEntry {
    pub fn is_error(&self) -> bool {
        self.status >= 400 || self.blocked || self.flags.iter().any(|f| f == "incomplete_stream")
    }
}

pub struct TraceStart {
    pub method: String,
    pub path: String,
    pub client: String,
    pub agent: String,
    pub request_model: Option<String>,
    pub provider: Option<String>,
    pub routed_model: Option<String>,
    pub account: Option<String>,
    pub group: Option<String>,
    pub status: u16,
    pub ttfb_ms: f64,
    pub reason: Option<&'static str>,
    pub task: Option<String>,
    pub flags: Vec<String>,
}

pub struct TraceCompletion {
    pub duration_ms: f64,
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub cache_read_tokens: u64,
    pub cache_write_tokens: u64,
    pub cost_usd: f64,
    pub priced: bool,
    pub cache_saved_usd: f64,
    pub incomplete_stream: bool,
}

pub struct Recent {
    entries: Mutex<VecDeque<TraceEntry>>,
    next_seq: AtomicU64,
    tx: broadcast::Sender<TraceEntry>,
}

impl Default for Recent {
    fn default() -> Self {
        let (tx, _) = broadcast::channel(128);
        Self {
            entries: Mutex::new(VecDeque::with_capacity(RECENT)),
            next_seq: AtomicU64::new(1),
            tx,
        }
    }
}

fn round3(v: f64) -> f64 {
    (v * 1000.0).round() / 1000.0
}

pub fn flags_for_rejection(reason: Option<&str>) -> Vec<String> {
    let mut flags = Vec::new();
    match reason {
        Some(
            "request_bytes_exceeded"
            | "task_requests_exceeded"
            | "task_input_bytes_exceeded"
            | "caller_daily_tokens_exceeded"
            | "caller_monthly_usd_exceeded",
        ) => flags.push("budget_blocked".to_owned()),
        Some("duplicate_request" | "duplicate_tracker_capacity") => {
            flags.push("loop_blocked".to_owned())
        }
        _ => {}
    }
    flags
}

impl Recent {
    /// Inserts a request trace into the ring buffer. If `broadcast_now` is true
    /// (for non-streaming / rejected requests), notifies SSE subscribers immediately.
    pub fn push_trace(&self, start: TraceStart, broadcast_now: bool) -> u64 {
        let seq = self.next_seq.fetch_add(1, Ordering::Relaxed);
        let ttfb = round3(start.ttfb_ms);
        let entry = TraceEntry {
            seq,
            time_unix_ms: now_ms(),
            method: start.method,
            path: start.path,
            client: start.client,
            agent: start.agent,
            request_model: start.request_model,
            provider: start.provider,
            routed_model: start.routed_model,
            account: start.account,
            group: start.group,
            status: start.status,
            ttfb_ms: ttfb,
            duration_ms: ttfb,
            input_tokens: 0,
            output_tokens: 0,
            cache_read_tokens: 0,
            cache_write_tokens: 0,
            cost_usd: 0.0,
            priced: true,
            cache_saved_usd: 0.0,
            blocked: start.reason.is_some(),
            reason: start.reason.map(str::to_owned),
            task: start.task,
            flags: start.flags,
        };
        let mut entries = self.entries.lock().expect("request log poisoned");
        if entries.len() == RECENT {
            entries.pop_front();
        }
        entries.push_back(entry.clone());
        drop(entries);
        if broadcast_now {
            let _ = self.tx.send(entry);
        }
        seq
    }

    /// Updates an existing ring-buffer trace when its response stream finishes,
    /// then broadcasts the finalized entry to SSE subscribers.
    pub fn complete_trace(&self, seq: u64, completion: TraceCompletion) {
        let mut updated: Option<TraceEntry> = None;
        {
            let mut entries = self.entries.lock().expect("request log poisoned");
            if let Some(entry) = entries.iter_mut().rev().find(|e| e.seq == seq) {
                entry.duration_ms = round3(completion.duration_ms.max(entry.ttfb_ms));
                entry.input_tokens = completion.input_tokens;
                entry.output_tokens = completion.output_tokens;
                entry.cache_read_tokens = completion.cache_read_tokens;
                entry.cache_write_tokens = completion.cache_write_tokens;
                entry.cost_usd = completion.cost_usd;
                entry.priced = completion.priced;
                entry.cache_saved_usd = completion.cache_saved_usd;
                if completion.incomplete_stream
                    && !entry.flags.iter().any(|f| f == "incomplete_stream")
                {
                    entry.flags.push("incomplete_stream".to_owned());
                }
                updated = Some(entry.clone());
            }
        }
        if let Some(entry) = updated {
            let _ = self.tx.send(entry);
        }
    }

    /// Simple fallback push for blocked / rejected / direct responses.
    #[allow(clippy::too_many_arguments)]
    pub fn push(
        &self,
        method: &str,
        path: &str,
        client: &str,
        agent: &str,
        status: StatusCode,
        started: Instant,
        reason: Option<&'static str>,
        task: Option<String>,
    ) {
        let flags = flags_for_rejection(reason);
        self.push_trace(
            TraceStart {
                method: method.to_owned(),
                path: path.to_owned(),
                client: client.to_owned(),
                agent: agent.to_owned(),
                request_model: None,
                provider: None,
                routed_model: None,
                account: None,
                group: None,
                status: status.as_u16(),
                ttfb_ms: started.elapsed().as_secs_f64() * 1000.0,
                reason,
                task,
                flags,
            },
            true,
        );
    }

    pub fn subscribe(&self) -> broadcast::Receiver<TraceEntry> {
        self.tx.subscribe()
    }

    pub fn list(
        &self,
        limit: usize,
        after_seq: Option<u64>,
        errors_only: bool,
    ) -> (Vec<TraceEntry>, u64) {
        let entries = self.entries.lock().expect("request log poisoned");
        let latest_seq = entries.back().map_or(0, |e| e.seq);
        let filtered: Vec<TraceEntry> = entries
            .iter()
            .filter(|e| after_seq.is_none_or(|a| e.seq > a))
            .filter(|e| !errors_only || e.is_error())
            .cloned()
            .collect();
        let take = limit.clamp(1, RECENT);
        let start = filtered.len().saturating_sub(take);
        (filtered[start..].to_vec(), latest_seq)
    }

    fn json(&self) -> (Vec<Value>, Value) {
        let entries = self.entries.lock().expect("request log poisoned");
        let mut forwarded: Vec<f64> = entries
            .iter()
            .filter(|entry| !entry.blocked)
            .map(|entry| entry.duration_ms)
            .collect();
        forwarded.sort_by(f64::total_cmp);
        let pick = |p: f64| {
            (!forwarded.is_empty())
                .then(|| forwarded[((forwarded.len() - 1) as f64 * p).round() as usize])
        };
        let latency = json!({
            "samples": forwarded.len(),
            "p50_ms": pick(0.5),
            "p99_ms": pick(0.99),
        });
        let rows = entries
            .iter()
            .map(|entry| serde_json::to_value(entry).unwrap_or(Value::Null))
            .collect();
        (rows, latency)
    }
}

#[derive(Default)]
pub struct Health(Mutex<Option<Value>>);

impl Health {
    /// Probes the upstream with a TCP connect now and then every 10 s.
    pub async fn watch(self: Arc<Self>, upstream: Url) {
        let mut warned = false;
        loop {
            let probe = probe(&upstream).await;
            let reachable = probe["reachable"] == true;
            if !reachable && !warned {
                crate::paths::write_stderr_line(json!({
                    "event": "upstream_unreachable",
                    "upstream": upstream.origin().ascii_serialization(),
                    "message": format!(
                        "cannot reach {} ({}). Check --upstream or the configured route.",
                        probe["target"].as_str().unwrap_or_default(),
                        probe["error"].as_str().unwrap_or_default(),
                    ),
                }));
            }
            warned = !reachable;
            *self.0.lock().expect("health poisoned") = Some(probe);
            tokio::time::sleep(Duration::from_secs(10)).await;
        }
    }

    fn json(&self) -> Value {
        self.0
            .lock()
            .expect("health poisoned")
            .clone()
            .unwrap_or(json!({"reachable": null}))
    }
}

pub async fn probe(upstream: &Url) -> Value {
    let host = upstream
        .host_str()
        .unwrap_or_default()
        .trim_start_matches('[')
        .trim_end_matches(']')
        .to_owned();
    let port = upstream.port_or_known_default().unwrap_or(80);
    let started = Instant::now();
    let connect = tokio::net::TcpStream::connect((host.as_str(), port));
    let error = match tokio::time::timeout(Duration::from_secs(3), connect).await {
        Ok(Ok(_)) => None,
        Ok(Err(err)) => Some(err.to_string()),
        Err(_) => Some("timed out after 3 s".to_owned()),
    };
    json!({
        "reachable": error.is_none(),
        "target": format!("{host}:{port}"),
        "connect_ms": error.is_none().then(|| (started.elapsed().as_secs_f64() * 1e4).round() / 10.0),
        "error": error,
        "checked_unix_ms": now_ms(),
    })
}

fn now_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
}

/// Accepts `127.0.0.1`, `localhost`, and `[::1]`, with or without a port.
fn loopback_host(headers: &HeaderMap) -> bool {
    let Some(host) = headers
        .get(header::HOST)
        .and_then(|value| value.to_str().ok())
    else {
        return true; // HTTP/1.0 without Host cannot be a browser rebinding attack.
    };
    let name = if let Some(rest) = host.strip_prefix('[') {
        rest.split(']').next().unwrap_or_default()
    } else {
        host.rsplit_once(':').map_or(host, |(name, _)| name)
    };
    name.eq_ignore_ascii_case("localhost")
        || name
            .parse::<std::net::IpAddr>()
            .is_ok_and(|ip| ip.is_loopback())
}

fn authorize_management(
    state: &Gateway,
    registry: &crate::registry::Registry,
    peer: SocketAddr,
    headers: &HeaderMap,
    endpoint: &str,
) -> Result<(bool, bool), Response> {
    let share_active = state.share_enabled(registry);
    let require_local = state.require_key_local(registry);
    if !share_active {
        if !peer.ip().is_loopback() || !loopback_host(headers) {
            return Err((
                StatusCode::FORBIDDEN,
                Json(json!({"error": {"reason": "status_local_only", "message": format!("Magpie-Rust: {endpoint} only answers requests from 127.0.0.1 or ::1 with a localhost Host header.")}})),
            )
                .into_response());
        }
    } else if !peer.ip().is_loopback() || require_local {
        let authed = crate::share::extract_caller_key(headers)
            .and_then(|(raw, _)| crate::share::verify_caller_key(&registry.caller_keys, &raw))
            .is_some();
        if !authed {
            return Err((
                StatusCode::UNAUTHORIZED,
                Json(json!({"error": {"reason": "invalid_caller_key", "message": format!("Magpie-Rust: {endpoint} requires a valid caller key when LAN sharing is enabled. Create one with `magpie-rust key add <name>`.")}})),
            )
                .into_response());
        }
    } else if !loopback_host(headers) {
        return Err((
            StatusCode::FORBIDDEN,
            Json(json!({"error": {"reason": "status_local_only", "message": format!("Magpie-Rust: {endpoint} refused non-loopback Host header.")}})),
        )
            .into_response());
    }
    Ok((share_active, require_local))
}

pub fn status_providers(registry: &crate::registry::Registry) -> Vec<Value> {
    let mut providers = registry.providers_public_json();
    for provider in &mut providers {
        provider["base_url"] = json!(
            provider["base_url"]
                .as_str()
                .and_then(|url| Url::parse(url).ok())
                .map(|url| url.origin().ascii_serialization())
        );
        if let Some(obj) = provider.as_object_mut() {
            obj.remove("quota_groups");
        }
    }
    providers
}

pub async fn handler(
    State(state): State<Arc<Gateway>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
) -> Response {
    let registry = state.registry.snapshot();
    let (share_active, require_local) =
        match authorize_management(&state, &registry, peer, &headers, "/api/status") {
            Ok(flags) => flags,
            Err(resp) => return resp,
        };
    let config = &state.config;
    let now = crate::share::now_unix_ms();
    let (requests, latency) = state.requests.json();
    let rate_limits = state.rate_limits.snapshot();
    let cooldowns = state.cooldowns.snapshot();
    let burn_rate = state.usage_ledger.burn_rate(&registry, &[], now);
    let alerts = observability::evaluate_alerts(
        &registry,
        Some(&state.usage_ledger),
        &[],
        &rate_limits,
        now,
    );
    let upstreams: Vec<_> = state
        .health
        .iter()
        .zip(config.targets(None))
        .map(|(h, url)| {
            let mut value = h.json();
            value["url"] = json!(url.origin().ascii_serialization());
            value
        })
        .collect();
    let history = state.history.lock().unwrap();
    let body = json!({
        "pid": std::process::id(),
        "upstreams": upstreams,
        "current_upstream": history.current,
        "gate": state.gate.as_ref().map(|rx| rx.borrow().mode),
        "failover_count": history.count,
        "failovers": history.events,
        "version": env!("CARGO_PKG_VERSION"),
        "uptime_s": state.started.elapsed().as_secs(),
        "config": {
            "listen": state.listen.to_string(),
            "upstream": config.upstream.origin().ascii_serialization(),
            "max_request_bytes": config.max_request_bytes,
            "max_task_requests": config.max_task_requests,
            "max_task_input_bytes": config.max_task_input_bytes,
            "duplicate_window_ms": config.duplicate_window_ms,
            "max_identical_requests": config.max_identical_requests,
            "max_attempts": config.max_attempts,
            "retries": config.retries,
        },
        "upstream": state.health[0].json(),
        "latency": latency,
        "tasks": state.tasks.snapshot(config.max_task_requests.into(), config.max_task_input_bytes),
        "recent_requests": requests,
        "providers": status_providers(&registry),
        "groups": registry.groups_public_json(),
        "profiles": registry.profiles_public_json(),
        "active_profile": registry.active_profile,
        "agent_routes": registry.agent_routes,
        "usage_ledger": state.usage_ledger.status_json(),
        "usage_windows": state.usage_ledger.windows_summary_json(now),
        "burn_rate": burn_rate,
        "rate_limits": rate_limits,
        "cooldowns": cooldowns,
        "alerts": alerts,
        "sessions": state.sessions.stats_json(),
        "privacy": state.privacy.stats_json(state.privacy_enabled(&registry)),
        "share": {
            "enabled": share_active,
            "require_key_local": require_local,
            "caller_keys": registry.caller_keys.len(),
        },
    });
    ([(header::CACHE_CONTROL, "no-store")], Json(body)).into_response()
}

#[derive(Debug, Deserialize, Default)]
pub struct QuotaQuery {
    pub window: Option<String>,
    pub format: Option<String>,
    pub offline: Option<bool>,
}

pub async fn quota_handler(
    State(state): State<Arc<Gateway>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(query): Query<QuotaQuery>,
) -> Response {
    let registry = state.registry.snapshot();
    if let Err(resp) = authorize_management(&state, &registry, peer, &headers, "/api/quota") {
        return resp;
    }
    let window = TimeWindow::from_query(query.window.as_deref());
    let now = crate::share::now_unix_ms();
    let snap = state.usage_ledger.window_snapshot(window, now);

    if query
        .format
        .as_deref()
        .is_some_and(|f| f.eq_ignore_ascii_case("csv"))
    {
        let csv = ledger::export_csv(window, &snap, false, false, false);
        return (
            [
                (header::CONTENT_TYPE, "text/csv; charset=utf-8"),
                (header::CACHE_CONTROL, "no-store"),
                (
                    header::CONTENT_DISPOSITION,
                    "attachment; filename=\"magpie-rust-quota.csv\"",
                ),
            ],
            csv,
        )
            .into_response();
    }

    let upstream_quotas = if query.offline.unwrap_or(true) {
        Vec::new()
    } else {
        let reg_clone = (*registry).clone();
        tokio::task::spawn_blocking(move || crate::upstream_quota::fetch_all(&reg_clone))
            .await
            .unwrap_or_default()
    };
    let rate_limits = state.rate_limits.snapshot();
    let cooldowns = state.cooldowns.snapshot();
    let burn_rate = state
        .usage_ledger
        .burn_rate(&registry, &upstream_quotas, now);
    let alerts = observability::evaluate_alerts(
        &registry,
        Some(&state.usage_ledger),
        &upstream_quotas,
        &rate_limits,
        now,
    );
    let body = json!({
        "window": window.as_str(),
        "totals": ledger::bucket_with_cache_metrics(&snap.totals),
        "by_provider": snap.by_provider,
        "by_group": snap.by_group,
        "by_agent": snap.by_agent,
        "by_model": snap.by_model,
        "by_client": snap.by_client,
        "by_account": snap.by_account,
        "by_target": snap.by_target,
        "by_caller": snap.by_caller,
        "cache": ledger::cache_summary_json(&snap.totals),
        "windows": state.usage_ledger.windows_summary_json(now),
        "burn_rate": burn_rate,
        "upstream_quotas": upstream_quotas,
        "rate_limits": rate_limits,
        "cooldowns": cooldowns,
        "alerts": alerts,
    });
    ([(header::CACHE_CONTROL, "no-store")], Json(body)).into_response()
}

#[derive(Debug, Deserialize, Default)]
pub struct EventsQuery {
    pub limit: Option<usize>,
    pub after: Option<u64>,
    pub errors_only: Option<bool>,
    pub stream: Option<bool>,
    pub follow: Option<bool>,
}

pub async fn recent_handler(
    State(state): State<Arc<Gateway>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(query): Query<EventsQuery>,
) -> Response {
    let registry = state.registry.snapshot();
    if let Err(resp) = authorize_management(&state, &registry, peer, &headers, "/api/recent") {
        return resp;
    }
    let limit = query.limit.unwrap_or(20);
    let errors_only = query.errors_only.unwrap_or(false);
    let (events, latest_seq) = state.requests.list(limit, query.after, errors_only);
    (
        [(header::CACHE_CONTROL, "no-store")],
        Json(json!({
            "events": events,
            "latest_seq": latest_seq,
            "capacity": RECENT,
        })),
    )
        .into_response()
}

pub async fn events_handler(
    State(state): State<Arc<Gateway>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(query): Query<EventsQuery>,
) -> Response {
    let registry = state.registry.snapshot();
    if let Err(resp) = authorize_management(&state, &registry, peer, &headers, "/api/events") {
        return resp;
    }
    let wants_sse = query.stream.unwrap_or(false)
        || query.follow.unwrap_or(false)
        || headers
            .get(header::ACCEPT)
            .and_then(|v| v.to_str().ok())
            .is_some_and(|v| v.contains("text/event-stream"));
    let limit = query.limit.unwrap_or(20);
    let errors_only = query.errors_only.unwrap_or(false);
    if !wants_sse {
        let (events, latest_seq) = state.requests.list(limit, query.after, errors_only);
        return (
            [(header::CACHE_CONTROL, "no-store")],
            Json(json!({
                "events": events,
                "latest_seq": latest_seq,
                "capacity": RECENT,
            })),
        )
            .into_response();
    }

    let rx = state.requests.subscribe();
    let (initial, _) = state.requests.list(limit, query.after, errors_only);
    let stream = sse_trace_stream(initial, rx, errors_only);
    Sse::new(stream)
        .keep_alive(
            KeepAlive::new()
                .interval(Duration::from_secs(15))
                .text("keep-alive"),
        )
        .into_response()
}

fn sse_trace_stream(
    initial: Vec<TraceEntry>,
    mut rx: broadcast::Receiver<TraceEntry>,
    errors_only: bool,
) -> impl Stream<Item = Result<Event, Infallible>> + Send + 'static {
    async_stream::stream! {
        for entry in initial {
            if let Ok(data) = serde_json::to_string(&entry) {
                yield Ok(Event::default().event("request").id(entry.seq.to_string()).data(data));
            }
        }
        loop {
            match rx.recv().await {
                Ok(entry) => {
                    if errors_only && !entry.is_error() {
                        continue;
                    }
                    if let Ok(data) = serde_json::to_string(&entry) {
                        yield Ok(Event::default().event("request").id(entry.seq.to_string()).data(data));
                    }
                }
                Err(broadcast::error::RecvError::Lagged(_)) => continue,
                Err(broadcast::error::RecvError::Closed) => break,
            }
        }
    }
}

pub async fn dashboard_handler(
    State(state): State<Arc<Gateway>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
) -> Response {
    let registry = state.registry.snapshot();
    if let Err(resp) = authorize_management(&state, &registry, peer, &headers, "/dashboard") {
        return resp;
    }
    (
        [(header::CACHE_CONTROL, "no-store")],
        Html(crate::dashboard_html::DASHBOARD_HTML),
    )
        .into_response()
}

// ---------- CLI `magpie-rust tail` & Trace Line Formatting ----------

#[derive(Debug, Clone, Args)]
pub struct TailArgs {
    /// Number of recent requests to display initially (default 20, max 200 live or 1000 offline).
    #[arg(short = 'n', long = "lines", default_value_t = 20)]
    pub lines: usize,
    /// Follow live requests in real time via SSE (`/api/events`).
    #[arg(short = 'f', long)]
    pub follow: bool,
    /// Emit one JSON object per line (NDJSON).
    #[arg(long)]
    pub json: bool,
    /// Show only error, blocked, or incomplete-stream requests.
    #[arg(long)]
    pub errors_only: bool,
}

fn format_hms_utc(unix_ms: u128) -> String {
    let secs = (unix_ms / 1_000) % 86_400;
    let h = secs / 3_600;
    let m = (secs % 3_600) / 60;
    let s = secs % 60;
    format!("{h:02}:{m:02}:{s:02} UTC")
}

/// Formats a single trace JSON object as a compact, scannable terminal line.
pub fn format_trace_line(row: &Value) -> String {
    let ts = row["time_unix_ms"].as_u64().map(u128::from).unwrap_or(0);
    let time = format_hms_utc(ts);
    let client = row["client"]
        .as_str()
        .filter(|s| !s.is_empty())
        .or_else(|| row["agent"].as_str())
        .unwrap_or("Generic");
    let req_model = row["request_model"].as_str();
    let provider = row["provider"].as_str();
    let routed_model = row["routed_model"].as_str();
    let account = row["account"].as_str();
    let target = match (provider, routed_model) {
        (Some(p), Some(m)) => format!("{p}/{m}"),
        (Some(p), None) => p.to_owned(),
        _ => row["path"].as_str().unwrap_or("/").to_owned(),
    };
    let mut route_desc = match req_model {
        Some(rm) if routed_model != Some(rm) && rm != target => format!("{rm} -> {target}"),
        _ => target,
    };
    if let Some(account) = account {
        route_desc.push_str(&format!("({account})"));
    }
    let status = row["status"].as_u64().unwrap_or(0);
    let ttfb = row["ttfb_ms"].as_f64();
    let dur = row["duration_ms"].as_f64().unwrap_or(0.0);
    let timing = match ttfb {
        Some(t) if (dur - t).abs() >= 1.0 => format!("{t:.0}ms/{dur:.0}ms"),
        _ => format!("{dur:.0}ms"),
    };
    let in_t = row["input_tokens"].as_u64().unwrap_or(0);
    let out_t = row["output_tokens"].as_u64().unwrap_or(0);
    let cache_r = row["cache_read_tokens"].as_u64().unwrap_or(0);
    let cost = row["cost_usd"].as_f64().unwrap_or(0.0);
    let mut flags: Vec<&str> = row["flags"]
        .as_array()
        .map(|arr| arr.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    if let Some(reason) = row["reason"].as_str().filter(|s| !s.is_empty())
        && !flags.contains(&reason)
    {
        flags.push(reason);
    }
    let flags_str = if flags.is_empty() {
        String::new()
    } else {
        format!("  [{}]", flags.join(","))
    };
    let tok_part = if in_t > 0 || out_t > 0 || cache_r > 0 {
        if cache_r > 0 {
            format!(
                "  in:{} out:{} cache:{}",
                observability::format_tokens_short(in_t),
                observability::format_tokens_short(out_t),
                observability::format_tokens_short(cache_r),
            )
        } else {
            format!(
                "  in:{} out:{}",
                observability::format_tokens_short(in_t),
                observability::format_tokens_short(out_t),
            )
        }
    } else {
        String::new()
    };
    let cost_part = if row["priced"] == false {
        "  Unpriced".to_owned()
    } else if cost > 0.0 {
        format!("  {}", pricing::format_usd(cost))
    } else {
        String::new()
    };
    format!(
        "{time}  {client:<11}  {route_desc:<34}  {status:>3}  {timing:>11}{tok_part}{cost_part}{flags_str}"
    )
}

fn emit_trace_value(row: &Value, as_json: bool) {
    let mut out = io::stdout().lock();
    if as_json {
        if let Ok(line) = serde_json::to_string(row) {
            let _ = writeln!(out, "{line}");
        }
    } else {
        let _ = writeln!(out, "{}", format_trace_line(row));
    }
    let _ = out.flush();
}

pub fn run_tail(args: TailArgs) -> Result<(), String> {
    let limit = args.lines.clamp(1, RECENT);
    let probe_addr = ledger::local_gateway_probe_addr();
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| e.to_string())?;

    if let Some(addr) = probe_addr {
        let res = rt.block_on(async {
            if args.follow {
                let client = reqwest::Client::builder()
                    .no_proxy()
                    .redirect(reqwest::redirect::Policy::none())
                    .connect_timeout(Duration::from_secs(3))
                    .build()
                    .map_err(|e| e.to_string())?;
                let url = format!(
                    "http://{addr}/api/events?stream=true&limit={limit}&errors_only={}",
                    args.errors_only
                );
                let resp = client
                    .get(&url)
                    .header(header::ACCEPT, "text/event-stream")
                    .send()
                    .await
                    .map_err(|_| {
                        format!(
                            "gateway is not reachable at http://{addr}. Start it with `magpie-rust up`."
                        )
                    })?;
                if !resp.status().is_success() {
                    return Err(format!(
                        "/api/events returned HTTP {} (if LAN sharing requires a local key, query with a caller key)",
                        resp.status().as_u16()
                    ));
                }
                let mut stream = resp.bytes_stream();
                let mut buf = String::new();
                while let Some(item) = stream.next().await {
                    let chunk = item.map_err(|e| e.to_string())?;
                    buf.push_str(&String::from_utf8_lossy(&chunk));
                    while let Some(pos) = buf.find("\n\n") {
                        let block = buf[..pos].to_owned();
                        buf.drain(..pos + 2);
                        for line in block.lines() {
                            if let Some(data) = line.strip_prefix("data:")
                                && let Ok(val) = serde_json::from_str::<Value>(data.trim())
                            {
                                emit_trace_value(&val, args.json);
                            }
                        }
                    }
                }
                Ok::<bool, String>(true)
            } else {
                let client = reqwest::Client::builder()
                    .no_proxy()
                    .redirect(reqwest::redirect::Policy::none())
                    .timeout(Duration::from_millis(800))
                    .build()
                    .map_err(|e| e.to_string())?;
                let url = format!(
                    "http://{addr}/api/events?limit={limit}&errors_only={}",
                    args.errors_only
                );
                let Ok(resp) = client.get(&url).send().await else {
                    return Ok(false);
                };
                if !resp.status().is_success() {
                    return Ok(false);
                }
                let bytes = resp.bytes().await.map_err(|e| e.to_string())?;
                let body: Value = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
                if let Some(events) = body["events"].as_array() {
                    if events.is_empty() && !args.json {
                        println!("No recent requests recorded.");
                    } else {
                        for row in events {
                            emit_trace_value(row, args.json);
                        }
                    }
                    return Ok(true);
                }
                Ok(false)
            }
        })?;
        if res {
            return Ok(());
        }
    }

    if args.follow {
        return Err(
            "gateway is not running. Start it with `magpie-rust up` before using `magpie-rust tail -f`."
                .into(),
        );
    }

    // Offline fallback: read recent persisted usage events from usage.jsonl.
    let jsonl = ledger::ledger_dir().map(|d| d.join("usage.jsonl"));
    let events = jsonl
        .as_deref()
        .map(|p| ledger::load_recent_usage_events(p, args.lines.clamp(1, 1000)))
        .unwrap_or_default();
    let filtered: Vec<_> = events
        .into_iter()
        .filter(|e| !args.errors_only || e.status >= 400 || e.failed)
        .collect();
    if filtered.is_empty() {
        if !args.json {
            println!("No recent requests recorded (gateway stopped).");
        }
        return Ok(());
    }
    for ev in filtered {
        let mut flags = Vec::new();
        if ev.failover {
            flags.push("failover");
        }
        let val = json!({
            "time_unix_ms": ev.time_unix_ms,
            "client": if ev.client.is_empty() { observability::normalize_client(&ev.agent, None) } else { ev.client.as_str() },
            "agent": ev.agent,
            "path": ev.route,
            "request_model": ev.request_model,
            "provider": ev.provider,
            "routed_model": ev.model,
            "account": ev.account,
            "status": ev.status,
            "ttfb_ms": ev.ttfb_ms,
            "duration_ms": ev.duration_ms.unwrap_or(0.0),
            "input_tokens": ev.input_tokens,
            "output_tokens": ev.output_tokens,
            "cache_read_tokens": ev.cache_read_tokens,
            "cache_write_tokens": ev.cache_write_tokens,
            "cost_usd": ev.cost_usd,
            "priced": ev.priced,
            "flags": flags,
        });
        emit_trace_value(&val, args.json);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::{HeaderMap, HeaderValue, header};

    #[test]
    fn only_loopback_host_names_pass() {
        let check = |host: &str| {
            let mut headers = HeaderMap::new();
            headers.insert(header::HOST, HeaderValue::from_str(host).unwrap());
            loopback_host(&headers)
        };
        for ok in [
            "127.0.0.1:8787",
            "localhost",
            "LOCALHOST:1",
            "[::1]:8787",
            "127.1.2.3",
        ] {
            assert!(check(ok), "{ok}");
        }
        for bad in [
            "evil.example",
            "evil.example:8787",
            "10.0.0.1:8787",
            "[2001:db8::1]:80",
            "localhost.evil",
        ] {
            assert!(!check(bad), "{bad}");
        }
    }

    #[test]
    fn ring_buffer_caps_at_200_and_updates_completion_in_place() {
        let recent = Recent::default();
        for i in 0..215u64 {
            let seq = recent.push_trace(
                TraceStart {
                    method: "POST".into(),
                    path: "/v1/messages".into(),
                    client: "Claude Code".into(),
                    agent: "claude".into(),
                    request_model: Some("claude-sonnet-4-6".into()),
                    provider: Some("anthropic".into()),
                    routed_model: Some("claude-sonnet-4-6".into()),
                    account: Some("key1/2".into()),
                    group: None,
                    status: if i % 10 == 0 { 429 } else { 200 },
                    ttfb_ms: 42.0,
                    reason: None,
                    task: None,
                    flags: if i == 214 {
                        vec!["failover".into()]
                    } else {
                        vec![]
                    },
                },
                false,
            );
            recent.complete_trace(
                seq,
                TraceCompletion {
                    duration_ms: 150.0,
                    input_tokens: 1000,
                    output_tokens: 200,
                    cache_read_tokens: 800,
                    cache_write_tokens: 0,
                    cost_usd: 0.005,
                    priced: true,
                    cache_saved_usd: 0.002,
                    incomplete_stream: i == 213,
                },
            );
        }
        let (all, latest) = recent.list(RECENT, None, false);
        assert_eq!(all.len(), RECENT);
        assert_eq!(latest, 215);
        assert_eq!(all.first().unwrap().seq, 16);
        assert_eq!(all.last().unwrap().duration_ms, 150.0);
        assert!(all.last().unwrap().flags.contains(&"failover".to_owned()));

        let (errs, _) = recent.list(RECENT, None, true);
        assert!(
            errs.iter()
                .any(|e| e.seq == 214 && e.flags.contains(&"incomplete_stream".to_owned()))
        );
        assert!(errs.iter().all(|e| e.is_error()));
    }
}
