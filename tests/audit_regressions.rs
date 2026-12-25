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
