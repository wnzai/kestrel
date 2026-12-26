//! Regression tests for v0.12.1 audit fixes:
//! 1. Truncated non-streaming JSON responses (`Connection: close` without `Content-Length`
//!    and `Content-Length` mismatch) across Anthropic `/v1/messages?beta=true`, OpenAI
//!    `/v1/chat/completions`, cross-protocol bridges, and failover replay rules.
//! 2. Failover group HTTP 429 + `Retry-After` (delta-seconds, HTTP-date, upper cap)
//!    account cooldown, automatic expiry recovery, all-cooling 429 with shortest
//!    `Retry-After`, and visibility in `/api/status`, `/api/quota`, `status`, and `quota`.
//! 3. Prompt cache read (0.1x) & cache creation (1.25x) discount/surcharge ledger accuracy.

use std::{
    net::SocketAddr,
    path::Path,
    process::{Command, Output, Stdio},
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use axum::{
    Json, Router,
    http::{HeaderMap, HeaderValue, StatusCode},
    response::IntoResponse,
    routing::post,
};
use serde_json::{Value, json};
use tokio::{
    io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader},
    net::TcpListener,
};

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
    async fn start(home: &Path, extra_args: &[&str], extra_env: &[(&str, &str)]) -> Self {
        let addr = free_loopback_addr();
        let mut cmd = tokio::process::Command::new(magpie_bin());
        cmd.arg("--home")
            .arg(home)
            .arg("serve")
            .arg("--listen")
            .arg(addr.to_string())
            .args(extra_args);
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
                Err(_) => continue,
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

/// Raw TCP mock server that writes exact HTTP/1.1 bytes and closes the socket cleanly.
async fn spawn_raw_http_mock(
    responder: impl Fn(usize, &str) -> Vec<u8> + Send + Sync + 'static,
) -> (SocketAddr, Arc<AtomicUsize>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let hits = Arc::new(AtomicUsize::new(0));
    let hits_c = Arc::clone(&hits);
    let responder = Arc::new(responder);
    tokio::spawn(async move {
        while let Ok((mut stream, _)) = listener.accept().await {
            let hits_c = Arc::clone(&hits_c);
            let responder = Arc::clone(&responder);
            tokio::spawn(async move {
                // Read HTTP request headers + body so reqwest finishes sending cleanly.
                let mut buf = Vec::new();
                let mut tmp = [0u8; 4096];
                let mut content_len = 0usize;
                let mut header_end = None;
                loop {
                    match tokio::time::timeout(Duration::from_secs(2), stream.read(&mut tmp)).await
                    {
                        Ok(Ok(0)) | Err(_) => break,
                        Ok(Ok(n)) => {
                            buf.extend_from_slice(&tmp[..n]);
                            if header_end.is_none()
                                && let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n")
                            {
                                header_end = Some(pos + 4);
                                let hdr_str = String::from_utf8_lossy(&buf[..pos]);
                                for line in hdr_str.lines() {
                                    if let Some((k, v)) = line.split_once(':')
                                        && k.eq_ignore_ascii_case("content-length")
                                    {
                                        content_len = v.trim().parse().unwrap_or(0);
                                    }
                                }
                            }
                            if let Some(end) = header_end
                                && buf.len() >= end + content_len
                            {
                                break;
                            }
                        }
                        Ok(Err(_)) => break,
                    }
                }
                // The health checker opens a TCP connection without sending HTTP.
                if header_end.is_none() {
                    return;
                }
                let req_text = String::from_utf8_lossy(&buf);
                let n = hits_c.fetch_add(1, Ordering::SeqCst);
                let reply = responder(n, &req_text);
                let _ = stream.write_all(&reply).await;
                let _ = stream.shutdown().await;
            });
        }
    });
    (addr, hits)
}

fn format_imf_fixdate(unix_secs: u64) -> String {
    // Convert unix timestamp (seconds) to civil date/time (UTC) via Howard Hinnant's algorithm.
    let days = (unix_secs / 86_400) as i64;
    let sod = unix_secs % 86_400;
    let hh = sod / 3_600;
    let mm = (sod % 3_600) / 60;
    let ss = sod % 60;

    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let mut y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    if m <= 2 {
        y += 1;
    }
    // 1970-01-01 was Thursday (index 4).
    let wday = ((days + 4).rem_euclid(7)) as usize;
    let wdays = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
    let months = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    format!(
        "{}, {:02} {} {:04} {:02}:{:02}:{:02} GMT",
        wdays[wday],
        d,
        months[(m - 1) as usize],
        y,
        hh,
        mm,
        ss
    )
}

#[tokio::test]
async fn defect1_truncated_json_connection_close_and_content_length_all_paths() {
    let home = tempfile::tempdir().unwrap();

    // Raw mock returning truncated JSON with `Connection: close` (NO Content-Length),
    // or with mismatched `Content-Length` when prompt contains "trunc-cl".
    let (trunc_addr, trunc_hits) = spawn_raw_http_mock(|_, req| {
        if req.contains("trunc-cl") {
            b"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 200\r\nConnection: close\r\n\r\n{\"id\":\"trunc_cl\",\"type\":\"message\"".to_vec()
        } else if req.contains("ok-once") {
            let body = r#"{"id":"msg_ok","type":"message","role":"assistant","model":"claude-sonnet-4-6","content":[{"type":"text","text":"complete"}],"stop_reason":"end_turn","usage":{"input_tokens":10,"output_tokens":5}}"#;
            format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nConnection: close\r\n\r\n{body}"
            )
            .into_bytes()
        } else {
            b"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nConnection: close\r\n\r\n{\"id\":\"trunc_2\",\"type\":\"message\",\"content\":[{\"type\":\"text\",\"te".to_vec()
        }
    })
    .await;

    // Healthy backup mock serving both Anthropic and OpenAI endpoints.
    let backup_hits = Arc::new(AtomicUsize::new(0));
    let backup_hits_c = Arc::clone(&backup_hits);
    let backup_app = Router::new()
        .route(
            "/v1/messages",
            post({
                let hits = Arc::clone(&backup_hits_c);
                move || {
                    let hits = Arc::clone(&hits);
                    async move {
                        hits.fetch_add(1, Ordering::SeqCst);
                        Json(json!({
                            "id": "msg_bak",
                            "type": "message",
                            "role": "assistant",
                            "model": "claude-sonnet-4-6",
                            "content": [{"type": "text", "text": "from backup"}],
                            "stop_reason": "end_turn",
                            "usage": {"input_tokens": 12, "output_tokens": 6}
                        }))
                    }
                }
            }),
        )
        .route(
            "/v1/chat/completions",
            post({
                let hits = Arc::clone(&backup_hits_c);
                move || {
                    let hits = Arc::clone(&hits);
                    async move {
                        hits.fetch_add(1, Ordering::SeqCst);
                        Json(json!({
                            "id": "chat_bak",
                            "object": "chat.completion",
                            "model": "gpt-5.2",
                            "choices": [{"index": 0, "message": {"role": "assistant", "content": "from backup"}, "finish_reason": "stop"}],
                            "usage": {"prompt_tokens": 14, "completion_tokens": 7, "total_tokens": 21}
                        }))
                    }
                }
            }),
        );
    let backup_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let backup_addr = backup_listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(backup_listener, backup_app).await.unwrap() });

    run_ok(
        home.path(),
        &[
            "provider",
            "add",
            "trunc-ant",
            "--protocol",
            "anthropic",
            "--base-url",
            &format!("http://{trunc_addr}"),
            "--api-key",
            "sk-ant-trunc-test",
            "--models",
            "claude-sonnet-4-6",
        ],
        &[],
    );
    run_ok(
        home.path(),
        &[
            "provider",
            "add",
            "trunc-oai",
            "--protocol",
            "openai",
            "--base-url",
            &format!("http://{trunc_addr}"),
            "--api-key",
            "sk-oai-trunc-test",
            "--models",
            "gpt-5.2",
        ],
        &[],
    );
    run_ok(
        home.path(),
        &[
            "provider",
            "add",
            "bak-ant",
            "--protocol",
            "anthropic",
            "--base-url",
            &format!("http://{backup_addr}"),
            "--api-key",
            "sk-ant-bak-test",
            "--models",
            "claude-sonnet-4-6",
        ],
        &[],
    );
    run_ok(
        home.path(),
        &[
            "group",
            "add",
            "trunc-pool",
            "--models",
            "trunc-ant/claude-sonnet-4-6,bak-ant/claude-sonnet-4-6",
            "--routing",
            "failover",
        ],
        &[],
    );

    // 1) Default gateway (failover_on_5xx OFF): test direct, cross-protocol, and non-retryable POST.
    let gw = RunningGateway::start(home.path(), &[], &[]).await;
    let client = reqwest::Client::new();

    // 1a. Same-protocol Claude `/v1/messages?beta=true` with Connection: close truncated JSON
    let r_ant = client
        .post(gw.url("/v1/messages?beta=true"))
        .header("anthropic-version", "2023-06-01")
        .json(&json!({
            "model": "trunc-ant/claude-sonnet-4-6",
            "max_tokens": 64,
            "messages": [{"role": "user", "content": "repro-ant-close"}]
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(r_ant.status(), StatusCode::BAD_GATEWAY);
    let b_ant: Value = r_ant.json().await.unwrap();
    assert_eq!(b_ant["error"]["code"], "invalid_upstream_json");

    // 1b. Same-protocol Claude `/v1/messages?beta=true` with Content-Length mismatch truncation
    let r_cl = client
        .post(gw.url("/v1/messages?beta=true"))
        .header("anthropic-version", "2023-06-01")
        .json(&json!({
            "model": "trunc-ant/claude-sonnet-4-6",
            "max_tokens": 64,
            "messages": [{"role": "user", "content": "trunc-cl"}]
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(r_cl.status(), StatusCode::BAD_GATEWAY);
    let b_cl: Value = r_cl.json().await.unwrap();
    assert_eq!(b_cl["error"]["code"], "upstream_body_error");

    // 1c. Same-protocol OpenAI `/v1/chat/completions` with Connection: close truncated JSON
    let r_oai = client
        .post(gw.url("/v1/chat/completions"))
        .json(&json!({
            "model": "trunc-oai/gpt-5.2",
            "messages": [{"role": "user", "content": "repro-oai-close"}]
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(r_oai.status(), StatusCode::BAD_GATEWAY);
    let b_oai: Value = r_oai.json().await.unwrap();
    assert_eq!(b_oai["error"]["code"], "invalid_upstream_json");

    // 1d. Cross-protocol Claude `/v1/messages?beta=true` -> OpenAI provider returning truncated JSON
    let r_x1 = client
        .post(gw.url("/v1/messages?beta=true"))
        .header("anthropic-version", "2023-06-01")
        .json(&json!({
            "model": "trunc-oai/gpt-5.2",
            "max_tokens": 64,
            "messages": [{"role": "user", "content": "repro-bridge-m2c"}]
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(r_x1.status(), StatusCode::BAD_GATEWAY);

    // 1e. Cross-protocol OpenAI `/v1/chat/completions` -> Anthropic provider returning truncated JSON
    let r_x2 = client
        .post(gw.url("/v1/chat/completions"))
        .json(&json!({
            "model": "trunc-ant/claude-sonnet-4-6",
            "messages": [{"role": "user", "content": "repro-bridge-c2m"}]
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(r_x2.status(), StatusCode::BAD_GATEWAY);

    // 1f. Group POST without --failover-on-5xx or shared idempotency: MUST NOT replay to backup!
    let r_no_replay = client
        .post(gw.url("/v1/messages?beta=true"))
        .header("anthropic-version", "2023-06-01")
        .json(&json!({
            "model": "group/trunc-pool",
            "max_tokens": 64,
            "messages": [{"role": "user", "content": "repro-no-replay"}]
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(r_no_replay.status(), StatusCode::BAD_GATEWAY);
    assert!(
        r_no_replay
            .headers()
            .get("x-magpie-failover-skipped")
            .and_then(|v| v.to_str().ok())
            .is_some_and(|v| v.contains("invalid_upstream_json")),
        "expected x-magpie-failover-skipped diagnostic"
    );
    assert_eq!(
        backup_hits.load(Ordering::SeqCst),
        0,
        "non-retryable POST must not replay truncated 200 to backup"
    );

    // Check quota ledger: ZERO successes, ZERO tokens (reported or estimated), ZERO cost, 6 errors!
    let st: Value = client
        .get(gw.url("/api/status"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let totals = &st["usage_ledger"]["totals"];
    assert_eq!(totals["requests"], 6, "totals={totals}");
    assert_eq!(totals["success"], 0, "totals={totals}");
    assert_eq!(totals["errors"], 6, "totals={totals}");
    assert_eq!(totals["input_tokens"], 0, "totals={totals}");
    assert_eq!(totals["output_tokens"], 0, "totals={totals}");
    assert_eq!(totals["estimated_input_tokens"], 0, "totals={totals}");
    assert_eq!(totals["estimated_output_tokens"], 0, "totals={totals}");
    assert_eq!(totals["cost_usd"], 0.0, "totals={totals}");

    drop(gw);

    // 2) Retryable gateway (--failover-on-5xx): truncated JSON fails over cleanly,
    //    while a valid JSON 200 succeeds on primary and NEVER forwards to backup!
    let gw_retry = RunningGateway::start(home.path(), &["--failover-on-5xx"], &[]).await;
    let hits_before_ok = trunc_hits.load(Ordering::SeqCst);

    // 2a. Valid JSON 200 on primary -> must succeed without touching backup!
    let r_ok = client
        .post(gw_retry.url("/v1/messages?beta=true"))
        .header("anthropic-version", "2023-06-01")
        .json(&json!({
            "model": "group/trunc-pool",
            "max_tokens": 64,
            "messages": [{"role": "user", "content": "ok-once"}]
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(r_ok.status(), StatusCode::OK);
    assert_eq!(r_ok.headers()["x-magpie-provider"], "trunc-ant");
    let ok_json: Value = r_ok.json().await.unwrap();
    assert_eq!(ok_json["id"], "msg_ok");
    assert_eq!(trunc_hits.load(Ordering::SeqCst), hits_before_ok + 1);
    assert_eq!(
        backup_hits.load(Ordering::SeqCst),
        0,
        "succeeded response must never be forwarded to backup"
    );

    // 2b. Truncated JSON on primary with --failover-on-5xx -> fails over to backup!
    let r_fo = client
        .post(gw_retry.url("/v1/messages?beta=true"))
        .header("anthropic-version", "2023-06-01")
        .json(&json!({
            "model": "group/trunc-pool",
            "max_tokens": 64,
            "messages": [{"role": "user", "content": "repro-retryable-failover"}]
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(r_fo.status(), StatusCode::OK);
    assert_eq!(r_fo.headers()["x-magpie-provider"], "bak-ant");
    let fo_json: Value = r_fo.json().await.unwrap();
    assert_eq!(fo_json["id"], "msg_bak");
    assert_eq!(backup_hits.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn defect2_failover_429_retry_after_cooldown_recovery_and_visibility() {
    let home = tempfile::tempdir().unwrap();

    // Primary account A: returns 429 + Retry-After: 2 until switched to 200.
    let a_hits = Arc::new(AtomicUsize::new(0));
    let a_mode = Arc::new(Mutex::new("429".to_owned()));
    let a_hits_c = Arc::clone(&a_hits);
    let a_mode_c = Arc::clone(&a_mode);
    let a_app = Router::new().route(
        "/v1/messages",
        post(move || {
            let hits = Arc::clone(&a_hits_c);
            let mode = Arc::clone(&a_mode_c);
            async move {
                hits.fetch_add(1, Ordering::SeqCst);
                let cur = mode.lock().unwrap().clone();
                if cur == "429" {
                    let mut h = HeaderMap::new();
                    h.insert("retry-after", HeaderValue::from_static("2"));
                    h.insert("x-ratelimit-limit-requests", HeaderValue::from_static("1"));
                    h.insert("x-ratelimit-remaining-requests", HeaderValue::from_static("0"));
                    h.insert("x-ratelimit-reset-requests", HeaderValue::from_static("2s"));
                    (
                        StatusCode::TOO_MANY_REQUESTS,
                        h,
                        Json(json!({"type": "error", "error": {"type": "rate_limit_error", "message": "acct-a cooling"}})),
                    )
                        .into_response()
                } else {
                    Json(json!({
                        "id": "msg_a_recovered",
                        "type": "message",
                        "role": "assistant",
                        "model": "claude-sonnet-4-6",
                        "content": [{"type": "text", "text": "acct-a back"}],
                        "stop_reason": "end_turn",
                        "usage": {"input_tokens": 10, "output_tokens": 5}
                    }))
                    .into_response()
                }
            }
        }),
    );
    let a_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let a_addr = a_listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(a_listener, a_app).await.unwrap() });

    // Backup account B: always 200.
    let b_hits = Arc::new(AtomicUsize::new(0));
    let b_hits_c = Arc::clone(&b_hits);
    let b_app = Router::new().route(
        "/v1/messages",
        post(move || {
            let hits = Arc::clone(&b_hits_c);
            async move {
                hits.fetch_add(1, Ordering::SeqCst);
                Json(json!({
                    "id": "msg_b_ok",
                    "type": "message",
                    "role": "assistant",
                    "model": "claude-sonnet-4-6",
                    "content": [{"type": "text", "text": "acct-b ok"}],
                    "stop_reason": "end_turn",
                    "usage": {"input_tokens": 10, "output_tokens": 5}
                }))
            }
        }),
    );
    let b_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let b_addr = b_listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(b_listener, b_app).await.unwrap() });

    // Account C: returns 429 with huge Retry-After: 999999 (must be capped at 3600s).
    let c_hits = Arc::new(AtomicUsize::new(0));
    let c_hits_c = Arc::clone(&c_hits);
    let c_app = Router::new().route(
        "/v1/messages",
        post(move || {
            let hits = Arc::clone(&c_hits_c);
            async move {
                hits.fetch_add(1, Ordering::SeqCst);
                let mut h = HeaderMap::new();
                h.insert("retry-after", HeaderValue::from_static("999999"));
                (
                    StatusCode::TOO_MANY_REQUESTS,
                    h,
                    Json(json!({"type": "error", "error": {"type": "rate_limit_error", "message": "acct-c huge"}})),
                )
                    .into_response()
            }
        }),
    );
    let c_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let c_addr = c_listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(c_listener, c_app).await.unwrap() });

    // Account D: returns 429 with HTTP-date Retry-After (~3s in the future).
    let d_hits = Arc::new(AtomicUsize::new(0));
    let d_hits_c = Arc::clone(&d_hits);
    let d_app = Router::new().route(
        "/v1/messages",
        post(move || {
            let hits = Arc::clone(&d_hits_c);
            async move {
                hits.fetch_add(1, Ordering::SeqCst);
                let now_s = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap()
                    .as_secs();
                let http_date = format_imf_fixdate(now_s + 3);
                let mut h = HeaderMap::new();
                h.insert("retry-after", HeaderValue::from_str(&http_date).unwrap());
                (
                    StatusCode::TOO_MANY_REQUESTS,
                    h,
                    Json(json!({"type": "error", "error": {"type": "rate_limit_error", "message": "acct-d http-date"}})),
                )
                    .into_response()
            }
        }),
    );
    let d_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let d_addr = d_listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(d_listener, d_app).await.unwrap() });

    for (name, addr) in [
        ("acct-a", a_addr),
        ("acct-b", b_addr),
        ("acct-c", c_addr),
        ("acct-d", d_addr),
    ] {
        run_ok(
            home.path(),
            &[
                "provider",
                "add",
                name,
                "--protocol",
                "anthropic",
                "--base-url",
                &format!("http://{addr}"),
                "--api-key",
                "sk-ant-cooldown-test",
                "--models",
                "claude-sonnet-4-6",
            ],
            &[],
        );
    }
    run_ok(
        home.path(),
        &[
            "group",
            "add",
            "ab-pool",
            "--models",
            "acct-a/claude-sonnet-4-6,acct-b/claude-sonnet-4-6",
            "--routing",
            "failover",
        ],
        &[],
    );
    run_ok(
        home.path(),
        &[
            "group",
            "add",
            "cd-pool",
            "--models",
            "acct-c/claude-sonnet-4-6,acct-d/claude-sonnet-4-6",
            "--routing",
            "failover",
        ],
        &[],
    );

    let gw = RunningGateway::start(home.path(), &[], &[]).await;
    let client = reqwest::Client::new();

    // 1) Request 1 on ab-pool: hits acct-a (429 Retry-After: 2) -> fails over to acct-b (200).
    let r1 = client
        .post(gw.url("/v1/messages"))
        .header("anthropic-version", "2023-06-01")
        .json(&json!({
            "model": "group/ab-pool",
            "max_tokens": 32,
            "messages": [{"role": "user", "content": "req 1"}]
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(r1.status(), StatusCode::OK);
    assert_eq!(r1.headers()["x-magpie-provider"], "acct-b");
    assert_eq!(a_hits.load(Ordering::SeqCst), 1);
    assert_eq!(b_hits.load(Ordering::SeqCst), 1);
    r1.bytes().await.unwrap();
    let status: Value = client
        .get(gw.url("/api/status"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let today = &status["usage_windows"]["today"];
    assert_eq!(today["client_requests"], 1);
    assert_eq!(today["upstream_attempts"], 2);
    assert_eq!(status["burn_rate"]["samples"], 1);
    assert_eq!(status["burn_rate"]["tokens_per_minute"], 0.0);

    let window = &status["rate_limits"][0];
    assert_eq!(window["provider"], "acct-a");
    assert_eq!(window["used_percent"], 100.0);
    assert!(window["reset_in_seconds"].as_u64().unwrap() > 0);

    // 2) Requests 2 & 3 on ab-pool: acct-a MUST be skipped (still 1 hit!), straight to acct-b!
    for i in 2..=3 {
        let r = client
            .post(gw.url("/v1/messages"))
            .header("anthropic-version", "2023-06-01")
            .json(&json!({
                "model": "group/ab-pool",
                "max_tokens": 32,
                "messages": [{"role": "user", "content": format!("req {i}")}]
            }))
            .send()
            .await
            .unwrap();
        assert_eq!(r.status(), StatusCode::OK);
        assert_eq!(r.headers()["x-magpie-provider"], "acct-b");
        assert!(
            r.headers()
                .get("x-magpie-skipped-targets")
                .and_then(|v| v.to_str().ok())
                .is_some_and(|v| v.contains("acct-a:cooldown_")),
            "expected cooldown skip header"
        );
    }
    assert_eq!(
        a_hits.load(Ordering::SeqCst),
        1,
        "cooling acct-a must not be hit again during cooldown"
    );
    assert_eq!(b_hits.load(Ordering::SeqCst), 3);

    // 3) All accounts cooling (cd-pool: acct-c Retry-After: 999999 capped to 3600, acct-d HTTP-date +3s).
    let r_cd1 = client
        .post(gw.url("/v1/messages"))
        .header("anthropic-version", "2023-06-01")
        .json(&json!({
            "model": "group/cd-pool",
            "max_tokens": 32,
            "messages": [{"role": "user", "content": "cd 1"}]
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(r_cd1.status(), StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(c_hits.load(Ordering::SeqCst), 1);
    assert_eq!(d_hits.load(Ordering::SeqCst), 1);

    // Next request on cd-pool: BOTH cooling -> immediate 429 with shortest Retry-After (from acct-d <= 4s), zero upstream calls!
    let r_cd2 = client
        .post(gw.url("/v1/messages"))
        .header("anthropic-version", "2023-06-01")
        .json(&json!({
            "model": "group/cd-pool",
            "max_tokens": 32,
            "messages": [{"role": "user", "content": "cd 2"}]
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(r_cd2.status(), StatusCode::TOO_MANY_REQUESTS);
    let ra: u64 = r_cd2
        .headers()
        .get("retry-after")
        .expect("missing Retry-After header when all accounts cooling")
        .to_str()
        .unwrap()
        .parse()
        .unwrap();
    assert!(
        (1..=4).contains(&ra),
        "expected shortest Retry-After in 1..=4s, got {ra}"
    );
    let cd2_body: Value = r_cd2.json().await.unwrap();
    assert_eq!(cd2_body["error"]["code"], "all_accounts_in_cooldown");
    assert_eq!(
        c_hits.load(Ordering::SeqCst),
        1,
        "all-cooling request must not hit acct-c"
    );
    assert_eq!(
        d_hits.load(Ordering::SeqCst),
        1,
        "all-cooling request must not hit acct-d"
    );

    // 4) Visibility in /api/status, /api/quota, CLI status, and CLI quota!
    let st: Value = client
        .get(gw.url("/api/status"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let cds = st["cooldowns"].as_array().unwrap();
    assert!(
        cds.iter()
            .any(|c| c["key"] == "acct-a" && c["group"] == "ab-pool"),
        "missing acct-a in /api/status cooldowns: {cds:?}"
    );
    assert!(
        cds.iter()
            .any(|c| c["key"] == "acct-c" && c["retry_after_seconds"] == 3600),
        "acct-c Retry-After must be capped at 3600s: {cds:?}"
    );
    assert!(
        cds.iter()
            .any(|c| c["key"] == "acct-d" && c["remaining_seconds"].as_u64().unwrap_or(99) <= 4),
        "missing acct-d HTTP-date cooldown: {cds:?}"
    );

    let api_q: Value = client
        .get(gw.url("/api/quota"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(
        api_q["cooldowns"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["key"] == "acct-a")
    );

    let listen_env = gw.addr.to_string();
    let cli_env = [("MAGPIE_RUST_LISTEN", listen_env.as_str())];
    let cli_status = run_ok(home.path(), &["status", "--offline"], &cli_env);
    assert!(
        cli_status.contains("Cooldowns:") && cli_status.contains("acct-a"),
        "CLI status must display cooldowns:\n{cli_status}"
    );
    let cli_quota = run_ok(home.path(), &["quota", "--offline"], &cli_env);
    assert!(
        cli_quota.contains("Account Cooldowns") && cli_quota.contains("acct-a"),
        "CLI quota must display cooldowns:\n{cli_quota}"
    );
    let cli_quota_json: Value = serde_json::from_str(&run_ok(
        home.path(),
        &["quota", "--json", "--offline"],
        &cli_env,
    ))
    .unwrap();
    assert!(
        cli_quota_json["cooldowns"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["key"] == "acct-a")
    );

    // 5) Wait for acct-a's 2s cooldown to expire -> automatic recovery back to primary!
    *a_mode.lock().unwrap() = "200".to_owned();
    tokio::time::sleep(Duration::from_millis(2200)).await;
    // Expiry must be visible even without another upstream response.
    for endpoint in ["/api/status", "/api/quota"] {
        let snapshot: Value = client
            .get(gw.url(endpoint))
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        for field in ["cooldowns", "rate_limits", "alerts"] {
            assert!(
                !snapshot[field]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|item| { item["key"] == "acct-a" || item["provider"] == "acct-a" }),
                "{endpoint} retained expired {field}"
            );
        }
    }
    let r_rec = client
        .post(gw.url("/v1/messages"))
        .header("anthropic-version", "2023-06-01")
        .json(&json!({
            "model": "group/ab-pool",
            "max_tokens": 32,
            "messages": [{"role": "user", "content": "after recovery"}]
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(r_rec.status(), StatusCode::OK);
    assert_eq!(
        r_rec.headers()["x-magpie-provider"],
        "acct-a",
        "acct-a must automatically recover after Retry-After expiry"
    );
    assert_eq!(a_hits.load(Ordering::SeqCst), 2);

    let st_after: Value = client
        .get(gw.url("/api/status"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(
        !st_after["cooldowns"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["key"] == "acct-a"),
        "recovered acct-a must be cleared from cooldowns"
    );
}

#[tokio::test]
async fn defect3_cache_read_and_creation_pricing_ledger_exact_math() {
    let home = tempfile::tempdir().unwrap();
    let calls = Arc::new(AtomicUsize::new(0));
    let calls_c = Arc::clone(&calls);

    let ant_app = Router::new().route(
        "/v1/messages",
        post(move || {
            let calls = Arc::clone(&calls_c);
            async move {
                let n = calls.fetch_add(1, Ordering::SeqCst);
                let usage = if n == 0 {
                    // 100k uncached + 800k cache_read (0.1x) + 100k cache_creation (1.25x) = 1M total input; 10k output.
                    // claude-sonnet-4-6 ($3/M in, $15/M out):
                    // actual input = (100k + 80k + 125k)/1M * $3 = $0.915
                    // output = 10k/1M * $15 = $0.150 -> total = $1.065; saved = $3.000 - $0.915 = $2.085
                    json!({
                        "input_tokens": 100_000,
                        "cache_read_input_tokens": 800_000,
                        "cache_creation_input_tokens": 100_000,
                        "output_tokens": 10_000
                    })
                } else {
                    // Pure cache creation (no cache read): 100k uncached + 100k cache_creation = 200k input, 0 output.
                    // actual input = (100k + 125k)/1M * $3 = $0.675; saved = $0.000
                    json!({
                        "input_tokens": 100_000,
                        "cache_creation_input_tokens": 100_000,
                        "output_tokens": 0
                    })
                };
                Json(json!({
                    "id": format!("msg_cache_{n}"),
                    "type": "message",
                    "role": "assistant",
                    "model": "claude-sonnet-4-6",
                    "content": [{"type": "text", "text": "ok"}],
                    "stop_reason": "end_turn",
                    "usage": usage
                }))
            }
        }),
    );
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, ant_app).await.unwrap() });

    run_ok(
        home.path(),
        &[
            "provider",
            "add",
            "anthropic",
            "--protocol",
            "anthropic",
            "--base-url",
            &format!("http://{addr}"),
            "--api-key",
            "sk-ant-cache-test",
            "--models",
            "claude-sonnet-4-6",
        ],
        &[],
    );

    let gw = RunningGateway::start(home.path(), &[], &[]).await;
    let client = reqwest::Client::new();

    for i in 0..2 {
        let r = client
            .post(gw.url("/v1/messages"))
            .header("anthropic-version", "2023-06-01")
            .json(&json!({
                "model": "anthropic/claude-sonnet-4-6",
                "max_tokens": 64,
                "messages": [{"role": "user", "content": format!("cache math {i}")}]
            }))
            .send()
            .await
            .unwrap();
        assert_eq!(r.status(), StatusCode::OK);
        let _ = r.text().await.unwrap();
    }

    let listen_env = gw.addr.to_string();
    let cli_env = [("MAGPIE_RUST_LISTEN", listen_env.as_str())];
    let q: Value = serde_json::from_str(&run_ok(
        home.path(),
        &["quota", "--json", "--offline"],
        &cli_env,
    ))
    .unwrap();
    let totals = &q["totals"];
    assert_eq!(totals["input_tokens"], 1_200_000);
    assert_eq!(totals["output_tokens"], 10_000);
    assert_eq!(totals["cache_read_tokens"], 800_000);
    assert_eq!(totals["cache_write_tokens"], 200_000);

    let expected_cost = 1.065 + 0.675; // $1.740 (vs uncached $3.750)
    let actual_cost = totals["cost_usd"].as_f64().unwrap();
    assert!(
        (actual_cost - expected_cost).abs() < 1e-6,
        "expected discounted cost ${expected_cost}, got ${actual_cost}"
    );
    let expected_saved = 2.085;
    let actual_saved = totals["cache_saved_usd"].as_f64().unwrap();
    assert!(
        (actual_saved - expected_saved).abs() < 1e-6,
        "expected cache_saved_usd ${expected_saved}, got ${actual_saved}"
    );
}

fn gzip_compress(data: &[u8]) -> Vec<u8> {
    use flate2::{Compression, write::GzEncoder};
    use std::io::Write;
    let mut enc = GzEncoder::new(Vec::new(), Compression::default());
    enc.write_all(data).unwrap();
    enc.finish().unwrap()
}

fn deflate_compress(data: &[u8]) -> Vec<u8> {
    use flate2::{Compression, write::ZlibEncoder};
    use std::io::Write;
    let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
    enc.write_all(data).unwrap();
    enc.finish().unwrap()
}

fn brotli_compress(data: &[u8]) -> Vec<u8> {
    use std::io::Write;
    let mut out = Vec::new();
    {
        let mut enc = brotli::CompressorWriter::new(&mut out, 4096, 4, 22);
        enc.write_all(data).unwrap();
    }
    out
}

fn raw_http_response(content_type: &str, encoding: &str, body: &[u8]) -> Vec<u8> {
    let mut out = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: {content_type}\r\nContent-Encoding: {encoding}\r\nConnection: close\r\n\r\n"
    )
    .into_bytes();
    out.extend_from_slice(body);
    out
}

fn raw_no_decompress_client() -> reqwest::Client {
    reqwest::Client::builder()
        .no_proxy()
        .no_gzip()
        .no_deflate()
        .no_brotli()
        .build()
        .unwrap()
}

#[tokio::test]
async fn defect4_compressed_json_gzip_deflate_br_truncated_and_unsupported_all_protocols() {
    let home = tempfile::tempdir().unwrap();

    let ant_valid = serde_json::to_vec(&json!({
        "id": "msg_gz_1",
        "type": "message",
        "role": "assistant",
        "model": "claude-opus-5-5",
        "content": [{"type": "text", "text": "hello compressed anthropic"}],
        "stop_reason": "end_turn",
        "usage": {"input_tokens": 20, "output_tokens": 7}
    }))
    .unwrap();
    let oai_chat_valid = serde_json::to_vec(&json!({
        "id": "chatcmpl_comp_1",
        "object": "chat.completion",
        "model": "gpt-5.2",
        "choices": [{
            "index": 0,
            "message": {"role": "assistant", "content": "hello compressed chat"},
            "finish_reason": "stop"
        }],
        "usage": {"prompt_tokens": 30, "completion_tokens": 10, "total_tokens": 40}
    }))
    .unwrap();
    let oai_resp_valid = serde_json::to_vec(&json!({
        "id": "resp_comp_1",
        "object": "response",
        "status": "completed",
        "model": "gpt-5.2",
        "output": [{
            "id": "msg_1",
            "type": "message",
            "role": "assistant",
            "status": "completed",
            "content": [{"type": "output_text", "text": "hello compressed responses"}]
        }],
        "usage": {"input_tokens": 40, "output_tokens": 12, "total_tokens": 52}
    }))
    .unwrap();

    let (ant_addr, _ant_hits) = spawn_raw_http_mock(move |_, req| {
        if req.contains("case-trunc-gz") {
            let gz = gzip_compress(&ant_valid);
            raw_http_response("application/json", "gzip", &gz[..gz.len() / 2])
        } else if req.contains("case-gz-trunc-json") {
            let gz = gzip_compress(
                br#"{"id":"trunc_gz","type":"message","content":[{"type":"text","te"#,
            );
            raw_http_response("application/json", "gzip", &gz)
        } else if req.contains("case-corrupt-gz") {
            raw_http_response(
                "application/json",
                "gzip",
                b"\x1f\x8b\x08\x00not-a-valid-gzip-stream",
            )
        } else if req.contains("case-unsupported-enc") {
            raw_http_response("application/json", "zstd", b"fake-zstd-payload")
        } else if req.contains("case-deflate") {
            raw_http_response("application/json", "deflate", &deflate_compress(&ant_valid))
        } else if req.contains("case-br") {
            raw_http_response("application/json", "br", &brotli_compress(&ant_valid))
        } else {
            raw_http_response("application/json", "gzip", &gzip_compress(&ant_valid))
        }
    })
    .await;

    let (oai_addr, _oai_hits) = spawn_raw_http_mock(move |_, req| {
        let is_responses = req.starts_with("POST /v1/responses");
        let payload = if is_responses {
            &oai_resp_valid
        } else {
            &oai_chat_valid
        };
        if req.contains("case-trunc-gz") {
            let gz = gzip_compress(payload);
            raw_http_response("application/json", "gzip", &gz[..gz.len() / 2])
        } else if req.contains("case-unsupported-enc") {
            raw_http_response("application/json", "zstd", b"fake-zstd-payload")
        } else if req.contains("case-deflate") {
            raw_http_response("application/json", "deflate", &deflate_compress(payload))
        } else if req.contains("case-br") {
            raw_http_response("application/json", "br", &brotli_compress(payload))
        } else {
            raw_http_response("application/json", "gzip", &gzip_compress(payload))
        }
    })
    .await;

    run_ok(
        home.path(),
        &[
            "provider",
            "add",
            "gz-ant",
            "--protocol",
            "anthropic",
            "--base-url",
            &format!("http://{ant_addr}"),
            "--api-key",
            "sk-ant-gz-test",
            "--models",
            "claude-opus-5-5",
        ],
        &[],
    );
    run_ok(
        home.path(),
        &[
            "provider",
            "add",
            "gz-oai",
            "--protocol",
            "openai",
            "--base-url",
            &format!("http://{oai_addr}"),
            "--api-key",
            "sk-oai-gz-test",
            "--models",
            "gpt-5.2",
        ],
        &[],
    );
    run_ok(
        home.path(),
        &[
            "provider",
            "add",
            "gz-resp",
            "--protocol",
            "openai-responses",
            "--base-url",
            &format!("http://{oai_addr}"),
            "--api-key",
            "sk-resp-gz-test",
            "--models",
            "gpt-5.2",
        ],
        &[],
    );

    let gw = RunningGateway::start(home.path(), &[], &[]).await;
    let client = raw_no_decompress_client();
    let listen_env = gw.addr.to_string();
    let cli_env = [("MAGPIE_RUST_LISTEN", listen_env.as_str())];

    // --- Part A: Complete gzip / deflate / br JSON across all 3 protocols (same-protocol & cross-protocol) ---
    // 1. Exact repro: Claude `/v1/messages?beta=true` same-protocol gzip (usage 20/7 -> $0.000825 on claude-opus-5-5)
    for enc_tag in ["case-gzip", "case-deflate", "case-br"] {
        let r = client
            .post(gw.url("/v1/messages?beta=true"))
            .header("anthropic-version", "2023-06-01")
            .json(&json!({
                "model": "gz-ant/claude-opus-5-5",
                "max_tokens": 32,
                "messages": [{"role": "user", "content": format!("same-ant-{enc_tag}")}]
            }))
            .send()
            .await
            .unwrap();
        assert_eq!(r.status(), StatusCode::OK, "same-ant {enc_tag}");
        assert!(
            r.headers().get("content-encoding").is_none(),
            "gateway must strip content-encoding on decompressed body ({enc_tag})"
        );
        let cl: usize = r
            .headers()
            .get("content-length")
            .expect("content-length must be set")
            .to_str()
            .unwrap()
            .parse()
            .unwrap();
        let body = r.bytes().await.unwrap();
        assert_eq!(
            body.len(),
            cl,
            "content-length must match decompressed body"
        );
        let v: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(v["id"], "msg_gz_1");
        assert_eq!(v["content"][0]["text"], "hello compressed anthropic");
    }

    // 2. Cross-protocol OpenAI `/v1/chat/completions` -> Anthropic gzip
    let r_c2m = client
        .post(gw.url("/v1/chat/completions"))
        .json(&json!({
            "model": "gz-ant/claude-opus-5-5",
            "messages": [{"role": "user", "content": "cross-chat-gzip"}]
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(r_c2m.status(), StatusCode::OK);
    assert!(r_c2m.headers().get("content-encoding").is_none());
    let v_c2m: Value = r_c2m.json().await.unwrap();
    assert_eq!(
        v_c2m["choices"][0]["message"]["content"],
        "hello compressed anthropic"
    );

    // 3. Cross-protocol Codex `/v1/responses` -> Anthropic gzip
    let r_r2m = client
        .post(gw.url("/v1/responses"))
        .json(&json!({
            "model": "gz-ant/claude-opus-5-5",
            "input": "cross-resp-gzip"
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(r_r2m.status(), StatusCode::OK);
    assert!(r_r2m.headers().get("content-encoding").is_none());
    let v_r2m: Value = r_r2m.json().await.unwrap();
    assert_eq!(v_r2m["status"], "completed");

    // Verify exact quota ledger for the 5 Anthropic compressed requests (5 * 20 in, 5 * 7 out, 5 * $0.000825, estimated=false)!
    let q_ant: Value = serde_json::from_str(&run_ok(
        home.path(),
        &["quota", "--json", "--offline"],
        &cli_env,
    ))
    .unwrap();
    let b_ant = &q_ant["by_provider"]["gz-ant"];
    assert_eq!(b_ant["success"], 5, "b_ant={b_ant}");
    assert_eq!(b_ant["errors"], 0, "b_ant={b_ant}");
    assert_eq!(b_ant["input_tokens"], 100, "b_ant={b_ant}");
    assert_eq!(b_ant["output_tokens"], 35, "b_ant={b_ant}");
    assert_eq!(b_ant["estimated"], false, "b_ant={b_ant}");
    let expected_ant_cost = 5.0 * 0.000825;
    assert!(
        (b_ant["cost_usd"].as_f64().unwrap() - expected_ant_cost).abs() < 1e-9,
        "expected ${expected_ant_cost}, got {}",
        b_ant["cost_usd"]
    );

    // 4. Native OpenAI Chat (deflate + br) and Native OpenAI Responses (gzip + br)
    for enc_tag in ["case-deflate", "case-br"] {
        let r = client
            .post(gw.url("/v1/chat/completions"))
            .json(&json!({
                "model": "gz-oai/gpt-5.2",
                "messages": [{"role": "user", "content": format!("native-chat-{enc_tag}")}]
            }))
            .send()
            .await
            .unwrap();
        assert_eq!(r.status(), StatusCode::OK);
        assert!(r.headers().get("content-encoding").is_none());
        let v: Value = r.json().await.unwrap();
        assert_eq!(
            v["choices"][0]["message"]["content"],
            "hello compressed chat"
        );
    }
    for enc_tag in ["case-gzip", "case-br"] {
        let r = client
            .post(gw.url("/v1/responses"))
            .json(&json!({
                "model": "gz-resp/gpt-5.2",
                "input": format!("native-resp-{enc_tag}")
            }))
            .send()
            .await
            .unwrap();
        assert_eq!(r.status(), StatusCode::OK);
        assert!(r.headers().get("content-encoding").is_none());
        let v: Value = r.json().await.unwrap();
        assert_eq!(v["id"], "resp_comp_1");
    }

    // --- Part B: Truncated gzip, corrupt gzip, gzip-of-truncated-JSON, and unsupported encoding ---
    run_ok(home.path(), &["quota", "--reset"], &cli_env);

    // 1) Truncated gzip across all 3 protocol shapes (same-protocol + cross-protocol)
    let r_t1 = client
        .post(gw.url("/v1/messages?beta=true"))
        .header("anthropic-version", "2023-06-01")
        .json(&json!({
            "model": "gz-ant/claude-opus-5-5",
            "max_tokens": 32,
            "messages": [{"role": "user", "content": "case-trunc-gz"}]
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(r_t1.status(), StatusCode::BAD_GATEWAY);

    let r_t2 = client
        .post(gw.url("/v1/chat/completions"))
        .json(&json!({
            "model": "gz-oai/gpt-5.2",
            "messages": [{"role": "user", "content": "case-trunc-gz"}]
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(r_t2.status(), StatusCode::BAD_GATEWAY);

    let r_t3 = client
        .post(gw.url("/v1/responses"))
        .json(&json!({
            "model": "gz-ant/claude-opus-5-5",
            "input": "case-trunc-gz"
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(r_t3.status(), StatusCode::BAD_GATEWAY);

    // 2) Corrupt gzip stream
    let r_bad_gz = client
        .post(gw.url("/v1/messages?beta=true"))
        .header("anthropic-version", "2023-06-01")
        .json(&json!({
            "model": "gz-ant/claude-opus-5-5",
            "max_tokens": 32,
            "messages": [{"role": "user", "content": "case-corrupt-gz"}]
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(r_bad_gz.status(), StatusCode::BAD_GATEWAY);

    // 3) Valid gzip wrapping truncated JSON
    let r_gz_trunc = client
        .post(gw.url("/v1/messages?beta=true"))
        .header("anthropic-version", "2023-06-01")
        .json(&json!({
            "model": "gz-ant/claude-opus-5-5",
            "max_tokens": 32,
            "messages": [{"role": "user", "content": "case-gz-trunc-json"}]
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(r_gz_trunc.status(), StatusCode::BAD_GATEWAY);
    let b_gz_trunc: Value = r_gz_trunc.json().await.unwrap();
    assert_eq!(b_gz_trunc["error"]["code"], "invalid_upstream_json");

    // 4) Unsupported Content-Encoding (`zstd`) across same-protocol & cross-protocol (must return explicit 502, never estimate!)
    let r_u1 = client
        .post(gw.url("/v1/messages?beta=true"))
        .header("anthropic-version", "2023-06-01")
        .json(&json!({
            "model": "gz-ant/claude-opus-5-5",
            "max_tokens": 32,
            "messages": [{"role": "user", "content": "case-unsupported-enc"}]
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(r_u1.status(), StatusCode::BAD_GATEWAY);
    let b_u1: Value = r_u1.json().await.unwrap();
    assert_eq!(b_u1["error"]["code"], "unsupported_content_encoding");

    let r_u2 = client
        .post(gw.url("/v1/chat/completions"))
        .json(&json!({
            "model": "gz-ant/claude-opus-5-5",
            "messages": [{"role": "user", "content": "case-unsupported-enc"}]
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(r_u2.status(), StatusCode::BAD_GATEWAY);

    let r_u3 = client
        .post(gw.url("/v1/responses"))
        .json(&json!({
            "model": "gz-resp/gpt-5.2",
            "input": "case-unsupported-enc"
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(r_u3.status(), StatusCode::BAD_GATEWAY);
    let b_u3: Value = r_u3.json().await.unwrap();
    assert_eq!(b_u3["error"]["code"], "unsupported_content_encoding");

    let q_err: Value = serde_json::from_str(&run_ok(
        home.path(),
        &["quota", "--json", "--offline"],
        &cli_env,
    ))
    .unwrap();
    let tot = &q_err["totals"];
    assert_eq!(tot["requests"], 8, "tot={tot}");
    assert_eq!(tot["success"], 0, "tot={tot}");
    assert_eq!(tot["errors"], 8, "tot={tot}");
    assert_eq!(tot["input_tokens"], 0, "tot={tot}");
    assert_eq!(tot["output_tokens"], 0, "tot={tot}");
    assert_eq!(tot["estimated"], false, "tot={tot}");
    assert_eq!(tot["cost_usd"], 0.0, "tot={tot}");
}

#[tokio::test]
async fn defect4_compressed_sse_gzip_deflate_br_truncated_and_unsupported_all_protocols() {
    let home = tempfile::tempdir().unwrap();

    let ant_sse = concat!(
        "event: message_start\n",
        "data: {\"type\":\"message_start\",\"message\":{\"id\":\"msg_sse_1\",\"type\":\"message\",\"role\":\"assistant\",\"model\":\"claude-opus-5-5\",\"content\":[],\"usage\":{\"input_tokens\":20,\"output_tokens\":1}}}\n\n",
        "event: content_block_start\n",
        "data: {\"type\":\"content_block_start\",\"index\":0,\"content_block\":{\"type\":\"text\",\"text\":\"\"}}\n\n",
        "event: content_block_delta\n",
        "data: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"text_delta\",\"text\":\"hi gz sse\"}}\n\n",
        "event: content_block_stop\n",
        "data: {\"type\":\"content_block_stop\",\"index\":0}\n\n",
        "event: message_delta\n",
        "data: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"end_turn\"},\"usage\":{\"output_tokens\":7}}\n\n",
        "event: message_stop\n",
        "data: {\"type\":\"message_stop\"}\n\n"
    )
    .as_bytes()
    .to_vec();

    let chat_sse = concat!(
        "data: {\"id\":\"chat_sse_1\",\"object\":\"chat.completion.chunk\",\"model\":\"gpt-5.2\",\"choices\":[{\"index\":0,\"delta\":{\"role\":\"assistant\",\"content\":\"hi deflate sse\"},\"finish_reason\":null}]}\n\n",
        "data: {\"id\":\"chat_sse_1\",\"object\":\"chat.completion.chunk\",\"model\":\"gpt-5.2\",\"choices\":[{\"index\":0,\"delta\":{},\"finish_reason\":\"stop\"}],\"usage\":{\"prompt_tokens\":30,\"completion_tokens\":10,\"total_tokens\":40}}\n\n",
        "data: [DONE]\n\n"
    )
    .as_bytes()
    .to_vec();

    let resp_sse = concat!(
        "event: response.created\n",
        "data: {\"type\":\"response.created\",\"response\":{\"id\":\"resp_sse_1\",\"object\":\"response\",\"status\":\"in_progress\",\"model\":\"gpt-5.2\"}}\n\n",
        "event: response.output_item.added\n",
        "data: {\"type\":\"response.output_item.added\",\"output_index\":0,\"item\":{\"id\":\"item_1\",\"type\":\"message\",\"role\":\"assistant\",\"status\":\"in_progress\",\"content\":[]}}\n\n",
        "event: response.output_text.delta\n",
        "data: {\"type\":\"response.output_text.delta\",\"output_index\":0,\"item_id\":\"item_1\",\"delta\":\"hi br sse\"}\n\n",
        "event: response.output_item.done\n",
        "data: {\"type\":\"response.output_item.done\",\"output_index\":0,\"item\":{\"id\":\"item_1\",\"type\":\"message\",\"role\":\"assistant\",\"status\":\"completed\",\"content\":[{\"type\":\"output_text\",\"text\":\"hi br sse\"}]}}\n\n",
        "event: response.completed\n",
        "data: {\"type\":\"response.completed\",\"response\":{\"id\":\"resp_sse_1\",\"object\":\"response\",\"status\":\"completed\",\"model\":\"gpt-5.2\",\"output\":[{\"id\":\"item_1\",\"type\":\"message\",\"role\":\"assistant\",\"status\":\"completed\",\"content\":[{\"type\":\"output_text\",\"text\":\"hi br sse\"}]}],\"usage\":{\"input_tokens\":40,\"output_tokens\":12,\"total_tokens\":52}}}\n\n"
    )
    .as_bytes()
    .to_vec();

    let (sse_addr, _) = spawn_raw_http_mock(move |_, req| {
        let is_messages = req.starts_with("POST /v1/messages");
        let is_responses = req.starts_with("POST /v1/responses");
        let payload = if is_messages {
            &ant_sse
        } else if is_responses {
            &resp_sse
        } else {
            &chat_sse
        };
        if req.contains("case-trunc-gz-sse") {
            let gz = gzip_compress(payload);
            raw_http_response("text/event-stream", "gzip", &gz[..gz.len() / 2])
        } else if req.contains("case-unsupported-sse") {
            raw_http_response("text/event-stream", "zstd", b"fake-zstd-sse")
        } else if req.contains("case-mixed-sse") {
            raw_http_response(
                "text/event-stream",
                "x-gzip, Br",
                &brotli_compress(&gzip_compress(payload)),
            )
        } else if req.contains("case-deflate") {
            raw_http_response("text/event-stream", "deflate", &deflate_compress(payload))
        } else if req.contains("case-br") {
            raw_http_response("text/event-stream", "br", &brotli_compress(payload))
        } else {
            raw_http_response("text/event-stream", "gzip", &gzip_compress(payload))
        }
    })
    .await;

    run_ok(
        home.path(),
        &[
            "provider",
            "add",
            "sse-ant",
            "--protocol",
            "anthropic",
            "--base-url",
            &format!("http://{sse_addr}"),
            "--api-key",
            "sk-ant-sse-gz",
            "--models",
            "claude-opus-5-5",
        ],
        &[],
    );
    run_ok(
        home.path(),
        &[
            "provider",
            "add",
            "sse-oai",
            "--protocol",
            "openai",
            "--base-url",
            &format!("http://{sse_addr}"),
            "--api-key",
            "sk-oai-sse-gz",
            "--models",
            "gpt-5.2",
        ],
        &[],
    );
    run_ok(
        home.path(),
        &[
            "provider",
            "add",
            "sse-resp",
            "--protocol",
            "openai-responses",
            "--base-url",
            &format!("http://{sse_addr}"),
            "--api-key",
            "sk-resp-sse-gz",
            "--models",
            "gpt-5.2",
        ],
        &[],
    );

    let gw = RunningGateway::start(home.path(), &[], &[]).await;
    let client = raw_no_decompress_client();
    let listen_env = gw.addr.to_string();
    let cli_env = [("MAGPIE_RUST_LISTEN", listen_env.as_str())];

    // 1) Anthropic SSE gzip (same-protocol)
    let r_a = client
        .post(gw.url("/v1/messages?beta=true"))
        .header("anthropic-version", "2023-06-01")
        .json(&json!({
            "model": "sse-ant/claude-opus-5-5",
            "max_tokens": 32,
            "stream": true,
            "messages": [{"role": "user", "content": "ant-sse-gzip"}]
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(r_a.status(), StatusCode::OK);
    assert!(r_a.headers().get("content-encoding").is_none());
    let txt_a = r_a.text().await.unwrap();
    assert!(
        txt_a.contains("message_stop") && txt_a.contains("hi gz sse"),
        "{txt_a}"
    );

    // 2) Cross-protocol OpenAI Chat SSE -> Anthropic stacked gzip/Brotli SSE
    let r_xa = client
        .post(gw.url("/v1/chat/completions"))
        .json(&json!({
            "model": "sse-ant/claude-opus-5-5",
            "stream": true,
            "messages": [{"role": "user", "content": "case-mixed-sse"}]
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(r_xa.status(), StatusCode::OK);
    assert!(r_xa.headers().get("content-encoding").is_none());
    let txt_xa = r_xa.text().await.unwrap();
    assert!(
        txt_xa.contains("[DONE]") && txt_xa.contains("hi gz sse"),
        "{txt_xa}"
    );

    // 3) Cross-protocol Codex Responses SSE -> Anthropic gzip SSE
    let r_xr = client
        .post(gw.url("/v1/responses"))
        .json(&json!({
            "model": "sse-ant/claude-opus-5-5",
            "stream": true,
            "input": "cross-resp-sse-gzip"
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(r_xr.status(), StatusCode::OK);
    assert!(r_xr.headers().get("content-encoding").is_none());
    let txt_xr = r_xr.text().await.unwrap();
    assert!(
        txt_xr.contains("response.completed") && txt_xr.contains("hi gz sse"),
        "{txt_xr}"
    );

    // 4) Native OpenAI Chat SSE with deflate
    let r_c = client
        .post(gw.url("/v1/chat/completions"))
        .json(&json!({
            "model": "sse-oai/gpt-5.2",
            "stream": true,
            "messages": [{"role": "user", "content": "case-deflate"}]
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(r_c.status(), StatusCode::OK);
    assert!(r_c.headers().get("content-encoding").is_none());
    let txt_c = r_c.text().await.unwrap();
    assert!(
        txt_c.contains("[DONE]") && txt_c.contains("hi deflate sse"),
        "{txt_c}"
    );

    // 5) Native Codex Responses SSE with br
    let r_r = client
        .post(gw.url("/v1/responses"))
        .json(&json!({
            "model": "sse-resp/gpt-5.2",
            "stream": true,
            "input": "case-br"
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(r_r.status(), StatusCode::OK);
    assert!(r_r.headers().get("content-encoding").is_none());
    let txt_r = r_r.text().await.unwrap();
    assert!(
        txt_r.contains("response.completed") && txt_r.contains("hi br sse"),
        "{txt_r}"
    );

    tokio::time::sleep(Duration::from_millis(120)).await;
    let q_ok: Value = serde_json::from_str(&run_ok(
        home.path(),
        &["quota", "--json", "--offline"],
        &cli_env,
    ))
    .unwrap();
    assert_eq!(q_ok["totals"]["success"], 5, "q_ok={q_ok}");
    assert_eq!(q_ok["totals"]["errors"], 0, "q_ok={q_ok}");
    assert_eq!(q_ok["by_provider"]["sse-ant"]["input_tokens"], 60);
    assert_eq!(q_ok["by_provider"]["sse-ant"]["output_tokens"], 21);
    assert_eq!(q_ok["by_provider"]["sse-ant"]["estimated"], false);
    assert_eq!(q_ok["by_provider"]["sse-oai"]["input_tokens"], 30);
    assert_eq!(q_ok["by_provider"]["sse-oai"]["output_tokens"], 10);
    assert_eq!(q_ok["by_provider"]["sse-resp"]["input_tokens"], 40);
    assert_eq!(q_ok["by_provider"]["sse-resp"]["output_tokens"], 12);

    // 6) Truncated gzip SSE -> client stream aborts with error, ledger records error + 0 tokens
    run_ok(home.path(), &["quota", "--reset"], &cli_env);
    let r_tr = client
        .post(gw.url("/v1/messages?beta=true"))
        .header("anthropic-version", "2023-06-01")
        .json(&json!({
            "model": "sse-ant/claude-opus-5-5",
            "max_tokens": 32,
            "stream": true,
            "messages": [{"role": "user", "content": "case-trunc-gz-sse"}]
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(r_tr.status(), StatusCode::OK);
    assert!(
        r_tr.text().await.is_err(),
        "truncated gzip SSE must abort client stream"
    );

    // 7) Unsupported SSE Content-Encoding (`zstd`) -> explicit 502 `unsupported_sse_encoding`
    let r_us = client
        .post(gw.url("/v1/messages?beta=true"))
        .header("anthropic-version", "2023-06-01")
        .json(&json!({
            "model": "sse-ant/claude-opus-5-5",
            "max_tokens": 32,
            "stream": true,
            "messages": [{"role": "user", "content": "case-unsupported-sse"}]
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(r_us.status(), StatusCode::BAD_GATEWAY);
    let b_us: Value = r_us.json().await.unwrap();
    assert_eq!(b_us["error"]["code"], "unsupported_sse_encoding");

    tokio::time::sleep(Duration::from_millis(120)).await;
    let q_bad: Value = serde_json::from_str(&run_ok(
        home.path(),
        &["quota", "--json", "--offline"],
        &cli_env,
    ))
    .unwrap();
    assert_eq!(q_bad["totals"]["requests"], 2, "q_bad={q_bad}");
    assert_eq!(q_bad["totals"]["success"], 0, "q_bad={q_bad}");
    assert_eq!(q_bad["totals"]["errors"], 2, "q_bad={q_bad}");
    assert_eq!(q_bad["totals"]["input_tokens"], 0, "q_bad={q_bad}");
    assert_eq!(q_bad["totals"]["output_tokens"], 0, "q_bad={q_bad}");
    assert_eq!(q_bad["totals"]["estimated"], false, "q_bad={q_bad}");
}

#[test]
fn cli_preserves_a_thousand_events_after_invalid_utf8_and_lost_snapshot() {
    let home = tempfile::tempdir().unwrap();
    let listen = free_loopback_addr().to_string();
    let env = [("MAGPIE_RUST_LISTEN", listen.as_str())];
    let quota = |args: &[&str]| -> Value {
        serde_json::from_str(&run_ok(home.path(), args, &env)).unwrap()
    };
    let initial = quota(&["quota", "--offline", "--json"]);
    let path = Path::new(initial["jsonl_path"].as_str().unwrap());
    let state = Path::new(initial["state_path"].as_str().unwrap());
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let event = json!({
        "time_unix_ms": SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis(),
        "agent": "test", "provider": "sub", "model": "unknown", "request_model": "sub/unknown",
        "route": "/v1/messages", "status": 200, "failed": false, "failover": false,
        "input_bytes": 12, "output_bytes": 8, "input_tokens": 7671, "output_tokens": 0,
        "estimated_input_tokens": 0, "estimated_output_tokens": 0, "priced": false
    });
    let mut history = format!("{event}\n").repeat(1000).into_bytes();
    history.extend_from_slice(b"\xff\xfe\x80\xc3\x28\n");
    std::fs::write(path, history).unwrap();
    std::fs::write(state, "{}").unwrap();
    std::fs::remove_file(state).unwrap();
    for args in [
        &["quota", "--offline", "--json"][..],
        &["quota", "--offline", "--json", "--today"],
    ] {
        let report = quota(args);
        assert_eq!(report["totals"]["requests"], 1000);
        assert_eq!(report["totals"]["unpriced_requests"], 1000);
        assert_eq!(report["totals"]["input_tokens"], 7_671_000);
        assert_eq!(report["burn_rate"]["samples"], 1000);
    }
    let history = run_ok(home.path(), &["tail", "--json", "-n", "1000"], &env);
    assert_eq!(history.lines().count(), 1000);
    let tail = run_ok(home.path(), &["tail", "-n", "5"], &env);
    assert_eq!(tail.lines().count(), 5);
    assert!(
        tail.lines().all(|line| line.contains(" UTC ")
            && line.contains("Unpriced")
            && !line.contains("->"))
    );
    assert!(run_ok(home.path(), &["quota", "--today", "--offline"], &env).contains("Unpriced"));
}

#[tokio::test]
async fn local_favicon_and_status_do_not_leak_or_record_browser_traffic() {
    let home = tempfile::tempdir().unwrap();
    let (addr, hits) =
        spawn_raw_http_mock(|_, _| raw_http_response("application/json", "identity", b"{}")).await;
    for name in ["first", "second"] {
        run_ok(
            home.path(),
            &[
                "provider",
                "add",
                name,
                "--protocol",
                "anthropic",
                "--base-url",
                &format!("http://{addr}/private-path-{name}"),
                "--api-key",
                "sk-local-secret",
                "--models",
                "sub",
            ],
            &[],
        );
    }
    let gw = RunningGateway::start(
        home.path(),
        &["--upstream", &format!("http://{addr}/private-path-default")],
        &[],
    )
    .await;
    let client = raw_no_decompress_client();
    for _ in 0..2 {
        for (path, expected) in [("/dashboard", 200), ("/favicon.ico", 204)] {
            let res = client.get(gw.url(path)).send().await.unwrap();
            assert_eq!(res.status(), expected);
            res.bytes().await.unwrap();
        }
    }
    let listen = gw.addr.to_string();
    let env = [("MAGPIE_RUST_LISTEN", listen.as_str())];
    let status = run_ok(home.path(), &["status", "--offline", "--json"], &env);
    let data: Value = serde_json::from_str(&status).unwrap();
    assert_eq!(data["providers"].as_array().unwrap().len(), 2);
    let human = run_ok(home.path(), &["status", "--offline"], &env);
    for output in [&human, &status] {
        assert!(output.contains("first") && output.contains("second"));
        assert!(!output.contains("private-path") && !output.contains("sk-local-secret"));
    }
    assert_eq!(hits.load(Ordering::SeqCst), 0);
    assert_eq!(data["usage_ledger"]["totals"]["requests"], 0);
    assert_eq!(data["recent_requests"], json!([]));
    let quota: Value = serde_json::from_str(&run_ok(
        home.path(),
        &["quota", "--json", "--offline"],
        &env,
    ))
    .unwrap();
    assert_eq!(quota["totals"]["requests"], 0);
    assert!(run_ok(home.path(), &["tail", "--json"], &env).is_empty());
}

#[tokio::test]
async fn content_codings_cookie_isolation_and_unpriced_single_request() {
    use std::io::Write;
    let home = tempfile::tempdir().unwrap();
    let body =
        br#"{"type":"message","content":[],"usage":{"input_tokens":7671,"output_tokens":0}}"#;
    let (addr, hits) = spawn_raw_http_mock(move |_, req| {
        assert!(!req.to_ascii_lowercase().contains("cookie:"), "local cookie reached provider");
        let (coding, payload) = if req.contains("raw-deflate") {
            let mut encoder = flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::default());
            encoder.write_all(body).unwrap();
            ("DEFLATE", encoder.finish().unwrap())
        } else if req.contains("zlib") {
            ("DEFLATE", deflate_compress(body))
        } else if req.contains("multi") {
            ("identity, GZIP, Br", brotli_compress(&gzip_compress(body)))
        } else if req.contains("duplicate") {
            ("gzip\r\nContent-Encoding: br", brotli_compress(&gzip_compress(body)))
        } else if req.contains("alias") {
            ("x-gzip", gzip_compress(body))
        } else if req.contains("brotli") {
            ("Br", brotli_compress(body))
        } else if req.contains("unsupported") {
            ("gzip, lz4", gzip_compress(body))
        } else if req.contains("no-content") {
            return b"HTTP/1.1 204 No Content\r\nContent-Encoding: GZIP\r\nConnection: close\r\n\r\n".to_vec();
        } else if req.contains("empty-body") {
            return raw_http_response("application/json", "GZIP", b"");
        } else if req.contains("empty-encoded") {
            return raw_http_response("application/json", "GZIP", &gzip_compress(b""));
        } else if req.contains("error-body") {
            return raw_http_response("application/json", "GZIP", &gzip_compress(body))
                .strip_prefix(b"HTTP/1.1 200 OK").map(|rest| [b"HTTP/1.1 400 Bad Request".as_slice(), rest].concat()).unwrap();
        } else {
            ("GZIP", gzip_compress(body))
        };
        raw_http_response("application/json", coding, &payload)
    }).await;
    run_ok(
        home.path(),
        &[
            "provider",
            "add",
            "sub",
            "--protocol",
            "anthropic",
            "--base-url",
            &format!("http://{addr}"),
            "--api-key",
            "sk-test",
            "--models",
            "unknown",
        ],
        &[],
    );
    let gw = RunningGateway::start(home.path(), &[], &[]).await;
    let client = raw_no_decompress_client();
    for case in [
        "gzip",
        "alias",
        "brotli",
        "zlib",
        "raw-deflate",
        "multi",
        "duplicate",
        "error-body",
        "unsupported",
        "no-content",
        "empty-body",
        "empty-encoded",
    ] {
        let response = client.post(gw.url("/v1/messages"))
            .header("cookie", "session=local-only").header("anthropic-version", "2023-06-01")
            .json(&json!({"model":"sub/unknown","messages":[{"role":"user","content":case}],"max_tokens":5}))
            .send().await.unwrap();
        assert!(
            response.headers().get("content-encoding").is_none(),
            "{case}"
        );
        if case == "no-content" {
            assert_eq!(response.status(), 204);
            assert!(response.bytes().await.unwrap().is_empty());
            continue;
        }
        if case.starts_with("empty-") {
            assert_eq!(response.status(), 502);
            assert!(
                response
                    .text()
                    .await
                    .unwrap()
                    .contains("invalid_upstream_json")
            );
            continue;
        }
        if case == "unsupported" {
            assert_eq!(response.status(), 502);
            assert!(
                response
                    .text()
                    .await
                    .unwrap()
                    .contains("unsupported_content_encoding")
            );
            continue;
        }
        assert_eq!(
            response.status(),
            if case == "error-body" { 400 } else { 200 },
            "{case}"
        );
        if let Some(len) = response.content_length() {
            assert_eq!(len, body.len() as u64, "{case}");
        }
        assert_eq!(&response.bytes().await.unwrap()[..], body, "{case}");
        if case == "gzip" {
            let data: Value = client
                .get(gw.url("/api/status"))
                .send()
                .await
                .unwrap()
                .json()
                .await
                .unwrap();
            assert_eq!(data["usage_windows"]["today"]["input_tokens"], 7671);
            assert_eq!(data["burn_rate"]["samples"], 1);
            assert_eq!(data["burn_rate"]["tokens_per_minute"], 0.0);
            assert_eq!(data["recent_requests"][0]["priced"], false);
        }
    }
    assert_eq!(hits.load(Ordering::SeqCst), 12);
}

#[tokio::test]
async fn twenty_concurrent_brotli_bombs_are_bounded_and_release_permits() {
    // Brotli quality 11, 32 MiB of repeated 'A' in a JSON text field.
    let hex = "cbffff3f008cd31d354bb67bb10791b7d42fff37ca37250b6698d9200064720b185f6b81b4200a4cd20434bde1433e299265c7c5c6a818ebf674b87c237041d5bb105d58824bccb0d02933ffecd07bf66e4f9d7a8447762ace53e444fc8deeff8c10f8ffff07bf04401c1601e8defff1ffff0f7e0980382c00d0bdffe3ffff1ffc1200715800a07bff17a300f81d07762cf80b36d364a3b006b5b9d42f346332194450616f5af675b1844e4bb24a5481490042c8ec461c1726507fb2f7e49a8a7e58cc2900";
    let bomb: Vec<_> = (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
        .collect();
    assert_eq!(bomb.len(), 197);
    let (addr, hits) = spawn_raw_http_mock(move |_, req| {
        if req.contains("recovered") {
            raw_http_response(
                "application/json",
                "br",
                &brotli_compress(br#"{"type":"message","content":[]}"#),
            )
        } else {
            raw_http_response("application/json", "br", &bomb)
        }
    })
    .await;
    let home = tempfile::tempdir().unwrap();
    let gw = RunningGateway::start(
        home.path(),
        &[
            "--upstream",
            &format!("http://{addr}"),
            "--duplicate-window-ms",
            "0",
        ],
        &[],
    )
    .await;
    let client = raw_no_decompress_client();
    let send = |content: &str| {
        client.post(gw.url("/v1/messages"))
        .json(&json!({"model":"sub","messages":[{"role":"user","content":content}],"max_tokens":5})).send()
    };
    #[allow(unused_mut)]
    let mut requests = std::pin::pin!(futures_util::future::join_all(
        (0..20).map(|_| send("bomb"))
    ));
    #[cfg(unix)]
    let mut peak = 0;
    #[cfg(unix)]
    let responses = loop {
        tokio::select! {
            responses = &mut requests => break responses,
            _ = tokio::time::sleep(Duration::from_millis(10)) => {
                let output = Command::new("ps").args(["-o", "rss=", "-p", &gw.child.id().unwrap().to_string()]).output().unwrap();
                peak = peak.max(String::from_utf8(output.stdout).unwrap().trim().parse::<u64>().unwrap());
            }
        }
    };
    #[cfg(not(unix))]
    let responses = requests.await;
    assert_eq!(hits.load(Ordering::SeqCst), 20);
    for response in responses {
        let response = response.unwrap();
        assert_eq!(response.status(), 502);
        let text = response.text().await.unwrap();
        assert!(
            text.contains("upstream_json_too_large")
                || text.contains("upstream_decompression_budget_exceeded"),
            "{text}"
        );
    }
    #[cfg(unix)]
    assert!(peak > 0 && peak < 128 * 1024, "peak RSS {peak} KiB");
    let recovered = send("recovered").await.unwrap();
    assert_eq!(recovered.status(), 200);
    assert!(recovered.json::<Value>().await.is_ok());
}

#[tokio::test]
async fn same_protocol_invalid_json_and_empty_body_rejected_locally_without_upstream_or_quota() {
    let (addr, hits) = spawn_raw_http_mock(move |_, req| {
        if req.contains("\"stream\":true") || req.contains("\"stream\": true") {
            let sse = concat!(
                "event: message_start\n",
                "data: {\"type\":\"message_start\",\"message\":{\"id\":\"msg_s1\",\"type\":\"message\",\"role\":\"assistant\",\"model\":\"m1\",\"content\":[],\"usage\":{\"input_tokens\":5,\"output_tokens\":1}}}\n\n",
                "event: content_block_start\n",
                "data: {\"type\":\"content_block_start\",\"index\":0,\"content_block\":{\"type\":\"text\",\"text\":\"\"}}\n\n",
                "event: content_block_delta\n",
                "data: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"text_delta\",\"text\":\"ok\"}}\n\n",
                "event: content_block_stop\n",
                "data: {\"type\":\"content_block_stop\",\"index\":0}\n\n",
                "event: message_delta\n",
                "data: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"end_turn\"},\"usage\":{\"output_tokens\":2}}\n\n",
                "event: message_stop\n",
                "data: {\"type\":\"message_stop\"}\n\n",
            );
            format!(
                "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                sse.len(),
                sse
            )
            .into_bytes()
        } else {
            let body = br#"{"id":"msg_ok","type":"message","role":"assistant","model":"m1","content":[{"type":"text","text":"ok"}],"stop_reason":"end_turn","usage":{"input_tokens":7,"output_tokens":3}}"#;
            raw_http_response("application/json", "", body)
        }
    })
    .await;

    let home = tempfile::tempdir().unwrap();
    let add_out = Command::new(env!("CARGO_BIN_EXE_magpie-rust"))
        .env("HOME", home.path())
        .env("USERPROFILE", home.path())
        .env("MAGPIE_RUST_HOME", home.path())
        .env("MOCK_KEY", "sk-ant-mock")
        .args([
            "provider",
            "add",
            "pa",
            "--protocol",
            "anthropic",
            "--base-url",
            &format!("http://{addr}"),
            "--api-key-env",
            "MOCK_KEY",
        ])
        .output()
        .unwrap();
    assert!(
        add_out.status.success(),
        "provider add failed: {}",
        String::from_utf8_lossy(&add_out.stderr)
    );

    let gw = RunningGateway::start(
        home.path(),
        &["--duplicate-window-ms", "0"],
        &[("MOCK_KEY", "sk-ant-mock")],
    )
    .await;
    let client = raw_no_decompress_client();

    let endpoints = [
        "/v1/messages",
        "/v1/messages?beta=true",
        "/v1/chat/completions",
        "/v1/responses",
    ];
    let bad_bodies = [
        "",
        "   \n\t ",
        r#"{"model":"pa/m1", broken"#,
        "not json at all",
        "[1, 2, 3]",
        "\"plain string\"",
    ];

    for endpoint in endpoints {
        for bad_body in bad_bodies {
            let resp = client
                .post(gw.url(endpoint))
                .header("content-type", "application/json")
                .body(bad_body)
                .send()
                .await
                .unwrap();
            assert_eq!(
                resp.status(),
                400,
                "expected 400 for {endpoint} body={bad_body:?}"
            );
            assert_eq!(
                resp.headers()
                    .get("x-should-retry")
                    .and_then(|v| v.to_str().ok()),
                Some("false")
            );
            let err_json: Value = resp.json().await.unwrap();
            assert_eq!(
                err_json["error"]["code"], "invalid_request_json",
                "{err_json}"
            );
            assert!(
                err_json["error"]["message"]
                    .as_str()
                    .is_some_and(|m| m.contains("Magpie-Rust:")),
                "{err_json}"
            );
        }
    }

    // Zero requests reached mock upstream, and zero upstream quota was recorded.
    assert_eq!(hits.load(Ordering::SeqCst), 0);
    let quota_before: Value = client
        .get(gw.url("/api/quota?offline=true"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(quota_before["totals"]["requests"], 0, "{quota_before}");
    assert_eq!(
        quota_before["totals"]["client_requests"], 0,
        "{quota_before}"
    );

    // Valid large JSON request (~200 KiB, within default 1 MiB limit) must pass through untouched.
    let large_prompt = "a".repeat(200 * 1024);
    let large_resp = client
        .post(gw.url("/v1/messages"))
        .json(&json!({
            "model": "pa/m1",
            "max_tokens": 16,
            "messages": [{"role": "user", "content": large_prompt}]
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(large_resp.status(), 200);
    let large_json: Value = large_resp.json().await.unwrap();
    assert_eq!(large_json["id"], "msg_ok");
    assert_eq!(hits.load(Ordering::SeqCst), 1);

    // Valid streaming JSON request must pass through untouched.
    let stream_resp = client
        .post(gw.url("/v1/messages"))
        .json(&json!({
            "model": "pa/m1",
            "max_tokens": 16,
            "stream": true,
            "messages": [{"role": "user", "content": "hi"}]
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(stream_resp.status(), 200);
    let stream_text = stream_resp.text().await.unwrap();
    assert!(stream_text.contains("message_stop"), "{stream_text}");
    assert_eq!(hits.load(Ordering::SeqCst), 2);
}
