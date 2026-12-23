use std::{
    net::SocketAddr,
    process::Stdio,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};

use axum::{
    Json, Router,
    body::{Body, Bytes, to_bytes},
    extract::Request,
    http::{StatusCode, header},
    response::{IntoResponse, Response},
};
use futures_util::StreamExt;
use serde_json::{Value, json};
use tokio::{
    io::{AsyncBufReadExt, BufReader, Lines},
    net::TcpListener,
    process::{Child, ChildStderr, Command},
    task::JoinHandle,
    time::{sleep, timeout},
};

struct Gateway {
    address: SocketAddr,
    events: Lines<BufReader<ChildStderr>>,
    _process: Child,
    _upstream: Option<JoinHandle<()>>,
}

impl Gateway {
    async fn start(args: &[&str]) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let upstream = format!("http://{}/prefix", listener.local_addr().unwrap());
        let server = tokio::spawn(async move {
            axum::serve(listener, Router::new().fallback(mock))
                .await
                .unwrap();
        });
        let mut gateway = Self::start_with(&upstream, args).await;
        gateway._upstream = Some(server);
        gateway
    }

    async fn start_with(upstream: &str, args: &[&str]) -> Self {
        Self::launch(&["--upstream", upstream], args, &[]).await
    }

    async fn launch(upstream: &[&str], args: &[&str], env: &[(&str, &str)]) -> Self {
        let mut process = Command::new(env!("CARGO_BIN_EXE_kestrel"));
        // Exercise CLI defaults independently of settings in the caller's shell.
        for (key, _) in std::env::vars() {
            if key.starts_with("KESTREL_") || key.starts_with("MAGPIE_RUST_") {
                process.env_remove(key);
            }
        }
        // Never pick up the developer's real config file, and never fight over port 8787.
        process.env("KESTREL_CONFIG", "/nonexistent/kestrel.env");
        let listen: &[&str] = if args.contains(&"--listen") {
            &[]
        } else {
            &["--listen", "127.0.0.1:0"]
        };
        let mut process = process
            .arg("serve")
            .args(upstream)
            .args(listen)
            .args(args)
            .envs(env.iter().copied())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .unwrap();
        let mut events = BufReader::new(process.stderr.take().unwrap()).lines();
        let ready = next_event(&mut events).await;
        assert_eq!(ready["event"], "listening");
        Self {
            address: ready["address"].as_str().unwrap().parse().unwrap(),
            events,
            _process: process,
            _upstream: None,
        }
    }

    fn url(&self, path: &str) -> String {
        format!("http://{}{path}", self.address)
    }
}

impl Drop for Gateway {
    fn drop(&mut self) {
        if let Some(upstream) = &self._upstream {
            upstream.abort();
        }
    }
}

async fn next_event(events: &mut Lines<BufReader<ChildStderr>>) -> Value {
    let line = timeout(Duration::from_secs(5), events.next_line())
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    serde_json::from_str(&line).unwrap_or_else(|err| panic!("{err}: {line}"))
}

async fn event_kind(events: &mut Lines<BufReader<ChildStderr>>, kind: &str) -> Value {
    loop {
        let event = next_event(events).await;
        if event["event"] == kind {
            return event;
        }
    }
}

const SSE_FIRST: &str = ": mock\r\nevent: message\r\ndata: {\"choices\":[{\"index\":0,\r\ndata: \"delta\":{\"tool_calls\":[{\"id\":\"call_1\"}]}}]}\r\n\r\n";
const SSE_FINISH: &str = "data: {\"choices\":[{\"index\":0,\"finish_reason\":\"tool_calls\"}]}\n\n";
const SSE_DONE: &str = "data: [DONE]\r\r";

const USAGE_JSON: &str = r#"{"choices":[{"message":{"content":"private model text"}}],"usage":{"prompt_tokens":9,"completion_tokens":4,"total_tokens":13}}"#;
const USAGE_SSE: &str = concat!(
    "data: {\"choices\":[{\"delta\":{\"content\":\"private model text\"}}],\"usage\":null}\n\n",
    "data: {\"choices\":[],\"usage\":{\"prompt_tokens\":3,\"completion_tokens\":2,\"total_tokens\":5}}\n\n",
    "data: {\"choices\":[],\"usage\":{\"prompt_tokens\":3,\"completion_tokens\":2,\"total_tokens\":5}}\n\n",
    "data: [DONE]\n\n",
);

async fn mock(request: Request) -> Response {
    assert!(!request.headers().contains_key("x-kestrel-task-id"));
    match request.uri().path() {
        "/prefix/v1/chat/completions" => {
            let (parts, body) = request.into_parts();
            let body = to_bytes(body, 65536).await.unwrap();
            let _: Value = serde_json::from_slice(&body).unwrap();
            (
                StatusCode::CREATED,
                [
                    (
                        "x-mock-auth",
                        parts.headers[header::AUTHORIZATION].to_str().unwrap(),
                    ),
                    ("x-mock-query", parts.uri.query().unwrap()),
                    ("content-type", "application/json"),
                ],
                body,
            )
                .into_response()
        }
        "/prefix/usage-json" => {
            ([(header::CONTENT_TYPE, "application/json")], USAGE_JSON).into_response()
        }
        "/prefix/live" => sse(Body::from_stream(async_stream::stream! {
            yield Ok::<_,std::io::Error>(Bytes::from_static(b"data: {}\n\n"));
            std::future::pending::<()>().await;
        })),
        "/prefix/usage-sse" => sse(Body::from(USAGE_SSE)),
        "/prefix/sse" => {
            let chunks = SSE_FIRST
                .as_bytes()
                .chunks(7)
                .chain([SSE_FINISH.as_bytes(), SSE_DONE.as_bytes()]);
            let stream = futures_util::stream::iter(
                chunks.map(|chunk| Ok::<_, std::io::Error>(Bytes::from_static(chunk))),
            );
            sse(Body::from_stream(stream))
        }
        "/prefix/immediate-empty-tool" => sse(Body::from(format!("{SSE_FINISH}{SSE_DONE}"))),
        "/prefix/coalesced-empty-tool" => {
            sse(Body::from(format!("data: {{}}\n\n{SSE_FINISH}{SSE_DONE}")))
        }
        "/prefix/empty-tool" | "/prefix/wrong-choice" | "/prefix/disconnect" => {
            let path = request.uri().path().to_owned();
            let stream = async_stream::stream! {
                let first = if path.ends_with("wrong-choice") {
                    SSE_FIRST
                } else {
                    "data: {\"choices\":[{\"index\":0,\"delta\":{\"content\":\"before failure\"}}]}\n\n"
                };
                yield Ok(Bytes::from_static(first.as_bytes()));
                sleep(Duration::from_millis(30)).await;
                if path.ends_with("disconnect") {
                    yield Err(std::io::Error::other("mock disconnected"));
                } else if path.ends_with("wrong-choice") {
                    yield Ok(Bytes::from_static(b"data: {\"choices\":[{\"index\":1,\"finish_reason\":\"tool_calls\"}]}\n\n"));
                } else {
                    yield Ok(Bytes::from_static(SSE_FINISH.as_bytes()));
                }
                yield Ok(Bytes::from_static(SSE_DONE.as_bytes()));
            };
            sse(Body::from_stream(stream))
        }
        "/prefix/error" => (
            StatusCode::SERVICE_UNAVAILABLE,
            [("retry-after", "5")],
            Json(json!({"error": "mock unavailable"})),
        )
            .into_response(),
        _ => StatusCode::NO_CONTENT.into_response(),
    }
}

fn sse(body: Body) -> Response {
    (
        [(header::CONTENT_TYPE, "text/event-stream; charset=utf-8")],
        body,
    )
        .into_response()
}

/// Checks Kestrel's machine-readable fields and the client-facing error shape.
async fn assert_rejection(response: reqwest::Response, expected: Value) -> Value {
    assert_eq!(response.headers()["x-should-retry"], "false");
    let body = response.json::<Value>().await.unwrap();
    assert_eq!(body["type"], "error");
    let error = &body["error"];
    for (key, value) in expected.as_object().unwrap() {
        assert_eq!(&error[key], value, "{key} in {body}");
    }
    assert_eq!(error["code"], error["reason"]);
    let message = error["message"].as_str().unwrap();
    assert!(message.starts_with("Magpie-Rust: "), "{message}");
    body
}

fn client() -> reqwest::Client {
    reqwest::Client::builder()
        .no_proxy()
        .timeout(Duration::from_secs(5))
        .build()
        .unwrap()
}

#[tokio::test]
async fn forwards_json_and_defaults_to_loopback() {
    let mut gateway = Gateway::start(&[]).await;
    assert!(gateway.address.ip().is_loopback());
    assert_ne!(gateway.address.port(), 0);

    let request = r#"{ "messages": [{"role":"user","content":"private mock prompt"}] }"#;
    let response = client()
        .post(gateway.url("/v1/chat/completions?mock=yes"))
        .bearer_auth("mock")
        .header(header::CONTENT_TYPE, "application/json")
        .body(request)
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::CREATED);
    assert_eq!(response.headers()["x-mock-auth"], "Bearer mock");
    assert_eq!(response.headers()["x-mock-query"], "mock=yes");
    assert_eq!(
        response.headers()["x-kestrel-estimate-bytes"],
        request.len().to_string()
    );
    assert_eq!(response.text().await.unwrap(), request);
    let event = event_kind(&mut gateway.events, "request").await;
    assert_eq!(event["route"], "/v1/chat/completions");
    assert_eq!(event["estimate_bytes"], request.len());
    assert_eq!(event["status"], 201);
    assert!(!event.to_string().contains("private mock prompt"));
}

#[tokio::test]
async fn health_check_is_local() {
    let gateway = Gateway::start(&[]).await;
    let response = client().get(gateway.url("/healthz")).send().await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert!(!response.headers().contains_key("x-kestrel-estimate-bytes"));
    assert_eq!(response.text().await.unwrap(), "ok\n");

    let response = client().head(gateway.url("/healthz")).send().await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert!(response.bytes().await.unwrap().is_empty());
}

#[tokio::test]
async fn forwards_sse_bytes_in_order() {
    let gateway = Gateway::start(&[]).await;
    let response = client().get(gateway.url("/sse")).send().await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response.text().await.unwrap(),
        format!("{SSE_FIRST}{SSE_FINISH}{SSE_DONE}")
    );
}

#[tokio::test]
async fn blocks_repeated_requests() {
    let mut gateway = Gateway::start(&[
        "--max-identical-requests",
        "2",
        "--duplicate-window-ms",
        "5000",
    ])
    .await;
    let client = client();
    for _ in 0..2 {
        assert_eq!(
            client
                .post(gateway.url("/repeat"))
                .body("{}")
                .send()
                .await
                .unwrap()
                .status(),
            StatusCode::NO_CONTENT
        );
        assert_eq!(
            event_kind(&mut gateway.events, "request").await["attempts"],
            1
        );
    }
    for _ in 0..2 {
        let response = client
            .post(gateway.url("/repeat"))
            .body("{}")
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        assert_rejection(
            response,
            json!({
                "reason": "duplicate_request", "estimate": 3, "limit": 2, "unit": "requests",
            }),
        )
        .await;
        let event = event_kind(&mut gateway.events, "request").await;
        assert_eq!(event["attempts"], 0);
        assert_eq!(event["estimate_bytes"], 2);
    }
    assert_eq!(
        client
            .post(gateway.url("/repeat"))
            .body("{ }")
            .send()
            .await
            .unwrap()
            .status(),
        StatusCode::NO_CONTENT
    );
}

#[tokio::test]
async fn blocks_sized_and_chunked_bodies_over_budget() {
    let gateway = Gateway::start(&["--max-request-bytes", "2"]).await;
    let client = client();
    assert_eq!(
        client
            .post(gateway.url("/budget"))
            .body("{}")
            .send()
            .await
            .unwrap()
            .status(),
        StatusCode::NO_CONTENT
    );
    let body = futures_util::stream::iter([
        Ok::<_, std::io::Error>(Bytes::from_static(b"{ ")),
        Ok(Bytes::from_static(b"}")),
    ]);
    for body in [reqwest::Body::from("{ }"), reqwest::Body::wrap_stream(body)] {
        let response = client
            .post(gateway.url("/budget"))
            .body(body)
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        assert_rejection(
            response,
            json!({
                "reason": "request_bytes_exceeded", "estimate": 3, "limit": 2, "unit": "bytes",
            }),
        )
        .await;
    }
}

