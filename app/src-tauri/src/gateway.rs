//! Runs the bundled `magpie-rust` binary: `magpie-rust init` for setup and a child
//! `magpie-rust serve` process the app starts and stops.

use std::{
    io::{BufRead, BufReader},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{Arc, Mutex, mpsc},
    time::Duration,
};

use serde::Serialize;

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct GatewayState {
    pub running: bool,
    pub address: Option<String>,
    pub error: Option<String>,
}

#[derive(Default)]
pub struct Gateway {
    child: Mutex<Option<(Child, String)>>,
    last_error: Arc<Mutex<Option<String>>>,
}

/// Finds the `magpie-rust` executable: `$MAGPIE_RUST_BIN`, then next to this app's
/// executable (where Tauri puts the sidecar), then on `PATH`.
pub fn magpie_binary() -> PathBuf {
    if let Some(path) = std::env::var_os("MAGPIE_RUST_BIN").filter(|p| !p.is_empty()) {
        return path.into();
    }
    let name = if cfg!(windows) {
        "magpie-rust.exe"
    } else {
        "magpie-rust"
    };
    if let Some(dir) = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(Path::to_path_buf))
    {
        let sidecar = dir.join(name);
        if sidecar.is_file() {
            return sidecar;
        }
    }
    PathBuf::from(name)
}

#[cfg(windows)]
fn command(binary: &Path) -> Command {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let mut command = Command::new(binary);
    command.creation_flags(CREATE_NO_WINDOW);
    command
}

#[cfg(not(windows))]
fn command(binary: &Path) -> Command {
    Command::new(binary)
}

/// Runs `magpie-rust init`, overwriting earlier files. Returns the config path.
pub fn init(
    binary: &Path,
    config: &Path,
    upstream: &str,
    listen: &str,
    model: &str,
) -> Result<String, String> {
    let output = command(binary)
        .env("MAGPIE_RUST_CONFIG", config)
        .args([
            "init",
            "--force",
            "--upstream",
            upstream,
            "--listen",
            listen,
            "--model",
            model,
        ])
        .output()
        .map_err(|err| format!("cannot run {}: {err}", binary.display()))?;
    if output.status.success() {
        Ok(config.display().to_string())
    } else {
        Err(clean(&String::from_utf8_lossy(&output.stderr)))
    }
}

fn clean(stderr: &str) -> String {
    let text = stderr.trim();
    text.strip_prefix("magpie-rust: ")
        .unwrap_or(text)
        .to_owned()
}

fn probe_external_gateway(config: &Path) -> Option<String> {
    let setup = crate::config::load(config);
    if crate::config::validate_listen(&setup.listen).is_err() {
        return None;
    }
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_millis(350)))
        .proxy(None)
        .build()
        .into();
    let mut response = agent
        .get(format!("http://{}/api/status", setup.listen))
        .call()
        .ok()?;
    let text = response.body_mut().read_to_string().ok()?;
    let data: serde_json::Value = serde_json::from_str(&text).ok()?;
    data.get("upstreams")?.as_array()?;
    data.get("pid")?.as_u64()?;
    Some(setup.listen)
}

impl Gateway {
    pub fn state(&self) -> GatewayState {
        let mut child = self.child.lock().expect("gateway lock poisoned");
        if let Some((process, _)) = child.as_mut()
            && let Ok(Some(status)) = process.try_wait()
        {
            let mut error = self.last_error.lock().expect("error lock poisoned");
            if error.is_none() {
                *error = Some(format!("magpie-rust exited with {status}"));
            }
            *child = None;
        }
        GatewayState {
            running: child.is_some(),
            address: child.as_ref().map(|(_, address)| address.clone()),
            error: self.last_error.lock().expect("error lock poisoned").clone(),
        }
    }

    /// Returns gateway state, also recognizing an already-running loopback `magpie-rust`
    /// instance started via `magpie-rust up` / `magpie-rust setup`.
    pub fn state_with_config(&self, config: &Path) -> GatewayState {
        let local = self.state();
        if local.running {
            return local;
        }
        if let Some(address) = probe_external_gateway(config) {
            return GatewayState {
                running: true,
                address: Some(address),
                error: None,
            };
        }
        local
    }

