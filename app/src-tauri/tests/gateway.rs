//! Drives the real `magpie-rust` binary the way the app does: init, start,
//! status, stop. Set MAGPIE_RUST_BIN to the binary; the test is skipped (and says
//! so) when it is not built.

use std::{
    io::{Read, Write},
    net::TcpListener,
    path::PathBuf,
    thread,
};

use magpie_rust_desktop::{
    config,
    gateway::{self, Gateway},
};

fn binary() -> Option<PathBuf> {
    let path = std::env::var_os("MAGPIE_RUST_BIN")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let name = if cfg!(windows) {
                "magpie-rust.exe"
            } else {
                "magpie-rust"
            };
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../../target/release")
                .join(name)
        });
    path.is_file().then_some(path).or_else(|| {
        eprintln!(
            "skipping: build magpie-rust first (cargo build --release) or set MAGPIE_RUST_BIN"
        );
        None
    })
}

/// A one-endpoint mock upstream that answers every request with 200 JSON.
fn mock_upstream() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            thread::spawn(move || {
                let mut stream = stream;
                let mut buffer = [0; 65536];
                let _ = stream.read(&mut buffer);
                let body = r#"{"ok":true}"#;
                let _ = write!(
                    stream,
                    "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                    body.len()
                );
            });
        }
    });
    format!("http://{address}")
}

fn free_port() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.local_addr().unwrap().to_string()
}

#[test]
fn init_start_status_stop_round_trip() {
    let Some(binary) = binary() else { return };
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("magpie-rust.env");
    let upstream = mock_upstream();
    let listen = free_port();

    let written = gateway::init(&binary, &path, &upstream, &listen, "mock-model").unwrap();
    assert_eq!(written, path.display().to_string());
    let setup = config::load(&path);
    assert!(setup.configured);
    assert_eq!(setup.listen, listen);
    assert_eq!(setup.model, "mock-model");

    let settings = [("max_task_requests".to_owned(), 5)].into_iter().collect();
    config::save_settings(&path, &settings).unwrap();

    let gateway = Gateway::default();
    let state = gateway.start(&binary, &path);
    assert!(state.running, "{state:?}");
    assert_eq!(state.address.as_deref(), Some(listen.as_str()));

    let agent: ureq::Agent = ureq::Agent::config_builder()
        .proxy(None)
        .http_status_as_error(false)
        .build()
        .into();
    let response = agent
        .post(format!("http://{listen}/v1/chat/completions"))
        .header("x-magpie-task-id", "desktop-test")
        .header("authorization", "Bearer sk-desktop-secret")
        .send("{}")
        .unwrap();
    assert_eq!(response.status(), 200);

    let status = gateway.status().unwrap().unwrap();
    assert_eq!(status["config"]["max_task_requests"], 5);
    assert_eq!(status["tasks"][0]["id"], "desktop-test");
    assert_eq!(status["tasks"][0]["requests"]["remaining"], 4);
    assert_eq!(status["recent_requests"][0]["status"], 200);
    assert!(!status.to_string().contains("sk-desktop-secret"));

    let stopped = gateway.stop();
    assert!(!stopped.running);
    assert!(gateway.status().unwrap().is_none());
}

#[test]
fn start_reports_port_in_use_and_bad_upstream() {
    let Some(binary) = binary() else { return };
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("magpie-rust.env");
    let busy = TcpListener::bind("127.0.0.1:0").unwrap();
    let listen = busy.local_addr().unwrap().to_string();
    gateway::init(&binary, &path, "http://127.0.0.1:9", &listen, "m").unwrap();

    let gateway = Gateway::default();
    let state = gateway.start(&binary, &path);
    assert!(!state.running);
    assert!(
        state.error.as_deref().unwrap().contains("already in use"),
        "{state:?}"
    );

    let error = gateway::init(&binary, &path, "http://127.0.0.1:9/v1", &listen, "m").unwrap_err();
    assert!(error.contains("drop the trailing /v1"), "{error}");
}

