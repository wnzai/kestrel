//! Migration and backward-compatibility tests for pre-v0.8.0 (`kestrel`) users.

use std::{
    fs,
    path::Path,
    process::{Command, Output, Stdio},
    time::Duration,
};

use axum::{Json, Router, http::StatusCode, response::IntoResponse};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use tokio::{
    io::{AsyncBufReadExt, BufReader},
    net::TcpListener,
    time::timeout,
};

fn magpie_bin() -> &'static str {
    env!("CARGO_BIN_EXE_magpie-rust")
}

fn clean_cmd(home: Option<&Path>) -> Command {
    let mut cmd = Command::new(magpie_bin());
    for (k, _) in std::env::vars() {
        if k.starts_with("KESTREL_")
            || k.starts_with("MAGPIE_RUST_")
            || k == "XDG_CONFIG_HOME"
            || k == "APPDATA"
        {
            cmd.env_remove(k);
        }
    }
    if let Some(home) = home {
        cmd.env("HOME", home).env("USERPROFILE", home);
    }
    cmd
}

fn run_out(home: &Path, envs: &[(&str, &str)], args: &[&str]) -> Output {
    let mut cmd = clean_cmd(Some(home));
    cmd.envs(envs.iter().copied()).args(args);
    cmd.output().unwrap()
}

fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

#[test]
fn fresh_home_uses_canonical_magpie_rust_paths_without_legacy_notice() {
    let home = tempfile::tempdir().unwrap();
    let init = run_out(
        home.path(),
        &[],
        &[
            "init",
            "--upstream",
            "http://127.0.0.1:8080",
            "--listen",
            "127.0.0.1:8791",
        ],
    );
    assert!(
        init.status.success(),
        "{}",
        String::from_utf8_lossy(&init.stderr)
    );
    let stderr = String::from_utf8_lossy(&init.stderr);
    assert!(
        !stderr.contains("migrated from legacy"),
        "fresh HOME should not emit legacy migration notice: {stderr}"
    );
    let env_path = home.path().join(".config/magpie-rust/magpie-rust.env");
    assert!(env_path.is_file());
    assert!(!home.path().join(".config/kestrel").exists());
    let env_text = fs::read_to_string(&env_path).unwrap();
    assert!(env_text.contains("MAGPIE_RUST_UPSTREAM=http://127.0.0.1:8080"));
    assert!(env_text.contains("MAGPIE_RUST_LISTEN=127.0.0.1:8791"));
    assert!(!env_text.contains("KESTREL_"));
}

