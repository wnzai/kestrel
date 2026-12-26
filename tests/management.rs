use std::{
    fs,
    net::TcpListener,
    process::Command,
    sync::{Mutex, mpsc},
    time::Duration,
};

/// Serializes ephemeral port reservation -> release -> bind sequences inside this
/// test binary so sibling tests running in parallel cannot steal a just-freed
/// port before `doctor` or `up` uses it.
static PORT_ALLOC_LOCK: Mutex<()> = Mutex::new(());

fn invoke(home: &tempfile::TempDir, args: &[&str], capture: bool, ok: bool) -> String {
    // Exercise std::process::Command::output itself. Its pipe reads must reach
    // EOF while serve is still running, not just when the launcher exits.
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_magpie-rust"));
    cmd.arg("--home").arg(home.path()).args(args);
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let result = if capture {
            cmd.output().map(|o| (o.status, o.stdout, o.stderr))
        } else {
            cmd.status().map(|status| (status, Vec::new(), Vec::new()))
        };
        let _ = tx.send(result);
    });
    let (status, stdout, stderr) = rx
        .recv_timeout(Duration::from_secs(10))
        .unwrap_or_else(|e| panic!("{args:?} (capture={capture}) waiting for exit and EOF: {e}"))
        .unwrap();
    assert_eq!(
        status.success(),
        ok,
        "{args:?}: {}",
        String::from_utf8_lossy(&stderr)
    );
    String::from_utf8(stdout).unwrap()
}

fn run(home: &tempfile::TempDir, args: &[&str], ok: bool) -> String {
    invoke(home, args, true, ok)
}

#[test]
fn custom_profile_roundtrip() {
    let home = tempfile::tempdir().unwrap();
    let path = home.path().join(".codex/config.toml");
    fs::create_dir(path.parent().unwrap()).unwrap();
    let original = "# my settings\r\nmodel_provider = 'magpie' # default\r\n[model_providers.magpie]\nname='Magpie'\n[mcp_servers.tools]\ncommand='demo'\n[[hooks.stop]]\ncommand='true'";
    fs::write(&path, original).unwrap();
    for _ in 0..2 {
        assert!(run(&home, &["connect", "codex"], true).contains("codex --profile magpie-rust"))
    }
    let profile = path.with_file_name("magpie-rust.config.toml");
    let installed = fs::read_to_string(&profile).unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), original);
    let doc = installed.parse::<toml_edit::DocumentMut>().unwrap();
    assert_eq!(doc["model_provider"].as_str(), Some("magpie-rust"));
    assert_eq!(
        doc["model_providers"]["magpie-rust"]["wire_api"].as_str(),
        Some("responses")
    );
    assert!(!doc.contains_key("profiles"));
    run(
        &home,
        &["provider", "add", "ollama", "--models", "one,two"],
        true,
    );
    for target in ["ollama/one", "ollama/two"] {
        assert!(run(&home, &["codex", target], true).contains("codex --profile magpie-rust"));
        let doc = fs::read_to_string(&profile)
            .unwrap()
            .parse::<toml_edit::DocumentMut>()
            .unwrap();
        assert_eq!(doc["model"].as_str(), Some(target));
        assert_eq!(fs::read_to_string(&path).unwrap(), original);
    }
    let installed = fs::read_to_string(&profile).unwrap();
    fs::write(&profile, format!("{installed}# edit")).unwrap();
    run(&home, &["disconnect", "codex"], false);
    fs::write(&profile, installed).unwrap();
    run(&home, &["disconnect", "codex"], true);
    assert!(!profile.exists());
    assert_eq!(fs::read_to_string(&path).unwrap(), original);
    fs::write(&profile, "# existing user profile").unwrap();
    run(&home, &["codex", "ollama/one"], false);
    assert_eq!(
        fs::read_to_string(&profile).unwrap(),
        "# existing user profile"
    );
    fs::remove_file(&profile).unwrap();

    let conflict = format!("{original}\n[profiles.magpie-rust]\nmodel='other'");
    fs::write(&path, &conflict).unwrap();
    run(&home, &["connect", "codex"], false);
    assert_eq!(fs::read_to_string(path).unwrap(), conflict);
}
#[test]
fn managed_lifecycle() {
    let _port_lock = PORT_ALLOC_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let home = tempfile::tempdir().unwrap();
    let listen_guard = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listen_guard.local_addr().unwrap().to_string();
    run(
        &home,
        &[
            "init",
            "--upstream",
            "http://127.0.0.1:1",
            "--listen",
            &addr,
        ],
        true,
    );
    drop(listen_guard);
    run(&home, &["up"], true);
    assert!(run(&home, &["up"], true).contains("Already"));
    let status = || {
        serde_json::from_str::<serde_json::Value>(&run(&home, &["status", "--json"], true)).unwrap()
    };
    let data = status();
    assert_eq!(data["running"], true);
    assert_eq!(data["listen"], addr);
    let pid_file = home.path().join(".config/magpie-rust/magpie-rust.pid");
    assert_eq!(
        fs::read_to_string(&pid_file).unwrap(),
        data["pid"].as_u64().unwrap().to_string()
    );
    run(&home, &["down"], true);
    assert_eq!(status()["running"], false);
    assert!(!pid_file.exists());
    assert!(run(&home, &["down"], true).contains("No managed"));
    // A quick restart must be able to acquire the lifetime lock and port.
    for command in ["up", "status", "down"] {
        invoke(&home, &[command], false, true);
    }
    assert!(!pid_file.exists());
}

#[test]
fn doctor_disconnect_connect_and_status_human_vs_json() {
    let home = tempfile::tempdir().unwrap();

    // 1. Default doctor output is human-readable checklist with setup/provider guidance (no deprecated connect).
    let doctor_human = run(&home, &["doctor"], true);
    assert!(
        doctor_human.contains("Magpie-Rust Doctor"),
        "{doctor_human}"
    );
    assert!(doctor_human.contains("✗ claude"), "{doctor_human}");
    assert!(doctor_human.contains("magpie-rust setup"), "{doctor_human}");
    assert!(
        !doctor_human.contains("magpie-rust connect"),
        "doctor should not recommend deprecated connect: {doctor_human}"
    );
    assert!(
        !doctor_human.trim_start().starts_with('{'),
        "default doctor should not be raw JSON: {doctor_human}"
    );

    // --json preserves machine JSON format with magpie-rust fixes.
    let doctor_json: serde_json::Value =
        serde_json::from_str(&run(&home, &["doctor", "--json"], true)).unwrap();
    assert_eq!(doctor_json["clients"]["claude"], false);
    assert_eq!(
        doctor_json["fixes"]
            .as_array()
            .unwrap()
            .first()
            .and_then(|v| v.as_str()),
        Some("magpie-rust setup")
    );
    assert!(doctor_json["fixes"].as_array().unwrap().iter().all(|f| {
        !f.as_str()
            .unwrap_or_default()
            .contains("magpie-rust connect")
    }));

    // 2. Fresh connect creates .magpie-rust.bak / .magpie-rust.json and human output.
    let claude_path = home.path().join(".claude/settings.json");
    fs::create_dir_all(claude_path.parent().unwrap()).unwrap();
    let original_claude = "{\n  \"theme\": \"dark\"\n}\n";
    fs::write(&claude_path, original_claude).unwrap();

    let connect_human = run(&home, &["connect", "claude"], true);
    assert!(connect_human.contains("✓ claude"), "{connect_human}");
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

    // 3. Human status shows readable Upstreams & Clients (not raw JSON objects).
    let status_human = run(&home, &["status"], true);
    assert!(status_human.contains("✗ Stopped"), "{status_human}");
    assert!(
        status_human.contains("Upstreams:\n  (none)"),
        "{status_human}"
    );
    assert!(status_human.contains("✓ claude"), "{status_human}");
    assert!(!status_human.contains("{\"claude\""), "{status_human}");

    // 4. Default disconnect outputs human checklist; --json outputs raw JSON.
    let disconnect_human = run(&home, &["disconnect", "claude"], true);
    assert!(
        disconnect_human.contains("Magpie-Rust Disconnect"),
        "{disconnect_human}"
    );
    assert!(disconnect_human.contains("✓ claude"), "{disconnect_human}");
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

    let disconnect_json: serde_json::Value =
        serde_json::from_str(&run(&home, &["disconnect", "claude", "--json"], true)).unwrap();
    assert_eq!(disconnect_json["clients"]["claude"], false);
    assert_eq!(disconnect_json["restored"]["claude"], false);
}

