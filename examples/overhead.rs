//! Measures Magpie-Rust's own overhead against a local mock upstream.
//!
//! ```sh
//! cargo build --release --locked
//! cargo run --release --locked --example overhead -- target/release/magpie-rust
//! ```
//!
//! The mock answers instantly, so every extra microsecond comes from the extra
//! hop through Magpie-Rust. Each scenario runs the same requests straight at the
//! mock and then through Magpie-Rust, and reports both sides.
//!
//! Latency runs against Magpie-Rust with default settings. The throughput run uses
//! `--duplicate-window-ms 0`: with defaults, the duplicate tracker holds 4096
//! distinct requests per 2 s window, so above ~2048 distinct req/s Magpie-Rust
//! rejects with `duplicate_tracker_capacity` by design.

use std::{
    process::Stdio,
    time::{Duration, Instant},
};

use axum::{
    Router,
    body::{Body, Bytes, to_bytes},
    extract::Request,
    http::header,
    response::{IntoResponse, Response},
};
use futures_util::StreamExt;
use tokio::{
    io::{AsyncBufReadExt, BufReader},
    net::TcpListener,
    process::Command,
};

const WARMUP: usize = 200;
const SERIAL: usize = 2000;
const CONCURRENCY: usize = 32;
const LOAD_SECS: u64 = 5;

/// Anthropic-style streamed reply with 20 text deltas.
fn sse_body() -> String {
    let mut out = String::from(
        "event: message_start\ndata: {\"type\":\"message_start\",\"message\":{\"id\":\"msg_1\",\"role\":\"assistant\",\"content\":[],\"usage\":{\"input_tokens\":10,\"output_tokens\":1}}}\n\n",
    );
    for _ in 0..20 {
        out.push_str("event: content_block_delta\ndata: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"text_delta\",\"text\":\"mock token \"}}\n\n");
    }
    out.push_str("event: message_delta\ndata: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"end_turn\"},\"usage\":{\"output_tokens\":20}}\n\nevent: message_stop\ndata: {\"type\":\"message_stop\"}\n\n");
    out
}

const JSON_REPLY: &str = r#"{"id":"c1","object":"chat.completion","choices":[{"index":0,"message":{"role":"assistant","content":"mock-ok"},"finish_reason":"stop"}],"usage":{"prompt_tokens":10,"completion_tokens":2,"total_tokens":12}}"#;

async fn mock(request: Request) -> Response {
    let path = request.uri().path().to_owned();
    let _ = to_bytes(request.into_body(), 1 << 20).await;
    if path == "/v1/messages" {
        let events = sse_body();
        // Send each event as its own chunk, as a real model stream does.
        let chunks: Vec<_> = events
            .split_inclusive("\n\n")
            .map(|event| Ok::<_, std::io::Error>(Bytes::from(event.to_owned())))
            .collect();
        (
            [(header::CONTENT_TYPE, "text/event-stream")],
            Body::from_stream(futures_util::stream::iter(chunks)),
        )
            .into_response()
    } else {
        ([(header::CONTENT_TYPE, "application/json")], JSON_REPLY).into_response()
    }
}

/// A ~4 KiB request body with a unique marker, so duplicate blocking never fires.
fn request_body(stream: bool, n: usize) -> String {
    let filler = "x".repeat(4000);
    format!(
        r#"{{"model":"mock","stream":{stream},"max_tokens":64,"messages":[{{"role":"user","content":"{n} {filler}"}}]}}"#
    )
}

async fn one(client: &reqwest::Client, base: &str, stream: bool, n: usize) -> Duration {
    let path = if stream {
        "/v1/messages"
    } else {
        "/v1/chat/completions"
    };
    let start = Instant::now();
    let response = client
        .post(format!("{base}{path}"))
        .header("x-api-key", "sk-bench")
        .header(header::CONTENT_TYPE, "application/json")
        .body(request_body(stream, n))
        .send()
        .await
        .unwrap();
    if !response.status().is_success() {
        let status = response.status();
        panic!("{status}: {}", response.text().await.unwrap_or_default());
    }
    let mut body = response.bytes_stream();
    while let Some(chunk) = body.next().await {
        chunk.unwrap();
    }
    start.elapsed()
}

fn percentile(sorted: &[Duration], p: f64) -> f64 {
    let index = ((sorted.len() as f64 - 1.0) * p).round() as usize;
    sorted[index].as_secs_f64() * 1e6
}

