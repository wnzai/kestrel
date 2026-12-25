//! Integration tests for original Magpie migration (`import-magpie`),
//! single-provider multi-key failover (429/401/403), native `/v1/responses` +
//! `<provider>/<model>` prefix routing, upstream `quotaGroups` probing, and
//! lossless wiring/restoration of complex Claude Code / Codex configs.

use std::{
    fs,
    net::SocketAddr,
    path::Path,
    process::{Command as StdCommand, Output, Stdio},
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};

use axum::{
    Json, Router,
    body::{Body, to_bytes},
    extract::Request,
    http::{StatusCode, header},
    response::{IntoResponse, Response},
};
use serde_json::{Value, json};
use tokio::{
    io::{AsyncBufReadExt, BufReader, Lines},
    net::TcpListener,
    process::{Child, ChildStderr, Command},
    time::timeout,
};

fn magpie_bin() -> &'static str {
    env!("CARGO_BIN_EXE_magpie-rust")
}

fn run_bin(home: &Path, args: &[&str], envs: &[(&str, &str)]) -> Output {
    let mut cmd = StdCommand::new(magpie_bin());
    for (k, _) in std::env::vars() {
        if k.starts_with("MAGPIE_RUST_") {
            cmd.env_remove(k);
        }
    }
    cmd.arg("--home")
        .arg(home)
        .args(args)
        .envs(envs.iter().copied());
    cmd.output().unwrap()
}

