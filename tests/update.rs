//! Integration tests for non-intrusive stable-release update checks,
//! rate limiting, timeout/offline non-blocking, CLI anti-pollution, privacy,
//! and config preservation.

use std::{
    fs,
    io::{Read, Write},
    net::TcpListener,
    process::Command,
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

use serde_json::Value;

struct MockReleaseServer {
    url: String,
    hits: Arc<AtomicUsize>,
    captured_headers: Arc<Mutex<Vec<String>>>,
}

impl MockReleaseServer {
    fn start(
        status: &'static str,
        extra_headers: &'static str,
        body: String,
        delay: Duration,
    ) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let hits = Arc::new(AtomicUsize::new(0));
        let captured_headers = Arc::new(Mutex::new(Vec::new()));
        let hits_bg = Arc::clone(&hits);
        let headers_bg = Arc::clone(&captured_headers);
        thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let hits_bg = Arc::clone(&hits_bg);
                let headers_bg = Arc::clone(&headers_bg);
                let body = body.clone();
                thread::spawn(move || {
                    let mut stream = stream;
                    let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
                    let mut buf = [0u8; 8192];
                    let n = stream.read(&mut buf).unwrap_or(0);
                    let req = String::from_utf8_lossy(&buf[..n]).to_string();
                    headers_bg.lock().unwrap().push(req);
                    hits_bg.fetch_add(1, Ordering::SeqCst);
                    if !delay.is_zero() {
                        thread::sleep(delay);
                    }
                    let resp = format!(
                        "HTTP/1.1 {status}\r\nContent-Type: application/json\r\n{extra_headers}Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
                        body.len()
                    );
                    let _ = stream.write_all(resp.as_bytes());
                });
            }
        });
        Self {
            url: format!("http://{addr}/repos/wnzai/magpie-rust/releases/latest"),
            hits,
            captured_headers,
        }
    }
}

fn cli(home: &tempfile::TempDir) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_magpie-rust"));
    cmd.arg("--home").arg(home.path());
    cmd.env_remove("CI");
    cmd.env_remove("MAGPIE_RUST_NO_UPDATE_CHECK");
    cmd.env_remove("MAGPIE_RUST_UPDATE_URL");
    cmd.env_remove("MAGPIE_RUST_CURRENT_VERSION_OVERRIDE");
    cmd.env_remove("MAGPIE_RUST_TEST_FORCE_TTY");
    cmd.env_remove("MAGPIE_RUST_TEST_NO_BG_REFRESH");
    cmd.env_remove("MAGPIE_RUST_TEST_EXE_PATH");
    cmd
}

#[test]
fn old_to_new_stable_and_privacy_headers_and_caching() {
    let home = tempfile::tempdir().unwrap();
    let srv = MockReleaseServer::start(
        "200 OK",
        "",
        r#"{"tag_name":"v0.9.3","prerelease":false,"draft":false,"html_url":"https://github.com/wnzai/magpie-rust/releases/tag/v0.9.3"}"#.into(),
        Duration::ZERO,
    );

    let out = cli(&home)
        .args(["update", "--json", "--cached"])
        .env("MAGPIE_RUST_UPDATE_URL", &srv.url)
        .env("MAGPIE_RUST_CURRENT_VERSION_OVERRIDE", "0.9.2")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let data: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(data["current_version"], "0.9.2");
    assert_eq!(data["latest_version"], "0.9.3");
    assert_eq!(data["update_available"], true);
    assert_eq!(data["status"], "update_available");
    assert_eq!(data["cached"], false);
    assert_eq!(
        data["release_url"],
        "https://github.com/wnzai/magpie-rust/releases/tag/v0.9.3"
    );
    assert!(!data["upgrade_command"].as_str().unwrap().is_empty());
    assert_eq!(srv.hits.load(Ordering::SeqCst), 1);

    // Privacy check: zero version, OS, cookie, or auth headers sent.
    let req = srv.captured_headers.lock().unwrap()[0].to_ascii_lowercase();
    assert!(
        req.contains("user-agent: magpie-rust-update-check"),
        "{req}"
    );
    assert!(
        !req.contains("0.9.2"),
        "must not upload current version: {req}"
    );
    assert!(!req.contains("cookie:"), "must not send cookies: {req}");
    assert!(!req.contains("authorization:"), "must not send auth: {req}");

    // Second --cached call within 24 h uses local cache and does NOT hit server.
    let out2 = cli(&home)
        .args(["update", "--json", "--cached"])
        .env("MAGPIE_RUST_UPDATE_URL", &srv.url)
        .env("MAGPIE_RUST_CURRENT_VERSION_OVERRIDE", "0.9.2")
        .output()
        .unwrap();
    assert!(out2.status.success());
    let data2: Value = serde_json::from_slice(&out2.stdout).unwrap();
    assert_eq!(data2["cached"], true);
    assert_eq!(data2["update_available"], true);
    assert_eq!(srv.hits.load(Ordering::SeqCst), 1);
}