#[test]
fn client_overrides_round_trip_with_isolated_home() {
    let Some(binary) = binary() else { return };
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path();
    let path = home.join(".config/magpie-rust/magpie-rust.env");
    let codex = home.join(".codex/config.toml");
    std::fs::create_dir_all(codex.parent().unwrap()).unwrap();
    let original = "# keep this\nmodel = \"original\"\nmodel_reasoning_effort = \"high\"\n";
    std::fs::write(&codex, original).unwrap();
    gateway::init(&binary, &path, "http://127.0.0.1:9", "127.0.0.1:8811", "m").unwrap();
    for action in ["connect", "connect", "disconnect", "disconnect"] {
        gateway::wiring(&binary, &path, Some(home), action, "all").unwrap();
        let status = gateway::wiring(&binary, &path, Some(home), "clients", "all").unwrap();
        for client in ["claude", "codex", "opencode", "gemini"] {
            assert_eq!(status["clients"][client], action == "connect");
        }
        if action == "connect" {
            let text = std::fs::read_to_string(&codex).unwrap();
            assert!(text.contains("8811/v1") && text.contains("model_reasoning_effort"));
        }
    }
    assert_eq!(std::fs::read_to_string(codex).unwrap(), original);
    assert!(!home.join(".claude/settings.json").exists());
    assert!(!home.join(".config/opencode/opencode.json").exists());
    assert!(!home.join(".gemini/settings.json").exists());
    assert!(!home.join(".gemini/.env").exists());

    // Individual Gemini CLI wiring must also be accepted by Desktop's sidecar bridge.
    gateway::wiring(&binary, &path, Some(home), "connect", "gemini").unwrap();
    let gem_on = gateway::wiring(&binary, &path, Some(home), "clients", "all").unwrap();
    assert_eq!(gem_on["clients"]["gemini"], true);
    gateway::wiring(&binary, &path, Some(home), "disconnect", "gemini").unwrap();
    let gem_off = gateway::wiring(&binary, &path, Some(home), "clients", "all").unwrap();
    assert_eq!(gem_off["clients"]["gemini"], false);
    assert!(!home.join(".gemini/settings.json").exists());
    assert!(!home.join(".gemini/.env").exists());
}

#[test]
fn saving_can_clear_route_overrides() {
    let Some(binary) = binary() else { return };
    let dir = tempfile::tempdir().unwrap();
    let config = dir.path().join("magpie-rust.env");
    let listen = free_port();
    gateway::init(&binary, &config, "http://127.0.0.1:9", &listen, "m").unwrap();
    let mut routes = std::collections::BTreeMap::from([
        ("upstream".into(), mock_upstream()),
        ("fallback".into(), "http://127.0.0.1:9".into()),
    ]);
    gateway::configure(&binary, &config, &routes).unwrap();
    assert!(config::load(&config).routes["fallback"].contains(":9"));
    routes.remove("fallback");
    gateway::configure(&binary, &config, &routes).unwrap();
    assert_eq!(config::load(&config).routes["fallback"], "");
    assert_eq!(config::load(&config).listen, listen);
}

#[test]
fn desktop_recognizes_cli_setup_magpie_json_and_running_managed_gateway() {
    let Some(binary) = binary() else { return };
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path();
    let cfg_dir = home.join(".config/magpie-rust");
    let config = cfg_dir.join("magpie-rust.env");
    let upstream = mock_upstream();
    let listen = free_port();

    // Run `magpie-rust setup --yes` (writes magpie.json + MAGPIE_RUST_LISTEN, starts `up`)
    let setup_out = std::process::Command::new(&binary)
        .arg("--home")
        .arg(home)
        .args([
            "setup",
            "--yes",
            "--provider",
            "localmock",
            "--protocol",
            "openai",
            "--base-url",
            &upstream,
            "--model",
            "gpt-5.5",
            "--agent",
            "none",
            "--listen",
            &listen,
            "--skip-test",
        ])
        .output()
        .unwrap();
    assert!(
        setup_out.status.success(),
        "{}",
        String::from_utf8_lossy(&setup_out.stderr)
    );

    // Desktop must see configured == true from magpie.json fallback.
    let loaded = config::load(&config);
    assert!(loaded.configured, "{loaded:?}");
    assert_eq!(loaded.upstream, upstream);
    assert_eq!(loaded.listen, listen);

    // Desktop must recognize the already-running CLI-managed gateway and read /api/status.
    let gw = Gateway::default();
    let st = gw.state_with_config(&config);
    assert!(st.running, "{st:?}");
    assert_eq!(st.address.as_deref(), Some(listen.as_str()));
    let status = gw.status_with_config(&config).unwrap().unwrap();
    assert_eq!(status["config"]["listen"], listen);

    // Stopping from Desktop cleanly stops the CLI-managed gateway via `magpie-rust down`.
    let stopped = gw.stop_with_config(&binary, &config);
    assert!(!stopped.running, "{stopped:?}");
}

#[test]
fn desktop_update_prefs_and_url_guard() {
    let Some(binary) = binary() else { return };
    let dir = tempfile::tempdir().unwrap();
    let config = dir.path().join("magpie-rust.env");

    let skipped = gateway::set_update_pref(&binary, &config, "skip", Some("0.9.3"), None).unwrap();
    assert_eq!(skipped["skipped_version"], "0.9.3");

    let off = gateway::set_update_pref(&binary, &config, "set_auto", None, Some(false)).unwrap();
    assert_eq!(off["auto_check"], false);

    let cleared = gateway::set_update_pref(&binary, &config, "clear_skip", None, None).unwrap();
    assert!(cleared["skipped_version"].is_null());

    // Refuse untrusted non-official release URLs.
    assert!(gateway::open_release_url("https://evil.example/download").is_err());
    assert!(gateway::open_release_url("file:///etc/passwd").is_err());
}
