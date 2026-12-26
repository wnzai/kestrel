//! Multi-scenario cross-validation integration suite:
//! (a) Multi-protocol high-concurrency mixed workload (60 conc / 600 reqs) with
//!     reasoning + tool_use blocks, credential isolation, and zero-deviation ledger parity.
//! (b) Fault storm cross-validation: 429 failover, 503 no-replay without Idempotency-Key vs
//!     replay with shared idempotency, truncated Anthropic & Responses SSE, slow-header 504
//!     without replay, and zero-restart config hot-switch.
//! (c) Complex client config edge cases: commented CRLF TOML, symlinks, file permissions,
//!     non-ASCII/space paths, read-only refusal, concurrent connect/disconnect, and
//!     byte-for-byte SHA-256 restoration.

use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command as StdCommand, Stdio},
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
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
use futures_util::StreamExt;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use tokio::{net::TcpListener, process::Command, sync::Semaphore, time::timeout};

fn sha256_hex(data: &[u8]) -> String {
    format!("{:x}", Sha256::digest(data))
}

fn cli_cmd(home: &Path, args: &[&str], extra_env: &[(&str, &str)]) -> StdCommand {
    let mut cmd = StdCommand::new(env!("CARGO_BIN_EXE_magpie-rust"));
    for (k, _) in std::env::vars() {
        if k.starts_with("MAGPIE_RUST_") {
            cmd.env_remove(k);
        }
    }
    cmd.env("HOME", home)
        .env("USERPROFILE", home)
        .env("MAGPIE_RUST_HOME", home)
        .arg("--home")
        .arg(home)
        .args(args);
    for (k, v) in extra_env {
        cmd.env(k, v);
    }
    cmd
}

fn run_ok(home: &Path, args: &[&str], extra_env: &[(&str, &str)]) -> String {
    let out = cli_cmd(home, args, extra_env).output().unwrap();
    assert!(
        out.status.success(),
        "cli {:?} failed ({}):\nstdout: {}\nstderr: {}",
        args,
        out.status,
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr),
    );
    String::from_utf8(out.stdout).unwrap()
}

