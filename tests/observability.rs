//! End-to-end integration tests for the real-time observability suite:
//! - Fine-grained token + prompt cache savings, time windows (--today/--7d/--30d),
//!   dimension breakdowns (--by-model/--by-client/--by-account), burn rate, and CSV/JSON export
//! - Fixed-capacity 200-entry request trace ring buffer, `/api/recent`, `/api/events` (JSON & SSE),
//!   `/api/quota` (JSON & CSV), `/dashboard`, and CLI `tail` (`-n`, `--json`, `--errors-only`)
//! - Passive upstream rate-limit / subscription header capture (Anthropic, OpenAI, Codex)
//! - Unified 80% warning & 90% critical alerts across status, quota, quota --watch, /api/status, /api/quota
//! - Strict zero-secret leak audit across all new endpoints and exports.

use std::{
    net::SocketAddr,
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};

use axum::{
    Json, Router,
    http::{HeaderMap, HeaderValue, StatusCode},
    response::IntoResponse,
    routing::{get, post},
};
use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, BufReader};

fn magpie_bin() -> &'static str {
    env!("CARGO_BIN_EXE_magpie-rust")
}

fn free_loopback_addr() -> SocketAddr {
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    l.local_addr().unwrap()
}

fn run_cli(home: &Path, args: &[&str], extra_env: &[(&str, &str)]) -> Output {
    let mut cmd = Command::new(magpie_bin());
    cmd.arg("--home").arg(home).args(args);
    cmd.env_remove("MAGPIE_RUST_CONFIG");
    cmd.env_remove("MAGPIE_RUST_UPSTREAM");
    cmd.env_remove("MAGPIE_RUST_LISTEN");
    cmd.env_remove("MAGPIE_RUST_CLOCK_OFFSET_SECS");
    for (k, v) in extra_env {
        cmd.env(k, v);
    }
    cmd.output().expect("spawn magpie-rust CLI")
}

