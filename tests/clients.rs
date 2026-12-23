//! Replays requests captured from Claude Code 2.1.332, codex-cli 0.179.0, and
//! opencode 1.19.6 (see tests/fixtures/clients/README.md) through Kestrel to a
//! mock upstream, and checks that each streams back byte-for-byte.

use std::{
    process::Stdio,
    sync::{Arc, Mutex},
    time::Duration,
};

use axum::{
    Router,
    body::{Body, to_bytes},
    extract::Request,
    http::{HeaderMap, header},
    response::Response,
};
use futures_util::StreamExt;
use serde_json::Value;
use tokio::{
    io::{AsyncBufReadExt, BufReader},
    net::TcpListener,
    process::Command,
    time::timeout,
};

const CLIENTS: &[&str] = &["claude_code", "codex", "opencode"];
const TURNS: &[&str] = &["first", "tool_result"];

fn fixture(name: &str, extension: &str) -> Vec<u8> {
    let path = format!(
        "{}/tests/fixtures/clients/{name}.{extension}",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read(&path).unwrap_or_else(|err| panic!("{path}: {err}"))
}

/// Path and query, headers, and body of one request as the upstream saw it.
type Forwarded = (String, HeaderMap, Vec<u8>);

#[derive(Clone, Default)]
struct Seen(Arc<Mutex<Vec<Forwarded>>>);

#[tokio::test]
async fn real_client_requests_stream_through_unchanged() {
    let seen = Seen::default();
    let recorder = seen.clone();
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let upstream = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move {
        let app = Router::new().fallback(move |request: Request| {
            let recorder = recorder.clone();
            async move {
                let (parts, body) = request.into_parts();
                let body = to_bytes(body, 1 << 20).await.unwrap().to_vec();
                let request: Value = serde_json::from_slice(&body).unwrap();
                let turn = if body.windows(11).any(|w| w == b"tool_result")
                    || body.windows(20).any(|w| w == b"function_call_output")
                    || request["messages"]
                        .as_array()
                        .is_some_and(|m| m.iter().any(|m| m["role"] == "tool"))
                {
                    "tool_result"
                } else {
                    "first"
                };
                let client = match parts.uri.path() {
                    "/v1/messages" => "claude_code",
                    "/v1/responses" => "codex",
                    _ => "opencode",
                };
                let path = parts.uri.path_and_query().unwrap().to_string();
                recorder.0.lock().unwrap().push((path, parts.headers, body));
                // Split the stream into small chunks so events cross chunk boundaries.
                let events = fixture(&format!("{client}_{turn}"), "sse");
                let chunks: Vec<_> = events
                    .chunks(13)
                    .map(|c| Ok::<_, std::io::Error>(c.to_vec()))
                    .collect();
                Response::builder()
                    .header(header::CONTENT_TYPE, "text/event-stream")
                    .body(Body::from_stream(futures_util::stream::iter(chunks)))
                    .unwrap()
            }
        });
        axum::serve(listener, app).await.unwrap();
    });

    let mut process = Command::new(env!("CARGO_BIN_EXE_kestrel"));
    for (key, _) in std::env::vars() {
        if key.starts_with("KESTREL_") || key.starts_with("MAGPIE_RUST_") {
            process.env_remove(key);
        }
    }
    let mut process = process
        .env("KESTREL_CONFIG", "/nonexistent/kestrel.env")
        .args(["serve", "--listen", "127.0.0.1:0", "--upstream", &upstream])
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .unwrap();
    let mut events = BufReader::new(process.stderr.take().unwrap()).lines();
    let ready: Value = serde_json::from_str(
        &timeout(Duration::from_secs(5), events.next_line())
            .await
            .unwrap()
            .unwrap()
            .unwrap(),
    )
    .unwrap();
    let address = ready["address"].as_str().unwrap().to_owned();
    let mut usage = Vec::new();
    let http = reqwest::Client::builder().no_proxy().build().unwrap();

    for client in CLIENTS {
        for turn in TURNS {
            let name = format!("{client}_{turn}");
            let captured: Value = serde_json::from_slice(&fixture(&name, "json")).unwrap();
            let body = serde_json::to_vec(&captured["body"]).unwrap();
            let path = captured["path"].as_str().unwrap();
            let mut request = http
                .post(format!("http://{address}{path}"))
                .header("x-kestrel-task-id", format!("fixture-{client}"))
                .body(body.clone());
            for (key, value) in captured["headers"].as_object().unwrap() {
                request = request.header(key, value.as_str().unwrap());
            }
            // Each client's real auth style.
            request = match captured["auth"].as_str().unwrap() {
                "x-api-key" => request.header("x-api-key", "sk-ant-fixture"),
                _ => request.bearer_auth("sk-fixture"),
            };
            let response = request.send().await.unwrap();
            assert_eq!(response.status(), 200, "{name}");
            assert!(response.headers().contains_key("x-kestrel-task-requests"));
            let mut streamed = Vec::new();
            let mut stream = response.bytes_stream();
            while let Some(chunk) = stream.next().await {
                streamed.extend_from_slice(&chunk.unwrap_or_else(|err| panic!("{name}: {err}")));
            }
            assert_eq!(streamed, fixture(&name, "sse"), "{name} stream changed");
            loop {
                let line = timeout(Duration::from_secs(5), events.next_line())
                    .await
                    .unwrap()
                    .unwrap()
                    .unwrap();
                let event: Value = serde_json::from_str(&line).unwrap();
                if event["event"] == "response_usage" {
                    assert_eq!(event["complete"], true, "{name}");
                    usage.push((name.clone(), event["model_tokens"].clone()));
                    break;
                }
            }

            let (seen_path, headers, seen_body) = seen.0.lock().unwrap().pop().unwrap();
            assert_eq!(seen_path, path, "{name}");
            assert_eq!(seen_body, body, "{name} body changed");
            assert!(!headers.contains_key("x-kestrel-task-id"));
            match captured["auth"].as_str().unwrap() {
                "x-api-key" => {
                    assert_eq!(headers["x-api-key"], "sk-ant-fixture");
                    assert_eq!(headers["anthropic-version"], "2023-06-01");
                }
                _ => assert_eq!(headers[header::AUTHORIZATION], "Bearer sk-fixture"),
            }
        }
    }
    // Every client's stream reports input and output tokens, including
    // Anthropic's split between message_start and message_delta.
    for (name, tokens) in usage {
        assert!(tokens["input"].as_u64().is_some(), "{name}: {tokens}");
        assert!(tokens["output"].as_u64().is_some(), "{name}: {tokens}");
    }
}