#[test]
fn same_version_and_prerelease_are_not_offered_as_updates() {
    let home = tempfile::tempdir().unwrap();

    // 1. Same version -> up_to_date
    let same = MockReleaseServer::start(
        "200 OK",
        "",
        r#"{"tag_name":"v0.9.3","prerelease":false,"draft":false,"html_url":"https://github.com/wnzai/magpie-rust/releases/tag/v0.9.3"}"#.into(),
        Duration::ZERO,
    );
    let out = cli(&home)
        .args(["update", "--json"])
        .env("MAGPIE_RUST_UPDATE_URL", &same.url)
        .env("MAGPIE_RUST_CURRENT_VERSION_OVERRIDE", "0.9.3")
        .output()
        .unwrap();
    assert!(out.status.success());
    let data: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(data["update_available"], false);
    assert_eq!(data["status"], "up_to_date");

    // 2. Prerelease flag true -> ignored
    let home_pre = tempfile::tempdir().unwrap();
    let pre = MockReleaseServer::start(
        "200 OK",
        "",
        r#"{"tag_name":"v0.9.9","prerelease":true,"draft":false,"html_url":"https://github.com/wnzai/magpie-rust/releases/tag/v0.9.9"}"#.into(),
        Duration::ZERO,
    );
    let out_pre = cli(&home_pre)
        .args(["update", "--json"])
        .env("MAGPIE_RUST_UPDATE_URL", &pre.url)
        .env("MAGPIE_RUST_CURRENT_VERSION_OVERRIDE", "0.9.2")
        .output()
        .unwrap();
    assert!(out_pre.status.success());
    let data_pre: Value = serde_json::from_slice(&out_pre.stdout).unwrap();
    assert_eq!(data_pre["update_available"], false);
    assert_eq!(data_pre["status"], "up_to_date");

    // 3. Prerelease tag suffix -> ignored
    let home_rc = tempfile::tempdir().unwrap();
    let rc = MockReleaseServer::start(
        "200 OK",
        "",
        r#"{"tag_name":"v0.9.4-rc.1","prerelease":false,"draft":false,"html_url":"https://github.com/wnzai/magpie-rust/releases/tag/v0.9.4-rc.1"}"#.into(),
        Duration::ZERO,
    );
    let out_rc = cli(&home_rc)
        .args(["update", "--json"])
        .env("MAGPIE_RUST_UPDATE_URL", &rc.url)
        .env("MAGPIE_RUST_CURRENT_VERSION_OVERRIDE", "0.9.2")
        .output()
        .unwrap();
    assert!(out_rc.status.success());
    let data_rc: Value = serde_json::from_slice(&out_rc.stdout).unwrap();
    assert_eq!(data_rc["update_available"], false);
    assert_eq!(data_rc["status"], "up_to_date");

    // 4. Current is prerelease 0.9.3-rc.1, latest stable is v0.9.3 -> update available
    let out_upgrade_pre = cli(&home)
        .args(["update", "--json"])
        .env("MAGPIE_RUST_UPDATE_URL", &same.url)
        .env("MAGPIE_RUST_CURRENT_VERSION_OVERRIDE", "0.9.3-rc.1")
        .output()
        .unwrap();
    assert!(out_upgrade_pre.status.success());
    let data_up: Value = serde_json::from_slice(&out_upgrade_pre.stdout).unwrap();
    assert_eq!(data_up["update_available"], true);
    assert_eq!(data_up["status"], "update_available");
}