#[test]
fn config_path_uses_magpie_rust_on_fresh_home() {
    let run_with_home = |home: &std::path::Path, args: &[&str]| {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_magpie-rust"));
        for (k, _) in std::env::vars() {
            if k.starts_with("MAGPIE_RUST_") || k == "XDG_CONFIG_HOME" || k == "APPDATA" {
                cmd.env_remove(k);
            }
        }
        cmd.env("HOME", home).env("USERPROFILE", home);
        let out = cmd.args(args).output().unwrap();
        assert!(
            out.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap()
    };

    // 1. Help text documents the canonical default path.
    let help = run_with_home(tempfile::tempdir().unwrap().path(), &["--help"]);
    assert!(
        help.contains("~/.config/magpie-rust/magpie-rust.env"),
        "help should advertise canonical default path: {help}"
    );

    // 2. Fresh HOME uses ~/.config/magpie-rust/magpie-rust.env.
    let fresh_home = tempfile::tempdir().unwrap();
    run_with_home(
        fresh_home.path(),
        &[
            "init",
            "--upstream",
            "http://127.0.0.1:8080",
            "--listen",
            "127.0.0.1:8791",
        ],
    );
    assert!(
        fresh_home
            .path()
            .join(".config/magpie-rust/magpie-rust.env")
            .is_file()
    );
    let fresh_status: serde_json::Value =
        serde_json::from_str(&run_with_home(fresh_home.path(), &["status", "--json"])).unwrap();
    assert_eq!(fresh_status["listen"], "127.0.0.1:8791");
}

#[test]
fn corrupt_magpie_json_reports_parse_error_across_all_commands_without_overwriting() {
    let home = tempfile::tempdir().unwrap();
    let run_raw = |args: &[&str]| {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_magpie-rust"));
        for (k, _) in std::env::vars() {
            if k.starts_with("MAGPIE_RUST_") || k == "XDG_CONFIG_HOME" || k == "APPDATA" {
                cmd.env_remove(k);
            }
        }
        cmd.env("MAGPIE_RUST_HOME", home.path());
        cmd.args(args).output().unwrap()
    };

    // Baseline: when magpie.json does not exist, existing behavior is preserved.
    let missing_doctor = run_raw(&["doctor"]);
    assert!(missing_doctor.status.success());
    let missing_doctor_out = String::from_utf8(missing_doctor.stdout).unwrap();
    assert!(
        missing_doctor_out.contains("✗ No upstream or provider configured"),
        "{missing_doctor_out}"
    );
    let missing_status = run_raw(&["status"]);
    assert!(missing_status.status.success());
    let missing_status_out = String::from_utf8(missing_status.stdout).unwrap();
    assert!(
        missing_status_out.contains("Upstreams:\n  (none)"),
        "{missing_status_out}"
    );
    assert!(run_raw(&["quota"]).status.success());
    let missing_serve = run_raw(&["serve"]);
    assert!(!missing_serve.status.success());
    assert!(
        String::from_utf8_lossy(&missing_serve.stderr).contains("no upstream configured"),
        "{}",
        String::from_utf8_lossy(&missing_serve.stderr)
    );

    // Seed a valid provider, then corrupt magpie.json.
    let seed = run_raw(&[
        "provider",
        "add",
        "good",
        "--protocol",
        "openai",
        "--base-url",
        "http://127.0.0.1:19502",
        "--api-key",
        "k",
        "--models",
        "m",
    ]);
    assert!(
        seed.status.success(),
        "{}",
        String::from_utf8_lossy(&seed.stderr)
    );

    let reg_path = home
        .path()
        .join(".config")
        .join("magpie-rust")
        .join("magpie.json");
    assert!(reg_path.is_file());
    let corrupt_bytes = br#"{"providers": [ broken"#;
    fs::write(&reg_path, corrupt_bytes).unwrap();
    let expected_prefix = format!("invalid {}:", reg_path.display());

    // Every command reading magpie.json must fail non-zero with the same parse error + hint
    // and never modify or overwrite the corrupt file.
    let failing_commands: &[&[&str]] = &[
        &["serve"],
        &["serve", "--upstream", "http://127.0.0.1:19502"],
        &["up"],
        &["status"],
        &["status", "--json"],
        &["quota"],
        &["quota", "--json"],
        &["use", "claude", "good/m"],
        &["use", "work"],
        &["save", "work"],
        &["profile", "list"],
        &["profile", "save", "work"],
        &["profile", "use", "work"],
        &["profile", "remove", "work"],
        &["provider", "list"],
        &["provider", "show", "good"],
        &["provider", "remove", "good"],
        &[
            "provider",
            "add",
            "x",
            "--protocol",
            "openai",
            "--base-url",
            "http://127.0.0.1:19502",
            "--api-key",
            "k",
            "--models",
            "m",
        ],
        &["group", "list"],
        &["group", "add", "pool", "--models", "good/m"],
        &["group", "remove", "pool"],
        &["claude"],
        &["codex"],
        &["opencode"],
        &["gemini"],
    ];

    for args in failing_commands {
        let out = run_raw(args);
        assert!(
            !out.status.success(),
            "{args:?} should fail on corrupt magpie.json; stdout={}, stderr={}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(
            stderr.contains(&expected_prefix),
            "{args:?} stderr missing '{expected_prefix}': {stderr}"
        );
        assert!(
            stderr.contains("at line 1 column"),
            "{args:?} stderr missing line/column: {stderr}"
        );
        assert!(
            stderr.contains("restore magpie.json from a backup"),
            "{args:?} stderr missing next-step hint: {stderr}"
        );
        assert_eq!(
            fs::read(&reg_path).unwrap(),
            corrupt_bytes,
            "{args:?} must not overwrite or modify corrupt magpie.json"
        );
    }

    // doctor must NOT abort (rc=0), must list a dedicated ✗ line with path & line/column,
    // must NOT claim "No upstream or provider configured", and must keep corrupt file intact.
    let doc = run_raw(&["doctor"]);
    assert!(
        doc.status.success(),
        "doctor should not abort: {}",
        String::from_utf8_lossy(&doc.stderr)
    );
    let doc_out = String::from_utf8(doc.stdout).unwrap();
    assert!(
        doc_out
            .lines()
            .any(|line| line.trim_start().starts_with('✗')
                && line.contains(&expected_prefix)
                && line.contains("at line 1 column")),
        "doctor missing dedicated ✗ parse error line:\n{doc_out}"
    );
    assert!(
        !doc_out.contains("No upstream"),
        "doctor must not say No upstream when magpie.json is corrupt:\n{doc_out}"
    );
    assert!(
        !doc_out.contains("magpie-rust init --upstream"),
        "doctor must not tell user to run init when magpie.json is corrupt:\n{doc_out}"
    );
    assert!(
        doc_out.contains("restore magpie.json from a backup"),
        "doctor missing recovery hint:\n{doc_out}"
    );
    assert_eq!(fs::read(&reg_path).unwrap(), corrupt_bytes);

    // doctor --json exposes registry_error and avoids misleading init/provider fixes.
    let doc_json_out = run_raw(&["doctor", "--json"]);
    assert!(doc_json_out.status.success());
    let doc_json: serde_json::Value =
        serde_json::from_slice(&doc_json_out.stdout).expect("valid doctor json");
    let reg_err = doc_json["registry_error"]
        .as_str()
        .expect("registry_error string");
    assert!(reg_err.contains(&expected_prefix), "{reg_err}");
    assert!(reg_err.contains("at line 1 column"), "{reg_err}");
    let fixes: Vec<&str> = doc_json["fixes"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(serde_json::Value::as_str)
        .collect();
    assert!(
        fixes.iter().any(|f| f.contains("magpie.json")),
        "doctor --json fixes missing magpie.json guidance: {fixes:?}"
    );
    assert!(
        fixes.iter().all(|f| !f.contains("magpie-rust init")),
        "doctor --json fixes must not suggest init: {fixes:?}"
    );
    assert_eq!(fs::read(&reg_path).unwrap(), corrupt_bytes);

    // Even when a separate magpie-rust.env upstream is configured, doctor still flags the
    // corrupt magpie.json on its own ✗ line rather than silently ignoring it.
    let init = run_raw(&["init", "--upstream", "http://127.0.0.1:1"]);
    assert!(
        init.status.success(),
        "{}",
        String::from_utf8_lossy(&init.stderr)
    );
    let doc_with_env = run_raw(&["doctor"]);
    assert!(doc_with_env.status.success());
    let doc_with_env_out = String::from_utf8(doc_with_env.stdout).unwrap();
    assert!(
        doc_with_env_out.contains("✓ Upstream configured"),
        "{doc_with_env_out}"
    );
    assert!(
        doc_with_env_out
            .lines()
            .any(|line| line.trim_start().starts_with('✗')
                && line.contains(&expected_prefix)
                && line.contains("at line 1 column")),
        "doctor with env upstream still missing ✗ parse error line:\n{doc_with_env_out}"
    );
    assert_eq!(fs::read(&reg_path).unwrap(), corrupt_bytes);
}

#[test]
fn doctor_recognizes_managed_gateway_and_lists_all_enabled_providers() {
    struct DownGuard(std::path::PathBuf, String);
    impl Drop for DownGuard {
        fn drop(&mut self) {
            let _ = Command::new(env!("CARGO_BIN_EXE_magpie-rust"))
                .env("MAGPIE_RUST_LISTEN", &self.1)
                .arg("--home")
                .arg(&self.0)
                .arg("down")
                .output();
        }
    }

    let _port_lock = PORT_ALLOC_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let home = tempfile::tempdir().unwrap();
    // Keep all three listeners bound simultaneously while choosing ports so the OS
    // cannot immediately reuse a just-dropped ephemeral port for another socket in
    // this test (e.g. giving `listen` and `good_listener` the exact same port).
    let good_listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let good_addr = good_listener.local_addr().unwrap();
    let listen_guard = TcpListener::bind("127.0.0.1:0").unwrap();
    let listen_addr = listen_guard.local_addr().unwrap();
    let bad_guard = TcpListener::bind("127.0.0.1:0").unwrap();
    let bad_addr = bad_guard.local_addr().unwrap();
    assert_ne!(listen_addr.port(), good_addr.port());
    assert_ne!(listen_addr.port(), bad_addr.port());
    assert_ne!(good_addr.port(), bad_addr.port());

    let listen = listen_addr.to_string();
    let good_url = format!("http://{good_addr}");
    let bad_url = format!("http://{bad_addr}");

    let run_env = |args: &[&str]| {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_magpie-rust"));
        for (k, _) in std::env::vars() {
            if k.starts_with("MAGPIE_RUST_") || k == "XDG_CONFIG_HOME" || k == "APPDATA" {
                cmd.env_remove(k);
            }
        }
        cmd.env("HOME", home.path())
            .env("USERPROFILE", home.path())
            .env("MAGPIE_RUST_HOME", home.path())
            .env("MAGPIE_RUST_LISTEN", &listen)
            .env("MOCK", "x")
            .args(args);
        let out = cmd.output().unwrap();
        assert!(
            out.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap()
    };

    run_env(&[
        "provider",
        "add",
        "bad",
        "--protocol",
        "anthropic",
        "--base-url",
        &bad_url,
        "--api-key-env",
        "MOCK",
        "--models",
        "m",
        "--priority",
        "1",
    ]);
    run_env(&[
        "provider",
        "add",
        "good",
        "--protocol",
        "anthropic",
        "--base-url",
        &good_url,
        "--api-key-env",
        "MOCK",
        "--models",
        "m",
        "--priority",
        "2",
    ]);
    run_env(&[
        "group",
        "add",
        "g",
        "models=bad/m,good/m",
        "routing=failover",
    ]);
    run_env(&["claude", "group/g"]);

    // Release `listen_guard` and `bad_guard` only right before `doctor` so
    // `listen` is genuinely free and `bad_url` refuses connections.
    drop(listen_guard);
    drop(bad_guard);

    // Before `up`: port is available and both enabled providers are checked.
    let before = run_env(&["doctor"]);
    assert!(
        before.contains(&format!("✓ Port {listen} is available")),
        "{before}"
    );
    assert!(before.contains(&format!("✗ bad  {bad_url}/")), "{before}");
    assert!(before.contains(&format!("✓ good  {good_url}/")), "{before}");

    // Start managed gateway and ensure teardown on drop.
    run_env(&["up"]);
    let _guard = DownGuard(home.path().to_path_buf(), listen.clone());
    let pid: u64 = fs::read_to_string(home.path().join(".config/magpie-rust/magpie-rust.pid"))
        .unwrap()
        .trim()
        .parse()
        .unwrap();

    // Doctor must recognize our managed gateway, NOT flag port conflict, NOT suggest down,
    // and list both enabled providers with their individual reachability.
    let doc_human = run_env(&["doctor"]);
    assert!(
        doc_human.contains(&format!("✓ Gateway running on {listen} (PID {pid})")),
        "expected managed gateway running line:\n{doc_human}"
    );
    assert!(
        !doc_human.contains("is already in use"),
        "doctor falsely flagged own gateway as port conflict:\n{doc_human}"
    );
    assert!(
        !doc_human.contains("magpie-rust down"),
        "doctor should not suggest down for healthy managed gateway:\n{doc_human}"
    );
    assert!(
        doc_human.contains(&format!("✗ bad  {bad_url}/")),
        "doctor missing bad provider:\n{doc_human}"
    );
    assert!(
        doc_human.contains(&format!("✓ good  {good_url}/")),
        "doctor missing good provider:\n{doc_human}"
    );

    let doc_json: serde_json::Value =
        serde_json::from_str(&run_env(&["doctor", "--json"])).unwrap();
    assert_eq!(doc_json["gateway_running"], true);
    assert_eq!(doc_json["gateway_pid"], pid);
    assert_eq!(doc_json["port_available"], false);
    assert!(
        doc_json["fixes"]
            .as_array()
            .unwrap()
            .iter()
            .all(|f| !f.as_str().unwrap_or_default().contains("magpie-rust down")),
        "fixes should not suggest down: {}",
        doc_json["fixes"]
    );
    let upstreams = doc_json["upstreams"].as_array().unwrap();
    assert_eq!(upstreams.len(), 2, "{upstreams:?}");
    assert_eq!(upstreams[0]["provider"], "bad");
    assert_eq!(upstreams[0]["reachable"], false);
    assert_eq!(upstreams[1]["provider"], "good");
    assert_eq!(upstreams[1]["reachable"], true);

    run_env(&["down"]);
    drop(good_listener);
}

#[test]
fn doctor_reports_external_port_conflict_and_other_home_gateway() {
    struct DownGuard(std::path::PathBuf, String);
    impl Drop for DownGuard {
        fn drop(&mut self) {
            let _ = Command::new(env!("CARGO_BIN_EXE_magpie-rust"))
                .env("MAGPIE_RUST_LISTEN", &self.1)
                .arg("--home")
                .arg(&self.0)
                .arg("down")
                .output();
        }
    }

    let run_in = |home: &std::path::Path, listen: &str, args: &[&str]| {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_magpie-rust"));
        for (k, _) in std::env::vars() {
            if k.starts_with("MAGPIE_RUST_") || k == "XDG_CONFIG_HOME" || k == "APPDATA" {
                cmd.env_remove(k);
            }
        }
        cmd.env("HOME", home)
            .env("USERPROFILE", home)
            .env("MAGPIE_RUST_HOME", home)
            .env("MAGPIE_RUST_LISTEN", listen)
            .args(args);
        let out = cmd.output().unwrap();
        assert!(
            out.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap()
    };

    let _port_lock = PORT_ALLOC_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    // 1. External non-magpie listener occupying the port -> must report ✗ already in use.
    let home_a = tempfile::tempdir().unwrap();
    let blocker = TcpListener::bind("127.0.0.1:0").unwrap();
    let blocked_addr = blocker.local_addr().unwrap().to_string();
    let out_ext = run_in(home_a.path(), &blocked_addr, &["doctor"]);
    assert!(
        out_ext.contains(&format!("✗ Port {blocked_addr} is already in use")),
        "{out_ext}"
    );
    assert!(!out_ext.contains("✓ Gateway running"), "{out_ext}");
    assert!(out_ext.contains("magpie-rust down"), "{out_ext}");
    let json_ext: serde_json::Value =
        serde_json::from_str(&run_in(home_a.path(), &blocked_addr, &["doctor", "--json"])).unwrap();
    assert_eq!(json_ext["port_available"], false);
    assert_eq!(json_ext["gateway_running"], false);
    assert!(json_ext["gateway_pid"].is_null());
    drop(blocker);

    // 2. A gateway managed by a DIFFERENT home occupying the port -> must still report ✗.
    let home_other = tempfile::tempdir().unwrap();
    let home_self = tempfile::tempdir().unwrap();
    let shared_guard = TcpListener::bind("127.0.0.1:0").unwrap();
    let shared_addr = shared_guard.local_addr().unwrap().to_string();
    run_in(
        home_other.path(),
        &shared_addr,
        &[
            "init",
            "--upstream",
            "http://127.0.0.1:1",
            "--listen",
            &shared_addr,
        ],
    );
    drop(shared_guard);
    run_in(home_other.path(), &shared_addr, &["up"]);
    let _guard = DownGuard(home_other.path().to_path_buf(), shared_addr.clone());

    let out_other = run_in(home_self.path(), &shared_addr, &["doctor"]);
    assert!(
        out_other.contains(&format!("✗ Port {shared_addr} is already in use")),
        "other home's gateway should not be treated as this home's managed gateway:\n{out_other}"
    );
    assert!(!out_other.contains("✓ Gateway running"), "{out_other}");
    let json_other: serde_json::Value = serde_json::from_str(&run_in(
        home_self.path(),
        &shared_addr,
        &["doctor", "--json"],
    ))
    .unwrap();
    assert_eq!(json_other["gateway_running"], false);
    assert!(json_other["gateway_pid"].is_null());

    run_in(home_other.path(), &shared_addr, &["down"]);
}

#[test]
fn codex_and_gemini_env_preserve_crlf_and_restore_byte_exact() {
    let home = tempfile::tempdir().unwrap();
    let run = |args: &[&str]| {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_magpie-rust"));
        for (k, _) in std::env::vars() {
            if k.starts_with("MAGPIE_RUST_") || k == "XDG_CONFIG_HOME" || k == "APPDATA" {
                cmd.env_remove(k);
            }
        }
        cmd.env("HOME", home.path())
            .env("USERPROFILE", home.path())
            .env("MAGPIE_RUST_HOME", home.path())
            .env("MAGPIE_RUST_LISTEN", "127.0.0.1:18787")
            .args(args);
        let out = cmd.output().unwrap();
        assert!(
            out.status.success(),
            "{args:?}: stdout={} stderr={}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
    };

    let codex_path = home.path().join(".codex/config.toml");
    std::fs::create_dir_all(codex_path.parent().unwrap()).unwrap();
    let codex_orig = b"# User comment\r\nmodel = \"o3-mini\"\r\n\r\n[profiles.custom]\r\n# Keep me\r\nmodel = \"gpt-4.1\"\r\n";
    std::fs::write(&codex_path, codex_orig).unwrap();

    let gemini_env_path = home.path().join(".gemini/.env");
    std::fs::create_dir_all(gemini_env_path.parent().unwrap()).unwrap();
    let gemini_env_orig = b"EXISTING_VAR=keep\r\n";
    std::fs::write(&gemini_env_path, gemini_env_orig).unwrap();

    run(&[
        "provider",
        "add",
        "deepseek",
        "--api-key-env",
        "DEEPSEEK_API_KEY",
    ]);
    run(&["codex", "deepseek/deepseek-v4"]);
    run(&["gemini", "deepseek/deepseek-v4"]);

    let codex_wired = std::fs::read_to_string(&codex_path).unwrap();
    assert!(codex_wired.contains("\r\n"), "lost CRLF:\n{codex_wired:?}");
    assert!(
        !codex_wired.replace("\r\n", "").contains('\n'),
        "mixed LF into CRLF Codex TOML:\n{codex_wired:?}"
    );
    assert!(codex_wired.contains("# User comment"));
    assert!(codex_wired.contains("# Keep me"));

    let gemini_wired = std::fs::read_to_string(&gemini_env_path).unwrap();
    assert!(
        gemini_wired.contains("\r\n"),
        "lost CRLF in gemini .env:\n{gemini_wired:?}"
    );
    assert!(
        !gemini_wired.replace("\r\n", "").contains('\n'),
        "mixed LF into CRLF gemini .env:\n{gemini_wired:?}"
    );
    assert!(gemini_wired.contains("EXISTING_VAR=keep"));

    run(&["disconnect", "all"]);
    assert_eq!(std::fs::read(&codex_path).unwrap(), codex_orig);
    assert_eq!(std::fs::read(&gemini_env_path).unwrap(), gemini_env_orig);
    assert!(!home.path().join(".gemini/settings.json").exists());
}

#[test]
fn passthrough_group_and_profile_switch_preserve_passthrough_wiring() {
    let home = tempfile::tempdir().unwrap();
    let run = |args: &[&str]| {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_magpie-rust"));
        for (k, _) in std::env::vars() {
            if k.starts_with("MAGPIE_RUST_") || k == "XDG_CONFIG_HOME" || k == "APPDATA" {
                cmd.env_remove(k);
            }
        }
        cmd.env("HOME", home.path())
            .env("USERPROFILE", home.path())
            .env("MAGPIE_RUST_HOME", home.path())
            .env("MAGPIE_RUST_LISTEN", "127.0.0.1:18788")
            .args(args);
        let out = cmd.output().unwrap();
        assert!(
            out.status.success(),
            "{args:?}: stdout={} stderr={}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap()
    };

    run(&[
        "provider",
        "add",
        "claude-sub",
        "--protocol",
        "anthropic",
        "--base-url",
        "https://api.anthropic.com",
        "--auth",
        "passthrough",
    ]);
    run(&[
        "provider",
        "add",
        "deepseek",
        "--api-key-env",
        "DEEPSEEK_API_KEY",
    ]);
    run(&[
        "group",
        "add",
        "sub-fallback",
        "models=claude-sub/*,deepseek/deepseek-chat",
        "routing=failover",
    ]);

    // Single-step binding of a passthrough-primary group must use passthrough wiring
    // (preserve client auth and model instead of injecting ANTHROPIC_MODEL / fake token).
    let bind_out = run(&["claude", "group/sub-fallback"]);
    assert!(bind_out.contains("passthrough"), "{bind_out}");

    let claude_path = home.path().join(".claude/settings.json");
    let read_claude_env = || -> serde_json::Value {
        serde_json::from_str::<serde_json::Value>(&std::fs::read_to_string(&claude_path).unwrap())
            .unwrap()["env"]
            .clone()
    };
    let env_sub = read_claude_env();
    assert_eq!(env_sub["ANTHROPIC_BASE_URL"], "http://127.0.0.1:18788");
    assert!(env_sub.get("ANTHROPIC_MODEL").is_none(), "{env_sub}");
    assert!(env_sub.get("ANTHROPIC_AUTH_TOKEN").is_none(), "{env_sub}");

    run(&["save", "sub-mode"]);
    run(&["claude", "deepseek/deepseek-chat"]);
    let env_api = read_claude_env();
    assert_eq!(env_api["ANTHROPIC_MODEL"], "deepseek/deepseek-chat");
    assert_eq!(env_api["ANTHROPIC_AUTH_TOKEN"], "magpie-rust-local");

    // Switching back to the saved passthrough profile must restore passthrough wiring.
    run(&["use", "sub-mode"]);
    let env_restored = read_claude_env();
    assert_eq!(env_restored["ANTHROPIC_BASE_URL"], "http://127.0.0.1:18788");
    assert!(
        env_restored.get("ANTHROPIC_MODEL").is_none(),
        "profile switch leaked ANTHROPIC_MODEL into passthrough wiring: {env_restored}"
    );
    assert!(
        env_restored.get("ANTHROPIC_AUTH_TOKEN").is_none(),
        "profile switch leaked ANTHROPIC_AUTH_TOKEN into passthrough wiring: {env_restored}"
    );
}

#[test]
fn up_surfaces_port_conflict_reason_in_stderr() {
    let _port_lock = PORT_ALLOC_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let home = tempfile::tempdir().unwrap();
    let blocker = TcpListener::bind("127.0.0.1:0").unwrap();
    let listen = blocker.local_addr().unwrap().to_string();

    let mut init_cmd = Command::new(env!("CARGO_BIN_EXE_magpie-rust"));
    for (k, _) in std::env::vars() {
        if k.starts_with("MAGPIE_RUST_") || k == "XDG_CONFIG_HOME" || k == "APPDATA" {
            init_cmd.env_remove(k);
        }
    }
    let init_out = init_cmd
        .env("HOME", home.path())
        .env("USERPROFILE", home.path())
        .env("MAGPIE_RUST_HOME", home.path())
        .args([
            "init",
            "--upstream",
            "http://127.0.0.1:1",
            "--listen",
            &listen,
        ])
        .output()
        .unwrap();
    assert!(init_out.status.success());

    let mut up_cmd = Command::new(env!("CARGO_BIN_EXE_magpie-rust"));
    for (k, _) in std::env::vars() {
        if k.starts_with("MAGPIE_RUST_") || k == "XDG_CONFIG_HOME" || k == "APPDATA" {
            up_cmd.env_remove(k);
        }
    }
    let up_out = up_cmd
        .env("HOME", home.path())
        .env("USERPROFILE", home.path())
        .env("MAGPIE_RUST_HOME", home.path())
        .env("MAGPIE_RUST_LISTEN", &listen)
        .arg("up")
        .output()
        .unwrap();
    assert!(!up_out.status.success());
    let stderr = String::from_utf8_lossy(&up_out.stderr);
    assert!(
        stderr.contains("already in use"),
        "expected port conflict reason directly in `up` stderr, got:\n{stderr}"
    );
    drop(blocker);
}

#[test]
fn connect_rejects_readonly_config_in_cjk_space_home_and_recovers_after_chmod() {
    let base = tempfile::tempdir().unwrap();
    let home = base.path().join("测试 用户");
    let codex_dir = home.join(".codex");
    fs::create_dir_all(&codex_dir).unwrap();
    let codex_cfg = codex_dir.join("config.toml");
    let original = b"# CJK path test\r\nmodel = \"gpt-orig\"\r\n";
    fs::write(&codex_cfg, original).unwrap();

    let mut ro = fs::metadata(&codex_cfg).unwrap().permissions();
    ro.set_readonly(true);
    fs::set_permissions(&codex_cfg, ro).unwrap();

    let run_cmd = |args: &[&str]| {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_magpie-rust"));
        for (k, _) in std::env::vars() {
            if k.starts_with("MAGPIE_RUST_")
                || k.starts_with("CODEX_")
                || k == "XDG_CONFIG_HOME"
                || k == "APPDATA"
            {
                cmd.env_remove(k);
            }
        }
        cmd.env("HOME", &home)
            .env("USERPROFILE", &home)
            .env("MAGPIE_RUST_HOME", &home)
            .env("CODEX_HOME", &codex_dir)
            .env("MAGPIE_RUST_LISTEN", "127.0.0.1:18791")
            .args(args)
            .output()
            .unwrap()
    };

    let list_codex = || {
        let mut names: Vec<String> = fs::read_dir(&codex_dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    };

    // 1. `connect codex` must fail clearly on read-only config.toml and leave zero artifacts.
    let ro_connect = run_cmd(&["connect", "codex"]);
    assert!(
        !ro_connect.status.success(),
        "connect codex unexpectedly succeeded on read-only file: stdout={} stderr={}",
        String::from_utf8_lossy(&ro_connect.stdout),
        String::from_utf8_lossy(&ro_connect.stderr),
    );
    let ro_err = String::from_utf8_lossy(&ro_connect.stderr);
    assert!(
        ro_err.contains("read-only") || ro_err.contains("not writable"),
        "expected read-only error message, got:\n{ro_err}"
    );
    assert_eq!(list_codex(), vec!["config.toml".to_owned()]);
    assert_eq!(fs::read(&codex_cfg).unwrap(), original);
    assert!(fs::metadata(&codex_cfg).unwrap().permissions().readonly());

    // 2. Direct target binding (`codex <provider>/<model>`) must also fail cleanly on read-only file.
    let prov = run_cmd(&[
        "provider",
        "add",
        "p1",
        "--protocol",
        "openai-responses",
        "--base-url",
        "http://127.0.0.1:1",
        "--api-key-env",
        "DUMMY_KEY",
        "--models",
        "gpt-5.5",
    ]);
    assert!(prov.status.success());
    let ro_bind = run_cmd(&["codex", "p1/gpt-5.5"]);
    assert!(!ro_bind.status.success());
    assert_eq!(list_codex(), vec!["config.toml".to_owned()]);
    assert_eq!(fs::read(&codex_cfg).unwrap(), original);

    // 3. Restoring write permissions lets `connect codex` succeed and `disconnect all` restore byte-for-byte.
    let mut rw = fs::metadata(&codex_cfg).unwrap().permissions();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        rw.set_mode(0o644);
    }
    #[cfg(not(unix))]
    {
        rw.set_readonly(false);
    }
    fs::set_permissions(&codex_cfg, rw).unwrap();

    let ok_connect = run_cmd(&["connect", "codex"]);
    assert!(
        ok_connect.status.success(),
        "connect codex failed after chmod writable: {}",
        String::from_utf8_lossy(&ok_connect.stderr)
    );
    assert_ne!(fs::read(&codex_cfg).unwrap(), original);

    let ok_disconnect = run_cmd(&["disconnect", "all"]);
    assert!(
        ok_disconnect.status.success(),
        "disconnect all failed: {}",
        String::from_utf8_lossy(&ok_disconnect.stderr)
    );
    assert_eq!(list_codex(), vec!["config.toml".to_owned()]);
    assert_eq!(fs::read(&codex_cfg).unwrap(), original);
}

#[test]
fn up_recovers_from_stale_pid_lease_after_sigkill() {
    let _port_lock = PORT_ALLOC_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let home = tempfile::tempdir().unwrap();
    let listen_guard = TcpListener::bind("127.0.0.1:0").unwrap();
    let listen = listen_guard.local_addr().unwrap().to_string();
    drop(listen_guard);

    let run_env = |args: &[&str]| {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_magpie-rust"));
        for (k, _) in std::env::vars() {
            if k.starts_with("MAGPIE_RUST_") || k == "XDG_CONFIG_HOME" || k == "APPDATA" {
                cmd.env_remove(k);
            }
        }
        let out = cmd
            .env("HOME", home.path())
            .env("USERPROFILE", home.path())
            .env("MAGPIE_RUST_HOME", home.path())
            .env("MAGPIE_RUST_LISTEN", &listen)
            .args(args)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{args:?}: stdout={} stderr={}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap()
    };

    run_env(&[
        "init",
        "--upstream",
        "http://127.0.0.1:1",
        "--listen",
        &listen,
    ]);
    struct DownGuard(std::path::PathBuf, String);
    impl Drop for DownGuard {
        fn drop(&mut self) {
            let mut cmd = Command::new(env!("CARGO_BIN_EXE_magpie-rust"));
            for (k, _) in std::env::vars() {
                if k.starts_with("MAGPIE_RUST_") || k == "XDG_CONFIG_HOME" || k == "APPDATA" {
                    cmd.env_remove(k);
                }
            }
            let _ = cmd
                .env("HOME", &self.0)
                .env("USERPROFILE", &self.0)
                .env("MAGPIE_RUST_HOME", &self.0)
                .env("MAGPIE_RUST_LISTEN", &self.1)
                .arg("down")
                .output();
        }
    }

    run_env(&["up"]);
    let _guard = DownGuard(home.path().to_path_buf(), listen.clone());

    let pid_file = home.path().join(".config/magpie-rust/magpie-rust.pid");
    let old_pid: u64 = fs::read_to_string(&pid_file)
        .unwrap()
        .trim()
        .parse()
        .unwrap();

    // Force-kill the managed gateway abruptly so it cannot clean up its `.pid` lease.
    #[cfg(unix)]
    let kill_status = Command::new("kill")
        .args(["-9", &old_pid.to_string()])
        .status()
        .unwrap();
    #[cfg(windows)]
    let kill_status = Command::new("taskkill")
        .args(["/F", "/PID", &old_pid.to_string()])
        .status()
        .unwrap();
    assert!(kill_status.success(), "failed to force-kill PID {old_pid}");

    // Wait briefly for OS to release the socket and file lock.
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while std::time::Instant::now() < deadline {
        if TcpListener::bind(&listen).is_ok() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    assert!(
        pid_file.exists(),
        "stale pid file should still exist before recovery"
    );

    // `magpie-rust up` must detect the stale lease, clean it up, and restart cleanly.
    let recovered = run_env(&["up"]);
    assert!(
        recovered.contains("Running"),
        "expected fresh start after SIGKILL, got: {recovered}"
    );
    let status: serde_json::Value = serde_json::from_str(&run_env(&["status", "--json"])).unwrap();
    assert_eq!(status["running"], true);
    let new_pid = status["pid"].as_u64().unwrap();
    assert_ne!(new_pid, old_pid);
    assert_eq!(
        fs::read_to_string(&pid_file).unwrap().trim(),
        new_pid.to_string()
    );

    run_env(&["down"]);
    assert!(!pid_file.exists());
}

#[test]
fn connect_profile_use_and_disconnect_preserve_permissions_for_all_clients() {
    let home = tempfile::tempdir().unwrap();
    let root = home.path();

    let codex_cfg = root.join(".codex/config.toml");
    let claude_cfg = root.join(".claude/settings.json");
    let opencode_cfg = root.join(".config/opencode/opencode.json");
    let gemini_cfg = root.join(".gemini/settings.json");
    let gemini_env = root.join(".gemini/.env");

    for p in [
        &codex_cfg,
        &claude_cfg,
        &opencode_cfg,
        &gemini_cfg,
        &gemini_env,
    ] {
        fs::create_dir_all(p.parent().unwrap()).unwrap();
    }

    let orig_codex = b"# Codex\nmodel = \"gpt-orig\"\n";
    let orig_claude = b"{\n  \"theme\": \"dark\"\n}\n";
    let orig_opencode = b"{\n  \"model\": \"orig/m\"\n}\n";
    let orig_gemini = b"{\n  \"selectedAuthType\": \"gemini-api-key\"\n}\n";
    let orig_gemini_env = b"CUSTOM_VAR=1\n";

    fs::write(&codex_cfg, orig_codex).unwrap();
    fs::write(&claude_cfg, orig_claude).unwrap();
    fs::write(&opencode_cfg, orig_opencode).unwrap();
    fs::write(&gemini_cfg, orig_gemini).unwrap();
    fs::write(&gemini_env, orig_gemini_env).unwrap();

    #[cfg(unix)]
    let set_mode = |p: &std::path::Path, mode: u32| {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(p, fs::Permissions::from_mode(mode)).unwrap();
    };
    #[cfg(unix)]
    let get_mode = |p: &std::path::Path| -> u32 {
        use std::os::unix::fs::PermissionsExt;
        fs::metadata(p).unwrap().permissions().mode() & 0o777
    };

    #[cfg(unix)]
    {
        set_mode(&codex_cfg, 0o644);
        set_mode(&claude_cfg, 0o640);
        set_mode(&opencode_cfg, 0o644);
        set_mode(&gemini_cfg, 0o640);
        set_mode(&gemini_env, 0o640);
    }

    let run_cmd = |args: &[&str]| {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_magpie-rust"));
        for (k, _) in std::env::vars() {
            if k.starts_with("MAGPIE_RUST_")
                || k.starts_with("CODEX_")
                || k.starts_with("CLAUDE_")
                || k.starts_with("OPENCODE_")
                || k.starts_with("GEMINI_")
                || k == "XDG_CONFIG_HOME"
                || k == "APPDATA"
            {
                cmd.env_remove(k);
            }
        }
        let out = cmd
            .env("HOME", root)
            .env("USERPROFILE", root)
            .env("MAGPIE_RUST_HOME", root)
            .env("MAGPIE_RUST_LISTEN", "127.0.0.1:18792")
            .args(args)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{args:?}: stdout={} stderr={}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap()
    };

    let targets: [(&std::path::Path, &[u8], u32); 5] = [
        (&codex_cfg, orig_codex, 0o644),
        (&claude_cfg, orig_claude, 0o640),
        (&opencode_cfg, orig_opencode, 0o644),
        (&gemini_cfg, orig_gemini, 0o640),
        (&gemini_env, orig_gemini_env, 0o640),
    ];

    #[cfg(unix)]
    let assert_modes_and_sidecars = |stage: &str| {
        for (path, _, expected) in targets {
            let actual = get_mode(path);
            assert_eq!(
                actual,
                expected,
                "{stage}: {} mode changed (expected {:o}, got {:o})",
                path.display(),
                expected,
                actual
            );
            for suffix in [".magpie-rust.bak", ".magpie-rust.json"] {
                let mut sidecar = path.as_os_str().to_owned();
                sidecar.push(suffix);
                let sidecar_path = std::path::PathBuf::from(sidecar);
                let sm = get_mode(&sidecar_path);
                assert_eq!(
                    sm & !expected,
                    0,
                    "{stage}: sidecar {} mode {:o} is wider than original {:o}",
                    sidecar_path.display(),
                    sm,
                    expected
                );
                assert_eq!(
                    sm & 0o077,
                    0,
                    "{stage}: sidecar {} should not expose group/other bits (got {:o})",
                    sidecar_path.display(),
                    sm
                );
            }
        }
    };

    // 1. `connect all` preserves every client config's permissions and keeps backups/markers <= original.
    run_cmd(&[
        "init",
        "--upstream",
        "http://127.0.0.1:1",
        "--listen",
        "127.0.0.1:18792",
    ]);
    run_cmd(&["connect", "all"]);
    #[cfg(unix)]
    assert_modes_and_sidecars("after connect all");

    // 2. Direct agent bindings + `save` + `use <profile>` keep permissions intact across all 4 clients.
    run_cmd(&[
        "provider",
        "add",
        "pa",
        "--protocol",
        "anthropic",
        "--base-url",
        "http://127.0.0.1:1",
        "--api-key-env",
        "KEY_A",
        "--models",
        "m-a",
    ]);
    run_cmd(&[
        "provider",
        "add",
        "pb",
        "--protocol",
        "openai-responses",
        "--base-url",
        "http://127.0.0.1:1",
        "--api-key-env",
        "KEY_B",
        "--models",
        "m-b",
    ]);
    run_cmd(&["claude", "pa/m-a"]);
    run_cmd(&["codex", "pb/m-b"]);
    run_cmd(&["opencode", "pb/m-b"]);
    run_cmd(&["gemini", "pa/m-a"]);
    run_cmd(&["save", "prof-a"]);
    #[cfg(unix)]
    assert_modes_and_sidecars("after binding prof-a");

    run_cmd(&["claude", "pb/m-b"]);
    run_cmd(&["codex", "pa/m-a"]);
    run_cmd(&["opencode", "pa/m-a"]);
    run_cmd(&["gemini", "pb/m-b"]);
    run_cmd(&["save", "prof-b"]);
    #[cfg(unix)]
    assert_modes_and_sidecars("after binding prof-b");

    run_cmd(&["use", "prof-a"]);
    #[cfg(unix)]
    assert_modes_and_sidecars("after use prof-a");

    run_cmd(&["use", "prof-b"]);
    #[cfg(unix)]
    assert_modes_and_sidecars("after use prof-b");

    // 3. `disconnect all` restores both exact original bytes AND exact original permissions.
    run_cmd(&["disconnect", "all"]);
    for (path, orig_bytes, expected) in targets {
        assert_eq!(
            fs::read(path).unwrap(),
            orig_bytes,
            "{} bytes not restored",
            path.display()
        );
        #[cfg(unix)]
        assert_eq!(
            get_mode(path),
            expected,
            "{} mode not restored after disconnect (expected {:o}, got {:o})",
            path.display(),
            expected,
            get_mode(path)
        );
        #[cfg(not(unix))]
        let _ = expected;
    }

    // 4. Newly created client file (did not exist before connect) keeps 0600 on Unix and is removed on disconnect.
    fs::remove_file(&claude_cfg).unwrap();
    run_cmd(&["connect", "claude"]);
    assert!(claude_cfg.exists());
    #[cfg(unix)]
    assert_eq!(get_mode(&claude_cfg), 0o600);
    run_cmd(&["disconnect", "claude"]);
    assert!(!claude_cfg.exists());
}

#[cfg(unix)]
#[test]
fn registry_writes_follow_relative_links_and_reject_invalid_targets() {
    use std::os::unix::fs::{MetadataExt, PermissionsExt, symlink};

    let home = tempfile::tempdir().unwrap();
    let config = home.path().join("config");
    let registry = config.join("magpie-rust/magpie.json");
    let alias = home.path().join("alias");
    let target = home.path().join("中文 路径/magpie.json");
    let add = |name: &str| {
        Command::new(env!("CARGO_BIN_EXE_magpie-rust"))
            .env_clear()
            .env("HOME", home.path())
            .env("XDG_CONFIG_HOME", &config)
            .args([
                "provider",
                "add",
                name,
                "--base-url",
                "http://127.0.0.1:9",
                "--api-key-env",
                "TEST",
            ])
            .output()
            .unwrap()
    };
    assert!(add("alpha").status.success());
    fs::create_dir(target.parent().unwrap()).unwrap();
    fs::rename(&registry, &target).unwrap();
    fs::set_permissions(&target, fs::Permissions::from_mode(0o640)).unwrap();
    symlink("中文 路径/magpie.json", &alias).unwrap();
    symlink("../../alias", &registry).unwrap();
    let inode = fs::metadata(&target).unwrap().ino();
    let result = add("beta");
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let meta = fs::metadata(&target).unwrap();
    assert_ne!(inode, meta.ino());
    assert_eq!(meta.mode() & 0o777, 0o640);
    let bytes = fs::read(&target).unwrap();
    let reg: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(reg["providers"]["alpha"]["name"], "alpha");
    assert_eq!(reg["providers"]["beta"]["name"], "beta");
    fs::set_permissions(&target, fs::Permissions::from_mode(0o444)).unwrap();
    let result = add("gamma");
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("read-only"));
    assert_eq!(fs::read(&target).unwrap(), bytes);
    fs::remove_file(&target).unwrap();
    let result = add("delta");
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("dangling symlink"));
    assert!(!target.exists());
    assert_eq!(
        fs::read_link(&registry).unwrap(),
        std::path::Path::new("../../alias")
    );
    assert_eq!(
        fs::read_link(&alias).unwrap(),
        std::path::Path::new("中文 路径/magpie.json")
    );
}

#[cfg(unix)]
#[test]
fn connect_and_disconnect_preserve_dotfiles_symlinks_and_reject_dangling_symlinks() {
    use std::os::unix::fs::{PermissionsExt, symlink};

    let home = tempfile::tempdir().unwrap();
    let root = home.path();
    let dotfiles = root.join("dotfiles");
    fs::create_dir_all(&dotfiles).unwrap();
    fs::create_dir_all(root.join(".codex")).unwrap();
    fs::create_dir_all(root.join(".claude")).unwrap();

    let codex_target = dotfiles.join("codex-config.toml");
    let claude_target = dotfiles.join("claude-settings.json");
    let codex_link = root.join(".codex/config.toml");
    let claude_link = root.join(".claude/settings.json");

    let orig_codex = b"# dotfiles codex\nmodel = \"gpt-5.2\"\n";
    let orig_claude = b"{\n  \"env\": {\n    \"KEEP\": \"1\"\n  }\n}\n";
    fs::write(&codex_target, orig_codex).unwrap();
    fs::write(&claude_target, orig_claude).unwrap();
    fs::set_permissions(&codex_target, fs::Permissions::from_mode(0o644)).unwrap();
    fs::set_permissions(&claude_target, fs::Permissions::from_mode(0o640)).unwrap();

    // Test both an absolute symlink and a relative symlink.
    let claude_rel = std::path::PathBuf::from("../dotfiles/claude-settings.json");
    symlink(&codex_target, &codex_link).unwrap();
    symlink(&claude_rel, &claude_link).unwrap();

    let run_raw = |args: &[&str]| {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_magpie-rust"));
        for (k, _) in std::env::vars() {
            if k.starts_with("MAGPIE_RUST_")
                || k.starts_with("CODEX_")
                || k.starts_with("CLAUDE_")
                || k.starts_with("OPENCODE_")
                || k.starts_with("GEMINI_")
                || k == "XDG_CONFIG_HOME"
                || k == "APPDATA"
            {
                cmd.env_remove(k);
            }
        }
        cmd.env("HOME", root)
            .env("USERPROFILE", root)
            .env("MAGPIE_RUST_HOME", root)
            .env("MAGPIE_RUST_LISTEN", "127.0.0.1:18793")
            .args(args)
            .output()
            .unwrap()
    };

    // 1. Connect both symlinked configs and verify symlinks remain symlinks while targets update.
    for client in ["codex", "claude"] {
        let out = run_raw(&["connect", client]);
        assert!(
            out.status.success(),
            "connect {client} failed: stdout={} stderr={}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
    }

    assert!(
        fs::symlink_metadata(&codex_link)
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert!(
        fs::symlink_metadata(&claude_link)
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert_eq!(fs::read_link(&codex_link).unwrap(), codex_target);
    assert_eq!(fs::read_link(&claude_link).unwrap(), claude_rel);
    assert!(
        fs::read_to_string(&codex_target)
            .unwrap()
            .contains("http://127.0.0.1:18793/v1")
    );
    assert!(
        fs::read_to_string(&claude_target)
            .unwrap()
            .contains("http://127.0.0.1:18793")
    );
    assert_eq!(
        fs::metadata(&codex_target).unwrap().permissions().mode() & 0o777,
        0o644
    );
    assert_eq!(
        fs::metadata(&claude_target).unwrap().permissions().mode() & 0o777,
        0o640
    );

    // Doctor reports both connected.
    let doc = run_raw(&["doctor", "--clients-only", "--json"]);
    assert!(
        doc.status.success(),
        "{}",
        String::from_utf8_lossy(&doc.stderr)
    );
    let doc_json: serde_json::Value = serde_json::from_slice(&doc.stdout).unwrap();
    assert_eq!(doc_json["clients"]["codex"], true);
    assert_eq!(doc_json["clients"]["claude"], true);

    // 2. Disconnect all restores exact target bytes & permissions while preserving symlinks.
    let disc = run_raw(&["disconnect", "all"]);
    assert!(
        disc.status.success(),
        "disconnect all failed: stdout={} stderr={}",
        String::from_utf8_lossy(&disc.stdout),
        String::from_utf8_lossy(&disc.stderr)
    );
    assert!(
        fs::symlink_metadata(&codex_link)
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert!(
        fs::symlink_metadata(&claude_link)
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert_eq!(fs::read_link(&codex_link).unwrap(), codex_target);
    assert_eq!(fs::read_link(&claude_link).unwrap(), claude_rel);
    assert_eq!(fs::read(&codex_target).unwrap(), orig_codex);
    assert_eq!(fs::read(&claude_target).unwrap(), orig_claude);
    assert_eq!(
        fs::metadata(&codex_target).unwrap().permissions().mode() & 0o777,
        0o644
    );
    assert_eq!(
        fs::metadata(&claude_target).unwrap().permissions().mode() & 0o777,
        0o640
    );

    // 3. Read-only symlink target is rejected cleanly without mutating target or creating sidecars.
    fs::set_permissions(&codex_target, fs::Permissions::from_mode(0o444)).unwrap();
    let ro = run_raw(&["connect", "codex"]);
    assert!(!ro.status.success());
    let ro_err = String::from_utf8_lossy(&ro.stderr);
    assert!(ro_err.contains("read-only"), "stderr={ro_err}");
    assert_eq!(fs::read(&codex_target).unwrap(), orig_codex);
    assert!(!root.join(".codex/config.toml.magpie-rust.bak").exists());
    fs::set_permissions(&codex_target, fs::Permissions::from_mode(0o644)).unwrap();

    // 4. Dangling symlink fails cleanly with a readable error and leaves symlink untouched.
    fs::remove_file(&codex_link).unwrap();
    let missing_target = dotfiles.join("missing.toml");
    symlink(&missing_target, &codex_link).unwrap();
    let dangling = run_raw(&["connect", "codex"]);
    assert!(!dangling.status.success());
    let dang_err = String::from_utf8_lossy(&dangling.stderr);
    assert!(
        dang_err.contains("dangling symlink") && dang_err.contains("does not exist"),
        "expected friendly dangling symlink error, got: {dang_err}"
    );
    assert!(
        fs::symlink_metadata(&codex_link)
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert!(!missing_target.exists());

    // 5. Symlink pointing to a directory fails cleanly without panic.
    fs::remove_file(&codex_link).unwrap();
    symlink(&dotfiles, &codex_link).unwrap();
    let dir_link = run_raw(&["connect", "codex"]);
    assert!(!dir_link.status.success());
    let dir_err = String::from_utf8_lossy(&dir_link.stderr);
    assert!(
        dir_err.contains("points to a non-file"),
        "expected non-file symlink error, got: {dir_err}"
    );
}

#[test]
fn concurrent_connect_same_and_different_clients_is_serialized_and_restores_cleanly() {
    let home = tempfile::tempdir().unwrap();
    let root = home.path();
    let codex_cfg = root.join(".codex/config.toml");
    let claude_cfg = root.join(".claude/settings.json");
    fs::create_dir_all(codex_cfg.parent().unwrap()).unwrap();
    fs::create_dir_all(claude_cfg.parent().unwrap()).unwrap();

    let orig_codex = b"# concurrent codex\nmodel = \"gpt-5.2\"\n";
    let orig_claude = b"{\n  \"env\": {\n    \"CONCURRENT\": \"1\"\n  }\n}\n";

    let spawn_connect = |client: &str| {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_magpie-rust"));
        for (k, _) in std::env::vars() {
            if k.starts_with("MAGPIE_RUST_")
                || k.starts_with("CODEX_")
                || k.starts_with("CLAUDE_")
                || k.starts_with("OPENCODE_")
                || k.starts_with("GEMINI_")
                || k == "XDG_CONFIG_HOME"
                || k == "APPDATA"
            {
                cmd.env_remove(k);
            }
        }
        cmd.env("HOME", root)
            .env("USERPROFILE", root)
            .env("MAGPIE_RUST_HOME", root)
            .env("MAGPIE_RUST_LISTEN", "127.0.0.1:18794")
            .args(["connect", client])
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .unwrap()
    };

    let run_disconnect_all = || {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_magpie-rust"));
        for (k, _) in std::env::vars() {
            if k.starts_with("MAGPIE_RUST_")
                || k.starts_with("CODEX_")
                || k.starts_with("CLAUDE_")
                || k.starts_with("OPENCODE_")
                || k.starts_with("GEMINI_")
                || k == "XDG_CONFIG_HOME"
                || k == "APPDATA"
            {
                cmd.env_remove(k);
            }
        }
        let out = cmd
            .env("HOME", root)
            .env("USERPROFILE", root)
            .env("MAGPIE_RUST_HOME", root)
            .env("MAGPIE_RUST_LISTEN", "127.0.0.1:18794")
            .args(["disconnect", "all"])
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "disconnect all failed: stdout={} stderr={}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
    };

    // 1. Concurrent connect codex + connect claude
    fs::write(&codex_cfg, orig_codex).unwrap();
    fs::write(&claude_cfg, orig_claude).unwrap();
    let p_codex = spawn_connect("codex");
    let p_claude = spawn_connect("claude");
    let o_codex = p_codex.wait_with_output().unwrap();
    let o_claude = p_claude.wait_with_output().unwrap();
    assert!(
        o_codex.status.success(),
        "codex failed: {}",
        String::from_utf8_lossy(&o_codex.stderr)
    );
    assert!(
        o_claude.status.success(),
        "claude failed: {}",
        String::from_utf8_lossy(&o_claude.stderr)
    );
    let parsed: serde_json::Value =
        serde_json::from_slice(&fs::read(&claude_cfg).unwrap()).unwrap();
    assert_eq!(
        parsed["env"]["ANTHROPIC_BASE_URL"],
        "http://127.0.0.1:18794"
    );
    run_disconnect_all();
    assert_eq!(fs::read(&codex_cfg).unwrap(), orig_codex);
    assert_eq!(fs::read(&claude_cfg).unwrap(), orig_claude);

    // 2. Concurrent connect on the SAME client twice (5 rounds each for codex and claude)
    for round in 0..5 {
        fs::write(&codex_cfg, orig_codex).unwrap();
        fs::write(&claude_cfg, orig_claude).unwrap();

        let a = spawn_connect("codex");
        let b = spawn_connect("codex");
        let oa = a.wait_with_output().unwrap();
        let ob = b.wait_with_output().unwrap();
        assert!(
            oa.status.success() && ob.status.success(),
            "round {round} codex x2 failed: a={} b={}",
            String::from_utf8_lossy(&oa.stderr),
            String::from_utf8_lossy(&ob.stderr)
        );

        let c = spawn_connect("claude");
        let d = spawn_connect("claude");
        let oc = c.wait_with_output().unwrap();
        let od = d.wait_with_output().unwrap();
        assert!(
            oc.status.success() && od.status.success(),
            "round {round} claude x2 failed: c={} d={}",
            String::from_utf8_lossy(&oc.stderr),
            String::from_utf8_lossy(&od.stderr)
        );

        run_disconnect_all();
        assert_eq!(fs::read(&codex_cfg).unwrap(), orig_codex);
        assert_eq!(fs::read(&claude_cfg).unwrap(), orig_claude);
    }
}

#[test]
fn up_listen_flag_precedence_and_port_conflict_commands() {
    struct DownGuard(std::path::PathBuf);
    impl Drop for DownGuard {
        fn drop(&mut self) {
            let _ = Command::new(env!("CARGO_BIN_EXE_magpie-rust"))
                .arg("--home")
                .arg(&self.0)
                .arg("down")
                .output();
        }
    }

    let _port_lock = PORT_ALLOC_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let home = tempfile::tempdir().unwrap();

    // Hold 3 distinct ports simultaneously so they don't collide.
    let blocker = TcpListener::bind("127.0.0.1:0").unwrap();
    let busy_addr = blocker.local_addr().unwrap();
    let busy_str = busy_addr.to_string();

    let free_guard_a = TcpListener::bind("127.0.0.1:0").unwrap();
    let free_addr_a = free_guard_a.local_addr().unwrap().to_string();
    let free_guard_b = TcpListener::bind("127.0.0.1:0").unwrap();
    let free_addr_b = free_guard_b.local_addr().unwrap().to_string();
    drop(free_guard_a);
    drop(free_guard_b);

    let run_cmd = |extra_env: &[(&str, &str)], args: &[&str]| {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_magpie-rust"));
        for (k, _) in std::env::vars() {
            if k.starts_with("MAGPIE_RUST_") || k == "XDG_CONFIG_HOME" || k == "APPDATA" {
                cmd.env_remove(k);
            }
        }
        cmd.env("HOME", home.path())
            .env("USERPROFILE", home.path())
            .env("MAGPIE_RUST_HOME", home.path());
        for (k, v) in extra_env {
            cmd.env(k, v);
        }
        cmd.args(args).output().unwrap()
    };

    // Configure magpie-rust.env to point at the busy port.
    let init_out = run_cmd(
        &[],
        &[
            "init",
            "--upstream",
            "http://127.0.0.1:1",
            "--listen",
            &busy_str,
        ],
    );
    assert!(init_out.status.success());

    let expected_alt = format!(
        "127.0.0.1:{}",
        if busy_addr.port() < u16::MAX {
            busy_addr.port() + 1
        } else {
            8788
        }
    );

    // 1. Port occupied -> `up` stderr and `doctor` both suggest copy-pasteable `magpie-rust up --listen ...`.
    let up_conflict = run_cmd(&[], &["up"]);
    assert!(!up_conflict.status.success());
    let up_stderr = String::from_utf8_lossy(&up_conflict.stderr);
    assert!(
        up_stderr.contains(&format!("magpie-rust up --listen {expected_alt}")),
        "expected runnable `magpie-rust up --listen` hint in stderr, got:\n{up_stderr}"
    );

    let doc_out = run_cmd(&[], &["doctor"]);
    assert!(doc_out.status.success());
    let doc_stdout = String::from_utf8_lossy(&doc_out.stdout);
    assert!(
        doc_stdout.contains(&format!("magpie-rust up --listen {expected_alt}")),
        "expected runnable `magpie-rust up --listen` hint in doctor, got:\n{doc_stdout}"
    );

    // 2. `--listen` flag overrides BOTH `MAGPIE_RUST_LISTEN` env var and config file.
    let up_flag = run_cmd(
        &[("MAGPIE_RUST_LISTEN", &busy_str)],
        &["up", "--listen", &free_addr_a],
    );
    let _guard = DownGuard(home.path().to_path_buf());
    assert!(
        up_flag.status.success(),
        "`up --listen` failed: stdout={} stderr={}",
        String::from_utf8_lossy(&up_flag.stdout),
        String::from_utf8_lossy(&up_flag.stderr)
    );
    let up_flag_stdout = String::from_utf8_lossy(&up_flag.stdout);
    assert!(
        up_flag_stdout.contains(&format!("Running http://{free_addr_a}")),
        "{up_flag_stdout}"
    );
    // Verify `up --listen` again sees already running on that port.
    let up_again = run_cmd(
        &[("MAGPIE_RUST_LISTEN", &busy_str)],
        &["up", "--listen", &free_addr_a],
    );
    assert!(up_again.status.success());
    assert!(
        String::from_utf8_lossy(&up_again.stdout)
            .contains(&format!("Already running http://{free_addr_a}"))
    );
    assert!(run_cmd(&[], &["down"]).status.success());

    // 3. Without `--listen`, `MAGPIE_RUST_LISTEN` env var overrides config file (`busy_str`).
    let up_env = run_cmd(&[("MAGPIE_RUST_LISTEN", &free_addr_b)], &["up"]);
    assert!(
        up_env.status.success(),
        "`MAGPIE_RUST_LISTEN` override failed: stdout={} stderr={}",
        String::from_utf8_lossy(&up_env.stdout),
        String::from_utf8_lossy(&up_env.stderr)
    );
    assert!(
        String::from_utf8_lossy(&up_env.stdout).contains(&format!("Running http://{free_addr_b}"))
    );
    assert!(run_cmd(&[], &["down"]).status.success());
    drop(blocker);
}

#[test]
fn doctor_next_steps_priority_up_and_missing_api_key_env() {
    struct DownGuard(std::path::PathBuf, String);
    impl Drop for DownGuard {
        fn drop(&mut self) {
            let _ = Command::new(env!("CARGO_BIN_EXE_magpie-rust"))
                .env("MAGPIE_RUST_LISTEN", &self.1)
                .arg("--home")
                .arg(&self.0)
                .arg("down")
                .output();
        }
    }

    let _port_lock = PORT_ALLOC_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let home = tempfile::tempdir().unwrap();
    let mock_upstream = TcpListener::bind("127.0.0.1:0").unwrap();
    let upstream_url = format!("http://{}", mock_upstream.local_addr().unwrap());
    let listen_guard = TcpListener::bind("127.0.0.1:0").unwrap();
    let listen = listen_guard.local_addr().unwrap().to_string();
    drop(listen_guard);

    let run_cmd = |extra_env: &[(&str, &str)], remove_env: &[&str], args: &[&str]| {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_magpie-rust"));
        for (k, _) in std::env::vars() {
            if k.starts_with("MAGPIE_RUST_") || k == "XDG_CONFIG_HOME" || k == "APPDATA" {
                cmd.env_remove(k);
            }
        }
        for k in remove_env {
            cmd.env_remove(k);
        }
        cmd.env("HOME", home.path())
            .env("USERPROFILE", home.path())
            .env("MAGPIE_RUST_HOME", home.path())
            .env("MAGPIE_RUST_LISTEN", &listen);
        for (k, v) in extra_env {
            cmd.env(k, v);
        }
        let out = cmd.args(args).output().unwrap();
        assert!(
            out.status.success(),
            "{args:?}: stdout={} stderr={}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap()
    };

    // 1. Empty HOME: recommends `magpie-rust setup` first, then `provider add`, never `connect`.
    let empty_doc = run_cmd(&[], &["TEST_DOCTOR_API_KEY"], &["doctor"]);
    let setup_pos = empty_doc.find("magpie-rust setup").expect(&empty_doc);
    let add_pos = empty_doc
        .find("magpie-rust provider add")
        .expect(&empty_doc);
    assert!(setup_pos < add_pos, "{empty_doc}");
    assert!(
        !empty_doc.contains("magpie-rust connect"),
        "doctor should not suggest deprecated connect:\n{empty_doc}"
    );

    // 2. Add provider with --api-key-env TEST_DOCTOR_API_KEY and wire claude, while env var is unset & gateway stopped.
    run_cmd(
        &[],
        &["TEST_DOCTOR_API_KEY"],
        &[
            "provider",
            "add",
            "demo",
            "--protocol",
            "anthropic",
            "--base-url",
            &upstream_url,
            "--api-key-env",
            "TEST_DOCTOR_API_KEY",
            "--models",
            "claude-opus-5-5",
        ],
    );
    run_cmd(
        &[],
        &["TEST_DOCTOR_API_KEY"],
        &["claude", "demo/claude-opus-5-5"],
    );

    let missing_doc = run_cmd(&[], &["TEST_DOCTOR_API_KEY"], &["doctor"]);
    assert!(
        missing_doc.contains("! demo")
            && missing_doc.contains("missing env var TEST_DOCTOR_API_KEY"),
        "expected missing env var warning instead of green check:\n{missing_doc}"
    );
    assert!(
        !missing_doc.contains(&format!("✓ demo  {upstream_url}")),
        "upstream with missing api-key-env must not get a green check:\n{missing_doc}"
    );
    assert!(
        missing_doc.contains("export TEST_DOCTOR_API_KEY="),
        "expected export hint in Next steps:\n{missing_doc}"
    );
    assert!(
        missing_doc.contains("  magpie-rust up\n"),
        "expected `magpie-rust up` in Next steps when gateway is stopped:\n{missing_doc}"
    );
    assert!(
        !missing_doc.contains("magpie-rust connect"),
        "{missing_doc}"
    );

    let missing_json: serde_json::Value = serde_json::from_str(&run_cmd(
        &[],
        &["TEST_DOCTOR_API_KEY"],
        &["doctor", "--json"],
    ))
    .unwrap();
    assert_eq!(
        missing_json["upstreams"][0]["api_key_env"],
        "TEST_DOCTOR_API_KEY"
    );
    assert_eq!(missing_json["upstreams"][0]["api_key_env_set"], false);
    assert_eq!(
        missing_json["upstreams"][0]["missing_api_key_env"],
        "TEST_DOCTOR_API_KEY"
    );
    assert_eq!(
        missing_json["missing_api_key_envs"],
        serde_json::json!(["TEST_DOCTOR_API_KEY"])
    );

    // 3. With env var set but gateway still stopped: green check on upstream, Next steps still suggests `magpie-rust up`.
    let env_ok_doc = run_cmd(&[("TEST_DOCTOR_API_KEY", "sk-demo-123")], &[], &["doctor"]);
    assert!(
        env_ok_doc.contains(&format!("✓ demo  {upstream_url}/")),
        "{env_ok_doc}"
    );
    assert!(!env_ok_doc.contains("missing env var"), "{env_ok_doc}");
    assert!(
        env_ok_doc.contains("  magpie-rust up\n"),
        "expected `magpie-rust up` when wired client has stopped gateway:\n{env_ok_doc}"
    );

    // 4. Start gateway with env var set -> All checks passed!
    run_cmd(&[("TEST_DOCTOR_API_KEY", "sk-demo-123")], &[], &["up"]);
    let _guard = DownGuard(home.path().to_path_buf(), listen.clone());
    let healthy_doc = run_cmd(&[("TEST_DOCTOR_API_KEY", "sk-demo-123")], &[], &["doctor"]);
    assert!(
        healthy_doc.contains("All checks passed."),
        "expected All checks passed when provider, env, client, and gateway are healthy:\n{healthy_doc}"
    );
    run_cmd(&[("TEST_DOCTOR_API_KEY", "sk-demo-123")], &[], &["down"]);
    drop(mock_upstream);
}

#[test]
fn disconnect_all_distinguishes_restored_vs_skipped_clients() {
    let home = tempfile::tempdir().unwrap();
    let claude_path = home.path().join(".claude/settings.json");
    fs::create_dir_all(claude_path.parent().unwrap()).unwrap();
    let original_claude = "{\n  \"theme\": \"light\"\n}\n";
    fs::write(&claude_path, original_claude).unwrap();

    // Connect ONLY claude.
    run(&home, &["connect", "claude"], true);

    // Disconnect all -> claude restored, codex/opencode/gemini skipped.
    let out = run(&home, &["disconnect", "all"], true);
    assert!(
        out.contains("✓ claude    disconnected (original config restored)"),
        "{out}"
    );
    for skipped in ["codex", "opencode", "gemini"] {
        assert!(
            out.contains(&format!("· {skipped:<9} not connected (skipped)")),
            "expected {skipped} to be marked skipped:\n{out}"
        );
        assert!(
            !out.contains(&format!("✓ {skipped}")),
            "unconnected {skipped} must not be marked restored:\n{out}"
        );
    }

    // Data behavior unchanged: claude restored byte-for-byte, others untouched.
    assert_eq!(fs::read_to_string(&claude_path).unwrap(), original_claude);
    assert!(!home.path().join(".codex/config.toml").exists());
    assert!(!home.path().join(".config/opencode/opencode.json").exists());
    assert!(!home.path().join(".gemini/settings.json").exists());

    // Running disconnect all again reports all skipped in both human and JSON output.
    let out_again = run(&home, &["disconnect", "all"], true);
    assert!(
        !out_again.contains("original config restored"),
        "no client should report restored on second disconnect:\n{out_again}"
    );
    let json_again: serde_json::Value =
        serde_json::from_str(&run(&home, &["disconnect", "all", "--json"], true)).unwrap();
    for client in ["claude", "codex", "opencode", "gemini"] {
        assert_eq!(json_again["clients"][client], false);
        assert_eq!(json_again["restored"][client], false);
    }
}

#[cfg(unix)]
#[test]
fn install_script_selects_shell_rc_for_zsh_bash_fish_and_fallback() {
    let script_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/install.sh");
    let script = fs::read_to_string(&script_path).unwrap();
    let start = script.find("shell_rc() {").expect("shell_rc missing");
    let end = script[start..]
        .find("\n}\n")
        .map(|idx| start + idx + 3)
        .expect("shell_rc closing brace missing");
    let fn_def = &script[start..end];

    let cases = [
        ("Darwin", Some("/bin/zsh"), "~/.zprofile"),
        ("Darwin", Some("/bin/bash"), "~/.bash_profile"),
        ("Darwin", None, "~/.zprofile"),
        ("Linux", Some("/bin/zsh"), "~/.zshrc"),
        ("Linux", Some("/bin/bash"), "~/.bashrc"),
        ("Linux", Some("/bin/sh"), "~/.profile"),
        ("Linux", None, "~/.profile"),
        (
            "Darwin",
            Some("/opt/homebrew/bin/fish"),
            "~/.config/fish/config.fish",
        ),
        ("Linux", Some("/usr/bin/fish"), "~/.config/fish/config.fish"),
    ];
    for (os, shell, expected) in cases {
        let mut cmd = Command::new("sh");
        cmd.arg("-c")
            .arg(format!("{fn_def}\nshell_rc"))
            .env("MAGPIE_INSTALL_OS", os);
        match shell {
            Some(s) => {
                cmd.env("SHELL", s);
            }
            None => {
                cmd.env("SHELL", "");
            }
        }
        let out = cmd.output().unwrap();
        assert!(
            out.status.success(),
            "shell_rc failed for ({os}, {shell:?}): {}",
            String::from_utf8_lossy(&out.stderr)
        );
        let actual = String::from_utf8(out.stdout).unwrap();
        assert_eq!(
            actual.trim(),
            expected,
            "unexpected rc for ({os}, {shell:?})"
        );
    }
}

#[test]
fn up_listen_persists_runtime_address_for_status_doctor_and_warns_mismatched_clients() {
    struct DownGuard(std::path::PathBuf, std::path::PathBuf);
    impl Drop for DownGuard {
        fn drop(&mut self) {
            let _ = Command::new(env!("CARGO_BIN_EXE_magpie-rust"))
                .env("HOME", &self.0)
                .env("USERPROFILE", &self.0)
                .env("XDG_CONFIG_HOME", &self.1)
                .arg("down")
                .output();
        }
    }

    let _port_lock = PORT_ALLOC_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let home = tempfile::tempdir().unwrap();
    let cfg_dir = home.path().join("xdg-config");
    let data_dir = home.path().join("xdg-data");

    let free_guard = TcpListener::bind("127.0.0.1:0").unwrap();
    let custom_addr = free_guard.local_addr().unwrap().to_string();
    drop(free_guard);

    let run_cmd = |extra_env: &[(&str, &str)], args: &[&str]| {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_magpie-rust"));
        for (k, _) in std::env::vars() {
            if k.starts_with("MAGPIE_RUST_")
                || k == "XDG_CONFIG_HOME"
                || k == "XDG_DATA_HOME"
                || k == "APPDATA"
            {
                cmd.env_remove(k);
            }
        }
        cmd.env("HOME", home.path())
            .env("USERPROFILE", home.path())
            .env("XDG_CONFIG_HOME", &cfg_dir)
            .env("XDG_DATA_HOME", &data_dir)
            .env("MOCK_KEY", "sk-test-custom-listen");
        for (k, v) in extra_env {
            cmd.env(k, v);
        }
        cmd.args(args).output().unwrap()
    };

    // Add provider and bind Claude to the default 127.0.0.1:8787 address first.
    let add_out = run_cmd(
        &[],
        &[
            "provider",
            "add",
            "pa",
            "--protocol",
            "anthropic",
            "--base-url",
            "http://127.0.0.1:9",
            "--api-key-env",
            "MOCK_KEY",
        ],
    );
    assert!(
        add_out.status.success(),
        "provider add failed: {}",
        String::from_utf8_lossy(&add_out.stderr)
    );
    let claude_out = run_cmd(&[], &["claude", "pa/m1"]);
    assert!(
        claude_out.status.success(),
        "claude wire failed: {}",
        String::from_utf8_lossy(&claude_out.stderr)
    );

    // Start the managed gateway on a custom port via `up --listen` (no MAGPIE_RUST_LISTEN env).
    let up_out = run_cmd(&[], &["up", "--listen", &custom_addr]);
    let _guard = DownGuard(home.path().to_path_buf(), cfg_dir.clone());
    assert!(
        up_out.status.success(),
        "up --listen failed: stdout={} stderr={}",
        String::from_utf8_lossy(&up_out.stdout),
        String::from_utf8_lossy(&up_out.stderr)
    );
    let up_stdout = String::from_utf8_lossy(&up_out.stdout);
    assert!(
        up_stdout.contains(&format!("Running http://{custom_addr} PID ")),
        "{up_stdout}"
    );
    let pid: u64 = up_stdout
        .split("PID ")
        .nth(1)
        .unwrap()
        .trim()
        .parse()
        .unwrap();

    // 1. `status --json` and human `status` must detect the custom address, PID, and client port mismatch.
    let status_json_out = run_cmd(&[], &["status", "--json", "--offline"]);
    assert!(status_json_out.status.success());
    let status_json: serde_json::Value = serde_json::from_slice(&status_json_out.stdout).unwrap();
    assert_eq!(status_json["running"], true, "{status_json}");
    assert_eq!(status_json["listen"], custom_addr, "{status_json}");
    assert_eq!(status_json["pid"], pid, "{status_json}");
    assert_eq!(status_json["clients"]["claude"], false, "{status_json}");
    assert_eq!(
        status_json["client_port_mismatches"]["claude"], "127.0.0.1:8787",
        "{status_json}"
    );

    let status_human_out = run_cmd(&[], &["status", "--offline"]);
    assert!(status_human_out.status.success());
    let status_human = String::from_utf8_lossy(&status_human_out.stdout);
    assert!(status_human.contains("✓ Running"), "{status_human}");
    assert!(
        status_human.contains(&format!("http://{custom_addr}")),
        "{status_human}"
    );
    assert!(
        status_human.contains(&format!("PID {pid}")),
        "{status_human}"
    );
    assert!(
        status_human.contains("points to http://127.0.0.1:8787"),
        "{status_human}"
    );

    // 2. `doctor --offline --json` and human `doctor` must report running=true, actual address/PID,
    //    must NOT suggest `magpie-rust up`, and must warn about the mismatched client port.
    let doctor_json_out = run_cmd(&[], &["doctor", "--offline", "--json"]);
    assert!(doctor_json_out.status.success());
    let doctor_json: serde_json::Value = serde_json::from_slice(&doctor_json_out.stdout).unwrap();
    assert_eq!(doctor_json["gateway_running"], true, "{doctor_json}");
    assert_eq!(doctor_json["gateway_pid"], pid, "{doctor_json}");
    assert_eq!(doctor_json["listen"], custom_addr, "{doctor_json}");
    assert_eq!(doctor_json["port_available"], false, "{doctor_json}");
    assert_eq!(
        doctor_json["client_port_mismatches"]["claude"], "127.0.0.1:8787",
        "{doctor_json}"
    );
    let fixes: Vec<&str> = doctor_json["fixes"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(serde_json::Value::as_str)
        .collect();
    assert!(
        !fixes.contains(&"magpie-rust up"),
        "doctor should not suggest `magpie-rust up` when running on --listen: {fixes:?}"
    );
    assert!(
        fixes.iter().any(|f| {
            f.contains("claude") && f.contains("127.0.0.1:8787") && f.contains(&custom_addr)
        }),
        "expected client port mismatch hint in doctor fixes: {fixes:?}"
    );

    let doctor_human_out = run_cmd(&[], &["doctor", "--offline"]);
    assert!(doctor_human_out.status.success());
    let doctor_human = String::from_utf8_lossy(&doctor_human_out.stdout);
    assert!(
        doctor_human.contains(&format!("Gateway running on {custom_addr} (PID {pid})")),
        "{doctor_human}"
    );
    assert!(
        doctor_human.contains("points to http://127.0.0.1:8787"),
        "{doctor_human}"
    );

    // 3. Re-binding Claude to the active custom port clears the mismatch warning.
    let rebind_out = run_cmd(
        &[("MAGPIE_RUST_LISTEN", &custom_addr)],
        &["claude", "pa/m1"],
    );
    assert!(
        rebind_out.status.success(),
        "rebind failed: {}",
        String::from_utf8_lossy(&rebind_out.stderr)
    );
    let doctor_after_out = run_cmd(&[], &["doctor", "--offline", "--json"]);
    assert!(doctor_after_out.status.success());
    let doctor_after: serde_json::Value = serde_json::from_slice(&doctor_after_out.stdout).unwrap();
    assert_eq!(doctor_after["clients"]["claude"], true, "{doctor_after}");
    assert!(
        doctor_after.get("client_port_mismatches").is_none(),
        "{doctor_after}"
    );

    // 4. `down` stops the gateway and clears the runtime listen state.
    let down_out = run_cmd(&[], &["down"]);
    assert!(down_out.status.success());
    let status_stopped_out = run_cmd(&[], &["status", "--json", "--offline"]);
    assert!(status_stopped_out.status.success());
    let status_stopped: serde_json::Value =
        serde_json::from_slice(&status_stopped_out.stdout).unwrap();
    assert_eq!(status_stopped["running"], false, "{status_stopped}");
    assert_eq!(
        status_stopped["listen"], "127.0.0.1:8787",
        "{status_stopped}"
    );
}

#[test]
fn up_accepts_boolish_env_vars_and_surfaces_real_clap_startup_error() {
    struct DownGuard(std::path::PathBuf);
    impl Drop for DownGuard {
        fn drop(&mut self) {
            let _ = Command::new(env!("CARGO_BIN_EXE_magpie-rust"))
                .arg("--home")
                .arg(&self.0)
                .arg("down")
                .output();
        }
    }

    let _port_lock = PORT_ALLOC_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let home = tempfile::tempdir().unwrap();
    let free_guard = TcpListener::bind("127.0.0.1:0").unwrap();
    let listen_addr = free_guard.local_addr().unwrap().to_string();
    drop(free_guard);

    let run_cmd = |extra_env: &[(&str, &str)], args: &[&str]| {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_magpie-rust"));
        for (k, _) in std::env::vars() {
            if k.starts_with("MAGPIE_RUST_") || k == "XDG_CONFIG_HOME" || k == "APPDATA" {
                cmd.env_remove(k);
            }
        }
        cmd.env("HOME", home.path())
            .env("USERPROFILE", home.path())
            .env("MAGPIE_RUST_HOME", home.path())
            .env("MOCK_KEY", "sk-test-bool");
        for (k, v) in extra_env {
            cmd.env(k, v);
        }
        cmd.args(args).output().unwrap()
    };

    let add_out = run_cmd(
        &[],
        &[
            "provider",
            "add",
            "pa",
            "--protocol",
            "anthropic",
            "--base-url",
            "http://127.0.0.1:9",
            "--api-key-env",
            "MOCK_KEY",
        ],
    );
    assert!(add_out.status.success());

    // 1. Boolean env vars accept 1/0, yes/no, true/false.
    let _guard = DownGuard(home.path().to_path_buf());
    for (shared, failover, persist, privacy, share, req_local) in [
        ("1", "yes", "TRUE", "0", "no", "false"),
        ("0", "no", "false", "1", "0", "0"),
    ] {
        let up_out = run_cmd(
            &[
                ("MAGPIE_RUST_SHARED_IDEMPOTENCY", shared),
                ("MAGPIE_RUST_FAILOVER_ON_5XX", failover),
                ("MAGPIE_RUST_PERSIST_SESSIONS", persist),
                ("MAGPIE_RUST_PRIVACY", privacy),
                ("MAGPIE_RUST_SHARE", share),
                ("MAGPIE_RUST_REQUIRE_KEY_LOCAL", req_local),
            ],
            &["up", "--listen", &listen_addr],
        );
        assert!(
            up_out.status.success(),
            "expected boolish env vars ({shared},{failover},{persist},{privacy},{share},{req_local}) to succeed; stdout={} stderr={}",
            String::from_utf8_lossy(&up_out.stdout),
            String::from_utf8_lossy(&up_out.stderr)
        );
        assert!(run_cmd(&[], &["down"]).status.success());
    }

    // 2. Invalid env var value must surface the real clap error instead of `For more information, try '--help'.`.
    let bad_out = run_cmd(
        &[("MAGPIE_RUST_SHARED_IDEMPOTENCY", "maybe")],
        &["up", "--listen", &listen_addr],
    );
    assert!(!bad_out.status.success());
    let stderr = String::from_utf8_lossy(&bad_out.stderr);
    assert!(
        stderr.contains("invalid value 'maybe'") && stderr.contains("--shared-idempotency"),
        "expected real clap error in stderr, got:\n{stderr}"
    );
    assert!(
        !stderr.contains("For more information, try '--help'"),
        "should not surface only the trailing clap help hint:\n{stderr}"
    );
}