#[test]
fn upgrades_legacy_config_dir_and_restores_legacy_kestrel_bak_byte_for_byte() {
    let home = tempfile::tempdir().unwrap();

    // 1. Seed a legacy ~/.config/kestrel/ installation with kestrel.env and magpie.json.
    let legacy_dir = home.path().join(".config/kestrel");
    fs::create_dir_all(&legacy_dir).unwrap();
    fs::write(
        legacy_dir.join("kestrel.env"),
        "# old config\nKESTREL_UPSTREAM=http://127.0.0.1:8080\nKESTREL_LISTEN=127.0.0.1:8792\n# KESTREL_RETRIES=0\n",
    )
    .unwrap();
    fs::write(
        legacy_dir.join("magpie.json"),
        serde_json::to_string_pretty(&json!({
            "schema_version": 1,
            "providers": {
                "demo": {
                    "name": "demo",
                    "protocol": "anthropic",
                    "base_url": "http://127.0.0.1:18080",
                    "auth": "api-key",
                    "api_key_env": "DEMO_KEY",
                    "models": ["claude-opus-5-5"],
                    "priority": 100,
                    "weight": 1,
                    "enabled": true
                }
            },
            "groups": {},
            "agent_routes": {},
            "profiles": {}
        }))
        .unwrap(),
    )
    .unwrap();

    // 2. Seed a legacy .kestrel.bak + .kestrel.json backup for Claude Code.
    let claude_path = home.path().join(".claude/settings.json");
    fs::create_dir_all(claude_path.parent().unwrap()).unwrap();
    let original_claude = "{\n  \"theme\": \"dark\",\n  \"custom\": [1, 2, 3]\n}\n";
    let installed_legacy = "{\n  \"env\": {\n    \"ANTHROPIC_BASE_URL\": \"http://127.0.0.1:8792\"\n  },\n  \"theme\": \"dark\"\n}";
    fs::write(&claude_path, installed_legacy).unwrap();
    let legacy_bak = home.path().join(".claude/settings.json.kestrel.bak");
    let legacy_meta = home.path().join(".claude/settings.json.kestrel.json");
    fs::write(&legacy_bak, original_claude).unwrap();
    fs::write(
        &legacy_meta,
        json!({
            "managed": "kestrel",
            "listen": "127.0.0.1:8792",
            "existed": true,
            "original": digest(original_claude.as_bytes()),
            "installed": digest(installed_legacy.as_bytes()),
        })
        .to_string(),
    )
    .unwrap();

    // 3. First run automatically migrates ~/.config/kestrel -> ~/.config/magpie-rust
    //    and .kestrel.bak/.kestrel.json -> .magpie-rust.bak/.magpie-rust.json, printing a notice.
    let status_out = run_out(home.path(), &[], &["status", "--json"]);
    assert!(
        status_out.status.success(),
        "{}",
        String::from_utf8_lossy(&status_out.stderr)
    );
    let stderr = String::from_utf8_lossy(&status_out.stderr);
    assert!(
        stderr.contains("migrated from legacy config"),
        "expected config migration notice on stderr: {stderr}"
    );
    assert!(
        stderr.contains("migrated from legacy backup"),
        "expected backup migration notice on stderr: {stderr}"
    );

    let status_json: Value = serde_json::from_slice(&status_out.stdout).unwrap();
    assert_eq!(status_json["listen"], "127.0.0.1:8792");
    assert_eq!(status_json["clients"]["claude"], true);

    // Migrated files exist in ~/.config/magpie-rust/ with canonical MAGPIE_RUST_* keys.
    let migrated_env = home.path().join(".config/magpie-rust/magpie-rust.env");
    assert!(migrated_env.is_file());
    let migrated_text = fs::read_to_string(&migrated_env).unwrap();
    assert!(migrated_text.contains("MAGPIE_RUST_UPSTREAM=http://127.0.0.1:8080"));
    assert!(migrated_text.contains("MAGPIE_RUST_LISTEN=127.0.0.1:8792"));
    assert!(!migrated_text.contains("KESTREL_"));
    assert!(
        home.path()
            .join(".config/magpie-rust/magpie.json")
            .is_file()
    );

    // Legacy .kestrel.bak/.kestrel.json were replaced with .magpie-rust.bak/.magpie-rust.json.
    assert!(!legacy_bak.exists());
    assert!(!legacy_meta.exists());
    assert!(
        home.path()
            .join(".claude/settings.json.magpie-rust.bak")
            .is_file()
    );
    assert!(
        home.path()
            .join(".claude/settings.json.magpie-rust.json")
            .is_file()
    );

    // Provider list from migrated magpie.json is intact.
    let provs = run_out(home.path(), &[], &["provider", "list", "--json"]);
    assert!(provs.status.success());
    let provs_json: Value = serde_json::from_slice(&provs.stdout).unwrap();
    assert_eq!(provs_json[0]["name"], "demo");

    // 4. Tampered file refuses disconnect safely.
    fs::write(&claude_path, "{}").unwrap();
    let bad_disc = run_out(home.path(), &[], &["disconnect", "claude"]);
    assert!(!bad_disc.status.success());
    assert_eq!(fs::read_to_string(&claude_path).unwrap(), "{}");

    // 5. Intact file restores byte-for-byte via disconnect and cleans up backup/marker.
    fs::write(&claude_path, installed_legacy).unwrap();
    let disc = run_out(home.path(), &[], &["disconnect", "claude"]);
    assert!(
        disc.status.success(),
        "{}",
        String::from_utf8_lossy(&disc.stderr)
    );
    assert_eq!(fs::read_to_string(&claude_path).unwrap(), original_claude);
    assert!(
        !home
            .path()
            .join(".claude/settings.json.magpie-rust.bak")
            .exists()
    );
    assert!(
        !home
            .path()
            .join(".claude/settings.json.magpie-rust.json")
            .exists()
    );
}