    /// Starts `magpie-rust serve` with the config file and waits for its
    /// `listening` event (or its startup error) for up to 5 s.
    pub fn start(&self, binary: &Path, config: &Path) -> GatewayState {
        if self.state().running {
            return self.state();
        }
        if let Some(address) = probe_external_gateway(config) {
            *self.last_error.lock().expect("error lock poisoned") = None;
            return GatewayState {
                running: true,
                address: Some(address),
                error: None,
            };
        }
        *self.last_error.lock().expect("error lock poisoned") = None;
        let spawned = command(binary)
            .env("MAGPIE_RUST_CONFIG", config)
            .arg("serve")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn();
        let mut process = match spawned {
            Ok(process) => process,
            Err(err) => {
                *self.last_error.lock().expect("error lock poisoned") =
                    Some(format!("cannot run {}: {err}", binary.display()));
                return self.state();
            }
        };
        let stderr = process.stderr.take().expect("piped stderr");
        let (ready, wait) = mpsc::channel();
        let last_error = Arc::clone(&self.last_error);
        // Read stderr for the whole life of the process so it never blocks on a full pipe.
        std::thread::spawn(move || {
            let mut ready = Some(ready);
            for line in BufReader::new(stderr).lines().map_while(Result::ok) {
                if let Ok(event) = serde_json::from_str::<serde_json::Value>(&line) {
                    if event["event"] == "listening"
                        && let Some(sender) = ready.take()
                    {
                        let _ = sender
                            .send(Ok(event["address"].as_str().unwrap_or_default().to_owned()));
                    }
                } else if let Some(sender) = ready.take() {
                    let _ = sender.send(Err(clean(&line)));
                } else if line.starts_with("magpie-rust: ") {
                    *last_error.lock().expect("error lock poisoned") = Some(clean(&line));
                }
            }
        });
        match wait.recv_timeout(Duration::from_secs(5)) {
            Ok(Ok(address)) => {
                *self.child.lock().expect("gateway lock poisoned") = Some((process, address));
            }
            Ok(Err(message)) => {
                let _ = process.kill();
                let _ = process.wait();
                *self.last_error.lock().expect("error lock poisoned") = Some(message);
            }
            Err(_) => {
                let _ = process.kill();
                let _ = process.wait();
                *self.last_error.lock().expect("error lock poisoned") =
                    Some("magpie-rust did not report a listening address within 5 s".into());
            }
        }
        self.state()
    }

    pub fn stop(&self) -> GatewayState {
        if let Some((mut process, _)) = self.child.lock().expect("gateway lock poisoned").take() {
            let _ = process.kill();
            let _ = process.wait();
        }
        *self.last_error.lock().expect("error lock poisoned") = None;
        self.state()
    }

    /// Stops either the Desktop-managed child or a CLI-managed `magpie-rust up` gateway.
    pub fn stop_with_config(&self, binary: &Path, config: &Path) -> GatewayState {
        let had_child = self.child.lock().expect("gateway lock poisoned").is_some();
        let state = self.stop();
        if !had_child && config.with_extension("pid").is_file() {
            let _ = command(binary)
                .env("MAGPIE_RUST_CONFIG", config)
                .arg("down")
                .output();
            return self.state_with_config(config);
        }
        state
    }

    /// Fetches `/api/status` from the running gateway.
    pub fn status(&self) -> Result<Option<serde_json::Value>, String> {
        let Some(address) = self.state().address else {
            return Ok(None);
        };
        Self::fetch_status(&address)
    }

    /// Fetches `/api/status` from either the Desktop-managed or CLI-managed gateway.
    pub fn status_with_config(&self, config: &Path) -> Result<Option<serde_json::Value>, String> {
        let Some(address) = self.state_with_config(config).address else {
            return Ok(None);
        };
        Self::fetch_status(&address)
    }

    /// Fetches `/api/quota` (JSON or CSV) from the running gateway.
    pub fn quota_with_config(
        &self,
        config: &Path,
        window: &str,
        format: &str,
    ) -> Result<Option<String>, String> {
        let Some(address) = self.state_with_config(config).address else {
            return Ok(None);
        };
        let win = match window {
            "today" | "7d" | "30d" | "all" => window,
            _ => "all",
        };
        let fmt = if format.eq_ignore_ascii_case("csv") {
            "csv"
        } else {
            "json"
        };
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(3)))
            .proxy(None)
            .build()
            .into();
        let mut response = agent
            .get(format!(
                "http://{address}/api/quota?window={win}&format={fmt}&offline=true"
            ))
            .call()
            .map_err(|err| format!("quota request failed: {err}"))?;
        response
            .body_mut()
            .read_to_string()
            .map(Some)
            .map_err(|err| format!("bad quota response: {err}"))
    }

    fn fetch_status(address: &str) -> Result<Option<serde_json::Value>, String> {
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(2)))
            .proxy(None)
            .build()
            .into();
        let mut response = agent
            .get(format!("http://{address}/api/status"))
            .call()
            .map_err(|err| format!("status request failed: {err}"))?;
        let text = response
            .body_mut()
            .read_to_string()
            .map_err(|err| format!("bad status response: {err}"))?;
        serde_json::from_str(&text)
            .map(Some)
            .map_err(|err| format!("bad status response: {err}"))
    }
}

