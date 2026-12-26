//! Independent adversarial validation suite covering:
//! 1. OAuth concurrent refresh thundering herd (20 parallel requests, rotating single-use refresh_token,
//!    expired access_token, missing access_token, and reactive 401 storms; 0600 persistence).
//! 2. OAuth refresh failure adversarial matrix (400 invalid_grant, 401, 500, timeout hang,
//!    invalid JSON, >1 MiB oversized body) + hybrid API-key failover + zero secret/PII leakage.
//! 3. Protocol streaming truncation & 429/503 storm across OpenAI Chat, OpenAI Responses / Codex
//!    backend, and Anthropic SSE + exact ledger accounting (zero phantom tokens/double-charging)
//!    + duplicate loop breaker & task budget circuit breaker linkage.
//! 4. Config takeover on CRLF + symlink + 0600 files (byte-for-byte restore) and multi-process
//!    concurrent `auth import` / `provider add` alongside live gateway hot-reload.
//!
//! Every test runs in a brand-new isolated temporary HOME containing Chinese characters and spaces,
//! using exclusively local mock servers — never touching real user credentials.

use std::{
    fs,
    net::SocketAddr,
    path::{Path, PathBuf},
    process::{Command as StdCommand, Output, Stdio},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use axum::{
    Json, Router,
    body::{Body, to_bytes},
    extract::Request,
    http::{StatusCode, header},
    response::IntoResponse,
};
use serde_json::{Value, json};
use tokio::{
    io::{AsyncBufReadExt, BufReader},
    net::TcpListener,
    process::{Child, Command},
    sync::Barrier,
    time::timeout,
};

fn magpie_bin() -> &'static str {
    env!("CARGO_BIN_EXE_magpie-rust")
}

/// Creates a brand-new isolated HOME directory whose path contains Chinese characters and spaces.
fn isolated_cjk_home() -> (tempfile::TempDir, PathBuf) {
    let root = tempfile::tempdir().unwrap();
    let home = root.path().join("测试 隔离目录").join("Magpie 沙箱主目录");
    fs::create_dir_all(&home).unwrap();
    (root, home)
}

fn sanitize_cmd_env(cmd: &mut StdCommand, home: &Path) {
    for (k, _) in std::env::vars() {
        if k.starts_with("MAGPIE_RUST_")
            || matches!(
                k.as_str(),
                "XDG_CONFIG_HOME"
                    | "CODEX_HOME"
                    | "CLAUDE_CONFIG_DIR"
                    | "GEMINI_CONFIG_DIR"
                    | "OPENCODE_CONFIG"
                    | "HTTP_PROXY"
                    | "HTTPS_PROXY"
                    | "ALL_PROXY"
                    | "http_proxy"
                    | "https_proxy"
                    | "all_proxy"
            )
        {
            cmd.env_remove(k);
        }
    }
    cmd.env("HOME", home);
    cmd.env("USERPROFILE", home);
}

fn run_bin(home: &Path, args: &[&str]) -> Output {
    let mut cmd = StdCommand::new(magpie_bin());
    sanitize_cmd_env(&mut cmd, home);
    cmd.arg("--home").arg(home).args(args);
    cmd.output().unwrap()
}