fn run_ok(home: &Path, args: &[&str], envs: &[(&str, &str)]) -> String {
    let out = run_bin(home, args, envs);
    assert!(
        out.status.success(),
        "magpie-rust {args:?} failed:\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

struct RunningGateway {
    address: SocketAddr,
    _events: Lines<BufReader<ChildStderr>>,
    _process: Child,
}

impl RunningGateway {
    async fn start(home: &Path, extra_args: &[&str], envs: &[(&str, &str)]) -> Self {
        let mut cmd = Command::new(magpie_bin());
        for (k, _) in std::env::vars() {
            if k.starts_with("MAGPIE_RUST_") {
                cmd.env_remove(k);
            }
        }
        let mut child = cmd
            .arg("--home")
            .arg(home)
            .arg("serve")
            .args(["--listen", "127.0.0.1:0"])
            .args(extra_args)
            .envs(envs.iter().copied())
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
        Self {
            address: ready["address"].as_str().unwrap().parse().unwrap(),
            _events: lines,
            _process: child,
        }
    }

    fn url(&self, path: &str) -> String {
        format!("http://{}{path}", self.address)
    }
}

fn http_client() -> reqwest::Client {
    reqwest::Client::builder().no_proxy().build().unwrap()
}

#[test]
fn import_magpie_dry_run_overwrite_0600_and_redaction() {
    let home = tempfile::tempdir().unwrap();
    let legacy_dir = home.path().join("legacy-magpie");
    fs::create_dir_all(&legacy_dir).unwrap();
    let providers_path = legacy_dir.join("providers.json");
    let secret_ant = "sk-ant-mock-secret-alpha";
    let secret_resp_1 = "sk-resp-mock-secret-one";
    let secret_resp_2 = "sk-resp-mock-secret-two";
    let secret_disabled = "sk-resp-mock-disabled";
    let secret_oai = "sk-oai-mock-secret-three";

    let source_doc = json!({
        "providers": [
            {
                "id": "mock-claude",
                "name": "mock-claude",
                "key": secret_ant,
                "anthropic": "https://anthropic.example.invalid",
                "baseAPI": "anthropic",
                "models": ["claude-mock-opus"],
                "quotaGroups": [
                    {
                        "name": "DailyBudget",
                        "url": "https://anthropic.example.invalid/key/info",
                        "used": "$info.spend",
                        "limit": "$info.max_budget"
                    }
                ]
            },
            {
                "id": "mock-resp",
                "name": "mock-resp",
                "key": secret_resp_1,
                "keys": [
                    {"key": secret_resp_1},
                    {"key": secret_resp_2},
                    {"key": secret_disabled, "disabled": true}
                ],
                "responses": "https://responses.example.invalid/v1",
                "baseAPI": "responses",
                "models": ["gpt-mock-sol", "gpt-mock-astra"]
            },
            {
                "id": "mock-chat",
                "name": "mock-chat",
                "key": secret_oai,
                "openai": "https://chat.example.invalid/v1/",
                "baseAPI": "openai",
                "models": ["chat-mock-1"]
            }
        ]
    });
    fs::write(
        &providers_path,
        serde_json::to_string_pretty(&source_doc).unwrap(),
    )
    .unwrap();
    // Presence of logins.json should produce a non-sensitive note without leaking contents.
    fs::write(
        legacy_dir.join("logins.json"),
        r#"[{"id":"user@example.invalid","auth":{"tokens":{"access_token":"tok-never-print"}}}]"#,
    )
    .unwrap();

    let all_secrets = [
        secret_ant,
        secret_resp_1,
        secret_resp_2,
        secret_disabled,
        secret_oai,
        "tok-never-print",
        "user@example.invalid",
    ];

    // 1. --dry-run previews BOTH providers.json AND logins.json without creating magpie.json and leaks zero secrets.
    let dry_out = run_ok(
        home.path(),
        &[
            "import-magpie",
            "--from",
            providers_path.to_str().unwrap(),
            "--dry-run",
            "--json",
        ],
        &[],
    );
    for s in all_secrets {
        assert!(!dry_out.contains(s), "dry-run leaked secret: {s}");
    }
    let dry_json: Value = serde_json::from_str(&dry_out).unwrap();
    assert_eq!(dry_json["dry_run"], true);
    assert_eq!(dry_json["imported"].as_array().unwrap().len(), 4);
    assert_eq!(dry_json["oauth_logins_detected"], true);
    assert_eq!(dry_json["oauth_logins_imported"], json!(["codex-oauth"]));
    let magpie_json_path = home.path().join(".config/magpie-rust/magpie.json");
    assert!(!magpie_json_path.exists());

    // 1b. --no-logins skips logins.json and imports only API-key providers.
    let no_logins_out = run_ok(
        home.path(),
        &[
            "import-magpie",
            "--from",
            providers_path.to_str().unwrap(),
            "--no-logins",
            "--dry-run",
            "--json",
        ],
        &[],
    );
    let no_logins_json: Value = serde_json::from_str(&no_logins_out).unwrap();
    assert_eq!(no_logins_json["imported"].as_array().unwrap().len(), 3);
    assert_eq!(no_logins_json["oauth_logins_detected"], true);
    assert_eq!(
        no_logins_json["oauth_logins_imported"]
            .as_array()
            .unwrap()
            .len(),
        0
    );

    // 2. Real import writes magpie.json with 0600 permissions and leaks zero secrets.
    let imp_out = run_ok(
        home.path(),
        &["import-magpie", "--from", providers_path.to_str().unwrap()],
        &[],
    );
    for s in all_secrets {
        assert!(!imp_out.contains(s), "import stdout leaked secret: {s}");
    }
    assert!(imp_out.contains("mock-claude"));
    assert!(imp_out.contains("mock-resp"));
    assert!(imp_out.contains("codex-oauth"));
    assert!(imp_out.contains("2 keys"));
    assert!(imp_out.contains("logins.json"));
    assert!(magpie_json_path.is_file());

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = fs::metadata(&magpie_json_path)
            .unwrap()
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(mode, 0o600, "magpie.json must be mode 0600, got {mode:o}");
    }

    // Verify provider list --json is accurate and redacted.
    let list_out = run_ok(home.path(), &["provider", "list", "--json"], &[]);
    for s in all_secrets {
        assert!(!list_out.contains(s), "provider list leaked secret: {s}");
    }
    let items: Value = serde_json::from_str(&list_out).unwrap();
    let arr = items.as_array().unwrap();
    assert_eq!(arr.len(), 4);
    let codex_oauth = arr.iter().find(|p| p["name"] == "codex-oauth").unwrap();
    assert_eq!(codex_oauth["auth"], "oauth");
    assert_eq!(codex_oauth["protocol"], "openai-responses");
    assert_eq!(
        codex_oauth["base_url"],
        "https://chatgpt.com/backend-api/codex"
    );
    assert_eq!(codex_oauth["api_key_configured"], true);
    let resp = arr.iter().find(|p| p["name"] == "mock-resp").unwrap();
    assert_eq!(resp["protocol"], "openai-responses");
    assert_eq!(resp["base_url"], "https://responses.example.invalid");
    assert_eq!(resp["api_key_count"], 2);
    let claude = arr.iter().find(|p| p["name"] == "mock-claude").unwrap();
    assert_eq!(claude["protocol"], "anthropic");
    assert_eq!(claude["quota_groups"].as_array().unwrap().len(), 1);
    assert_eq!(claude["quota_groups"][0]["name"], "DailyBudget");

    // 3. Re-import without --overwrite skips existing providers.
    let skip_out = run_ok(
        home.path(),
        &[
            "import-magpie",
            "--from",
            providers_path.to_str().unwrap(),
            "--json",
        ],
        &[],
    );
    let skip_json: Value = serde_json::from_str(&skip_out).unwrap();
    assert_eq!(skip_json["imported"].as_array().unwrap().len(), 0);
    assert_eq!(skip_json["skipped"].as_array().unwrap().len(), 4);

    // 4. Re-import with --overwrite replaces existing providers cleanly.
    let over_out = run_ok(
        home.path(),
        &[
            "import-magpie",
            "--from",
            providers_path.to_str().unwrap(),
            "--overwrite",
            "--json",
        ],
        &[],
    );
    let over_json: Value = serde_json::from_str(&over_out).unwrap();
    assert_eq!(over_json["overwritten"].as_array().unwrap().len(), 4);
    assert_eq!(over_json["skipped"].as_array().unwrap().len(), 0);
}

#[tokio::test]
async fn multi_key_failover_429_401_403_and_responses_prefix_routing() {
    let home = tempfile::tempdir().unwrap();

    // Mock Responses upstream: key1 -> 429, key2 -> 401, key3 -> 200 (supports both JSON & SSE + trailing [DONE]).
    let resp_hits = Arc::new(AtomicUsize::new(0));
    let resp_hits_c = Arc::clone(&resp_hits);
    let resp_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let resp_url = format!("http://{}/v1", resp_listener.local_addr().unwrap());
    let resp_task = tokio::spawn(async move {
        let app = Router::new().fallback(move |req: Request| {
            let hits = Arc::clone(&resp_hits_c);
            async move {
                hits.fetch_add(1, Ordering::SeqCst);
                let path = req.uri().path().to_owned();
                let auth = req
                    .headers()
                    .get(header::AUTHORIZATION)
                    .and_then(|v| v.to_str().ok())
                    .unwrap_or_default()
                    .to_owned();
                let body: Value =
                    serde_json::from_slice(&to_bytes(req.into_body(), 1 << 20).await.unwrap())
                        .unwrap();
                // Provider prefix must ALWAYS be stripped before reaching upstream.
                assert_eq!(body["model"], "gpt-mock-sol");

                match auth.as_str() {
                    "Bearer sk-resp-key-1" => (
                        StatusCode::TOO_MANY_REQUESTS,
                        Json(json!({"error": {"type": "rate_limit_error", "message": "key 1 limited"}})),
                    )
                        .into_response(),
                    "Bearer sk-resp-key-2" => (
                        StatusCode::UNAUTHORIZED,
                        Json(json!({"error": {"type": "authentication_error", "message": "key 2 expired"}})),
                    )
                        .into_response(),
                    "Bearer sk-resp-key-3" => {
                        if path == "/v1/chat/completions" {
                            return Json(json!({
                                "id": "chatcmpl_1",
                                "object": "chat.completion",
                                "model": "gpt-mock-sol",
                                "choices": [{"index": 0, "message": {"role": "assistant", "content": "pong"}, "finish_reason": "stop"}],
                                "usage": {"prompt_tokens": 5, "completion_tokens": 2, "total_tokens": 7}
                            }))
                            .into_response();
                        }
                        assert_eq!(path, "/v1/responses");
                        if body["stream"] == true {
                            let sse = concat!(
                                "event: response.created\n",
                                "data: {\"type\":\"response.created\",\"response\":{\"id\":\"resp_1\",\"status\":\"in_progress\"}}\n\n",
                                "event: response.output_item.added\n",
                                "data: {\"type\":\"response.output_item.added\",\"output_index\":0,\"item\":{\"type\":\"message\",\"id\":\"msg_1\",\"role\":\"assistant\",\"content\":[]}}\n\n",
                                "event: response.output_text.delta\n",
                                "data: {\"type\":\"response.output_text.delta\",\"output_index\":0,\"item_id\":\"msg_1\",\"delta\":\"pong\"}\n\n",
                                "event: response.output_item.done\n",
                                "data: {\"type\":\"response.output_item.done\",\"output_index\":0,\"item\":{\"type\":\"message\",\"id\":\"msg_1\",\"role\":\"assistant\",\"content\":[{\"type\":\"output_text\",\"text\":\"pong\"}]}}\n\n",
                                "event: response.completed\n",
                                "data: {\"type\":\"response.completed\",\"response\":{\"id\":\"resp_1\",\"status\":\"completed\",\"output\":[{\"type\":\"message\",\"id\":\"msg_1\",\"role\":\"assistant\",\"content\":[{\"type\":\"output_text\",\"text\":\"pong\"}]}],\"usage\":{\"input_tokens\":6,\"output_tokens\":2,\"total_tokens\":8}}}\n\n",
                                "data: [DONE]\n\n"
                            );
                            (
                                [(header::CONTENT_TYPE, "text/event-stream")],
                                sse,
                            )
                                .into_response()
                        } else {
                            Json(json!({
                                "id": "resp_2",
                                "object": "response",
                                "status": "completed",
                                "model": "gpt-mock-sol",
                                "output": [{
                                    "type": "message",
                                    "id": "msg_2",
                                    "role": "assistant",
                                    "content": [{"type": "output_text", "text": "pong"}]
                                }],
                                "usage": {"input_tokens": 7, "output_tokens": 3, "total_tokens": 10}
                            }))
                            .into_response()
                        }
                    }
                    other => panic!("unexpected Authorization header: {other}"),
                }
            }
        });
        axum::serve(resp_listener, app).await.unwrap();
    });

    // Mock Anthropic upstream: key1 -> 403, key2 -> 200.
    let ant_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let ant_url = format!("http://{}", ant_listener.local_addr().unwrap());
    let ant_task = tokio::spawn(async move {
        let app = Router::new().fallback(move |req: Request| async move {
            assert_eq!(req.uri().path(), "/v1/messages");
            let key = req
                .headers()
                .get("x-api-key")
                .and_then(|v| v.to_str().ok())
                .unwrap_or_default()
                .to_owned();
            let body: Value =
                serde_json::from_slice(&to_bytes(req.into_body(), 1 << 20).await.unwrap()).unwrap();
            assert_eq!(body["model"], "claude-mock-opus");
            match key.as_str() {
                "sk-ant-key-1" => (
                    StatusCode::FORBIDDEN,
                    Json(json!({"type": "error", "error": {"type": "permission_error", "message": "key 1 forbidden"}})),
                )
                    .into_response(),
                "sk-ant-key-2" => Json(json!({
                    "id": "msg_ant_1",
                    "type": "message",
                    "role": "assistant",
                    "model": "claude-mock-opus",
                    "content": [{"type": "text", "text": "pong"}],
                    "stop_reason": "end_turn",
                    "usage": {"input_tokens": 9, "output_tokens": 2}
                }))
                .into_response(),
                other => panic!("unexpected x-api-key: {other}"),
            }
        });
        axum::serve(ant_listener, app).await.unwrap();
    });

    // Import both providers via `import-magpie`.
    let providers_path = home.path().join("providers.json");
    fs::write(
        &providers_path,
        serde_json::to_string_pretty(&json!({
            "providers": [
                {
                    "id": "mock-resp",
                    "key": "sk-resp-key-1",
                    "keys": [
                        {"key": "sk-resp-key-2"},
                        {"key": "sk-resp-key-3"}
                    ],
                    "responses": resp_url,
                    "baseAPI": "responses",
                    "models": ["gpt-mock-sol"]
                },
                {
                    "id": "mock-ant",
                    "key": "sk-ant-key-1",
                    "keys": [{"key": "sk-ant-key-2"}],
                    "anthropic": ant_url,
                    "baseAPI": "anthropic",
                    "models": ["claude-mock-opus"]
                }
            ]
        }))
        .unwrap(),
    )
    .unwrap();
    run_ok(
        home.path(),
        &["import-magpie", "--from", providers_path.to_str().unwrap()],
        &[],
    );

    // Bind codex to passthrough to prove `<provider>/<model>` prefix routing overrides passthrough!
    run_ok(home.path(), &["codex", "passthrough", "--no-wire"], &[]);

    let gw = RunningGateway::start(home.path(), &[], &[]).await;
    let client = http_client();

    // 1. Streaming /v1/responses with `<provider>/<model>` prefix fails over 429 -> 401 -> 200 (key 3).
    let r1 = client
        .post(gw.url("/v1/responses"))
        .json(&json!({
            "model": "mock-resp/gpt-mock-sol",
            "input": "Reply with exactly: pong",
            "stream": true
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(r1.status(), StatusCode::OK);
    assert_eq!(r1.headers()["x-magpie-provider"], "mock-resp");
    assert_eq!(r1.headers()["x-magpie-model"], "gpt-mock-sol");
    assert_eq!(r1.headers()["x-magpie-key-slot"], "3/3");
    let sse_text = r1.text().await.unwrap();
    assert!(sse_text.contains("response.completed"));
    assert!(sse_text.contains("pong"));

    // 2. Non-streaming /v1/chat/completions with `<provider>/<model>` prefix strips prefix and fails over keys.
    let r2 = client
        .post(gw.url("/v1/chat/completions"))
        .json(&json!({
            "model": "mock-resp/gpt-mock-sol",
            "messages": [{"role": "user", "content": "Reply with exactly: pong"}]
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(r2.status(), StatusCode::OK);
    let r2_json: Value = r2.json().await.unwrap();
    assert_eq!(r2_json["choices"][0]["message"]["content"], "pong");

    // 3. /v1/messages with `<provider>/<model>` prefix fails over 403 -> 200 (key 2).
    let r3 = client
        .post(gw.url("/v1/messages"))
        .json(&json!({
            "model": "mock-ant/claude-mock-opus",
            "max_tokens": 16,
            "messages": [{"role": "user", "content": "Reply with exactly: pong"}]
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(r3.status(), StatusCode::OK);
    assert_eq!(r3.headers()["x-magpie-provider"], "mock-ant");
    assert_eq!(r3.headers()["x-magpie-model"], "claude-mock-opus");
    assert_eq!(r3.headers()["x-magpie-key-slot"], "2/2");
    let r3_json: Value = r3.json().await.unwrap();
    assert_eq!(r3_json["content"][0]["text"], "pong");

    // 4. Bare model name (unbound claude agent) auto-matches provider's `models` list!
    let r4 = client
        .post(gw.url("/v1/messages"))
        .json(&json!({
            "model": "claude-mock-opus",
            "max_tokens": 16,
            "messages": [{"role": "user", "content": "Reply with exactly: pong"}]
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(r4.status(), StatusCode::OK);
    assert_eq!(r4.headers()["x-magpie-provider"], "mock-ant");

    // 5. /api/status must record failovers and never leak any raw API key.
    let status_text = client
        .get(gw.url("/api/status"))
        .send()
        .await
        .unwrap()
        .text()
        .await
        .unwrap();
    for secret in [
        "sk-resp-key-1",
        "sk-resp-key-2",
        "sk-resp-key-3",
        "sk-ant-key-1",
        "sk-ant-key-2",
    ] {
        assert!(!status_text.contains(secret), "/api/status leaked {secret}");
    }
    let status_json: Value = serde_json::from_str(&status_text).unwrap();
    assert!(status_json["failover_count"].as_u64().unwrap() >= 5);

    // 6. GET /v1/models lists imported provider/model pairs.
    let models_json: Value = client
        .get(gw.url("/v1/models"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let ids: Vec<&str> = models_json["data"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|m| m["id"].as_str())
        .collect();
    assert!(ids.contains(&"mock-resp/gpt-mock-sol"), "{ids:?}");
    assert!(ids.contains(&"mock-ant/claude-mock-opus"), "{ids:?}");

    resp_task.abort();
    ant_task.abort();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn upstream_quota_groups_query_json_and_graceful_degradation() {
    let home = tempfile::tempdir().unwrap();
    let bearer_secret = "sk-quota-bearer-secret-999";
    let xapi_secret = "sk-quota-xapi-secret-888";

    // Mock quota endpoint 1: accepts Authorization: Bearer (LiteLLM /key/info shape).
    let q1_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let q1_addr = q1_listener.local_addr().unwrap();
    let q1_task = tokio::spawn(async move {
        let app = Router::new().fallback(move |req: Request| async move {
            let auth = req
                .headers()
                .get(header::AUTHORIZATION)
                .and_then(|v| v.to_str().ok())
                .unwrap_or_default();
            if auth != format!("Bearer {bearer_secret}") {
                return (StatusCode::UNAUTHORIZED, "unauthorized").into_response();
            }
            Json(json!({
                "key": "redacted-by-server",
                "info": {
                    "spend": 107.3115,
                    "max_budget": 300.0
                }
            }))
            .into_response()
        });
        axum::serve(q1_listener, app).await.unwrap();
    });

    // Mock quota endpoint 2: rejects Bearer with 401, accepts x-api-key fallback.
    let q2_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let q2_addr = q2_listener.local_addr().unwrap();
    let q2_task = tokio::spawn(async move {
        let app = Router::new().fallback(move |req: Request| async move {
            if req.headers().get("x-api-key").and_then(|v| v.to_str().ok()) == Some(xapi_secret) {
                return Json(json!({"usage": {"used": 25.0, "limit": 100.0}})).into_response();
            }
            (StatusCode::UNAUTHORIZED, "need x-api-key").into_response()
        });
        axum::serve(q2_listener, app).await.unwrap();
    });

    // Mock quota endpoint 3: returns 503 to verify graceful degradation.
    let q3_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let q3_addr = q3_listener.local_addr().unwrap();
    let q3_task = tokio::spawn(async move {
        let app = Router::new()
            .fallback(move || async { (StatusCode::SERVICE_UNAVAILABLE, "down").into_response() });
        axum::serve(q3_listener, app).await.unwrap();
    });

    let providers_path = home.path().join("providers.json");
    fs::write(
        &providers_path,
        serde_json::to_string_pretty(&json!({
            "providers": [
                {
                    "id": "prov-bearer",
                    "key": bearer_secret,
                    "anthropic": format!("http://{q1_addr}"),
                    "baseAPI": "anthropic",
                    "models": ["claude-mock"],
                    "quotaGroups": [
                        {
                            "name": "DailyBudget",
                            "url": format!("http://{q1_addr}/key/info"),
                            "used": "$info.spend",
                            "limit": "$info.max_budget"
                        }
                    ]
                },
                {
                    "id": "prov-xapi",
                    "key": xapi_secret,
                    "anthropic": format!("http://{q2_addr}"),
                    "baseAPI": "anthropic",
                    "models": ["claude-mock-2"],
                    "quotaGroups": [
                        {
                            "name": "XApiQuota",
                            "url": format!("http://{q2_addr}/quota"),
                            "used": "$usage.used",
                            "limit": "$usage.limit",
                            "unit": "USD"
                        },
                        {
                            "name": "DegradedQuota",
                            "url": format!("http://{q3_addr}/down"),
                            "used": "$used",
                            "limit": "$limit"
                        }
                    ]
                }
            ]
        }))
        .unwrap(),
    )
    .unwrap();
    run_ok(
        home.path(),
        &["import-magpie", "--from", providers_path.to_str().unwrap()],
        &[],
    );

    // Human output must show Upstream Quotas and never leak keys.
    let human = run_ok(home.path(), &["quota"], &[]);
    assert!(!human.contains(bearer_secret));
    assert!(!human.contains(xapi_secret));
    assert!(human.contains("Upstream Quotas:"), "{human}");
    assert!(human.contains("DailyBudget"), "{human}");
    assert!(human.contains("$107.31"), "{human}");
    assert!(human.contains("$300.00"), "{human}");
    assert!(human.contains("XApiQuota"), "{human}");
    assert!(human.contains("$25.00"), "{human}");
    assert!(human.contains("unavailable (HTTP 503)"), "{human}");

    // JSON output must include structured upstream_quotas and never leak keys.
    let json_text = run_ok(home.path(), &["quota", "--json"], &[]);
    assert!(!json_text.contains(bearer_secret));
    assert!(!json_text.contains(xapi_secret));
    let parsed: Value = serde_json::from_str(&json_text).unwrap();
    let uq = parsed["upstream_quotas"].as_array().unwrap();
    assert_eq!(uq.len(), 3);
    let daily = uq.iter().find(|q| q["group"] == "DailyBudget").unwrap();
    assert_eq!(daily["ok"], true);
    assert_eq!(daily["limit"], 300.0);
    assert_eq!(daily["used_percent"], 35.8);
    let xapi = uq.iter().find(|q| q["group"] == "XApiQuota").unwrap();
    assert_eq!(xapi["ok"], true);
    assert_eq!(xapi["used"], 25.0);
    assert_eq!(xapi["remaining"], 75.0);
    let deg = uq.iter().find(|q| q["group"] == "DegradedQuota").unwrap();
    assert_eq!(deg["ok"], false);
    assert_eq!(deg["error"], "HTTP 503");

    // --offline skips upstream probing completely.
    let offline_json: Value =
        serde_json::from_str(&run_ok(home.path(), &["quota", "--json", "--offline"], &[])).unwrap();
    assert!(
        offline_json["upstream_quotas"]
            .as_array()
            .unwrap()
            .is_empty()
    );

    q1_task.abort();
    q2_task.abort();
    q3_task.abort();
}

#[test]
fn complex_claude_and_codex_configs_preserve_fields_proxy_bypass_and_byte_exact_restore() {
    let home = tempfile::tempdir().unwrap();
    fs::create_dir_all(home.path().join(".claude")).unwrap();
    fs::create_dir_all(home.path().join(".codex")).unwrap();

    let claude_path = home.path().join(".claude/settings.json");
    let codex_path = home.path().join(".codex/config.toml");

    let orig_claude = serde_json::to_vec_pretty(&json!({
        "model": "claude-opus-5-5",
        "apiKeyHelper": "/usr/local/bin/mock-key-helper",
        "env": {
            "ANTHROPIC_BASE_URL": "https://upstream.example.invalid",
            "ANTHROPIC_DEFAULT_OPUS_MODEL": "claude-opus-5-5",
            "NO_PROXY": "internal.example.invalid"
        },
        "modelPicker": {
            "options": [
                {"model": "claude-opus-5-5", "label": "Opus"},
                {"model": "claude-haiku-4-5", "label": "Haiku"}
            ]
        },
        "hooks": {"PreToolUse": []},
        "mcpServers": {"demo": {"command": "echo"}}
    }))
    .unwrap();
    let orig_codex = br#"model_context_window = 200000
model = "gpt-mock-astra"
model_provider = "openai"

[mcp_servers.demo]
command = "mcp-demo"

[mcp_servers.demo.env]
HTTP_PROXY = "http://127.0.0.1:7897"
HTTPS_PROXY = "http://127.0.0.1:7897"

[model_providers.magpie]
name = "legacy-magpie"
# existing magpie comment preserved
base_url = "http://127.0.0.1:3425/v1"
wire_api = "responses"
requires_openai_auth = true

[model_providers.custom]
name = "custom"
base_url = "http://127.0.0.1:3425/v1"
wire_api = "responses"

[projects."/tmp/demo-project"]
trust_level = "trusted"
"#
    .to_vec();

    fs::write(&claude_path, &orig_claude).unwrap();
    fs::write(&codex_path, &orig_codex).unwrap();

    let env = [("MAGPIE_RUST_LISTEN", "127.0.0.1:18789")];
    run_ok(
        home.path(),
        &[
            "provider",
            "add",
            "mock-resp",
            "--protocol",
            "openai-responses",
            "--base-url",
            "https://responses.example.invalid",
            "--api-key",
            "sk-mock-1",
            "--models",
            "gpt-mock-sol",
        ],
        &env,
    );

    // Bind Claude to a non-Claude model: preserves modelPicker options, sets NO_PROXY, suppresses apiKeyHelper.
    run_ok(home.path(), &["claude", "mock-resp/gpt-mock-sol"], &env);
    let wired_claude: Value = serde_json::from_slice(&fs::read(&claude_path).unwrap()).unwrap();
    assert_eq!(
        wired_claude["env"]["ANTHROPIC_BASE_URL"],
        "http://127.0.0.1:18789"
    );
    assert_eq!(
        wired_claude["env"]["ANTHROPIC_MODEL"],
        "mock-resp/gpt-mock-sol"
    );
    let no_proxy = wired_claude["env"]["NO_PROXY"].as_str().unwrap();
    assert!(no_proxy.contains("internal.example.invalid"), "{no_proxy}");
    assert!(no_proxy.contains("127.0.0.1"), "{no_proxy}");
    assert!(no_proxy.contains("localhost"), "{no_proxy}");
    assert!(wired_claude.get("apiKeyHelper").is_none());
    let picker = wired_claude["modelPicker"]["options"].as_array().unwrap();
    assert_eq!(
        picker.len(),
        3,
        "existing modelPicker options must be preserved"
    );
    assert_eq!(picker[0]["model"], "mock-resp/gpt-mock-sol");
    assert_eq!(picker[1]["model"], "claude-opus-5-5");

    // Bind Codex: clean [model_providers.magpie-rust] table coexisting with [model_providers.magpie].
    run_ok(home.path(), &["codex", "mock-resp/gpt-mock-sol"], &env);
    let wired_codex = fs::read_to_string(&codex_path).unwrap();
    assert!(
        wired_codex.contains("[model_providers.magpie-rust]"),
        "expected standard TOML table header:\n{wired_codex}"
    );
    assert!(wired_codex.contains("[model_providers.magpie]"));
    assert!(wired_codex.contains("[model_providers.custom]"));
    assert!(wired_codex.contains("HTTP_PROXY = \"http://127.0.0.1:7897\""));
    let parsed_toml = wired_codex.parse::<toml_edit::DocumentMut>().unwrap();
    assert_eq!(parsed_toml["model_provider"].as_str(), Some("magpie-rust"));
    assert_eq!(
        parsed_toml["model"].as_str(),
        Some("mock-resp/gpt-mock-sol")
    );
    assert_eq!(
        parsed_toml["model_providers"]["magpie-rust"]["wire_api"].as_str(),
        Some("responses")
    );

    // Disconnect all must restore both files byte-for-byte.
    run_ok(home.path(), &["disconnect", "all"], &env);
    assert_eq!(fs::read(&claude_path).unwrap(), orig_claude);
    assert_eq!(fs::read(&codex_path).unwrap(), orig_codex);
}

#[tokio::test]
async fn unknown_provider_prefix_returns_friendly_400_without_falling_through() {
    let home = tempfile::tempdir().unwrap();
    let hits = Arc::new(AtomicUsize::new(0));
    let last_model = Arc::new(Mutex::new(String::new()));
    let hits_c = Arc::clone(&hits);
    let last_model_c = Arc::clone(&last_model);

    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let upstream_addr = listener.local_addr().unwrap();
    let upstream = tokio::spawn(async move {
        let app = Router::new().fallback(move |req: Request| {
            let hits = Arc::clone(&hits_c);
            let last_model = Arc::clone(&last_model_c);
            async move {
                let bytes = axum::body::to_bytes(req.into_body(), 1024 * 1024)
                    .await
                    .unwrap();
                let body: Value = serde_json::from_slice(&bytes).unwrap_or_default();
                hits.fetch_add(1, Ordering::SeqCst);
                *last_model.lock().unwrap() = body["model"].as_str().unwrap_or("").to_owned();
                Json(json!({
                    "id": "chatcmpl-prefix",
                    "object": "chat.completion",
                    "model": body["model"].as_str().unwrap_or("model-x"),
                    "choices": [{"index": 0, "message": {"role": "assistant", "content": "ok"}, "finish_reason": "stop"}],
                    "usage": {"prompt_tokens": 4, "completion_tokens": 2, "total_tokens": 6}
                }))
                .into_response()
            }
        });
        axum::serve(listener, app).await.unwrap();
    });

    run_ok(
        home.path(),
        &[
            "provider",
            "add",
            "prov-a",
            "--protocol",
            "openai",
            "--base-url",
            &format!("http://{upstream_addr}"),
            "--api-key",
            "sk-prefix-ok",
            "--models",
            "model-x",
        ],
        &[],
    );

    let gw = RunningGateway::start(
        home.path(),
        &["--upstream", &format!("http://{upstream_addr}")],
        &[],
    )
    .await;
    let client = http_client();

    // Known prefix routes cleanly to prov-a with stripped model.
    let ok_resp = client
        .post(gw.url("/v1/chat/completions"))
        .header("authorization", "Bearer local")
        .json(&json!({"model": "prov-a/model-x", "messages": [{"role": "user", "content": "hi"}]}))
        .send()
        .await
        .unwrap();
    assert_eq!(ok_resp.status(), StatusCode::OK);
    assert_eq!(hits.load(Ordering::SeqCst), 1);
    assert_eq!(last_model.lock().unwrap().as_str(), "model-x");

    // Unknown prefix (no agent route) returns friendly 400 without hitting upstream.
    let unk1 = client
        .post(gw.url("/v1/chat/completions"))
        .header("authorization", "Bearer local")
        .json(&json!({"model": "no-such-prov/model-z", "messages": [{"role": "user", "content": "hi"}]}))
        .send()
        .await
        .unwrap();
    assert_eq!(unk1.status(), StatusCode::BAD_REQUEST);
    let unk1_body: Value = unk1.json().await.unwrap();
    assert_eq!(unk1_body["error"]["code"], "unknown_provider");
    assert!(
        unk1_body["error"]["message"]
            .as_str()
            .unwrap_or("")
            .contains("magpie-rust provider list"),
        "{unk1_body}"
    );
    assert_eq!(hits.load(Ordering::SeqCst), 1);

    // Even with opencode bound to a fixed model, an unknown provider prefix must not silently route to prov-a.
    run_ok(
        home.path(),
        &["opencode", "prov-a/model-x", "--no-wire"],
        &[],
    );
    let unk2 = client
        .post(gw.url("/v1/chat/completions"))
        .header("authorization", "Bearer local")
        .json(&json!({"model": "no-such-prov/model-z", "messages": [{"role": "user", "content": "hi"}]}))
        .send()
        .await
        .unwrap();
    assert_eq!(unk2.status(), StatusCode::BAD_REQUEST);
    let unk2_body: Value = unk2.json().await.unwrap();
    assert_eq!(unk2_body["error"]["code"], "unknown_provider");
    assert_eq!(hits.load(Ordering::SeqCst), 1);

    // Wildcard bound route (e.g. OpenRouter-style) still allows vendor-namespaced models,
    // while explicit `magpie-rust/<unknown>/<model>` is still rejected.
    run_ok(home.path(), &["opencode", "prov-a/*", "--no-wire"], &[]);
    let wild_ok = client
        .post(gw.url("/v1/chat/completions"))
        .header("authorization", "Bearer local")
        .json(
            &json!({"model": "vendor-x/model-z", "messages": [{"role": "user", "content": "hi"}]}),
        )
        .send()
        .await
        .unwrap();
    assert_eq!(wild_ok.status(), StatusCode::OK);
    assert_eq!(hits.load(Ordering::SeqCst), 2);
    assert_eq!(last_model.lock().unwrap().as_str(), "vendor-x/model-z");

    let explicit_unk = client
        .post(gw.url("/v1/chat/completions"))
        .header("authorization", "Bearer local")
        .json(&json!({"model": "magpie-rust/no-such-prov/model-z", "messages": [{"role": "user", "content": "hi"}]}))
        .send()
        .await
        .unwrap();
    assert_eq!(explicit_unk.status(), StatusCode::BAD_REQUEST);
    assert_eq!(hits.load(Ordering::SeqCst), 2);

    drop(gw);
    upstream.abort();
}

#[tokio::test]
async fn sse_mid_stream_disconnect_does_not_double_count_quota_on_retry() {
    let home = tempfile::tempdir().unwrap();
    let attempt = Arc::new(AtomicUsize::new(0));
    let attempt_c = Arc::clone(&attempt);

    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let upstream_addr = listener.local_addr().unwrap();
    let upstream = tokio::spawn(async move {
        let app = Router::new().fallback(move |_req: Request| {
            let attempt = Arc::clone(&attempt_c);
            async move {
                let n = attempt.fetch_add(1, Ordering::SeqCst) + 1;
                let stream = async_stream::stream! {
                    yield Ok::<_, std::io::Error>(axum::body::Bytes::from_static(
                        b"event: message_start\ndata: {\"type\":\"message_start\",\"message\":{\"id\":\"msg_1\",\"type\":\"message\",\"role\":\"assistant\",\"model\":\"claude-sonnet-4\",\"content\":[],\"usage\":{\"input_tokens\":20,\"output_tokens\":0}}}\n\n"
                    ));
                    yield Ok::<_, std::io::Error>(axum::body::Bytes::from_static(
                        b"event: content_block_start\ndata: {\"type\":\"content_block_start\",\"index\":0,\"content_block\":{\"type\":\"text\",\"text\":\"\"}}\n\n"
                    ));
                    yield Ok::<_, std::io::Error>(axum::body::Bytes::from_static(
                        b"event: content_block_delta\ndata: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"text_delta\",\"text\":\"Hel\"}}\n\n"
                    ));
                    if n == 1 {
                        tokio::time::sleep(Duration::from_millis(50)).await;
                        yield Err(std::io::Error::new(
                            std::io::ErrorKind::ConnectionReset,
                            "simulated mid-stream drop",
                        ));
                        return;
                    }
                    yield Ok::<_, std::io::Error>(axum::body::Bytes::from_static(
                        b"event: content_block_delta\ndata: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"text_delta\",\"text\":\"lo world\"}}\n\n"
                    ));
                    yield Ok::<_, std::io::Error>(axum::body::Bytes::from_static(
                        b"event: content_block_stop\ndata: {\"type\":\"content_block_stop\",\"index\":0}\n\n"
                    ));
                    yield Ok::<_, std::io::Error>(axum::body::Bytes::from_static(
                        b"event: message_delta\ndata: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"end_turn\"},\"usage\":{\"output_tokens\":10}}\n\n"
                    ));
                    yield Ok::<_, std::io::Error>(axum::body::Bytes::from_static(
                        b"event: message_stop\ndata: {\"type\":\"message_stop\"}\n\n"
                    ));
                };
                Response::builder()
                    .status(StatusCode::OK)
                    .header("content-type", "text/event-stream")
                    .body(Body::from_stream(stream))
                    .unwrap()
            }
        });
        axum::serve(listener, app).await.unwrap();
    });

    run_ok(
        home.path(),
        &[
            "provider",
            "add",
            "sse-ant",
            "--protocol",
            "anthropic",
            "--base-url",
            &format!("http://{upstream_addr}"),
            "--api-key",
            "sk-sse-ok",
            "--models",
            "claude-sonnet-4",
        ],
        &[],
    );

    let gw = RunningGateway::start(
        home.path(),
        &["--upstream", &format!("http://{upstream_addr}")],
        &[],
    )
    .await;
    let client = http_client();

    // Attempt 1: mid-stream drop.
    let resp1 = client
        .post(gw.url("/v1/messages"))
        .header("x-api-key", "local")
        .header("anthropic-version", "2023-06-01")
        .json(&json!({
            "model": "sse-ant/claude-sonnet-4",
            "max_tokens": 16,
            "stream": true,
            "messages": [{"role": "user", "content": "hi"}]
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp1.status(), StatusCode::OK);
    let _ = resp1.bytes().await;
    tokio::time::sleep(Duration::from_millis(150)).await;

    let mid_q: Value =
        serde_json::from_str(&run_ok(home.path(), &["quota", "--json"], &[])).unwrap();
    assert_eq!(mid_q["totals"]["requests"], 1, "{mid_q}");
    assert_eq!(mid_q["totals"]["success"], 0, "{mid_q}");
    assert_eq!(mid_q["totals"]["errors"], 1, "{mid_q}");
    assert_eq!(
        mid_q["totals"]["input_tokens"], 0,
        "aborted stream must not bill input tokens: {mid_q}"
    );
    assert_eq!(mid_q["totals"]["output_tokens"], 0, "{mid_q}");

    // Attempt 2: client retries and receives complete stream.
    let resp2 = client
        .post(gw.url("/v1/messages"))
        .header("x-api-key", "local")
        .header("anthropic-version", "2023-06-01")
        .json(&json!({
            "model": "sse-ant/claude-sonnet-4",
            "max_tokens": 16,
            "stream": true,
            "messages": [{"role": "user", "content": "hi"}]
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp2.status(), StatusCode::OK);
    let body2 = resp2.text().await.unwrap();
    assert!(body2.contains("Hel") && body2.contains("lo world") && body2.contains("message_stop"));
    tokio::time::sleep(Duration::from_millis(150)).await;

    let final_q: Value =
        serde_json::from_str(&run_ok(home.path(), &["quota", "--json"], &[])).unwrap();
    assert_eq!(final_q["totals"]["requests"], 2, "{final_q}");
    assert_eq!(final_q["totals"]["success"], 1, "{final_q}");
    assert_eq!(final_q["totals"]["errors"], 1, "{final_q}");
    assert_eq!(
        final_q["totals"]["input_tokens"], 20,
        "retry must not double-count input tokens: {final_q}"
    );
    assert_eq!(final_q["totals"]["output_tokens"], 10, "{final_q}");

    drop(gw);
    upstream.abort();
}

#[tokio::test]
async fn upstream_quota_rejects_oversized_body_with_readable_error() {
    let home = tempfile::tempdir().unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let server = tokio::spawn(async move {
        let app = Router::new().fallback(move |req: Request| async move {
            match req.uri().path() {
                "/oversized-cl" => {
                    let mut big = String::with_capacity(2 * 1024 * 1024 + 64);
                    big.push_str("{\"pad\":\"");
                    big.extend(std::iter::repeat_n('A', 2 * 1024 * 1024));
                    big.push_str("\",\"info\":{\"spend\":1,\"max_budget\":10}}");
                    (StatusCode::OK, [("content-type", "application/json")], big).into_response()
                }
                "/oversized-chunked" => {
                    let stream = async_stream::stream! {
                        yield Ok::<_, std::io::Error>(axum::body::Bytes::from_static(b"{\"pad\":\""));
                        let chunk = axum::body::Bytes::from(vec![b'B'; 256 * 1024]);
                        for _ in 0..8 {
                            yield Ok(chunk.clone());
                        }
                        yield Ok(axum::body::Bytes::from_static(b"\",\"info\":{\"spend\":1,\"max_budget\":10}}"));
                    };
                    Response::builder()
                        .status(StatusCode::OK)
                        .header("content-type", "application/json")
                        .body(Body::from_stream(stream))
                        .unwrap()
                }
                "/ok" => Json(json!({"info": {"spend": 12.5, "max_budget": 100.0}})).into_response(),
                _ => (StatusCode::NOT_FOUND, "missing").into_response(),
            }
        });
        axum::serve(listener, app).await.unwrap();
    });

    let providers_path = home.path().join("providers.json");
    fs::write(
        &providers_path,
        serde_json::to_string_pretty(&json!({
            "providers": [{
                "id": "quota-cap-prov",
                "key": "sk-quota-cap-secret",
                "openai": format!("http://{addr}/v1"),
                "baseAPI": "openai",
                "quotaGroups": [
                    {"name": "OversizedCL", "url": format!("http://{addr}/oversized-cl"), "used": "$info.spend", "limit": "$info.max_budget"},
                    {"name": "OversizedChunked", "url": format!("http://{addr}/oversized-chunked"), "used": "$info.spend", "limit": "$info.max_budget"},
                    {"name": "Healthy", "url": format!("http://{addr}/ok"), "used": "$info.spend", "limit": "$info.max_budget"}
                ]
            }]
        }))
        .unwrap(),
    )
    .unwrap();

    run_ok(
        home.path(),
        &["import-magpie", "--from", providers_path.to_str().unwrap()],
        &[],
    );

    let home_path = home.path().to_path_buf();
    let out = tokio::task::spawn_blocking(move || run_ok(&home_path, &["quota", "--json"], &[]))
        .await
        .unwrap();
    let parsed: Value = serde_json::from_str(&out).unwrap();
    let uq = parsed["upstream_quotas"].as_array().unwrap();
    assert_eq!(uq.len(), 3);
    for name in ["OversizedCL", "OversizedChunked"] {
        let item = uq.iter().find(|q| q["group"] == name).unwrap();
        assert_eq!(item["ok"], false, "{item}");
        assert!(
            item["error"].as_str().unwrap_or("").contains("too large"),
            "{item}"
        );
    }
    let ok_item = uq.iter().find(|q| q["group"] == "Healthy").unwrap();
    assert_eq!(ok_item["ok"], true, "{ok_item}");
    assert_eq!(ok_item["used"], 12.5);
    assert_eq!(ok_item["limit"], 100.0);

    server.abort();
}

#[tokio::test]
async fn openai_chat_sse_clean_eof_without_finish_reason_or_done_counts_as_error_with_zero_tokens()
{
    let home = tempfile::tempdir().unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let upstream_addr = listener.local_addr().unwrap();
    let attempt = Arc::new(AtomicUsize::new(0));
    let attempt_c = Arc::clone(&attempt);

    let upstream = tokio::spawn(async move {
        let app = Router::new().fallback(move |_req: Request| {
            let attempt = Arc::clone(&attempt_c);
            async move {
                let n = attempt.fetch_add(1, Ordering::SeqCst) + 1;
                let stream = async_stream::stream! {
                    yield Ok::<_, std::io::Error>(axum::body::Bytes::from_static(
                        b"data: {\"id\":\"chatcmpl_1\",\"object\":\"chat.completion.chunk\",\"created\":1700000000,\"model\":\"gpt-4o\",\"choices\":[{\"index\":0,\"delta\":{\"role\":\"assistant\",\"content\":\"Hel\"},\"finish_reason\":null}]}\n\n"
                    ));
                    if n == 1 {
                        // Clean EOF right after first delta chunk: no finish_reason, no [DONE].
                        return;
                    }
                    yield Ok::<_, std::io::Error>(axum::body::Bytes::from_static(
                        b"data: {\"id\":\"chatcmpl_1\",\"object\":\"chat.completion.chunk\",\"created\":1700000000,\"model\":\"gpt-4o\",\"choices\":[{\"index\":0,\"delta\":{\"content\":\"lo\"},\"finish_reason\":\"stop\"}]}\n\n"
                    ));
                    yield Ok::<_, std::io::Error>(axum::body::Bytes::from_static(
                        b"data: {\"id\":\"chatcmpl_1\",\"object\":\"chat.completion.chunk\",\"created\":1700000000,\"model\":\"gpt-4o\",\"choices\":[],\"usage\":{\"prompt_tokens\":14,\"completion_tokens\":6,\"total_tokens\":20}}\n\n"
                    ));
                    yield Ok::<_, std::io::Error>(axum::body::Bytes::from_static(b"data: [DONE]\n\n"));
                };
                Response::builder()
                    .status(StatusCode::OK)
                    .header("content-type", "text/event-stream")
                    .body(Body::from_stream(stream))
                    .unwrap()
            }
        });
        axum::serve(listener, app).await.unwrap();
    });

    run_ok(
        home.path(),
        &[
            "provider",
            "add",
            "sse-oai",
            "--protocol",
            "openai",
            "--base-url",
            &format!("http://{upstream_addr}"),
            "--api-key",
            "sk-oai-sse",
            "--models",
            "gpt-4o",
        ],
        &[],
    );

    let gw = RunningGateway::start(
        home.path(),
        &["--upstream", &format!("http://{upstream_addr}")],
        &[],
    )
    .await;
    let client = http_client();

    // Attempt 1: clean EOF right after first chunk (no finish_reason, no [DONE]).
    let resp1 = client
        .post(gw.url("/v1/chat/completions"))
        .header("authorization", "Bearer local")
        .json(&json!({
            "model": "sse-oai/gpt-4o",
            "stream": true,
            "messages": [{"role": "user", "content": "hi"}]
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp1.status(), StatusCode::OK);
    let _ = resp1.bytes().await;
    tokio::time::sleep(Duration::from_millis(150)).await;

    let mid_q: Value =
        serde_json::from_str(&run_ok(home.path(), &["quota", "--json"], &[])).unwrap();
    assert_eq!(mid_q["totals"]["requests"], 1, "{mid_q}");
    assert_eq!(mid_q["totals"]["success"], 0, "{mid_q}");
    assert_eq!(mid_q["totals"]["errors"], 1, "{mid_q}");
    assert_eq!(
        mid_q["totals"]["input_tokens"], 0,
        "truncated OpenAI chat SSE must not bill estimated input tokens: {mid_q}"
    );
    assert_eq!(
        mid_q["totals"]["output_tokens"], 0,
        "truncated OpenAI chat SSE must not bill estimated output tokens: {mid_q}"
    );

    // Attempt 2: complete stream with finish_reason + usage + [DONE].
    let resp2 = client
        .post(gw.url("/v1/chat/completions"))
        .header("authorization", "Bearer local")
        .json(&json!({
            "model": "sse-oai/gpt-4o",
            "stream": true,
            "messages": [{"role": "user", "content": "hi"}]
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp2.status(), StatusCode::OK);
    let body2 = resp2.text().await.unwrap();
    assert!(body2.contains("Hel") && body2.contains("lo") && body2.contains("[DONE]"));
    tokio::time::sleep(Duration::from_millis(150)).await;

    let final_q: Value =
        serde_json::from_str(&run_ok(home.path(), &["quota", "--json"], &[])).unwrap();
    assert_eq!(final_q["totals"]["requests"], 2, "{final_q}");
    assert_eq!(final_q["totals"]["success"], 1, "{final_q}");
    assert_eq!(final_q["totals"]["errors"], 1, "{final_q}");
    assert_eq!(final_q["totals"]["input_tokens"], 14, "{final_q}");
    assert_eq!(final_q["totals"]["output_tokens"], 6, "{final_q}");

    drop(gw);
    upstream.abort();
}
