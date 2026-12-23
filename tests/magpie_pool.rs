//! Integration tests for Magpie-Rust multi-provider pools, routing groups,
//! 429/503 cross-protocol failover, agent shortcuts, scene profiles, lossless
//! re-wiring, and persisted usage/quota ledger.

use std::{
    fs,
    net::SocketAddr,
    path::Path,
    process::{Command as StdCommand, Output, Stdio},
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};

use axum::{
    Json, Router, body::to_bytes, extract::Request, http::StatusCode, response::IntoResponse,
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

fn kestrel_bin() -> &'static str {
    env!("CARGO_BIN_EXE_kestrel")
}

fn run_bin(bin: &str, home: &Path, args: &[&str], envs: &[(&str, &str)]) -> Output {
    let mut cmd = StdCommand::new(bin);
    for (k, _) in std::env::vars() {
        if k.starts_with("KESTREL_") {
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
    let out = run_bin(magpie_bin(), home, args, envs);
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
            if k.starts_with("KESTREL_") {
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
fn magpie_rust_and_kestrel_binaries_both_work_and_redact_keys() {
    let home = tempfile::tempdir().unwrap();
    let ver_magpie = StdCommand::new(magpie_bin())
        .arg("--version")
        .output()
        .unwrap();
    assert!(ver_magpie.status.success());
    assert_eq!(
        String::from_utf8_lossy(&ver_magpie.stdout).trim(),
        format!("magpie-rust {}", env!("CARGO_PKG_VERSION"))
    );

    let ver_kestrel = StdCommand::new(kestrel_bin())
        .arg("--version")
        .output()
        .unwrap();
    assert!(ver_kestrel.status.success());
    assert_eq!(
        String::from_utf8_lossy(&ver_kestrel.stdout).trim(),
        format!("kestrel {}", env!("CARGO_PKG_VERSION"))
    );

    // Preset + custom providers with inline and env API keys.
    run_ok(
        home.path(),
        &[
            "provider",
            "add",
            "anthropic",
            "--api-key",
            "sk-ant-inline-secret",
            "--models",
            "claude-opus-5-5,claude-sonnet-4-5",
            "--priority",
            "10",
        ],
        &[],
    );
    run_ok(
        home.path(),
        &[
            "provider",
            "add",
            "deepseek",
            "--api-key",
            "env:DEEPSEEK_API_KEY",
            "--models",
            "deepseek-chat",
            "--priority",
            "20",
        ],
        &[],
    );
    run_ok(
        home.path(),
        &["provider", "add", "ollama", "--models", "qwen2.5-coder"],
        &[],
    );
    run_ok(
        home.path(),
        &[
            "provider",
            "add",
            "custom-oai",
            "--protocol",
            "openai",
            "--base-url",
            "http://127.0.0.1:9999",
            "--weight",
            "3",
        ],
        &[],
    );

    let list_json = run_ok(
        home.path(),
        &["provider", "list", "--json"],
        &[("DEEPSEEK_API_KEY", "sk-ds-env-secret")],
    );
    assert!(!list_json.contains("sk-ant-inline-secret"));
    assert!(!list_json.contains("sk-ds-env-secret"));
    let items: Value = serde_json::from_str(&list_json).unwrap();
    let arr = items.as_array().unwrap();
    assert_eq!(arr.len(), 4);
    assert_eq!(arr[0]["name"], "anthropic");
    assert_eq!(arr[0]["protocol"], "anthropic");
    assert_eq!(arr[0]["api_key_configured"], true);
    assert_eq!(arr[0]["api_key_source"], "inline");
    assert_eq!(arr[1]["name"], "deepseek");
    assert_eq!(arr[1]["api_key_source"], "env:DEEPSEEK_API_KEY");
    assert_eq!(arr[1]["api_key_configured"], true);

    run_ok(home.path(), &["provider", "remove", "custom-oai"], &[]);
    let after: Value =
        serde_json::from_str(&run_ok(home.path(), &["provider", "list", "--json"], &[])).unwrap();
    assert_eq!(after.as_array().unwrap().len(), 3);
}

#[tokio::test]
async fn group_failover_429_and_503_cross_protocol_anthropic_to_openai_and_quota_ledger() {
    let home = tempfile::tempdir().unwrap();

    // Mock Anthropic: 1st -> 429, 2nd -> 503, 3rd -> 200 Anthropic message.
    let ant_hits = Arc::new(AtomicUsize::new(0));
    let ant_hits_c = Arc::clone(&ant_hits);
    let ant_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let ant_url = format!("http://{}", ant_listener.local_addr().unwrap());
    let ant_task = tokio::spawn(async move {
        let app = Router::new().fallback(move |req: Request| {
            let hits = Arc::clone(&ant_hits_c);
            async move {
                assert_eq!(req.uri().path(), "/v1/messages");
                assert_eq!(req.headers()["x-api-key"], "sk-ant-pool-key");
                assert!(!req.headers().contains_key("authorization"));
                let body: Value =
                    serde_json::from_slice(&to_bytes(req.into_body(), 1 << 20).await.unwrap())
                        .unwrap();
                assert_eq!(body["model"], "claude-opus-5-5");
                let n = hits.fetch_add(1, Ordering::SeqCst);
                match n {
                    0 => (
                        StatusCode::TOO_MANY_REQUESTS,
                        Json(json!({"type":"error","error":{"type":"rate_limit_error","message":"rate limited"}})),
                    )
                        .into_response(),
                    1 => (
                        StatusCode::SERVICE_UNAVAILABLE,
                        Json(json!({"type":"error","error":{"type":"overloaded_error","message":"overloaded"}})),
                    )
                        .into_response(),
                    _ => Json(json!({
                        "id": "msg_ant_ok",
                        "type": "message",
                        "role": "assistant",
                        "model": "claude-opus-5-5",
                        "content": [{"type": "text", "text": "from-anthropic"}],
                        "stop_reason": "end_turn",
                        "stop_sequence": null,
                        "usage": {"input_tokens": 11, "output_tokens": 7}
                    }))
                    .into_response(),
                }
            }
        });
        axum::serve(ant_listener, app).await.unwrap();
    });

    // Mock OpenAI Chat: verifies isolated Bearer key and rewritten model, returns Chat JSON.
    let oa_hits = Arc::new(AtomicUsize::new(0));
    let oa_hits_c = Arc::clone(&oa_hits);
    let oa_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let oa_url = format!("http://{}", oa_listener.local_addr().unwrap());
    let oa_task = tokio::spawn(async move {
        let app = Router::new().fallback(move |req: Request| {
            let hits = Arc::clone(&oa_hits_c);
            async move {
                assert_eq!(req.uri().path(), "/v1/chat/completions");
                assert_eq!(req.headers()["authorization"], "Bearer sk-oa-pool-key");
                assert!(!req.headers().contains_key("x-api-key"));
                let body: Value =
                    serde_json::from_slice(&to_bytes(req.into_body(), 1 << 20).await.unwrap())
                        .unwrap();
                assert_eq!(body["model"], "gpt-5.2");
                hits.fetch_add(1, Ordering::SeqCst);
                Json(json!({
                    "id": "chatcmpl_failover",
                    "object": "chat.completion",
                    "model": "gpt-5.2",
                    "choices": [{
                        "index": 0,
                        "message": {"role": "assistant", "content": "from-openai-failover"},
                        "finish_reason": "stop"
                    }],
                    "usage": {"prompt_tokens": 42, "completion_tokens": 18, "total_tokens": 60}
                }))
                .into_response()
            }
        });
        axum::serve(oa_listener, app).await.unwrap();
    });

    run_ok(
        home.path(),
        &[
            "provider",
            "add",
            "anthropic",
            "--protocol",
            "anthropic",
            "--base-url",
            &ant_url,
            "--api-key",
            "sk-ant-pool-key",
            "--models",
            "claude-opus-5-5",
            "--priority",
            "10",
        ],
        &[],
    );
    run_ok(
        home.path(),
        &[
            "provider",
            "add",
            "openai",
            "--protocol",
            "openai",
            "--base-url",
            &oa_url,
            "--api-key-env",
            "TEST_OA_POOL_KEY",
            "--models",
            "gpt-5.2",
            "--priority",
            "20",
        ],
        &[],
    );
    run_ok(
        home.path(),
        &[
            "group",
            "add",
            "opus-pool",
            "--models",
            "anthropic/claude-opus-5-5,openai/gpt-5.2",
            "--strategy",
            "failover",
        ],
        &[],
    );

    // Start without --upstream: auto-derives default upstream from highest-priority provider!
    let gw = RunningGateway::start(
        home.path(),
        &["--duplicate-window-ms", "0"],
        &[("TEST_OA_POOL_KEY", "sk-oa-pool-key")],
    )
    .await;
    let client = http_client();

    let send_msg = |prompt: &str| {
        client
            .post(gw.url("/v1/messages"))
            .header("x-api-key", "sk-client-dummy-never-forwarded-to-oa")
            .header("anthropic-version", "2023-06-01")
            .json(&json!({
                "model": "group/opus-pool",
                "max_tokens": 64,
                "messages": [{"role": "user", "content": prompt}]
            }))
    };

    // 1st request: Anthropic 429 -> seamless cross-protocol failover to OpenAI!
    let r1 = send_msg("turn 1").send().await.unwrap();
    assert_eq!(r1.status(), 200);
    assert_eq!(r1.headers()["x-magpie-provider"], "openai");
    assert_eq!(r1.headers()["x-magpie-group"], "opus-pool");
    let b1: Value = r1.json().await.unwrap();
    assert_eq!(b1["type"], "message");
    assert_eq!(b1["content"][0]["text"], "from-openai-failover");
    assert_eq!(b1["usage"]["input_tokens"], 42);
    assert_eq!(b1["usage"]["output_tokens"], 18);

    // 2nd request: Anthropic 503 -> seamless cross-protocol failover to OpenAI!
    let r2 = send_msg("turn 2").send().await.unwrap();
    assert_eq!(r2.status(), 200);
    assert_eq!(r2.headers()["x-magpie-provider"], "openai");
    let b2: Value = r2.json().await.unwrap();
    assert_eq!(b2["content"][0]["text"], "from-openai-failover");

    // 3rd request: Anthropic recovers -> served directly by Anthropic!
    let r3 = send_msg("turn 3").send().await.unwrap();
    assert_eq!(r3.status(), 200);
    assert_eq!(r3.headers()["x-magpie-provider"], "anthropic");
    let b3: Value = r3.json().await.unwrap();
    assert_eq!(b3["content"][0]["text"], "from-anthropic");

    assert_eq!(ant_hits.load(Ordering::SeqCst), 3);
    assert_eq!(oa_hits.load(Ordering::SeqCst), 2);

    // Verify both /kestrel/status and /api/status expose full multi-provider fields without leaking secrets.
    for ep in ["/kestrel/status", "/api/status"] {
        let resp = client.get(gw.url(ep)).send().await.unwrap();
        assert_eq!(resp.status(), 200);
        let text = resp.text().await.unwrap();
        assert!(!text.contains("sk-ant-pool-key"));
        assert!(!text.contains("sk-oa-pool-key"));
        assert!(!text.contains("sk-client-dummy"));
        let st: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(st["failover_count"], 2);
        assert_eq!(st["providers"].as_array().unwrap().len(), 2);
        assert_eq!(st["groups"].as_array().unwrap().len(), 1);
        assert_eq!(st["groups"][0]["name"], "opus-pool");
        assert_eq!(
            st["usage_ledger"]["by_provider"]["anthropic"]["status_429"],
            1
        );
        assert_eq!(
            st["usage_ledger"]["by_provider"]["anthropic"]["status_503"],
            1
        );
        assert_eq!(st["usage_ledger"]["by_provider"]["anthropic"]["success"], 1);
        assert_eq!(
            st["usage_ledger"]["by_provider"]["anthropic"]["failovers"],
            2
        );
        assert_eq!(st["usage_ledger"]["by_provider"]["openai"]["success"], 2);
        assert_eq!(
            st["usage_ledger"]["by_provider"]["openai"]["input_tokens"],
            84
        );
        assert_eq!(
            st["usage_ledger"]["by_provider"]["openai"]["output_tokens"],
            36
        );
        assert_eq!(st["usage_ledger"]["by_group"]["opus-pool"]["failovers"], 2);
        assert_eq!(st["usage_ledger"]["by_agent"]["claude"]["success"], 3);
    }

    // Verify CLI `magpie-rust quota` reads the persisted ledger cleanly.
    let quota_json: Value =
        serde_json::from_str(&run_ok(home.path(), &["quota", "--json"], &[])).unwrap();
    assert_eq!(quota_json["totals"]["failovers"], 2);
    assert_eq!(quota_json["totals"]["success"], 3);
    assert_eq!(quota_json["by_provider"]["anthropic"]["status_429"], 1);
    assert_eq!(quota_json["by_provider"]["anthropic"]["status_503"], 1);
    assert!(home.path().join(".config/kestrel/usage.jsonl").is_file());
    assert!(
        home.path()
            .join(".config/kestrel/usage-state.json")
            .is_file()
    );

    let quota_table = run_ok(home.path(), &["quota"], &[]);
    assert!(quota_table.contains("opus-pool"));
    assert!(quota_table.contains("anthropic"));
    assert!(quota_table.contains("openai"));

    ant_task.abort();
    oa_task.abort();
}

#[tokio::test]
async fn group_failover_openai_chat_and_responses_to_anthropic_respects_stateful_boundary() {
    let home = tempfile::tempdir().unwrap();

    // Mock OpenAI always returns 429 on chat and 503 on responses.
    let oa_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let oa_url = format!("http://{}", oa_listener.local_addr().unwrap());
    let oa_task = tokio::spawn(async move {
        let app = Router::new().fallback(|req: Request| async move {
            match req.uri().path() {
                "/v1/chat/completions" => (
                    StatusCode::TOO_MANY_REQUESTS,
                    Json(json!({"error":{"message":"quota exceeded"}})),
                )
                    .into_response(),
                _ => (
                    StatusCode::SERVICE_UNAVAILABLE,
                    Json(json!({"error":{"message":"overloaded"}})),
                )
                    .into_response(),
            }
        });
        axum::serve(oa_listener, app).await.unwrap();
    });

    // Mock Anthropic serves Messages JSON, verifying credential isolation.
    let ant_hits = Arc::new(AtomicUsize::new(0));
    let ant_hits_c = Arc::clone(&ant_hits);
    let ant_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let ant_url = format!("http://{}", ant_listener.local_addr().unwrap());
    let ant_task = tokio::spawn(async move {
        let app = Router::new().fallback(move |req: Request| {
            let hits = Arc::clone(&ant_hits_c);
            async move {
                assert_eq!(req.uri().path(), "/v1/messages");
                assert_eq!(req.headers()["x-api-key"], "sk-ant-iso");
                assert!(!req.headers().contains_key("authorization"));
                hits.fetch_add(1, Ordering::SeqCst);
                Json(json!({
                    "id": "msg_rev_1",
                    "type": "message",
                    "role": "assistant",
                    "model": "claude-opus-5-5",
                    "content": [{"type": "text", "text": "ant-backup-reply"}],
                    "stop_reason": "end_turn",
                    "stop_sequence": null,
                    "usage": {"input_tokens": 15, "output_tokens": 9}
                }))
                .into_response()
            }
        });
        axum::serve(ant_listener, app).await.unwrap();
    });

    run_ok(
        home.path(),
        &[
            "provider",
            "add",
            "openai",
            "--protocol",
            "openai",
            "--base-url",
            &oa_url,
            "--api-key",
            "sk-oa-iso",
        ],
        &[],
    );
    run_ok(
        home.path(),
        &[
            "provider",
            "add",
            "anthropic",
            "--protocol",
            "anthropic",
            "--base-url",
            &ant_url,
            "--api-key",
            "sk-ant-iso",
        ],
        &[],
    );
    // Exercise yetone/magpie key=value group syntax!
    run_ok(
        home.path(),
        &[
            "group",
            "add",
            "omni-pool",
            "models=openai/gpt-5.2,anthropic/claude-opus-5-5",
            "routing=failover",
        ],
        &[],
    );

    let gw = RunningGateway::start(home.path(), &["--duplicate-window-ms", "0"], &[]).await;
    let client = http_client();

    // Chat Completions 429 -> Anthropic failover!
    let r_chat = client
        .post(gw.url("/v1/chat/completions"))
        .header("authorization", "Bearer sk-client-oa")
        .json(&json!({
            "model": "group/omni-pool",
            "messages": [{"role": "user", "content": "hi"}]
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(r_chat.status(), 200);
    assert_eq!(r_chat.headers()["x-magpie-provider"], "anthropic");
    let chat_body: Value = r_chat.json().await.unwrap();
    assert_eq!(
        chat_body["choices"][0]["message"]["content"],
        "ant-backup-reply"
    );

    // Stateless Responses 503 -> Anthropic failover!
    let r_resp = client
        .post(gw.url("/v1/responses"))
        .header("authorization", "Bearer sk-client-oa")
        .json(&json!({
            "model": "group/omni-pool",
            "input": "hello stateless"
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(r_resp.status(), 200);
    assert_eq!(r_resp.headers()["x-magpie-provider"], "anthropic");
    let resp_body: Value = r_resp.json().await.unwrap();
    assert_eq!(resp_body["status"], "completed");
    assert_eq!(
        resp_body["output"][0]["content"][0]["text"],
        "ant-backup-reply"
    );
    assert_eq!(ant_hits.load(Ordering::SeqCst), 2);

    // Stateful Responses (`previous_response_id`) MUST NOT fail over to Anthropic!
    let r_stateful = client
        .post(gw.url("/v1/responses"))
        .header("authorization", "Bearer sk-client-oa")
        .json(&json!({
            "model": "group/omni-pool",
            "previous_response_id": "resp_prev_123",
            "input": "continue"
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(r_stateful.status(), 503);
    assert_eq!(ant_hits.load(Ordering::SeqCst), 2);

    oa_task.abort();
    ant_task.abort();
}

#[tokio::test]
async fn group_round_robin_distributes_by_weight() {
    let home = tempfile::tempdir().unwrap();

    let spawn_mock = |label: &'static str| async move {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let task = tokio::spawn(async move {
            let app = Router::new().fallback(move || async move {
                Json(json!({
                    "id": format!("id_{label}"),
                    "object": "chat.completion",
                    "model": label,
                    "choices": [{"index": 0, "message": {"role": "assistant", "content": label}, "finish_reason": "stop"}]
                }))
            });
            axum::serve(listener, app).await.unwrap();
        });
        (url, task)
    };

    let (u1, t1) = spawn_mock("p1").await;
    let (u2, t2) = spawn_mock("p2").await;

    run_ok(
        home.path(),
        &[
            "provider",
            "add",
            "p1",
            "--base-url",
            &u1,
            "--weight",
            "2",
            "--api-key",
            "k1",
        ],
        &[],
    );
    run_ok(
        home.path(),
        &[
            "provider",
            "add",
            "p2",
            "--base-url",
            &u2,
            "--weight",
            "1",
            "--api-key",
            "k2",
        ],
        &[],
    );
    run_ok(
        home.path(),
        &[
            "group",
            "add",
            "rr-pool",
            "models=p1/m1,p2/m2",
            "routing=round-robin",
        ],
        &[],
    );

    let gw = RunningGateway::start(home.path(), &["--duplicate-window-ms", "0"], &[]).await;
    let client = http_client();
    let mut seen = Vec::new();
    for i in 0..6 {
        let resp = client
            .post(gw.url("/v1/chat/completions"))
            .json(&json!({
                "model": "group/rr-pool",
                "messages": [{"role": "user", "content": format!("msg {i}")}]
            }))
            .send()
            .await
            .unwrap();
        assert_eq!(resp.status(), 200);
        seen.push(
            resp.headers()["x-magpie-provider"]
                .to_str()
                .unwrap()
                .to_owned(),
        );
    }
    assert_eq!(seen.iter().filter(|p| p.as_str() == "p1").count(), 4);
    assert_eq!(seen.iter().filter(|p| p.as_str() == "p2").count(), 2);

    t1.abort();
    t2.abort();
}

#[tokio::test]
async fn agent_shortcuts_profiles_hot_reload_and_lossless_restore() {
    let home = tempfile::tempdir().unwrap();

    // Seed original user configs for all 4 agents to verify byte-exact restoration.
    let claude_path = home.path().join(".claude/settings.json");
    let codex_path = home.path().join(".codex/config.toml");
    let opencode_path = home.path().join(".config/opencode/opencode.json");
    let gemini_path = home.path().join(".gemini/settings.json");
    for p in [&claude_path, &codex_path, &opencode_path, &gemini_path] {
        fs::create_dir_all(p.parent().unwrap()).unwrap();
    }
    let orig_claude = r#"{"theme":"light","env":{"KEEP":"1"}}"#;
    let orig_codex = "model = \"orig-codex\"\nmodel_reasoning_effort = \"high\"\n";
    let orig_opencode = r#"{"theme":"clean","model":"openai/orig"}"#;
    let orig_gemini = r#"{"theme":"light"}"#;
    fs::write(&claude_path, orig_claude).unwrap();
    fs::write(&codex_path, orig_codex).unwrap();
    fs::write(&opencode_path, orig_opencode).unwrap();
    fs::write(&gemini_path, orig_gemini).unwrap();

    // Two mock providers to observe live hot-reload switching across profiles.
    let spawn_echo = |tag: &'static str, is_ant: bool| async move {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let task = tokio::spawn(async move {
            let app = Router::new().fallback(move || async move {
                if is_ant {
                    Json(json!({
                        "id": format!("msg_{tag}"),
                        "type": "message",
                        "role": "assistant",
                        "model": tag,
                        "content": [{"type": "text", "text": tag}],
                        "stop_reason": "end_turn",
                        "stop_sequence": null
                    }))
                    .into_response()
                } else {
                    Json(json!({
                        "id": format!("chat_{tag}"),
                        "object": "chat.completion",
                        "model": tag,
                        "choices": [{"index": 0, "message": {"role": "assistant", "content": tag}, "finish_reason": "stop"}]
                    }))
                    .into_response()
                }
            });
            axum::serve(listener, app).await.unwrap();
        });
        (url, task)
    };

    let (ant_url, t_ant) = spawn_echo("work-ant", true).await;
    let (ds_url, t_ds) = spawn_echo("budget-ds", false).await;

    run_ok(
        home.path(),
        &[
            "provider",
            "add",
            "anthropic",
            "--protocol",
            "anthropic",
            "--base-url",
            &ant_url,
            "--api-key",
            "sk-ant",
        ],
        &[],
    );
    run_ok(
        home.path(),
        &[
            "provider",
            "add",
            "deepseek",
            "--protocol",
            "openai",
            "--base-url",
            &ds_url,
            "--api-key",
            "sk-ds",
        ],
        &[],
    );
    run_ok(
        home.path(),
        &[
            "group",
            "add",
            "work-pool",
            "--models",
            "anthropic/claude-opus-5-5,deepseek/deepseek-chat",
        ],
        &[],
    );

    // Use yetone/magpie direct agent shortcuts + `save work`.
    run_ok(home.path(), &["claude", "group/work-pool"], &[]);
    run_ok(home.path(), &["codex", "deepseek/deepseek-chat"], &[]);
    run_ok(home.path(), &["opencode", "deepseek/deepseek-chat"], &[]);
    run_ok(home.path(), &["gemini", "deepseek/deepseek-chat"], &[]);
    run_ok(home.path(), &["save", "work"], &[]);

    // Verify all 4 files were patched while keeping original user keys intact.
    let c_doc: Value = serde_json::from_str(&fs::read_to_string(&claude_path).unwrap()).unwrap();
    assert_eq!(c_doc["env"]["KEEP"], "1");
    assert_eq!(c_doc["env"]["ANTHROPIC_MODEL"], "group/work-pool");
    assert!(
        fs::read_to_string(&codex_path)
            .unwrap()
            .contains("deepseek/deepseek-chat")
    );
    let oc_doc: Value = serde_json::from_str(&fs::read_to_string(&opencode_path).unwrap()).unwrap();
    assert_eq!(oc_doc["model"], "kestrel/deepseek/deepseek-chat");
    let g_doc: Value = serde_json::from_str(&fs::read_to_string(&gemini_path).unwrap()).unwrap();
    assert_eq!(g_doc["model"], "deepseek/deepseek-chat");

    // Re-bind for budget profile and save via `profile save budget`.
    run_ok(
        home.path(),
        &["use", "claude", "deepseek/deepseek-chat"],
        &[],
    );
    run_ok(home.path(), &["profile", "save", "budget"], &[]);

    // Switch back to `work` using 1-arg `use work` shortcut!
    run_ok(home.path(), &["use", "work"], &[]);
    let c_doc2: Value = serde_json::from_str(&fs::read_to_string(&claude_path).unwrap()).unwrap();
    assert_eq!(c_doc2["env"]["ANTHROPIC_MODEL"], "group/work-pool");

    // Start gateway and test agent_routes + hot-reload profile switching without restarting!
    let gw = RunningGateway::start(home.path(), &["--duplicate-window-ms", "0"], &[]).await;
    let client = http_client();

    // Under `work`, claude -> group/work-pool -> anthropic!
    let r_work = client
        .post(gw.url("/v1/messages"))
        .json(&json!({
            "model": "claude-default",
            "max_tokens": 32,
            "messages": [{"role": "user", "content": "hi"}]
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(r_work.status(), 200);
    assert_eq!(r_work.headers()["x-magpie-provider"], "anthropic");
    let w_body: Value = r_work.json().await.unwrap();
    assert_eq!(w_body["content"][0]["text"], "work-ant");

    // Switch live profile to `budget` (claude -> deepseek/deepseek-chat) while gateway stays up!
    // Sleep briefly so filesystem mtime advances on coarse-mtime filesystems.
    tokio::time::sleep(Duration::from_millis(20)).await;
    run_ok(home.path(), &["use", "budget"], &[]);

    let r_budget = client
        .post(gw.url("/v1/messages"))
        .json(&json!({
            "model": "claude-default",
            "max_tokens": 32,
            "messages": [{"role": "user", "content": "hi budget"}]
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(r_budget.status(), 200);
    assert_eq!(r_budget.headers()["x-magpie-provider"], "deepseek");
    let b_body: Value = r_budget.json().await.unwrap();
    assert_eq!(b_body["content"][0]["text"], "budget-ds");

    // Estimated tokens must be recorded since mock omitted `usage`!
    let status: Value = client
        .get(gw.url("/api/status"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(status["active_profile"], "budget");
    assert_eq!(status["agent_routes"]["claude"], "deepseek/deepseek-chat");
    assert!(
        status["usage_ledger"]["totals"]["estimated_input_tokens"]
            .as_u64()
            .unwrap()
            > 0
    );
    assert!(
        status["usage_ledger"]["totals"]["estimated_output_tokens"]
            .as_u64()
            .unwrap()
            > 0
    );

    // `quota --reset` clears persisted usage ledger.
    run_ok(home.path(), &["quota", "--reset"], &[]);
    let after_reset: Value =
        serde_json::from_str(&run_ok(home.path(), &["quota", "--json"], &[])).unwrap();
    assert_eq!(after_reset["totals"]["requests"], 0);

    // `disconnect all` restores every single agent config byte-for-byte!
    run_ok(home.path(), &["disconnect", "all"], &[]);
    assert_eq!(fs::read_to_string(&claude_path).unwrap(), orig_claude);
    assert_eq!(fs::read_to_string(&codex_path).unwrap(), orig_codex);
    assert_eq!(fs::read_to_string(&opencode_path).unwrap(), orig_opencode);
    assert_eq!(fs::read_to_string(&gemini_path).unwrap(), orig_gemini);

    t_ant.abort();
    t_ds.abort();
}

#[tokio::test]
async fn group_failover_on_connect_error_and_402_quota_but_never_on_400() {
    let home = tempfile::tempdir().unwrap();

    // Dead port to simulate connection failure.
    let dead_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let dead_url = format!("http://{}", dead_listener.local_addr().unwrap());
    drop(dead_listener);

    // Flaky provider: 1st -> 402 quota exhausted, 2nd -> 400 invalid request (must NOT fail over!).
    let flaky_hits = Arc::new(AtomicUsize::new(0));
    let flaky_hits_c = Arc::clone(&flaky_hits);
    let flaky_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let flaky_url = format!("http://{}", flaky_listener.local_addr().unwrap());
    let flaky_task = tokio::spawn(async move {
        let app = Router::new().fallback(move || {
            let hits = Arc::clone(&flaky_hits_c);
            async move {
                if hits.fetch_add(1, Ordering::SeqCst) == 0 {
                    (
                        StatusCode::PAYMENT_REQUIRED,
                        Json(json!({"error":{"message":"monthly quota exhausted"}})),
                    )
                        .into_response()
                } else {
                    (
                        StatusCode::BAD_REQUEST,
                        Json(json!({"error":{"message":"invalid parameter"}})),
                    )
                        .into_response()
                }
            }
        });
        axum::serve(flaky_listener, app).await.unwrap();
    });

    // Healthy backup provider.
    let ok_hits = Arc::new(AtomicUsize::new(0));
    let ok_hits_c = Arc::clone(&ok_hits);
    let ok_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let ok_url = format!("http://{}", ok_listener.local_addr().unwrap());
    let ok_task = tokio::spawn(async move {
        let app = Router::new().fallback(move || {
            let hits = Arc::clone(&ok_hits_c);
            async move {
                hits.fetch_add(1, Ordering::SeqCst);
                Json(json!({
                    "id": "chat_ok",
                    "object": "chat.completion",
                    "model": "backup-m",
                    "choices": [{"index": 0, "message": {"role": "assistant", "content": "backup-ok"}, "finish_reason": "stop"}]
                }))
            }
        });
        axum::serve(ok_listener, app).await.unwrap();
    });

    run_ok(
        home.path(),
        &[
            "provider",
            "add",
            "dead",
            "--base-url",
            &dead_url,
            "--api-key",
            "k",
        ],
        &[],
    );
    run_ok(
        home.path(),
        &[
            "provider",
            "add",
            "flaky",
            "--base-url",
            &flaky_url,
            "--api-key",
            "k",
        ],
        &[],
    );
    run_ok(
        home.path(),
        &[
            "provider",
            "add",
            "backup",
            "--base-url",
            &ok_url,
            "--api-key",
            "k",
        ],
        &[],
    );
    run_ok(
        home.path(),
        &[
            "group",
            "add",
            "conn-pool",
            "--models",
            "dead/m,backup/backup-m",
        ],
        &[],
    );
    run_ok(
        home.path(),
        &[
            "group",
            "add",
            "quota-pool",
            "--models",
            "flaky/m,backup/backup-m",
        ],
        &[],
    );

    let gw = RunningGateway::start(home.path(), &["--duplicate-window-ms", "0"], &[]).await;
    let client = http_client();

    // 1) Connection error fails over to backup.
    let r_conn = client
        .post(gw.url("/v1/chat/completions"))
        .json(&json!({"model": "group/conn-pool", "messages": [{"role": "user", "content": "a"}]}))
        .send()
        .await
        .unwrap();
    assert_eq!(r_conn.status(), 200);
    assert_eq!(r_conn.headers()["x-magpie-provider"], "backup");

    // 2) 402 quota exhausted fails over to backup.
    let r_quota = client
        .post(gw.url("/v1/chat/completions"))
        .json(&json!({"model": "group/quota-pool", "messages": [{"role": "user", "content": "b"}]}))
        .send()
        .await
        .unwrap();
    assert_eq!(r_quota.status(), 200);
    assert_eq!(r_quota.headers()["x-magpie-provider"], "backup");
    assert_eq!(ok_hits.load(Ordering::SeqCst), 2);

    // 3) 400 invalid request does NOT fail over to backup!
    let r_bad = client
        .post(gw.url("/v1/chat/completions"))
        .json(&json!({"model": "group/quota-pool", "messages": [{"role": "user", "content": "c"}]}))
        .send()
        .await
        .unwrap();
    assert_eq!(r_bad.status(), 400);
    assert_eq!(ok_hits.load(Ordering::SeqCst), 2);

    flaky_task.abort();
    ok_task.abort();
}

#[tokio::test]
async fn direct_provider_model_sse_bridge_and_cli_list_commands() {
    let home = tempfile::tempdir().unwrap();

    // Mock OpenAI SSE server.
    let oa_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let oa_url = format!("http://{}", oa_listener.local_addr().unwrap());
    let oa_task = tokio::spawn(async move {
        let app = Router::new().fallback(|req: Request| async move {
            assert_eq!(req.uri().path(), "/v1/chat/completions");
            assert_eq!(req.headers()["authorization"], "Bearer sk-sse-oa");
            let body: Value =
                serde_json::from_slice(&to_bytes(req.into_body(), 1 << 20).await.unwrap()).unwrap();
            assert_eq!(body["model"], "gpt-5.2");
            assert_eq!(body["stream"], true);
            let sse = concat!(
                "data: {\"id\":\"chat_sse\",\"model\":\"gpt-5.2\",\"choices\":[{\"index\":0,\"delta\":{\"role\":\"assistant\",\"content\":\"hello \"}}]}\n\n",
                "data: {\"id\":\"chat_sse\",\"model\":\"gpt-5.2\",\"choices\":[{\"index\":0,\"delta\":{\"content\":\"world\"},\"finish_reason\":\"stop\"}]}\n\n",
                "data: {\"id\":\"chat_sse\",\"model\":\"gpt-5.2\",\"choices\":[],\"usage\":{\"prompt_tokens\":12,\"completion_tokens\":6,\"total_tokens\":18}}\n\n",
                "data: [DONE]\n\n"
            );
            axum::response::Response::builder()
                .status(StatusCode::OK)
                .header(axum::http::header::CONTENT_TYPE, "text/event-stream")
                .body(axum::body::Body::from(sse))
                .unwrap()
        });
        axum::serve(oa_listener, app).await.unwrap();
    });

    run_ok(
        home.path(),
        &[
            "provider",
            "add",
            "openai",
            "--protocol",
            "openai",
            "--base-url",
            &oa_url,
            "--api-key",
            "sk-sse-oa",
            "--models",
            "gpt-5.2",
        ],
        &[],
    );
    run_ok(
        home.path(),
        &["group", "add", "g1", "--models", "openai/gpt-5.2"],
        &[],
    );
    run_ok(home.path(), &["claude", "openai/gpt-5.2", "--no-wire"], &[]);
    run_ok(home.path(), &["save", "default-scene"], &[]);

    // Human-readable list / inspect commands all succeed cleanly.
    assert!(run_ok(home.path(), &["provider", "list"], &[]).contains("openai"));
    assert!(run_ok(home.path(), &["group", "list"], &[]).contains("group/g1"));
    assert!(run_ok(home.path(), &["profile", "list"], &[]).contains("default-scene"));
    assert!(run_ok(home.path(), &["claude"], &[]).contains("openai/gpt-5.2"));

    let gw = RunningGateway::start(home.path(), &["--duplicate-window-ms", "0"], &[]).await;
    let client = http_client();

    // Direct `<provider>/<model>` SSE streaming from Anthropic Messages client -> OpenAI Chat!
    let resp = client
        .post(gw.url("/v1/messages"))
        .header("x-api-key", "sk-ant-client-unused")
        .json(&json!({
            "model": "openai/gpt-5.2",
            "max_tokens": 64,
            "stream": true,
            "messages": [{"role": "user", "content": "say hi"}]
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    assert_eq!(resp.headers()["x-magpie-provider"], "openai");
    let sse_text = resp.text().await.unwrap();
    assert!(sse_text.contains("event: message_start"), "{sse_text}");
    assert!(sse_text.contains("hello "), "{sse_text}");
    assert!(sse_text.contains("world"), "{sse_text}");
    assert!(sse_text.contains("event: message_stop"), "{sse_text}");

    // Verify streaming token usage was persisted to the usage ledger.
    let quota: Value =
        serde_json::from_str(&run_ok(home.path(), &["quota", "--json"], &[])).unwrap();
    assert_eq!(quota["by_provider"]["openai"]["success"], 1);
    assert_eq!(quota["by_provider"]["openai"]["input_tokens"], 12);
    assert_eq!(quota["by_provider"]["openai"]["output_tokens"], 6);

    oa_task.abort();
}