fn free_port() -> u16 {
    std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

async fn spawn_gateway(
    home: &Path,
    upstream: &str,
    extra_args: &[&str],
    extra_env: &[(&str, &str)],
) -> (tokio::process::Child, String, PathBuf) {
    let port = free_port();
    let listen = format!("127.0.0.1:{port}");
    let stderr_path = home.join(format!("gw-{port}.stderr.log"));
    let stderr_file = fs::File::create(&stderr_path).unwrap();

    let mut cmd = Command::new(env!("CARGO_BIN_EXE_magpie-rust"));
    for (k, _) in std::env::vars() {
        if k.starts_with("MAGPIE_RUST_") {
            cmd.env_remove(k);
        }
    }
    cmd.env("HOME", home)
        .env("USERPROFILE", home)
        .env("MAGPIE_RUST_HOME", home)
        .arg("--home")
        .arg(home)
        .args(["serve", "--listen", &listen, "--upstream", upstream])
        .args(extra_args)
        .stdout(Stdio::null())
        .stderr(Stdio::from(stderr_file))
        .kill_on_drop(true);
    for (k, v) in extra_env {
        cmd.env(k, v);
    }
    let child = cmd.spawn().unwrap();

    let http = reqwest::Client::builder().no_proxy().build().unwrap();
    let health_url = format!("http://{listen}/healthz");
    timeout(Duration::from_secs(10), async {
        loop {
            if let Ok(resp) = http.get(&health_url).send().await
                && resp.status() == StatusCode::OK
            {
                break;
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
    })
    .await
    .expect("gateway did not become ready");

    (child, listen, stderr_path)
}

#[derive(Clone)]
struct MockState {
    hits: Arc<AtomicU64>,
    leaks: Arc<AtomicU64>,
    mode: Arc<std::sync::Mutex<String>>,
    seen_idem: Arc<std::sync::Mutex<Vec<String>>>,
    forbidden: Vec<String>,
}

impl MockState {
    fn new(forbidden: &[&str]) -> Self {
        Self {
            hits: Arc::new(AtomicU64::new(0)),
            leaks: Arc::new(AtomicU64::new(0)),
            mode: Arc::new(std::sync::Mutex::new("ok".into())),
            seen_idem: Arc::new(std::sync::Mutex::new(Vec::new())),
            forbidden: forbidden.iter().map(|s| (*s).to_owned()).collect(),
        }
    }

    fn set_mode(&self, m: &str) {
        *self.mode.lock().unwrap() = m.to_owned();
    }

    fn record_and_check(&self, headers: &axum::http::HeaderMap, body: &[u8]) -> String {
        self.hits.fetch_add(1, Ordering::Relaxed);
        if let Some(idem) = headers.get("idempotency-key").and_then(|v| v.to_str().ok()) {
            self.seen_idem.lock().unwrap().push(idem.to_owned());
        }
        let body_str = String::from_utf8_lossy(body);
        for secret in &self.forbidden {
            let in_hdr = headers
                .iter()
                .any(|(_, v)| v.to_str().is_ok_and(|s| s.contains(secret)));
            if in_hdr || body_str.contains(secret) {
                self.leaks.fetch_add(1, Ordering::Relaxed);
            }
        }
        self.mode.lock().unwrap().clone()
    }
}

async fn start_mock(
    protocol: &'static str,
    state: MockState,
) -> (String, tokio::task::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let handle = tokio::spawn(async move {
        let app = Router::new().fallback(move |req: Request| {
            let state = state.clone();
            async move {
                let (parts, body) = req.into_parts();
                let bytes = to_bytes(body, 1 << 20).await.unwrap_or_default();
                let mode = state.record_and_check(&parts.headers, &bytes);
                let stream_req = serde_json::from_slice::<Value>(&bytes)
                    .ok()
                    .and_then(|v| v["stream"].as_bool())
                    .unwrap_or(false);

                if mode == "slow_header" {
                    tokio::time::sleep(Duration::from_millis(2200)).await;
                }
                if mode == "429" {
                    return (
                        StatusCode::TOO_MANY_REQUESTS,
                        Json(json!({"error":{"type":"rate_limit_error","message":"rate limited"}})),
                    )
                        .into_response();
                }
                if mode == "503" {
                    return (
                        StatusCode::SERVICE_UNAVAILABLE,
                        Json(json!({"error":{"type":"overloaded_error","message":"overloaded"}})),
                    )
                        .into_response();
                }

                if stream_req {
                    let truncate = mode == "truncate_sse";
                    let events: Vec<&'static str> = match protocol {
                        "anthropic" => {
                            let mut evs = vec![
                                "event: message_start\ndata: {\"type\":\"message_start\",\"message\":{\"id\":\"msg_sse_1\",\"type\":\"message\",\"role\":\"assistant\",\"model\":\"claude-sonnet-4-6\",\"content\":[],\"stop_reason\":null,\"usage\":{\"input_tokens\":120,\"output_tokens\":1}}}\n\n",
                                "event: content_block_start\ndata: {\"type\":\"content_block_start\",\"index\":0,\"content_block\":{\"type\":\"thinking\",\"thinking\":\"\"}}\n\n",
                                "event: content_block_delta\ndata: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"thinking_delta\",\"thinking\":\"Reasoning...\"}}\n\n",
                                "event: content_block_stop\ndata: {\"type\":\"content_block_stop\",\"index\":0}\n\n",
                                "event: content_block_start\ndata: {\"type\":\"content_block_start\",\"index\":1,\"content_block\":{\"type\":\"text\",\"text\":\"\"}}\n\n",
                                "event: content_block_delta\ndata: {\"type\":\"content_block_delta\",\"index\":1,\"delta\":{\"type\":\"text_delta\",\"text\":\"Done.\"}}\n\n",
                                "event: content_block_stop\ndata: {\"type\":\"content_block_stop\",\"index\":1}\n\n",
                                "event: content_block_start\ndata: {\"type\":\"content_block_start\",\"index\":2,\"content_block\":{\"type\":\"tool_use\",\"id\":\"toolu_sse_1\",\"name\":\"read_file\",\"input\":{}}}\n\n",
                                "event: content_block_delta\ndata: {\"type\":\"content_block_delta\",\"index\":2,\"delta\":{\"type\":\"input_json_delta\",\"partial_json\":\"{\\\"path\\\":\\\"Cargo.toml\\\"}\"}}\n\n",
                                "event: content_block_stop\ndata: {\"type\":\"content_block_stop\",\"index\":2}\n\n",
                                "event: message_delta\ndata: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"tool_use\",\"stop_sequence\":null},\"usage\":{\"output_tokens\":45}}\n\n",
                                "event: message_stop\ndata: {\"type\":\"message_stop\"}\n\n",
                            ];
                            if truncate {
                                evs.truncate(4);
                            }
                            evs
                        }
                        "openai_chat" => {
                            let mut evs = vec![
                                "data: {\"id\":\"chatcmpl_sse_1\",\"object\":\"chat.completion.chunk\",\"created\":1767225600,\"model\":\"gpt-5.2\",\"choices\":[{\"index\":0,\"delta\":{\"role\":\"assistant\",\"reasoning_content\":\"Thinking...\"},\"finish_reason\":null}]}\n\n",
                                "data: {\"id\":\"chatcmpl_sse_1\",\"object\":\"chat.completion.chunk\",\"created\":1767225600,\"model\":\"gpt-5.2\",\"choices\":[{\"index\":0,\"delta\":{\"content\":\"Working...\"},\"finish_reason\":null}]}\n\n",
                                "data: {\"id\":\"chatcmpl_sse_1\",\"object\":\"chat.completion.chunk\",\"created\":1767225600,\"model\":\"gpt-5.2\",\"choices\":[{\"index\":0,\"delta\":{\"tool_calls\":[{\"index\":0,\"id\":\"call_sse_1\",\"type\":\"function\",\"function\":{\"name\":\"read_file\",\"arguments\":\"{\\\"path\\\":\\\"Cargo.toml\\\"}\"}}]},\"finish_reason\":null}]}\n\n",
                                "data: {\"id\":\"chatcmpl_sse_1\",\"object\":\"chat.completion.chunk\",\"created\":1767225600,\"model\":\"gpt-5.2\",\"choices\":[{\"index\":0,\"delta\":{},\"finish_reason\":\"tool_calls\"}]}\n\n",
                                "data: {\"id\":\"chatcmpl_sse_1\",\"object\":\"chat.completion.chunk\",\"created\":1767225600,\"model\":\"gpt-5.2\",\"choices\":[],\"usage\":{\"prompt_tokens\":100,\"completion_tokens\":40,\"total_tokens\":140}}\n\n",
                                "data: [DONE]\n\n",
                            ];
                            if truncate {
                                evs.truncate(2);
                            }
                            evs
                        }
                        _ => {
                            let mut evs = vec![
                                "event: response.created\ndata: {\"type\":\"response.created\",\"response\":{\"id\":\"resp_sse_1\",\"status\":\"in_progress\",\"model\":\"gpt-5.2-codex\"}}\n\n",
                                "event: response.output_item.added\ndata: {\"type\":\"response.output_item.added\",\"output_index\":0,\"item\":{\"type\":\"reasoning\",\"id\":\"rs_1\",\"summary\":[]}}\n\n",
                                "event: response.reasoning_summary_part.added\ndata: {\"type\":\"response.reasoning_summary_part.added\",\"output_index\":0,\"item_id\":\"rs_1\",\"summary_index\":0,\"part\":{\"type\":\"summary_text\",\"text\":\"\"}}\n\n",
                                "event: response.reasoning_summary_text.delta\ndata: {\"type\":\"response.reasoning_summary_text.delta\",\"output_index\":0,\"item_id\":\"rs_1\",\"summary_index\":0,\"delta\":\"Step A\"}\n\n",
                                "event: response.output_item.done\ndata: {\"type\":\"response.output_item.done\",\"output_index\":0,\"item\":{\"type\":\"reasoning\",\"id\":\"rs_1\",\"summary\":[{\"type\":\"summary_text\",\"text\":\"Step A\"}]}}\n\n",
                                "event: response.output_item.added\ndata: {\"type\":\"response.output_item.added\",\"output_index\":1,\"item\":{\"type\":\"function_call\",\"id\":\"fc_1\",\"call_id\":\"call_rs_1\",\"name\":\"read_file\",\"arguments\":\"\",\"status\":\"in_progress\"}}\n\n",
                                "event: response.function_call_arguments.delta\ndata: {\"type\":\"response.function_call_arguments.delta\",\"output_index\":1,\"item_id\":\"fc_1\",\"delta\":\"{\\\"path\\\":\\\"Cargo.toml\\\"}\"}\n\n",
                                "event: response.function_call_arguments.done\ndata: {\"type\":\"response.function_call_arguments.done\",\"output_index\":1,\"item_id\":\"fc_1\",\"arguments\":\"{\\\"path\\\":\\\"Cargo.toml\\\"}\"}\n\n",
                                "event: response.output_item.done\ndata: {\"type\":\"response.output_item.done\",\"output_index\":1,\"item\":{\"type\":\"function_call\",\"id\":\"fc_1\",\"call_id\":\"call_rs_1\",\"name\":\"read_file\",\"arguments\":\"{\\\"path\\\":\\\"Cargo.toml\\\"}\",\"status\":\"completed\"}}\n\n",
                                "event: response.completed\ndata: {\"type\":\"response.completed\",\"response\":{\"id\":\"resp_sse_1\",\"status\":\"completed\",\"model\":\"gpt-5.2-codex\",\"output\":[{\"type\":\"function_call\",\"id\":\"fc_1\",\"call_id\":\"call_rs_1\",\"name\":\"read_file\",\"arguments\":\"{\\\"path\\\":\\\"Cargo.toml\\\"}\",\"status\":\"completed\"}],\"usage\":{\"input_tokens\":110,\"output_tokens\":35,\"total_tokens\":145}}}\n\n",
                            ];
                            if truncate {
                                evs.truncate(4);
                            }
                            evs
                        }
                    };
                    let stream = futures_util::stream::iter(
                        events
                            .into_iter()
                            .map(|s| Ok::<_, std::io::Error>(s.as_bytes().to_vec())),
                    );
                    return Response::builder()
                        .status(StatusCode::OK)
                        .header(header::CONTENT_TYPE, "text/event-stream")
                        .body(Body::from_stream(stream))
                        .unwrap();
                }

                let payload = match protocol {
                    "anthropic" => json!({
                        "id": "msg_mock_1",
                        "type": "message",
                        "role": "assistant",
                        "model": "claude-sonnet-4-6",
                        "content": [
                            {"type": "thinking", "thinking": "Step 1"},
                            {"type": "text", "text": "Checking file."},
                            {"type": "tool_use", "id": "toolu_1", "name": "read_file", "input": {"path": "Cargo.toml"}}
                        ],
                        "stop_reason": "tool_use",
                        "stop_sequence": null,
                        "usage": {"input_tokens": 120, "output_tokens": 45}
                    }),
                    "openai_chat" => json!({
                        "id": "chatcmpl_mock_1",
                        "object": "chat.completion",
                        "created": 1767225600,
                        "model": "gpt-5.2",
                        "choices": [{
                            "index": 0,
                            "message": {
                                "role": "assistant",
                                "reasoning_content": "Analyzing.",
                                "content": "Calling tool.",
                                "tool_calls": [{
                                    "id": "call_1",
                                    "type": "function",
                                    "function": {"name": "read_file", "arguments": "{\"path\":\"Cargo.toml\"}"}
                                }]
                            },
                            "finish_reason": "tool_calls"
                        }],
                        "usage": {"prompt_tokens": 100, "completion_tokens": 40, "total_tokens": 140}
                    }),
                    _ => json!({
                        "id": "resp_mock_1",
                        "object": "response",
                        "status": "completed",
                        "model": "gpt-5.2-codex",
                        "output": [
                            {"type": "reasoning", "id": "rs_1", "summary": [{"type": "summary_text", "text": "Plan"}]},
                            {"type": "function_call", "id": "fc_1", "call_id": "call_resp_1", "name": "read_file", "arguments": "{\"path\":\"Cargo.toml\"}", "status": "completed"}
                        ],
                        "usage": {"input_tokens": 110, "output_tokens": 35, "total_tokens": 145}
                    }),
                };
                (StatusCode::OK, Json(payload)).into_response()
            }
        });
        axum::serve(listener, app).await.unwrap();
    });
    (url, handle)
}

#[tokio::test]
async fn matrix_a_high_concurrency_mixed_protocols_zero_ledger_deviation() {
    let home = tempfile::tempdir().unwrap();
    let ant = MockState::new(&["sk-client-openai-secret"]);
    let oai = MockState::new(&["sk-client-anthropic-secret"]);
    let resp = MockState::new(&["sk-client-anthropic-secret"]);

    let (ant_url, ant_srv) = start_mock("anthropic", ant.clone()).await;
    let (oai_url, oai_srv) = start_mock("openai_chat", oai.clone()).await;
    let (resp_url, resp_srv) = start_mock("openai_responses", resp.clone()).await;

    let env_keys = [
        ("MOCK_ANT_KEY", "sk-ant-up-real"),
        ("MOCK_OAI_KEY", "sk-oai-up-real"),
        ("MOCK_RESP_KEY", "sk-resp-up-real"),
    ];
    run_ok(
        home.path(),
        &[
            "provider",
            "add",
            "ant-main",
            "--protocol",
            "anthropic",
            "--base-url",
            &ant_url,
            "--api-key-env",
            "MOCK_ANT_KEY",
            "--models",
            "claude-sonnet-4-6",
        ],
        &env_keys,
    );
    run_ok(
        home.path(),
        &[
            "provider",
            "add",
            "oai-chat",
            "--protocol",
            "openai",
            "--base-url",
            &oai_url,
            "--api-key-env",
            "MOCK_OAI_KEY",
            "--models",
            "gpt-5.2",
        ],
        &env_keys,
    );
    run_ok(
        home.path(),
        &[
            "provider",
            "add",
            "oai-resp",
            "--protocol",
            "openai-responses",
            "--base-url",
            &resp_url,
            "--api-key-env",
            "MOCK_RESP_KEY",
            "--models",
            "gpt-5.2-codex",
        ],
        &env_keys,
    );

    let (mut child, listen, _stderr) = spawn_gateway(home.path(), &ant_url, &[], &env_keys).await;
    let client = reqwest::Client::builder()
        .no_proxy()
        .pool_max_idle_per_host(64)
        .timeout(Duration::from_secs(30))
        .build()
        .unwrap();

    // 600 requests at 60 concurrency across all 7 mixed JSON/SSE & cross-protocol paths:
    // 0,1 (100): Anthropic JSON -> ant-main (in=120, out=45)
    // 2,3 (100): Anthropic SSE  -> ant-main (in=120, out=45)
    // 4,5 (100): Anthropic JSON -> oai-chat (in=100, out=40)
    // 6,7 (100): Anthropic SSE  -> oai-chat (in=100, out=40)
    // 8,9 (100): OpenAI Chat SSE -> ant-main (in=120, out=45)
    // 10  (50):  OpenAI Responses SSE -> ant-main (in=120, out=45)
    // 11  (50):  Anthropic SSE -> oai-resp (in=110, out=35)
    let total_reqs: u64 = 600;
    let expected_in: u64 =
        100 * 120 + 100 * 120 + 100 * 100 + 100 * 100 + 100 * 120 + 50 * 120 + 50 * 110;
    let expected_out: u64 =
        100 * 45 + 100 * 45 + 100 * 40 + 100 * 40 + 100 * 45 + 50 * 45 + 50 * 35;

    let sem = Arc::new(Semaphore::new(60));
    let mut tasks = Vec::with_capacity(total_reqs as usize);
    for i in 0..total_reqs {
        let client = client.clone();
        let listen = listen.clone();
        let sem = Arc::clone(&sem);
        tasks.push(tokio::spawn(async move {
            let _permit = sem.acquire().await.unwrap();
            let slot = i % 12;
            let (path, is_ant_client, is_sse, body, expect_marker) = match slot {
                0 | 1 => (
                    "/v1/messages",
                    true,
                    false,
                    json!({"model": "ant-main/claude-sonnet-4-6", "max_tokens": 256, "messages": [{"role": "user", "content": format!("req-{i}")}]}),
                    "tool_use",
                ),
                2 | 3 => (
                    "/v1/messages",
                    true,
                    true,
                    json!({"model": "ant-main/claude-sonnet-4-6", "max_tokens": 256, "stream": true, "messages": [{"role": "user", "content": format!("req-{i}")}]}),
                    "message_stop",
                ),
                4 | 5 => (
                    "/v1/messages",
                    true,
                    false,
                    json!({"model": "oai-chat/gpt-5.2", "max_tokens": 256, "messages": [{"role": "user", "content": format!("req-{i}")}]}),
                    "tool_use",
                ),
                6 | 7 => (
                    "/v1/messages",
                    true,
                    true,
                    json!({"model": "oai-chat/gpt-5.2", "max_tokens": 256, "stream": true, "messages": [{"role": "user", "content": format!("req-{i}")}]}),
                    "message_stop",
                ),
                8 | 9 => (
                    "/v1/chat/completions",
                    false,
                    true,
                    json!({"model": "ant-main/claude-sonnet-4-6", "stream": true, "stream_options": {"include_usage": true}, "messages": [{"role": "user", "content": format!("req-{i}")}]}),
                    "[DONE]",
                ),
                10 => (
                    "/v1/responses",
                    false,
                    true,
                    json!({"model": "ant-main/claude-sonnet-4-6", "stream": true, "input": format!("req-{i}")}),
                    "response.completed",
                ),
                _ => (
                    "/v1/messages",
                    true,
                    true,
                    json!({"model": "oai-resp/gpt-5.2-codex", "max_tokens": 256, "stream": true, "messages": [{"role": "user", "content": format!("req-{i}")}]}),
                    "message_stop",
                ),
            };
            let mut req = client.post(format!("http://{listen}{path}")).json(&body);
            if is_ant_client {
                req = req
                    .header("x-api-key", "sk-client-anthropic-secret")
                    .header("anthropic-version", "2023-06-01");
            } else {
                req = req.bearer_auth("sk-client-openai-secret");
            }
            let resp = req.send().await.unwrap();
            assert_eq!(resp.status(), StatusCode::OK, "req {i} slot {slot} failed");
            let text = resp.text().await.unwrap();
            assert!(
                text.contains(expect_marker),
                "req {i} slot {slot} missing {expect_marker}: {text}"
            );
            if is_sse && slot != 8 && slot != 9 && slot != 10 {
                assert!(text.contains("tool_use"), "req {i} missing tool_use");
            }
        }));
    }
    for t in tasks {
        t.await.unwrap();
    }

    assert_eq!(
        ant.leaks.load(Ordering::Relaxed),
        0,
        "ant leaked client key"
    );
    assert_eq!(
        oai.leaks.load(Ordering::Relaxed),
        0,
        "oai leaked client key"
    );
    assert_eq!(
        resp.leaks.load(Ordering::Relaxed),
        0,
        "resp leaked client key"
    );

    // Wait briefly for final Report::drop completions, then assert exact zero-deviation parity
    // across /api/status, CLI `quota --json`, `usage.jsonl`, and `usage-state.json`.
    let status: Value = timeout(Duration::from_secs(5), async {
        loop {
            let v: Value = client
                .get(format!("http://{listen}/api/status"))
                .send()
                .await
                .unwrap()
                .json()
                .await
                .unwrap();
            if v["usage_ledger"]["totals"]["requests"].as_u64() == Some(total_reqs) {
                break v;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .expect("ledger did not record all 600 requests");

    let totals = &status["usage_ledger"]["totals"];
    assert_eq!(totals["requests"], total_reqs);
    assert_eq!(totals["success"], total_reqs);
    assert_eq!(totals["errors"], 0);
    assert_eq!(totals["input_tokens"], expected_in);
    assert_eq!(totals["output_tokens"], expected_out);

    let quota_env = [
        ("MOCK_ANT_KEY", "sk-ant-up-real"),
        ("MOCK_OAI_KEY", "sk-oai-up-real"),
        ("MOCK_RESP_KEY", "sk-resp-up-real"),
        ("MAGPIE_RUST_LISTEN", listen.as_str()),
    ];
    let quota: Value =
        serde_json::from_str(&run_ok(home.path(), &["quota", "--json"], &quota_env)).unwrap();
    assert_eq!(quota["totals"]["requests"], total_reqs);
    assert_eq!(quota["totals"]["success"], total_reqs);
    assert_eq!(quota["totals"]["input_tokens"], expected_in);
    assert_eq!(quota["totals"]["output_tokens"], expected_out);

    let cfg_dir = home.path().join(".config/magpie-rust");
    let jsonl_lines: Vec<Value> = fs::read_to_string(cfg_dir.join("usage.jsonl"))
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(jsonl_lines.len() as u64, total_reqs);
    let jsonl_in: u64 = jsonl_lines
        .iter()
        .map(|e| e["input_tokens"].as_u64().unwrap())
        .sum();
    let jsonl_out: u64 = jsonl_lines
        .iter()
        .map(|e| e["output_tokens"].as_u64().unwrap())
        .sum();
    assert_eq!(jsonl_in, expected_in);
    assert_eq!(jsonl_out, expected_out);

    let state_disk: Value =
        serde_json::from_str(&fs::read_to_string(cfg_dir.join("usage-state.json")).unwrap())
            .unwrap();
    assert_eq!(state_disk["totals"]["requests"], total_reqs);
    assert_eq!(state_disk["totals"]["input_tokens"], expected_in);
    assert_eq!(state_disk["totals"]["output_tokens"], expected_out);

    let _ = child.kill().await;
    ant_srv.abort();
    oai_srv.abort();
    resp_srv.abort();
}

#[tokio::test]
async fn matrix_b_fault_storm_idempotency_truncation_timeout_and_hot_switch() {
    let home = tempfile::tempdir().unwrap();
    let ant_p1 = MockState::new(&["sk-client-oai-secret"]);
    let ant_p2 = MockState::new(&["sk-client-oai-secret"]);
    let oai_b1 = MockState::new(&["sk-client-ant-secret", "sk-ant-p1"]);
    let resp_flaky = MockState::new(&["sk-client-ant-secret"]);

    let (p1_url, p1_srv) = start_mock("anthropic", ant_p1.clone()).await;
    let (p2_url, p2_srv) = start_mock("anthropic", ant_p2.clone()).await;
    let (oai_url, oai_srv) = start_mock("openai_chat", oai_b1.clone()).await;
    let (resp_url, resp_srv) = start_mock("openai_responses", resp_flaky.clone()).await;

    let env_keys = [
        ("P1_KEY", "sk-ant-p1"),
        ("P2_KEY", "sk-ant-p2"),
        ("OAI_B_KEY", "sk-oai-b1"),
        ("RESP_KEY", "sk-resp-1"),
    ];
    for args in [
        vec![
            "provider",
            "add",
            "ant-p1",
            "--protocol",
            "anthropic",
            "--base-url",
            &p1_url,
            "--api-key-env",
            "P1_KEY",
            "--models",
            "claude-sonnet-4-6",
        ],
        vec![
            "provider",
            "add",
            "ant-p2",
            "--protocol",
            "anthropic",
            "--base-url",
            &p2_url,
            "--api-key-env",
            "P2_KEY",
            "--models",
            "claude-sonnet-4-6",
        ],
        vec![
            "provider",
            "add",
            "oai-b1",
            "--protocol",
            "openai",
            "--base-url",
            &oai_url,
            "--api-key-env",
            "OAI_B_KEY",
            "--models",
            "gpt-5.2",
        ],
        vec![
            "provider",
            "add",
            "resp-1",
            "--protocol",
            "openai-responses",
            "--base-url",
            &resp_url,
            "--api-key-env",
            "RESP_KEY",
            "--models",
            "gpt-5.2-codex",
        ],
        vec![
            "group",
            "add",
            "storm",
            "--models",
            "ant-p1/claude-sonnet-4-6,oai-b1/gpt-5.2",
            "--strategy",
            "failover",
        ],
        vec!["use", "claude", "ant-p1/claude-sonnet-4-6", "--no-wire"],
    ] {
        run_ok(home.path(), &args, &env_keys);
    }

    let (mut child, listen, _stderr) = spawn_gateway(
        home.path(),
        &p1_url,
        &["--upstream-timeout-secs", "1"],
        &env_keys,
    )
    .await;
    let http = reqwest::Client::builder().no_proxy().build().unwrap();

    // 1. 429 rate limit -> automatic cross-protocol failover to oai-b1.
    ant_p1.set_mode("429");
    let r = http
        .post(format!("http://{listen}/v1/messages"))
        .header("x-api-key", "sk-client-ant-secret")
        .header("anthropic-version", "2023-06-01")
        .json(&json!({"model": "group/storm", "max_tokens": 64, "messages": [{"role": "user", "content": "b1"}]}))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), StatusCode::OK);
    assert_eq!(r.headers()["x-magpie-provider"], "oai-b1");
    assert_eq!(ant_p1.hits.load(Ordering::Relaxed), 1);
    assert_eq!(oai_b1.hits.load(Ordering::Relaxed), 1);

    // 2. 503 WITHOUT Idempotency-Key -> MUST NOT replay!
    ant_p1.set_mode("503");
    let oai_before = oai_b1.hits.load(Ordering::Relaxed);
    let r = http
        .post(format!("http://{listen}/v1/messages"))
        .header("x-api-key", "sk-client-ant-secret")
        .header("anthropic-version", "2023-06-01")
        .json(&json!({"model": "group/storm", "max_tokens": 64, "messages": [{"role": "user", "content": "b2"}]}))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(oai_b1.hits.load(Ordering::Relaxed), oai_before);
    assert!(
        r.headers()
            .get("x-magpie-failover-skipped")
            .and_then(|v| v.to_str().ok())
            .is_some_and(|s| s.contains("requires_idempotency_or_failover_on_5xx"))
    );

    // 3. 503 WITH Idempotency-Key + --shared-idempotency -> DOES failover cleanly.
    let home_idem = tempfile::tempdir().unwrap();
    run_ok(
        home_idem.path(),
        &[
            "provider",
            "add",
            "ant-p1",
            "--protocol",
            "anthropic",
            "--base-url",
            &p1_url,
            "--api-key-env",
            "P1_KEY",
            "--models",
            "claude-sonnet-4-6",
        ],
        &env_keys,
    );
    run_ok(
        home_idem.path(),
        &[
            "provider",
            "add",
            "ant-p2",
            "--protocol",
            "anthropic",
            "--base-url",
            &p2_url,
            "--api-key-env",
            "P2_KEY",
            "--models",
            "claude-sonnet-4-6",
        ],
        &env_keys,
    );
    run_ok(
        home_idem.path(),
        &[
            "group",
            "add",
            "storm-idem",
            "--models",
            "ant-p1/claude-sonnet-4-6,ant-p2/claude-sonnet-4-6",
            "--strategy",
            "failover",
        ],
        &env_keys,
    );
    let (mut child_idem, listen_idem, _) = spawn_gateway(
        home_idem.path(),
        &p1_url,
        &["--shared-idempotency"],
        &env_keys,
    )
    .await;
    let p2_before = ant_p2.hits.load(Ordering::Relaxed);
    let r = http
        .post(format!("http://{listen_idem}/v1/messages"))
        .header("x-api-key", "sk-client-ant-secret")
        .header("anthropic-version", "2023-06-01")
        .header("Idempotency-Key", "idem-key-99")
        .json(&json!({"model": "group/storm-idem", "max_tokens": 64, "messages": [{"role": "user", "content": "b3"}]}))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), StatusCode::OK);
    assert_eq!(ant_p2.hits.load(Ordering::Relaxed), p2_before + 1);
    assert!(
        ant_p2
            .seen_idem
            .lock()
            .unwrap()
            .iter()
            .any(|k| k == "idem-key-99")
    );
    let _ = child_idem.kill().await;

    // 4. Truncated Anthropic SSE & Truncated Responses SSE -> stream error & ledger records failure.
    let status_before: Value = http
        .get(format!("http://{listen}/api/status"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let err_before = status_before["usage_ledger"]["totals"]["errors"]
        .as_u64()
        .unwrap();
    let ok_before = status_before["usage_ledger"]["totals"]["success"]
        .as_u64()
        .unwrap();

    ant_p1.set_mode("truncate_sse");
    let r = http
        .post(format!("http://{listen}/v1/messages"))
        .header("x-api-key", "sk-client-ant-secret")
        .header("anthropic-version", "2023-06-01")
        .json(&json!({"model": "ant-p1/claude-sonnet-4-6", "max_tokens": 64, "stream": true, "messages": [{"role": "user", "content": "b4a"}]}))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), StatusCode::OK);
    let mut saw_stream_err = false;
    let mut s = r.bytes_stream();
    while let Some(item) = s.next().await {
        if item.is_err() {
            saw_stream_err = true;
            break;
        }
    }
    assert!(saw_stream_err, "truncated Anthropic SSE must error stream");

    resp_flaky.set_mode("truncate_sse");
    let r = http
        .post(format!("http://{listen}/v1/responses"))
        .bearer_auth("sk-client-oai-secret")
        .json(&json!({"model": "resp-1/gpt-5.2-codex", "stream": true, "input": "b4b"}))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), StatusCode::OK);
    let mut saw_resp_err = false;
    let mut s = r.bytes_stream();
    while let Some(item) = s.next().await {
        if item.is_err() {
            saw_resp_err = true;
            break;
        }
    }
    assert!(saw_resp_err, "truncated Responses SSE must error stream");

    let status_after: Value = timeout(Duration::from_secs(3), async {
        loop {
            let v: Value = http
                .get(format!("http://{listen}/api/status"))
                .send()
                .await
                .unwrap()
                .json()
                .await
                .unwrap();
            if v["usage_ledger"]["totals"]["errors"].as_u64() == Some(err_before + 2) {
                break v;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .expect("truncated SSE failures not recorded");
    assert_eq!(status_after["usage_ledger"]["totals"]["success"], ok_before);

    // 5. Slow header timeout -> 504 Gateway Timeout without replaying to backup.
    ant_p1.set_mode("slow_header");
    let oai_before = oai_b1.hits.load(Ordering::Relaxed);
    let r = http
        .post(format!("http://{listen}/v1/messages"))
        .header("x-api-key", "sk-client-ant-secret")
        .header("anthropic-version", "2023-06-01")
        .json(&json!({"model": "group/storm", "max_tokens": 64, "messages": [{"role": "user", "content": "b5"}]}))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), StatusCode::GATEWAY_TIMEOUT);
    assert_eq!(oai_b1.hits.load(Ordering::Relaxed), oai_before);

    // 6. Config hot-switch while gateway is running (zero restart).
    ant_p2.set_mode("ok");
    let p2_before = ant_p2.hits.load(Ordering::Relaxed);
    run_ok(
        home.path(),
        &["use", "claude", "ant-p2/claude-sonnet-4-6", "--no-wire"],
        &env_keys,
    );
    let r = http
        .post(format!("http://{listen}/v1/messages"))
        .header("x-api-key", "sk-client-ant-secret")
        .header("anthropic-version", "2023-06-01")
        .json(&json!({"model": "claude-default", "max_tokens": 64, "messages": [{"role": "user", "content": "b6"}]}))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), StatusCode::OK);
    assert_eq!(r.headers()["x-magpie-provider"], "ant-p2");
    assert_eq!(ant_p2.hits.load(Ordering::Relaxed), p2_before + 1);

    // 7. Zero credential leaks across all mock upstreams.
    assert_eq!(ant_p1.leaks.load(Ordering::Relaxed), 0);
    assert_eq!(ant_p2.leaks.load(Ordering::Relaxed), 0);
    assert_eq!(oai_b1.leaks.load(Ordering::Relaxed), 0);
    assert_eq!(resp_flaky.leaks.load(Ordering::Relaxed), 0);

    let _ = child.kill().await;
    p1_srv.abort();
    p2_srv.abort();
    oai_srv.abort();
    resp_srv.abort();
}