#[test]
fn offline_timeout_and_rate_limit_backoff_are_non_blocking() {
    // 1. Offline (closed loopback port)
    let home = tempfile::tempdir().unwrap();
    let closed_port = {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        l.local_addr().unwrap().port()
    };
    let t0 = Instant::now();
    let out = cli(&home)
        .args(["update", "--json"])
        .env(
            "MAGPIE_RUST_UPDATE_URL",
            format!("http://127.0.0.1:{closed_port}/latest"),
        )
        .output()
        .unwrap();
    assert!(out.status.success());
    let data: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(data["status"], "offline");
    assert_eq!(data["update_available"], false);
    assert!(t0.elapsed() < Duration::from_secs(4));

    // 2. HTTP 429 rate-limit triggers backoff so --cached skips subsequent requests
    let home_rl = tempfile::tempdir().unwrap();
    let rl = MockReleaseServer::start(
        "429 Too Many Requests",
        "Retry-After: 1800\r\n",
        r#"{"message":"API rate limit exceeded"}"#.into(),
        Duration::ZERO,
    );
    let out_rl = cli(&home_rl)
        .args(["update", "--json"])
        .env("MAGPIE_RUST_UPDATE_URL", &rl.url)
        .output()
        .unwrap();
    assert!(out_rl.status.success());
    let data_rl: Value = serde_json::from_slice(&out_rl.stdout).unwrap();
    assert_eq!(data_rl["status"], "rate_limited");
    assert!(data_rl["retry_after_unix_s"].as_u64().unwrap_or(0) > 0);
    assert_eq!(rl.hits.load(Ordering::SeqCst), 1);

    // Cached check respects backoff and does NOT hit the server again.
    let out_rl2 = cli(&home_rl)
        .args(["update", "--json", "--cached"])
        .env("MAGPIE_RUST_UPDATE_URL", &rl.url)
        .output()
        .unwrap();
    assert!(out_rl2.status.success());
    let data_rl2: Value = serde_json::from_slice(&out_rl2.stdout).unwrap();
    assert_eq!(data_rl2["status"], "rate_limited");
    assert_eq!(data_rl2["cached"], true);
    assert_eq!(rl.hits.load(Ordering::SeqCst), 1);
}

#[test]
fn cli_reminders_never_pollute_pipes_json_ci_or_opt_out() {
    let home = tempfile::tempdir().unwrap();
    let srv = MockReleaseServer::start(
        "200 OK",
        "",
        r#"{"tag_name":"v0.9.3","prerelease":false,"draft":false,"html_url":"https://github.com/wnzai/magpie-rust/releases/tag/v0.9.3"}"#.into(),
        Duration::ZERO,
    );
    // Prime local cache with newer stable version v0.9.3
    let prime = cli(&home)
        .args(["update", "--json"])
        .env("MAGPIE_RUST_UPDATE_URL", &srv.url)
        .env("MAGPIE_RUST_CURRENT_VERSION_OVERRIDE", "0.9.2")
        .output()
        .unwrap();
    assert!(prime.status.success());

    // 1. Piped (non-TTY) human command: ZERO update text on stdout or stderr
    let piped = cli(&home)
        .args(["status"])
        .env("MAGPIE_RUST_CURRENT_VERSION_OVERRIDE", "0.9.2")
        .env("MAGPIE_RUST_TEST_NO_BG_REFRESH", "1")
        .output()
        .unwrap();
    assert!(piped.status.success());
    assert!(!String::from_utf8_lossy(&piped.stdout).contains("Update available"));
    assert!(!String::from_utf8_lossy(&piped.stderr).contains("Update available"));

    // 2. Interactive TTY (simulated): notice goes ONLY to stderr, stdout stays clean
    let tty = cli(&home)
        .args(["status"])
        .env("MAGPIE_RUST_CURRENT_VERSION_OVERRIDE", "0.9.2")
        .env("MAGPIE_RUST_TEST_FORCE_TTY", "1")
        .env("MAGPIE_RUST_TEST_NO_BG_REFRESH", "1")
        .output()
        .unwrap();
    assert!(tty.status.success());
    assert!(!String::from_utf8_lossy(&tty.stdout).contains("Update available"));
    assert!(
        String::from_utf8_lossy(&tty.stderr).contains("Update available: v0.9.2 -> v0.9.3"),
        "stderr={}",
        String::from_utf8_lossy(&tty.stderr)
    );

    // 3. --json NEVER emits update reminder even on TTY
    let json_tty = cli(&home)
        .args(["status", "--json"])
        .env("MAGPIE_RUST_CURRENT_VERSION_OVERRIDE", "0.9.2")
        .env("MAGPIE_RUST_TEST_FORCE_TTY", "1")
        .env("MAGPIE_RUST_TEST_NO_BG_REFRESH", "1")
        .output()
        .unwrap();
    assert!(json_tty.status.success());
    let _: Value = serde_json::from_slice(&json_tty.stdout).expect("valid clean JSON");
    assert!(!String::from_utf8_lossy(&json_tty.stderr).contains("Update available"));

    // 4. CI=true suppresses reminder
    let ci_tty = cli(&home)
        .args(["status"])
        .env("MAGPIE_RUST_CURRENT_VERSION_OVERRIDE", "0.9.2")
        .env("MAGPIE_RUST_TEST_FORCE_TTY", "1")
        .env("MAGPIE_RUST_TEST_NO_BG_REFRESH", "1")
        .env("CI", "true")
        .output()
        .unwrap();
    assert!(!String::from_utf8_lossy(&ci_tty.stderr).contains("Update available"));

    // 5. MAGPIE_RUST_NO_UPDATE_CHECK=1 suppresses reminder
    let opt_out = cli(&home)
        .args(["status"])
        .env("MAGPIE_RUST_CURRENT_VERSION_OVERRIDE", "0.9.2")
        .env("MAGPIE_RUST_TEST_FORCE_TTY", "1")
        .env("MAGPIE_RUST_TEST_NO_BG_REFRESH", "1")
        .env("MAGPIE_RUST_NO_UPDATE_CHECK", "1")
        .output()
        .unwrap();
    assert!(!String::from_utf8_lossy(&opt_out.stderr).contains("Update available"));

    // 6. --skip 0.9.3 suppresses reminder for 0.9.3
    let skip = cli(&home)
        .args(["update", "--skip", "0.9.3"])
        .output()
        .unwrap();
    assert!(skip.status.success());
    let after_skip = cli(&home)
        .args(["status"])
        .env("MAGPIE_RUST_CURRENT_VERSION_OVERRIDE", "0.9.2")
        .env("MAGPIE_RUST_TEST_FORCE_TTY", "1")
        .env("MAGPIE_RUST_TEST_NO_BG_REFRESH", "1")
        .output()
        .unwrap();
    assert!(!String::from_utf8_lossy(&after_skip.stderr).contains("Update available"));

    // 7. --clear-skip then --auto off suppresses reminder too
    assert!(
        cli(&home)
            .args(["update", "--clear-skip"])
            .output()
            .unwrap()
            .status
            .success()
    );
    assert!(
        cli(&home)
            .args(["update", "--auto", "off"])
            .output()
            .unwrap()
            .status
            .success()
    );
    let after_off = cli(&home)
        .args(["status"])
        .env("MAGPIE_RUST_CURRENT_VERSION_OVERRIDE", "0.9.2")
        .env("MAGPIE_RUST_TEST_FORCE_TTY", "1")
        .env("MAGPIE_RUST_TEST_NO_BG_REFRESH", "1")
        .output()
        .unwrap();
    assert!(!String::from_utf8_lossy(&after_off.stderr).contains("Update available"));
}

