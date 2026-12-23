use std::{
    net::SocketAddr,
    path::Path,
    process::{Command, Stdio},
    sync::{Arc, Mutex},
    time::Duration,
};

use axum::{
    Json, Router,
    http::{HeaderMap, StatusCode},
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
        .env_remove("MAGPIE_RUST_PRIVACY")
        .env_remove("MAGPIE_RUST_SHARE")
        .env_remove("MAGPIE_RUST_REQUIRE_KEY_LOCAL")
        .env_remove("MAGPIE_RUST_CLOCK_OFFSET_SECS");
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
    stderr_lines: Arc<Mutex<Vec<String>>>,
}

impl RunningGateway {
    async fn start(home: &Path, extra_args: &[&str], envs: &[(&str, &str)]) -> Self {
        let mut cmd = tokio::process::Command::new(bin());
        cmd.arg("serve")
            .args(["--listen", "127.0.0.1:0"])
            .args(extra_args)
            .env("HOME", home)
            .env("USERPROFILE", home)
            .env("XDG_CONFIG_HOME", home.join(".config"))
            .env_remove("MAGPIE_RUST_CONFIG")
            .env_remove("MAGPIE_RUST_HOME")
            .env_remove("MAGPIE_RUST_UPSTREAM")
            .env_remove("MAGPIE_RUST_LISTEN")
            .env_remove("MAGPIE_RUST_PRIVACY")
            .env_remove("MAGPIE_RUST_SHARE")
            .env_remove("MAGPIE_RUST_REQUIRE_KEY_LOCAL")
            .env_remove("MAGPIE_RUST_CLOCK_OFFSET_SECS")
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .kill_on_drop(true);
        for (k, v) in envs {
            cmd.env(k, v);
        }
        let mut child = cmd.spawn().expect("spawn gateway");
        let stderr = child.stderr.take().unwrap();
        let mut lines = BufReader::new(stderr).lines();
        let captured = Arc::new(Mutex::new(Vec::<String>::new()));
        let addr = tokio::time::timeout(Duration::from_secs(5), async {
            while let Ok(Some(line)) = lines.next_line().await {
                captured.lock().unwrap().push(line.clone());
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
        let cap_bg = Arc::clone(&captured);
        tokio::spawn(async move {
            while let Ok(Some(line)) = lines.next_line().await {
                cap_bg.lock().unwrap().push(line);
            }
        });
        Self {
            addr,
            child,
            stderr_lines: captured,
        }
    }
}

impl Drop for RunningGateway {
    fn drop(&mut self) {
        let _ = self.child.start_kill();
    }
}

#[tokio::test]
async fn lan_share_caller_key_auth_quotas_reset_and_status_protection() {
    let home = tempfile::tempdir().unwrap();
    let seen_auth = Arc::new(Mutex::new(Vec::<Option<String>>::new()));
    let seen_auth_c = Arc::clone(&seen_auth);

    let mock_app = Router::new().route(
        "/v1/chat/completions",
        post(move |headers: HeaderMap, Json(body): Json<Value>| {
            let seen_auth_c = Arc::clone(&seen_auth_c);
            async move {
                let auth = headers
                    .get("authorization")
                    .and_then(|v| v.to_str().ok())
                    .map(str::to_owned);
                seen_auth_c.lock().unwrap().push(auth);
                Json(json!({
                    "id": "chatcmpl_share_1",
                    "object": "chat.completion",
                    "model": body["model"],
                    "choices": [{"index": 0, "message": {"role": "assistant", "content": "ok"}, "finish_reason": "stop"}],
                    "usage": {"prompt_tokens": 600, "completion_tokens": 500}
                }))
            }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let mock_addr = listener.local_addr().unwrap();
    let server = tokio::spawn(async move { axum::serve(listener, mock_app).await.unwrap() });

    run_ok(
        home.path(),
        &[
            "provider",
            "add",
            "p1",
            "--protocol",
            "openai",
            "--base-url",
            &format!("http://{mock_addr}"),
            "--api-key",
            "upstream-secret-key",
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
            &format!("http://{mock_addr}"),
            "--api-key",
            "upstream-secret-key",
        ],
        &[],
    );

    // Enable LAN sharing with --require-key-local so we can exercise full enforcement on loopback.
    let share_out = run_ok(
        home.path(),
        &[
            "share",
            "on",
            "--listen",
            "0.0.0.0:18795",
            "--require-key-local",
        ],
        &[],
    );
    assert!(share_out.contains("LAN sharing enabled"), "{share_out}");
    assert!(share_out.contains("LAN URL:"), "{share_out}");

    // Add caller key with daily limit = 1000 tokens, allowed model = p1/gpt-5.5.
    let key_out = run_ok(
        home.path(),
        &[
            "key",
            "add",
            "alice",
            "--daily-tokens",
            "1000",
            "--monthly-usd",
            "5.0",
            "--models",
            "p1/gpt-5.5",
        ],
        &[],
    );
    let raw_key = key_out
        .lines()
        .find_map(|l| l.split("save it now): ").nth(1))
        .expect("raw key printed once")
        .trim()
        .to_owned();
    assert!(raw_key.starts_with("mgp_"), "raw_key={raw_key}");

    // Raw key MUST NOT be on disk in magpie.json, and key list MUST NOT print raw key or hash.
    let magpie_json =
        std::fs::read_to_string(home.path().join(".config/magpie-rust/magpie.json")).unwrap();
    assert!(!magpie_json.contains(&raw_key), "raw key leaked to disk!");
    assert!(magpie_json.contains("key_hash"), "expected SHA-256 hash");

    let key_list = run_ok(home.path(), &["key", "list"], &[]);
    assert!(key_list.contains("alice"), "{key_list}");
    assert!(!key_list.contains(&raw_key), "key list leaked raw key!");

    let gw = RunningGateway::start(home.path(), &[], &[]).await;
    let client = reqwest::Client::new();

    // 1. Missing key -> 401
    let r_missing = client
        .post(format!("http://{}/v1/chat/completions", gw.addr))
        .json(&json!({"model": "p1/gpt-5.5", "messages": [{"role": "user", "content": "hi"}]}))
        .send()
        .await
        .unwrap();
    assert_eq!(r_missing.status(), StatusCode::UNAUTHORIZED);

    // 2. Wrong key -> 401
    let r_wrong = client
        .post(format!("http://{}/v1/chat/completions", gw.addr))
        .header("authorization", "Bearer mgp_wrong_key_0000000000000000")
        .json(&json!({"model": "p1/gpt-5.5", "messages": [{"role": "user", "content": "hi"}]}))
        .send()
        .await
        .unwrap();
    assert_eq!(r_wrong.status(), StatusCode::UNAUTHORIZED);

    // 3. /api/status without key -> 401; with valid key -> 200 (and no key/hash leak)
    let st_no_key = client
        .get(format!("http://{}/api/status", gw.addr))
        .send()
        .await
        .unwrap();
    assert_eq!(st_no_key.status(), StatusCode::UNAUTHORIZED);
    let st_ok = client
        .get(format!("http://{}/api/status", gw.addr))
        .header("x-magpie-key", &raw_key)
        .send()
        .await
        .unwrap();
    assert_eq!(st_ok.status(), StatusCode::OK);
    let st_text = st_ok.text().await.unwrap();
    assert!(!st_text.contains(&raw_key), "/api/status leaked caller key");
    assert!(!st_text.contains("key_hash"), "/api/status leaked key_hash");

    // 4. Disallowed model -> 403
    let r_forbidden = client
        .post(format!("http://{}/v1/chat/completions", gw.addr))
        .header("authorization", format!("Bearer {raw_key}"))
        .json(&json!({"model": "p2/gpt-5.5", "messages": [{"role": "user", "content": "hi"}]}))
        .send()
        .await
        .unwrap();
    assert_eq!(r_forbidden.status(), StatusCode::FORBIDDEN);

    // 5. Valid key + allowed model -> 200 OK (consumes 1100 tokens > 1000 daily limit)
    let r_ok = client
        .post(format!("http://{}/v1/chat/completions", gw.addr))
        .header("authorization", format!("Bearer {raw_key}"))
        .json(&json!({"model": "p1/gpt-5.5", "messages": [{"role": "user", "content": "ok-1"}]}))
        .send()
        .await
        .unwrap();
    assert_eq!(r_ok.status(), StatusCode::OK);
    let _body: Value = r_ok.json().await.unwrap();

    // Upstream received provider's upstream-secret-key, NEVER alice's mgp_ caller key!
    assert_eq!(
        seen_auth.lock().unwrap()[0].as_deref(),
        Some("Bearer upstream-secret-key")
    );

    // 6. Next request exceeds daily_tokens -> 429 with limit_name + reset_at + Retry-After
    let r_429 = client
        .post(format!("http://{}/v1/chat/completions", gw.addr))
        .header("authorization", format!("Bearer {raw_key}"))
        .json(&json!({"model": "p1/gpt-5.5", "messages": [{"role": "user", "content": "ok-2"}]}))
        .send()
        .await
        .unwrap();
    assert_eq!(r_429.status(), StatusCode::TOO_MANY_REQUESTS);
    assert!(r_429.headers().contains_key("retry-after"));
    let body_429: Value = r_429.json().await.unwrap();
    assert_eq!(body_429["error"]["limit_name"], "daily_tokens");
    assert!(
        body_429["error"]["reset_at"]
            .as_str()
            .is_some_and(|s| s.ends_with("T00:00:00Z")),
        "429 body={body_429}"
    );
    assert!(body_429["error"]["reset_in_seconds"].as_u64().unwrap() >= 1);

    // 7. Quota shows By Caller summary
    let quota_human = run_ok(home.path(), &["quota"], &[]);
    assert!(quota_human.contains("By Caller:"), "{quota_human}");
    assert!(quota_human.contains("alice"), "{quota_human}");
    let quota_json: Value =
        serde_json::from_str(&run_ok(home.path(), &["quota", "--json"], &[])).unwrap();
    assert_eq!(quota_json["by_caller"]["alice"]["input_tokens"], 600);
    assert_eq!(quota_json["by_caller"]["alice"]["output_tokens"], 500);

    // Verify zero leaks of raw_key in gateway stderr logs or usage.jsonl!
    let stderr_joined = gw.stderr_lines.lock().unwrap().join("\n");
    assert!(
        !stderr_joined.contains(&raw_key),
        "raw caller key leaked to stderr logs"
    );
    let usage_jsonl =
        std::fs::read_to_string(home.path().join(".config/magpie-rust/usage.jsonl")).unwrap();
    assert!(
        !usage_jsonl.contains(&raw_key),
        "raw caller key leaked to usage.jsonl"
    );
    drop(gw);

    // 8. After daily reset (+90,000 seconds = next UTC day), alice can call again -> 200 OK!
    let gw_next_day = RunningGateway::start(
        home.path(),
        &[],
        &[("MAGPIE_RUST_CLOCK_OFFSET_SECS", "90000")],
    )
    .await;
    let r_after_reset = client
        .post(format!("http://{}/v1/chat/completions", gw_next_day.addr))
        .header("authorization", format!("Bearer {raw_key}"))
        .json(
            &json!({"model": "p1/gpt-5.5", "messages": [{"role": "user", "content": "next-day"}]}),
        )
        .send()
        .await
        .unwrap();
    assert_eq!(r_after_reset.status(), StatusCode::OK);
    drop(gw_next_day);

    // 9. Without --require-key-local, loopback request works without a key.
    run_ok(
        home.path(),
        &["share", "on", "--listen", "0.0.0.0:18795"],
        &[],
    );
    let gw_exempt = RunningGateway::start(home.path(), &[], &[]).await;
    let r_local_ok = client
        .post(format!("http://{}/v1/chat/completions", gw_exempt.addr))
        .json(&json!({"model": "p1/gpt-5.5", "messages": [{"role": "user", "content": "local"}]}))
        .send()
        .await
        .unwrap();
    assert_eq!(r_local_ok.status(), StatusCode::OK);
    drop(gw_exempt);

    // Remove key works cleanly.
    run_ok(home.path(), &["key", "remove", "alice"], &[]);
    run_ok(home.path(), &["share", "off"], &[]);
    server.abort();
}

#[tokio::test]
async fn pace_routing_allocates_by_remaining_quota_over_time_to_reset() {
    let home = tempfile::tempdir().unwrap();

    // p_small reports 10,000 tokens per request; p_large reports 25,000 tokens per request.
    let small_app = Router::new().route(
        "/v1/chat/completions",
        post(move |Json(body): Json<Value>| async move {
            Json(json!({
                "id": "c_small",
                "object": "chat.completion",
                "model": body["model"],
                "choices": [{"index": 0, "message": {"role": "assistant", "content": "small"}, "finish_reason": "stop"}],
                "usage": {"prompt_tokens": 6000, "completion_tokens": 4000}
            }))
        }),
    );
    let large_app = Router::new().route(
        "/v1/chat/completions",
        post(move |Json(body): Json<Value>| async move {
            Json(json!({
                "id": "c_large",
                "object": "chat.completion",
                "model": body["model"],
                "choices": [{"index": 0, "message": {"role": "assistant", "content": "large"}, "finish_reason": "stop"}],
                "usage": {"prompt_tokens": 15000, "completion_tokens": 10000}
            }))
        }),
    );

    let l1 = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let a1 = l1.local_addr().unwrap();
    let s1 = tokio::spawn(async move { axum::serve(l1, small_app).await.unwrap() });

    let l2 = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let a2 = l2.local_addr().unwrap();
    let s2 = tokio::spawn(async move { axum::serve(l2, large_app).await.unwrap() });

    // p_small: daily quota 10,000; p_large: daily quota 50,000.
    // Note: p_small is declared FIRST in the group so we prove `pace` ignores declaration order!
    run_ok(
        home.path(),
        &[
            "provider",
            "add",
            "p_small",
            "--protocol",
            "openai",
            "--base-url",
            &format!("http://{a1}"),
            "--api-key",
            "k1",
            "--quota-limit",
            "10000",
            "--quota-reset",
            "daily",
        ],
        &[],
    );
    run_ok(
        home.path(),
        &[
            "provider",
            "add",
            "p_large",
            "--protocol",
            "openai",
            "--base-url",
            &format!("http://{a2}"),
            "--api-key",
            "k2",
            "--quota-limit",
            "50000",
            "--quota-reset",
            "daily",
        ],
        &[],
    );
    run_ok(
        home.path(),
        &[
            "group",
            "add",
            "paced",
            "models=p_small/gpt-5.5,p_large/gpt-5.5",
            "routing=pace",
        ],
        &[],
    );

    let gw = RunningGateway::start(home.path(), &[], &[]).await;
    let client = reqwest::Client::new();
    let mut picks = Vec::new();
    for i in 0..4 {
        let resp = client
            .post(format!("http://{}/v1/chat/completions", gw.addr))
            .header("authorization", "Bearer dummy")
            .json(&json!({
                "model": "group/paced",
                "messages": [{"role": "user", "content": format!("req-{i}")}]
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
        let _b: Value = resp.json().await.unwrap();
        picks.push(prov);
    }

    // Expected pace routing (both reset at same UTC midnight):
    // Req 0: p_large rem=50k > p_small rem=10k  -> picks p_large (now p_large rem=25k)
    // Req 1: p_large rem=25k > p_small rem=10k  -> picks p_large (now p_large rem=0, exhausted!)
    // Req 2: p_small rem=10k > p_large rem=0    -> picks p_small (now p_small rem=0)
    // Req 3: both exhausted (0), lower used_in_window wins (10k < 50k) -> picks p_small
    assert_eq!(picks, vec!["p_large", "p_large", "p_small", "p_small"]);

    drop(gw);
    s1.abort();
    s2.abort();
}