#[tokio::test]
async fn fails_empty_tool_completion_and_propagates_upstream_disconnect() {
    let mut gateway = Gateway::start(&["--retries", "3", "--max-attempts", "4"]).await;
    let client = client();
    for (path, reason) in [
        ("/empty-tool", "empty_tool_calls"),
        ("/immediate-empty-tool", "empty_tool_calls"),
        ("/coalesced-empty-tool", "empty_tool_calls"),
        ("/wrong-choice", "empty_tool_calls"),
        ("/disconnect", "upstream_body_error"),
    ] {
        let response = client.get(gateway.url(path)).send().await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let mut stream = response.bytes_stream();
        let mut data = Vec::new();
        loop {
            match stream.next().await {
                Some(Ok(chunk)) => data.extend_from_slice(&chunk),
                Some(Err(_)) => break,
                None => panic!("expected a body error on {path}"),
            }
        }
        let data = String::from_utf8(data).unwrap();
        if path == "/immediate-empty-tool" {
            assert!(data.is_empty());
        } else {
            assert!(data.starts_with("data: ") || data.starts_with(": mock"));
        }
        assert!(!data.contains("finish_reason"));
        assert!(!data.contains("[DONE]"));
        assert_eq!(
            event_kind(&mut gateway.events, "request").await["attempts"],
            1
        );
        let failure = event_kind(&mut gateway.events, "request").await;
        assert_eq!(failure["reason"], reason);
        assert_eq!(failure["attempts"], 1);
        let usage = event_kind(&mut gateway.events, "response_usage").await;
        assert_eq!(usage["complete"], false);
        assert_eq!(usage["output_bytes"], data.len());
    }
}

#[tokio::test]
async fn preserves_upstream_http_error_with_retries_enabled() {
    let mut gateway = Gateway::start(&["--max-attempts", "3", "--retries", "2"]).await;
    let response = client().get(gateway.url("/error")).send().await.unwrap();
    assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(response.headers()["retry-after"], "5");
    assert_eq!(
        response.json::<Value>().await.unwrap(),
        json!({"error": "mock unavailable"})
    );
    assert_eq!(
        event_kind(&mut gateway.events, "request").await["attempts"],
        1
    );
}

#[tokio::test]
async fn connection_retries_obey_attempt_budget() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let upstream = format!("http://{}", listener.local_addr().unwrap());
    drop(listener);
    for (args, attempts) in [
        (&[][..], 1),
        (&["--max-attempts", "2", "--retries", "5"][..], 2),
    ] {
        let gateway = Gateway::start_with(&upstream, args).await;
        let response = client().get(gateway.url("/")).send().await.unwrap();
        assert_eq!(response.status(), StatusCode::BAD_GATEWAY);
        assert_rejection(response, json!({
                "reason": "upstream_connect_failed", "estimate": attempts, "limit": attempts, "unit": "attempts",
            })).await;
    }
}

#[tokio::test]
async fn configures_upstream_and_budget_from_environment() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let upstream = format!("http://{}/prefix", listener.local_addr().unwrap());
    let server = tokio::spawn(async move {
        axum::serve(listener, Router::new().fallback(mock))
            .await
            .unwrap();
    });
    let mut gateway = Gateway::launch(
        &[],
        &["--listen", "127.0.0.1:0"],
        &[
            ("KESTREL_UPSTREAM", &upstream),
            ("KESTREL_MAX_REQUEST_BYTES", "2"),
        ],
    )
    .await;
    gateway._upstream = Some(server);
    let client = client();
    let short = client
        .post(gateway.url("/budget"))
        .body("{}")
        .send()
        .await
        .unwrap();
    assert_eq!(short.status(), StatusCode::NO_CONTENT);
    assert_eq!(short.headers()["x-kestrel-limit-bytes"], "2");
    let long = client
        .post(gateway.url("/budget"))
        .body("{ }")
        .send()
        .await
        .unwrap();
    assert_eq!(long.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn rejects_cumulative_task_input_and_keeps_unused_budget() {
    let gateway = Gateway::start(&[
        "--max-task-input-bytes",
        "5",
        "--max-identical-requests",
        "1",
    ])
    .await;
    let client = client();
    let url = gateway.url("/budget");
    for task in ["first", "second"] {
        let response = client
            .post(&url)
            .header("x-kestrel-task-id", task)
            .body("{ }")
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NO_CONTENT);
        assert_eq!(response.headers()["x-kestrel-task-requests"], "1");
        assert_eq!(response.headers()["x-kestrel-task-input-bytes"], "3");
    }
    let rejected = client
        .post(&url)
        .header("x-kestrel-task-id", "first")
        .body("{ }")
        .send()
        .await
        .unwrap();
    assert_eq!(rejected.status(), StatusCode::BAD_REQUEST);
    assert_rejection(
        rejected,
        json!({
            "reason": "task_input_bytes_exceeded", "estimate": 6, "limit": 5, "unit": "bytes"
        }),
    )
    .await;

    let passed = client
        .post(&url)
        .header("x-kestrel-task-id", "first")
        .body("{}")
        .send()
        .await
        .unwrap();
    assert_eq!(passed.status(), StatusCode::NO_CONTENT);
    assert_eq!(passed.headers()["x-kestrel-task-requests"], "2");
    assert_eq!(passed.headers()["x-kestrel-task-input-bytes"], "5");

    let duplicate = || {
        client
            .post(&url)
            .header("x-kestrel-task-id", "third")
            .body("{}")
            .send()
    };
    assert_eq!(duplicate().await.unwrap().status(), StatusCode::NO_CONTENT);
    let blocked = duplicate().await.unwrap();
    assert_eq!(blocked.status(), StatusCode::BAD_REQUEST);
    assert_rejection(blocked, json!({"reason": "duplicate_request"})).await;
    let remainder = client
        .post(&url)
        .header("x-kestrel-task-id", "third")
        .body("{ }")
        .send()
        .await
        .unwrap();
    assert_eq!(remainder.status(), StatusCode::NO_CONTENT);
    assert_eq!(remainder.headers()["x-kestrel-task-requests"], "2");
    assert_eq!(remainder.headers()["x-kestrel-task-input-bytes"], "5");

    let invalid = client
        .post(&url)
        .header("x-kestrel-task-id", "bad id")
        .send()
        .await
        .unwrap();
    assert_eq!(invalid.status(), StatusCode::BAD_REQUEST);
    assert_rejection(invalid, json!({"reason": "invalid_task_id"})).await;
}

#[tokio::test]
async fn task_admission_is_atomic_and_scoped_to_authorization() {
    let gateway = Gateway::start(&["--max-task-requests", "2", "--duplicate-window-ms", "0"]).await;
    let client = client();
    let requests = (0..12).map(|index| {
        client
            .post(gateway.url("/budget"))
            .header("x-kestrel-task-id", "same-id")
            .bearer_auth(if index % 2 == 0 {
                "client-a"
            } else {
                "client-b"
            })
            .body("{}")
            .send()
    });
    let mut admitted = [Vec::new(), Vec::new()];
    for (index, response) in futures_util::future::join_all(requests)
        .await
        .into_iter()
        .enumerate()
    {
        let response = response.unwrap();
        match response.status() {
            StatusCode::NO_CONTENT => {
                admitted[index % 2].push(
                    response.headers()["x-kestrel-task-requests"]
                        .to_str()
                        .unwrap()
                        .to_owned(),
                );
            }
            StatusCode::BAD_REQUEST => {
                assert_rejection(response, json!({
                        "reason": "task_requests_exceeded", "estimate": 3, "limit": 2, "unit": "requests",
                    })).await;
            }
            other => panic!("unexpected status: {other}"),
        }
    }
    for counts in &mut admitted {
        counts.sort();
        assert_eq!(counts, &["1", "2"]);
    }
}

#[tokio::test]
async fn measures_response_bytes_and_reported_tokens_in_json_and_sse() {
    let mut gateway = Gateway::start(&[]).await;
    let client = client();
    let mut task_number = None;
    for (path, payload, tokens, cumulative) in [
        (
            "/usage-json",
            USAGE_JSON,
            json!({"input": 9, "output": 4, "total": 13}),
            json!({"input": 9, "output": 4, "total": 13}),
        ),
        (
            "/usage-sse",
            USAGE_SSE,
            json!({"input": 3, "output": 2, "total": 5}),
            json!({"input": 12, "output": 6, "total": 18}),
        ),
    ] {
        let response = client
            .get(gateway.url(path))
            .header("x-kestrel-task-id", "private-task")
            .send()
            .await
            .unwrap();
        assert_eq!(response.text().await.unwrap(), payload);
        let usage = event_kind(&mut gateway.events, "response_usage").await;
        assert_eq!(usage["output_bytes"], payload.len());
        assert_eq!(usage["model_tokens"], tokens);
        assert_eq!(usage["complete"], true);
        assert_eq!(usage["task"]["model_tokens"], cumulative);
        assert_eq!(
            usage["task"]["output_bytes"],
            if path == "/usage-json" {
                USAGE_JSON.len()
            } else {
                USAGE_JSON.len() + USAGE_SSE.len()
            }
        );
        let number = usage["task"]["number"].as_u64();
        assert!(number.is_some());
        if let Some(previous) = task_number {
            assert_eq!(number, Some(previous));
        }
        task_number = number;
        assert!(!usage.to_string().contains("private"));
    }

    let response = client.get(gateway.url("/error")).send().await.unwrap();
    assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    let bytes = response.bytes().await.unwrap();
    let usage = event_kind(&mut gateway.events, "response_usage").await;
    assert_eq!(usage["output_bytes"], bytes.len());
    assert_eq!(
        usage["model_tokens"],
        json!({"input": null, "output": null, "total": null})
    );
    assert_eq!(usage["task"], Value::Null);
}

#[tokio::test]
async fn task_budget_is_scoped_to_anthropic_api_key() {
    let gateway = Gateway::start(&["--max-task-requests", "1", "--duplicate-window-ms", "0"]).await;
    let client = client();
    let send = |key: &'static str| {
        client
            .post(gateway.url("/budget"))
            .header("x-kestrel-task-id", "shared")
            .header("x-api-key", key)
            .body("{}")
            .send()
    };
    assert_eq!(
        send("key-a").await.unwrap().status(),
        StatusCode::NO_CONTENT
    );
    let second = send("key-b").await.unwrap();
    assert_eq!(second.status(), StatusCode::NO_CONTENT);
    assert_eq!(second.headers()["x-kestrel-task-requests"], "1");
    let over = send("key-a").await.unwrap();
    assert_eq!(over.status(), StatusCode::BAD_REQUEST);
    assert_rejection(over, json!({"reason": "task_requests_exceeded"})).await;
}

#[tokio::test]
async fn rejections_tell_the_client_what_to_change_and_not_to_retry() {
    let gateway = Gateway::start(&["--max-request-bytes", "10", "--max-task-requests", "1"]).await;
    let client = client();
    // Claude Code shape: Anthropic Messages with x-api-key.
    let too_big = client
        .post(gateway.url("/v1/messages?beta=true"))
        .header("x-api-key", "sk-ant-mock")
        .header("anthropic-version", "2023-06-01")
        .body(r#"{"model":"m","messages":[]}"#)
        .send()
        .await
        .unwrap();
    assert_eq!(too_big.status(), StatusCode::BAD_REQUEST);
    let body = assert_rejection(
        too_big,
        json!({"type": "invalid_request_error", "reason": "request_bytes_exceeded", "estimate": 27, "limit": 10}),
    )
    .await;
    let message = body["error"]["message"].as_str().unwrap();
    assert!(message.contains("27 bytes"), "{message}");
    assert!(message.contains("--max-request-bytes"), "{message}");

    // Codex / OpenCode shape: OpenAI with Bearer, task budget exhausted.
    let send = || {
        client
            .post(gateway.url("/budget"))
            .bearer_auth("sk-mock")
            .header("x-kestrel-task-id", "t1")
            .body("{}")
            .send()
    };
    assert_eq!(send().await.unwrap().status(), StatusCode::NO_CONTENT);
    let body = assert_rejection(
        send().await.unwrap(),
        json!({"reason": "task_requests_exceeded", "estimate": 2, "limit": 1}),
    )
    .await;
    assert!(
        body["error"]["message"]
            .as_str()
            .unwrap()
            .contains("--max-task-requests")
    );

    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let dead = format!("http://{}", listener.local_addr().unwrap());
    drop(listener);
    let gateway = Gateway::start_with(&dead, &[]).await;
    // Codex retries a 502 several times with the same body. Each retry must
    // still report the unreachable upstream, not a duplicate-request block.
    for _ in 0..5 {
        let response = client
            .post(gateway.url("/v1/responses"))
            .body("{}")
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::BAD_GATEWAY);
        let body = assert_rejection(
            response,
            json!({"type": "api_error", "reason": "upstream_connect_failed"}),
        )
        .await;
        assert!(
            body["error"]["message"]
                .as_str()
                .unwrap()
                .contains("--upstream")
        );
    }
}

