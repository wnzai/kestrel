//! Read-only local status for dashboards: `GET /api/status`.
//!
//! Only answers peers on a loopback address with a loopback `Host` header, so
//! another machine (or a web page using DNS rebinding) cannot read it. It
//! never includes API keys, request bodies, query strings, or model text.

use std::{
    collections::VecDeque,
    net::SocketAddr,
    sync::{Arc, Mutex},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use axum::{
    Json,
    extract::{ConnectInfo, State},
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
};
use reqwest::Url;
use serde_json::{Value, json};

use crate::Gateway;

/// Requests kept for `recent_requests`, newest last.
pub const RECENT: usize = 200;

/// Marks a response Magpie-Rust produced itself, so the request log can tell a
/// block from an upstream answer.
#[derive(Clone, Copy)]
pub struct Rejected(pub &'static str);

pub struct Entry {
    time_unix_ms: u128,
    method: String,
    path: String,
    status: u16,
    duration_ms: f64,
    reason: Option<&'static str>,
    task: Option<String>,
}

#[derive(Default)]
pub struct Recent(Mutex<VecDeque<Entry>>);

impl Recent {
    pub fn push(
        &self,
        method: &str,
        path: &str,
        status: StatusCode,
        started: Instant,
        reason: Option<&'static str>,
        task: Option<String>,
    ) {
        let mut entries = self.0.lock().expect("request log poisoned");
        if entries.len() == RECENT {
            entries.pop_front();
        }
        entries.push_back(Entry {
            time_unix_ms: now_ms(),
            method: method.to_owned(),
            path: path.to_owned(),
            status: status.as_u16(),
            duration_ms: started.elapsed().as_secs_f64() * 1000.0,
            reason,
            task,
        });
    }

    fn json(&self) -> (Vec<Value>, Value) {
        let entries = self.0.lock().expect("request log poisoned");
        let mut forwarded: Vec<f64> = entries
            .iter()
            .filter(|entry| entry.reason.is_none())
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
            .map(|entry| {
                json!({
                    "time_unix_ms": entry.time_unix_ms,
                    "method": entry.method,
                    "path": entry.path,
                    "status": entry.status,
                    "duration_ms": (entry.duration_ms * 1000.0).round() / 1000.0,
                    "blocked": entry.reason.is_some(),
                    "reason": entry.reason,
                    "task": entry.task,
                })
            })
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
                eprintln!(
                    "{}",
                    json!({
                        "event": "upstream_unreachable",
                        "upstream": upstream.origin().ascii_serialization(),
                        "message": format!(
                            "cannot reach {} ({}). Check --upstream or the configured route.",
                            probe["target"].as_str().unwrap_or_default(),
                            probe["error"].as_str().unwrap_or_default(),
                        ),
                    })
                );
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

pub async fn handler(
    State(state): State<Arc<Gateway>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
) -> Response {
    let registry = state.registry.snapshot();
    let share_active = state.share_enabled(&registry);
    let require_local = state.require_key_local(&registry);
    if !share_active {
        if !peer.ip().is_loopback() || !loopback_host(&headers) {
            return (
                StatusCode::FORBIDDEN,
                Json(json!({"error": {"reason": "status_local_only", "message": "Magpie-Rust: /api/status only answers requests from 127.0.0.1 or ::1 with a localhost Host header."}})),
            )
                .into_response();
        }
    } else if !peer.ip().is_loopback() || require_local {
        let authed = crate::share::extract_caller_key(&headers)
            .and_then(|(raw, _)| crate::share::verify_caller_key(&registry.caller_keys, &raw))
            .is_some();
        if !authed {
            return (
                StatusCode::UNAUTHORIZED,
                Json(json!({"error": {"reason": "invalid_caller_key", "message": "Magpie-Rust: /api/status requires a valid caller key when LAN sharing is enabled. Create one with `magpie-rust key add <name>`."}})),
            )
                .into_response();
        }
    } else if !loopback_host(&headers) {
        return (
            StatusCode::FORBIDDEN,
            Json(json!({"error": {"reason": "status_local_only", "message": "Magpie-Rust: /api/status refused non-loopback Host header."}})),
        )
            .into_response();
    }
    let config = &state.config;
    let (requests, latency) = state.requests.json();
    let upstreams: Vec<_> = state
        .health
        .iter()
        .zip(config.targets(None))
        .map(|(h, url)| {
            let mut value = h.json();
            value["url"] = json!(url.as_str());
            value
        })
        .collect();
    let history = state.history.lock().unwrap();
    let body = json!({
        "pid":std::process::id(),
        "upstreams":upstreams,
        "current_upstream":history.current,
        "gate": state.gate.as_ref().map(|rx|rx.borrow().mode),
        "failover_count":history.count,
        "failovers":history.events,
        "version": env!("CARGO_PKG_VERSION"),
        "uptime_s": state.started.elapsed().as_secs(),
        "config": {
            "listen": state.listen.to_string(),
            "upstream": config.upstream.as_str(),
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
        "providers": registry.providers_public_json(),
        "groups": registry.groups_public_json(),
        "profiles": registry.profiles_public_json(),
        "active_profile": registry.active_profile,
        "agent_routes": registry.agent_routes,
        "usage_ledger": state.usage_ledger.status_json(),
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

#[cfg(test)]
mod tests {
    use super::loopback_host;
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
}