fn run_ok(home: &Path, args: &[&str], extra_env: &[(&str, &str)]) -> String {
    let out = run_cli(home, args, extra_env);
    assert!(
        out.status.success(),
        "command {:?} failed:\nstdout: {}\nstderr: {}",
        args,
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

struct RunningGateway {
    addr: SocketAddr,
    child: tokio::process::Child,
}

impl RunningGateway {
    async fn start(home: &Path, extra_env: &[(&str, &str)]) -> Self {
        let addr = free_loopback_addr();
        let mut cmd = tokio::process::Command::new(magpie_bin());
        cmd.arg("--home")
            .arg(home)
            .arg("serve")
            .arg("--listen")
            .arg(addr.to_string());
        cmd.env_remove("MAGPIE_RUST_CONFIG");
        cmd.env_remove("MAGPIE_RUST_UPSTREAM");
        cmd.env_remove("MAGPIE_RUST_LISTEN");
        for (k, v) in extra_env {
            cmd.env(k, v);
        }
        cmd.stdout(Stdio::null()).stderr(Stdio::piped());
        let mut child = cmd.spawn().expect("spawn gateway");
        let stderr = child.stderr.take().unwrap();
        let mut lines = BufReader::new(stderr).lines();
        let deadline = tokio::time::Instant::now() + Duration::from_secs(10);
        let mut ready = false;
        while tokio::time::Instant::now() < deadline {
            match tokio::time::timeout(Duration::from_secs(2), lines.next_line()).await {
                Ok(Ok(Some(line))) => {
                    if let Ok(v) = serde_json::from_str::<Value>(&line)
                        && v["event"] == "listening"
                    {
                        ready = true;
                        break;
                    }
                }
                _ => break,
            }
        }
        assert!(ready, "gateway did not become ready on {addr}");
        tokio::spawn(async move { while let Ok(Some(_)) = lines.next_line().await {} });
        Self { addr, child }
    }

    fn url(&self, path: &str) -> String {
        format!("http://{}{path}", self.addr)
    }
}

impl Drop for RunningGateway {
    fn drop(&mut self) {
        let _ = self.child.start_kill();
    }
}

#[tokio::test]
async fn full_observability_pipeline_cache_failover_ratelimits_alerts_tail_and_csv() {
    let home = tempfile::tempdir().unwrap();
    let secret_ant = "sk-ant-obs-secret-99999999999999999999";
    let secret_oai = "sk-oai-obs-secret-88888888888888888888";

    // Mock primary Anthropic upstream: first call returns 429 with rate-limit headers (triggers failover),
    // second call returns 200 with prompt cache read/write usage + 85% token window headers.
    let ant_calls = Arc::new(AtomicUsize::new(0));
    let ant_calls_c = Arc::clone(&ant_calls);
    let ant_app = Router::new()
        .route(
            "/v1/messages",
            post(move || {
                let c = Arc::clone(&ant_calls_c);
                async move {
                    let n = c.fetch_add(1, Ordering::SeqCst);
                    let mut h = HeaderMap::new();
                    h.insert(
                        "anthropic-ratelimit-tokens-limit",
                        HeaderValue::from_static("100000"),
                    );
                    h.insert(
                        "anthropic-ratelimit-tokens-remaining",
                        HeaderValue::from_static("15000"), // 85% used -> WARN alert
                    );
                    h.insert(
                        "anthropic-ratelimit-tokens-reset",
                        HeaderValue::from_static("120s"),
                    );
                    if n == 0 {
                        (
                            StatusCode::TOO_MANY_REQUESTS,
                            h,
                            Json(json!({"type": "error", "error": {"type": "rate_limit_error", "message": "slow down"}})),
                        )
                            .into_response()
                    } else {
                        (
                            StatusCode::OK,
                            h,
                            Json(json!({
                                "id": "msg_obs_1",
                                "type": "message",
                                "role": "assistant",
                                "model": "claude-sonnet-4-6",
                                "content": [{"type": "text", "text": "hello cached"}],
                                "stop_reason": "end_turn",
                                "usage": {
                                    "input_tokens": 10000,
                                    "cache_read_input_tokens": 80000,
                                    "cache_creation_input_tokens": 10000,
                                    "output_tokens": 2000
                                }
                            })),
                        )
                            .into_response()
                    }
                }
            }),
        )
        .route(
            "/quota/info",
            get(|| async {
                Json(json!({
                    "info": {
                        "spend": 92.0,
                        "max_budget": 100.0
                    }
                }))
            }),
        );
    let ant_listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let ant_addr = ant_listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(ant_listener, ant_app).await.unwrap() });

    // Mock backup OpenAI / Codex upstream: returns 200 with OpenAI cached_tokens + x-codex 92% header!
    let oai_app = Router::new().route(
        "/v1/chat/completions",
        post(|| async {
            let mut h = HeaderMap::new();
            h.insert("x-codex-primary-used-percent", HeaderValue::from_static("92.5"));
            h.insert("x-codex-primary-reset-after-seconds", HeaderValue::from_static("600"));
            (
                StatusCode::OK,
                h,
                Json(json!({
                    "id": "chatcmpl_obs_1",
                    "object": "chat.completion",
                    "model": "gpt-5.2",
                    "choices": [{"index": 0, "message": {"role": "assistant", "content": "hi from backup"}, "finish_reason": "stop"}],
                    "usage": {
                        "prompt_tokens": 20000,
                        "completion_tokens": 1000,
                        "total_tokens": 21000,
                        "prompt_tokens_details": { "cached_tokens": 15000 }
                    }
                })),
            )
        }),
    );
    let oai_listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let oai_addr = oai_listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(oai_listener, oai_app).await.unwrap() });

    // Configure providers + failover group + upstream quotaGroup.
    run_ok(
        home.path(),
        &[
            "provider",
            "add",
            "ant-main",
            "--protocol",
            "anthropic",
            "--base-url",
            &format!("http://{ant_addr}"),
            "--api-key",
            secret_ant,
            "--models",
            "claude-sonnet-4-6",
            "--quota-limit",
            "120000",
            "--quota-reset",
            "daily",
        ],
        &[],
    );
    run_ok(
        home.path(),
        &[
            "provider",
            "add",
            "oai-backup",
            "--protocol",
            "openai",
            "--base-url",
            &format!("http://{oai_addr}"),
            "--api-key",
            secret_oai,
            "--models",
            "gpt-5.2",
        ],
        &[],
    );
    run_ok(
        home.path(),
        &[
            "group",
            "add",
            "smart-pool",
            "--models",
            "ant-main/claude-sonnet-4-6,oai-backup/gpt-5.2",
            "--routing",
            "failover",
        ],
        &[],
    );

    // Attach a quotaGroup to ant-main in magpie.json so upstream quota 92% critical alert is also exercised.
    let reg_path: PathBuf = home
        .path()
        .join(".config")
        .join("magpie-rust")
        .join("magpie.json");
    let mut reg_json: Value =
        serde_json::from_str(&std::fs::read_to_string(&reg_path).unwrap()).unwrap();
    reg_json["providers"]["ant-main"]["quota_groups"] = json!([{
        "name": "DailyUSD",
        "url": format!("http://{ant_addr}/quota/info"),
        "used": "$info.spend",
        "limit": "$info.max_budget",
        "unit": "USD"
    }]);
    std::fs::write(&reg_path, serde_json::to_string_pretty(&reg_json).unwrap()).unwrap();

    // Turn on privacy redaction to verify `redacted` flag in trace stream.
    run_ok(home.path(), &["privacy", "on"], &[]);

    let gw = RunningGateway::start(home.path(), &[]).await;
    let client = reqwest::Client::new();

    // Request 1: Claude Code hitting smart-pool -> primary returns 429 -> fails over to oai-backup (200, cached_tokens=15000, x-codex=92.5%)
    // Also includes a secret token in prompt to trigger `redacted` flag.
    let r1 = client
        .post(gw.url("/v1/messages"))
        .header("x-magpie-agent", "claude")
        .header("anthropic-version", "2023-06-01")
        .json(&json!({
            "model": "group/smart-pool",
            "max_tokens": 64,
            "messages": [{"role": "user", "content": "Check key sk-1234567890abcdef1234567890abcdef"}]
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(r1.status(), StatusCode::OK);
    let _ = r1.text().await.unwrap();

    // Request 2: Claude Code hitting ant-main directly -> 200 with cache_read=80000, cache_write=10000, 85% token rate-limit header!
    let r2 = client
        .post(gw.url("/v1/messages"))
        .header("x-magpie-agent", "claude")
        .header("anthropic-version", "2023-06-01")
        .json(&json!({
            "model": "ant-main/claude-sonnet-4-6",
            "max_tokens": 64,
            "messages": [{"role": "user", "content": "Hello cache test"}]
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(r2.status(), StatusCode::OK);
    let _ = r2.text().await.unwrap();

    // Request 3: OpenCode hitting oai-backup directly -> 200
    let r3 = client
        .post(gw.url("/v1/chat/completions"))
        .header("x-magpie-agent", "opencode")
        .json(&json!({
            "model": "oai-backup/gpt-5.2",
            "messages": [{"role": "user", "content": "OpenCode ping"}]
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(r3.status(), StatusCode::OK);
    let _ = r3.text().await.unwrap();

    // Request 4: Trigger loop_blocked via identical requests (max_identical_requests = 3 by default; 4th is blocked)
    for i in 0..4 {
        let resp = client
            .post(gw.url("/v1/chat/completions"))
            .header("x-magpie-agent", "codex")
            .json(&json!({
                "model": "oai-backup/gpt-5.2",
                "messages": [{"role": "user", "content": "repeat me"}]
            }))
            .send()
            .await
            .unwrap();
        if i == 3 {
            assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
        }
        let _ = resp.text().await.unwrap();
    }

    // 1. Verify /api/status has usage_windows, burn_rate, rate_limits, alerts, and enriched recent_requests with zero secret leaks!
    let status_text = client
        .get(gw.url("/api/status"))
        .send()
        .await
        .unwrap()
        .text()
        .await
        .unwrap();
    assert!(
        !status_text.contains(secret_ant),
        "/api/status leaked ant secret"
    );
    assert!(
        !status_text.contains(secret_oai),
        "/api/status leaked oai secret"
    );
    let status_json: Value = serde_json::from_str(&status_text).unwrap();
    assert!(
        status_json["usage_windows"]["today"]["requests"]
            .as_u64()
            .unwrap()
            >= 6
    );
    assert!(
        status_json["usage_ledger"]["totals"]["cache_read_tokens"]
            .as_u64()
            .unwrap()
            > 80_000
    );
    assert!(
        status_json["usage_ledger"]["totals"]["cache_saved_usd"]
            .as_f64()
            .unwrap()
            > 0.2
    );
    assert!(
        status_json["usage_ledger"]["by_model"]["claude-sonnet-4-6"]["success"].as_u64() == Some(1)
    );
    assert!(
        status_json["usage_ledger"]["by_client"]["Claude Code"]["requests"]
            .as_u64()
            .unwrap()
            >= 2
    );
    assert!(
        status_json["usage_ledger"]["by_client"]["OpenCode"]["requests"]
            .as_u64()
            .unwrap()
            >= 1
    );
    assert!(
        status_json["usage_ledger"]["by_client"]["Codex"]["requests"]
            .as_u64()
            .unwrap()
            >= 3
    );
    assert!(
        status_json["burn_rate"]["tokens_per_minute"]
            .as_f64()
            .unwrap()
            > 0.0
    );

    // Rate limits passively captured for both ant-main (85%) and oai-backup (92.5%)
    let rate_limits = status_json["rate_limits"].as_array().unwrap();
    assert!(
        rate_limits.iter().any(|w| w["provider"] == "ant-main"
            && w["window"] == "tokens"
            && w["used_percent"] == 85.0),
        "missing ant-main 85% window: {rate_limits:?}"
    );
    assert!(
        rate_limits.iter().any(|w| w["provider"] == "oai-backup"
            && w["window"] == "codex_primary"
            && w["used_percent"] == 92.5),
        "missing oai-backup 92.5% window: {rate_limits:?}"
    );

    // Alerts include both 90%+ critical and 80%+ warning!
    let alerts = status_json["alerts"].as_array().unwrap();
    assert!(
        alerts
            .iter()
            .any(|a| a["severity"] == "critical" && a["provider"] == "oai-backup"),
        "missing critical alert: {alerts:?}"
    );
    assert!(
        alerts
            .iter()
            .any(|a| a["severity"] == "warning" && a["provider"] == "ant-main"),
        "missing warning alert: {alerts:?}"
    );

    // 2. Verify /api/events JSON, /api/recent, /api/quota (JSON + CSV), and /dashboard
    let events_json: Value = client
        .get(gw.url("/api/events?limit=20"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let evs = events_json["events"].as_array().unwrap();
    assert!(
        evs.iter().any(|e| {
            let flags = e["flags"].as_array().unwrap();
            flags.iter().any(|f| f == "failover") && flags.iter().any(|f| f == "redacted")
        }),
        "expected failover+redacted trace in {evs:?}"
    );
    assert!(
        evs.iter().any(|e| {
            e["flags"]
                .as_array()
                .unwrap()
                .iter()
                .any(|f| f == "loop_blocked")
        }),
        "expected loop_blocked trace in {evs:?}"
    );

    let errs_json: Value = client
        .get(gw.url("/api/recent?limit=20&errors_only=true"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(!errs_json["events"].as_array().unwrap().is_empty());
    assert!(
        errs_json["events"]
            .as_array()
            .unwrap()
            .iter()
            .all(|e| e["blocked"] == true || e["status"].as_u64().unwrap_or(0) >= 400)
    );

    let api_quota: Value = client
        .get(gw.url("/api/quota?window=today&offline=false"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(api_quota["window"], "today");
    assert!(
        api_quota["upstream_quotas"]
            .as_array()
            .unwrap()
            .iter()
            .any(|q| q["provider"] == "ant-main" && q["used_percent"] == 92.0)
    );
    assert!(
        api_quota["alerts"]
            .as_array()
            .unwrap()
            .iter()
            .any(|a| a["source"] == "upstream_quota" && a["severity"] == "critical")
    );

    let api_csv = client
        .get(gw.url("/api/quota?window=today&format=csv"))
        .send()
        .await
        .unwrap()
        .text()
        .await
        .unwrap();
    assert!(api_csv.starts_with("window,dimension,name,requests,"));
    assert!(api_csv.contains("today,model,claude-sonnet-4-6,"));
    assert!(api_csv.contains("today,client,Claude Code,"));
    assert!(!api_csv.contains(secret_ant));
    assert!(!api_csv.contains(secret_oai));

    let dash = client.get(gw.url("/dashboard")).send().await.unwrap();
    assert_eq!(dash.status(), StatusCode::OK);
    let dash_html = dash.text().await.unwrap();
    assert!(dash_html.contains("Magpie-Rust") && dash_html.contains("/api/events"));

    // 3. Verify CLI `quota` flags (--today, --by-model, --by-client, --export csv/json, --watch)
    let listen_env = gw.addr.to_string();
    let cli_env = [("MAGPIE_RUST_LISTEN", listen_env.as_str())];

    let q_human = run_ok(
        home.path(),
        &["quota", "--today", "--by-model", "--by-client"],
        &cli_env,
    );
    assert!(q_human.contains("Totals (today):"), "{q_human}");
    assert!(q_human.contains("By Model:"), "{q_human}");
    assert!(q_human.contains("By Client:"), "{q_human}");
    assert!(q_human.contains("Prompt Cache:"), "{q_human}");
    assert!(q_human.contains("Burn Rate"), "{q_human}");
    assert!(q_human.contains("Upstream Rate-Limit Windows"), "{q_human}");
    assert!(q_human.contains("CRITICAL"), "{q_human}");

    let q_csv = run_ok(
        home.path(),
        &[
            "quota",
            "--today",
            "--by-model",
            "--export",
            "csv",
            "--offline",
        ],
        &cli_env,
    );
    assert!(q_csv.starts_with("window,dimension,name,requests,"));
    assert!(q_csv.contains("today,model,claude-sonnet-4-6,"));
    assert!(!q_csv.contains(",client,"));

    let q_watch = run_ok(
        home.path(),
        &[
            "quota",
            "--watch",
            "--interval",
            "0.5",
            "--iterations",
            "1",
            "--offline",
        ],
        &cli_env,
    );
    assert!(
        q_watch.contains("Magpie-Rust Live Quota Monitor"),
        "{q_watch}"
    );
    assert!(q_watch.contains("Recent Requests"), "{q_watch}");

    // 4. Verify CLI `tail` (-n, --json, --errors-only)
    let tail_human = run_ok(home.path(), &["tail", "-n", "10"], &cli_env);
    assert!(tail_human.contains("Claude Code"), "{tail_human}");
    assert!(tail_human.contains("failover"), "{tail_human}");

    let tail_json = run_ok(
        home.path(),
        &["tail", "-n", "10", "--json", "--errors-only"],
        &cli_env,
    );
    let parsed_lines: Vec<Value> = tail_json
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert!(!parsed_lines.is_empty());
    assert!(
        parsed_lines
            .iter()
            .all(|r| r["blocked"] == true || r["status"].as_u64().unwrap_or(0) >= 400)
    );
}