/// Runs the binary to completion with a private HOME and no KESTREL_* settings.
fn run_cli(home: &std::path::Path, args: &[&str]) -> std::process::Output {
    let mut command = std::process::Command::new(env!("CARGO_BIN_EXE_kestrel"));
    for (key, _) in std::env::vars() {
        if key.starts_with("KESTREL_")
            || key.starts_with("MAGPIE_RUST_")
            || key == "XDG_CONFIG_HOME"
        {
            command.env_remove(key);
        }
    }
    command
        .env("APPDATA", home.join("roaming"))
        .env("HOME", home)
        .args(args)
        .output()
        .unwrap()
}

fn temp_home(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("kestrel-test-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn first_run_errors_say_what_to_do() {
    let home = temp_home("first-run");
    let missing = run_cli(&home, &["serve"]);
    assert!(!missing.status.success());
    let stderr = String::from_utf8_lossy(&missing.stderr);
    assert!(stderr.contains("kestrel init --upstream"), "{stderr}");
    assert!(stderr.contains("MAGPIE_RUST_UPSTREAM"), "{stderr}");

    let v1 = run_cli(&home, &["serve", "--upstream", "http://127.0.0.1:9/v1"]);
    let stderr = String::from_utf8_lossy(&v1.stderr);
    assert!(stderr.contains("so use http://127.0.0.1:9"), "{stderr}");

    let help = run_cli(&home, &["--help"]);
    let stdout = String::from_utf8_lossy(&help.stdout);
    for text in ["init", "Quick start", "ANTHROPIC_BASE_URL"] {
        assert!(stdout.contains(text), "{stdout}");
    }

    let busy = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = busy.local_addr().unwrap().to_string();
    let in_use = run_cli(
        &home,
        &[
            "serve",
            "--upstream",
            "http://127.0.0.1:9",
            "--listen",
            &address,
        ],
    );
    assert!(!in_use.status.success());
    let stderr = String::from_utf8_lossy(&in_use.stderr);
    assert!(stderr.contains("already in use"), "{stderr}");
    assert!(stderr.contains("--listen"), "{stderr}");
}

#[tokio::test]
async fn init_writes_config_that_serve_and_clients_use() {
    let home = temp_home("init");
    let upstream_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let upstream = format!("http://{}/prefix", upstream_listener.local_addr().unwrap());
    let _server = tokio::spawn(async move {
        axum::serve(upstream_listener, Router::new().fallback(mock))
            .await
            .unwrap();
    });
    let port = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let listen = format!("127.0.0.1:{port}");
    let output = run_cli(
        &home,
        &[
            "init",
            "--upstream",
            &upstream,
            "--listen",
            &listen,
            "--model",
            "mock-model",
        ],
    );
    assert!(output.status.success(), "{output:?}");
    let dir = home.join(".config/magpie-rust");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains(&format!("ANTHROPIC_BASE_URL=http://{listen} claude")));
    let codex = std::fs::read_to_string(dir.join("codex.config.toml")).unwrap();
    assert!(codex.contains(&format!("base_url = \"http://{listen}/v1\"")));
    assert!(codex.contains("wire_api = \"responses\""));
    let opencode: Value =
        serde_json::from_str(&std::fs::read_to_string(dir.join("opencode.json")).unwrap()).unwrap();
    assert_eq!(
        opencode["provider"]["kestrel"]["options"]["baseURL"],
        format!("http://{listen}/v1")
    );
    assert_eq!(opencode["model"], "kestrel/mock-model");

    let again = run_cli(&home, &["init", "--upstream", &upstream]);
    assert!(!again.status.success());
    assert!(String::from_utf8_lossy(&again.stderr).contains("--force"));

    // `kestrel serve` with no flags picks up the generated file.
    let mut process = Command::new(env!("CARGO_BIN_EXE_kestrel"));
    for (key, _) in std::env::vars() {
        if key.starts_with("KESTREL_")
            || key.starts_with("MAGPIE_RUST_")
            || key == "XDG_CONFIG_HOME"
        {
            process.env_remove(key);
        }
    }
    let mut process = process
        .env("HOME", &home)
        .arg("serve")
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .unwrap();
    let mut events = BufReader::new(process.stderr.take().unwrap()).lines();
    let ready = next_event(&mut events).await;
    assert_eq!(ready["address"], listen);
    assert!(
        ready["config_file"]
            .as_str()
            .unwrap()
            .ends_with("magpie-rust.env")
    );
    let response = client()
        .post(format!("http://{listen}/v1/chat/completions?q=1"))
        .bearer_auth("sk-mock")
        .body("{}")
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::CREATED);
}

#[tokio::test]
async fn warns_at_startup_when_upstream_is_unreachable() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let dead = format!("http://{}", listener.local_addr().unwrap());
    drop(listener);
    let mut gateway = Gateway::start_with(&dead, &[]).await;
    let warning = event_kind(&mut gateway.events, "upstream_unreachable").await;
    assert!(warning["message"].as_str().unwrap().contains("--upstream"));
}

#[tokio::test]
async fn status_reports_config_tasks_requests_and_upstream_without_secrets() {
    let gateway = Gateway::start(&["--max-task-requests", "3", "--max-request-bytes", "64"]).await;
    let client = client();
    let secret_body = r#"{"prompt":"private status prompt"}"#;
    let forwarded = client
        .post(gateway.url("/v1/chat/completions?secret-query=1"))
        .bearer_auth("sk-status-secret")
        .header("x-kestrel-task-id", "status-task")
        .header(header::CONTENT_TYPE, "application/json")
        .body(secret_body)
        .send()
        .await
        .unwrap();
    assert_eq!(forwarded.status(), StatusCode::CREATED);
    forwarded.bytes().await.unwrap();
    let blocked = client
        .post(gateway.url("/v1/messages"))
        .header("x-api-key", "sk-ant-status-secret")
        .body("x".repeat(100))
        .send()
        .await
        .unwrap();
    assert_eq!(blocked.status(), StatusCode::BAD_REQUEST);

    // The upstream probe runs at startup; wait for its first result.
    let mut status = Value::Null;
    for _ in 0..50 {
        status = client
            .get(gateway.url("/kestrel/status"))
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        if !status["upstream"]["reachable"].is_null() {
            break;
        }
        sleep(Duration::from_millis(50)).await;
    }
    assert_eq!(status["config"]["max_task_requests"], 3);
    assert_eq!(status["config"]["max_request_bytes"], 64);
    assert_eq!(status["config"]["listen"], gateway.address.to_string());
    assert_eq!(status["upstream"]["reachable"], true);
    assert!(status["upstream"]["connect_ms"].as_f64().is_some());

    let tasks = status["tasks"].as_array().unwrap();
    assert_eq!(tasks.len(), 1);
    assert_eq!(tasks[0]["id"], "status-task");
    assert_eq!(
        tasks[0]["requests"],
        json!({"used": 1, "limit": 3, "remaining": 2})
    );
    assert_eq!(tasks[0]["input_bytes"]["used"], secret_body.len());

    let requests = status["recent_requests"].as_array().unwrap();
    assert_eq!(requests.len(), 2);
    assert_eq!(requests[0]["method"], "POST");
    assert_eq!(requests[0]["path"], "/v1/chat/completions");
    assert_eq!(requests[0]["status"], 201);
    assert_eq!(requests[0]["blocked"], false);
    assert_eq!(requests[0]["task"], "status-task");
    assert!(requests[0]["duration_ms"].as_f64().unwrap() >= 0.0);
    assert_eq!(requests[1]["blocked"], true);
    assert_eq!(requests[1]["reason"], "request_bytes_exceeded");
    assert_eq!(requests[1]["status"], 400);
    assert_eq!(status["latency"]["samples"], 1);

    let text = status.to_string();
    for secret in [
        "sk-status-secret",
        "sk-ant-status-secret",
        "private status prompt",
        "secret-query",
    ] {
        assert!(!text.contains(secret), "status leaked {secret}");
    }
}

#[tokio::test]
async fn status_refuses_non_local_host_and_reports_unreachable_upstream() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let dead = format!("http://{}", listener.local_addr().unwrap());
    drop(listener);
    let gateway = Gateway::start_with(&dead, &[]).await;
    let client = client();
    // A DNS-rebinding page would send its own host name.
    let rebinding = client
        .get(gateway.url("/kestrel/status"))
        .header(header::HOST, "attacker.example")
        .send()
        .await
        .unwrap();
    assert_eq!(rebinding.status(), StatusCode::FORBIDDEN);
    let localhost = client
        .get(gateway.url("/kestrel/status"))
        .header(
            header::HOST,
            format!("localhost:{}", gateway.address.port()),
        )
        .send()
        .await
        .unwrap();
    assert_eq!(localhost.status(), StatusCode::OK);
    let mut upstream = Value::Null;
    for _ in 0..50 {
        let status: Value = client
            .get(gateway.url("/kestrel/status"))
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        upstream = status["upstream"].clone();
        if !upstream["reachable"].is_null() {
            break;
        }
        sleep(Duration::from_millis(50)).await;
    }
    assert_eq!(upstream["reachable"], false);
    assert!(upstream["error"].as_str().is_some());
}