#[test]
fn matrix_c_complex_client_configs_byte_exact_restore() {
    let base = tempfile::tempdir().unwrap();
    // Non-ASCII Chinese characters + spaces in HOME and dotfiles paths.
    let home = base.path().join("配置 目录 测试").join("user home");
    let dotfiles = base.path().join("dotfiles 仓库");
    fs::create_dir_all(&home).unwrap();
    fs::create_dir_all(&dotfiles).unwrap();

    // 1. Commented CRLF TOML with custom model_provider.
    let codex_bytes = concat!(
        "# 用户自定义 Codex 配置 (中文注释)\r\n",
        "model = \"gpt-5\" # inline comment\r\n",
        "model_provider = \"custom-corp\"\r\n",
        "\r\n",
        "[model_providers.custom-corp]\r\n",
        "name = \"Corp Proxy\"\r\n",
        "base_url = \"https://corp.example/v1\"\r\n",
    )
    .as_bytes()
    .to_vec();
    let codex_dir = home.join(".codex");
    fs::create_dir_all(&codex_dir).unwrap();
    let codex_path = codex_dir.join("config.toml");
    #[cfg(unix)]
    let codex_target = {
        use std::os::unix::fs::{PermissionsExt, symlink};
        let real = dotfiles.join("codex config.toml");
        fs::write(&real, &codex_bytes).unwrap();
        fs::set_permissions(&real, fs::Permissions::from_mode(0o640)).unwrap();
        symlink(&real, &codex_path).unwrap();
        real
    };
    #[cfg(not(unix))]
    let codex_target = {
        fs::write(&codex_path, &codex_bytes).unwrap();
        codex_path.clone()
    };

    // 2. Claude settings JSON with UTF-8 values (symlinked + 0600 on Unix).
    let claude_bytes = format!(
        "{}\n",
        serde_json::to_string_pretty(&json!({"env": {"CUSTOM_VAR": "你好世界"}, "theme": "dark"}))
            .unwrap()
    )
    .into_bytes();
    let claude_dir = home.join(".claude");
    fs::create_dir_all(&claude_dir).unwrap();
    let claude_path = claude_dir.join("settings.json");
    #[cfg(unix)]
    let claude_target = {
        use std::os::unix::fs::{PermissionsExt, symlink};
        let real = dotfiles.join("claude-settings.json");
        fs::write(&real, &claude_bytes).unwrap();
        fs::set_permissions(&real, fs::Permissions::from_mode(0o600)).unwrap();
        symlink(&real, &claude_path).unwrap();
        real
    };
    #[cfg(not(unix))]
    let claude_target = {
        fs::write(&claude_path, &claude_bytes).unwrap();
        claude_path.clone()
    };

    // 3. Gemini .env with CRLF + comments + existing key.
    let gemini_dir = home.join(".gemini");
    fs::create_dir_all(&gemini_dir).unwrap();
    let gemini_env_path = gemini_dir.join(".env");
    let gemini_env_bytes =
        b"# Gemini comment\r\nGEMINI_API_KEY=real-user-key\r\nOTHER=1\r\n".to_vec();
    fs::write(&gemini_env_path, &gemini_env_bytes).unwrap();
    let gemini_settings_path = gemini_dir.join("settings.json");
    let gemini_settings_bytes = b"{\"theme\": \"Default\"}\n".to_vec();
    fs::write(&gemini_settings_path, &gemini_settings_bytes).unwrap();

    // 4. Read-only OpenCode config.
    let opencode_dir = home.join(".config").join("opencode");
    fs::create_dir_all(&opencode_dir).unwrap();
    let opencode_path = opencode_dir.join("opencode.json");
    let opencode_bytes = b"{\"model\": \"anthropic/claude-sonnet-4-6\"}\n".to_vec();
    fs::write(&opencode_path, &opencode_bytes).unwrap();
    let mut ro_perms = fs::metadata(&opencode_path).unwrap().permissions();
    ro_perms.set_readonly(true);
    fs::set_permissions(&opencode_path, ro_perms).unwrap();

    let listen = format!("127.0.0.1:{}", free_port());
    let env_extra = [("MAGPIE_RUST_LISTEN", listen.as_str())];

    // c1: Read-only OpenCode must fail cleanly without corrupting file or creating backups.
    let ro_out = cli_cmd(&home, &["connect", "opencode"], &env_extra)
        .output()
        .unwrap();
    assert!(!ro_out.status.success(), "read-only connect must fail");
    assert_eq!(
        sha256_hex(&fs::read(&opencode_path).unwrap()),
        sha256_hex(&opencode_bytes)
    );
    assert!(!PathBuf::from(format!("{}.magpie-rust.bak", opencode_path.display())).exists());
    assert!(!PathBuf::from(format!("{}.magpie-rust.json", opencode_path.display())).exists());

    // c2: Concurrent connect across codex, claude, gemini (6 parallel processes).
    let mut children: Vec<_> = ["codex", "codex", "claude", "claude", "gemini", "gemini"]
        .into_iter()
        .map(|c| {
            cli_cmd(&home, &["connect", c], &env_extra)
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .unwrap()
        })
        .collect();
    for ch in &mut children {
        let st = ch.wait().unwrap();
        assert!(st.success(), "concurrent connect failed: {st}");
    }

    let codex_connected = fs::read(&codex_target).unwrap();
    let codex_connected_str = String::from_utf8(codex_connected).unwrap();
    assert!(codex_connected_str.contains("\r\n"));
    assert_eq!(codex_connected_str.as_bytes(), codex_bytes);
    let profile = codex_dir.join("magpie-rust.config.toml");
    assert!(
        fs::read_to_string(&profile)
            .unwrap()
            .contains("[model_providers.magpie-rust]")
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert!(
            fs::symlink_metadata(&codex_path)
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert!(
            fs::symlink_metadata(&claude_path)
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert_eq!(
            fs::metadata(&codex_target).unwrap().permissions().mode() & 0o777,
            0o640
        );
        assert_eq!(
            fs::metadata(&claude_target).unwrap().permissions().mode() & 0o777,
            0o600
        );
    }

    // c3: Concurrent disconnect -> exact byte-for-byte SHA-256 restoration & zero leftover sidecars.
    let mut dchildren: Vec<_> = ["codex", "codex", "claude", "claude", "gemini", "gemini"]
        .into_iter()
        .map(|c| {
            cli_cmd(&home, &["disconnect", c], &env_extra)
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .unwrap()
        })
        .collect();
    for ch in &mut dchildren {
        let st = ch.wait().unwrap();
        assert!(st.success(), "concurrent disconnect failed: {st}");
    }

    assert!(!profile.exists());
    assert_eq!(
        sha256_hex(&fs::read(&codex_target).unwrap()),
        sha256_hex(&codex_bytes),
        "codex config must restore byte-for-byte including CRLF and comments"
    );
    assert_eq!(
        sha256_hex(&fs::read(&claude_target).unwrap()),
        sha256_hex(&claude_bytes),
        "claude config must restore byte-for-byte"
    );
    assert_eq!(
        sha256_hex(&fs::read(&gemini_env_path).unwrap()),
        sha256_hex(&gemini_env_bytes),
        "gemini .env must restore byte-for-byte including CRLF"
    );
    assert_eq!(
        sha256_hex(&fs::read(&gemini_settings_path).unwrap()),
        sha256_hex(&gemini_settings_bytes),
        "gemini settings must restore byte-for-byte"
    );
    for p in [
        &codex_path,
        &claude_path,
        &gemini_env_path,
        &gemini_settings_path,
    ] {
        assert!(!PathBuf::from(format!("{}.magpie-rust.bak", p.display())).exists());
        assert!(!PathBuf::from(format!("{}.magpie-rust.json", p.display())).exists());
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert!(
            fs::symlink_metadata(&codex_path)
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert!(
            fs::symlink_metadata(&claude_path)
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert_eq!(
            fs::metadata(&codex_target).unwrap().permissions().mode() & 0o777,
            0o640
        );
        assert_eq!(
            fs::metadata(&claude_target).unwrap().permissions().mode() & 0o777,
            0o600
        );
    }

    // Make read-only file writable before tempdir cleanup on Windows.
    let mut rw_perms = fs::metadata(&opencode_path).unwrap().permissions();
    #[allow(clippy::permissions_set_readonly_false)]
    rw_perms.set_readonly(false);
    let _ = fs::set_permissions(&opencode_path, rw_perms);
}