async fn latency(client: &reqwest::Client, base: &str, stream: bool, offset: usize) -> (f64, f64) {
    for n in 0..WARMUP {
        one(client, base, stream, offset + n).await;
    }
    let mut samples = Vec::with_capacity(SERIAL);
    for n in 0..SERIAL {
        samples.push(one(client, base, stream, offset + WARMUP + n).await);
    }
    samples.sort();
    (percentile(&samples, 0.50), percentile(&samples, 0.99))
}

async fn throughput(client: &reqwest::Client, base: &str, stream: bool, offset: usize) -> f64 {
    let deadline = Instant::now() + Duration::from_secs(LOAD_SECS);
    let workers = (0..CONCURRENCY).map(|worker| {
        let client = client.clone();
        let base = base.to_owned();
        tokio::spawn(async move {
            let mut done = 0usize;
            while Instant::now() < deadline {
                one(&client, &base, stream, offset + worker * 10_000_000 + done).await;
                done += 1;
            }
            done
        })
    });
    let mut total = 0;
    for worker in workers {
        total += worker.await.unwrap();
    }
    total as f64 / LOAD_SECS as f64
}

fn rss_kib(pid: u32) -> u64 {
    let output = std::process::Command::new("ps")
        .args(["-o", "rss=", "-p", &pid.to_string()])
        .output()
        .unwrap();
    String::from_utf8_lossy(&output.stdout)
        .trim()
        .parse()
        .unwrap_or(0)
}

#[tokio::main]
async fn main() {
    let binary = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/release/magpie-rust".into());
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let upstream = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move {
        axum::serve(listener, Router::new().fallback(mock))
            .await
            .unwrap()
    });

    let (_defaults, gateway, pid) = start(&binary, &upstream, &[]).await;
    let (_loaded, load_gateway, load_pid) =
        start(&binary, &upstream, &["--duplicate-window-ms", "0"]).await;
    let idle = rss_kib(pid);

    let client = reqwest::Client::builder()
        .no_proxy()
        .pool_max_idle_per_host(CONCURRENCY)
        .build()
        .unwrap();
    println!(
        "magpie-rust {binary}, {SERIAL} serial requests after {WARMUP} warm-up, then {CONCURRENCY} concurrent for {LOAD_SECS}s"
    );
    println!(
        "{:<28} {:>10} {:>10} {:>10} {:>10} {:>12} {:>12}",
        "scenario", "direct p50", "via p50", "direct p99", "via p99", "direct req/s", "via req/s"
    );
    let mut peak = idle;
    for (name, stream, offset) in [
        ("non-streaming JSON", false, 0),
        ("streaming SSE (22 events)", true, 1_000_000_000),
    ] {
        let (direct_p50, direct_p99) = latency(&client, &upstream, stream, offset).await;
        let (via_p50, via_p99) = latency(&client, &gateway, stream, offset).await;
        let direct_rps = throughput(&client, &upstream, stream, offset + 100_000_000).await;
        let via_rps = throughput(&client, &load_gateway, stream, offset + 200_000_000).await;
        peak = peak.max(rss_kib(pid)).max(rss_kib(load_pid));
        println!(
            "{name:<28} {direct_p50:>8.0}us {via_p50:>8.0}us {direct_p99:>8.0}us {via_p99:>8.0}us {direct_rps:>12.0} {via_rps:>12.0}"
        );
        println!(
            "{:<28} added p50 {:.0}us, added p99 {:.0}us",
            "",
            via_p50 - direct_p50,
            via_p99 - direct_p99
        );
    }
    println!(
        "magpie-rust RSS: {:.1} MiB idle, {:.1} MiB after load",
        idle as f64 / 1024.0,
        peak.max(rss_kib(pid)).max(rss_kib(load_pid)) as f64 / 1024.0
    );
}

async fn start(
    binary: &str,
    upstream: &str,
    extra: &[&str],
) -> (tokio::process::Child, String, u32) {
    let mut child = Command::new(binary)
        .env("MAGPIE_RUST_CONFIG", "/nonexistent/magpie-rust.env")
        .args(["serve", "--listen", "127.0.0.1:0", "--upstream", upstream])
        .args(extra)
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .unwrap_or_else(|err| panic!("cannot start {binary}: {err}"));
    let pid = child.id().unwrap();
    let mut lines = BufReader::new(child.stderr.take().unwrap()).lines();
    let ready: serde_json::Value =
        serde_json::from_str(&lines.next_line().await.unwrap().unwrap()).unwrap();
    let gateway = format!("http://{}", ready["address"].as_str().unwrap());
    // Drain the per-request stderr logs, as a terminal would.
    tokio::spawn(async move { while let Ok(Some(_)) = lines.next_line().await {} });
    (child, gateway, pid)
}