#[tokio::test]
async fn routes_only_retry_real_pre_stream_failures() {
    let server = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", server.local_addr().unwrap());
    let app = Router::new().fallback(|r: Request| async move {
        let path = r.uri().path();
        if path.ends_with("/disconnect") {
            return mock(r).await;
        }
        match path {
            "/prefix/empty" => StatusCode::OK.into_response(),
            "/prefix/invalid" => {
                (StatusCode::UNPROCESSABLE_ENTITY, "invalid budget field").into_response()
            }
            "/prefix/quota" => (
                StatusCode::UNPROCESSABLE_ENTITY,
                Json(json!({"error":{"message":"budget exhausted"}})),
            )
                .into_response(),
            "/prefix/429" | "/prefix/502" | "/prefix/503" | "/prefix/504" => {
                StatusCode::from_u16(path[8..].parse().unwrap())
                    .unwrap()
                    .into_response()
            }
            _ if path.starts_with("/backup/") => StatusCode::BAD_GATEWAY.into_response(),
            _ => path.to_owned().into_response(),
        }
    });
    let task = tokio::spawn(async move { axum::serve(server, app).await.unwrap() });
    let gateway = Gateway::start_with(
        &format!("{base}/prefix"),
        &[
            "--openai-upstream",
            &format!("{base}/oa"),
            "--anthropic-upstream",
            &format!("{base}/ant"),
            "--shared-idempotency",
            "--fallback",
            &format!("{base}/backup,{base}/last"),
        ],
    )
    .await;
    let http = client();
    for (path, expected) in [
        ("/v1/messages", "/ant/v1/messages"),
        ("/v1/chat/completions", "/oa/v1/chat/completions"),
        ("/v1/models", "/oa/v1/models"),
        ("/v1/responses", "/oa/v1/responses"),
        ("/empty", ""),
        ("/invalid", "invalid budget field"),
        ("/quota", "/last/quota"),
        ("/429", "/last/429"),
        ("/502", "/last/502"),
        ("/503", "/last/503"),
        ("/504", "/last/504"),
    ] {
        let response = http.get(gateway.url(path)).send().await.unwrap();
        assert_eq!(
            response.status().as_u16(),
            if path == "/invalid" { 422 } else { 200 }
        );
        assert_eq!(response.text().await.unwrap(), expected);
    }
    assert!(
        http.get(gateway.url("/disconnect"))
            .send()
            .await
            .unwrap()
            .bytes()
            .await
            .is_err()
    );
    let state: Value = http
        .get(gateway.url("/kestrel/status"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(
        http.post(gateway.url("/503"))
            .send()
            .await
            .unwrap()
            .status(),
        503
    );
    assert_eq!(
        http.post(gateway.url("/503"))
            .header("idempotency-key", "unique")
            .send()
            .await
            .unwrap()
            .status(),
        200
    );
    // A key alone cannot promise deduplication across independent servers.
    let independent = Gateway::start_with(
        &format!("{base}/prefix"),
        &["--fallback", &format!("{base}/last")],
    )
    .await;
    for (path, expected) in [("/quota", 422), ("/429", 429), ("/503", 503)] {
        let result = http
            .post(independent.url(path))
            .header("idempotency-key", "key")
            .send()
            .await
            .unwrap();
        assert_eq!(result.status(), expected);
        let result = http
            .post(gateway.url(path))
            .header("idempotency-key", "")
            .send()
            .await
            .unwrap();
        assert_eq!(result.status(), expected);
        let result = http
            .post(gateway.url(path))
            .body("separate operation")
            .header("idempotency-key", format!("key-{path}"))
            .send()
            .await
            .unwrap();
        assert_eq!(result.text().await.unwrap(), format!("/last{path}"));
    }
    assert_eq!(state["failover_count"], 10);
    assert_eq!(state["failovers"][0]["reason"], "quota_exhausted");
    assert_eq!(state["upstreams"].as_array().unwrap().len(), 5);
    task.abort();
}

#[test]
fn reversible_client_overrides_protect_unrelated_changes() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path();
    let run = |cmd: &str| run_cli(home, &[cmd, "all", "--home", home.to_str().unwrap()]);
    let p = home.join(".config/opencode/opencode.json");
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    let raw =
        r#"{"provider":{"openai":{"models":{"keep":{"name":"existing"}}}},"model":"openai/keep"}"#;
    std::fs::write(&p, raw).unwrap();
    for _ in 0..2 {
        assert!(run("connect").status.success());
    }
    let installed = std::fs::read_to_string(&p).unwrap();
    let doc: Value = serde_json::from_str(&installed).unwrap();
    assert_eq!(
        doc["provider"]["openai"]["models"]["keep"]["name"],
        "existing"
    );
    assert_eq!(doc["model"], "openai/keep");
    std::fs::write(&p, "{}").unwrap();
    assert!(!run("disconnect").status.success());
    assert_eq!(std::fs::read_to_string(&p).unwrap(), "{}");
    assert!(home.join(".claude/settings.json").is_file());
    std::fs::write(&p, installed).unwrap();
    for _ in 0..2 {
        assert!(run("disconnect").status.success());
    }
    assert_eq!(std::fs::read_to_string(&p).unwrap(), raw);
    assert!(!home.join(".codex/config.toml").exists());
}

#[tokio::test]
async fn bridge_maps_tools_usage_stream_and_errors() {
    let server = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", server.local_addr().unwrap());
    async fn chat(r: Request) -> Response {
        assert_eq!(r.uri().path(), "/oa/v1/chat/completions");
        assert_eq!(r.headers()["authorization"], "Bearer test");
        assert!(!r.headers().contains_key("x-api-key"));
        let req: Value =
            serde_json::from_slice(&to_bytes(r.into_body(), 10000).await.unwrap()).unwrap();
        assert_eq!(req["tools"][0]["function"]["name"], "get");
        assert_eq!(req["messages"][0]["role"], "system");
        assert_eq!(req["messages"][2]["tool_calls"][0]["id"], "a");
        assert_eq!(req["messages"][2]["tool_calls"][1]["id"], "a2");
        assert_eq!(req["messages"][3]["role"], "tool");
        assert_eq!(req["messages"][4]["tool_call_id"], "a2");
        if req["model"] == "error" {
            return (StatusCode::UNAUTHORIZED, "sensitive").into_response();
        }
        if req["stream"] == true {
            assert_eq!(req["stream_options"]["include_usage"], true);
            let mut data = String::new();
            for d in [
                json!({"content":"hi"}),
                json!({"tool_calls":[
                    {"index":0,"id":"b","function":{"name":"get","arguments":"{"}},
                    {"index":1,"id":"c","function":{"name":"get","arguments":"{\"n\":"}}
                ]}),
                json!({"tool_calls":[{"index":1,"function":{"arguments":"2}"}}]}),
                json!({"tool_calls":[{"index":0,"function":{"arguments":"}"}}]}),
            ] {
                data += &format!(
                    "data: {}\n\n",
                    json!({"id":"i","model":"m","choices":[{"delta":d}]})
                );
            }
            data += "data: {\"choices\":[{\"delta\":{},\"finish_reason\":\"tool_calls\"}]}\n\ndata: {\"choices\":[],\"usage\":{\"prompt_tokens\":3,\"completion_tokens\":2}}\n\ndata: [DONE]\n\n";
            return ([(header::CONTENT_TYPE, "text/event-stream")], data).into_response();
        }
        Json(json!({"id":"i","model":"m","usage":{"prompt_tokens":3,"completion_tokens":2},"choices":[{"finish_reason":"tool_calls","message":{"tool_calls":[{"id":"b","function":{"name":"get","arguments":"{}"}}]}}]})).into_response()
    }
    let app = Router::new().fallback(chat);
    let task = tokio::spawn(async move { axum::serve(server, app).await.unwrap() });
    let gateway = Gateway::start_with(&base, &["--openai-upstream", &format!("{base}/oa")]).await;
    for (model, stream) in [("m", false), ("m", true), ("error", false)] {
        let request = json!({
            "system":"help","model":model,"stream":stream,"max_tokens":10,
            "tools":[{"name":"get","input_schema":{"type":"object"}}],
            "messages":[
                {"role":"user","content":"hi"},
                {"role":"assistant","content":[
                    {"type":"tool_use","id":"a","name":"get","input":{}},
                    {"type":"tool_use","id":"a2","name":"get","input":{}}
                ]},
                {"role":"user","content":[
                    {"type":"tool_result","tool_use_id":"a","content":"ok"},
                    {"type":"tool_result","tool_use_id":"a2","content":"done"}
                ]}
            ]
        });
        let response = client()
            .post(gateway.url("/bridge/v1/messages"))
            .header("x-api-key", "test")
            .json(&request)
            .send()
            .await
            .unwrap();
        if model == "error" {
            assert_eq!(response.status(), 401);
            let text = response.text().await.unwrap();
            assert!(!text.contains("sensitive"));
            assert!(text.contains("authentication_error"));
        } else if stream {
            let text = response.text().await.unwrap();
            let events: Vec<Value> = text
                .lines()
                .filter_map(|l| l.strip_prefix("data: "))
                .map(|l| serde_json::from_str(l).unwrap())
                .collect();
            assert_eq!(
                events
                    .iter()
                    .map(|v| v["type"].as_str().unwrap())
                    .collect::<Vec<_>>(),
                [
                    "message_start",
                    "content_block_start",
                    "content_block_delta",
                    "content_block_stop",
                    "content_block_start",
                    "content_block_delta",
                    "content_block_delta",
                    "content_block_stop",
                    "content_block_start",
                    "content_block_delta",
                    "content_block_delta",
                    "content_block_stop",
                    "message_delta",
                    "message_stop"
                ]
            );
            for (i, block) in events[4..12].chunks(4).enumerate() {
                assert!(block.iter().all(|e| e["index"] == i + 1));
                assert_eq!(block[0]["content_block"]["id"], ["b", "c"][i]);
                let args: String = block[1..3]
                    .iter()
                    .map(|e| e["delta"]["partial_json"].as_str().unwrap())
                    .collect();
                assert_eq!(args, ["{}", r#"{"n":2}"#][i]);
            }
            assert_eq!(events[12]["delta"]["stop_reason"], "tool_use");
            assert_eq!(
                events[12]["usage"],
                json!({"input_tokens":3,"output_tokens":2})
            );
        } else {
            let v: Value = response.json().await.unwrap();
            assert_eq!(v["usage"]["input_tokens"], 3);
            assert_eq!(v["content"][0]["input"], json!({}));
            assert_eq!(v["stop_reason"], "tool_use");
        }
    }
    task.abort();
}

#[tokio::test]
async fn private_gate_pauses_trips_and_recovers() {
    let dir = tempfile::tempdir().unwrap();
    let gate = dir.path().join("kestrel.gate");
    let gateway = Gateway::start(&["--control-dir", dir.path().to_str().unwrap()]).await;
    let http = client();
    let request = || http.get(gateway.url("/usage-json")).send();
    assert_eq!(request().await.unwrap().status(), 503);
    for (mode, epoch, code) in [("active", 0, 200), ("paused", 0, 503), ("active", 0, 200)] {
        std::fs::write(&gate, format!("{mode} {epoch}")).unwrap();
        sleep(Duration::from_millis(250)).await;
        assert_eq!(request().await.unwrap().status(), code);
    }
    let mut stream = http.get(gateway.url("/live")).send().await.unwrap();
    assert!(stream.chunk().await.unwrap().is_some());
    std::fs::write(&gate, "open 1").unwrap();
    assert!(
        timeout(Duration::from_secs(4), stream.chunk())
            .await
            .unwrap()
            .is_err()
    );
    assert_eq!(request().await.unwrap().status(), 503);
    std::fs::write(&gate, "active 1").unwrap();
    sleep(Duration::from_millis(250)).await;
    assert_eq!(request().await.unwrap().status(), 200);
}

#[tokio::test]
async fn reverse_bridge_maps_parallel_tools_tool_result_usage_stop_stream_and_errors() {
    let server = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", server.local_addr().unwrap());
    let hits = Arc::new(AtomicUsize::new(0));
    let hits_clone = Arc::clone(&hits);
    let app = Router::new().fallback(move |r: Request| {
        let hits = Arc::clone(&hits_clone);
        async move {
            hits.fetch_add(1, Ordering::SeqCst);
            assert_eq!(r.uri().path(), "/ant/v1/messages");
            assert_eq!(r.headers()["anthropic-version"], "2023-06-01");
            // Never receive OpenAI Authorization header!
            assert!(!r.headers().contains_key(header::AUTHORIZATION));
            let key = r.headers()["x-api-key"].to_str().unwrap().to_owned();
            assert!(
                key == "sk-ant-mock-secret" || key == "sk-ant-direct",
                "unexpected key: {key}"
            );
            let req: Value =
                serde_json::from_slice(&to_bytes(r.into_body(), 10000).await.unwrap()).unwrap();
            assert_eq!(req["system"], "help");
            assert_eq!(req["tools"][0]["name"], "get");
            assert_eq!(req["stop_sequences"], json!(["HALT"]));
            assert_eq!(req["messages"][1]["content"][0]["type"], "tool_use");
            assert_eq!(req["messages"][1]["content"][1]["type"], "tool_use");
            assert_eq!(req["messages"][2]["role"], "user");
            assert_eq!(req["messages"][2]["content"][0]["type"], "tool_result");
            assert_eq!(req["messages"][2]["content"][0]["tool_use_id"], "a");
            assert_eq!(req["messages"][2]["content"][1]["type"], "tool_result");
            assert_eq!(req["messages"][2]["content"][1]["tool_use_id"], "a2");

            if req["model"] == "error" {
                return (StatusCode::UNAUTHORIZED, "sensitive-ant-error").into_response();
            }
            if req["model"] == "disconnect" {
                let partial = async_stream::stream! {
                    yield Ok::<_, std::io::Error>(axum::body::Bytes::from_static(
                        b"event: message_start\ndata: {\"type\":\"message_start\",\"message\":{\"id\":\"m_drop\",\"type\":\"message\",\"role\":\"assistant\",\"model\":\"claude\",\"content\":[],\"usage\":{\"input_tokens\":4,\"output_tokens\":0}}}\n\n",
                    ));
                    yield Ok(axum::body::Bytes::from_static(
                        b"event: content_block_start\ndata: {\"type\":\"content_block_start\",\"index\":0,\"content_block\":{\"type\":\"text\",\"text\":\"\"}}\n\n",
                    ));
                    sleep(Duration::from_millis(30)).await;
                    yield Err(std::io::Error::other("upstream dropped"));
                };
                return (
                    [(header::CONTENT_TYPE, "text/event-stream")],
                    Body::from_stream(partial),
                )
                    .into_response();
            }
            if req["stream"] == true {
                let mut sse = String::new();
                for (ev, data) in [
                    (
                        "message_start",
                        json!({"type":"message_start","message":{"id":"msg_s","type":"message","role":"assistant","model":"claude-mock","content":[],"stop_reason":null,"usage":{"input_tokens":7,"output_tokens":1}}}),
                    ),
                    ("ping", json!({"type":"ping"})),
                    (
                        "content_block_start",
                        json!({"type":"content_block_start","index":0,"content_block":{"type":"text","text":""}}),
                    ),
                    (
                        "content_block_delta",
                        json!({"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":"hi"}}),
                    ),
                    (
                        "content_block_stop",
                        json!({"type":"content_block_stop","index":0}),
                    ),
                    (
                        "content_block_start",
                        json!({"type":"content_block_start","index":1,"content_block":{"type":"tool_use","id":"b","name":"get","input":{}}}),
                    ),
                    (
                        "content_block_delta",
                        json!({"type":"content_block_delta","index":1,"delta":{"type":"input_json_delta","partial_json":"{"}}),
                    ),
                    (
                        "content_block_delta",
                        json!({"type":"content_block_delta","index":1,"delta":{"type":"input_json_delta","partial_json":"}"}}),
                    ),
                    (
                        "content_block_stop",
                        json!({"type":"content_block_stop","index":1}),
                    ),
                    (
                        "content_block_start",
                        json!({"type":"content_block_start","index":2,"content_block":{"type":"tool_use","id":"c","name":"get","input":{}}}),
                    ),
                    (
                        "content_block_delta",
                        json!({"type":"content_block_delta","index":2,"delta":{"type":"input_json_delta","partial_json":"{\"n\":"}}),
                    ),
                    (
                        "content_block_delta",
                        json!({"type":"content_block_delta","index":2,"delta":{"type":"input_json_delta","partial_json":"2}"}}),
                    ),
                    (
                        "content_block_stop",
                        json!({"type":"content_block_stop","index":2}),
                    ),
                    (
                        "message_delta",
                        json!({"type":"message_delta","delta":{"stop_reason":"tool_use","stop_sequence":null},"usage":{"output_tokens":5}}),
                    ),
                    ("message_stop", json!({"type":"message_stop"})),
                ] {
                    sse += &format!("event: {ev}\ndata: {data}\n\n");
                }
                return ([(header::CONTENT_TYPE, "text/event-stream")], sse).into_response();
            }
            Json(json!({
                "id": "msg_j",
                "type": "message",
                "role": "assistant",
                "model": "claude-mock",
                "content": [
                    {"type": "text", "text": "ok"},
                    {"type": "tool_use", "id": "b", "name": "get", "input": {"k": 1}},
                    {"type": "tool_use", "id": "c", "name": "get", "input": {"k": 2}}
                ],
                "stop_reason": "tool_use",
                "stop_sequence": null,
                "usage": {"input_tokens": 7, "output_tokens": 5}
            }))
            .into_response()
        }
    });
    let task = tokio::spawn(async move { axum::serve(server, app).await.unwrap() });
    let mut gateway = Gateway::start_with(
        &base,
        &[
            "--anthropic-upstream",
            &format!("{base}/ant"),
            "--anthropic-api-key",
            "sk-ant-mock-secret",
            "--max-task-requests",
            "10",
        ],
    )
    .await;
    let body_for = |model: &str, stream: bool| {
        json!({
            "model": model,
            "stream": stream,
            "stop": "HALT",
            "tools": [{"type": "function", "function": {"name": "get", "parameters": {"type": "object"}}}],
            "messages": [
                {"role": "system", "content": "help"},
                {"role": "user", "content": "hi"},
                {"role": "assistant", "content": null, "tool_calls": [
                    {"id": "a", "type": "function", "function": {"name": "get", "arguments": "{}"}},
                    {"id": "a2", "type": "function", "function": {"name": "get", "arguments": "{}"}}
                ]},
                {"role": "tool", "tool_call_id": "a", "content": "ok"},
                {"role": "tool", "tool_call_id": "a2", "content": "done"}
            ]
        })
    };

    // 1. Non-streaming JSON
    let resp = client()
        .post(gateway.url("/bridge/v1/chat/completions"))
        .bearer_auth("sk-openai-client-secret")
        .header("x-kestrel-task-id", "rev-task")
        .json(&body_for("claude-mock", false))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let v: Value = resp.json().await.unwrap();
    assert_eq!(v["object"], "chat.completion");
    assert_eq!(v["choices"][0]["finish_reason"], "tool_calls");
    assert_eq!(v["choices"][0]["message"]["content"], "ok");
    assert_eq!(v["choices"][0]["message"]["tool_calls"][0]["id"], "b");
    assert_eq!(v["choices"][0]["message"]["tool_calls"][1]["id"], "c");
    assert_eq!(
        v["usage"],
        json!({"prompt_tokens": 7, "completion_tokens": 5, "total_tokens": 12})
    );

    // 2. Streaming SSE with parallel tool calls + usage + stop
    let resp = client()
        .post(gateway.url("/bridge/v1/chat/completions"))
        .bearer_auth("sk-openai-client-secret")
        .header("x-kestrel-task-id", "rev-task")
        .json(&body_for("claude-mock", true))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let text = resp.text().await.unwrap();
    let lines: Vec<&str> = text
        .lines()
        .filter_map(|l| l.strip_prefix("data: "))
        .collect();
    assert_eq!(*lines.last().unwrap(), "[DONE]");
    let events: Vec<Value> = lines[..lines.len() - 1]
        .iter()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    let mut args = [String::new(), String::new()];
    let mut finish = None;
    let mut usage = None;
    for ev in &events {
        if let Some(u) = ev.get("usage").filter(|u| !u.is_null()) {
            usage = Some(u.clone());
        }
        if let Some(c) = ev["choices"].as_array().and_then(|a| a.first()) {
            if let Some(r) = c["finish_reason"].as_str() {
                finish = Some(r.to_owned());
            }
            if let Some(tcs) = c["delta"]["tool_calls"].as_array() {
                for tc in tcs {
                    let idx = tc["index"].as_u64().unwrap() as usize;
                    if let Some(a) = tc["function"]["arguments"].as_str() {
                        args[idx].push_str(a);
                    }
                }
            }
        }
    }
    assert_eq!(args, ["{}", r#"{"n":2}"#]);
    assert_eq!(finish.as_deref(), Some("tool_calls"));
    assert_eq!(
        usage,
        Some(json!({"prompt_tokens": 7, "completion_tokens": 5, "total_tokens": 12}))
    );

    // 3. Upstream HTTP error never leaks sensitive text
    let resp = client()
        .post(gateway.url("/bridge/v1/chat/completions"))
        .bearer_auth("sk-openai-client-secret")
        .json(&body_for("error", false))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
    let err_text = resp.text().await.unwrap();
    assert!(!err_text.contains("sensitive-ant-error"));
    assert!(err_text.contains("authentication_error"));

    // 4. Upstream stream disconnect never emits [DONE] and logs complete=false
    let resp = client()
        .post(gateway.url("/bridge/v1/chat/completions"))
        .bearer_auth("sk-openai-client-secret")
        .json(&body_for("disconnect", true))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let mut streamed = Vec::new();
    let mut resp = resp;
    let mut stream_err = false;
    loop {
        match resp.chunk().await {
            Ok(Some(c)) => streamed.extend_from_slice(&c),
            Ok(None) => break,
            Err(_) => {
                stream_err = true;
                break;
            }
        }
    }
    let body_str = String::from_utf8_lossy(&streamed);
    assert!(stream_err || body_str.contains("upstream_stream_error"));
    assert!(!body_str.contains("[DONE]"));
    let mut saw_incomplete = false;
    for _ in 0..10 {
        let ev = event_kind(&mut gateway.events, "response_usage").await;
        if ev["complete"] == false {
            saw_incomplete = true;
            break;
        }
    }
    assert!(saw_incomplete, "expected complete=false response_usage");

    // 5. Privacy & budget check on /kestrel/status
    let status: Value = client()
        .get(gateway.url("/kestrel/status"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let status_text = status.to_string();
    for secret in ["sk-ant-mock-secret", "sk-openai-client-secret"] {
        assert!(!status_text.contains(secret), "status leaked {secret}");
    }
    let tasks = status["tasks"].as_array().unwrap();
    assert_eq!(tasks.len(), 1);
    assert_eq!(tasks[0]["id"], "rev-task");
    assert_eq!(tasks[0]["requests"]["used"], 2);
    assert_eq!(tasks[0]["model_tokens"]["input"], 14);
    assert_eq!(tasks[0]["model_tokens"]["output"], 10);

    // 6. Auth boundary without configured --anthropic-api-key: refuse OpenAI Authorization
    let no_key_gw =
        Gateway::start_with(&base, &["--anthropic-upstream", &format!("{base}/ant")]).await;
    let before = hits.load(Ordering::SeqCst);
    let refused = client()
        .post(no_key_gw.url("/bridge/v1/chat/completions"))
        .bearer_auth("sk-openai-client-secret")
        .json(&body_for("claude-mock", false))
        .send()
        .await
        .unwrap();
    assert_eq!(refused.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(
        hits.load(Ordering::SeqCst),
        before,
        "must not call Anthropic with OpenAI Authorization"
    );
    // Explicit x-api-key still works
    let ok = client()
        .post(no_key_gw.url("/bridge/v1/chat/completions"))
        .header("x-api-key", "sk-ant-direct")
        .json(&body_for("claude-mock", false))
        .send()
        .await
        .unwrap();
    assert_eq!(ok.status(), StatusCode::OK);
    task.abort();
}

#[tokio::test]
async fn cross_protocol_503_failover_enforces_credentials_replay_and_responses_boundary() {
    let server = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", server.local_addr().unwrap());
    let ant_hits = Arc::new(AtomicUsize::new(0));
    let oa_hits = Arc::new(AtomicUsize::new(0));
    let ant_hits_c = Arc::clone(&ant_hits);
    let oa_hits_c = Arc::clone(&oa_hits);
    let app = Router::new().fallback(move |r: Request| {
        let ant_hits = Arc::clone(&ant_hits_c);
        let oa_hits = Arc::clone(&oa_hits_c);
        async move {
            let path = r.uri().path().to_owned();
            let headers = r.headers().clone();
            let body = to_bytes(r.into_body(), 10000).await.unwrap();
            match path.as_str() {
                "/oa/v1/chat/completions" => {
                    oa_hits.fetch_add(1, Ordering::SeqCst);
                    let auth = headers[header::AUTHORIZATION].to_str().unwrap();
                    assert!(!headers.contains_key("x-api-key"));
                    if auth == "Bearer sk-oa-independent" {
                        // Cross-protocol failover target from /v1/messages
                        return Json(json!({
                            "id": "chat_fo",
                            "model": "gpt-fallback",
                            "usage": {"prompt_tokens": 5, "completion_tokens": 3},
                            "choices": [{"finish_reason": "stop", "message": {"role": "assistant", "content": "from-openai"}}]
                        }))
                        .into_response();
                    }
                    assert_eq!(auth, "Bearer sk-openai-primary");
                    StatusCode::SERVICE_UNAVAILABLE.into_response()
                }
                "/ant/v1/messages" => {
                    ant_hits.fetch_add(1, Ordering::SeqCst);
                    assert!(!headers.contains_key(header::AUTHORIZATION));
                    let key = headers["x-api-key"].to_str().unwrap();
                    if key == "sk-ant-primary" {
                        return StatusCode::SERVICE_UNAVAILABLE.into_response();
                    }
                    assert_eq!(key, "sk-ant-independent");
                    assert_eq!(headers["anthropic-version"], "2023-06-01");
                    let req: Value = serde_json::from_slice(&body).unwrap();
                    if req["stream"] == true {
                        let sse = if req["tools"].is_array() {
                            concat!(
                                "event: message_start\ndata: {\"type\":\"message_start\",\"message\":{\"id\":\"m_fo_t\",\"type\":\"message\",\"role\":\"assistant\",\"model\":\"claude-fo\",\"content\":[],\"usage\":{\"input_tokens\":6,\"output_tokens\":0}}}\n\n",
                                "event: content_block_start\ndata: {\"type\":\"content_block_start\",\"index\":0,\"content_block\":{\"type\":\"tool_use\",\"id\":\"call_fo_1\",\"name\":\"get\",\"input\":{}}}\n\n",
                                "event: content_block_delta\ndata: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"input_json_delta\",\"partial_json\":\"{\\\"k\\\":1}\"}}\n\n",
                                "event: content_block_stop\ndata: {\"type\":\"content_block_stop\",\"index\":0}\n\n",
                                "event: content_block_start\ndata: {\"type\":\"content_block_start\",\"index\":1,\"content_block\":{\"type\":\"tool_use\",\"id\":\"call_fo_2\",\"name\":\"get\",\"input\":{}}}\n\n",
                                "event: content_block_stop\ndata: {\"type\":\"content_block_stop\",\"index\":1}\n\n",
                                "event: message_delta\ndata: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"tool_use\",\"stop_sequence\":null},\"usage\":{\"output_tokens\":4}}\n\n",
                                "event: message_stop\ndata: {\"type\":\"message_stop\"}\n\n"
                            )
                        } else {
                            concat!(
                                "event: message_start\ndata: {\"type\":\"message_start\",\"message\":{\"id\":\"m_fo\",\"type\":\"message\",\"role\":\"assistant\",\"model\":\"claude-fo\",\"content\":[],\"usage\":{\"input_tokens\":6,\"output_tokens\":0}}}\n\n",
                                "event: content_block_start\ndata: {\"type\":\"content_block_start\",\"index\":0,\"content_block\":{\"type\":\"text\",\"text\":\"\"}}\n\n",
                                "event: content_block_delta\ndata: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"text_delta\",\"text\":\"from-anthropic\"}}\n\n",
                                "event: content_block_stop\ndata: {\"type\":\"content_block_stop\",\"index\":0}\n\n",
                                "event: message_delta\ndata: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"end_turn\",\"stop_sequence\":null},\"usage\":{\"output_tokens\":4}}\n\n",
                                "event: message_stop\ndata: {\"type\":\"message_stop\"}\n\n"
                            )
                        };
                        return ([(header::CONTENT_TYPE, "text/event-stream")], sse).into_response();
                    }
                    Json(json!({
                        "id": "m_fo",
                        "type": "message",
                        "role": "assistant",
                        "model": "claude-fo",
                        "content": [{"type": "text", "text": "from-anthropic"}],
                        "stop_reason": "end_turn",
                        "stop_sequence": null,
                        "usage": {"input_tokens": 6, "output_tokens": 4}
                    }))
                    .into_response()
                }
                "/oa/v1/responses" => {
                    let req: Value = serde_json::from_slice(&body).unwrap();
                    if req["input"] == "ok" {
                        return Json(json!({
                            "id": "resp_1",
                            "object": "response",
                            "status": "completed",
                            "model": "gpt-5",
                            "output": [{"type": "message", "id": "msg_1", "role": "assistant", "status": "completed", "content": [{"type": "output_text", "text": "passthrough-ok", "annotations": []}]}],
                            "usage": {"input_tokens": 7, "output_tokens": 3, "total_tokens": 10}
                        }))
                        .into_response();
                    }
                    StatusCode::SERVICE_UNAVAILABLE.into_response()
                }
                _ => StatusCode::NOT_FOUND.into_response(),
            }
        }
    });
    let task = tokio::spawn(async move { axum::serve(server, app).await.unwrap() });

    let chat_req = |stream: bool| {
        json!({
            "model": "claude-fo",
            "stream": stream,
            "messages": [{"role": "user", "content": "hello"}]
        })
    };

    // 1. Default (without --shared-idempotency): sent POST write must NOT replay on 503
    let default_gw = Gateway::start_with(
        &base,
        &[
            "--openai-upstream",
            &format!("{base}/oa"),
            "--anthropic-upstream",
            &format!("{base}/ant"),
            "--anthropic-api-key",
            "sk-ant-independent",
        ],
    )
    .await;
    let res = client()
        .post(default_gw.url("/v1/chat/completions"))
        .bearer_auth("sk-openai-primary")
        .header("idempotency-key", "k-no-shared")
        .json(&chat_req(false))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(ant_hits.load(Ordering::SeqCst), 0);

    // 2. Without independent --anthropic-api-key: must NOT fail over cross-protocol even with --shared-idempotency
    let no_cred_gw = Gateway::start_with(
        &base,
        &[
            "--openai-upstream",
            &format!("{base}/oa"),
            "--anthropic-upstream",
            &format!("{base}/ant"),
            "--shared-idempotency",
        ],
    )
    .await;
    let res = client()
        .post(no_cred_gw.url("/v1/chat/completions"))
        .bearer_auth("sk-openai-primary")
        .header("idempotency-key", "k-no-cred")
        .json(&chat_req(false))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(ant_hits.load(Ordering::SeqCst), 0);

    // 3. With independent credentials + --shared-idempotency
    let gw = Gateway::start_with(
        &base,
        &[
            "--openai-upstream",
            &format!("{base}/oa"),
            "--anthropic-upstream",
            &format!("{base}/ant"),
            "--anthropic-api-key",
            "sk-ant-independent",
            "--openai-api-key",
            "sk-oa-independent",
            "--shared-idempotency",
        ],
    )
    .await;

    // 3a. Without Idempotency-Key: still must NOT replay
    let res = client()
        .post(gw.url("/v1/chat/completions"))
        .bearer_auth("sk-openai-primary")
        .json(&chat_req(false))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(ant_hits.load(Ordering::SeqCst), 0);

    // 3b. With Idempotency-Key (JSON): 503 on OpenAI -> cross-protocol failover to Anthropic
    let res = client()
        .post(gw.url("/v1/chat/completions"))
        .bearer_auth("sk-openai-primary")
        .header("idempotency-key", "k-json")
        .header("x-kestrel-task-id", "fo-task")
        .json(&chat_req(false))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let v: Value = res.json().await.unwrap();
    assert_eq!(v["choices"][0]["message"]["content"], "from-anthropic");
    assert_eq!(v["choices"][0]["finish_reason"], "stop");
    assert_eq!(v["usage"]["total_tokens"], 10);

    // 3c. With Idempotency-Key (SSE): 503 on OpenAI -> cross-protocol streaming failover to Anthropic
    let res = client()
        .post(gw.url("/v1/chat/completions"))
        .bearer_auth("sk-openai-primary")
        .header("idempotency-key", "k-sse")
        .header("x-kestrel-task-id", "fo-task")
        .json(&chat_req(true))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let sse = res.text().await.unwrap();
    assert!(sse.contains("from-anthropic"));
    assert!(sse.contains("\"finish_reason\":\"stop\""));
    assert!(sse.contains("\"total_tokens\":10"));
    assert!(sse.contains("data: [DONE]"));

    // 3d. Symmetric: POST /v1/messages 503 on Anthropic -> cross-protocol failover to OpenAI
    let res = client()
        .post(gw.url("/v1/messages"))
        .header("x-api-key", "sk-ant-primary")
        .header("idempotency-key", "k-msg")
        .json(&json!({
            "model": "gpt-fallback",
            "max_tokens": 32,
            "messages": [{"role": "user", "content": "hi"}]
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let v: Value = res.json().await.unwrap();
    assert_eq!(v["content"][0]["text"], "from-openai");
    assert_eq!(v["stop_reason"], "end_turn");

    // 4. Responses API: pass-through preserves stateful fields; 503 failover only when
    //    stateless + shared-idempotency + Idempotency-Key + independent Anthropic credential.
    let resp_ok = client()
        .post(gw.url("/v1/responses"))
        .bearer_auth("sk-openai-primary")
        .header("x-kestrel-task-id", "resp-task")
        .json(&json!({"model": "gpt-5", "input": "ok", "previous_response_id": "resp_prev", "store": true}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp_ok.status(), StatusCode::OK);
    let resp_ok_json: Value = resp_ok.json().await.unwrap();
    assert_eq!(
        resp_ok_json["output"][0]["content"][0]["text"],
        "passthrough-ok"
    );

    // 4a. Without --shared-idempotency: stateless /v1/responses 503 must NOT replay
    let ant_before = ant_hits.load(Ordering::SeqCst);
    let resp_no_shared = client()
        .post(default_gw.url("/v1/responses"))
        .bearer_auth("sk-openai-primary")
        .header("idempotency-key", "k-resp-no-shared")
        .json(&json!({"model": "claude-fo", "input": "fail"}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp_no_shared.status(), StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(ant_hits.load(Ordering::SeqCst), ant_before);

    // 4b. Without independent --anthropic-api-key: stateless /v1/responses 503 must NOT fail over
    let resp_no_cred = client()
        .post(no_cred_gw.url("/v1/responses"))
        .bearer_auth("sk-openai-primary")
        .header("idempotency-key", "k-resp-no-cred")
        .json(&json!({"model": "claude-fo", "input": "fail"}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp_no_cred.status(), StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(ant_hits.load(Ordering::SeqCst), ant_before);

    // 4c. Without Idempotency-Key: stateless /v1/responses 503 must NOT replay
    let resp_no_key = client()
        .post(gw.url("/v1/responses"))
        .bearer_auth("sk-openai-primary")
        .json(&json!({"model": "claude-fo", "input": "fail"}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp_no_key.status(), StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(ant_hits.load(Ordering::SeqCst), ant_before);

    // 4d. Unresolvable stateful or non-equivalent /v1/responses on 503 must NOT cross-protocol fail over
    for (idx, stateful) in [
        json!({"model": "claude-fo", "input": "fail", "previous_response_id": "resp_prev"}),
        json!({"model": "claude-fo", "input": "fail", "background": true}),
        json!({"model": "claude-fo", "input": "fail", "truncation": "auto"}),
        json!({"model": "claude-fo", "input": "fail", "tools": [{"type": "file_search"}]}),
    ]
    .into_iter()
    .enumerate()
    {
        let res = client()
            .post(gw.url("/v1/responses"))
            .bearer_auth("sk-openai-primary")
            .header("idempotency-key", format!("k-resp-stateful-{idx}"))
            .json(&stateful)
            .send()
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::SERVICE_UNAVAILABLE, "{stateful}");
    }
    assert_eq!(
        ant_hits.load(Ordering::SeqCst),
        ant_before,
        "stateful/unsupported /v1/responses must never silently fail over to Anthropic"
    );

    // 4e. Stateless /v1/responses JSON 503 -> safe cross-protocol failover to Anthropic
    let resp_fo_json = client()
        .post(gw.url("/v1/responses"))
        .bearer_auth("sk-openai-primary")
        .header("idempotency-key", "k-resp-json")
        .header("x-kestrel-task-id", "fo-task")
        .json(&json!({"model": "claude-fo", "store": false, "input": "fail"}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp_fo_json.status(), StatusCode::OK);
    let v: Value = resp_fo_json.json().await.unwrap();
    assert_eq!(v["object"], "response");
    assert_eq!(v["status"], "completed");
    assert_eq!(v["output"][0]["content"][0]["text"], "from-anthropic");
    assert_eq!(v["usage"]["total_tokens"], 10);

    // 4f. Stateless /v1/responses SSE with multi-tool calls 503 -> safe streaming failover
    let resp_fo_sse = client()
        .post(gw.url("/v1/responses"))
        .bearer_auth("sk-openai-primary")
        .header("idempotency-key", "k-resp-sse")
        .header("x-kestrel-task-id", "fo-task")
        .json(&json!({
            "model": "claude-fo",
            "stream": true,
            "store": false,
            "tools": [{"type": "function", "name": "get", "parameters": {"type": "object"}}],
            "input": "fail"
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp_fo_sse.status(), StatusCode::OK);
    let sse = resp_fo_sse.text().await.unwrap();
    assert!(sse.contains("event: response.created"));
    assert!(sse.contains("event: response.output_item.added"));
    assert!(sse.contains("event: response.function_call_arguments.delta"));
    assert!(sse.contains("event: response.completed"));
    assert!(sse.contains("call_fo_1") && sse.contains("call_fo_2"));
    assert!(sse.contains("\"total_tokens\":10"));

    // 5. Status & privacy check: failover recorded, task budget counted once per request, no keys leaked
    let status: Value = client()
        .get(gw.url("/kestrel/status"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(status["failover_count"], 5);
    let text = status.to_string();
    for secret in [
        "sk-openai-primary",
        "sk-ant-primary",
        "sk-ant-independent",
        "sk-oa-independent",
    ] {
        assert!(!text.contains(secret), "status leaked {secret}");
    }
    let fo_task = status["tasks"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["id"] == "fo-task")
        .unwrap();
    assert_eq!(fo_task["requests"]["used"], 4);
    assert_eq!(fo_task["model_tokens"]["input"], 24);
    assert_eq!(fo_task["model_tokens"]["output"], 16);
    assert!(oa_hits.load(Ordering::SeqCst) > 0);
    task.abort();
}

#[tokio::test]
async fn responses_bridge_maps_stateless_multi_tools_stream_and_rejects_stateful() {
    let server = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", server.local_addr().unwrap());
    let hits = Arc::new(AtomicUsize::new(0));
    let hits_clone = Arc::clone(&hits);
    let app = Router::new().fallback(move |r: Request| {
        let hits = Arc::clone(&hits_clone);
        async move {
            hits.fetch_add(1, Ordering::SeqCst);
            assert_eq!(r.uri().path(), "/ant/v1/messages");
            assert_eq!(r.headers()["anthropic-version"], "2023-06-01");
            assert!(!r.headers().contains_key(header::AUTHORIZATION));
            let key = r.headers()["x-api-key"].to_str().unwrap().to_owned();
            assert!(
                key == "sk-ant-resp-secret" || key == "sk-ant-resp-direct",
                "unexpected key: {key}"
            );
            let req: Value =
                serde_json::from_slice(&to_bytes(r.into_body(), 10000).await.unwrap()).unwrap();
            assert_eq!(req["system"], "inst\n\ndev");
            assert_eq!(req["tools"][0]["name"], "get");
            assert_eq!(req["messages"][1]["role"], "assistant");
            assert_eq!(req["messages"][1]["content"][0]["type"], "tool_use");
            assert_eq!(req["messages"][1]["content"][1]["type"], "tool_use");
            assert_eq!(req["messages"][2]["role"], "user");
            assert_eq!(req["messages"][2]["content"][0]["type"], "tool_result");
            assert_eq!(req["messages"][2]["content"][0]["tool_use_id"], "c1");
            assert_eq!(req["messages"][2]["content"][1]["type"], "tool_result");
            assert_eq!(req["messages"][2]["content"][1]["tool_use_id"], "c2");

            if req["model"] == "error" {
                return (StatusCode::UNAUTHORIZED, "sensitive-resp-ant-error").into_response();
            }
            if req["model"] == "disconnect" {
                let partial = async_stream::stream! {
                    yield Ok::<_, std::io::Error>(axum::body::Bytes::from_static(
                        b"event: message_start\ndata: {\"type\":\"message_start\",\"message\":{\"id\":\"m_drop\",\"type\":\"message\",\"role\":\"assistant\",\"model\":\"claude\",\"content\":[],\"usage\":{\"input_tokens\":4,\"output_tokens\":0}}}\n\n",
                    ));
                    yield Ok(axum::body::Bytes::from_static(
                        b"event: content_block_start\ndata: {\"type\":\"content_block_start\",\"index\":0,\"content_block\":{\"type\":\"text\",\"text\":\"\"}}\n\n",
                    ));
                    sleep(Duration::from_millis(30)).await;
                    yield Err(std::io::Error::other("upstream dropped"));
                };
                return (
                    [(header::CONTENT_TYPE, "text/event-stream")],
                    Body::from_stream(partial),
                )
                    .into_response();
            }
            if req["model"] == "max_tokens" {
                let sse = concat!(
                    "event: message_start\ndata: {\"type\":\"message_start\",\"message\":{\"id\":\"msg_inc\",\"type\":\"message\",\"role\":\"assistant\",\"model\":\"claude-mock\",\"content\":[],\"usage\":{\"input_tokens\":5,\"output_tokens\":0}}}\n\n",
                    "event: content_block_start\ndata: {\"type\":\"content_block_start\",\"index\":0,\"content_block\":{\"type\":\"text\",\"text\":\"\"}}\n\n",
                    "event: content_block_delta\ndata: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"text_delta\",\"text\":\"partial\"}}\n\n",
                    "event: content_block_stop\ndata: {\"type\":\"content_block_stop\",\"index\":0}\n\n",
                    "event: message_delta\ndata: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"max_tokens\",\"stop_sequence\":null},\"usage\":{\"output_tokens\":2}}\n\n",
                    "event: message_stop\ndata: {\"type\":\"message_stop\"}\n\n"
                );
                return ([(header::CONTENT_TYPE, "text/event-stream")], sse).into_response();
            }
            if req["stream"] == true {
                let mut sse = String::new();
                for (ev, data) in [
                    (
                        "message_start",
                        json!({"type":"message_start","message":{"id":"msg_rs","type":"message","role":"assistant","model":"claude-mock","content":[],"stop_reason":null,"usage":{"input_tokens":8,"output_tokens":1}}}),
                    ),
                    ("ping", json!({"type":"ping"})),
                    (
                        "content_block_start",
                        json!({"type":"content_block_start","index":0,"content_block":{"type":"text","text":""}}),
                    ),
                    (
                        "content_block_delta",
                        json!({"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":"hi"}}),
                    ),
                    (
                        "content_block_stop",
                        json!({"type":"content_block_stop","index":0}),
                    ),
                    (
                        "content_block_start",
                        json!({"type":"content_block_start","index":1,"content_block":{"type":"tool_use","id":"t1","name":"get","input":{}}}),
                    ),
                    (
                        "content_block_delta",
                        json!({"type":"content_block_delta","index":1,"delta":{"type":"input_json_delta","partial_json":"{\"n\":"}}),
                    ),
                    (
                        "content_block_delta",
                        json!({"type":"content_block_delta","index":1,"delta":{"type":"input_json_delta","partial_json":"1}"}}),
                    ),
                    (
                        "content_block_stop",
                        json!({"type":"content_block_stop","index":1}),
                    ),
                    (
                        "content_block_start",
                        json!({"type":"content_block_start","index":2,"content_block":{"type":"tool_use","id":"t2","name":"get","input":{}}}),
                    ),
                    (
                        "content_block_stop",
                        json!({"type":"content_block_stop","index":2}),
                    ),
                    (
                        "message_delta",
                        json!({"type":"message_delta","delta":{"stop_reason":"tool_use","stop_sequence":null},"usage":{"output_tokens":6}}),
                    ),
                    ("message_stop", json!({"type":"message_stop"})),
                ] {
                    sse += &format!("event: {ev}\ndata: {data}\n\n");
                }
                return ([(header::CONTENT_TYPE, "text/event-stream")], sse).into_response();
            }
            Json(json!({
                "id": "msg_rj",
                "type": "message",
                "role": "assistant",
                "model": "claude-mock",
                "content": [
                    {"type": "text", "text": "ok"},
                    {"type": "tool_use", "id": "t1", "name": "get", "input": {"k": 1}},
                    {"type": "tool_use", "id": "t2", "name": "get", "input": {}}
                ],
                "stop_reason": "tool_use",
                "stop_sequence": null,
                "usage": {"input_tokens": 8, "output_tokens": 6}
            }))
            .into_response()
        }
    });
    let task = tokio::spawn(async move { axum::serve(server, app).await.unwrap() });
    let mut gateway = Gateway::start_with(
        &base,
        &[
            "--anthropic-upstream",
            &format!("{base}/ant"),
            "--anthropic-api-key",
            "sk-ant-resp-secret",
            "--max-task-requests",
            "10",
        ],
    )
    .await;
    let body_for = |model: &str, stream: bool| {
        json!({
            "model": model,
            "instructions": "inst",
            "stream": stream,
            "store": false,
            "tools": [{"type": "function", "name": "get", "parameters": {"type": "object"}}],
            "input": [
                {"type": "message", "role": "developer", "content": [{"type": "input_text", "text": "dev"}]},
                {"type": "message", "role": "user", "content": [{"type": "input_text", "text": "hi"}]},
                {"type": "function_call", "call_id": "c1", "name": "get", "arguments": "{}"},
                {"type": "function_call", "call_id": "c2", "name": "get", "arguments": "{\"k\":2}"},
                {"type": "function_call_output", "call_id": "c1", "output": "ok"},
                {"type": "function_call_output", "call_id": "c2", "output": "done"}
            ]
        })
    };

    // 1. Non-streaming JSON
    let resp = client()
        .post(gateway.url("/bridge/v1/responses"))
        .bearer_auth("sk-openai-resp-secret")
        .header("x-kestrel-task-id", "resp-bridge-task")
        .json(&body_for("claude-mock", false))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let v: Value = resp.json().await.unwrap();
    assert_eq!(v["object"], "response");
    assert_eq!(v["status"], "completed");
    assert_eq!(v["output"][0]["type"], "message");
    assert_eq!(v["output"][0]["content"][0]["text"], "ok");
    assert_eq!(v["output"][1]["type"], "function_call");
    assert_eq!(v["output"][1]["call_id"], "t1");
    assert_eq!(v["output"][2]["call_id"], "t2");
    assert_eq!(v["output"][2]["arguments"], "{}");
    assert_eq!(
        v["usage"],
        json!({"input_tokens": 8, "output_tokens": 6, "total_tokens": 14})
    );

    // 2. Streaming SSE with text + parallel tools (including empty {}) + usage
    let resp = client()
        .post(gateway.url("/bridge/v1/responses"))
        .bearer_auth("sk-openai-resp-secret")
        .header("x-kestrel-task-id", "resp-bridge-task")
        .json(&body_for("claude-mock", true))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let sse = resp.text().await.unwrap();
    let events: Vec<Value> = sse
        .lines()
        .filter_map(|l| l.strip_prefix("data: "))
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(events.first().unwrap()["type"], "response.created");
    let last = events.last().unwrap();
    assert_eq!(last["type"], "response.completed");
    assert_eq!(last["response"]["output"][0]["content"][0]["text"], "hi");
    assert_eq!(last["response"]["output"][1]["call_id"], "t1");
    assert_eq!(last["response"]["output"][1]["arguments"], "{\"n\":1}");
    assert_eq!(last["response"]["output"][2]["call_id"], "t2");
    assert_eq!(last["response"]["output"][2]["arguments"], "{}");
    assert_eq!(last["response"]["usage"]["total_tokens"], 14);

    // 3. Streaming max_tokens -> response.incomplete
    let resp = client()
        .post(gateway.url("/bridge/v1/responses"))
        .bearer_auth("sk-openai-resp-secret")
        .json(&body_for("max_tokens", true))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let inc_sse = resp.text().await.unwrap();
    assert!(inc_sse.contains("event: response.incomplete"));
    assert!(inc_sse.contains("\"max_output_tokens\""));

    // 4. Upstream HTTP error sanitized
    let resp = client()
        .post(gateway.url("/bridge/v1/responses"))
        .bearer_auth("sk-openai-resp-secret")
        .json(&body_for("error", false))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
    let err_text = resp.text().await.unwrap();
    assert!(!err_text.contains("sensitive-resp-ant-error"));
    assert!(err_text.contains("authentication_error"));

    // 5. Upstream disconnect never emits response.completed and logs complete=false
    let resp = client()
        .post(gateway.url("/bridge/v1/responses"))
        .bearer_auth("sk-openai-resp-secret")
        .json(&body_for("disconnect", true))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let mut streamed = Vec::new();
    let mut resp = resp;
    let mut stream_err = false;
    loop {
        match resp.chunk().await {
            Ok(Some(c)) => streamed.extend_from_slice(&c),
            Ok(None) => break,
            Err(_) => {
                stream_err = true;
                break;
            }
        }
    }
    let body_str = String::from_utf8_lossy(&streamed);
    assert!(stream_err || body_str.contains("upstream_stream_error"));
    assert!(!body_str.contains("response.completed"));
    let mut saw_incomplete = false;
    for _ in 0..10 {
        let ev = event_kind(&mut gateway.events, "response_usage").await;
        if ev["complete"] == false {
            saw_incomplete = true;
            break;
        }
    }
    assert!(saw_incomplete, "expected complete=false response_usage");

    // 6. Explicit rejection of unsupported stateful operations & non-equivalent fields (zero upstream hits)
    let before_reject = hits.load(Ordering::SeqCst);
    for (req_body, expected_code) in [
        (
            json!({"model": "claude-mock", "input": "hi", "previous_response_id": "resp_unknown_1"}),
            "unsupported_stateful_responses",
        ),
        (
            json!({"model": "claude-mock", "input": "hi", "background": true}),
            "unsupported_stateful_responses",
        ),
        (
            json!({"model": "claude-mock", "input": [{"type": "item_reference", "id": "i1"}]}),
            "unsupported_stateful_responses",
        ),
        (
            json!({"model": "claude-mock", "input": "hi", "tools": [{"type": "file_search"}]}),
            "unsupported_responses_tool",
        ),
        (
            json!({"model": "claude-mock", "input": "hi", "truncation": "auto"}),
            "unsupported_responses_field",
        ),
        (
            json!({"model": "claude-mock", "input": [{"type": "message", "role": "user", "content": [{"type": "input_audio", "input_audio": {"data": "AA==", "format": "wav"}}]}]}),
            "unsupported_responses_item",
        ),
    ] {
        let r = client()
            .post(gateway.url("/bridge/v1/responses"))
            .bearer_auth("sk-openai-resp-secret")
            .json(&req_body)
            .send()
            .await
            .unwrap();
        assert_eq!(r.status(), StatusCode::BAD_REQUEST, "{req_body}");
        assert_eq!(r.headers()["x-should-retry"], "false");
        let err: Value = r.json().await.unwrap();
        assert_eq!(err["error"]["code"], expected_code, "{err}");
    }
    for (method, path) in [
        (reqwest::Method::GET, "/bridge/v1/responses/resp_1"),
        (reqwest::Method::DELETE, "/bridge/v1/responses/resp_1"),
        (reqwest::Method::POST, "/bridge/v1/responses/resp_1/cancel"),
        (reqwest::Method::GET, "/bridge/v1/responses"),
    ] {
        let r = client()
            .request(method, gateway.url(path))
            .bearer_auth("sk-openai-resp-secret")
            .send()
            .await
            .unwrap();
        assert_eq!(r.status(), StatusCode::BAD_REQUEST, "{path}");
        assert_eq!(r.headers()["x-should-retry"], "false");
        let err: Value = r.json().await.unwrap();
        assert_eq!(err["error"]["code"], "unsupported_stateful_responses");
    }
    assert_eq!(
        hits.load(Ordering::SeqCst),
        before_reject,
        "rejected stateful/unsupported bridge requests must never reach upstream"
    );

    // 7. Privacy & task budget check
    let status: Value = client()
        .get(gateway.url("/kestrel/status"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let status_text = status.to_string();
    for secret in ["sk-ant-resp-secret", "sk-openai-resp-secret"] {
        assert!(!status_text.contains(secret), "status leaked {secret}");
    }
    let tasks = status["tasks"].as_array().unwrap();
    assert_eq!(tasks.len(), 1);
    assert_eq!(tasks[0]["id"], "resp-bridge-task");
    assert_eq!(tasks[0]["requests"]["used"], 2);
    assert_eq!(tasks[0]["model_tokens"]["input"], 16);
    assert_eq!(tasks[0]["model_tokens"]["output"], 12);

    // 8. Auth boundary without --anthropic-api-key: refuse OpenAI Bearer, allow explicit x-api-key
    let no_key_gw =
        Gateway::start_with(&base, &["--anthropic-upstream", &format!("{base}/ant")]).await;
    let before = hits.load(Ordering::SeqCst);
    let refused = client()
        .post(no_key_gw.url("/bridge/v1/responses"))
        .bearer_auth("sk-openai-resp-secret")
        .json(&body_for("claude-mock", false))
        .send()
        .await
        .unwrap();
    assert_eq!(refused.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(
        hits.load(Ordering::SeqCst),
        before,
        "must not call Anthropic with OpenAI Authorization"
    );
    let ok = client()
        .post(no_key_gw.url("/bridge/v1/responses"))
        .header("x-api-key", "sk-ant-resp-direct")
        .json(&body_for("claude-mock", false))
        .send()
        .await
        .unwrap();
    assert_eq!(ok.status(), StatusCode::OK);
    task.abort();
}

#[tokio::test]
async fn responses_passthrough_sse_validates_lifecycle_and_disconnect() {
    let server = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", server.local_addr().unwrap());
    let app = Router::new().fallback(|r: Request| async move {
        let path = r.uri().path().to_owned();
        if path == "/oa/v1/responses/resp_123" {
            return Json(json!({"id": "resp_123", "status": "completed"})).into_response();
        }
        assert_eq!(path, "/oa/v1/responses");
        let req: Value =
            serde_json::from_slice(&to_bytes(r.into_body(), 10000).await.unwrap()).unwrap();
        let mode = req["input"].as_str().unwrap_or("");
        match mode {
            "valid" => {
                let body = concat!(
                    "event: response.created\ndata: {\"type\":\"response.created\",\"response\":{\"id\":\"resp_ok\",\"status\":\"in_progress\"}}\n\n",
                    "event: response.output_item.added\ndata: {\"type\":\"response.output_item.added\",\"output_index\":0,\"item\":{\"type\":\"message\",\"id\":\"msg_1\",\"role\":\"assistant\",\"status\":\"in_progress\",\"content\":[]}}\n\n",
                    "event: response.output_text.delta\ndata: {\"type\":\"response.output_text.delta\",\"output_index\":0,\"content_index\":0,\"item_id\":\"msg_1\",\"delta\":\"hello\"}\n\n",
                    "event: response.output_item.done\ndata: {\"type\":\"response.output_item.done\",\"output_index\":0,\"item\":{\"type\":\"message\",\"id\":\"msg_1\",\"role\":\"assistant\",\"status\":\"completed\",\"content\":[{\"type\":\"output_text\",\"text\":\"hello\",\"annotations\":[]}]}}\n\n",
                    "event: response.completed\ndata: {\"type\":\"response.completed\",\"response\":{\"id\":\"resp_ok\",\"status\":\"completed\",\"output\":[],\"usage\":{\"input_tokens\":3,\"output_tokens\":2,\"total_tokens\":5}}}\n\n"
                );
                sse(Body::from(body))
            }
            "truncated" => {
                let body = concat!(
                    "event: response.created\ndata: {\"type\":\"response.created\",\"response\":{\"id\":\"resp_tr\",\"status\":\"in_progress\"}}\n\n",
                    "event: response.output_item.added\ndata: {\"type\":\"response.output_item.added\",\"output_index\":0,\"item\":{\"type\":\"message\",\"id\":\"msg_1\",\"role\":\"assistant\",\"status\":\"in_progress\",\"content\":[]}}\n\n",
                    "event: response.output_text.delta\ndata: {\"type\":\"response.output_text.delta\",\"output_index\":0,\"content_index\":0,\"item_id\":\"msg_1\",\"delta\":\"half\"}\n\n"
                );
                sse(Body::from(body))
            }
            "unclosed_item" => {
                let body = concat!(
                    "event: response.created\ndata: {\"type\":\"response.created\",\"response\":{\"id\":\"resp_uc\",\"status\":\"in_progress\"}}\n\n",
                    "event: response.output_item.added\ndata: {\"type\":\"response.output_item.added\",\"output_index\":0,\"item\":{\"type\":\"message\",\"id\":\"msg_1\",\"role\":\"assistant\",\"status\":\"in_progress\",\"content\":[]}}\n\n",
                    "event: response.completed\ndata: {\"type\":\"response.completed\",\"response\":{\"id\":\"resp_uc\",\"status\":\"completed\",\"output\":[]}}\n\n"
                );
                sse(Body::from(body))
            }
            "bad_tool_args" => {
                let body = concat!(
                    "event: response.created\ndata: {\"type\":\"response.created\",\"response\":{\"id\":\"resp_bt\",\"status\":\"in_progress\"}}\n\n",
                    "event: response.output_item.added\ndata: {\"type\":\"response.output_item.added\",\"output_index\":0,\"item\":{\"type\":\"function_call\",\"id\":\"fc_1\",\"call_id\":\"c1\",\"name\":\"f\",\"arguments\":\"\",\"status\":\"in_progress\"}}\n\n",
                    "event: response.output_item.done\ndata: {\"type\":\"response.output_item.done\",\"output_index\":0,\"item\":{\"type\":\"function_call\",\"id\":\"fc_1\",\"call_id\":\"c1\",\"name\":\"f\",\"arguments\":\"{\",\"status\":\"completed\"}}\n\n",
                    "event: response.completed\ndata: {\"type\":\"response.completed\",\"response\":{\"id\":\"resp_bt\",\"status\":\"completed\",\"output\":[]}}\n\n"
                );
                sse(Body::from(body))
            }
            "disconnect" => {
                let stream = async_stream::stream! {
                    yield Ok::<_, std::io::Error>(Bytes::from_static(
                        b"event: response.created\ndata: {\"type\":\"response.created\",\"response\":{\"id\":\"resp_dc\",\"status\":\"in_progress\"}}\n\n",
                    ));
                    sleep(Duration::from_millis(20)).await;
                    yield Err(std::io::Error::other("upstream disconnected"));
                };
                sse(Body::from_stream(stream))
            }
            _ => StatusCode::BAD_REQUEST.into_response(),
        }
    });
    let task = tokio::spawn(async move { axum::serve(server, app).await.unwrap() });
    let mut gateway =
        Gateway::start_with(&base, &["--openai-upstream", &format!("{base}/oa")]).await;

    // Stateful sub-resource GET /v1/responses/{id} passes through to --openai-upstream.
    let get_resp = client()
        .get(gateway.url("/v1/responses/resp_123"))
        .bearer_auth("sk-oa")
        .send()
        .await
        .unwrap();
    assert_eq!(get_resp.status(), StatusCode::OK);
    let get_json: Value = get_resp.json().await.unwrap();
    assert_eq!(get_json["id"], "resp_123");
    let _ = event_kind(&mut gateway.events, "response_usage").await;

    // Valid Responses SSE passes through cleanly with complete=true and usage.
    let ok = client()
        .post(gateway.url("/v1/responses"))
        .bearer_auth("sk-oa")
        .json(&json!({"model": "gpt-5", "stream": true, "previous_response_id": "resp_prev", "input": "valid"}))
        .send()
        .await
        .unwrap();
    assert_eq!(ok.status(), StatusCode::OK);
    let ok_text = ok.text().await.unwrap();
    assert!(ok_text.contains("event: response.completed"));
    let usage = event_kind(&mut gateway.events, "response_usage").await;
    assert_eq!(usage["complete"], true);
    assert_eq!(usage["model_tokens"]["total"], 5);

    // Truncated, lifecycle-violating, malformed-tool, and disconnected streams all abort with complete=false.
    for (mode, expected_reason) in [
        ("truncated", "incomplete_responses_stream"),
        ("unclosed_item", "responses_lifecycle_error"),
        ("bad_tool_args", "invalid_responses_sse"),
        ("disconnect", "upstream_body_error"),
    ] {
        let resp = client()
            .post(gateway.url("/v1/responses"))
            .bearer_auth("sk-oa")
            .json(&json!({"model": "gpt-5", "stream": true, "input": mode}))
            .send()
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK, "{mode}");
        let mut stream = resp.bytes_stream();
        let mut saw_err = false;
        let mut collected = Vec::new();
        while let Some(item) = stream.next().await {
            match item {
                Ok(c) => collected.extend_from_slice(&c),
                Err(_) => {
                    saw_err = true;
                    break;
                }
            }
        }
        assert!(saw_err, "expected stream body error for {mode}");
        let body_str = String::from_utf8_lossy(&collected);
        assert!(
            !body_str.contains("response.completed"),
            "{mode} must not emit response.completed"
        );
        let mut saw_reason = false;
        let mut saw_incomplete = false;
        for _ in 0..8 {
            let ev = next_event(&mut gateway.events).await;
            if ev["event"] == "request" && ev["reason"] == expected_reason {
                saw_reason = true;
            }
            if ev["event"] == "response_usage" && ev["complete"] == false {
                saw_incomplete = true;
            }
            if saw_reason && saw_incomplete {
                break;
            }
        }
        assert!(saw_reason, "expected {expected_reason} log for {mode}");
        assert!(saw_incomplete, "expected complete=false for {mode}");
    }
    task.abort();
}