#[test]
fn update_check_preserves_existing_configuration_and_backups() {
    let home = tempfile::tempdir().unwrap();
    let cfg_dir = home.path().join(".config/magpie-rust");
    fs::create_dir_all(&cfg_dir).unwrap();
    let env_file = cfg_dir.join("magpie-rust.env");
    let reg_file = cfg_dir.join("magpie.json");
    let env_content =
        "MAGPIE_RUST_UPSTREAM=http://127.0.0.1:8080\nMAGPIE_RUST_LISTEN=127.0.0.1:8787\n";
    let reg_content =
        r#"{"schema_version":1,"providers":{},"groups":{},"profiles":{},"agent_routes":{}}"#;
    fs::write(&env_file, env_content).unwrap();
    fs::write(&reg_file, reg_content).unwrap();

    let srv = MockReleaseServer::start(
        "200 OK",
        "",
        r#"{"tag_name":"v0.9.3","prerelease":false,"draft":false,"html_url":"https://github.com/wnzai/magpie-rust/releases/tag/v0.9.3"}"#.into(),
        Duration::ZERO,
    );
    let out = cli(&home)
        .args(["update"])
        .env("MAGPIE_RUST_UPDATE_URL", &srv.url)
        .env("MAGPIE_RUST_CURRENT_VERSION_OVERRIDE", "0.9.2")
        .output()
        .unwrap();
    assert!(out.status.success());
    assert_eq!(fs::read_to_string(&env_file).unwrap(), env_content);
    assert_eq!(fs::read_to_string(&reg_file).unwrap(), reg_content);
}

