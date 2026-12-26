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

fn run_bin(bin: &str, home: &Path, args: &[&str], envs: &[(&str, &str)]) -> Output {
    let mut cmd = StdCommand::new(bin);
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
fn magpie_rust_binary_works_and_redacts_keys() {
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
    // Enable --shared-idempotency so keyed 503 failover is allowed while unkeyed 503 stays protected.
    let gw = RunningGateway::start(
        home.path(),
        &["--duplicate-window-ms", "0", "--shared-idempotency"],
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

    // 1st request: Anthropic 429 -> seamless cross-protocol failover to OpenAI (no Idempotency-Key needed)!
    let r1 = send_msg("turn 1").send().await.unwrap();
    assert_eq!(r1.status(), 200);
    assert_eq!(r1.headers()["x-magpie-provider"], "openai");
    assert_eq!(r1.headers()["x-magpie-group"], "opus-pool");
    let b1: Value = r1.json().await.unwrap();
    assert_eq!(b1["type"], "message");
    assert_eq!(b1["content"][0]["text"], "from-openai-failover");
    assert_eq!(b1["usage"]["input_tokens"], 42);
    assert_eq!(b1["usage"]["output_tokens"], 18);

    // 2nd request: Anthropic 503 with Idempotency-Key -> safe cross-protocol failover to OpenAI!
    let r2 = send_msg("turn 2")
        .header("idempotency-key", "turn-2-key")
        .send()
        .await
        .unwrap();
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

    // Verify /api/status exposes full multi-provider fields without leaking secrets.
    for ep in ["/api/status"] {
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
    assert!(
        home.path()
            .join(".config/magpie-rust/usage.jsonl")
            .is_file()
    );
    assert!(
        home.path()
            .join(".config/magpie-rust/usage-state.json")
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

    let gw = RunningGateway::start(
        home.path(),
        &["--duplicate-window-ms", "0", "--shared-idempotency"],
        &[],
    )
    .await;
    let client = http_client();

    // Chat Completions 429 -> Anthropic failover (no Idempotency-Key needed)!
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

    // Stateless Responses 503 WITHOUT Idempotency-Key MUST NOT replay!
    let r_resp_unkeyed = client
        .post(gw.url("/v1/responses"))
        .header("authorization", "Bearer sk-client-oa")
        .json(&json!({
            "model": "group/omni-pool",
            "input": "hello unkeyed"
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(r_resp_unkeyed.status(), 503);
    assert!(
        r_resp_unkeyed
            .headers()
            .get("x-magpie-failover-skipped")
            .and_then(|v| v.to_str().ok())
            .is_some_and(|v| v.contains("requires_idempotency_or_failover_on_5xx"))
    );
    assert_eq!(ant_hits.load(Ordering::SeqCst), 1);

    // Stateless Responses 503 WITH Idempotency-Key -> Anthropic failover!
    let r_resp = client
        .post(gw.url("/v1/responses"))
        .header("authorization", "Bearer sk-client-oa")
        .header("idempotency-key", "resp-key-1")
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

    // Stateful Responses (`previous_response_id`) MUST NOT fail over to Anthropic,
    // and must expose why the Anthropic backup was skipped!
    let r_stateful = client
        .post(gw.url("/v1/responses"))
        .header("authorization", "Bearer sk-client-oa")
        .header("idempotency-key", "resp-stateful-key")
        .json(&json!({
            "model": "group/omni-pool",
            "previous_response_id": "resp_prev_123",
            "input": "continue"
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(r_stateful.status(), 503);
    assert_eq!(
        r_stateful.headers()["x-magpie-skipped-targets"],
        "anthropic:unsupported_stateful_responses"
    );
    assert!(
        r_stateful.headers()["x-magpie-failover-skipped"]
            .to_str()
            .unwrap()
            .contains("anthropic:unsupported_stateful_responses")
    );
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
    assert_eq!(oc_doc["model"], "magpie-rust/deepseek/deepseek-chat");
    let g_doc: Value = serde_json::from_str(&fs::read_to_string(&gemini_path).unwrap()).unwrap();
    assert_eq!(g_doc["model"]["name"], "deepseek/deepseek-chat");
    assert_eq!(g_doc["security"]["auth"]["selectedType"], "gemini-api-key");
    let g_env = fs::read_to_string(home.path().join(".gemini/.env")).unwrap();
    assert!(g_env.contains("GOOGLE_GEMINI_BASE_URL=http://127.0.0.1:8787"));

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
                    use std::io::Write;
                    let mut encoder =
                        flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
                    encoder
                        .write_all(br#"{"error":{"message":"monthly quota exhausted"}}"#)
                        .unwrap();
                    (
                        StatusCode::PAYMENT_REQUIRED,
                        [
                            ("content-type", "application/json"),
                            ("content-encoding", "X-GZIP"),
                        ],
                        encoder.finish().unwrap(),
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

fn load_client_fixture(name: &str) -> Value {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/clients")
        .join(name);
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

#[tokio::test]
async fn claude_code_fixture_query_string_uses_group_routing_and_503_failover() {
    let home = tempfile::tempdir().unwrap();
    let fixture = load_client_fixture("claude_code_first.json");
    let fixture_path = fixture["path"].as_str().unwrap();
    assert_eq!(fixture_path, "/v1/messages?beta=true");

    // Default upstream should NEVER be hit when routing to group/g-ant!
    let default_hits = Arc::new(AtomicUsize::new(0));
    let default_hits_c = Arc::clone(&default_hits);
    let default_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let default_url = format!("http://{}", default_listener.local_addr().unwrap());
    let default_task = tokio::spawn(async move {
        let app = Router::new().fallback(move |_req: Request| {
            let hits = Arc::clone(&default_hits_c);
            async move {
                hits.fetch_add(1, Ordering::SeqCst);
                (
                    StatusCode::NOT_FOUND,
                    Json(json!({"error":{"message":"model group/g-ant not found"}})),
                )
                    .into_response()
            }
        });
        axum::serve(default_listener, app).await.unwrap();
    });

    // Primary Anthropic returns 503, verifying `?beta=true` is forwarded verbatim.
    let ant1_hits = Arc::new(AtomicUsize::new(0));
    let ant1_hits_c = Arc::clone(&ant1_hits);
    let ant1_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let ant1_url = format!("http://{}", ant1_listener.local_addr().unwrap());
    let ant1_task = tokio::spawn(async move {
        let app = Router::new().fallback(move |req: Request| {
            let hits = Arc::clone(&ant1_hits_c);
            async move {
                assert_eq!(req.uri().path_and_query().unwrap().as_str(), "/v1/messages?beta=true");
                let body = axum::body::to_bytes(req.into_body(), 1024 * 1024).await.unwrap();
                let v: Value = serde_json::from_slice(&body).unwrap();
                assert_eq!(v["model"], "claude-opus-4-6");
                hits.fetch_add(1, Ordering::SeqCst);
                (
                    StatusCode::SERVICE_UNAVAILABLE,
                    Json(json!({"type":"error","error":{"type":"overloaded_error","message":"overloaded"}})),
                )
                    .into_response()
            }
        });
        axum::serve(ant1_listener, app).await.unwrap();
    });

    // Backup Anthropic returns 200 SSE, verifying `?beta=true` is forwarded verbatim.
    let ant2_hits = Arc::new(AtomicUsize::new(0));
    let ant2_hits_c = Arc::clone(&ant2_hits);
    let ant2_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let ant2_url = format!("http://{}", ant2_listener.local_addr().unwrap());
    let ant2_task = tokio::spawn(async move {
        let app = Router::new().fallback(move |req: Request| {
            let hits = Arc::clone(&ant2_hits_c);
            async move {
                assert_eq!(req.uri().path_and_query().unwrap().as_str(), "/v1/messages?beta=true");
                let body = axum::body::to_bytes(req.into_body(), 1024 * 1024).await.unwrap();
                let v: Value = serde_json::from_slice(&body).unwrap();
                assert_eq!(v["model"], "claude-sonnet-4-6");
                hits.fetch_add(1, Ordering::SeqCst);
                let sse = concat!(
                    "event: message_start\ndata: {\"type\":\"message_start\",\"message\":{\"id\":\"msg_ant2\",\"type\":\"message\",\"role\":\"assistant\",\"model\":\"claude-sonnet-4-6\",\"content\":[],\"stop_reason\":null,\"usage\":{\"input_tokens\":20,\"output_tokens\":1}}}\n\n",
                    "event: content_block_start\ndata: {\"type\":\"content_block_start\",\"index\":0,\"content_block\":{\"type\":\"text\",\"text\":\"\"}}\n\n",
                    "event: content_block_delta\ndata: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"text_delta\",\"text\":\"backup-ok\"}}\n\n",
                    "event: content_block_stop\ndata: {\"type\":\"content_block_stop\",\"index\":0}\n\n",
                    "event: message_delta\ndata: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"end_turn\",\"stop_sequence\":null},\"usage\":{\"output_tokens\":4}}\n\n",
                    "event: message_stop\ndata: {\"type\":\"message_stop\"}\n\n",
                );
                (
                    [(axum::http::header::CONTENT_TYPE, "text/event-stream")],
                    sse,
                )
                    .into_response()
            }
        });
        axum::serve(ant2_listener, app).await.unwrap();
    });

    run_ok(
        home.path(),
        &[
            "provider",
            "add",
            "ant1",
            "--protocol",
            "anthropic",
            "--base-url",
            &ant1_url,
            "--api-key",
            "sk-ant-1",
        ],
        &[],
    );
    run_ok(
        home.path(),
        &[
            "provider",
            "add",
            "ant2",
            "--protocol",
            "anthropic",
            "--base-url",
            &ant2_url,
            "--api-key",
            "sk-ant-2",
        ],
        &[],
    );
    run_ok(
        home.path(),
        &[
            "group",
            "add",
            "g-ant",
            "models=ant1/claude-opus-4-6,ant2/claude-sonnet-4-6",
            "routing=failover",
        ],
        &[],
    );
    run_ok(home.path(), &["claude", "group/g-ant"], &[]);
    let claude_cfg: Value = serde_json::from_str(
        &std::fs::read_to_string(home.path().join(".claude/settings.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(claude_cfg["env"]["ANTHROPIC_MODEL"], "group/g-ant");

    let gw = RunningGateway::start(
        home.path(),
        &[
            "--upstream",
            &default_url,
            "--duplicate-window-ms",
            "0",
            "--failover-on-5xx",
        ],
        &[],
    )
    .await;
    let client = http_client();

    let mut body = fixture["body"].clone();
    body["model"] = json!("group/g-ant");
    let resp = client
        .post(gw.url(fixture_path))
        .header("x-api-key", "sk-client")
        .header("anthropic-version", "2023-06-01")
        .json(&body)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    assert_eq!(resp.headers()["x-magpie-provider"], "ant2");
    assert_eq!(resp.headers()["x-magpie-group"], "g-ant");
    let text = resp.text().await.unwrap();
    assert!(text.contains("backup-ok"), "{text}");
    assert_eq!(default_hits.load(Ordering::SeqCst), 0);
    assert_eq!(ant1_hits.load(Ordering::SeqCst), 1);
    assert_eq!(ant2_hits.load(Ordering::SeqCst), 1);

    default_task.abort();
    ant1_task.abort();
    ant2_task.abort();
}

#[tokio::test]
async fn claude_code_and_codex_0179_cross_protocol_sse_failover_and_skip_diagnostics() {
    let home = tempfile::tempdir().unwrap();
    let claude_first = load_client_fixture("claude_code_first.json");
    let claude_tool_result = load_client_fixture("claude_code_tool_result.json");
    let codex_first = load_client_fixture("codex_first.json");
    let codex_tool_result = load_client_fixture("codex_tool_result.json");

    // 1) Claude Code (/v1/messages?beta=true, array system, cache_control, thinking, metadata,
    //    context_management, output_config, tools, stream:true) -> Anthropic 503 -> OpenAI Chat SSE!
    let ant_fail_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let ant_fail_url = format!("http://{}", ant_fail_listener.local_addr().unwrap());
    let ant_fail_task = tokio::spawn(async move {
        let app = Router::new().fallback(|req: Request| async move {
            let status = if req.headers().contains_key("x-test-429") {
                StatusCode::TOO_MANY_REQUESTS
            } else {
                StatusCode::SERVICE_UNAVAILABLE
            };
            (
                status,
                Json(json!({"type":"error","error":{"type":"overloaded_error","message":"down"}})),
            )
                .into_response()
        });
        axum::serve(ant_fail_listener, app).await.unwrap();
    });

    let oa_backup_hits = Arc::new(AtomicUsize::new(0));
    let oa_backup_hits_c = Arc::clone(&oa_backup_hits);
    let oa_backup_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let oa_backup_url = format!("http://{}", oa_backup_listener.local_addr().unwrap());
    let oa_backup_task = tokio::spawn(async move {
        let app = Router::new().fallback(move |req: Request| {
            let hits = Arc::clone(&oa_backup_hits_c);
            async move {
                assert_eq!(req.uri().path(), "/v1/chat/completions");
                assert_eq!(req.headers()["authorization"], "Bearer sk-oa-cc");
                assert!(!req.headers().contains_key("x-api-key"));
                let body = axum::body::to_bytes(req.into_body(), 1024 * 1024).await.unwrap();
                let v: Value = serde_json::from_slice(&body).unwrap();
                assert_eq!(v["model"], "gpt-5.5");
                assert_eq!(v["reasoning_effort"], "high");
                assert!(v.get("thinking").is_none());
                assert!(v.get("metadata").is_none());
                assert!(v.get("context_management").is_none());
                assert!(v.get("output_config").is_none());
                assert!(v.get("cache_control").is_none());
                assert_eq!(v["messages"][0]["role"], "system");
                assert!(
                    v["messages"][0]["content"]
                        .as_str()
                        .unwrap()
                        .contains("fixture system prompt")
                );
                assert!(v["tools"].as_array().unwrap().len() >= 2);
                hits.fetch_add(1, Ordering::SeqCst);

                let sse = concat!(
                    "data: {\"id\":\"chatcmpl_cc\",\"model\":\"gpt-5.5\",\"choices\":[{\"delta\":{\"role\":\"assistant\",\"content\":\"hello from openai\"},\"finish_reason\":null}]}\n\n",
                    "data: {\"id\":\"chatcmpl_cc\",\"model\":\"gpt-5.5\",\"choices\":[{\"delta\":{},\"finish_reason\":\"stop\"}],\"usage\":{\"prompt_tokens\":30,\"completion_tokens\":8}}\n\n",
                    "data: [DONE]\n\n",
                );
                (
                    [(axum::http::header::CONTENT_TYPE, "text/event-stream")],
                    sse,
                )
                    .into_response()
            }
        });
        axum::serve(oa_backup_listener, app).await.unwrap();
    });

    // 2) Codex CLI 0.179.0 (/v1/responses with reasoning:{effort:"medium"},
    //    include:["reasoning.encrypted_content"], text:{verbosity:"low"}, prompt_cache_key,
    //    client_metadata, stream:true) -> OpenAI 503 -> Anthropic Messages SSE (with thinking block)!
    let oa_fail_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let oa_fail_url = format!("http://{}", oa_fail_listener.local_addr().unwrap());
    let oa_fail_task = tokio::spawn(async move {
        let app = Router::new().fallback(|| async {
            (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(json!({"error":{"message":"openai down"}})),
            )
                .into_response()
        });
        axum::serve(oa_fail_listener, app).await.unwrap();
    });

    let ant_backup_hits = Arc::new(AtomicUsize::new(0));
    let ant_backup_hits_c = Arc::clone(&ant_backup_hits);
    let ant_backup_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let ant_backup_url = format!("http://{}", ant_backup_listener.local_addr().unwrap());
    let ant_backup_task = tokio::spawn(async move {
        let app = Router::new().fallback(move |req: Request| {
            let hits = Arc::clone(&ant_backup_hits_c);
            async move {
                assert_eq!(req.uri().path(), "/v1/messages");
                assert_eq!(req.headers()["x-api-key"], "sk-ant-codex");
                assert!(!req.headers().contains_key("authorization"));
                let body = axum::body::to_bytes(req.into_body(), 1024 * 1024).await.unwrap();
                let v: Value = serde_json::from_slice(&body).unwrap();
                assert_eq!(v["model"], "claude-opus-4-6");
                assert_eq!(
                    v["thinking"],
                    json!({"type": "enabled", "budget_tokens": 4096})
                );
                assert!(v["max_tokens"].as_u64().unwrap() > 4096);
                assert!(v.get("include").is_none());
                assert!(v.get("prompt_cache_key").is_none());
                assert!(v.get("client_metadata").is_none());
                assert!(v.get("text").is_none());
                hits.fetch_add(1, Ordering::SeqCst);

                // Emit an Anthropic thinking block at index 0 BEFORE text block at index 1!
                let sse = concat!(
                    "event: message_start\ndata: {\"type\":\"message_start\",\"message\":{\"id\":\"msg_cdx\",\"type\":\"message\",\"role\":\"assistant\",\"model\":\"claude-opus-4-6\",\"content\":[],\"stop_reason\":null,\"usage\":{\"input_tokens\":25,\"output_tokens\":1}}}\n\n",
                    "event: content_block_start\ndata: {\"type\":\"content_block_start\",\"index\":0,\"content_block\":{\"type\":\"thinking\",\"thinking\":\"\"}}\n\n",
                    "event: content_block_delta\ndata: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"thinking_delta\",\"thinking\":\"pondering...\"}}\n\n",
                    "event: content_block_stop\ndata: {\"type\":\"content_block_stop\",\"index\":0}\n\n",
                    "event: content_block_start\ndata: {\"type\":\"content_block_start\",\"index\":1,\"content_block\":{\"type\":\"text\",\"text\":\"\"}}\n\n",
                    "event: content_block_delta\ndata: {\"type\":\"content_block_delta\",\"index\":1,\"delta\":{\"type\":\"text_delta\",\"text\":\"hello from anthropic\"}}\n\n",
                    "event: content_block_stop\ndata: {\"type\":\"content_block_stop\",\"index\":1}\n\n",
                    "event: message_delta\ndata: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"end_turn\",\"stop_sequence\":null},\"usage\":{\"output_tokens\":9}}\n\n",
                    "event: message_stop\ndata: {\"type\":\"message_stop\"}\n\n",
                );
                (
                    [(axum::http::header::CONTENT_TYPE, "text/event-stream")],
                    sse,
                )
                    .into_response()
            }
        });
        axum::serve(ant_backup_listener, app).await.unwrap();
    });

    for args in [
        vec![
            "provider",
            "add",
            "ant-fail",
            "--protocol",
            "anthropic",
            "--base-url",
            &ant_fail_url,
            "--api-key",
            "sk-ant-fail",
        ],
        vec![
            "provider",
            "add",
            "oa-backup",
            "--protocol",
            "openai",
            "--base-url",
            &oa_backup_url,
            "--api-key",
            "sk-oa-cc",
        ],
        vec![
            "provider",
            "add",
            "oa-fail",
            "--protocol",
            "openai-responses",
            "--base-url",
            &oa_fail_url,
            "--api-key",
            "sk-oa-fail",
        ],
        vec![
            "provider",
            "add",
            "ant-backup",
            "--protocol",
            "anthropic",
            "--base-url",
            &ant_backup_url,
            "--api-key",
            "sk-ant-codex",
        ],
        vec![
            "group",
            "add",
            "cc-cross",
            "models=ant-fail/claude-opus-4-6,oa-backup/gpt-5.5",
            "routing=failover",
        ],
        vec![
            "group",
            "add",
            "cdx-cross",
            "models=oa-fail/gpt-5.5,ant-backup/claude-opus-4-6",
            "routing=failover",
        ],
    ] {
        run_ok(home.path(), &args, &[]);
    }

    let gw = RunningGateway::start(
        home.path(),
        &["--duplicate-window-ms", "0", "--failover-on-5xx"],
        &[],
    )
    .await;
    let client = http_client();

    // Test both claude_code_first.json and claude_code_tool_result.json on /v1/messages?beta=true!
    for (idx, fixture) in [&claude_first, &claude_tool_result].into_iter().enumerate() {
        let mut body = fixture["body"].clone();
        body["model"] = json!("group/cc-cross");
        let resp = client
            .post(gw.url(fixture["path"].as_str().unwrap()))
            .header("x-api-key", "sk-client-cc")
            .header("anthropic-version", "2023-06-01")
            .json(&body)
            .send()
            .await
            .unwrap();
        assert_eq!(resp.status(), 200, "claude fixture {idx}");
        assert_eq!(resp.headers()["x-magpie-provider"], "oa-backup");
        assert_eq!(resp.headers()["x-magpie-group"], "cc-cross");
        let sse = resp.text().await.unwrap();
        assert!(sse.contains("event: message_start"), "{sse}");
        assert!(sse.contains("hello from openai"), "{sse}");
        assert!(sse.contains("event: message_stop"), "{sse}");
    }
    assert_eq!(oa_backup_hits.load(Ordering::SeqCst), 2);

    // Test both codex_first.json and codex_tool_result.json on /v1/responses!
    for (idx, fixture) in [&codex_first, &codex_tool_result].into_iter().enumerate() {
        let mut body = fixture["body"].clone();
        body["model"] = json!("group/cdx-cross");
        let resp = client
            .post(gw.url(fixture["path"].as_str().unwrap()))
            .header("authorization", "Bearer sk-client-cdx")
            .json(&body)
            .send()
            .await
            .unwrap();
        assert_eq!(resp.status(), 200, "codex fixture {idx}");
        assert_eq!(resp.headers()["x-magpie-provider"], "ant-backup");
        assert_eq!(resp.headers()["x-magpie-group"], "cdx-cross");
        let sse = resp.text().await.unwrap();
        assert!(sse.contains("event: response.created"), "{sse}");
        assert!(
            sse.contains("response.reasoning_summary_text.delta")
                && sse.contains("\"delta\":\"pondering...\""),
            "thinking block must map to Responses reasoning summary item: {sse}"
        );
        assert!(
            sse.contains("\"output_index\":0") && sse.contains("\"output_index\":1"),
            "reasoning (0) and message (1) must use contiguous output_index: {sse}"
        );
        assert!(sse.contains("hello from anthropic"), "{sse}");
        assert!(sse.contains("event: response.completed"), "{sse}");
    }
    assert_eq!(ant_backup_hits.load(Ordering::SeqCst), 2);

    // Non-silent skip diagnostics: an Anthropic request with an audio block has no Chat equivalent.
    // Primary returns 429; response MUST expose x-magpie-skipped-targets and x-magpie-failover-skipped.
    let r_audio = client
        .post(gw.url("/v1/messages?beta=true"))
        .header("x-api-key", "sk-client-cc")
        .header("x-test-429", "1")
        .json(&json!({
            "model": "group/cc-cross",
            "max_tokens": 64,
            "messages": [{"role": "user", "content": [{"type": "audio", "source": {"type": "base64", "media_type": "audio/wav", "data": "AA=="}}]}]
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(r_audio.status(), 429);
    assert_eq!(
        r_audio.headers()["x-magpie-skipped-targets"],
        "oa-backup:unsupported_messages_content"
    );
    assert!(
        r_audio.headers()["x-magpie-failover-skipped"]
            .to_str()
            .unwrap()
            .contains("oa-backup:unsupported_messages_content")
    );
    assert_eq!(oa_backup_hits.load(Ordering::SeqCst), 2);

    ant_fail_task.abort();
    oa_backup_task.abort();
    oa_fail_task.abort();
    ant_backup_task.abort();
}

#[tokio::test]
async fn group_5xx_failover_requires_idempotency_or_explicit_opt_in() {
    let home = tempfile::tempdir().unwrap();
    let status_seq = Arc::new(AtomicUsize::new(0));
    let status_seq_c = Arc::clone(&status_seq);
    let primary_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let primary_url = format!("http://{}", primary_listener.local_addr().unwrap());
    let primary_task = tokio::spawn(async move {
        let app = Router::new().fallback(move |req: Request| {
            let seq = Arc::clone(&status_seq_c);
            async move {
                let code = req
                    .headers()
                    .get("x-force-status")
                    .and_then(|v| v.to_str().ok())
                    .and_then(|s| s.parse::<u16>().ok())
                    .unwrap_or_else(|| {
                        let _ = seq.fetch_add(1, Ordering::SeqCst);
                        503
                    });
                (
                    StatusCode::from_u16(code).unwrap(),
                    Json(json!({"error":{"message":"primary error"}})),
                )
                    .into_response()
            }
        });
        axum::serve(primary_listener, app).await.unwrap();
    });

    let backup_hits = Arc::new(AtomicUsize::new(0));
    let backup_hits_c = Arc::clone(&backup_hits);
    let backup_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let backup_url = format!("http://{}", backup_listener.local_addr().unwrap());
    let backup_task = tokio::spawn(async move {
        let app = Router::new().fallback(move || {
            let hits = Arc::clone(&backup_hits_c);
            async move {
                hits.fetch_add(1, Ordering::SeqCst);
                Json(json!({
                    "id": "msg_b",
                    "type": "message",
                    "role": "assistant",
                    "model": "m2",
                    "content": [{"type": "text", "text": "backup"}],
                    "stop_reason": "end_turn",
                    "stop_sequence": null,
                    "usage": {"input_tokens": 5, "output_tokens": 3}
                }))
                .into_response()
            }
        });
        axum::serve(backup_listener, app).await.unwrap();
    });

    run_ok(
        home.path(),
        &[
            "provider",
            "add",
            "p1",
            "--protocol",
            "anthropic",
            "--base-url",
            &primary_url,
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
            "--protocol",
            "anthropic",
            "--base-url",
            &backup_url,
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
            "safe-g",
            "models=p1/m1,p2/m2",
            "routing=failover",
        ],
        &[],
    );

    let client = http_client();
    let make_body = || {
        json!({
            "model": "group/safe-g",
            "max_tokens": 32,
            "messages": [{"role": "user", "content": "ping"}]
        })
    };

    // 1. Default gateway: 500/502/503/504 MUST NOT replay POST; 429 MUST fail over automatically.
    {
        let gw = RunningGateway::start(home.path(), &["--duplicate-window-ms", "0"], &[]).await;
        for code in [500u16, 502, 503, 504] {
            let r = client
                .post(gw.url("/v1/messages"))
                .header("x-force-status", code.to_string())
                .json(&make_body())
                .send()
                .await
                .unwrap();
            assert_eq!(r.status().as_u16(), code);
            assert!(
                r.headers()["x-magpie-failover-skipped"]
                    .to_str()
                    .unwrap()
                    .contains("requires_idempotency_or_failover_on_5xx")
            );
        }
        assert_eq!(backup_hits.load(Ordering::SeqCst), 0);

        let r429 = client
            .post(gw.url("/v1/messages"))
            .header("x-force-status", "429")
            .json(&make_body())
            .send()
            .await
            .unwrap();
        assert_eq!(r429.status(), 200);
        assert_eq!(r429.headers()["x-magpie-provider"], "p2");
        assert_eq!(backup_hits.load(Ordering::SeqCst), 1);
    }

    // 2. With --shared-idempotency: 503 requires non-empty Idempotency-Key.
    {
        let gw = RunningGateway::start(
            home.path(),
            &["--duplicate-window-ms", "0", "--shared-idempotency"],
            &[],
        )
        .await;
        let r_no_key = client
            .post(gw.url("/v1/messages"))
            .header("x-force-status", "503")
            .json(&make_body())
            .send()
            .await
            .unwrap();
        assert_eq!(r_no_key.status(), 503);
        assert_eq!(backup_hits.load(Ordering::SeqCst), 1);

        let r_with_key = client
            .post(gw.url("/v1/messages"))
            .header("x-force-status", "503")
            .header("idempotency-key", "idem-503-ok")
            .json(&make_body())
            .send()
            .await
            .unwrap();
        assert_eq!(r_with_key.status(), 200);
        assert_eq!(r_with_key.headers()["x-magpie-provider"], "p2");
        assert_eq!(backup_hits.load(Ordering::SeqCst), 2);
    }

    // 3. With explicit --failover-on-5xx: 503 fails over even without Idempotency-Key.
    {
        let gw = RunningGateway::start(
            home.path(),
            &["--duplicate-window-ms", "0", "--failover-on-5xx"],
            &[],
        )
        .await;
        let r_opt_in = client
            .post(gw.url("/v1/messages"))
            .header("x-force-status", "503")
            .json(&make_body())
            .send()
            .await
            .unwrap();
        assert_eq!(r_opt_in.status(), 200);
        assert_eq!(r_opt_in.headers()["x-magpie-provider"], "p2");
        assert_eq!(backup_hits.load(Ordering::SeqCst), 3);
    }

    primary_task.abort();
    backup_task.abort();
}

#[tokio::test]
async fn v071_media_strict_web_search_stateful_sessions_and_real_usage_quota() {
    let home = tempfile::tempdir().unwrap();
    let claude_first = load_client_fixture("claude_code_first.json");
    let codex_first = load_client_fixture("codex_first.json");

    // Mock OpenAI Responses primary:
    // - Turn 1 (no previous_response_id) returns 200 SSE with response id "resp_turn1" + real usage
    // - Turn 2 (with previous_response_id == "resp_turn1") returns 429 to force cross-protocol failover to Anthropic!
    // - Requests with model "gpt-5.5-m2r" (Anthropic -> OpenAI Responses) return reasoning + text (JSON & SSE)
    let oa_resp_hits = Arc::new(AtomicUsize::new(0));
    let oa_resp_hits_c = Arc::clone(&oa_resp_hits);
    let oa_resp_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let oa_resp_url = format!("http://{}", oa_resp_listener.local_addr().unwrap());
    let oa_resp_task = tokio::spawn(async move {
        let app = Router::new().fallback(move |req: Request| {
            let hits = Arc::clone(&oa_resp_hits_c);
            async move {
                assert_eq!(req.uri().path(), "/v1/responses");
                let body: Value =
                    serde_json::from_slice(&to_bytes(req.into_body(), 4 << 20).await.unwrap())
                        .unwrap();
                hits.fetch_add(1, Ordering::SeqCst);

                if body["model"] == "gpt-5.5-m2r" {
                    // Verify image + PDF + web_search_preview bridged from Claude Code!
                    assert_eq!(body["tools"][0]["type"], "web_search_preview");
                    assert_eq!(body["input"][0]["content"][1]["type"], "input_image");
                    assert_eq!(body["input"][0]["content"][2]["type"], "input_file");
                    if body["stream"] == true {
                        let sse = concat!(
                            "event: response.created\ndata: {\"type\":\"response.created\",\"response\":{\"id\":\"resp_m2r_sse\",\"object\":\"response\",\"status\":\"in_progress\",\"model\":\"gpt-5.5-m2r\",\"output\":[]}}\n\n",
                            "event: response.output_item.added\ndata: {\"type\":\"response.output_item.added\",\"output_index\":0,\"item\":{\"type\":\"reasoning\",\"id\":\"rs_1\",\"status\":\"in_progress\",\"summary\":[]}}\n\n",
                            "event: response.reasoning_summary_part.added\ndata: {\"type\":\"response.reasoning_summary_part.added\",\"item_id\":\"rs_1\",\"output_index\":0,\"summary_index\":0,\"part\":{\"type\":\"summary_text\",\"text\":\"\"}}\n\n",
                            "event: response.reasoning_summary_text.delta\ndata: {\"type\":\"response.reasoning_summary_text.delta\",\"item_id\":\"rs_1\",\"output_index\":0,\"summary_index\":0,\"delta\":\"inspecting image\"}\n\n",
                            "event: response.output_item.done\ndata: {\"type\":\"response.output_item.done\",\"output_index\":0,\"item\":{\"type\":\"reasoning\",\"id\":\"rs_1\",\"status\":\"completed\",\"summary\":[{\"type\":\"summary_text\",\"text\":\"inspecting image\"}]}}\n\n",
                            "event: response.output_item.added\ndata: {\"type\":\"response.output_item.added\",\"output_index\":1,\"item\":{\"type\":\"message\",\"id\":\"msg_r1\",\"status\":\"in_progress\",\"role\":\"assistant\",\"content\":[]}}\n\n",
                            "event: response.output_text.delta\ndata: {\"type\":\"response.output_text.delta\",\"item_id\":\"msg_r1\",\"output_index\":1,\"content_index\":0,\"delta\":\"saw png and pdf\"}\n\n",
                            "event: response.output_item.done\ndata: {\"type\":\"response.output_item.done\",\"output_index\":1,\"item\":{\"type\":\"message\",\"id\":\"msg_r1\",\"status\":\"completed\",\"role\":\"assistant\",\"content\":[{\"type\":\"output_text\",\"text\":\"saw png and pdf\",\"annotations\":[]}]}}\n\n",
                            "event: response.completed\ndata: {\"type\":\"response.completed\",\"response\":{\"id\":\"resp_m2r_sse\",\"object\":\"response\",\"status\":\"completed\",\"model\":\"gpt-5.5-m2r\",\"output\":[{\"type\":\"reasoning\",\"id\":\"rs_1\",\"status\":\"completed\",\"summary\":[{\"type\":\"summary_text\",\"text\":\"inspecting image\"}]},{\"type\":\"message\",\"id\":\"msg_r1\",\"status\":\"completed\",\"role\":\"assistant\",\"content\":[{\"type\":\"output_text\",\"text\":\"saw png and pdf\",\"annotations\":[]}]}],\"usage\":{\"input_tokens\":55,\"output_tokens\":19,\"total_tokens\":74}}}\n\n",
                        );
                        return (
                            [(axum::http::header::CONTENT_TYPE, "text/event-stream")],
                            sse,
                        )
                            .into_response();
                    }
                    return Json(json!({
                        "id": "resp_m2r_json",
                        "object": "response",
                        "status": "completed",
                        "model": "gpt-5.5-m2r",
                        "output": [
                            {"type": "reasoning", "id": "rs_j1", "status": "completed", "summary": [{"type": "summary_text", "text": "json thought"}]},
                            {"type": "message", "id": "msg_j1", "status": "completed", "role": "assistant", "content": [{"type": "output_text", "text": "json reply", "annotations": []}]}
                        ],
                        "usage": {"input_tokens": 33, "output_tokens": 11, "total_tokens": 44}
                    }))
                    .into_response();
                }

                // Stateful Turn 2 fails with 429 so gateway expands previous_response_id and fails over to Anthropic!
                if body.get("previous_response_id").is_some()
                    || body.get("conversation").is_some()
                    || body.get("background").and_then(Value::as_bool) == Some(true)
                    || body["tools"]
                        .as_array()
                        .is_some_and(|a| a.iter().any(|t| t["type"] == "file_search"))
                {
                    return (
                        StatusCode::TOO_MANY_REQUESTS,
                        Json(json!({"error": {"message": "rate limited"}})),
                    )
                        .into_response();
                }

                // Turn 1 succeeds on OpenAI Responses SSE and gets recorded in SessionStore!
                let sse = concat!(
                    "event: response.created\ndata: {\"type\":\"response.created\",\"response\":{\"id\":\"resp_turn1\",\"object\":\"response\",\"status\":\"in_progress\",\"model\":\"gpt-5.5\",\"output\":[]}}\n\n",
                    "event: response.output_item.added\ndata: {\"type\":\"response.output_item.added\",\"output_index\":0,\"item\":{\"type\":\"message\",\"id\":\"msg_t1\",\"status\":\"in_progress\",\"role\":\"assistant\",\"content\":[]}}\n\n",
                    "event: response.output_text.delta\ndata: {\"type\":\"response.output_text.delta\",\"item_id\":\"msg_t1\",\"output_index\":0,\"content_index\":0,\"delta\":\"Secret 7788 stored.\"}\n\n",
                    "event: response.output_item.done\ndata: {\"type\":\"response.output_item.done\",\"output_index\":0,\"item\":{\"type\":\"message\",\"id\":\"msg_t1\",\"status\":\"completed\",\"role\":\"assistant\",\"content\":[{\"type\":\"output_text\",\"text\":\"Secret 7788 stored.\",\"annotations\":[]}]}}\n\n",
                    "event: response.completed\ndata: {\"type\":\"response.completed\",\"response\":{\"id\":\"resp_turn1\",\"object\":\"response\",\"status\":\"completed\",\"model\":\"gpt-5.5\",\"output\":[{\"type\":\"message\",\"id\":\"msg_t1\",\"status\":\"completed\",\"role\":\"assistant\",\"content\":[{\"type\":\"output_text\",\"text\":\"Secret 7788 stored.\",\"annotations\":[]}]}],\"usage\":{\"input_tokens\":14,\"output_tokens\":6,\"total_tokens\":20}}}\n\n",
                );
                (
                    [(axum::http::header::CONTENT_TYPE, "text/event-stream")],
                    sse,
                )
                    .into_response()
            }
        });
        axum::serve(oa_resp_listener, app).await.unwrap();
    });

    // Mock OpenAI Chat server: checks auto-injected stream_options.include_usage and image/PDF translation.
    let oa_chat_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let oa_chat_url = format!("http://{}", oa_chat_listener.local_addr().unwrap());
    let oa_chat_task = tokio::spawn(async move {
        let app = Router::new().fallback(|req: Request| async move {
            assert_eq!(req.uri().path(), "/v1/chat/completions");
            let body: Value =
                serde_json::from_slice(&to_bytes(req.into_body(), 4 << 20).await.unwrap()).unwrap();
            if body["model"] == "chat-no-usage" {
                // Omit usage intentionally to verify bytes/4 fallback + estimated=true marker!
                return Json(json!({
                    "id": "chat_est",
                    "object": "chat.completion",
                    "model": "chat-no-usage",
                    "choices": [{"index": 0, "message": {"role": "assistant", "content": "estimated reply"}, "finish_reason": "stop"}]
                }))
                .into_response();
            }
            // Pool streaming Chat request without client stream_options MUST have include_usage=true injected!
            if body["stream"] == true {
                assert_eq!(body["stream_options"]["include_usage"], true);
                let sse = concat!(
                    "data: {\"id\":\"chat_inc\",\"model\":\"gpt-chat\",\"choices\":[{\"index\":0,\"delta\":{\"role\":\"assistant\",\"reasoning_content\":\"hmm\",\"content\":\"ok\"},\"finish_reason\":\"stop\"}]}\n\n",
                    "data: {\"id\":\"chat_inc\",\"model\":\"gpt-chat\",\"choices\":[],\"usage\":{\"prompt_tokens\":21,\"completion_tokens\":9,\"total_tokens\":30}}\n\n",
                    "data: [DONE]\n\n",
                );
                return (
                    [(axum::http::header::CONTENT_TYPE, "text/event-stream")],
                    sse,
                )
                    .into_response();
            }
            // Anthropic image + PDF bridged to Chat JSON
            let parts = body["messages"][0]["content"].as_array().unwrap();
            assert!(parts.iter().any(|p| p["type"] == "image_url"));
            assert!(parts.iter().any(|p| p["type"] == "file"));
            Json(json!({
                "id": "chat_media",
                "object": "chat.completion",
                "model": "gpt-chat",
                "choices": [{"index": 0, "message": {"role": "assistant", "reasoning_content": "chat think", "content": "chat media ok"}, "finish_reason": "stop"}],
                "usage": {"prompt_tokens": 40, "completion_tokens": 12, "total_tokens": 52}
            }))
            .into_response()
        });
        axum::serve(oa_chat_listener, app).await.unwrap();
    });

    // Mock Anthropic backup: verifies expanded previous_response_id history, strict/json_schema system constraint,
    // web_search_20250305, input_image/input_file, and emits thinking + server_tool_use + text with real usage!
    let ant_seen_bodies = Arc::new(std::sync::Mutex::new(Vec::<Value>::new()));
    let ant_seen_c = Arc::clone(&ant_seen_bodies);
    let ant_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let ant_url = format!("http://{}", ant_listener.local_addr().unwrap());
    let ant_task = tokio::spawn(async move {
        let app = Router::new().fallback(move |req: Request| {
            let seen = Arc::clone(&ant_seen_c);
            async move {
                assert_eq!(req.uri().path(), "/v1/messages");
                let body: Value =
                    serde_json::from_slice(&to_bytes(req.into_body(), 4 << 20).await.unwrap())
                        .unwrap();
                seen.lock().unwrap().push(body.clone());
                if body["stream"] == true {
                    let sse = concat!(
                        "event: message_start\ndata: {\"type\":\"message_start\",\"message\":{\"id\":\"msg_ant_chain\",\"type\":\"message\",\"role\":\"assistant\",\"model\":\"claude-opus-4-6\",\"content\":[],\"stop_reason\":null,\"usage\":{\"input_tokens\":60,\"output_tokens\":1}}}\n\n",
                        "event: content_block_start\ndata: {\"type\":\"content_block_start\",\"index\":0,\"content_block\":{\"type\":\"thinking\",\"thinking\":\"\"}}\n\n",
                        "event: content_block_delta\ndata: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"thinking_delta\",\"thinking\":\"checking history\"}}\n\n",
                        "event: content_block_stop\ndata: {\"type\":\"content_block_stop\",\"index\":0}\n\n",
                        "event: content_block_start\ndata: {\"type\":\"content_block_start\",\"index\":1,\"content_block\":{\"type\":\"server_tool_use\",\"id\":\"srv_ws1\",\"name\":\"web_search\",\"input\":{\"query\":\"magpie\"}}}\n\n",
                        "event: content_block_stop\ndata: {\"type\":\"content_block_stop\",\"index\":1}\n\n",
                        "event: content_block_start\ndata: {\"type\":\"content_block_start\",\"index\":2,\"content_block\":{\"type\":\"web_search_tool_result\",\"tool_use_id\":\"srv_ws1\",\"content\":[]}}\n\n",
                        "event: content_block_stop\ndata: {\"type\":\"content_block_stop\",\"index\":2}\n\n",
                        "event: content_block_start\ndata: {\"type\":\"content_block_start\",\"index\":3,\"content_block\":{\"type\":\"text\",\"text\":\"\"}}\n\n",
                        "event: content_block_delta\ndata: {\"type\":\"content_block_delta\",\"index\":3,\"delta\":{\"type\":\"text_delta\",\"text\":\"{\\\"code\\\":7788}\"}}\n\n",
                        "event: content_block_stop\ndata: {\"type\":\"content_block_stop\",\"index\":3}\n\n",
                        "event: message_delta\ndata: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"end_turn\",\"stop_sequence\":null},\"usage\":{\"output_tokens\":17}}\n\n",
                        "event: message_stop\ndata: {\"type\":\"message_stop\"}\n\n",
                    );
                    return (
                        [(axum::http::header::CONTENT_TYPE, "text/event-stream")],
                        sse,
                    )
                        .into_response();
                }
                Json(json!({
                    "id": "msg_ant_json",
                    "type": "message",
                    "role": "assistant",
                    "model": "claude-opus-4-6",
                    "content": [
                        {"type": "thinking", "thinking": "brief plan"},
                        {"type": "text", "text": "{\"ok\":true}"}
                    ],
                    "stop_reason": "end_turn",
                    "stop_sequence": null,
                    "usage": {"input_tokens": 28, "output_tokens": 12}
                }))
                .into_response()
            }
        });
        axum::serve(ant_listener, app).await.unwrap();
    });

    for args in [
        vec![
            "provider",
            "add",
            "oa-resp",
            "--protocol",
            "openai-responses",
            "--base-url",
            &oa_resp_url,
            "--api-key",
            "sk-oa-r",
        ],
        vec![
            "provider",
            "add",
            "oa-chat",
            "--protocol",
            "openai",
            "--base-url",
            &oa_chat_url,
            "--api-key",
            "sk-oa-c",
        ],
        vec![
            "provider",
            "add",
            "ant",
            "--protocol",
            "anthropic",
            "--base-url",
            &ant_url,
            "--api-key",
            "sk-ant-b",
        ],
        vec![
            "group",
            "add",
            "codex-chain",
            "models=oa-resp/gpt-5.5,ant/claude-opus-4-6",
            "routing=failover",
        ],
    ] {
        run_ok(home.path(), &args, &[]);
    }

    let gw = RunningGateway::start(
        home.path(),
        &["--duplicate-window-ms", "0", "--persist-sessions"],
        &[],
    )
    .await;
    let client = http_client();

    // A) Codex 0.179.0 Turn 1 on OpenAI Responses (store: true) -> recorded in local SessionStore!
    let mut t1 = codex_first["body"].clone();
    t1["model"] = json!("group/codex-chain");
    t1["store"] = json!(true);
    t1["input"] = json!([{
        "type": "message",
        "role": "user",
        "content": [{"type": "input_text", "text": "Remember secret code 7788"}]
    }]);
    let r_t1 = client
        .post(gw.url("/v1/responses"))
        .header("authorization", "Bearer sk-client")
        .json(&t1)
        .send()
        .await
        .unwrap();
    assert_eq!(r_t1.status(), 200);
    assert_eq!(r_t1.headers()["x-magpie-provider"], "oa-resp");
    let t1_sse = r_t1.text().await.unwrap();
    assert!(t1_sse.contains("resp_turn1"), "{t1_sse}");

    // B) Codex 0.179.0 Turn 2 with previous_response_id="resp_turn1" + image + PDF + strict=true +
    //    text.format json_schema + web_search_preview -> OpenAI 429 -> seamless failover to Anthropic!
    let mut t2 = codex_first["body"].clone();
    t2["model"] = json!("group/codex-chain");
    t2["store"] = json!(true);
    t2["previous_response_id"] = json!("resp_turn1");
    t2["text"] = json!({
        "verbosity": "low",
        "format": {
            "type": "json_schema",
            "name": "secret_code",
            "strict": true,
            "schema": {"type": "object", "properties": {"code": {"type": "integer"}}, "required": ["code"]}
        }
    });
    t2["tools"] = json!([
        {"type": "web_search_preview"},
        {"type": "function", "name": "exec_command", "strict": true, "parameters": {"type": "object", "properties": {"cmd": {"type": "string"}}, "required": ["cmd"]}}
    ]);
    t2["input"] = json!([{
        "type": "message",
        "role": "user",
        "content": [
            {"type": "input_text", "text": "What was the secret code?"},
            {"type": "input_image", "image_url": "data:image/png;base64,iVBORw0KGgo="},
            {"type": "input_file", "filename": "note.pdf", "file_data": "data:application/pdf;base64,JVBERi0xLjQ="}
        ]
    }]);
    let r_t2 = client
        .post(gw.url("/v1/responses"))
        .header("authorization", "Bearer sk-client")
        .json(&t2)
        .send()
        .await
        .unwrap();
    assert_eq!(r_t2.status(), 200);
    assert_eq!(r_t2.headers()["x-magpie-provider"], "ant");
    let t2_sse = r_t2.text().await.unwrap();
    assert!(
        t2_sse.contains("response.reasoning_summary_text.delta"),
        "{t2_sse}"
    );
    assert!(
        t2_sse.contains("response.web_search_call.completed"),
        "{t2_sse}"
    );
    assert!(t2_sse.contains("7788"), "{t2_sse}");
    assert!(t2_sse.contains("event: response.completed"), "{t2_sse}");

    // Verify Anthropic received the expanded 3-message history + media + strict/schema + web_search_20250305!
    {
        let seen = ant_seen_bodies.lock().unwrap();
        let req = &seen[0];
        let msgs = req["messages"].as_array().unwrap();
        assert_eq!(
            msgs.len(),
            3,
            "must expand turn1 user + turn1 assistant + turn2 user: {req}"
        );
        assert_eq!(msgs[0]["content"][0]["text"], "Remember secret code 7788");
        assert_eq!(msgs[1]["content"][0]["text"], "Secret 7788 stored.");
        assert_eq!(msgs[2]["content"][1]["type"], "image");
        assert_eq!(msgs[2]["content"][2]["type"], "document");
        assert_eq!(req["tools"][0]["type"], "web_search_20250305");
        assert!(req["system"].as_str().unwrap().contains("secret_code"));
        assert!(
            req["system"]
                .as_str()
                .unwrap()
                .contains("Tool Schema Constraint")
        );
    }

    // C) Non-equivalent server tool (file_search) & background=true stay visibly skipped!
    for (req_body, expected_skip) in [
        (
            json!({"model": "group/codex-chain", "input": "hi", "background": true}),
            "ant:unsupported_stateful_responses",
        ),
        (
            json!({"model": "group/codex-chain", "input": "hi", "tools": [{"type": "file_search"}]}),
            "ant:unsupported_responses_tool",
        ),
    ] {
        let r = client
            .post(gw.url("/v1/responses"))
            .header("authorization", "Bearer sk-client")
            .json(&req_body)
            .send()
            .await
            .unwrap();
        assert_eq!(r.status(), 429);
        assert_eq!(r.headers()["x-magpie-skipped-targets"], expected_skip);
    }

    // D) Claude Code -> OpenAI Responses (image + PDF + web_search_20250305, SSE & JSON) with reverse reasoning -> thinking!
    let mut cc = claude_first["body"].clone();
    cc["model"] = json!("oa-resp/gpt-5.5-m2r");
    cc["tools"] = json!([{"type": "web_search_20250305", "name": "web_search"}]);
    cc["messages"] = json!([{
        "role": "user",
        "content": [
            {"type": "text", "text": "describe"},
            {"type": "image", "source": {"type": "base64", "media_type": "image/png", "data": "iVBORw0KGgo="}},
            {"type": "document", "title": "doc", "source": {"type": "base64", "media_type": "application/pdf", "data": "JVBERi0xLjQ="}}
        ]
    }]);
    let r_m2r = client
        .post(gw.url("/v1/messages?beta=true"))
        .header("x-api-key", "sk-cc")
        .json(&cc)
        .send()
        .await
        .unwrap();
    assert_eq!(r_m2r.status(), 200);
    let m2r_sse = r_m2r.text().await.unwrap();
    assert!(m2r_sse.contains("\"type\":\"thinking_delta\""), "{m2r_sse}");
    assert!(m2r_sse.contains("inspecting image"), "{m2r_sse}");
    assert!(m2r_sse.contains("saw png and pdf"), "{m2r_sse}");

    // E) Pool Chat SSE without stream_options -> gateway injects include_usage=true & records REAL usage (estimated=false)!
    let r_chat_sse = client
        .post(gw.url("/v1/chat/completions"))
        .json(&json!({
            "model": "oa-chat/gpt-chat",
            "stream": true,
            "messages": [{"role": "user", "content": "ping"}]
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(r_chat_sse.status(), 200);
    let _ = r_chat_sse.text().await.unwrap();

    // F) Chat JSON omitting usage -> falls back to bytes/4 and marks estimated=true!
    let r_est = client
        .post(gw.url("/v1/chat/completions"))
        .json(&json!({
            "model": "oa-chat/chat-no-usage",
            "messages": [{"role": "user", "content": "estimate me"}]
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(r_est.status(), 200);
    let _ = r_est.text().await.unwrap();

    // Verify persisted session store file exists and /api/status reports safe session counts.
    assert!(
        home.path()
            .join(".config/magpie-rust/responses-sessions.json")
            .is_file()
    );
    let status: Value = client
        .get(gw.url("/api/status"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(status["sessions"]["responses"].as_u64().unwrap() >= 2);
    assert_eq!(status["sessions"]["persisted"], true);

    // Verify quota ledger: real usage on ant (60 in, 17 out, estimated=false) and oa-resp (14+55=69 in, 6+19=25 out, estimated=false),
    // while oa-chat has 1 real (21/9) + 1 estimated (estimated=true, estimated_requests=1).
    let quota_json: Value =
        serde_json::from_str(&run_ok(home.path(), &["quota", "--json"], &[])).unwrap();
    assert_eq!(quota_json["by_provider"]["ant"]["input_tokens"], 60);
    assert_eq!(quota_json["by_provider"]["ant"]["output_tokens"], 17);
    assert_eq!(quota_json["by_provider"]["ant"]["estimated"], false);
    assert_eq!(quota_json["by_provider"]["oa-resp"]["input_tokens"], 69);
    assert_eq!(quota_json["by_provider"]["oa-resp"]["output_tokens"], 25);
    assert_eq!(quota_json["by_provider"]["oa-resp"]["estimated"], false);
    assert_eq!(quota_json["by_provider"]["oa-chat"]["estimated"], true);
    assert_eq!(
        quota_json["by_provider"]["oa-chat"]["estimated_requests"],
        1
    );
    assert!(
        quota_json["by_provider"]["oa-chat"]["input_tokens"]
            .as_u64()
            .unwrap()
            > 21
    );

    let quota_table = run_ok(home.path(), &["quota"], &[]);
    assert!(quota_table.contains("EST"), "{quota_table}");
    assert!(quota_table.contains("~"), "{quota_table}");

    oa_resp_task.abort();
    oa_chat_task.abort();
    ant_task.abort();
}

#[tokio::test]
async fn magpie_task_id_and_failover_on_5xx_new_and_legacy_aliases() {
    let home = tempfile::tempdir().unwrap();
    let seen_task_headers = Arc::new(std::sync::Mutex::new(Vec::<bool>::new()));
    let seen_c = Arc::clone(&seen_task_headers);

    let primary_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let primary_url = format!("http://{}", primary_listener.local_addr().unwrap());
    let primary_task = tokio::spawn(async move {
        let app = Router::new().fallback(move || async move {
            (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(json!({"error": {"message": "overloaded"}})),
            )
                .into_response()
        });
        axum::serve(primary_listener, app).await.unwrap();
    });

    let backup_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let backup_url = format!("http://{}", backup_listener.local_addr().unwrap());
    let backup_task = tokio::spawn(async move {
        let app = Router::new().fallback(move |headers: axum::http::HeaderMap| {
            let seen = Arc::clone(&seen_c);
            async move {
                let leaked = headers.contains_key("x-magpie-task-id");
                seen.lock().unwrap().push(leaked);
                Json(json!({
                    "id": "msg_ok",
                    "type": "message",
                    "role": "assistant",
                    "model": "m2",
                    "content": [{"type": "text", "text": "ok"}],
                    "stop_reason": "end_turn",
                    "stop_sequence": null,
                    "usage": {"input_tokens": 4, "output_tokens": 2}
                }))
                .into_response()
            }
        });
        axum::serve(backup_listener, app).await.unwrap();
    });

    run_ok(
        home.path(),
        &[
            "provider",
            "add",
            "p1",
            "--protocol",
            "anthropic",
            "--base-url",
            &primary_url,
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
            "--protocol",
            "anthropic",
            "--base-url",
            &backup_url,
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
            "g5xx",
            "models=p1/m1,p2/m2",
            "routing=failover",
        ],
        &[],
    );

    let client = http_client();
    let body = json!({
        "model": "group/g5xx",
        "max_tokens": 16,
        "messages": [{"role": "user", "content": "hi"}]
    });

    // MAGPIE_RUST_FAILOVER_ON_5XX enables 5xx failover, and X-Magpie-Task-Id enforces
    // per-task request budgets and is stripped before forwarding upstream.
    for (env_key, task_header) in [("MAGPIE_RUST_FAILOVER_ON_5XX", "x-magpie-task-id")] {
        let gw = RunningGateway::start(
            home.path(),
            &["--duplicate-window-ms", "0", "--max-task-requests", "1"],
            &[(env_key, "true")],
        )
        .await;
        let first = client
            .post(gw.url("/v1/messages"))
            .header(task_header, "task-alias-1")
            .json(&body)
            .send()
            .await
            .unwrap();
        assert_eq!(first.status(), 200, "env={env_key} header={task_header}");

        let second = client
            .post(gw.url("/v1/messages"))
            .header(task_header, "task-alias-1")
            .json(&body)
            .send()
            .await
            .unwrap();
        assert_eq!(second.status(), 400, "second request must hit task budget");
        let err: Value = second.json().await.unwrap();
        assert_eq!(err["error"]["code"], "task_requests_exceeded");
        assert!(
            err["error"]["message"]
                .as_str()
                .unwrap()
                .contains("X-Magpie-Task-Id")
        );
    }

    let leaked = seen_task_headers.lock().unwrap();
    assert_eq!(leaked.len(), 1);
    assert!(leaked.iter().all(|was_leaked| !was_leaked));

    primary_task.abort();
    backup_task.abort();
}

#[tokio::test]
async fn subscription_passthrough_forwards_auth_verbatim_never_logs_and_fails_over_on_429() {
    let home = tempfile::tempdir().unwrap();
    let secret_sub_token = "Bearer oauth-sub-secret-never-log-or-leak-9911";

    // Official same-protocol mock upstream (returns 200 normally, 429 when x-force-429 is sent).
    let seen_sub_auth = Arc::new(std::sync::Mutex::new(Vec::<Option<String>>::new()));
    let seen_sub_models = Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
    let seen_sub_auth_c = Arc::clone(&seen_sub_auth);
    let seen_sub_models_c = Arc::clone(&seen_sub_models);
    let sub_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let sub_url = format!("http://{}", sub_listener.local_addr().unwrap());
    let sub_task = tokio::spawn(async move {
        let app = Router::new().fallback(move |headers: axum::http::HeaderMap, body: axum::body::Bytes| {
            let auth_log = Arc::clone(&seen_sub_auth_c);
            let model_log = Arc::clone(&seen_sub_models_c);
            async move {
                assert_eq!(headers.get("cookie").unwrap(), "session=local");
                auth_log.lock().unwrap().push(
                    headers
                        .get(axum::http::header::AUTHORIZATION)
                        .and_then(|v| v.to_str().ok())
                        .map(str::to_owned),
                );
                if let Ok(v) = serde_json::from_slice::<Value>(&body)
                    && let Some(m) = v["model"].as_str()
                {
                    model_log.lock().unwrap().push(m.to_owned());
                }
                if headers.get("x-force-429").is_some() {
                    return (
                        StatusCode::TOO_MANY_REQUESTS,
                        Json(json!({"type": "error", "error": {"type": "rate_limit_error", "message": "429"}})),
                    )
                        .into_response();
                }
                Json(json!({
                    "id": "msg_sub",
                    "type": "message",
                    "role": "assistant",
                    "model": "claude-sonnet-4-5",
                    "content": [{"type": "text", "text": "from-sub"}],
                    "stop_reason": "end_turn",
                    "stop_sequence": null,
                    "usage": {"input_tokens": 11, "output_tokens": 7}
                }))
                .into_response()
            }
        });
        axum::serve(sub_listener, app).await.unwrap();
    });

    // API-key fallback provider (OpenAI-compatible, like DeepSeek / OpenRouter).
    let seen_backup_auth = Arc::new(std::sync::Mutex::new(
        Vec::<(Option<String>, Option<String>)>::new(),
    ));
    let seen_backup_auth_c = Arc::clone(&seen_backup_auth);
    let backup_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let backup_url = format!("http://{}", backup_listener.local_addr().unwrap());
    let backup_task = tokio::spawn(async move {
        let app = Router::new().fallback(move |headers: axum::http::HeaderMap| {
            let log = Arc::clone(&seen_backup_auth_c);
            async move {
                log.lock().unwrap().push((
                    headers
                        .get(axum::http::header::AUTHORIZATION)
                        .and_then(|v| v.to_str().ok())
                        .map(str::to_owned),
                    headers
                        .get("x-api-key")
                        .and_then(|v| v.to_str().ok())
                        .map(str::to_owned),
                ));
                Json(json!({
                    "id": "chatcmpl_fb",
                    "object": "chat.completion",
                    "model": "deepseek-chat",
                    "choices": [{"index": 0, "message": {"role": "assistant", "content": "from-api-key-backup"}, "finish_reason": "stop"}],
                    "usage": {"prompt_tokens": 10, "completion_tokens": 5}
                }))
                .into_response()
            }
        });
        axum::serve(backup_listener, app).await.unwrap();
    });

    // 1. Add passthrough provider (rejects combining --auth passthrough with --api-key).
    let bad = std::process::Command::new(env!("CARGO_BIN_EXE_magpie-rust"))
        .arg("--home")
        .arg(home.path())
        .args([
            "provider",
            "add",
            "bad-pass",
            "--protocol",
            "anthropic",
            "--base-url",
            &sub_url,
            "--auth",
            "passthrough",
            "--api-key",
            "sk-nope",
        ])
        .output()
        .unwrap();
    assert!(!bad.status.success());

    run_ok(
        home.path(),
        &[
            "provider",
            "add",
            "claude-sub",
            "--protocol",
            "anthropic",
            "--base-url",
            &sub_url,
            "--auth",
            "passthrough",
        ],
        &[],
    );
    run_ok(
        home.path(),
        &[
            "provider",
            "add",
            "deepseek-fb",
            "--protocol",
            "openai",
            "--base-url",
            &backup_url,
            "--api-key",
            "sk-backup-only-key",
        ],
        &[],
    );
    // Also verify free-route presets (ollama, gemini, openrouter) work cleanly.
    run_ok(home.path(), &["provider", "add", "ollama"], &[]);
    run_ok(
        home.path(),
        &[
            "provider",
            "add",
            "gemini",
            "--api-key-env",
            "GEMINI_API_KEY",
        ],
        &[],
    );
    run_ok(
        home.path(),
        &[
            "provider",
            "add",
            "openrouter",
            "--api-key-env",
            "OPENROUTER_API_KEY",
        ],
        &[],
    );

    // Build failover group: subscription passthrough first, API-key backup on 429.
    run_ok(
        home.path(),
        &[
            "group",
            "add",
            "sub-seatbelt",
            "models=claude-sub/*,deepseek-fb/deepseek-chat",
            "routing=failover",
        ],
        &[],
    );
    // Bind claude with `passthrough` shortcut (verifying lossless wiring without ANTHROPIC_MODEL override)
    // then re-bind to group/sub-seatbelt via --no-wire so Claude sends its own model name.
    run_ok(home.path(), &["claude", "passthrough"], &[]);
    let claude_cfg = std::fs::read_to_string(home.path().join(".claude/settings.json")).unwrap();
    assert!(claude_cfg.contains("ANTHROPIC_BASE_URL"), "{claude_cfg}");
    assert!(
        !claude_cfg.contains("ANTHROPIC_MODEL"),
        "passthrough wiring must not force ANTHROPIC_MODEL: {claude_cfg}"
    );
    run_ok(
        home.path(),
        &["claude", "group/sub-seatbelt", "--no-wire"],
        &[],
    );

    // Start gateway and collect stderr to assert zero credential leaks in logs.
    let mut gw = RunningGateway::start(home.path(), &["--duplicate-window-ms", "0"], &[]).await;
    let client = http_client();
    let req_body = json!({
        "model": "claude-sonnet-4-5",
        "max_tokens": 32,
        "messages": [{"role": "user", "content": "hello"}]
    });

    // 2. Normal request: client Authorization reaches passthrough upstream verbatim, original model preserved.
    let r1 = client
        .post(gw.url("/v1/messages"))
        .header("cookie", "session=local")
        .header("authorization", secret_sub_token)
        .header("x-magpie-task-id", "sub-task-1")
        .json(&req_body)
        .send()
        .await
        .unwrap();
    assert_eq!(r1.status(), 200);
    assert_eq!(r1.headers()["x-magpie-provider"], "claude-sub");
    let j1: Value = r1.json().await.unwrap();
    assert_eq!(j1["content"][0]["text"], "from-sub");

    // 3. 429 on subscription upstream: automatically fails over to API-key backup without leaking client auth!
    let r2 = client
        .post(gw.url("/v1/messages"))
        .header("cookie", "session=local")
        .header("authorization", secret_sub_token)
        .header("x-force-429", "1")
        .header("x-magpie-task-id", "sub-task-1")
        .json(&req_body)
        .send()
        .await
        .unwrap();
    assert_eq!(r2.status(), 200);
    assert_eq!(r2.headers()["x-magpie-provider"], "deepseek-fb");
    let j2: Value = r2.json().await.unwrap();
    assert_eq!(j2["content"][0]["text"], "from-api-key-backup");

    // 4. Cross-protocol passthrough must fail closed (never forward OpenAI client auth to Anthropic passthrough).
    let r_cross = client
        .post(gw.url("/v1/chat/completions"))
        .header("authorization", secret_sub_token)
        .json(&json!({
            "model": "claude-sub/claude-sonnet-4-5",
            "messages": [{"role": "user", "content": "cross"}]
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(r_cross.status(), 401);

    // Verify passthrough upstream received exact client Authorization and preserved model name.
    assert_eq!(
        *seen_sub_auth.lock().unwrap(),
        vec![
            Some(secret_sub_token.to_owned()),
            Some(secret_sub_token.to_owned())
        ]
    );
    assert_eq!(
        *seen_sub_models.lock().unwrap(),
        vec!["claude-sonnet-4-5", "claude-sonnet-4-5"]
    );

    // Verify API-key backup received ONLY its own API key and NEVER the client's subscription token.
    assert_eq!(
        *seen_backup_auth.lock().unwrap(),
        vec![(Some("Bearer sk-backup-only-key".to_owned()), None)]
    );

    // Verify client Authorization NEVER landed on disk (magpie.json, usage.jsonl) or in /api/status or stderr logs!
    let magpie_json =
        std::fs::read_to_string(home.path().join(".config/magpie-rust/magpie.json")).unwrap();
    assert!(!magpie_json.contains(secret_sub_token));
    assert!(!magpie_json.contains("oauth-sub-secret"));
    let status_text = client
        .get(gw.url("/api/status"))
        .send()
        .await
        .unwrap()
        .text()
        .await
        .unwrap();
    assert!(!status_text.contains(secret_sub_token));
    assert!(!status_text.contains("oauth-sub-secret"));
    for _ in 0..8 {
        if let Ok(Ok(Some(line))) =
            tokio::time::timeout(Duration::from_millis(50), gw._events.next_line()).await
        {
            assert!(!line.contains(secret_sub_token), "leaked in log: {line}");
            assert!(!line.contains("oauth-sub-secret"), "leaked in log: {line}");
        } else {
            break;
        }
    }

    sub_task.abort();
    backup_task.abort();
}

#[tokio::test]
async fn v080_models_discovery_claude_context_opencode_codex_namespace_and_gemini_bridge() {
    let home = tempfile::tempdir().unwrap();
    let seen_bodies: Arc<std::sync::Mutex<Vec<Value>>> =
        Arc::new(std::sync::Mutex::new(Vec::new()));
    let seen_c = Arc::clone(&seen_bodies);

    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let upstream_url = format!("http://{}", listener.local_addr().unwrap());
    let server = tokio::spawn(async move {
        let app = Router::new().fallback(move |request: axum::extract::Request| {
            let seen = Arc::clone(&seen_c);
            async move {
                let bytes = axum::body::to_bytes(request.into_body(), 1 << 20)
                    .await
                    .unwrap();
                let body: Value = serde_json::from_slice(&bytes).unwrap();
                let stream = body["stream"].as_bool().unwrap_or(false);
                seen.lock().unwrap().push(body);
                if stream {
                    let sse = concat!(
                        "event: message_start\ndata: {\"type\":\"message_start\",\"message\":{\"id\":\"msg_1\",\"type\":\"message\",\"role\":\"assistant\",\"model\":\"claude-opus-5-5\",\"content\":[],\"stop_reason\":null,\"stop_sequence\":null,\"usage\":{\"input_tokens\":10,\"output_tokens\":1}}}\n\n",
                        "event: content_block_start\ndata: {\"type\":\"content_block_start\",\"index\":0,\"content_block\":{\"type\":\"text\",\"text\":\"\"}}\n\n",
                        "event: content_block_delta\ndata: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"text_delta\",\"text\":\"pong\"}}\n\n",
                        "event: content_block_stop\ndata: {\"type\":\"content_block_stop\",\"index\":0}\n\n",
                        "event: message_delta\ndata: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"end_turn\",\"stop_sequence\":null},\"usage\":{\"output_tokens\":1}}\n\n",
                        "event: message_stop\ndata: {\"type\":\"message_stop\"}\n\n"
                    );
                    (
                        [(axum::http::header::CONTENT_TYPE, "text/event-stream")],
                        sse,
                    )
                        .into_response()
                } else {
                    Json(json!({
                        "id": "msg_1",
                        "type": "message",
                        "role": "assistant",
                        "model": "claude-opus-5-5",
                        "content": [{"type": "text", "text": "pong"}],
                        "stop_reason": "end_turn",
                        "stop_sequence": null,
                        "usage": {"input_tokens": 10, "output_tokens": 1}
                    }))
                    .into_response()
                }
            }
        });
        axum::serve(listener, app).await.unwrap();
    });

    run_ok(
        home.path(),
        &[
            "provider",
            "add",
            "lumina",
            "--protocol",
            "anthropic",
            "--base-url",
            &upstream_url,
            "--api-key",
            "sk-ant-mock",
            "--models",
            "claude-opus-5-5",
        ],
        &[],
    );
    run_ok(
        home.path(),
        &[
            "group",
            "add",
            "opus",
            "models=lumina/claude-opus-5-5",
            "routing=failover",
        ],
        &[],
    );

    // Claude Code binding writes gateway model discovery, context window, and modelPicker behavesAs,
    // and disconnect restores original settings.json byte-for-byte.
    let claude_path = home.path().join(".claude/settings.json");
    fs::create_dir_all(claude_path.parent().unwrap()).unwrap();
    let orig_claude = "{\n  \"theme\": \"dark\"\n}\n";
    fs::write(&claude_path, orig_claude).unwrap();
    run_ok(home.path(), &["claude", "group/opus"], &[]);
    let wired: Value = serde_json::from_str(&fs::read_to_string(&claude_path).unwrap()).unwrap();
    assert_eq!(wired["env"]["ANTHROPIC_MODEL"], "group/opus");
    assert_eq!(
        wired["env"]["CLAUDE_CODE_ENABLE_GATEWAY_MODEL_DISCOVERY"],
        "1"
    );
    assert_eq!(wired["env"]["CLAUDE_CODE_MAX_CONTEXT_TOKENS"], "200000");
    assert_eq!(wired["modelPicker"]["options"][0]["model"], "group/opus");
    assert_eq!(
        wired["modelPicker"]["options"][0]["behavesAs"],
        "claude-opus-5-5"
    );
    run_ok(home.path(), &["disconnect", "claude"], &[]);
    assert_eq!(fs::read_to_string(&claude_path).unwrap(), orig_claude);

    let gw = RunningGateway::start(home.path(), &["--duplicate-window-ms", "0"], &[]).await;
    let client = http_client();

    // 1. GET /v1/models in Anthropic format and OpenAI format lists provider/model and group/name.
    let ant_models: Value = client
        .get(gw.url("/v1/models?limit=1000"))
        .header("anthropic-version", "2023-06-01")
        .header("x-api-key", "local")
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(ant_models["has_more"], false);
    let ant_ids: Vec<&str> = ant_models["data"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|m| m["id"].as_str())
        .collect();
    assert!(ant_ids.contains(&"lumina/claude-opus-5-5"), "{ant_models}");
    assert!(ant_ids.contains(&"group/opus"), "{ant_models}");
    assert_eq!(ant_models["data"][0]["type"], "model");

    let oa_models: Value = client
        .get(gw.url("/v1/models"))
        .bearer_auth("local")
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(oa_models["object"], "list");
    let oa_ids: Vec<&str> = oa_models["data"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|m| m["id"].as_str())
        .collect();
    assert!(oa_ids.contains(&"lumina/claude-opus-5-5"), "{oa_models}");
    assert!(oa_ids.contains(&"group/opus"), "{oa_models}");

    // 2. OpenCode Chat Completions with cache_control translates cleanly to Anthropic.
    let oc_resp = client
        .post(gw.url("/v1/chat/completions"))
        .json(&json!({
            "model": "magpie-rust/lumina/claude-opus-5-5",
            "max_tokens": 32,
            "messages": [
                {"role": "system", "content": "Be brief.", "cache_control": {"type": "ephemeral"}},
                {"role": "user", "content": "Reply with pong", "cache_control": {"type": "ephemeral"}}
            ]
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(oc_resp.status(), 200);
    let oc_json: Value = oc_resp.json().await.unwrap();
    assert_eq!(oc_json["choices"][0]["message"]["content"], "pong");

    // 3. Codex Responses with `type: "namespace"` tools flattens child function tools.
    let cx_resp = client
        .post(gw.url("/v1/responses"))
        .json(&json!({
            "model": "lumina/claude-opus-5-5",
            "stream": false,
            "input": [{"type": "message", "id": "msg_1", "role": "user", "content": [{"type": "input_text", "text": "Reply with pong"}]}],
            "tools": [
                {
                    "type": "namespace",
                    "name": "message_user",
                    "description": "Ask user",
                    "tools": [{
                        "type": "function",
                        "name": "ask",
                        "description": "Ask question",
                        "strict": false,
                        "parameters": {"type": "object", "properties": {"q": {"type": "string"}}}
                    }]
                }
            ]
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(cx_resp.status(), 200);
    let cx_json: Value = cx_resp.json().await.unwrap();
    assert_eq!(cx_json["output"][0]["content"][0]["text"], "pong");

    // 4. Gemini GenerateContent (non-streaming JSON and streaming SSE) translates to Anthropic.
    let gm_json_resp = client
        .post(gw.url("/v1beta/models/lumina/claude-opus-5-5:generateContent"))
        .json(&json!({
            "systemInstruction": {"parts": [{"text": "Be concise."}]},
            "contents": [{"role": "user", "parts": [{"text": "Reply with pong"}]}],
            "generationConfig": {"maxOutputTokens": 32}
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(gm_json_resp.status(), 200);
    let gm_json: Value = gm_json_resp.json().await.unwrap();
    assert_eq!(
        gm_json["candidates"][0]["content"]["parts"][0]["text"],
        "pong"
    );
    assert_eq!(gm_json["candidates"][0]["finishReason"], "STOP");

    let gm_sse_resp = client
        .post(gw.url("/v1beta/models/lumina/claude-opus-5-5:streamGenerateContent?alt=sse"))
        .json(&json!({
            "contents": [{"role": "user", "parts": [{"text": "Reply with pong"}]}],
            "tools": [{"functionDeclarations": [{"name": "ping", "description": "Ping", "parameters": {"type": "OBJECT", "properties": {"x": {"type": "STRING"}}}}]}]
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(gm_sse_resp.status(), 200);
    let gm_sse_text = gm_sse_resp.text().await.unwrap();
    assert!(gm_sse_text.contains("\"text\":\"pong\""), "{gm_sse_text}");
    assert!(
        gm_sse_text.contains("\"finishReason\":\"STOP\""),
        "{gm_sse_text}"
    );

    server.abort();
}

#[tokio::test]
async fn truncated_anthropic_sse_eof_aborts_client_stream_without_replay_and_marks_quota_failed() {
    use axum::routing::post;
    use futures_util::StreamExt;
    use std::sync::atomic::{AtomicUsize, Ordering};

    let home = tempfile::TempDir::new().unwrap();
    let primary_hits = Arc::new(AtomicUsize::new(0));
    let backup_hits = Arc::new(AtomicUsize::new(0));

    let p_hits = Arc::clone(&primary_hits);
    let primary_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let primary_url = format!("http://{}", primary_listener.local_addr().unwrap());
    let primary_srv = tokio::spawn(async move {
        let app = Router::new().route(
            "/v1/messages",
            post(move || {
                let p_hits = Arc::clone(&p_hits);
                async move {
                    p_hits.fetch_add(1, Ordering::SeqCst);
                    // Clean HTTP 200 SSE EOF after 2 events without `message_stop`.
                    let partial_sse = concat!(
                        "event: message_start\ndata: {\"type\":\"message_start\",\"message\":{\"id\":\"msg_trunc\",\"type\":\"message\",\"role\":\"assistant\",\"model\":\"claude-opus-5-5\",\"content\":[],\"usage\":{\"input_tokens\":12,\"output_tokens\":1}}}\n\n",
                        "event: content_block_delta\ndata: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"text_delta\",\"text\":\"partial\"}}\n\n"
                    );
                    (
                        [(axum::http::header::CONTENT_TYPE, "text/event-stream")],
                        partial_sse,
                    )
                        .into_response()
                }
            }),
        );
        axum::serve(primary_listener, app).await.unwrap();
    });

    let b_hits = Arc::clone(&backup_hits);
    let backup_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let backup_url = format!("http://{}", backup_listener.local_addr().unwrap());
    let backup_srv = tokio::spawn(async move {
        let app = Router::new().route(
            "/v1/messages",
            post(move || {
                let b_hits = Arc::clone(&b_hits);
                async move {
                    b_hits.fetch_add(1, Ordering::SeqCst);
                    Json(json!({
                        "id": "msg_backup",
                        "type": "message",
                        "role": "assistant",
                        "content": [{"type": "text", "text": "backup"}]
                    }))
                    .into_response()
                }
            }),
        );
        axum::serve(backup_listener, app).await.unwrap();
    });

    run_ok(
        home.path(),
        &[
            "provider",
            "add",
            "ant1",
            "--protocol",
            "anthropic",
            "--base-url",
            &primary_url,
            "--api-key",
            "sk-ant-1",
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
            "ant2",
            "--protocol",
            "anthropic",
            "--base-url",
            &backup_url,
            "--api-key",
            "sk-ant-2",
            "--models",
            "claude-opus-5-5",
        ],
        &[],
    );
    run_ok(
        home.path(),
        &[
            "group",
            "add",
            "ant-pool",
            "--models",
            "ant1/claude-opus-5-5,ant2/claude-opus-5-5",
            "--strategy",
            "failover",
        ],
        &[],
    );

    let gw = RunningGateway::start(home.path(), &["--duplicate-window-ms", "0"], &[]).await;
    let client = http_client();

    let resp = client
        .post(gw.url("/v1/messages"))
        .header("anthropic-version", "2023-06-01")
        .header("x-api-key", "local")
        .json(&json!({
            "model": "group/ant-pool",
            "max_tokens": 16,
            "stream": true,
            "messages": [{"role": "user", "content": "hi"}]
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let mut stream = resp.bytes_stream();
    let mut saw_err = false;
    let mut received = Vec::new();
    while let Some(item) = stream.next().await {
        match item {
            Ok(bytes) => received.extend_from_slice(&bytes),
            Err(_) => {
                saw_err = true;
                break;
            }
        }
    }
    assert!(
        saw_err,
        "client must observe stream error on truncated Anthropic SSE, got clean EOF: {}",
        String::from_utf8_lossy(&received)
    );
    assert_eq!(primary_hits.load(Ordering::SeqCst), 1);
    assert_eq!(
        backup_hits.load(Ordering::SeqCst),
        0,
        "must not replay mid-stream truncation to backup upstream"
    );

    // Gateway stays healthy and quota records the truncated stream as an error, not success.
    let hz = client.get(gw.url("/healthz")).send().await.unwrap();
    assert_eq!(hz.status(), 200);

    tokio::time::sleep(Duration::from_millis(150)).await;
    let quota_out = run_ok(home.path(), &["quota", "--json"], &[]);
    let quota: Value = serde_json::from_str(&quota_out).unwrap();
    assert_eq!(quota["totals"]["requests"], 1, "{quota}");
    assert_eq!(quota["totals"]["errors"], 1, "{quota}");
    assert_eq!(quota["totals"]["success"], 0, "{quota}");

    primary_srv.abort();
    backup_srv.abort();
}

#[tokio::test]
async fn slow_upstream_header_timeout_returns_readable_504_without_replay() {
    use axum::routing::post;
    use std::sync::atomic::{AtomicUsize, Ordering};

    let home = tempfile::TempDir::new().unwrap();
    let slow_hits = Arc::new(AtomicUsize::new(0));
    let backup_hits = Arc::new(AtomicUsize::new(0));

    let s_hits = Arc::clone(&slow_hits);
    let slow_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let slow_url = format!("http://{}", slow_listener.local_addr().unwrap());
    let slow_srv = tokio::spawn(async move {
        let app = Router::new().route(
            "/v1/messages",
            post(move || {
                let s_hits = Arc::clone(&s_hits);
                async move {
                    s_hits.fetch_add(1, Ordering::SeqCst);
                    tokio::time::sleep(Duration::from_secs(3)).await;
                    Json(json!({"id": "too_late"})).into_response()
                }
            }),
        );
        axum::serve(slow_listener, app).await.unwrap();
    });

    let b_hits = Arc::clone(&backup_hits);
    let backup_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let backup_url = format!("http://{}", backup_listener.local_addr().unwrap());
    let backup_srv = tokio::spawn(async move {
        let app = Router::new().route(
            "/v1/messages",
            post(move || {
                let b_hits = Arc::clone(&b_hits);
                async move {
                    b_hits.fetch_add(1, Ordering::SeqCst);
                    Json(json!({"id": "backup_should_not_run"})).into_response()
                }
            }),
        );
        axum::serve(backup_listener, app).await.unwrap();
    });

    run_ok(
        home.path(),
        &[
            "provider",
            "add",
            "slow1",
            "--protocol",
            "anthropic",
            "--base-url",
            &slow_url,
            "--api-key",
            "sk-slow",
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
            "bak2",
            "--protocol",
            "anthropic",
            "--base-url",
            &backup_url,
            "--api-key",
            "sk-bak",
            "--models",
            "claude-opus-5-5",
        ],
        &[],
    );
    run_ok(
        home.path(),
        &[
            "group",
            "add",
            "slow-pool",
            "--models",
            "slow1/claude-opus-5-5,bak2/claude-opus-5-5",
            "--strategy",
            "failover",
        ],
        &[],
    );

    let gw = RunningGateway::start(
        home.path(),
        &["--duplicate-window-ms", "0", "--upstream-timeout-secs", "1"],
        &[],
    )
    .await;
    let client = http_client();

    let resp = client
        .post(gw.url("/v1/messages"))
        .header("anthropic-version", "2023-06-01")
        .header("x-api-key", "local")
        .json(&json!({
            "model": "group/slow-pool",
            "max_tokens": 16,
            "messages": [{"role": "user", "content": "slow"}]
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 504);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["type"], "api_error", "{body}");
    assert_eq!(body["error"]["code"], "header_timeout", "{body}");
    let msg = body["error"]["message"].as_str().unwrap_or("");
    assert!(msg.contains("1s") && msg.contains("504"), "{msg}");
    assert!(msg.contains("not replayed"), "{msg}");

    assert_eq!(slow_hits.load(Ordering::SeqCst), 1);
    assert_eq!(
        backup_hits.load(Ordering::SeqCst),
        0,
        "header timeout must not replay POST without --failover-on-5xx"
    );

    slow_srv.abort();
    backup_srv.abort();
}

#[tokio::test]
async fn quota_reset_while_gateway_running_clears_memory_and_survives_concurrent_traffic() {
    use axum::routing::post;

    // Include Chinese characters and spaces in HOME to cover non-ASCII lock/epoch paths.
    let base_tmp = tempfile::Builder::new()
        .prefix("测试 quota 重置 ")
        .tempdir()
        .unwrap();
    let home = base_tmp.path();

    let upstream_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let upstream_url = format!("http://{}", upstream_listener.local_addr().unwrap());
    let upstream_srv = tokio::spawn(async move {
        let app = Router::new().route(
            "/v1/messages",
            post(|Json(body): Json<Value>| async move {
                let model = body["model"].as_str().unwrap_or("m");
                if model == "fail-model" {
                    return (
                        axum::http::StatusCode::BAD_REQUEST,
                        Json(json!({"type": "error", "error": {"type": "invalid_request_error", "message": "boom"}})),
                    )
                        .into_response();
                }
                Json(json!({
                    "id": "msg_ok",
                    "type": "message",
                    "role": "assistant",
                    "model": model,
                    "content": [{"type": "text", "text": "ok"}],
                    "stop_reason": "end_turn",
                    "usage": {"input_tokens": 10, "output_tokens": 5}
                }))
                .into_response()
            }),
        );
        axum::serve(upstream_listener, app).await.unwrap();
    });

    run_ok(
        home,
        &[
            "provider",
            "add",
            "m1",
            "--protocol",
            "anthropic",
            "--base-url",
            &upstream_url,
            "--api-key",
            "sk-m1",
            "--models",
            "fail-model,ok-model,phase1,phase2",
        ],
        &[],
    );

    let gw = RunningGateway::start(home, &["--duplicate-window-ms", "0"], &[]).await;
    let client = http_client();

    // Part 1: exact reproduction — 2 failing requests -> quota --reset -> 1 succeeding request.
    for _ in 0..2 {
        let resp = client
            .post(gw.url("/v1/messages"))
            .header("anthropic-version", "2023-06-01")
            .header("x-api-key", "local")
            .json(&json!({"model": "m1/fail-model", "max_tokens": 8, "messages": [{"role": "user", "content": "err"}]}))
            .send()
            .await
            .unwrap();
        assert_eq!(resp.status(), 400);
    }
    tokio::time::sleep(Duration::from_millis(100)).await;
    let q_before: Value = serde_json::from_str(&run_ok(home, &["quota", "--json"], &[])).unwrap();
    assert_eq!(q_before["totals"]["requests"], 2, "{q_before}");
    assert_eq!(q_before["totals"]["errors"], 2, "{q_before}");

    let reset_out = run_ok(home, &["quota", "--reset"], &[]);
    assert!(
        reset_out.contains("Cleared local usage ledger."),
        "{reset_out}"
    );

    // Immediately after reset (before any new request), both quota --json and /api/status are empty.
    let q_empty: Value = serde_json::from_str(&run_ok(home, &["quota", "--json"], &[])).unwrap();
    assert_eq!(q_empty["totals"]["requests"], 0, "{q_empty}");
    let status_empty: Value = client
        .get(gw.url("/api/status"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(
        status_empty["usage_ledger"]["totals"]["requests"], 0,
        "{status_empty}"
    );

    // Send 1 new request: ledger must have ONLY this 1 request (no resurrection of old 2 errors).
    let resp_after = client
        .post(gw.url("/v1/messages"))
        .header("anthropic-version", "2023-06-01")
        .header("x-api-key", "local")
        .json(&json!({"model": "m1/ok-model", "max_tokens": 8, "messages": [{"role": "user", "content": "ok"}]}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp_after.status(), 200);
    tokio::time::sleep(Duration::from_millis(100)).await;

    let q_after: Value = serde_json::from_str(&run_ok(home, &["quota", "--json"], &[])).unwrap();
    assert_eq!(q_after["totals"]["requests"], 1, "{q_after}");
    assert_eq!(q_after["totals"]["success"], 1, "{q_after}");
    assert_eq!(q_after["totals"]["errors"], 0, "{q_after}");
    assert_eq!(q_after["totals"]["input_tokens"], 10, "{q_after}");
    assert_eq!(q_after["totals"]["output_tokens"], 5, "{q_after}");
    let jsonl_path = q_after["jsonl_path"].as_str().unwrap();
    assert_eq!(
        fs::read_to_string(jsonl_path).unwrap().lines().count(),
        1,
        "usage.jsonl must contain only the single post-reset event"
    );

    // Part 2: concurrent requests interleaved with quota --reset, followed by post-reset requests.
    let mut handles = Vec::new();
    for i in 0..40 {
        let c = client.clone();
        let url = gw.url("/v1/messages");
        handles.push(tokio::spawn(async move {
            let r = c
                .post(url)
                .header("anthropic-version", "2023-06-01")
                .header("x-api-key", "local")
                .json(&json!({"model": "m1/phase1", "max_tokens": 8, "messages": [{"role": "user", "content": format!("c-{i}")}]}))
                .send()
                .await
                .unwrap();
            assert_eq!(r.status(), 200);
            let _ = r.bytes().await.unwrap();
        }));
    }
    let home_reset = home.to_path_buf();
    let reset_task = tokio::task::spawn_blocking(move || {
        for _ in 0..3 {
            run_ok(&home_reset, &["quota", "--reset"], &[]);
            std::thread::sleep(Duration::from_millis(10));
        }
    });
    for h in handles {
        h.await.unwrap();
    }
    reset_task.await.unwrap();

    // Send 10 cleanly-separated post-reset requests (`phase2`); none may be lost or double-counted.
    let mut post_handles = Vec::new();
    for i in 0..10 {
        let c = client.clone();
        let url = gw.url("/v1/messages");
        post_handles.push(tokio::spawn(async move {
            let r = c
                .post(url)
                .header("anthropic-version", "2023-06-01")
                .header("x-api-key", "local")
                .json(&json!({"model": "m1/phase2", "max_tokens": 8, "messages": [{"role": "user", "content": format!("p2-{i}")}]}))
                .send()
                .await
                .unwrap();
            assert_eq!(r.status(), 200);
            let _ = r.bytes().await.unwrap();
        }));
    }
    for h in post_handles {
        h.await.unwrap();
    }
    tokio::time::sleep(Duration::from_millis(150)).await;

    let q_conc: Value = serde_json::from_str(&run_ok(home, &["quota", "--json"], &[])).unwrap();
    let status_conc: Value = client
        .get(gw.url("/api/status"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let total_reqs = q_conc["totals"]["requests"].as_u64().unwrap();
    let p1_reqs = q_conc["by_target"]["m1/phase1"]["requests"]
        .as_u64()
        .unwrap_or(0);
    let p2_reqs = q_conc["by_target"]["m1/phase2"]["requests"]
        .as_u64()
        .unwrap_or(0);
    let jsonl_lines = fs::read_to_string(jsonl_path).unwrap().lines().count() as u64;

    assert_eq!(
        p2_reqs, 10,
        "all 10 post-reset requests must be counted exactly once: {q_conc}"
    );
    assert!(
        p1_reqs <= 40,
        "phase1 count cannot exceed sent requests: {q_conc}"
    );
    assert_eq!(
        total_reqs,
        p1_reqs + p2_reqs,
        "totals must match phase1 + phase2: {q_conc}"
    );
    assert_eq!(
        total_reqs, jsonl_lines,
        "usage-state.json must match usage.jsonl line count"
    );
    assert_eq!(
        status_conc["usage_ledger"]["totals"]["requests"].as_u64(),
        Some(total_reqs),
        "/api/status must match quota --json"
    );
    assert_eq!(q_conc["totals"]["input_tokens"], total_reqs * 10);
    assert_eq!(q_conc["totals"]["output_tokens"], total_reqs * 5);

    upstream_srv.abort();
}

#[cfg(unix)]
#[tokio::test]
async fn read_only_config_dir_forwards_logs_readable_error_and_recovers_after_chmod() {
    use std::os::unix::fs::PermissionsExt;

    let tmp = tempfile::Builder::new()
        .prefix("magpie-ro-")
        .tempdir()
        .unwrap();
    let home = tmp.path();
    let cfg_dir = home.join(".config").join("magpie-rust");

    let upstream_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let upstream_addr = upstream_listener.local_addr().unwrap();
    let app = Router::new().fallback(|_req: Request| async move {
        (
            StatusCode::OK,
            Json(json!({
                "id": "msg_ro",
                "type": "message",
                "role": "assistant",
                "model": "claude-opus-5-5",
                "content": [{"type": "text", "text": "ok"}],
                "stop_reason": "end_turn",
                "usage": {"input_tokens": 12, "output_tokens": 4}
            })),
        )
            .into_response()
    });
    let upstream_srv = tokio::spawn(async move {
        axum::serve(upstream_listener, app).await.unwrap();
    });

    run_ok(
        home,
        &[
            "provider",
            "add",
            "ro-p",
            "--protocol",
            "anthropic",
            "--base-url",
            &format!("http://{upstream_addr}"),
            "--api-key-env",
            "RO_TEST_KEY",
            "--models",
            "claude-opus-5-5",
        ],
        &[],
    );
    run_ok(home, &["claude", "ro-p/claude-opus-5-5"], &[]);

    let magpie_json_path = cfg_dir.join("magpie.json");
    let magpie_json_before = fs::read(&magpie_json_path).unwrap();

    // Start gateway while config directory is read-only (555), before usage.jsonl/usage.lock exist.
    fs::set_permissions(&cfg_dir, fs::Permissions::from_mode(0o555)).unwrap();

    let mut gw = RunningGateway::start(
        home,
        &["--duplicate-window-ms", "0"],
        &[("RO_TEST_KEY", "sk-ro-test-key")],
    )
    .await;
    let client = reqwest::Client::new();

    // Request 1 while directory is chmod 555: must still forward HTTP 200 and emit a readable ledger write warning.
    let resp1 = client
        .post(gw.url("/v1/messages"))
        .header("anthropic-version", "2023-06-01")
        .header("x-api-key", "local")
        .json(&json!({"model": "claude-opus-5-5", "max_tokens": 8, "messages": [{"role": "user", "content": "ro-1"}]}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp1.status(), 200);
    let _ = resp1.bytes().await.unwrap();

    let mut saw_ledger_warn = false;
    for _ in 0..10 {
        if let Ok(Ok(Some(line))) =
            timeout(Duration::from_millis(250), gw._events.next_line()).await
        {
            if let Ok(v) = serde_json::from_str::<Value>(&line)
                && v["event"] == "usage_ledger_write_failed"
            {
                let err_msg = v["error"].as_str().unwrap_or("");
                assert!(
                    !err_msg.contains(".tmp"),
                    "ledger error must not expose tempfile path: {line}"
                );
                saw_ledger_warn = true;
                break;
            }
        } else {
            break;
        }
    }
    assert!(
        saw_ledger_warn,
        "expected structured usage_ledger_write_failed event on stderr under chmod 555"
    );

    // CLI write while directory is 555 must return only target magpie.json path + OS error (never `.tmp*`).
    let add_ro = run_bin(
        magpie_bin(),
        home,
        &[
            "provider",
            "add",
            "blocked-p",
            "--base-url",
            "http://127.0.0.1:9",
        ],
        &[],
    );
    assert!(!add_ro.status.success());
    let add_err = String::from_utf8_lossy(&add_ro.stderr);
    let prefix = format!("cannot write {}: ", magpie_json_path.display());
    let suffix = add_err
        .split_once(&prefix)
        .map(|(_, rest)| rest.trim())
        .unwrap_or_else(|| panic!("expected `{prefix}` in error, got: {add_err}"));
    assert!(
        suffix.contains("Permission denied") || suffix.contains("os error 13"),
        "expected OS permission error after target path, got: {add_err}"
    );
    assert!(
        !add_err.contains(".tmp") && !add_err.contains("at path"),
        "error must not include tempfile path suffix, got: {add_err}"
    );
    assert_eq!(fs::read(&magpie_json_path).unwrap(), magpie_json_before);

    // `quota --reset` while directory is 555 must also avoid leaking `.tmp*` paths.
    let reset_ro = run_bin(magpie_bin(), home, &["quota", "--reset"], &[]);
    assert!(!reset_ro.status.success());
    let reset_err = String::from_utf8_lossy(&reset_ro.stderr);
    assert!(
        !reset_err.contains(".tmp") && !reset_err.contains("at path"),
        "quota --reset error must not include tempfile path suffix, got: {reset_err}"
    );

    // Restore write permissions (chmod 755); subsequent request must flush both events cleanly and acquire usage.lock.
    fs::set_permissions(&cfg_dir, fs::Permissions::from_mode(0o755)).unwrap();

    let resp2 = client
        .post(gw.url("/v1/messages"))
        .header("anthropic-version", "2023-06-01")
        .header("x-api-key", "local")
        .json(&json!({"model": "claude-opus-5-5", "max_tokens": 8, "messages": [{"role": "user", "content": "rw-2"}]}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp2.status(), 200);
    let _ = resp2.bytes().await.unwrap();

    let q_after: Value = serde_json::from_str(&run_ok(home, &["quota", "--json"], &[])).unwrap();
    let status_after: Value = client
        .get(gw.url("/api/status"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let jsonl_lines = fs::read_to_string(cfg_dir.join("usage.jsonl"))
        .unwrap()
        .lines()
        .count() as u64;

    assert!(cfg_dir.join("usage.lock").exists());
    assert_eq!(q_after["totals"]["requests"], 2);
    assert_eq!(status_after["usage_ledger"]["totals"]["requests"], 2);
    assert_eq!(jsonl_lines, 2);
    assert_eq!(q_after["totals"]["input_tokens"], 24);
    assert_eq!(q_after["totals"]["output_tokens"], 8);
    assert_eq!(fs::read(&magpie_json_path).unwrap(), magpie_json_before);

    // Verify live quota --reset works after recovery through the lazily-acquired lock.
    run_ok(home, &["quota", "--reset"], &[]);
    let resp3 = client
        .post(gw.url("/v1/messages"))
        .header("anthropic-version", "2023-06-01")
        .header("x-api-key", "local")
        .json(&json!({"model": "claude-opus-5-5", "max_tokens": 8, "messages": [{"role": "user", "content": "rw-3"}]}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp3.status(), 200);
    let _ = resp3.bytes().await.unwrap();

    let q_post_reset: Value =
        serde_json::from_str(&run_ok(home, &["quota", "--json"], &[])).unwrap();
    let jsonl_post_reset = fs::read_to_string(cfg_dir.join("usage.jsonl"))
        .unwrap()
        .lines()
        .count() as u64;
    assert_eq!(q_post_reset["totals"]["requests"], 1);
    assert_eq!(jsonl_post_reset, 1);

    upstream_srv.abort();
}

#[tokio::test]
async fn gateway_survives_broken_stderr_and_syncs_live_quota_on_recovery() {
    let tmp = tempfile::TempDir::new().unwrap();
    let home = tmp.path();
    let cfg_dir = home.join(".config").join("magpie-rust");
    fs::create_dir_all(&cfg_dir).unwrap();

    let upstream_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let upstream_addr = upstream_listener.local_addr().unwrap();
    let upstream_srv = tokio::spawn(async move {
        let app = Router::new().fallback(|| async {
            (
                StatusCode::OK,
                Json(json!({
                    "id": "msg_stderr_ok",
                    "type": "message",
                    "role": "assistant",
                    "model": "claude-opus-5-5",
                    "content": [{"type": "text", "text": "ok"}],
                    "stop_reason": "end_turn",
                    "usage": {"input_tokens": 11, "output_tokens": 5}
                })),
            )
        });
        axum::serve(upstream_listener, app).await.unwrap();
    });

    run_ok(
        home,
        &[
            "provider",
            "add",
            "dead-p",
            "--protocol",
            "anthropic",
            "--base-url",
            "http://127.0.0.1:9",
            "--api-key-env",
            "DEAD_KEY",
            "--models",
            "claude-opus-5-5",
        ],
        &[],
    );
    run_ok(
        home,
        &[
            "provider",
            "add",
            "ok-p",
            "--protocol",
            "anthropic",
            "--base-url",
            &format!("http://{upstream_addr}"),
            "--api-key-env",
            "OK_KEY",
            "--models",
            "claude-opus-5-5",
        ],
        &[],
    );
    run_ok(
        home,
        &[
            "group",
            "add",
            "stderr-pool",
            "models=dead-p/claude-opus-5-5,ok-p/claude-opus-5-5",
            "routing=failover",
        ],
        &[],
    );
    run_ok(home, &["claude", "group/stderr-pool"], &[]);

    // Reserve a free port and launch `serve` with a piped stderr whose reader we
    // immediately close (simulating EPIPE / ENOSPC stderr write failures).
    let probe_listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let gw_addr = probe_listener.local_addr().unwrap();
    drop(probe_listener);

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        // Also make config dir read-only so `usage_ledger_write_failed` fires while
        // `LedgerState` mutex is held, exercising both failover + ledger stderr logs.
        fs::set_permissions(&cfg_dir, fs::Permissions::from_mode(0o555)).unwrap();
    }

    let mut child = tokio::process::Command::new(magpie_bin())
        .args([
            "serve",
            "--listen",
            &gw_addr.to_string(),
            "--upstream",
            &format!("http://{upstream_addr}"),
            "--duplicate-window-ms",
            "0",
        ])
        .env("HOME", home)
        .env("USERPROFILE", home)
        .env("XDG_CONFIG_HOME", home.join(".config"))
        .env("MAGPIE_RUST_NO_UPDATE_CHECK", "1")
        .env("DEAD_KEY", "sk-dead")
        .env("OK_KEY", "sk-ok")
        .env_remove("MAGPIE_RUST_CONFIG")
        .env_remove("MAGPIE_RUST_HOME")
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .unwrap();

    // Immediately drop the stderr reader so every stderr write from the gateway fails.
    drop(child.stderr.take());

    let client = http_client();
    let health_url = format!("http://{gw_addr}/healthz");
    let mut ready = false;
    for _ in 0..80 {
        if client
            .get(&health_url)
            .send()
            .await
            .is_ok_and(|r| r.status() == 200)
        {
            ready = true;
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert!(ready, "gateway with closed stderr failed to become ready");

    // Send 3 requests that each trigger failover (`History` mutex stderr log),
    // `request` stderr log, `response_usage` stderr log, and (on unix)
    // `usage_ledger_write_failed` stderr log while `LedgerState` mutex is held.
    for i in 0..3 {
        let resp = client
            .post(format!("http://{gw_addr}/v1/messages"))
            .header("anthropic-version", "2023-06-01")
            .header("x-api-key", "local")
            .json(&json!({
                "model": "claude-opus-5-5",
                "max_tokens": 8,
                "messages": [{"role": "user", "content": format!("stderr-fail-{i}")}]
            }))
            .send()
            .await
            .unwrap();
        assert_eq!(resp.status(), 200, "request {i} failed under broken stderr");
        let _ = resp.bytes().await.unwrap();
    }

    // `quota --json` queries the running gateway and must report live counts even while
    // disk writes were blocked.
    let listen_env = gw_addr.to_string();
    let q_live: Value = serde_json::from_str(&run_ok(
        home,
        &["quota", "--json"],
        &[("MAGPIE_RUST_LISTEN", listen_env.as_str())],
    ))
    .unwrap();
    assert_eq!(q_live["totals"]["success"], 3);
    assert_eq!(q_live["totals"]["failovers"], 3);
    assert_eq!(q_live["totals"]["input_tokens"], 33);
    assert_eq!(q_live["totals"]["output_tokens"], 15);

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        // Restore writability and run `quota --json` without sending another request:
        // the `/api/status` probe must flush pending events cleanly to disk.
        fs::set_permissions(&cfg_dir, fs::Permissions::from_mode(0o755)).unwrap();
        let q_flushed: Value = serde_json::from_str(&run_ok(
            home,
            &["quota", "--json"],
            &[("MAGPIE_RUST_LISTEN", listen_env.as_str())],
        ))
        .unwrap();
        assert_eq!(q_flushed["totals"]["success"], 3);
        let jsonl_text = fs::read_to_string(cfg_dir.join("usage.jsonl")).unwrap();
        let valid_lines = jsonl_text
            .lines()
            .filter(|l| serde_json::from_str::<Value>(l).is_ok())
            .count();
        assert_eq!(valid_lines, 6); // 3 failovers + 3 completions
        let state_on_disk: Value =
            serde_json::from_str(&fs::read_to_string(cfg_dir.join("usage-state.json")).unwrap())
                .unwrap();
        assert_eq!(state_on_disk["totals"]["success"], 3);
    }

    let _ = child.kill().await;
    upstream_srv.abort();
}