impl Drop for Gateway {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Only expose enumerated sidecar operations to the webview.
pub fn wiring(
    binary: &Path,
    config: &Path,
    home: Option<&Path>,
    action: &str,
    client: &str,
) -> Result<serde_json::Value, String> {
    let mut cmd = command(binary);
    cmd.env("MAGPIE_RUST_CONFIG", config);
    if let Some(home) = home {
        cmd.arg("--home").arg(home);
    }
    match action {
        "connect" | "disconnect"
            if matches!(client, "claude" | "codex" | "opencode" | "gemini" | "all") =>
        {
            cmd.args([action, client, "--json"]);
        }
        "doctor" => {
            cmd.args(["doctor", "--json"]);
        }
        "clients" => {
            cmd.args(["doctor", "--clients-only", "--json"]);
        }
        _ => return Err("invalid client action".into()),
    }
    let output = cmd.output().map_err(|e| e.to_string())?;
    if !output.status.success() {
        return Err(clean(&String::from_utf8_lossy(&output.stderr)));
    }
    serde_json::from_slice(&output.stdout).map_err(|e| e.to_string())
}

fn add_routes(cmd: &mut Command, routes: &std::collections::BTreeMap<String, String>) {
    for key in [
        "upstream",
        "anthropic-upstream",
        "openai-upstream",
        "fallback",
    ] {
        if let Some(v) = routes.get(key).filter(|s| !s.trim().is_empty()) {
            cmd.arg(format!("--{key}={}", v.trim()));
        }
    }
}

pub fn diagnose(
    binary: &Path,
    config: &Path,
    routes: &std::collections::BTreeMap<String, String>,
) -> Result<serde_json::Value, String> {
    let mut cmd = command(binary);
    cmd.env("MAGPIE_RUST_CONFIG", config)
        .arg("doctor")
        .arg("--preview")
        .arg("--json");
    add_routes(&mut cmd, routes);
    let output = cmd.output().map_err(|e| e.to_string())?;
    if !output.status.success() {
        return Err(clean(&String::from_utf8_lossy(&output.stderr)));
    }
    serde_json::from_slice(&output.stdout).map_err(|e| e.to_string())
}

pub fn configure(
    binary: &Path,
    config: &Path,
    routes: &std::collections::BTreeMap<String, String>,
) -> Result<(), String> {
    if !config.is_file() {
        let setup = crate::config::load(config);
        let upstream = routes
            .get("upstream")
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .unwrap_or(setup.upstream.as_str());
        if !upstream.is_empty() {
            init(binary, config, upstream, &setup.listen, &setup.model)?;
        }
    }
    let mut cmd = command(binary);
    cmd.env("MAGPIE_RUST_CONFIG", config).arg("configure");
    add_routes(&mut cmd, routes);
    let output = cmd.output().map_err(|e| e.to_string())?;
    if !output.status.success() {
        return Err(clean(&String::from_utf8_lossy(&output.stderr)));
    }
    Ok(())
}

/// Checks for stable updates via the bundled sidecar (uses 24 h cache when `!manual`).
pub fn check_update(
    binary: &Path,
    config: &Path,
    manual: bool,
) -> Result<serde_json::Value, String> {
    let mut cmd = command(binary);
    cmd.env("MAGPIE_RUST_CONFIG", config)
        .args(["update", "--json", "--surface", "desktop"]);
    if !manual {
        cmd.arg("--cached");
    }
    let output = cmd.output().map_err(|e| e.to_string())?;
    if !output.status.success() {
        return Err(clean(&String::from_utf8_lossy(&output.stderr)));
    }
    serde_json::from_slice(&output.stdout).map_err(|e| e.to_string())
}

/// Persists Desktop update preferences (skip, dismiss, clear-skip, auto on/off).
pub fn set_update_pref(
    binary: &Path,
    config: &Path,
    action: &str,
    version: Option<&str>,
    enabled: Option<bool>,
) -> Result<serde_json::Value, String> {
    let mut cmd = command(binary);
    cmd.env("MAGPIE_RUST_CONFIG", config)
        .args(["update", "--json", "--surface", "desktop"]);
    match action {
        "skip" => {
            let ver = version.ok_or_else(|| "missing version to skip".to_owned())?;
            cmd.args(["--skip", ver]);
        }
        "dismiss" => {
            let ver = version.ok_or_else(|| "missing version to dismiss".to_owned())?;
            cmd.args(["--dismiss", ver]);
        }
        "clear_skip" => {
            cmd.arg("--clear-skip");
        }
        "set_auto" => {
            let on = enabled.ok_or_else(|| "missing auto enabled flag".to_owned())?;
            cmd.args(["--auto", if on { "on" } else { "off" }]);
        }
        _ => return Err("invalid update preference action".into()),
    }
    let output = cmd.output().map_err(|e| e.to_string())?;
    if !output.status.success() {
        return Err(clean(&String::from_utf8_lossy(&output.stderr)));
    }
    serde_json::from_slice(&output.stdout).map_err(|e| e.to_string())
}

/// Validates and opens an official Magpie-Rust GitHub Release page in the OS browser.
pub fn open_release_url(url: &str) -> Result<(), String> {
    const PREFIX: &str = "https://github.com/wnzai/magpie-rust/releases";
    if !url.starts_with(PREFIX) || url.contains(char::is_whitespace) {
        return Err("refusing to open non-official release URL".into());
    }
    #[cfg(target_os = "macos")]
    let status = Command::new("open").arg(url).status();
    #[cfg(windows)]
    let status = command(Path::new("cmd"))
        .args(["/c", "start", "", url])
        .status();
    #[cfg(all(unix, not(target_os = "macos")))]
    let status = Command::new("xdg-open").arg(url).status();
    match status {
        Ok(s) if s.success() => Ok(()),
        Ok(s) => Err(format!("could not open browser (exit {s})")),
        Err(e) => Err(format!("could not open browser: {e}")),
    }
}