#[test]
fn legacy_kestrel_env_vars_migrate_and_magpie_rust_env_wins() {
    let new_home = tempfile::tempdir().unwrap();
    let legacy_home = tempfile::tempdir().unwrap();

    // KESTREL_HOME migrates to MAGPIE_RUST_HOME with notice.
    let out = run_out(
        legacy_home.path(),
        &[("KESTREL_HOME", legacy_home.path().to_str().unwrap())],
        &["init", "--upstream", "http://127.0.0.1:8080"],
    );
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("migrated from legacy environment variables"),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        legacy_home
            .path()
            .join(".config/magpie-rust/magpie-rust.env")
            .is_file()
    );

    // MAGPIE_RUST_HOME wins over KESTREL_HOME.
    let out2 = run_out(
        new_home.path(),
        &[
            ("MAGPIE_RUST_HOME", new_home.path().to_str().unwrap()),
            ("KESTREL_HOME", legacy_home.path().to_str().unwrap()),
        ],
        &["init", "--upstream", "http://127.0.0.1:8081"],
    );
    assert!(out2.status.success());
    let new_cfg =
        fs::read_to_string(new_home.path().join(".config/magpie-rust/magpie-rust.env")).unwrap();
    assert!(new_cfg.contains("127.0.0.1:8081"), "{new_cfg}");
}

#[tokio::test]
async fn legacy_kestrel_header_and_failover_env_still_work() {
    let home = tempfile::tempdir().unwrap();

    let primary_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let primary_url = format!("http://{}", primary_listener.local_addr().unwrap());
    let _primary = tokio::spawn(async move {
        let app = Router::new().fallback(|| async {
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
    let _backup = tokio::spawn(async move {
        let app = Router::new().fallback(|headers: axum::http::HeaderMap| async move {
            assert!(!headers.contains_key("x-kestrel-task-id"));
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
        });
        axum::serve(backup_listener, app).await.unwrap();
    });

    for args in [
        vec![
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
        vec![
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
        vec![
            "group",
            "add",
            "g5xx",
            "models=p1/m1,p2/m2",
            "routing=failover",
        ],
    ] {
        let out = run_out(home.path(), &[], &args);
        assert!(out.status.success());
    }

    let mut cmd = tokio::process::Command::new(magpie_bin());
    for (k, _) in std::env::vars() {
        if k.starts_with("KESTREL_") || k.starts_with("MAGPIE_RUST_") {
            cmd.env_remove(k);
        }
    }
    let mut child = cmd
        .arg("--home")
        .arg(home.path())
        .arg("serve")
        .args([
            "--listen",
            "127.0.0.1:0",
            "--duplicate-window-ms",
            "0",
            "--max-task-requests",
            "1",
        ])
        .env("KESTREL_FAILOVER_ON_5XX", "true")
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .unwrap();
    let mut lines = BufReader::new(child.stderr.take().unwrap()).lines();
    let mut address = None;
    for _ in 0..5 {
        let line = timeout(Duration::from_secs(5), lines.next_line())
            .await
            .unwrap()
            .unwrap()
            .unwrap();
        if let Ok(v) = serde_json::from_str::<Value>(&line)
            && v["event"] == "listening"
        {
            address = v["address"].as_str().map(str::to_owned);
            break;
        }
    }
    let address = address.expect("gateway listening event");

    let client = reqwest::Client::builder().no_proxy().build().unwrap();
    let body = json!({
        "model": "group/g5xx",
        "max_tokens": 16,
        "messages": [{"role": "user", "content": "hi"}]
    });

    // Legacy X-Kestrel-Task-Id + KESTREL_FAILOVER_ON_5XX work and return X-Magpie-* response headers.
    let first = client
        .post(format!("http://{address}/v1/messages"))
        .header("x-kestrel-task-id", "legacy-task-1")
        .json(&body)
        .send()
        .await
        .unwrap();
    assert_eq!(first.status(), 200);
    assert_eq!(first.headers()["x-magpie-task-requests"], "1");

    let second = client
        .post(format!("http://{address}/v1/messages"))
        .header("x-kestrel-task-id", "legacy-task-1")
        .json(&body)
        .send()
        .await
        .unwrap();
    assert_eq!(second.status(), 400);
    let err: Value = second.json().await.unwrap();
    assert_eq!(err["error"]["code"], "task_requests_exceeded");
}