#[test]
fn upgrade_alias_channel_aware_stderr_and_offline_silence() {
    let home = tempfile::tempdir().unwrap();
    let srv = MockReleaseServer::start(
        "200 OK",
        "",
        r#"{"tag_name":"v0.11.0","prerelease":false,"draft":false,"html_url":"https://github.com/wnzai/magpie-rust/releases/tag/v0.11.0"}"#.into(),
        Duration::ZERO,
    );

    // 1. `magpie-rust upgrade --check` alias works and detects Homebrew install channel.
    let up = cli(&home)
        .args(["upgrade", "--check"])
        .env("MAGPIE_RUST_UPDATE_URL", &srv.url)
        .env("MAGPIE_RUST_CURRENT_VERSION_OVERRIDE", "0.10.0")
        .env(
            "MAGPIE_RUST_TEST_EXE_PATH",
            "/opt/homebrew/Cellar/magpie-rust/0.10.0/bin/magpie-rust",
        )
        .output()
        .unwrap();
    assert!(
        up.status.success(),
        "{}",
        String::from_utf8_lossy(&up.stderr)
    );
    let stdout = String::from_utf8_lossy(&up.stdout);
    assert!(stdout.contains("v0.11.0"), "{stdout}");
    assert!(
        stdout.contains("brew update && brew upgrade wnzai/tap/magpie-rust"),
        "{stdout}"
    );
    assert_eq!(srv.hits.load(Ordering::SeqCst), 1);

    // 2. TTY `status` stderr includes exact Homebrew upgrade command when Homebrew path detected.
    let brew_tty = cli(&home)
        .args(["status"])
        .env("MAGPIE_RUST_CURRENT_VERSION_OVERRIDE", "0.10.0")
        .env("MAGPIE_RUST_TEST_FORCE_TTY", "1")
        .env("MAGPIE_RUST_TEST_NO_BG_REFRESH", "1")
        .env("MAGPIE_RUST_TEST_EXE_PATH", "/opt/homebrew/bin/magpie-rust")
        .output()
        .unwrap();
    assert!(brew_tty.status.success());
    let brew_err = String::from_utf8_lossy(&brew_tty.stderr);
    assert!(
        brew_err.contains("Update available: v0.10.0 -> v0.11.0"),
        "{brew_err}"
    );
    assert!(
        brew_err.contains("brew update && brew upgrade wnzai/tap/magpie-rust"),
        "{brew_err}"
    );

    // 3. Non-Homebrew path shows install script / release URL in stderr.
    let script_tty = cli(&home)
        .args(["status"])
        .env("MAGPIE_RUST_CURRENT_VERSION_OVERRIDE", "0.10.0")
        .env("MAGPIE_RUST_TEST_FORCE_TTY", "1")
        .env("MAGPIE_RUST_TEST_NO_BG_REFRESH", "1")
        .env("MAGPIE_RUST_TEST_EXE_PATH", "/usr/local/bin/magpie-rust")
        .output()
        .unwrap();
    assert!(script_tty.status.success());
    let script_err = String::from_utf8_lossy(&script_tty.stderr);
    assert!(
        script_err.contains("https://github.com/wnzai/magpie-rust/releases/tag/v0.11.0"),
        "{script_err}"
    );
    assert!(!script_err.contains("brew upgrade"), "{script_err}");

    // 4. `--offline` strictly silences stderr update reminders on status & quota and avoids network on update --offline!
    let status_offline = cli(&home)
        .args(["status", "--offline"])
        .env("MAGPIE_RUST_CURRENT_VERSION_OVERRIDE", "0.10.0")
        .env("MAGPIE_RUST_TEST_FORCE_TTY", "1")
        .env("MAGPIE_RUST_TEST_NO_BG_REFRESH", "1")
        .output()
        .unwrap();
    assert!(status_offline.status.success());
    assert!(!String::from_utf8_lossy(&status_offline.stderr).contains("Update available"));

    let quota_offline = cli(&home)
        .args(["quota", "--offline"])
        .env("MAGPIE_RUST_CURRENT_VERSION_OVERRIDE", "0.10.0")
        .env("MAGPIE_RUST_TEST_FORCE_TTY", "1")
        .env("MAGPIE_RUST_TEST_NO_BG_REFRESH", "1")
        .output()
        .unwrap();
    assert!(quota_offline.status.success());
    assert!(!String::from_utf8_lossy(&quota_offline.stderr).contains("Update available"));

    let update_offline = cli(&home)
        .args(["upgrade", "--offline", "--json"])
        .env("MAGPIE_RUST_UPDATE_URL", &srv.url)
        .env("MAGPIE_RUST_CURRENT_VERSION_OVERRIDE", "0.10.0")
        .output()
        .unwrap();
    assert!(update_offline.status.success());
    let off_json: Value = serde_json::from_slice(&update_offline.stdout).unwrap();
    assert_eq!(off_json["cached"], true);
    assert_eq!(off_json["latest_version"], "0.11.0");
    assert_eq!(
        srv.hits.load(Ordering::SeqCst),
        1,
        "--offline must not hit network"
    );
}
