//! Runs the bundled `kestrel` binary: `kestrel init` for setup and a child
//! `kestrel serve` process the app starts and stops.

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

/// Finds the `kestrel` executable: `$KESTREL_BIN`, then next to this app's
/// executable (where Tauri puts the sidecar), then on `PATH`.
pub fn kestrel_binary() -> PathBuf {
    if let Some(path) = std::env::var_os("KESTREL_BIN").filter(|p| !p.is_empty()) {
        return path.into();
    }
    let name = if cfg!(windows) {
        "kestrel.exe"
    } else {
        "kestrel"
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

/// Runs `kestrel init`, overwriting earlier files. Returns the config path.
pub fn init(
    binary: &Path,
    config: &Path,
    upstream: &str,
    listen: &str,
    model: &str,
) -> Result<String, String> {
    let output = command(binary)
        .env("KESTREL_CONFIG", config)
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
        .or_else(|| text.strip_prefix("kestrel: "))
        .unwrap_or(text)
        .to_owned()
}

impl Gateway {
    pub fn state(&self) -> GatewayState {
        let mut child = self.child.lock().expect("gateway lock poisoned");
        if let Some((process, _)) = child.as_mut()
            && let Ok(Some(status)) = process.try_wait()
        {
            let mut error = self.last_error.lock().expect("error lock poisoned");
            if error.is_none() {
                *error = Some(format!("kestrel exited with {status}"));
            }
            *child = None;
        }
        GatewayState {
            running: child.is_some(),
            address: child.as_ref().map(|(_, address)| address.clone()),
            error: self.last_error.lock().expect("error lock poisoned").clone(),
        }
    }

    /// Starts `kestrel serve` with the config file and waits for its
    /// `listening` event (or its startup error) for up to 5 s.
    pub fn start(&self, binary: &Path, config: &Path) -> GatewayState {
        if self.state().running {
            return self.state();
        }
        *self.last_error.lock().expect("error lock poisoned") = None;
        let spawned = command(binary)
            .env("KESTREL_CONFIG", config)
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
                } else if line.starts_with("magpie-rust: ") || line.starts_with("kestrel: ") {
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
                    Some("kestrel did not report a listening address within 5 s".into());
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

    /// Fetches `/kestrel/status` from the running gateway.
    pub fn status(&self) -> Result<Option<serde_json::Value>, String> {
        let Some(address) = self.state().address else {
            return Ok(None);
        };
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(2)))
            .proxy(None)
            .build()
            .into();
        let mut response = agent
            .get(format!("http://{address}/kestrel/status"))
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
    cmd.env("KESTREL_CONFIG", config);
    if let Some(home) = home {
        cmd.arg("--home").arg(home);
    }
    match action {
        "connect" | "disconnect" if matches!(client, "claude" | "codex" | "opencode" | "all") => {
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
    cmd.env("KESTREL_CONFIG", config)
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
    let mut cmd = command(binary);
    cmd.env("KESTREL_CONFIG", config).arg("configure");
    add_routes(&mut cmd, routes);
    let output = cmd.output().map_err(|e| e.to_string())?;
    if !output.status.success() {
        return Err(clean(&String::from_utf8_lossy(&output.stderr)));
    }
    Ok(())
}