fn run_ok(home: &Path, args: &[&str]) -> String {
    let out = run_bin(home, args);
    assert!(
        out.status.success(),
        "magpie-rust {args:?} failed:\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

struct LiveGateway {
    address: SocketAddr,
    stderr_lines: Arc<Mutex<Vec<String>>>,
    _drain_task: tokio::task::JoinHandle<()>,
    _process: Child,
}

impl LiveGateway {
    async fn start(home: &Path, extra_args: &[&str]) -> Self {
        let mut cmd = Command::new(magpie_bin());
        for (k, _) in std::env::vars() {
            if k.starts_with("MAGPIE_RUST_")
                || matches!(
                    k.as_str(),
                    "XDG_CONFIG_HOME"
                        | "CODEX_HOME"
                        | "CLAUDE_CONFIG_DIR"
                        | "GEMINI_CONFIG_DIR"
                        | "OPENCODE_CONFIG"
                        | "HTTP_PROXY"
                        | "HTTPS_PROXY"
                        | "ALL_PROXY"
                        | "http_proxy"
                        | "https_proxy"
                        | "all_proxy"
                )
            {
                cmd.env_remove(k);
            }
        }
        cmd.env("HOME", home);
        cmd.env("USERPROFILE", home);
        let mut child = cmd
            .arg("--home")
            .arg(home)
            .arg("serve")
            .args(["--listen", "127.0.0.1:0"])
            .args(extra_args)
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .unwrap();
        let mut lines = BufReader::new(child.stderr.take().unwrap()).lines();
        let first = timeout(Duration::from_secs(5), lines.next_line())
            .await
            .unwrap()
            .unwrap()
            .unwrap();
        let ready: Value = serde_json::from_str(&first).unwrap_or_else(|e| panic!("{e}: {first}"));
        assert_eq!(ready["event"], "listening");
        let address: SocketAddr = ready["address"].as_str().unwrap().parse().unwrap();

        let stderr_lines = Arc::new(Mutex::new(vec![first]));
        let sink = Arc::clone(&stderr_lines);
        let drain_task = tokio::spawn(async move {
            while let Ok(Some(line)) = lines.next_line().await {
                sink.lock().unwrap().push(line);
            }
        });

        Self {
            address,
            stderr_lines,
            _drain_task: drain_task,
            _process: child,
        }
    }

    fn url(&self, path: &str) -> String {
        format!("http://{}{path}", self.address)
    }

    fn all_stderr(&self) -> String {
        self.stderr_lines.lock().unwrap().join("\n")
    }
}

fn http_client() -> reqwest::Client {
    reqwest::Client::builder().no_proxy().build().unwrap()
}

fn b64url(data: &[u8]) -> String {
    const TBL: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::new();
    let mut i = 0;
    while i + 3 <= data.len() {
        let n = ((data[i] as u32) << 16) | ((data[i + 1] as u32) << 8) | (data[i + 2] as u32);
        out.push(TBL[((n >> 18) & 63) as usize] as char);
        out.push(TBL[((n >> 12) & 63) as usize] as char);
        out.push(TBL[((n >> 6) & 63) as usize] as char);
        out.push(TBL[(n & 63) as usize] as char);
        i += 3;
    }
    let rem = data.len() - i;
    if rem == 1 {
        let n = (data[i] as u32) << 16;
        out.push(TBL[((n >> 18) & 63) as usize] as char);
        out.push(TBL[((n >> 12) & 63) as usize] as char);
    } else if rem == 2 {
        let n = ((data[i] as u32) << 16) | ((data[i + 1] as u32) << 8);
        out.push(TBL[((n >> 18) & 63) as usize] as char);
        out.push(TBL[((n >> 12) & 63) as usize] as char);
        out.push(TBL[((n >> 6) & 63) as usize] as char);
    }
    out
}

fn mock_jwt(exp: u64, account_id: &str, email: &str, plan: &str) -> String {
    let payload = json!({
        "exp": exp,
        "email": email,
        "https://api.openai.com/auth": {
            "chatgpt_account_id": account_id,
            "chatgpt_plan_type": plan,
        }
    });
    format!(
        "{}.{}.mock-sig-adv",
        b64url(br#"{"alg":"RS256","typ":"JWT"}"#),
        b64url(payload.to_string().as_bytes())
    )
}

fn now_unix_s() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

fn assert_no_tmp_files(dir: &Path) {
    if !dir.exists() {
        return;
    }
    for entry in fs::read_dir(dir).unwrap() {
        let name = entry.unwrap().file_name().to_string_lossy().into_owned();
        assert!(
            !name.starts_with(".tmp") && !name.contains(".tmp"),
            "leftover temporary file in {}: {name}",
            dir.display()
        );
    }
}

#[cfg(unix)]
fn file_mode(path: &Path) -> u32 {
    use std::os::unix::fs::PermissionsExt;
    fs::metadata(path).unwrap().permissions().mode() & 0o777
}

fn codex_complete_sse(text: &str, in_tok: u64, out_tok: u64) -> String {
    let payload = json!({
        "id": "resp_adv_ok",
        "object": "response",
        "status": "completed",
        "model": "gpt-5.3-codex",
        "output": [{
            "type": "message",
            "id": "msg_adv_1",
            "role": "assistant",
            "status": "completed",
            "content": [{"type": "output_text", "text": text}]
        }],
        "usage": {
            "input_tokens": in_tok,
            "output_tokens": out_tok,
            "total_tokens": in_tok + out_tok
        }
    });
    format!(
        "event: response.created\ndata: {{\"type\":\"response.created\",\"response\":{{\"id\":\"resp_adv_ok\",\"status\":\"in_progress\"}}}}\n\n\
         event: response.output_item.added\ndata: {{\"type\":\"response.output_item.added\",\"output_index\":0,\"item\":{{\"type\":\"message\",\"id\":\"msg_adv_1\",\"role\":\"assistant\",\"content\":[]}}}}\n\n\
         event: response.output_text.delta\ndata: {{\"type\":\"response.output_text.delta\",\"output_index\":0,\"item_id\":\"msg_adv_1\",\"delta\":\"{text}\"}}\n\n\
         event: response.output_item.done\ndata: {{\"type\":\"response.output_item.done\",\"output_index\":0,\"item\":{{\"type\":\"message\",\"id\":\"msg_adv_1\",\"role\":\"assistant\",\"status\":\"completed\",\"content\":[{{\"type\":\"output_text\",\"text\":\"{text}\"}}]}}}}\n\n\
         event: response.completed\ndata: {}\n\n",
        json!({"type": "response.completed", "response": payload})
    )
}

// ============================================================================
// Scenario 1: OAuth Concurrent Refresh Thundering Herd (20 parallel requests)
// ============================================================================

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn scenario1_oauth_thundering_herd_20_concurrent_rotating_refresh() {
    let (_tmp, home) = isolated_cjk_home();
    let now = now_unix_s();
    let expired_exp = now.saturating_sub(300);
    let fresh_exp = now + 7_200;

    // 3 distinct OAuth test cases sharing a strict single-use rotating token endpoint:
    // (A) expired access_token + rotating refresh_token
    // (B) missing access_token (None) + rotating refresh_token
    // (C) locally-valid access_token rejected by upstream with 401 (reactive herd)
    let expired_tok_a = mock_jwt(expired_exp, "acct-herd-a", "a@herd.invalid", "plus");
    let fresh_tok_a = mock_jwt(fresh_exp, "acct-herd-a", "a@herd.invalid", "plus");
    let fresh_tok_b = mock_jwt(fresh_exp, "acct-herd-b", "b@herd.invalid", "pro");
    let stale_tok_c = mock_jwt(fresh_exp, "acct-herd-c", "c@herd.invalid", "plus");
    let fresh_tok_c = mock_jwt(fresh_exp + 3_600, "acct-herd-c", "c@herd.invalid", "plus");

    let hits_a = Arc::new(AtomicUsize::new(0));
    let hits_b = Arc::new(AtomicUsize::new(0));
    let hits_c = Arc::new(AtomicUsize::new(0));
    let used_rt_a = Arc::new(AtomicBool::new(false));
    let used_rt_b = Arc::new(AtomicBool::new(false));
    let used_rt_c = Arc::new(AtomicBool::new(false));

    let token_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let token_addr = token_listener.local_addr().unwrap();
    let tok_task = {
        let hits_a = Arc::clone(&hits_a);
        let hits_b = Arc::clone(&hits_b);
        let hits_c = Arc::clone(&hits_c);
        let used_rt_a = Arc::clone(&used_rt_a);
        let used_rt_b = Arc::clone(&used_rt_b);
        let used_rt_c = Arc::clone(&used_rt_c);
        let fa = fresh_tok_a.clone();
        let fb = fresh_tok_b.clone();
        let fc = fresh_tok_c.clone();
        tokio::spawn(async move {
            let app = Router::new().fallback(move |req: Request| {
                let hits_a = Arc::clone(&hits_a);
                let hits_b = Arc::clone(&hits_b);
                let hits_c = Arc::clone(&hits_c);
                let used_rt_a = Arc::clone(&used_rt_a);
                let used_rt_b = Arc::clone(&used_rt_b);
                let used_rt_c = Arc::clone(&used_rt_c);
                let fa = fa.clone();
                let fb = fb.clone();
                let fc = fc.clone();
                async move {
                    let body: Value =
                        serde_json::from_slice(&to_bytes(req.into_body(), 1 << 20).await.unwrap())
                            .unwrap();
                    let rt = body["refresh_token"].as_str().unwrap_or_default();
                    // Hold refresh open for 80ms so all 20 concurrent requests overlap!
                    tokio::time::sleep(Duration::from_millis(80)).await;
                    match rt {
                        "rt-herd-a-v1" => {
                            hits_a.fetch_add(1, Ordering::SeqCst);
                            if used_rt_a.swap(true, Ordering::SeqCst) {
                                return (
                                    StatusCode::BAD_REQUEST,
                                    Json(json!({"error": "invalid_grant"})),
                                )
                                    .into_response();
                            }
                            Json(json!({
                                "access_token": fa,
                                "refresh_token": "rt-herd-a-v2",
                                "expires_in": 7200
                            }))
                            .into_response()
                        }
                        "rt-herd-b-v1" => {
                            hits_b.fetch_add(1, Ordering::SeqCst);
                            if used_rt_b.swap(true, Ordering::SeqCst) {
                                return (
                                    StatusCode::BAD_REQUEST,
                                    Json(json!({"error": "invalid_grant"})),
                                )
                                    .into_response();
                            }
                            Json(json!({
                                "access_token": fb,
                                "refresh_token": "rt-herd-b-v2",
                                "expires_in": 7200
                            }))
                            .into_response()
                        }
                        "rt-herd-c-v1" => {
                            hits_c.fetch_add(1, Ordering::SeqCst);
                            if used_rt_c.swap(true, Ordering::SeqCst) {
                                return (
                                    StatusCode::BAD_REQUEST,
                                    Json(json!({"error": "invalid_grant"})),
                                )
                                    .into_response();
                            }
                            Json(json!({
                                "access_token": fc,
                                "refresh_token": "rt-herd-c-v2",
                                "expires_in": 7200
                            }))
                            .into_response()
                        }
                        _ => (
                            StatusCode::BAD_REQUEST,
                            Json(json!({"error": "invalid_grant"})),
                        )
                            .into_response(),
                    }
                }
            });
            axum::serve(token_listener, app).await.unwrap();
        })
    };

    let upstream_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let upstream_addr = upstream_listener.local_addr().unwrap();
    let up_task = {
        let fa = fresh_tok_a.clone();
        let fb = fresh_tok_b.clone();
        let fc = fresh_tok_c.clone();
        tokio::spawn(async move {
            let app = Router::new().fallback(move |req: Request| {
                let fa = fa.clone();
                let fb = fb.clone();
                let fc = fc.clone();
                async move {
                    let auth = req
                        .headers()
                        .get(header::AUTHORIZATION)
                        .and_then(|v| v.to_str().ok())
                        .unwrap_or_default()
                        .to_owned();
                    if auth == format!("Bearer {fa}")
                        || auth == format!("Bearer {fb}")
                        || auth == format!("Bearer {fc}")
                    {
                        (
                            [(header::CONTENT_TYPE, "text/event-stream")],
                            codex_complete_sse("herd-ok", 6, 3),
                        )
                            .into_response()
                    } else {
                        (
                            StatusCode::UNAUTHORIZED,
                            Json(json!({"error": {"message": "token expired"}})),
                        )
                            .into_response()
                    }
                }
            });
            axum::serve(upstream_listener, app).await.unwrap();
        })
    };

    // Import all 3 OAuth providers into isolated CJK+space HOME.
    let auth_a = home.join("codex-herd-a.json");
    fs::write(
        &auth_a,
        json!({
            "tokens": {
                "access_token": expired_tok_a,
                "refresh_token": "rt-herd-a-v1",
                "account_id": "acct-herd-a"
            }
        })
        .to_string(),
    )
    .unwrap();
    let auth_b = home.join("codex-herd-b.json");
    fs::write(
        &auth_b,
        json!({
            "tokens": {
                "refresh_token": "rt-herd-b-v1",
                "account_id": "acct-herd-b"
            }
        })
        .to_string(),
    )
    .unwrap();
    let auth_c = home.join("codex-herd-c.json");
    fs::write(
        &auth_c,
        json!({
            "tokens": {
                "access_token": stale_tok_c,
                "refresh_token": "rt-herd-c-v1",
                "account_id": "acct-herd-c"
            }
        })
        .to_string(),
    )
    .unwrap();

    for (name, path) in [
        ("codex-herd-a", &auth_a),
        ("codex-herd-b", &auth_b),
        ("codex-herd-c", &auth_c),
    ] {
        run_ok(
            &home,
            &[
                "auth",
                "import",
                "codex",
                "--name",
                name,
                "--from",
                path.to_str().unwrap(),
                "--base-url",
                &format!("http://{upstream_addr}/backend-api/codex"),
                "--token-url",
                &format!("http://{token_addr}/oauth/token"),
            ],
        );
    }

    let gw = LiveGateway::start(&home, &["--duplicate-window-ms", "0"]).await;
    let client = http_client();

    // Helper: fire 20 truly simultaneous requests via a Barrier.
    async fn fire_20(client: &reqwest::Client, url: String, model: String) -> usize {
        let barrier = Arc::new(Barrier::new(20));
        let mut handles = Vec::with_capacity(20);
        for i in 0..20 {
            let c = client.clone();
            let u = url.clone();
            let m = model.clone();
            let b = Arc::clone(&barrier);
            handles.push(tokio::spawn(async move {
                b.wait().await;
                let r = c
                    .post(u)
                    .json(&json!({
                        "model": m,
                        "input": format!("herd-req-{i}")
                    }))
                    .send()
                    .await
                    .unwrap();
                if r.status() == StatusCode::OK {
                    let body: Value = r.json().await.unwrap();
                    body["output"][0]["content"][0]["text"] == "herd-ok"
                } else {
                    false
                }
            }));
        }
        let mut ok_count = 0usize;
        for h in handles {
            if h.await.unwrap() {
                ok_count += 1;
            }
        }
        ok_count
    }

    // (A) 20 concurrent requests hitting expired access_token
    let ok_a = fire_20(
        &client,
        gw.url("/v1/responses"),
        "codex-herd-a/gpt-5.3-codex".into(),
    )
    .await;
    assert_eq!(ok_a, 20, "all 20 expired-token herd requests must succeed");
    assert_eq!(
        hits_a.load(Ordering::SeqCst),
        1,
        "expired-token thundering herd must issue exactly 1 refresh call"
    );

    // (B) 20 concurrent requests hitting missing access_token (refresh_token-only)
    let ok_b = fire_20(
        &client,
        gw.url("/v1/responses"),
        "codex-herd-b/gpt-5.3-codex".into(),
    )
    .await;
    assert_eq!(
        ok_b, 20,
        "all 20 refresh-token-only herd requests must succeed"
    );
    assert_eq!(
        hits_b.load(Ordering::SeqCst),
        1,
        "refresh-token-only thundering herd must issue exactly 1 refresh call"
    );

    // (C) 20 concurrent requests hitting reactive 401
    let ok_c = fire_20(
        &client,
        gw.url("/v1/responses"),
        "codex-herd-c/gpt-5.3-codex".into(),
    )
    .await;
    assert_eq!(ok_c, 20, "all 20 reactive-401 herd requests must succeed");
    assert_eq!(
        hits_c.load(Ordering::SeqCst),
        1,
        "reactive-401 thundering herd must issue exactly 1 refresh call"
    );

    // Verify magpie.json integrity, rotated tokens, 0600 mode, and zero leftover temp files.
    let cfg_dir = home.join(".config").join("magpie-rust");
    let reg_path = cfg_dir.join("magpie.json");
    let reg_json: Value = serde_json::from_str(&fs::read_to_string(&reg_path).unwrap()).unwrap();
    assert_eq!(
        reg_json["providers"]["codex-herd-a"]["oauth"]["refresh_token"],
        "rt-herd-a-v2"
    );
    assert_eq!(
        reg_json["providers"]["codex-herd-b"]["oauth"]["refresh_token"],
        "rt-herd-b-v2"
    );
    assert_eq!(
        reg_json["providers"]["codex-herd-c"]["oauth"]["refresh_token"],
        "rt-herd-c-v2"
    );
    #[cfg(unix)]
    assert_eq!(file_mode(&reg_path), 0o600, "magpie.json must stay 0600");
    assert_no_tmp_files(&cfg_dir);

    tok_task.abort();
    up_task.abort();
}

// ============================================================================
// Scenario 2: OAuth Refresh Failure Matrix + Hybrid Failover + Zero Leak
// ============================================================================

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn scenario2_oauth_refresh_failure_matrix_hybrid_failover_and_zero_secret_leak() {
    let (_tmp, home) = isolated_cjk_home();
    let expired_exp = now_unix_s().saturating_sub(600);

    let canary_email = "ceo-canary@secret-tenant.invalid";
    let canary_acct = "acct-canary-987654321";
    let canary_rt = "rt-canary-do-not-leak-xyz";
    let canary_id_tok = "id-token-canary-do-not-leak";
    let canary_backup_key = "sk-backup-canary-secret-key-999";
    let canary_err_echo = "ECHOED_SECRET_CANARY_FROM_TOKEN_SERVER";
    let canary_access_tok = mock_jwt(expired_exp, canary_acct, canary_email, "pro");

    // Fault modes:
    // 0 = 400 invalid_grant
    // 1 = 401 unauthorized
    // 2 = 500 internal server error
    // 3 = timeout hang (sleeps 10s)
    // 4 = invalid JSON
    // 5 = >1 MiB oversized response body (Content-Length declared, 1.5 MiB valid JSON)
    // 6 = >1 MiB oversized chunked streaming response body (no Content-Length)
    let fault_mode = Arc::new(AtomicUsize::new(0));
    let token_calls = Arc::new(AtomicUsize::new(0));

    let token_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let token_addr = token_listener.local_addr().unwrap();
    let tok_task = {
        let mode = Arc::clone(&fault_mode);
        let calls = Arc::clone(&token_calls);
        tokio::spawn(async move {
            let app = Router::new().fallback(move || {
                let m = mode.load(Ordering::SeqCst);
                let calls = Arc::clone(&calls);
                async move {
                    calls.fetch_add(1, Ordering::SeqCst);
                    match m {
                        0 => (
                            StatusCode::BAD_REQUEST,
                            Json(json!({
                                "error": "invalid_grant",
                                "error_description": format!("revoked {canary_rt} for {canary_email} {canary_err_echo}")
                            })),
                        )
                            .into_response(),
                        1 => (
                            StatusCode::UNAUTHORIZED,
                            Json(json!({
                                "error": "unauthorized_client",
                                "message": format!("bad {canary_acct} {canary_err_echo}")
                            })),
                        )
                            .into_response(),
                        2 => (
                            StatusCode::INTERNAL_SERVER_ERROR,
                            format!("internal crash {canary_err_echo} {canary_email}"),
                        )
                            .into_response(),
                        3 => {
                            tokio::time::sleep(Duration::from_secs(10)).await;
                            StatusCode::GATEWAY_TIMEOUT.into_response()
                        }
                        4 => (
                            StatusCode::OK,
                            [(header::CONTENT_TYPE, "application/json")],
                            format!("{{{{not-valid-json {canary_err_echo}"),
                        )
                            .into_response(),
                        5 => {
                            // 1.5 MiB valid JSON response with access_token — must be rejected for exceeding size cap!
                            let pad = "A".repeat(1_536 * 1024);
                            let big = format!(
                                "{{\"access_token\":\"oversized-tok-must-reject\",\"expires_in\":3600,\"padding\":\"{pad}\"}}"
                            );
                            (
                                StatusCode::OK,
                                [(header::CONTENT_TYPE, "application/json")],
                                big,
                            )
                                .into_response()
                        }
                        6 => {
                            // Chunked >1 MiB streaming response without Content-Length — must be cut off mid-stream!
                            let stream = async_stream::stream! {
                                yield Ok::<_, std::io::Error>(axum::body::Bytes::from_static(
                                    b"{\"access_token\":\"oversized-stream-tok\",\"padding\":\"",
                                ));
                                let chunk = axum::body::Bytes::from(vec![b'B'; 64 * 1024]);
                                for _ in 0..24 {
                                    yield Ok::<_, std::io::Error>(chunk.clone());
                                }
                                yield Ok::<_, std::io::Error>(axum::body::Bytes::from_static(b"\"}"));
                            };
                            (
                                StatusCode::OK,
                                [(header::CONTENT_TYPE, "application/json")],
                                Body::from_stream(stream),
                            )
                                .into_response()
                        }
                        _ => StatusCode::BAD_REQUEST.into_response(),
                    }
                }
            });
            axum::serve(token_listener, app).await.unwrap();
        })
    };

    // Mock primary OAuth upstream (should never accept expired/oversized token).
    let primary_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let primary_addr = primary_listener.local_addr().unwrap();
    let primary_task = tokio::spawn(async move {
        let app = Router::new().fallback(|| async {
            (
                StatusCode::UNAUTHORIZED,
                Json(json!({"error": "expired_or_invalid"})),
            )
        });
        axum::serve(primary_listener, app).await.unwrap();
    });

    // Mock fallback API-Key upstream.
    let backup_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let backup_addr = backup_listener.local_addr().unwrap();
    let backup_task = tokio::spawn(async move {
        let app = Router::new().fallback(move |req: Request| async move {
            assert_eq!(
                req.headers()
                    .get(header::AUTHORIZATION)
                    .and_then(|v| v.to_str().ok()),
                Some(format!("Bearer {canary_backup_key}").as_str())
            );
            Json(json!({
                "id": "resp_fallback_ok",
                "object": "response",
                "status": "completed",
                "model": "gpt-5.2",
                "output": [{
                    "type": "message",
                    "id": "msg_fb",
                    "role": "assistant",
                    "content": [{"type": "output_text", "text": "fallback-alive"}]
                }],
                "usage": {"input_tokens": 8, "output_tokens": 2, "total_tokens": 10}
            }))
        });
        axum::serve(backup_listener, app).await.unwrap();
    });

    let auth_path = home.join("codex-matrix.json");
    fs::write(
        &auth_path,
        json!({
            "tokens": {
                "access_token": canary_access_tok,
                "refresh_token": canary_rt,
                "id_token": canary_id_tok,
                "account_id": canary_acct
            }
        })
        .to_string(),
    )
    .unwrap();

    run_ok(
        &home,
        &[
            "auth",
            "import",
            "codex",
            "--from",
            auth_path.to_str().unwrap(),
            "--base-url",
            &format!("http://{primary_addr}/backend-api/codex"),
            "--token-url",
            &format!("http://{token_addr}/oauth/token"),
        ],
    );
    run_ok(
        &home,
        &[
            "provider",
            "add",
            "api-backup",
            "--protocol",
            "openai-responses",
            "--base-url",
            &format!("http://{backup_addr}"),
            "--api-key",
            canary_backup_key,
            "--models",
            "gpt-5.2",
        ],
    );
    run_ok(
        &home,
        &[
            "group",
            "add",
            "hybrid-matrix",
            "models=codex-oauth/gpt-5.3-codex,api-backup/gpt-5.2",
            "routing=failover",
        ],
    );
    // Reverse group: healthy API-key primary + expired/hanging OAuth backup (must never block primary!).
    run_ok(
        &home,
        &[
            "group",
            "add",
            "api-first",
            "models=api-backup/gpt-5.2,codex-oauth/gpt-5.3-codex",
            "routing=failover",
        ],
    );

    let gw = LiveGateway::start(
        &home,
        &["--upstream-timeout-secs", "1", "--duplicate-window-ms", "0"],
    )
    .await;
    let client = http_client();

    let all_canaries = [
        canary_access_tok.as_str(),
        canary_rt,
        canary_id_tok,
        canary_acct,
        canary_email,
        canary_backup_key,
        canary_err_echo,
    ];

    let cases = [
        (0usize, "400_invalid_grant", Duration::from_millis(2_000)),
        (1usize, "401_unauthorized", Duration::from_millis(2_000)),
        (2usize, "500_server_error", Duration::from_millis(2_000)),
        (3usize, "timeout_hang", Duration::from_millis(4_000)),
        (4usize, "invalid_json", Duration::from_millis(2_000)),
        (5usize, "oversized_1_5_mib_cl", Duration::from_millis(2_000)),
        (
            6usize,
            "oversized_1_5_mib_chunked",
            Duration::from_millis(2_000),
        ),
    ];

    for (mode, label, max_elapsed) in cases {
        fault_mode.store(mode, Ordering::SeqCst);

        // 1. Hybrid failover group MUST succeed cleanly via api-backup within budget.
        let started = Instant::now();
        let resp = client
            .post(gw.url("/v1/responses"))
            .json(&json!({
                "model": "group/hybrid-matrix",
                "input": format!("matrix-hybrid-{label}")
            }))
            .send()
            .await
            .unwrap();
        let elapsed = started.elapsed();
        assert_eq!(
            resp.status(),
            StatusCode::OK,
            "hybrid failover must succeed on {label}"
        );
        assert_eq!(
            resp.headers()["x-magpie-provider"],
            "api-backup",
            "must fail over to api-backup on {label}"
        );
        assert!(
            elapsed < max_elapsed,
            "hybrid failover on {label} took {elapsed:?} (limit {max_elapsed:?})"
        );
        let body_text = resp.text().await.unwrap();
        assert!(body_text.contains("fallback-alive"), "{label}: {body_text}");
        for secret in all_canaries {
            assert!(
                !body_text.contains(secret),
                "hybrid response leaked {secret} on {label}"
            );
        }

        // 2. Direct call to broken single OAuth provider returns 401 oauth_refresh_failed with zero leakage.
        let direct = client
            .post(gw.url("/v1/responses"))
            .json(&json!({
                "model": "codex-oauth/gpt-5.3-codex",
                "input": format!("matrix-direct-{label}")
            }))
            .send()
            .await
            .unwrap();
        assert_eq!(
            direct.status(),
            StatusCode::UNAUTHORIZED,
            "direct OAuth call must fail with 401 on {label}"
        );
        let direct_hdrs = format!("{:?}", direct.headers());
        let direct_body = direct.text().await.unwrap();
        let direct_json: Value = serde_json::from_str(&direct_body).unwrap();
        assert_eq!(direct_json["error"]["code"], "oauth_refresh_failed");
        for secret in all_canaries {
            assert!(
                !direct_body.contains(secret) && !direct_hdrs.contains(secret),
                "direct 401 leaked {secret} on {label}"
            );
        }
    }

    // Lazy OAuth refresh check: when api-backup is primary and hanging codex-oauth is backup,
    // forwarding to api-first must NOT touch the hanging token server!
    fault_mode.store(3, Ordering::SeqCst);
    let calls_before = token_calls.load(Ordering::SeqCst);
    let t0 = Instant::now();
    let lazy_resp = client
        .post(gw.url("/v1/responses"))
        .json(&json!({
            "model": "group/api-first",
            "input": "primary-is-healthy-do-not-touch-backup-oauth"
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(lazy_resp.status(), StatusCode::OK);
    assert!(
        t0.elapsed() < Duration::from_millis(2_000),
        "healthy primary must not block on backup OAuth refresh (took {:?})",
        t0.elapsed()
    );
    assert_eq!(
        token_calls.load(Ordering::SeqCst),
        calls_before,
        "backup OAuth token endpoint must not be called when primary succeeds"
    );

    // Exhaustive secret leak audit across /api/status, stderr logs, and CLI JSON outputs.
    let status_text = client
        .get(gw.url("/api/status"))
        .send()
        .await
        .unwrap()
        .text()
        .await
        .unwrap();
    let stderr_text = gw.all_stderr();
    let cli_auth_status = run_ok(&home, &["auth", "status", "--json"]);
    let cli_prov_list = run_ok(&home, &["provider", "list", "--json"]);
    for (surface, text) in [
        ("/api/status", status_text.as_str()),
        ("gateway stderr", stderr_text.as_str()),
        ("auth status --json", cli_auth_status.as_str()),
        ("provider list --json", cli_prov_list.as_str()),
    ] {
        for secret in all_canaries {
            assert!(!text.contains(secret), "{surface} leaked secret: {secret}");
        }
    }

    tok_task.abort();
    primary_task.abort();
    backup_task.abort();
}

// ============================================================================
// Scenario 3: Protocol SSE Truncation & 429/503 Storm + Exact Ledger + Breakers
// ============================================================================

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn scenario3_protocol_sse_truncation_429_503_storm_ledger_and_breakers() {
    let (_tmp, home) = isolated_cjk_home();

    // Primary mock upstream:
    // - For requests containing "storm-failover": alternates 429 and 503 across all 3 protocols.
    // - For requests containing "truncate-sse": returns HTTP 200 SSE that truncates mid-stream!
    let storm_counter = Arc::new(AtomicUsize::new(0));
    let storm_counter_c = Arc::clone(&storm_counter);
    let primary_hits = Arc::new(AtomicUsize::new(0));
    let primary_hits_c = Arc::clone(&primary_hits);

    let primary_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let primary_addr = primary_listener.local_addr().unwrap();
    let primary_task = tokio::spawn(async move {
        let app = Router::new().fallback(move |req: Request| {
            let ctr = Arc::clone(&storm_counter_c);
            let hits = Arc::clone(&primary_hits_c);
            async move {
                hits.fetch_add(1, Ordering::SeqCst);
                let path = req.uri().path().to_owned();
                let raw = to_bytes(req.into_body(), 1 << 20).await.unwrap();
                let body_str = String::from_utf8_lossy(&raw);

                if body_str.contains("storm-failover") {
                    let n = ctr.fetch_add(1, Ordering::SeqCst);
                    return if (n & 1) == 0 {
                        (
                            StatusCode::TOO_MANY_REQUESTS,
                            Json(json!({"error": {"message": "rate limited"}})),
                        )
                            .into_response()
                    } else {
                        (
                            StatusCode::SERVICE_UNAVAILABLE,
                            Json(json!({"error": {"message": "overloaded"}})),
                        )
                            .into_response()
                    };
                }

                if body_str.contains("truncate-sse") {
                    let truncated_payload: &'static str = if path.ends_with("/chat/completions") {
                        // Delta without finish_reason or [DONE] -> incomplete_chat_stream
                        "data: {\"id\":\"chat_trunc\",\"object\":\"chat.completion.chunk\",\"choices\":[{\"index\":0,\"delta\":{\"role\":\"assistant\",\"content\":\"half\"},\"finish_reason\":null}],\"usage\":{\"prompt_tokens\":555,\"completion_tokens\":5}}\n\n"
                    } else if path.ends_with("/messages") {
                        // message_start (with early input_tokens!) + delta without message_stop -> incomplete_messages_stream
                        concat!(
                            "event: message_start\n",
                            "data: {\"type\":\"message_start\",\"message\":{\"id\":\"msg_trunc\",\"usage\":{\"input_tokens\":777,\"output_tokens\":3}}}\n\n",
                            "event: content_block_delta\n",
                            "data: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"text_delta\",\"text\":\"half\"}}\n\n"
                        )
                    } else {
                        // Responses / Codex SSE: created + item + delta without response.completed -> incomplete_responses_stream
                        concat!(
                            "event: response.created\n",
                            "data: {\"type\":\"response.created\",\"response\":{\"id\":\"resp_trunc\",\"status\":\"in_progress\"}}\n\n",
                            "event: response.output_item.added\n",
                            "data: {\"type\":\"response.output_item.added\",\"output_index\":0,\"item\":{\"type\":\"message\",\"id\":\"msg_t1\",\"role\":\"assistant\",\"content\":[]}}\n\n",
                            "event: response.output_text.delta\n",
                            "data: {\"type\":\"response.output_text.delta\",\"output_index\":0,\"item_id\":\"msg_t1\",\"delta\":\"half\"}\n\n"
                        )
                    };
                    return (
                        [(header::CONTENT_TYPE, "text/event-stream")],
                        Body::from(truncated_payload),
                    )
                        .into_response();
                }

                StatusCode::BAD_REQUEST.into_response()
            }
        });
        axum::serve(primary_listener, app).await.unwrap();
    });

    // Backup mock upstream: serves valid complete SSE for all 3 protocols with exact usage counts.
    let backup_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let backup_addr = backup_listener.local_addr().unwrap();
    let backup_task = tokio::spawn(async move {
        let app = Router::new().fallback(move |req: Request| async move {
            let path = req.uri().path().to_owned();
            if path.ends_with("/chat/completions") {
                let sse = concat!(
                    "data: {\"id\":\"chat_ok\",\"object\":\"chat.completion.chunk\",\"choices\":[{\"index\":0,\"delta\":{\"role\":\"assistant\",\"content\":\"ok\"},\"finish_reason\":null}]}\n\n",
                    "data: {\"id\":\"chat_ok\",\"object\":\"chat.completion.chunk\",\"choices\":[{\"index\":0,\"delta\":{},\"finish_reason\":\"stop\"}]}\n\n",
                    "data: {\"id\":\"chat_ok\",\"object\":\"chat.completion.chunk\",\"choices\":[],\"usage\":{\"prompt_tokens\":11,\"completion_tokens\":7,\"total_tokens\":18}}\n\n",
                    "data: [DONE]\n\n"
                );
                ([(header::CONTENT_TYPE, "text/event-stream")], sse).into_response()
            } else if path.ends_with("/messages") {
                let sse = concat!(
                    "event: message_start\n",
                    "data: {\"type\":\"message_start\",\"message\":{\"id\":\"msg_ok\",\"usage\":{\"input_tokens\":17,\"output_tokens\":1}}}\n\n",
                    "event: content_block_delta\n",
                    "data: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"text_delta\",\"text\":\"ok\"}}\n\n",
                    "event: message_delta\n",
                    "data: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"end_turn\"},\"usage\":{\"output_tokens\":11}}\n\n",
                    "event: message_stop\n",
                    "data: {\"type\":\"message_stop\"}\n\n"
                );
                ([(header::CONTENT_TYPE, "text/event-stream")], sse).into_response()
            } else {
                (
                    [(header::CONTENT_TYPE, "text/event-stream")],
                    codex_complete_sse("ok", 13, 9),
                )
                    .into_response()
            }
        });
        axum::serve(backup_listener, app).await.unwrap();
    });

    // Register primary + backup providers for all 3 protocols + Codex OAuth provider for SSE collection test.
    for (name, proto, url) in [
        ("chat-pri", "openai", format!("http://{primary_addr}")),
        ("chat-bak", "openai", format!("http://{backup_addr}")),
        (
            "resp-pri",
            "openai-responses",
            format!("http://{primary_addr}"),
        ),
        (
            "resp-bak",
            "openai-responses",
            format!("http://{backup_addr}"),
        ),
        ("ant-pri", "anthropic", format!("http://{primary_addr}")),
        ("ant-bak", "anthropic", format!("http://{backup_addr}")),
    ] {
        run_ok(
            &home,
            &[
                "provider",
                "add",
                name,
                "--protocol",
                proto,
                "--base-url",
                &url,
                "--api-key",
                "sk-test-key",
            ],
        );
    }
    for (g, models) in [
        ("chat-pool", "models=chat-pri/gpt-5.2,chat-bak/gpt-5.2"),
        ("resp-pool", "models=resp-pri/gpt-5.2,resp-bak/gpt-5.2"),
        (
            "ant-pool",
            "models=ant-pri/claude-sonnet-4-6,ant-bak/claude-sonnet-4-6",
        ),
    ] {
        run_ok(&home, &["group", "add", g, models, "routing=failover"]);
    }

    // Codex OAuth provider pointed at primary (to test non-streaming SSE collection truncation!).
    let codex_auth = home.join("codex-trunc.json");
    fs::write(
        &codex_auth,
        json!({
            "tokens": {
                "access_token": mock_jwt(now_unix_s() + 7_200, "acct-trunc", "t@t.invalid", "plus"),
                "refresh_token": "rt-trunc",
                "account_id": "acct-trunc"
            }
        })
        .to_string(),
    )
    .unwrap();
    run_ok(
        &home,
        &[
            "auth",
            "import",
            "codex",
            "--name",
            "codex-trunc",
            "--from",
            codex_auth.to_str().unwrap(),
            "--base-url",
            &format!("http://{primary_addr}/backend-api/codex"),
        ],
    );

    let gw = LiveGateway::start(
        &home,
        &[
            "--failover-on-5xx",
            "--max-task-requests",
            "3",
            "--max-identical-requests",
            "2",
            "--duplicate-window-ms",
            "5000",
        ],
    )
    .await;
    let client = http_client();

    // --- Part A: 429/503 alternating storm across all 3 protocols (4 reqs each = 12 total) ---
    for i in 0..4 {
        let r_chat = client
            .post(gw.url("/v1/chat/completions"))
            .json(&json!({
                "model": "group/chat-pool",
                "stream": true,
                "messages": [{"role": "user", "content": format!("storm-failover chat {i}")}]
            }))
            .send()
            .await
            .unwrap();
        assert_eq!(r_chat.status(), StatusCode::OK);
        assert_eq!(r_chat.headers()["x-magpie-provider"], "chat-bak");
        let txt = r_chat.text().await.unwrap();
        assert!(txt.contains("[DONE]"), "{txt}");

        let r_resp = client
            .post(gw.url("/v1/responses"))
            .json(&json!({
                "model": "group/resp-pool",
                "stream": true,
                "input": format!("storm-failover resp {i}")
            }))
            .send()
            .await
            .unwrap();
        assert_eq!(r_resp.status(), StatusCode::OK);
        assert_eq!(r_resp.headers()["x-magpie-provider"], "resp-bak");
        let txt = r_resp.text().await.unwrap();
        assert!(txt.contains("response.completed"), "{txt}");

        let r_ant = client
            .post(gw.url("/v1/messages"))
            .json(&json!({
                "model": "group/ant-pool",
                "max_tokens": 32,
                "stream": true,
                "messages": [{"role": "user", "content": format!("storm-failover ant {i}")}]
            }))
            .send()
            .await
            .unwrap();
        assert_eq!(r_ant.status(), StatusCode::OK);
        assert_eq!(r_ant.headers()["x-magpie-provider"], "ant-bak");
        let txt = r_ant.text().await.unwrap();
        assert!(txt.contains("message_stop"), "{txt}");
    }

    // --- Part B: Mid-stream truncated SSE across all 3 protocols + Codex non-streaming collector ---
    // 1) OpenAI Chat truncated SSE
    let t_chat = client
        .post(gw.url("/v1/chat/completions"))
        .header("x-magpie-task-id", "trunc-task")
        .json(&json!({
            "model": "chat-pri/gpt-5.2",
            "stream": true,
            "messages": [{"role": "user", "content": "truncate-sse chat"}]
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(t_chat.status(), StatusCode::OK);
    assert!(
        t_chat.text().await.is_err(),
        "truncated OpenAI Chat SSE must abort stream with read error"
    );

    // 2) OpenAI Responses truncated SSE
    let t_resp = client
        .post(gw.url("/v1/responses"))
        .header("x-magpie-task-id", "trunc-task")
        .json(&json!({
            "model": "resp-pri/gpt-5.2",
            "stream": true,
            "input": "truncate-sse resp"
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(t_resp.status(), StatusCode::OK);
    assert!(
        t_resp.text().await.is_err(),
        "truncated OpenAI Responses SSE must abort stream with read error"
    );

    // 3) Anthropic truncated SSE (carries early message_start input_tokens=777, output_tokens=3!)
    let t_ant = client
        .post(gw.url("/v1/messages"))
        .header("x-magpie-task-id", "trunc-task")
        .json(&json!({
            "model": "ant-pri/claude-sonnet-4-6",
            "max_tokens": 32,
            "stream": true,
            "messages": [{"role": "user", "content": "truncate-sse ant"}]
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(t_ant.status(), StatusCode::OK);
    assert!(
        t_ant.text().await.is_err(),
        "truncated Anthropic SSE must abort stream with read error"
    );

    // 4) Codex OAuth non-streaming SSE collector (stream: false) on truncated backend SSE!
    let t_codex = client
        .post(gw.url("/v1/responses"))
        .json(&json!({
            "model": "codex-trunc/gpt-5.3-codex",
            "input": "truncate-sse codex-nonstream"
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(
        t_codex.status(),
        StatusCode::BAD_GATEWAY,
        "truncated Codex backend SSE must return 502, never fabricate completed 200 OK"
    );

    // Give async stream Drop handlers a moment to flush ledger updates.
    tokio::time::sleep(Duration::from_millis(120)).await;

    // Verify exact usage_ledger + task ledger accounting (zero phantom tokens, zero double-charging!).
    let st: Value = client
        .get(gw.url("/api/status"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let by_prov = &st["usage_ledger"]["by_provider"];

    // Primaries: 4 failovers + 1 truncated error each, ZERO successes, ZERO tokens, ZERO cost!
    for pri in ["chat-pri", "resp-pri", "ant-pri"] {
        assert_eq!(by_prov[pri]["failovers"], 4, "{pri} failovers");
        assert_eq!(by_prov[pri]["success"], 0, "{pri} must have 0 successes");
        assert_eq!(by_prov[pri]["errors"], 5, "{pri} must have 4+1 errors");
        assert_eq!(
            by_prov[pri]["input_tokens"], 0,
            "{pri} must have 0 phantom input_tokens"
        );
        assert_eq!(
            by_prov[pri]["output_tokens"], 0,
            "{pri} must have 0 phantom output_tokens"
        );
        assert_eq!(
            by_prov[pri]["estimated_input_tokens"], 0,
            "{pri} must have 0 estimated input tokens"
        );
        assert_eq!(
            by_prov[pri]["estimated_output_tokens"], 0,
            "{pri} must have 0 estimated output tokens"
        );
        assert_eq!(by_prov[pri]["cost_usd"], 0.0, "{pri} must have $0 cost");
    }
    assert_eq!(by_prov["codex-trunc"]["success"], 0);
    assert_eq!(by_prov["codex-trunc"]["input_tokens"], 0);
    assert_eq!(by_prov["codex-trunc"]["output_tokens"], 0);

    // Backups: exact 4 successes and exact token sums (no double counting!).
    assert_eq!(by_prov["chat-bak"]["success"], 4);
    assert_eq!(by_prov["chat-bak"]["input_tokens"], 44); // 4 * 11
    assert_eq!(by_prov["chat-bak"]["output_tokens"], 28); // 4 * 7

    assert_eq!(by_prov["resp-bak"]["success"], 4);
    assert_eq!(by_prov["resp-bak"]["input_tokens"], 52); // 4 * 13
    assert_eq!(by_prov["resp-bak"]["output_tokens"], 36); // 4 * 9

    assert_eq!(by_prov["ant-bak"]["success"], 4);
    assert_eq!(by_prov["ant-bak"]["input_tokens"], 68); // 4 * 17
    assert_eq!(by_prov["ant-bak"]["output_tokens"], 44); // 4 * 11

    // Task ledger for `trunc-task` (3 truncated requests, 0 completed) must have ZERO phantom tokens!
    let trunc_task = st["tasks"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["id"] == "trunc-task")
        .unwrap();
    assert_eq!(trunc_task["requests"]["used"], 3);
    assert!(
        trunc_task["model_tokens"]["input"].is_null(),
        "truncated streams must not leak phantom input tokens into task ledger: {trunc_task}"
    );
    assert!(
        trunc_task["model_tokens"]["output"].is_null(),
        "truncated streams must not leak phantom output tokens into task ledger: {trunc_task}"
    );

    // --- Part C: Budget Circuit Breaker & Duplicate Loop Breaker Linkage ---
    // 1) `trunc-task` already hit 3/3 max_task_requests -> 4th request must be blocked BEFORE upstream!
    let hits_before_budget = primary_hits.load(Ordering::SeqCst);
    let over_budget = client
        .post(gw.url("/v1/chat/completions"))
        .header("x-magpie-task-id", "trunc-task")
        .json(&json!({
            "model": "group/chat-pool",
            "stream": true,
            "messages": [{"role": "user", "content": "storm-failover over-budget"}]
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(over_budget.status(), StatusCode::BAD_REQUEST);
    assert_eq!(over_budget.headers()["x-should-retry"], "false");
    let ob_json: Value = over_budget.json().await.unwrap();
    assert_eq!(ob_json["error"]["code"], "task_requests_exceeded");
    assert_eq!(
        primary_hits.load(Ordering::SeqCst),
        hits_before_budget,
        "budget circuit breaker must block before touching upstream"
    );

    // 2) Duplicate loop breaker: 3rd identical request within 5s window blocked before upstream!
    let loop_payload = json!({
        "model": "group/chat-pool",
        "stream": true,
        "messages": [{"role": "user", "content": "storm-failover identical-loop-prompt"}]
    });
    for _ in 0..2 {
        let r = client
            .post(gw.url("/v1/chat/completions"))
            .header("x-magpie-task-id", "loop-task")
            .json(&loop_payload)
            .send()
            .await
            .unwrap();
        assert_eq!(r.status(), StatusCode::OK);
        let _ = r.text().await.unwrap();
    }
    let hits_before_loop = primary_hits.load(Ordering::SeqCst);
    let looped = client
        .post(gw.url("/v1/chat/completions"))
        .header("x-magpie-task-id", "loop-task")
        .json(&loop_payload)
        .send()
        .await
        .unwrap();
    assert_eq!(looped.status(), StatusCode::BAD_REQUEST);
    assert_eq!(looped.headers()["x-should-retry"], "false");
    let loop_json: Value = looped.json().await.unwrap();
    assert_eq!(loop_json["error"]["code"], "duplicate_request");
    assert_eq!(
        primary_hits.load(Ordering::SeqCst),
        hits_before_loop,
        "duplicate loop breaker must block before touching upstream"
    );

    let stderr_text = gw.all_stderr();
    assert!(stderr_text.contains("incomplete_chat_stream"));
    assert!(stderr_text.contains("incomplete_responses_stream"));
    assert!(stderr_text.contains("incomplete_messages_stream"));

    primary_task.abort();
    backup_task.abort();
}

// ============================================================================
// Scenario 4: CRLF + Symlink + 0600 Restore & Concurrent Multi-Process Races
// ============================================================================

#[test]
fn scenario4a_config_takeover_crlf_symlink_0600_byte_exact_restore() {
    let (tmp, home) = isolated_cjk_home();
    let real_dir = tmp.path().join("真实 配置目录");
    fs::create_dir_all(&real_dir).unwrap();

    // Prepare 5 CRLF files in a separate backing directory with strict 0600 permissions.
    let fixtures: Vec<(&str, PathBuf, PathBuf, Vec<u8>)> = vec![
        (
            "claude",
            real_dir.join("claude-settings.json"),
            home.join(".claude").join("settings.json"),
            b"{\r\n  \"apiKeyHelper\": \"/usr/local/bin/corp-helper\",\r\n  \"env\": {\r\n    \"CUSTOM_FLAG\": \"keep-me\"\r\n  }\r\n}\r\n".to_vec(),
        ),
        (
            "codex",
            real_dir.join("codex-config.toml"),
            home.join(".codex").join("config.toml"),
            b"# CRLF Codex config\r\nmodel = \"gpt-5.3-codex\"\r\nmodel_provider = \"corp-proxy\"\r\n\r\n[model_providers.corp-proxy]\r\nname = \"Corp\"\r\nbase_url = \"https://corp.invalid/v1\"\r\n".to_vec(),
        ),
        (
            "opencode",
            real_dir.join("opencode.json"),
            home.join(".config").join("opencode").join("opencode.json"),
            b"{\r\n  \"theme\": \"dark\",\r\n  \"provider\": {}\r\n}\r\n".to_vec(),
        ),
        (
            "gemini",
            real_dir.join("gemini-settings.json"),
            home.join(".gemini").join("settings.json"),
            b"{\r\n  \"theme\": \"Default\"\r\n}\r\n".to_vec(),
        ),
        (
            "gemini-env",
            real_dir.join("gemini.env"),
            home.join(".gemini").join(".env"),
            b"# CRLF Gemini env\r\nCUSTOM_GEMINI=1\r\nGEMINI_API_KEY=real-key-stay\r\n".to_vec(),
        ),
    ];

    for (_label, real_path, client_path, content) in &fixtures {
        fs::create_dir_all(client_path.parent().unwrap()).unwrap();
        fs::write(real_path, content).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(real_path, fs::Permissions::from_mode(0o600)).unwrap();
            std::os::unix::fs::symlink(real_path, client_path).unwrap();
        }
        #[cfg(not(unix))]
        {
            fs::write(client_path, content).unwrap();
        }
    }

    // 1) Connect all clients
    run_ok(&home, &["connect", "all"]);

    // Verify symlinks stayed symlinks, 0600 permissions preserved on targets & sidecars, and CRLF preserved in TOML/.env.
    for (label, real_path, client_path, orig) in &fixtures {
        #[cfg(unix)]
        {
            assert!(
                fs::symlink_metadata(client_path)
                    .unwrap()
                    .file_type()
                    .is_symlink(),
                "{label}: connect must not replace symlink with regular file"
            );
            assert_eq!(
                file_mode(real_path),
                0o600,
                "{label}: target must stay 0600 after connect"
            );
            let managed_path = if *label == "codex" {
                client_path.with_file_name("magpie-rust.config.toml")
            } else {
                client_path.clone()
            };
            let mut bak = managed_path.as_os_str().to_owned();
            bak.push(".magpie-rust.bak");
            let mut meta = managed_path.as_os_str().to_owned();
            meta.push(".magpie-rust.json");
            assert_eq!(file_mode(Path::new(&bak)), 0o600, "{label}: .bak 0600");
            assert_eq!(file_mode(Path::new(&meta)), 0o600, "{label}: .json 0600");
        }
        let target_path = if cfg!(unix) { real_path } else { client_path };
        if *label == "codex" {
            assert_eq!(fs::read(target_path).unwrap(), *orig);
            let profile = client_path.with_file_name("magpie-rust.config.toml");
            assert!(
                fs::read_to_string(profile)
                    .unwrap()
                    .contains("[model_providers.magpie-rust]")
            );
        }
        if matches!(*label, "codex" | "gemini-env") {
            let connected = fs::read_to_string(target_path).unwrap();
            assert!(
                connected.contains("\r\n"),
                "{label}: connected file must preserve CRLF"
            );
        }
    }

    let doc_connected: Value =
        serde_json::from_str(&run_ok(&home, &["doctor", "--clients-only", "--json"])).unwrap();
    for c in ["claude", "codex", "opencode", "gemini"] {
        assert_eq!(
            doc_connected["clients"][c], true,
            "{c} must report connected"
        );
    }

    // 2) Disconnect all clients -> byte-for-byte restoration!
    run_ok(&home, &["disconnect", "all"]);

    for (label, real_path, client_path, orig) in &fixtures {
        let target_path = if cfg!(unix) { real_path } else { client_path };
        #[cfg(unix)]
        {
            assert!(
                fs::symlink_metadata(client_path)
                    .unwrap()
                    .file_type()
                    .is_symlink(),
                "{label}: disconnect must preserve symlink"
            );
            assert_eq!(
                file_mode(real_path),
                0o600,
                "{label}: disconnect must preserve 0600 permissions"
            );
        }
        let restored = fs::read(target_path).unwrap();
        assert_eq!(
            restored, *orig,
            "{label}: disconnect must restore exact original bytes (including CRLF)"
        );
        let mut bak = client_path.as_os_str().to_owned();
        bak.push(".magpie-rust.bak");
        let mut meta = client_path.as_os_str().to_owned();
        meta.push(".magpie-rust.json");
        assert!(!Path::new(&bak).exists(), "{label}: .bak must be removed");
        assert!(!Path::new(&meta).exists(), "{label}: .json must be removed");
        if *label == "codex" {
            let profile = client_path.with_file_name("magpie-rust.config.toml");
            for suffix in ["", ".magpie-rust.bak", ".magpie-rust.json"] {
                assert!(!PathBuf::from(format!("{}{suffix}", profile.display())).exists());
            }
        }
        assert_no_tmp_files(client_path.parent().unwrap());
    }
    // 3) Re-wire via `claude <provider/model>` on top of CRLF+symlink+0600, then disconnect -> still byte-exact!
    run_ok(
        &home,
        &[
            "provider",
            "add",
            "wire-test",
            "--protocol",
            "anthropic",
            "--base-url",
            "http://127.0.0.1:19998",
            "--api-key",
            "sk-wire-test",
        ],
    );
    run_ok(&home, &["claude", "wire-test/claude-sonnet-4-6"]);
    run_ok(&home, &["disconnect", "claude"]);
    {
        let (_label, real_path, client_path, orig) = &fixtures[0];
        let target_path = if cfg!(unix) { real_path } else { client_path };
        #[cfg(unix)]
        {
            assert!(
                fs::symlink_metadata(client_path)
                    .unwrap()
                    .file_type()
                    .is_symlink()
            );
            assert_eq!(file_mode(real_path), 0o600);
        }
        assert_eq!(fs::read(target_path).unwrap(), *orig);
        assert_no_tmp_files(client_path.parent().unwrap());
    }
    assert_no_tmp_files(&real_dir);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn scenario4b_concurrent_multiprocess_auth_import_provider_add_and_gateway_hot_reload() {
    let (_tmp, home) = isolated_cjk_home();
    let future_exp = now_unix_s() + 7_200;

    // Seed 1 initial provider so the gateway starts with a valid registry.
    run_ok(
        &home,
        &[
            "provider",
            "add",
            "seed-provider",
            "--protocol",
            "openai",
            "--base-url",
            "http://127.0.0.1:19999",
            "--api-key",
            "sk-seed-secret",
            "--models",
            "seed-m",
        ],
    );

    // Pre-write 6 isolated Codex credential files (zero real credential access!).
    let mut auth_files = Vec::new();
    for i in 0..6 {
        let p = home.join(format!("race-codex-{i}.json"));
        let tok = mock_jwt(
            future_exp,
            &format!("acct-race-{i}"),
            &format!("race{i}@isolated.invalid"),
            "plus",
        );
        fs::write(
            &p,
            json!({
                "tokens": {
                    "access_token": tok,
                    "refresh_token": format!("rt-race-secret-{i}"),
                    "account_id": format!("acct-race-{i}")
                }
            })
            .to_string(),
        )
        .unwrap();
        auth_files.push(p);
    }

    let gw = LiveGateway::start(&home, &[]).await;
    let client = http_client();

    // Continuously poll /api/status, /v1/models, and CLI `provider list` on the live gateway
    // during the 12-process mutation storm (exercises concurrent readers + writers on Windows & Unix).
    let stop_poller = Arc::new(AtomicBool::new(false));
    let poller_errors = Arc::new(AtomicUsize::new(0));
    let poller = {
        let stop = Arc::clone(&stop_poller);
        let errs = Arc::clone(&poller_errors);
        let c = client.clone();
        let status_url = gw.url("/api/status");
        let models_url = gw.url("/v1/models");
        tokio::spawn(async move {
            while !stop.load(Ordering::Relaxed) {
                let r1 = c.get(&status_url).send().await;
                let r2 = c.get(&models_url).send().await;
                if !r1.is_ok_and(|r| r.status().is_success())
                    || !r2.is_ok_and(|r| r.status().is_success())
                {
                    errs.fetch_add(1, Ordering::SeqCst);
                }
                tokio::time::sleep(Duration::from_millis(2)).await;
            }
        })
    };

    // Launch 12 concurrent OS child processes (6 `provider add` + 6 `auth import`) synchronized by a Barrier.
    let barrier = Arc::new(std::sync::Barrier::new(12));
    let mut threads = Vec::with_capacity(12);
    for i in 0..6 {
        let h = home.clone();
        let b = Arc::clone(&barrier);
        threads.push(std::thread::spawn(move || {
            b.wait();
            let name = format!("race-api-{i}");
            let key = format!("sk-race-secret-{i}");
            let model = format!("m-{i}");
            let out = run_bin(
                &h,
                &[
                    "provider",
                    "add",
                    &name,
                    "--protocol",
                    "openai",
                    "--base-url",
                    "http://127.0.0.1:19999",
                    "--api-key",
                    &key,
                    "--models",
                    &model,
                ],
            );
            assert!(
                out.status.success(),
                "provider add {name} failed: {}",
                String::from_utf8_lossy(&out.stderr)
            );
        }));
    }
    for (i, auth_file) in auth_files.into_iter().enumerate() {
        let h = home.clone();
        let b = Arc::clone(&barrier);
        threads.push(std::thread::spawn(move || {
            b.wait();
            let name = format!("race-oauth-{i}");
            let out = run_bin(
                &h,
                &[
                    "auth",
                    "import",
                    "codex",
                    "--name",
                    &name,
                    "--from",
                    auth_file.to_str().unwrap(),
                    "--base-url",
                    "http://127.0.0.1:19999/backend-api/codex",
                ],
            );
            assert!(
                out.status.success(),
                "auth import {name} failed: {}",
                String::from_utf8_lossy(&out.stderr)
            );
        }));
    }

    for t in threads {
        t.join().unwrap();
    }

    stop_poller.store(true, Ordering::Relaxed);
    poller.await.unwrap();
    assert_eq!(
        poller_errors.load(Ordering::SeqCst),
        0,
        "live gateway must serve zero errors during concurrent config mutations"
    );

    // Verify magpie.json is intact, 0600, contains ALL 13 providers (seed + 6 api + 6 oauth), and zero temp files remain.
    let cfg_dir = home.join(".config").join("magpie-rust");
    let reg_path = cfg_dir.join("magpie.json");
    let reg_json: Value = serde_json::from_str(&fs::read_to_string(&reg_path).unwrap()).unwrap();
    let provs = reg_json["providers"].as_object().unwrap();
    assert_eq!(
        provs.len(),
        13,
        "concurrent writers must not clobber each other; found providers: {:?}",
        provs.keys().collect::<Vec<_>>()
    );
    assert!(provs.contains_key("seed-provider"));
    for i in 0..6 {
        assert!(provs.contains_key(&format!("race-api-{i}")));
        assert!(provs.contains_key(&format!("race-oauth-{i}")));
    }
    #[cfg(unix)]
    assert_eq!(file_mode(&reg_path), 0o600, "magpie.json must stay 0600");
    assert_no_tmp_files(&cfg_dir);

    // Live gateway MUST hot-reload and expose all 13 providers via /api/status without leaking secrets!
    let status_text = client
        .get(gw.url("/api/status"))
        .send()
        .await
        .unwrap()
        .text()
        .await
        .unwrap();
    let status_json: Value = serde_json::from_str(&status_text).unwrap();
    assert_eq!(
        status_json["providers"].as_array().unwrap().len(),
        13,
        "live gateway must hot-reload all 13 providers"
    );
    for i in 0..6 {
        assert!(!status_text.contains(&format!("sk-race-secret-{i}")));
        assert!(!status_text.contains(&format!("rt-race-secret-{i}")));
        assert!(!status_text.contains(&format!("acct-race-{i}")));
        assert!(!status_text.contains(&format!("race{i}@isolated.invalid")));
    }
}

// ============================================================================
// Scenario 5: Reproducible Release Quantitative Performance Benchmark
// Run with:
//   cargo test --release --locked --test adversarial_validation \
//     scenario5_release_quantitative_benchmark -- --ignored --nocapture
// ============================================================================

#[cfg(unix)]
fn sample_rss_kib(pid: u32) -> Option<u64> {
    let out = StdCommand::new("ps")
        .args(["-o", "rss=", "-p", &pid.to_string()])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    String::from_utf8_lossy(&out.stdout).trim().parse().ok()
}

#[cfg(not(unix))]
fn sample_rss_kib(_pid: u32) -> Option<u64> {
    None
}

fn percentile_ms(sorted: &[f64], p: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let idx = (((sorted.len() - 1) as f64) * p).round() as usize;
    sorted[idx.min(sorted.len() - 1)]
}

#[tokio::test(flavor = "multi_thread", worker_threads = 8)]
#[ignore = "quantitative release benchmark; run explicitly with --release -- --ignored --nocapture"]
async fn scenario5_release_quantitative_benchmark() {
    let (_tmp, home) = isolated_cjk_home();
    let bin_path = Path::new(magpie_bin());
    let bin_bytes = fs::metadata(bin_path).unwrap().len();
    let bin_mib = bin_bytes as f64 / (1024.0 * 1024.0);

    // 1. CLI cold start (`--version`, 20 iterations)
    let mut cli_ms = Vec::with_capacity(20);
    for _ in 0..20 {
        let t0 = Instant::now();
        let out = run_bin(&home, &["--version"]);
        assert!(out.status.success());
        cli_ms.push(t0.elapsed().as_secs_f64() * 1000.0);
    }
    cli_ms.sort_by(f64::total_cmp);

    // 2. High-speed local mock SSE upstream (4 realistic OpenAI Chat SSE chunks per request)
    let upstream_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let upstream_addr = upstream_listener.local_addr().unwrap();
    let upstream_task = tokio::spawn(async move {
        let app = Router::new().fallback(|| async {
            let stream = async_stream::stream! {
                yield Ok::<_, std::io::Error>(axum::body::Bytes::from_static(
                    b"data: {\"id\":\"chatcmpl_b\",\"object\":\"chat.completion.chunk\",\"choices\":[{\"index\":0,\"delta\":{\"role\":\"assistant\",\"content\":\"Hel\"},\"finish_reason\":null}]}\n\n",
                ));
                yield Ok::<_, std::io::Error>(axum::body::Bytes::from_static(
                    b"data: {\"id\":\"chatcmpl_b\",\"object\":\"chat.completion.chunk\",\"choices\":[{\"index\":0,\"delta\":{\"content\":\"lo!\"},\"finish_reason\":null}]}\n\n",
                ));
                yield Ok::<_, std::io::Error>(axum::body::Bytes::from_static(
                    b"data: {\"id\":\"chatcmpl_b\",\"object\":\"chat.completion.chunk\",\"choices\":[{\"index\":0,\"delta\":{},\"finish_reason\":\"stop\"}],\"usage\":{\"prompt_tokens\":16,\"completion_tokens\":8,\"total_tokens\":24}}\n\n",
                ));
                yield Ok::<_, std::io::Error>(axum::body::Bytes::from_static(b"data: [DONE]\n\n"));
            };
            (
                [(header::CONTENT_TYPE, "text/event-stream")],
                Body::from_stream(stream),
            )
        });
        axum::serve(upstream_listener, app).await.unwrap();
    });

    run_ok(
        &home,
        &[
            "provider",
            "add",
            "bench-up",
            "--protocol",
            "openai",
            "--base-url",
            &format!("http://{upstream_addr}"),
            "--api-key",
            "sk-bench-local",
            "--models",
            "gpt-5.2",
        ],
    );

    // 3. Gateway cold start to `listening` + first `/api/status` 200 OK (10 iterations)
    let client = reqwest::Client::builder()
        .no_proxy()
        .pool_max_idle_per_host(128)
        .build()
        .unwrap();
    let mut gw_cold_ms = Vec::with_capacity(10);
    for _ in 0..10 {
        let t0 = Instant::now();
        let gw = LiveGateway::start(&home, &["--duplicate-window-ms", "0"]).await;
        let st = client.get(gw.url("/api/status")).send().await.unwrap();
        assert_eq!(st.status(), StatusCode::OK);
        gw_cold_ms.push(t0.elapsed().as_secs_f64() * 1000.0);
    }
    gw_cold_ms.sort_by(f64::total_cmp);

    // 4. Start long-lived release gateway for 50 & 100 concurrent streaming proxy benchmarks
    let gw = LiveGateway::start(&home, &["--duplicate-window-ms", "0"]).await;
    let gw_pid = gw._process.id().unwrap();
    let idle_rss_mib = sample_rss_kib(gw_pid).unwrap_or(0) as f64 / 1024.0;

    // Warmup 100 streaming requests
    for i in 0..100 {
        let mut r = client
            .post(gw.url("/v1/chat/completions"))
            .json(&json!({
                "model": "bench-up/gpt-5.2",
                "stream": true,
                "messages": [{"role": "user", "content": format!("warmup {i}")}]
            }))
            .send()
            .await
            .unwrap();
        assert_eq!(r.status(), StatusCode::OK);
        while let Some(c) = r.chunk().await.unwrap() {
            let _ = c;
        }
    }

    async fn run_stream_bench(
        client: &reqwest::Client,
        url: String,
        gw_pid: u32,
        concurrency: usize,
        total_requests: usize,
    ) -> (usize, f64, f64, f64, f64, f64, f64, f64, f64) {
        let peak_rss_kib = Arc::new(AtomicUsize::new(
            sample_rss_kib(gw_pid).unwrap_or(0) as usize
        ));
        let stop_rss = Arc::new(AtomicBool::new(false));
        let rss_task = {
            let peak = Arc::clone(&peak_rss_kib);
            let stop = Arc::clone(&stop_rss);
            tokio::spawn(async move {
                while !stop.load(Ordering::Relaxed) {
                    if let Some(rss) = sample_rss_kib(gw_pid) {
                        peak.fetch_max(rss as usize, Ordering::Relaxed);
                    }
                    tokio::time::sleep(Duration::from_millis(15)).await;
                }
            })
        };

        let next_req = Arc::new(AtomicUsize::new(0));
        let ok_count = Arc::new(AtomicUsize::new(0));
        let ttfb_all: Arc<Mutex<Vec<f64>>> =
            Arc::new(Mutex::new(Vec::with_capacity(total_requests)));
        let total_all: Arc<Mutex<Vec<f64>>> =
            Arc::new(Mutex::new(Vec::with_capacity(total_requests)));
        let barrier = Arc::new(Barrier::new(concurrency));

        let wall_start = Instant::now();
        let mut workers = Vec::with_capacity(concurrency);
        for _ in 0..concurrency {
            let c = client.clone();
            let u = url.clone();
            let counter = Arc::clone(&next_req);
            let oks = Arc::clone(&ok_count);
            let ttfbs = Arc::clone(&ttfb_all);
            let totals = Arc::clone(&total_all);
            let b = Arc::clone(&barrier);
            workers.push(tokio::spawn(async move {
                let mut local_ttfb = Vec::new();
                let mut local_total = Vec::new();
                let payload = axum::body::Bytes::from_static(
                    br#"{"model":"bench-up/gpt-5.2","stream":true,"messages":[{"role":"user","content":"bench streaming payload"}]}"#,
                );
                b.wait().await;
                loop {
                    let id = counter.fetch_add(1, Ordering::Relaxed);
                    if id >= total_requests {
                        break;
                    }
                    let req_t0 = Instant::now();
                    let resp = c
                        .post(&u)
                        .header(header::CONTENT_TYPE, "application/json")
                        .body(payload.clone())
                        .send()
                        .await;
                    if let Ok(mut r) = resp
                        && r.status() == StatusCode::OK
                    {
                        let mut got_first = false;
                        let mut saw_done = false;
                        while let Ok(Some(chunk)) = r.chunk().await {
                            if !got_first && !chunk.is_empty() {
                                local_ttfb.push(req_t0.elapsed().as_secs_f64() * 1000.0);
                                got_first = true;
                            }
                            if chunk.windows(6).any(|w| w == b"[DONE]") {
                                saw_done = true;
                            }
                        }
                        if got_first && saw_done {
                            local_total.push(req_t0.elapsed().as_secs_f64() * 1000.0);
                            oks.fetch_add(1, Ordering::Relaxed);
                        }
                    }
                }
                ttfbs.lock().unwrap().extend(local_ttfb);
                totals.lock().unwrap().extend(local_total);
            }));
        }
        for w in workers {
            w.await.unwrap();
        }
        let wall_secs = wall_start.elapsed().as_secs_f64();
        stop_rss.store(true, Ordering::Relaxed);
        rss_task.await.unwrap();

        let mut ttfb = ttfb_all.lock().unwrap().clone();
        let mut total = total_all.lock().unwrap().clone();
        ttfb.sort_by(f64::total_cmp);
        total.sort_by(f64::total_cmp);
        let ok = ok_count.load(Ordering::SeqCst);
        let rps = ok as f64 / wall_secs;
        let peak_mib = peak_rss_kib.load(Ordering::Relaxed) as f64 / 1024.0;
        (
            ok,
            percentile_ms(&ttfb, 0.50),
            percentile_ms(&ttfb, 0.95),
            percentile_ms(&ttfb, 0.99),
            percentile_ms(&total, 0.50),
            percentile_ms(&total, 0.95),
            percentile_ms(&total, 0.99),
            rps,
            peak_mib,
        )
    }

    let b50 = run_stream_bench(&client, gw.url("/v1/chat/completions"), gw_pid, 50, 2000).await;
    let b100 = run_stream_bench(&client, gw.url("/v1/chat/completions"), gw_pid, 100, 4000).await;

    println!("\n=== MAGPIE-RUST RELEASE BENCHMARK SUMMARY ===");
    println!("binary_path: {}", bin_path.display());
    println!("binary_bytes: {bin_bytes} ({bin_mib:.2} MiB)");
    println!(
        "cli_cold_start_ms: p50={:.2} p95={:.2} min={:.2} max={:.2}",
        percentile_ms(&cli_ms, 0.50),
        percentile_ms(&cli_ms, 0.95),
        cli_ms[0],
        cli_ms[cli_ms.len() - 1],
    );
    println!(
        "gateway_cold_start_ms: p50={:.2} p95={:.2} min={:.2} max={:.2}",
        percentile_ms(&gw_cold_ms, 0.50),
        percentile_ms(&gw_cold_ms, 0.95),
        gw_cold_ms[0],
        gw_cold_ms[gw_cold_ms.len() - 1],
    );
    println!("idle_rss_mib: {idle_rss_mib:.2}");
    println!(
        "concurrency_50: ok={}/2000 ttfb_ms(p50={:.2}, p95={:.2}, p99={:.2}) total_ms(p50={:.2}, p95={:.2}, p99={:.2}) rps={:.1} peak_rss_mib={:.2}",
        b50.0, b50.1, b50.2, b50.3, b50.4, b50.5, b50.6, b50.7, b50.8
    );
    println!(
        "concurrency_100: ok={}/4000 ttfb_ms(p50={:.2}, p95={:.2}, p99={:.2}) total_ms(p50={:.2}, p95={:.2}, p99={:.2}) rps={:.1} peak_rss_mib={:.2}",
        b100.0, b100.1, b100.2, b100.3, b100.4, b100.5, b100.6, b100.7, b100.8
    );
    println!("=============================================\n");

    assert_eq!(b50.0, 2000, "all 2000 streaming requests at c=50 must pass");
    assert_eq!(
        b100.0, 4000,
        "all 4000 streaming requests at c=100 must pass"
    );

    upstream_task.abort();
}
