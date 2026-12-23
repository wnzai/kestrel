use std::{fs, net::TcpListener, process::Command, sync::mpsc, time::Duration};

fn invoke(home: &tempfile::TempDir, args: &[&str], capture: bool, ok: bool) -> String {
    // Exercise std::process::Command::output itself. Its pipe reads must reach
    // EOF while serve is still running, not just when the launcher exits.
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_kestrel"));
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
        assert!(run(&home, &["connect", "codex"], true).contains("codex --profile kestrel"))
    }
    let installed = fs::read_to_string(&path).unwrap();
    assert!(installed.starts_with(original));
    assert!(installed.contains("[profiles.kestrel]"));
    fs::write(&path, format!("{installed}# edit")).unwrap();
    run(&home, &["disconnect", "codex"], false);
    fs::write(&path, installed).unwrap();
    run(&home, &["disconnect", "codex"], true);
    assert_eq!(fs::read_to_string(&path).unwrap(), original);
    let conflict = format!("{original}\n[profiles.kestrel]\nmodel='other'");
    fs::write(&path, &conflict).unwrap();
    run(&home, &["connect", "codex"], false);
    assert_eq!(fs::read_to_string(path).unwrap(), conflict);
}
#[test]
fn managed_lifecycle() {
    let home = tempfile::tempdir().unwrap();
    let addr = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .to_string();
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
fn doctor_disconnect_connect_and_status_human_vs_json_and_legacy_backup_restore() {
    use sha2::{Digest, Sha256};

    let home = tempfile::tempdir().unwrap();

    // 1. Default doctor output is human-readable checklist with magpie-rust commands (no kestrel).
    let doctor_human = run(&home, &["doctor"], true);
    assert!(
        doctor_human.contains("Magpie-Rust Doctor"),
        "{doctor_human}"
    );
    assert!(doctor_human.contains("✗ claude"), "{doctor_human}");
    assert!(
        doctor_human.contains("magpie-rust connect codex"),
        "{doctor_human}"
    );
    assert!(
        !doctor_human.contains("kestrel connect"),
        "doctor should not print legacy kestrel fixes: {doctor_human}"
    );
    assert!(
        !doctor_human.trim_start().starts_with('{'),
        "default doctor should not be raw JSON: {doctor_human}"
    );

    // --json preserves machine JSON format with magpie-rust fixes.
    let doctor_json: serde_json::Value =
        serde_json::from_str(&run(&home, &["doctor", "--json"], true)).unwrap();
    assert_eq!(doctor_json["clients"]["claude"], false);
    assert!(
        doctor_json["fixes"]
            .as_array()
            .unwrap()
            .iter()
            .all(|f| !f.as_str().unwrap_or_default().contains("kestrel"))
    );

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

    // 5. Legacy .kestrel.bak + .kestrel.json (managed: "kestrel") is recognized by doctor
    //    and restored byte-for-byte by disconnect!
    let digest = |b: &[u8]| format!("{:x}", Sha256::digest(b));
    let installed_legacy = "{\n  \"env\": {\n    \"ANTHROPIC_BASE_URL\": \"http://127.0.0.1:8787\"\n  },\n  \"theme\": \"dark\"\n}";
    fs::write(&claude_path, installed_legacy).unwrap();
    let legacy_bak = home.path().join(".claude/settings.json.kestrel.bak");
    let legacy_meta = home.path().join(".claude/settings.json.kestrel.json");
    fs::write(&legacy_bak, original_claude).unwrap();
    fs::write(
        &legacy_meta,
        serde_json::json!({
            "managed": "kestrel",
            "listen": "127.0.0.1:8787",
            "existed": true,
            "original": digest(original_claude.as_bytes()),
            "installed": digest(installed_legacy.as_bytes()),
        })
        .to_string(),
    )
    .unwrap();

    let legacy_doc: serde_json::Value =
        serde_json::from_str(&run(&home, &["doctor", "--json"], true)).unwrap();
    assert_eq!(
        legacy_doc["clients"]["claude"], true,
        "legacy .kestrel.bak should be recognized as connected"
    );

    // Tampered legacy file must fail safely.
    fs::write(&claude_path, "{}").unwrap();
    run(&home, &["disconnect", "claude"], false);
    assert_eq!(fs::read_to_string(&claude_path).unwrap(), "{}");

    // Intact legacy file restores byte-for-byte and removes .kestrel.bak/.kestrel.json.
    fs::write(&claude_path, installed_legacy).unwrap();
    run(&home, &["disconnect", "claude"], true);
    assert_eq!(fs::read_to_string(&claude_path).unwrap(), original_claude);
    assert!(!legacy_bak.exists());
    assert!(!legacy_meta.exists());
}

#[test]
fn env_var_aliases_magpie_rust_home_and_legacy_kestrel_home() {
    let new_home = tempfile::tempdir().unwrap();
    let legacy_home = tempfile::tempdir().unwrap();

    let exec = |envs: &[(&str, &str)], args: &[&str]| {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_magpie-rust"));
        for (k, _) in std::env::vars() {
            if k.starts_with("KESTREL_") || k.starts_with("MAGPIE_RUST_") {
                cmd.env_remove(k);
            }
        }
        for (k, v) in envs {
            cmd.env(k, v);
        }
        let out = cmd.args(args).output().unwrap();
        assert!(
            out.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap()
    };

    // Legacy KESTREL_HOME isolates config under legacy_home.
    exec(
        &[("KESTREL_HOME", legacy_home.path().to_str().unwrap())],
        &["init", "--upstream", "http://127.0.0.1:8080"],
    );
    assert!(
        legacy_home
            .path()
            .join(".config/magpie-rust/magpie-rust.env")
            .is_file()
    );

    // New MAGPIE_RUST_HOME isolates config under new_home and wins over KESTREL_HOME.
    exec(
        &[
            ("MAGPIE_RUST_HOME", new_home.path().to_str().unwrap()),
            ("KESTREL_HOME", legacy_home.path().to_str().unwrap()),
        ],
        &["init", "--upstream", "http://127.0.0.1:8081"],
    );
    let new_cfg =
        fs::read_to_string(new_home.path().join(".config/magpie-rust/magpie-rust.env")).unwrap();
    assert!(new_cfg.contains("127.0.0.1:8081"), "{new_cfg}");
    let legacy_cfg = fs::read_to_string(
        legacy_home
            .path()
            .join(".config/magpie-rust/magpie-rust.env"),
    )
    .unwrap();
    assert!(legacy_cfg.contains("127.0.0.1:8080"), "{legacy_cfg}");
}

#[test]
fn config_path_uses_magpie_rust_on_fresh_home_and_reads_legacy_kestrel_dir() {
    let run_with_home = |home: &std::path::Path, args: &[&str]| {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_magpie-rust"));
        for (k, _) in std::env::vars() {
            if k.starts_with("KESTREL_")
                || k.starts_with("MAGPIE_RUST_")
                || k == "XDG_CONFIG_HOME"
                || k == "APPDATA"
            {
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

    // 1. Help text documents the new default path and notes the legacy path.
    let help = run_with_home(tempfile::tempdir().unwrap().path(), &["--help"]);
    assert!(
        help.contains("~/.config/magpie-rust/magpie-rust.env"),
        "help should advertise new default path: {help}"
    );
    assert!(
        help.contains("legacy ~/.config/kestrel/kestrel.env"),
        "help should note legacy path: {help}"
    );

    // 2. Fresh HOME uses ~/.config/magpie-rust/magpie-rust.env (and never creates .config/kestrel).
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
    assert!(!fresh_home.path().join(".config/kestrel").exists());
    let fresh_status: serde_json::Value =
        serde_json::from_str(&run_with_home(fresh_home.path(), &["status", "--json"])).unwrap();
    assert_eq!(fresh_status["listen"], "127.0.0.1:8791");

    // 3. Existing legacy ~/.config/kestrel/ directory continues to be read automatically.
    let legacy_home = tempfile::tempdir().unwrap();
    let legacy_dir = legacy_home.path().join(".config/kestrel");
    fs::create_dir_all(&legacy_dir).unwrap();
    fs::write(
        legacy_dir.join("kestrel.env"),
        "KESTREL_UPSTREAM=http://127.0.0.1:8080\nKESTREL_LISTEN=127.0.0.1:8792\n",
    )
    .unwrap();
    let legacy_status: serde_json::Value =
        serde_json::from_str(&run_with_home(legacy_home.path(), &["status", "--json"])).unwrap();
    assert_eq!(legacy_status["listen"], "127.0.0.1:8792");
    assert!(
        !legacy_home.path().join(".config/magpie-rust").exists(),
        "reading legacy config must not create new config directory"
    );

    // Also verify --home respects an existing legacy .config/kestrel/ directory.
    let legacy_via_flag: serde_json::Value =
        serde_json::from_str(&run(&legacy_home, &["status", "--json"], true)).unwrap();
    assert_eq!(legacy_via_flag["listen"], "127.0.0.1:8792");
}

#[test]
fn corrupt_magpie_json_reports_parse_error_across_all_commands_without_overwriting() {
    let home = tempfile::tempdir().unwrap();
    let run_raw = |args: &[&str]| {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_magpie-rust"));
        for (k, _) in std::env::vars() {
            if k.starts_with("KESTREL_")
                || k.starts_with("MAGPIE_RUST_")
                || k == "XDG_CONFIG_HOME"
                || k == "APPDATA"
            {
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
