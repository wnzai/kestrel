use std::{
    net::SocketAddr,
    path::Path,
    process::{Command, Stdio},
    sync::{Arc, Mutex},
    time::Duration,
};

use axum::{
    Json, Router,
    body::Body,
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::post,
};
use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, BufReader};

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_magpie-rust")
}

fn run_cli(home: &Path, args: &[&str], envs: &[(&str, &str)]) -> std::process::Output {
    let mut cmd = Command::new(bin());
    cmd.args(args)
        .env("HOME", home)
        .env("USERPROFILE", home)
        .env("XDG_CONFIG_HOME", home.join(".config"))
        .env_remove("MAGPIE_RUST_CONFIG")
        .env_remove("MAGPIE_RUST_HOME")
        .env_remove("MAGPIE_RUST_UPSTREAM")
        .env_remove("MAGPIE_RUST_LISTEN")
        .env_remove("MAGPIE_RUST_PRIVACY");
    for (k, v) in envs {
        cmd.env(k, v);
    }
    cmd.output().expect("run magpie-rust")
}

fn run_ok(home: &Path, args: &[&str], envs: &[(&str, &str)]) -> String {
    let out = run_cli(home, args, envs);
    assert!(
        out.status.success(),
        "magpie-rust {args:?} failed:\nstdout: {}\nstderr: {}",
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
    async fn start(home: &Path, envs: &[(&str, &str)]) -> Self {
        let mut cmd = tokio::process::Command::new(bin());
        cmd.args(["serve", "--listen", "127.0.0.1:0"])
            .env("HOME", home)
            .env("USERPROFILE", home)
            .env("XDG_CONFIG_HOME", home.join(".config"))
            .env_remove("MAGPIE_RUST_CONFIG")
            .env_remove("MAGPIE_RUST_HOME")
            .env_remove("MAGPIE_RUST_UPSTREAM")
            .env_remove("MAGPIE_RUST_LISTEN")
            .env_remove("MAGPIE_RUST_PRIVACY")
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .kill_on_drop(true);
        for (k, v) in envs {
            cmd.env(k, v);
        }
        let mut child = cmd.spawn().expect("spawn gateway");
        let stderr = child.stderr.take().unwrap();
        let mut lines = BufReader::new(stderr).lines();
        let addr = tokio::time::timeout(Duration::from_secs(5), async {
            while let Ok(Some(line)) = lines.next_line().await {
                if let Ok(v) = serde_json::from_str::<Value>(&line)
                    && v["event"] == "listening"
                    && let Some(a) = v["address"].as_str()
                {
                    return a.parse::<SocketAddr>().unwrap();
                }
            }
            panic!("gateway exited before listening");
        })
        .await
        .expect("gateway startup timed out");
        tokio::spawn(async move { while let Ok(Some(_)) = lines.next_line().await {} });
        Self { addr, child }
    }
}

impl Drop for RunningGateway {
    fn drop(&mut self) {
        let _ = self.child.start_kill();
    }
}

fn free_loopback_addr() -> SocketAddr {
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    l.local_addr().unwrap()
}

#[test]
fn help_is_streamlined_and_grouped_and_aliases_hint_new_commands() {
    let home = tempfile::tempdir().unwrap();
    let help = run_ok(home.path(), &["--help"], &[]);
    for heading in ["Start:", "Routing:", "Observe:"] {
        assert!(help.contains(heading), "missing heading {heading}:\n{help}");
    }
    for main_cmd in [
        "setup", "up", "down", "provider", "group", "claude", "codex", "opencode", "gemini", "use",
        "save", "privacy", "price", "status", "doctor", "quota",
    ] {
        assert!(
            help.contains(main_cmd),
            "missing main command {main_cmd}:\n{help}"
        );
    }
    // Hidden aliases should not appear as top-level command lines in main --help.
    for hidden in [
        "  init ",
        "  configure ",
        "  connect ",
        "  disconnect ",
        "  profile ",
    ] {
        assert!(
            !help.contains(hidden),
            "hidden alias {hidden:?} leaked into main --help:\n{help}"
        );
    }

    // Hidden aliases still work and print a tip to stderr.
    let init_out = run_cli(
        home.path(),
        &["init", "--upstream", "http://127.0.0.1:9999"],
        &[],
    );
    assert!(init_out.status.success());
    let init_err = String::from_utf8_lossy(&init_out.stderr);
    assert!(init_err.contains("magpie-rust setup"), "stderr={init_err}");

    let conn_out = run_cli(home.path(), &["connect", "claude"], &[]);
    assert!(conn_out.status.success());
    let conn_err = String::from_utf8_lossy(&conn_out.stderr);
    assert!(conn_err.contains("magpie-rust setup"), "stderr={conn_err}");

    // Actionable error on missing provider
    let bad_prov = run_cli(home.path(), &["provider", "show", "nope"], &[]);
    assert!(!bad_prov.status.success());
    let bad_err = String::from_utf8_lossy(&bad_prov.stderr);
    assert!(bad_err.contains("magpie-rust provider list"), "{bad_err}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn setup_wizard_yes_mode_configures_starts_and_smoke_tests() {
    let home = tempfile::tempdir().unwrap();
    let seen = Arc::new(Mutex::new(Vec::<Value>::new()));
    let seen_c = Arc::clone(&seen);
    let mock_app = Router::new().route(
        "/v1/messages",
        post(move |Json(body): Json<Value>| {
            let seen_c = Arc::clone(&seen_c);
            async move {
                seen_c.lock().unwrap().push(body);
                Json(json!({
                    "id": "msg_setup_1",
                    "type": "message",
                    "role": "assistant",
                    "model": "claude-opus-5-5",
                    "content": [{"type": "text", "text": "OK"}],
                    "stop_reason": "end_turn",
                    "usage": {"input_tokens": 10, "output_tokens": 2}
                }))
            }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let mock_addr = listener.local_addr().unwrap();
    let server = tokio::spawn(async move {
        axum::serve(listener, mock_app).await.unwrap();
    });

    let listen = free_loopback_addr();
    let listen_str = listen.to_string();
    let base_url = format!("http://{mock_addr}");
    let out = run_ok(
        home.path(),
        &[
            "setup",
            "--yes",
            "--provider",
            "mock-claude",
            "--protocol",
            "anthropic",
            "--base-url",
            &base_url,
            "--api-key-env",
            "MOCK_SETUP_KEY",
            "--model",
            "claude-opus-5-5",
            "--agent",
            "claude",
            "--listen",
            &listen_str,
        ],
        &[("MOCK_SETUP_KEY", "sk-ant-mock-setup-key-1234567890")],
    );

    // Tear down background gateway before assertions so we never leak a process.
    let _ = run_cli(
        home.path(),
        &["down"],
        &[("MAGPIE_RUST_LISTEN", &listen_str)],
    );
    server.abort();

    assert!(
        out.contains("Test passed (HTTP 200"),
        "setup output:\n{out}"
    );
    assert!(out.contains("Next steps:"), "setup output:\n{out}");
    assert!(out.contains("1."), "setup output:\n{out}");
    assert!(out.contains("2."), "setup output:\n{out}");
    assert!(out.contains("3."), "setup output:\n{out}");
    assert_eq!(seen.lock().unwrap().len(), 1);
    assert_eq!(seen.lock().unwrap()[0]["model"], "claude-opus-5-5");

    // Verify lossless client wiring happened.
    assert!(home.path().join(".claude/settings.json").is_file());
    assert!(
        home.path()
            .join(".claude/settings.json.magpie-rust.bak")
            .is_file()
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn setup_wizard_interactive_stdin_creates_group_and_smoke_tests() {
    use std::io::Write;
    let home = tempfile::tempdir().unwrap();
    let mock_app = Router::new().route(
        "/v1/chat/completions",
        post(move |Json(body): Json<Value>| async move {
            Json(json!({
                "id": "chatcmpl_inter",
                "object": "chat.completion",
                "model": body["model"],
                "choices": [{"index":0,"message":{"role":"assistant","content":"OK"},"finish_reason":"stop"}],
                "usage": {"prompt_tokens": 8, "completion_tokens": 2}
            }))
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let mock_addr = listener.local_addr().unwrap();
    let server = tokio::spawn(async move {
        axum::serve(listener, mock_app).await.unwrap();
    });

    let listen = free_loopback_addr();
    let listen_str = listen.to_string();
    let base_url = format!("http://{mock_addr}");
    // Interactive answers:
    // 1. Provider -> 9 (custom)
    // 2. Custom name -> my-local
    // 3. Protocol -> openai
    // 4. Base URL -> http://<mock_addr>
    // 5. (loopback -> no key prompt)
    // 6. Model -> deepseek-v4
    // 7. Routing mode -> 2 (group)
    // 8. Group name -> my-pool
    // 9. Strategy -> usage
    // 10. Backup targets -> (blank)
    // 11. Agents -> claude
    let answers =
        format!("9\nmy-local\nopenai\n{base_url}\ndeepseek-v4\n2\nmy-pool\nusage\n\nclaude\n");
    let mut child = Command::new(bin())
        .args(["setup", "--listen", &listen_str])
        .env("HOME", home.path())
        .env("USERPROFILE", home.path())
        .env("XDG_CONFIG_HOME", home.path().join(".config"))
        .env_remove("MAGPIE_RUST_CONFIG")
        .env_remove("MAGPIE_RUST_HOME")
        .env_remove("MAGPIE_RUST_UPSTREAM")
        .env_remove("MAGPIE_RUST_LISTEN")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn interactive setup");
    child
        .stdin
        .take()
        .unwrap()
        .write_all(answers.as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    let _ = run_cli(
        home.path(),
        &["down"],
        &[("MAGPIE_RUST_LISTEN", &listen_str)],
    );
    server.abort();

    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "stdout:\n{stdout}\nstderr:\n{stderr}");
    assert!(stdout.contains("group/my-pool"), "stdout:\n{stdout}");
    assert!(
        stdout.contains("Test passed (HTTP 200"),
        "stdout:\n{stdout}"
    );
    assert!(stdout.contains("Next steps:"), "stdout:\n{stdout}");

    let groups = run_ok(home.path(), &["group", "list", "--json"], &[]);
    let groups_json: Value = serde_json::from_str(&groups).unwrap();
    assert_eq!(groups_json[0]["name"], "my-pool");
    assert_eq!(groups_json[0]["strategy"], "usage");
}

#[tokio::test]
async fn privacy_redacts_and_restores_json_sse_and_cross_protocol_without_disk_leaks() {
    let home = tempfile::tempdir().unwrap();
    let recorded_anthropic = Arc::new(Mutex::new(Vec::<Value>::new()));
    let recorded_openai = Arc::new(Mutex::new(Vec::<Value>::new()));

    // Mock Anthropic upstream: echoes back the prompt text (which contains placeholders!)
    // in either JSON or split-chunk SSE (including a tool_use input_json_delta).
    let rec_a = Arc::clone(&recorded_anthropic);
    let anthropic_app = Router::new().route(
        "/v1/messages",
        post(move |Json(body): Json<Value>| {
            let rec_a = Arc::clone(&rec_a);
            async move {
                rec_a.lock().unwrap().push(body.clone());
                let user_text = body["messages"][0]["content"]
                    .as_str()
                    .unwrap_or_default()
                    .to_owned();
                let streaming = body["stream"].as_bool() == Some(true);
                if streaming {
                    // Split the echoed text every 5 chars so placeholders cross SSE chunk boundaries!
                    let chars: Vec<char> = user_text.chars().collect();
                    let mut events = Vec::new();
                    events.push(format!(
                        "event: message_start\ndata: {}\n\n",
                        json!({"type":"message_start","message":{"id":"msg_s1","type":"message","role":"assistant","model":"claude-opus-5-5","content":[],"usage":{"input_tokens":40,"output_tokens":1}}})
                    ));
                    events.push(
                        "event: content_block_start\ndata: {\"type\":\"content_block_start\",\"index\":0,\"content_block\":{\"type\":\"text\",\"text\":\"\"}}\n\n"
                            .to_owned(),
                    );
                    for chunk in chars.chunks(5) {
                        let piece: String = chunk.iter().collect();
                        events.push(format!(
                            "event: content_block_delta\ndata: {}\n\n",
                            json!({"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":piece}})
                        ));
                    }
                    events.push(
                        "event: content_block_stop\ndata: {\"type\":\"content_block_stop\",\"index\":0}\n\n"
                            .to_owned(),
                    );
                    // Also stream a tool_use input_json_delta containing the placeholder!
                    events.push(
                        "event: content_block_start\ndata: {\"type\":\"content_block_start\",\"index\":1,\"content_block\":{\"type\":\"tool_use\",\"id\":\"toolu_1\",\"name\":\"save\",\"input\":{}}}\n\n"
                            .to_owned(),
                    );
                    let tool_arg_json = json!({"payload": user_text}).to_string();
                    let tchars: Vec<char> = tool_arg_json.chars().collect();
                    for chunk in tchars.chunks(6) {
                        let piece: String = chunk.iter().collect();
                        events.push(format!(
                            "event: content_block_delta\ndata: {}\n\n",
                            json!({"type":"content_block_delta","index":1,"delta":{"type":"input_json_delta","partial_json":piece}})
                        ));
                    }
                    events.push(
                        "event: content_block_stop\ndata: {\"type\":\"content_block_stop\",\"index\":1}\n\n"
                            .to_owned(),
                    );
                    events.push(
                        "event: message_delta\ndata: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"tool_use\"},\"usage\":{\"output_tokens\":25}}\n\n"
                            .to_owned(),
                    );
                    events.push("event: message_stop\ndata: {\"type\":\"message_stop\"}\n\n".to_owned());
                    let stream = futures_util::stream::iter(
                        events
                            .into_iter()
                            .map(|s| Ok::<_, std::io::Error>(axum::body::Bytes::from(s))),
                    );
                    Response::builder()
                        .status(StatusCode::OK)
                        .header("content-type", "text/event-stream")
                        .body(Body::from_stream(stream))
                        .unwrap()
                } else {
                    Json(json!({
                        "id": "msg_j1",
                        "type": "message",
                        "role": "assistant",
                        "model": "claude-opus-5-5",
                        "content": [
                            {"type": "text", "text": user_text},
                            {"type": "tool_use", "id": "toolu_j1", "name": "send", "input": {"body": user_text}}
                        ],
                        "stop_reason": "tool_use",
                        "usage": {"input_tokens": 100, "output_tokens": 50}
                    }))
                    .into_response()
                }
            }
        }),
    );

    // Mock OpenAI upstream for cross-protocol (Anthropic /v1/messages -> OpenAI /v1/chat/completions)
    let rec_o = Arc::clone(&recorded_openai);
    let openai_app = Router::new().route(
        "/v1/chat/completions",
        post(move |Json(body): Json<Value>| {
            let rec_o = Arc::clone(&rec_o);
            async move {
                rec_o.lock().unwrap().push(body.clone());
                let user_text = body["messages"][0]["content"]
                    .as_str()
                    .unwrap_or_default()
                    .to_owned();
                let streaming = body["stream"].as_bool() == Some(true);
                if streaming {
                    let chars: Vec<char> = user_text.chars().collect();
                    let mut events = Vec::new();
                    for chunk in chars.chunks(4) {
                        let piece: String = chunk.iter().collect();
                        events.push(format!(
                            "data: {}\n\n",
                            json!({"id":"chatcmpl_1","object":"chat.completion.chunk","model":"gpt-5.5","choices":[{"index":0,"delta":{"content":piece},"finish_reason":null}]})
                        ));
                    }
                    events.push(format!(
                        "data: {}\n\n",
                        json!({"id":"chatcmpl_1","object":"chat.completion.chunk","model":"gpt-5.5","choices":[{"index":0,"delta":{},"finish_reason":"stop"}],"usage":{"prompt_tokens":30,"completion_tokens":15}})
                    ));
                    events.push("data: [DONE]\n\n".to_owned());
                    let stream = futures_util::stream::iter(
                        events
                            .into_iter()
                            .map(|s| Ok::<_, std::io::Error>(axum::body::Bytes::from(s))),
                    );
                    Response::builder()
                        .status(StatusCode::OK)
                        .header("content-type", "text/event-stream")
                        .body(Body::from_stream(stream))
                        .unwrap()
                } else {
                    Json(json!({
                        "id": "chatcmpl_j1",
                        "object": "chat.completion",
                        "model": "gpt-5.5",
                        "choices": [{
                            "index": 0,
                            "message": {
                                "role": "assistant",
                                "content": user_text,
                                "tool_calls": [{
                                    "id": "call_1",
                                    "type": "function",
                                    "function": {
                                        "name": "store",
                                        "arguments": json!({"secret": user_text}).to_string()
                                    }
                                }]
                            },
                            "finish_reason": "tool_calls"
                        }],
                        "usage": {"prompt_tokens": 50, "completion_tokens": 20}
                    }))
                    .into_response()
                }
            }
        }),
    );

    let l_ant = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let ant_addr = l_ant.local_addr().unwrap();
    let s_ant = tokio::spawn(async move { axum::serve(l_ant, anthropic_app).await.unwrap() });

    let l_oa = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let oa_addr = l_oa.local_addr().unwrap();
    let s_oa = tokio::spawn(async move { axum::serve(l_oa, openai_app).await.unwrap() });

    run_ok(
        home.path(),
        &[
            "provider",
            "add",
            "ant",
            "--protocol",
            "anthropic",
            "--base-url",
            &format!("http://{ant_addr}"),
            "--api-key",
            "ant-upstream-key",
        ],
        &[],
    );
    run_ok(
        home.path(),
        &[
            "provider",
            "add",
            "oa",
            "--protocol",
            "openai",
            "--base-url",
            &format!("http://{oa_addr}"),
            "--api-key",
            "oa-upstream-key",
        ],
        &[],
    );

    // Default privacy is OFF.
    let status_off = run_ok(home.path(), &["privacy", "status", "--json"], &[]);
    let status_off_json: Value = serde_json::from_str(&status_off).unwrap();
    assert_eq!(status_off_json["enabled"], false);

    // Enable privacy.
    run_ok(home.path(), &["privacy", "on"], &[]);

    let gw = RunningGateway::start(home.path(), &[]).await;
    let client = reqwest::Client::new();

    let fake_key = "sk-ant-api03-99887766554433221100aabbccddeeff";
    let fake_email = "privacy.tester@example.com";
    let fake_card = "4111-1111-1111-1111";
    let fake_id = "11010519491231002X";
    let prompt = format!("key={fake_key} mail={fake_email} card={fake_card} id={fake_id}");

    // 1) Native JSON (Anthropic)
    let r1: Value = client
        .post(format!("http://{}/v1/messages", gw.addr))
        .header("x-api-key", "client-dummy")
        .header("anthropic-version", "2023-06-01")
        .json(&json!({
            "model": "ant/claude-opus-5-5",
            "max_tokens": 64,
            "messages": [{"role": "user", "content": prompt}]
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(r1["content"][0]["text"], prompt);
    assert_eq!(r1["content"][1]["input"]["body"], prompt);

    let upstream_prompt_1 = recorded_anthropic.lock().unwrap()[0]["messages"][0]["content"]
        .as_str()
        .unwrap()
        .to_owned();
    for secret in [fake_key, fake_email, fake_card, fake_id] {
        assert!(
            !upstream_prompt_1.contains(secret),
            "leaked {secret}: {upstream_prompt_1}"
        );
    }
    assert!(upstream_prompt_1.contains("{{API_KEY_"));
    assert!(upstream_prompt_1.contains("{{EMAIL_"));
    assert!(upstream_prompt_1.contains("{{CARD_"));
    assert!(upstream_prompt_1.contains("{{ID_NUMBER_"));

    // 2) Native SSE (Anthropic) with split chunks + tool_use input_json_delta
    let r2_text = client
        .post(format!("http://{}/v1/messages", gw.addr))
        .header("x-api-key", "client-dummy")
        .header("anthropic-version", "2023-06-01")
        .json(&json!({
            "model": "ant/claude-opus-5-5",
            "max_tokens": 64,
            "stream": true,
            "messages": [{"role": "user", "content": prompt}]
        }))
        .send()
        .await
        .unwrap()
        .text()
        .await
        .unwrap();

    // Prompt cache check: second request sent the EXACT same placeholders upstream!
    let upstream_prompt_2 = recorded_anthropic.lock().unwrap()[1]["messages"][0]["content"]
        .as_str()
        .unwrap()
        .to_owned();
    assert_eq!(
        upstream_prompt_1, upstream_prompt_2,
        "placeholders must be stable across requests to preserve prompt cache"
    );

    let mut sse_text = String::new();
    let mut sse_tool_json = String::new();
    for line in r2_text.lines() {
        if let Some(d) = line.strip_prefix("data: ")
            && let Ok(v) = serde_json::from_str::<Value>(d)
            && v["type"] == "content_block_delta"
        {
            if let Some(t) = v["delta"]["text"].as_str() {
                sse_text.push_str(t);
            }
            if let Some(j) = v["delta"]["partial_json"].as_str() {
                sse_tool_json.push_str(j);
            }
        }
    }
    assert_eq!(sse_text, prompt, "SSE text must restore all placeholders");
    let tool_parsed: Value = serde_json::from_str(&sse_tool_json).expect("valid tool JSON");
    assert_eq!(tool_parsed["payload"], prompt);

    // 3) Cross-protocol (Anthropic /v1/messages -> OpenAI /v1/chat/completions): JSON + SSE
    let r3: Value = client
        .post(format!("http://{}/v1/messages", gw.addr))
        .header("x-api-key", "client-dummy")
        .header("anthropic-version", "2023-06-01")
        .json(&json!({
            "model": "oa/gpt-5.5",
            "max_tokens": 64,
            "messages": [{"role": "user", "content": prompt}]
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(r3["content"][0]["text"], prompt);
    assert_eq!(r3["content"][1]["input"]["secret"], prompt);

    let upstream_oa_prompt = recorded_openai.lock().unwrap()[0]["messages"][0]["content"]
        .as_str()
        .unwrap()
        .to_owned();
    assert_eq!(
        upstream_oa_prompt, upstream_prompt_1,
        "cross-protocol upstream must receive the exact same placeholders"
    );

    let r4_text = client
        .post(format!("http://{}/v1/messages", gw.addr))
        .header("x-api-key", "client-dummy")
        .header("anthropic-version", "2023-06-01")
        .json(&json!({
            "model": "oa/gpt-5.5",
            "max_tokens": 64,
            "stream": true,
            "messages": [{"role": "user", "content": prompt}]
        }))
        .send()
        .await
        .unwrap()
        .text()
        .await
        .unwrap();
    let mut bridge_sse_text = String::new();
    for line in r4_text.lines() {
        if let Some(d) = line.strip_prefix("data: ")
            && let Ok(v) = serde_json::from_str::<Value>(d)
            && v["type"] == "content_block_delta"
            && let Some(t) = v["delta"]["text"].as_str()
        {
            bridge_sse_text.push_str(t);
        }
    }
    assert_eq!(bridge_sse_text, prompt);

    // 4) Check status & quota show session redaction counts AND zero secrets leaked to disk or /api/status!
    let listen_str = gw.addr.to_string();
    let status_out = run_ok(
        home.path(),
        &["status"],
        &[("MAGPIE_RUST_LISTEN", &listen_str)],
    );
    assert!(status_out.contains("redacted"), "status:\n{status_out}");

    let quota_json_str = run_ok(
        home.path(),
        &["quota", "--json"],
        &[("MAGPIE_RUST_LISTEN", &listen_str)],
    );
    let quota_json: Value = serde_json::from_str(&quota_json_str).unwrap();
    assert_eq!(quota_json["privacy"]["enabled"], true);
    assert!(
        quota_json["privacy"]["redacted_count"].as_u64().unwrap() >= 16,
        "quota privacy={}",
        quota_json["privacy"]
    );
    assert!(quota_json["privacy"]["restored_count"].as_u64().unwrap() >= 16);

    // Verify raw secrets never touch disk anywhere under HOME!
    for file in ["magpie.json", "usage.jsonl", "usage-state.json"] {
        let p = home.path().join(".config/magpie-rust").join(file);
        if let Ok(content) = std::fs::read_to_string(&p) {
            for secret in [fake_key, fake_email, fake_card, fake_id] {
                assert!(
                    !content.contains(secret),
                    "secret {secret} leaked to {file}"
                );
            }
        }
    }
    assert!(!quota_json_str.contains(fake_key));
    assert!(!quota_json_str.contains(fake_email));

    drop(gw);
    s_ant.abort();
    s_oa.abort();
}

#[tokio::test]
async fn pricing_builtin_override_and_usage_routing_strategy() {
    let home = tempfile::tempdir().unwrap();
    let p1_hits = Arc::new(Mutex::new(0u64));
    let p2_hits = Arc::new(Mutex::new(0u64));

    // p1 reports 5,000 input + 1,000 output tokens (6,000 total) per request.
    let p1_h = Arc::clone(&p1_hits);
    let p1_app = Router::new().route(
        "/v1/chat/completions",
        post(move |_headers: HeaderMap, Json(body): Json<Value>| {
            let p1_h = Arc::clone(&p1_h);
            async move {
                *p1_h.lock().unwrap() += 1;
                Json(json!({
                    "id": "c_p1",
                    "object": "chat.completion",
                    "model": body["model"],
                    "choices": [{"index":0,"message":{"role":"assistant","content":"from-p1"},"finish_reason":"stop"}],
                    "usage": {"prompt_tokens": 5000, "completion_tokens": 1000}
                }))
            }
        }),
    );

    // p2 reports 1,500 input + 500 output tokens (2,000 total) on calls 1 & 2,
    // then 4,000 + 2,000 (6,000) on call 3.
    let p2_h = Arc::clone(&p2_hits);
    let p2_app = Router::new().route(
        "/v1/chat/completions",
        post(move |_headers: HeaderMap, Json(body): Json<Value>| {
            let p2_h = Arc::clone(&p2_h);
            async move {
                let n = {
                    let mut g = p2_h.lock().unwrap();
                    *g += 1;
                    *g
                };
                let (pt, ct) = if n <= 2 { (1500, 500) } else { (4000, 2000) };
                Json(json!({
                    "id": "c_p2",
                    "object": "chat.completion",
                    "model": body["model"],
                    "choices": [{"index":0,"message":{"role":"assistant","content":"from-p2"},"finish_reason":"stop"}],
                    "usage": {"prompt_tokens": pt, "completion_tokens": ct}
                }))
            }
        }),
    );

    let l1 = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let a1 = l1.local_addr().unwrap();
    let s1 = tokio::spawn(async move { axum::serve(l1, p1_app).await.unwrap() });

    let l2 = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let a2 = l2.local_addr().unwrap();
    let s2 = tokio::spawn(async move { axum::serve(l2, p2_app).await.unwrap() });

    run_ok(
        home.path(),
        &[
            "provider",
            "add",
            "p1",
            "--protocol",
            "openai",
            "--base-url",
            &format!("http://{a1}"),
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
            "openai",
            "--base-url",
            &format!("http://{a2}"),
            "--api-key",
            "k2",
        ],
        &[],
    );
    // Override price for p2/custom-m to $2/M input, $8/M output.
    run_ok(
        home.path(),
        &[
            "price",
            "set",
            "p2/custom-m",
            "--input",
            "2.0",
            "--output",
            "8.0",
        ],
        &[],
    );
    let price_list = run_ok(home.path(), &["price", "list"], &[]);
    assert!(price_list.contains("p2/custom-m"), "{price_list}");
    assert!(price_list.contains("anthropic.com/pricing"), "{price_list}");

    run_ok(
        home.path(),
        &[
            "group",
            "add",
            "balanced",
            "models=p1/gpt-5.5,p2/custom-m",
            "routing=usage",
        ],
        &[],
    );

    let gw = RunningGateway::start(home.path(), &[]).await;
    let client = reqwest::Client::new();
    let mut routed = Vec::new();
    for i in 0..5 {
        let resp = client
            .post(format!("http://{}/v1/chat/completions", gw.addr))
            .header("authorization", "Bearer dummy")
            .json(&json!({
                "model": "group/balanced",
                "messages": [{"role": "user", "content": format!("msg-{i}")}]
            }))
            .send()
            .await
            .unwrap();
        let prov = resp
            .headers()
            .get("x-magpie-provider")
            .unwrap()
            .to_str()
            .unwrap()
            .to_owned();
        let _body: Value = resp.json().await.unwrap();
        routed.push(prov);
    }

    // Trace expected least-used routing:
    // Req 0: p1=0, p2=0 -> picks p1 (p1 now 6000)
    // Req 1: p1=6000, p2=0 -> picks p2 (p2 now 2000)
    // Req 2: p1=6000, p2=2000 -> picks p2 (p2 now 4000)
    // Req 3: p1=6000, p2=4000 -> picks p2 (p2 now 10000)
    // Req 4: p1=6000, p2=10000 -> picks p1 (p1 now 12000)
    assert_eq!(routed, vec!["p1", "p2", "p2", "p2", "p1"]);

    // Verify quota costs:
    // p1/gpt-5.5 (built-in $2.50/M in, $10.00/M out): 2 * (5000*2.5 + 1000*10)/1e6 = 2 * 0.0225 = $0.045
    // p2/custom-m (override $2.00/M in, $8.00/M out): (7000*2 + 3000*8)/1e6 = 0.038
    // Total = $0.083
    let quota_json_str = run_ok(home.path(), &["quota", "--json"], &[]);
    let q: Value = serde_json::from_str(&quota_json_str).unwrap();
    let p1_cost = q["by_provider"]["p1"]["cost_usd"].as_f64().unwrap();
    let p2_cost = q["by_provider"]["p2"]["cost_usd"].as_f64().unwrap();
    let total_cost = q["totals"]["cost_usd"].as_f64().unwrap();
    let group_cost = q["by_group"]["balanced"]["cost_usd"].as_f64().unwrap();
    let agent_cost = q["by_agent"]["opencode"]["cost_usd"].as_f64().unwrap();

    assert!((p1_cost - 0.045).abs() < 1e-9, "p1_cost={p1_cost}");
    assert!((p2_cost - 0.038).abs() < 1e-9, "p2_cost={p2_cost}");
    assert!((total_cost - 0.083).abs() < 1e-9, "total_cost={total_cost}");
    assert!((group_cost - 0.083).abs() < 1e-9, "group_cost={group_cost}");
    assert!((agent_cost - 0.083).abs() < 1e-9, "agent_cost={agent_cost}");

    let quota_human = run_ok(home.path(), &["quota"], &[]);
    assert!(quota_human.contains("COST"), "{quota_human}");
    assert!(quota_human.contains("$0.0830"), "{quota_human}");

    drop(gw);
    s1.abort();
    s2.abort();
}
