//! The child watches its own lease. Never signal an OS process by a saved PID.
use crate::{Command, clients, setup};
use serde_json::{Value, json};
use std::{
    env, fs,
    io::{self, Read, Seek, SeekFrom},
    net::SocketAddr,
    path::PathBuf,
    process::{Command as Process, Stdio},
    time::Duration,
};

fn extract_startup_error(text: &str) -> Option<String> {
    let lines: Vec<&str> = text
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('{'))
        .filter(|line| !line.eq_ignore_ascii_case("For more information, try '--help'."))
        .collect();
    if lines.is_empty() {
        return None;
    }
    if let Some(pos) = lines.iter().rposition(|line| line.starts_with("error:")) {
        let mut parts = vec![lines[pos]];
        for next in &lines[pos + 1..] {
            if next.starts_with("Usage:") {
                break;
            }
            parts.push(next);
            if parts.len() >= 3 {
                break;
            }
        }
        return Some(parts.join(" "));
    }
    lines.last().map(|line| {
        line.strip_prefix("magpie-rust: ")
            .unwrap_or(line)
            .to_owned()
    })
}

fn read_startup_error(log_path: &std::path::Path, start_offset: u64) -> Option<String> {
    let mut file = fs::File::open(log_path).ok()?;
    file.seek(SeekFrom::Start(start_offset)).ok()?;
    let mut buf = Vec::new();
    file.take(16 * 1024).read_to_end(&mut buf).ok()?;
    let text = String::from_utf8_lossy(&buf);
    extract_startup_error(&text)
}

const LEASE: &str = "MAGPIE_RUST_BACKGROUND_LEASE";
fn open_lock(path: &std::path::Path) -> io::Result<fs::File> {
    fs::File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(path)
}

pub fn running_lock() -> io::Result<Option<fs::File>> {
    let Some(path) = env::var_os(LEASE) else {
        return Ok(None);
    };
    let file = open_lock(&PathBuf::from(path).with_extension("running"))?;
    fs2::FileExt::try_lock_exclusive(&file)?;
    Ok(Some(file))
}

fn listen_path(pid_path: &std::path::Path) -> PathBuf {
    pid_path.with_extension("listen")
}

fn is_running_lock_held(pid_path: &std::path::Path) -> bool {
    let running_path = pid_path.with_extension("running");
    let Ok(file) = fs::File::options().write(true).open(&running_path) else {
        return false;
    };
    fs2::FileExt::try_lock_exclusive(&file).is_err()
}

/// Returns the listen address of the currently running managed gateway for this
/// config home, if its `.pid` lease exists and its `.running` lock is held.
pub fn active_managed_listen() -> Option<SocketAddr> {
    let pid_path = setup::config_path()?.with_extension("pid");
    if !pid_path.exists() || !is_running_lock_held(&pid_path) {
        return None;
    }
    fs::read_to_string(listen_path(&pid_path))
        .ok()?
        .trim()
        .parse()
        .ok()
}

/// Returns the PID of the gateway managed by this home if it is currently
/// serving `addr` (verified via PID file + `/api/status` PID match, or
/// `/healthz` + active `.running` lease lock when local status requires a key).
pub async fn managed_gateway_pid(addr: SocketAddr, share_enabled: bool) -> Option<u32> {
    let pid_path = setup::config_path()?.with_extension("pid");
    let managed_pid: u32 = fs::read_to_string(&pid_path).ok()?.trim().parse().ok()?;
    let probe_addr = if addr.ip().is_unspecified() {
        SocketAddr::from(([127, 0, 0, 1], addr.port()))
    } else {
        addr
    };
    if !probe_addr.ip().is_loopback() && !share_enabled {
        return None;
    }
    let http = reqwest::Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_millis(500))
        .build()
        .ok()?;
    let status_resp = http
        .get(format!("http://{probe_addr}/api/status"))
        .send()
        .await
        .ok()?;
    if status_resp.status().is_success() {
        let data: Value = serde_json::from_slice(&status_resp.bytes().await.ok()?).ok()?;
        data["upstreams"].as_array()?;
        return (data["pid"].as_u64() == Some(u64::from(managed_pid))).then_some(managed_pid);
    }
    if status_resp.status() == reqwest::StatusCode::UNAUTHORIZED {
        let health_resp = http
            .get(format!("http://{probe_addr}/healthz"))
            .send()
            .await
            .ok()?;
        let health_ok = health_resp.status().is_success()
            && health_resp
                .text()
                .await
                .is_ok_and(|body| body.trim() == "ok");
        if health_ok && is_running_lock_held(&pid_path) {
            return Some(managed_pid);
        }
    }
    None
}

pub async fn shutdown() {
    let Some(path) = env::var_os(LEASE) else {
        return std::future::pending().await;
    };
    let pid = std::process::id().to_string();
    loop {
        tokio::time::sleep(Duration::from_millis(250)).await;
        if fs::read_to_string(&path).as_deref().ok() != Some(&pid) {
            return;
        }
    }
}

// Redirecting the child's standard streams does not exclude other inheritable
// handles from CreateProcess. A spare writer keeps Command::output waiting
// for EOF until the gateway exits. This short-lived CLI never needs to pass
// its original pipes to a child, and console handles need no modification.
#[cfg(windows)]
fn isolate_pipes() -> io::Result<()> {
    use windows_sys::Win32::{
        Foundation::{HANDLE_FLAG_INHERIT, INVALID_HANDLE_VALUE, SetHandleInformation},
        Storage::FileSystem::{FILE_TYPE_PIPE, GetFileType},
        System::Console::{GetStdHandle, STD_ERROR_HANDLE, STD_INPUT_HANDLE, STD_OUTPUT_HANDLE},
    };
    for stream in [STD_INPUT_HANDLE, STD_OUTPUT_HANDLE, STD_ERROR_HANDLE] {
        // SAFETY: the CLI owns its standard handles throughout spawn. We only
        // clear the inheritance bit, without closing or replacing the handles.
        unsafe {
            let handle = GetStdHandle(stream);
            if !handle.is_null()
                && handle != INVALID_HANDLE_VALUE
                && GetFileType(handle) == FILE_TYPE_PIPE
                && SetHandleInformation(handle, HANDLE_FLAG_INHERIT, 0) == 0
            {
                return Err(io::Error::last_os_error());
            }
        }
    }
    Ok(())
}

pub fn run(cmd: Command, home: Option<PathBuf>) -> Result<(), Box<dyn std::error::Error>> {
    let reg_for_share = if matches!(cmd, Command::Status { .. } | Command::Up { .. }) {
        Some(crate::registry::load()?)
    } else {
        None
    };
    let share_enabled = reg_for_share.as_ref().is_some_and(|r| r.share.enabled);
    let path = setup::config_path()
        .ok_or("missing config path")?
        .with_extension("pid");
    fs::create_dir_all(path.parent().unwrap())?;
    let lock = open_lock(&path.with_extension("lock"))?;
    fs2::FileExt::try_lock_exclusive(&lock)?;
    let pid = fs::read_to_string(&path)
        .ok()
        .and_then(|p| p.parse::<u32>().ok());
    if matches!(cmd, Command::Down) {
        let Some(id) = pid else {
            println!("No managed gateway");
            return Ok(());
        };
        let file = open_lock(&path.with_extension("running"))?;
        fs::remove_file(&path)?;
        let _ = fs::remove_file(listen_path(&path));
        for _ in 0..50 {
            if fs2::FileExt::try_lock_exclusive(&file).is_ok() {
                println!("Released gateway PID {id}");
                return Ok(());
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        return Err(
            "shutdown requested, still draining. Wait a moment and check `magpie-rust status`."
                .into(),
        );
    }
    let listen_override = match &cmd {
        Command::Up { listen } => *listen,
        _ => None,
    };
    let managed_listen = active_managed_listen();
    let addr: SocketAddr = if let Some(listen) = listen_override {
        listen
    } else if let Some(active) = managed_listen {
        active
    } else {
        env::var("MAGPIE_RUST_LISTEN")
            .ok()
            .or_else(|| {
                reg_for_share
                    .as_ref()
                    .filter(|r| r.share.enabled)
                    .and_then(|r| r.share.listen.clone())
            })
            .unwrap_or_else(|| "127.0.0.1:8787".into())
            .parse()?
    };
    let probe_addr = if addr.ip().is_unspecified() {
        SocketAddr::from(([127, 0, 0, 1], addr.port()))
    } else {
        addr
    };
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let _guard = rt.enter();
    let http = reqwest::Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_millis(500))
        .build()?;
    let inspect = || {
        rt.block_on(async {
            if !probe_addr.ip().is_loopback() && !share_enabled {
                return None;
            }
            let response = http
                .get(format!("http://{probe_addr}/api/status"))
                .send()
                .await
                .ok()?
                .error_for_status()
                .ok()?;
            let data: Value = serde_json::from_slice(&response.bytes().await.ok()?).ok()?;
            data["pid"].as_u64()?;
            data["upstreams"].as_array()?;
            Some(data)
        })
    };
    let status = inspect();
    match cmd {
        Command::Status { json, .. } => {
            let running = status.is_some();
            let mut data = status.unwrap_or_else(
                || json!({"pid":null,"upstreams":[],"failover_count":0,"recent_requests":[],"cooldowns":[]}),
            );
            if !running && let Some(reg) = &reg_for_share {
                data["providers"] = json!(crate::status::status_providers(reg));
            }
            data["running"] = json!(running);
            data["listen"] = json!(addr);
            let mut client_report = clients::report(home, None, true, false)?;
            data["clients"] = client_report["clients"].take();
            if let Some(mismatches) = client_report
                .get("client_port_mismatches")
                .filter(|v| v.as_object().is_some_and(|m| !m.is_empty()))
            {
                data["client_port_mismatches"] = mismatches.clone();
            }
            if json {
                println!("{data}")
            } else {
                if running {
                    println!(
                        "✓ Running  http://{}  (PID {})",
                        addr,
                        data["pid"].as_u64().unwrap_or(0)
                    );
                } else {
                    println!("✗ Stopped  http://{}", addr);
                }
                println!("\nUpstreams:");
                match data["upstreams"].as_array() {
                    Some(list) if !list.is_empty() => {
                        for u in list {
                            let url = u["url"].as_str().unwrap_or("(unknown)");
                            if u["reachable"] == true {
                                let ms = u["connect_ms"]
                                    .as_f64()
                                    .map(|v| format!(" ({v:.1} ms)"))
                                    .unwrap_or_default();
                                println!("  ✓ {url}{ms}");
                            } else if u["reachable"] == false {
                                let err = u["error"].as_str().unwrap_or("unreachable");
                                println!("  ✗ {url} ({err})");
                            } else {
                                println!("  · {url} (checking)");
                            }
                        }
                    }
                    _ => println!("  (none)"),
                }
                if let Some(providers) = data["providers"].as_array()
                    && !providers.is_empty()
                {
                    println!("\nProviders:");
                    for provider in providers {
                        println!(
                            "  {} · {} · {}",
                            provider["name"].as_str().unwrap_or("—"),
                            provider["protocol"].as_str().unwrap_or("—"),
                            provider["base_url"].as_str().unwrap_or("—")
                        );
                    }
                }
                if let Some(alerts) = data["alerts"].as_array()
                    && !alerts.is_empty()
                {
                    println!("\nAlerts:");
                    for alert in alerts {
                        if let Some(msg) = alert["message"].as_str() {
                            println!("  ! {msg}");
                        }
                    }
                }
                if let Some(cooldowns) = data["cooldowns"].as_array()
                    && !cooldowns.is_empty()
                {
                    println!("\nCooldowns:");
                    for cd in cooldowns {
                        let key = cd["key"].as_str().unwrap_or("(unknown)");
                        let rem = cd["remaining_seconds"].as_u64().unwrap_or(0);
                        let reason = cd["reason"].as_str().unwrap_or("http_429");
                        let grp = cd["group"]
                            .as_str()
                            .map(|g| format!(" [group/{g}]"))
                            .unwrap_or_default();
                        println!(
                            "  ! {key}{grp}  {reason} cooldown ({} remaining)",
                            crate::observability::format_countdown(rem)
                        );
                    }
                }
                println!(
                    "\nTraffic:\n  Failovers: {}  ·  Recent requests: {}",
                    data["failover_count"].as_u64().unwrap_or(0),
                    data["recent_requests"].as_array().map_or(0, Vec::len),
                );
                if let Some(today) = data.get("usage_windows").and_then(|w| w.get("today")) {
                    let req = today["requests"].as_u64().unwrap_or(0);
                    let bucket: crate::ledger::Bucket =
                        serde_json::from_value(today.clone()).unwrap_or_default();
                    let saved = today["cache_saved_usd"].as_f64().unwrap_or(0.0);
                    let hit = today["cache_hit_rate_pct"].as_f64().unwrap_or(0.0);
                    println!(
                        "  Today: {} client requests · {} upstream attempts · estimated cost {}  ·  cache {:.1}% (saved {})",
                        bucket.client_requests(),
                        req,
                        bucket.display_cost(),
                        hit,
                        crate::pricing::format_usd(saved),
                    );
                }
                if running {
                    println!(
                        "  Costs are estimates for reference only and may differ from actual billing."
                    );
                }
                let priv_enabled = data["privacy"]["enabled"]
                    .as_bool()
                    .unwrap_or_else(|| crate::registry::load().is_ok_and(|r| r.privacy_enabled));
                let priv_redacted = data["privacy"]["redacted_count"].as_u64().unwrap_or(0);
                let priv_restored = data["privacy"]["restored_count"].as_u64().unwrap_or(0);
                if priv_enabled {
                    if running {
                        println!(
                            "\nPrivacy:\n  ✓ Enabled  ({priv_redacted} redacted, {priv_restored} restored this session)"
                        );
                    } else {
                        println!("\nPrivacy:\n  ✓ Enabled  (start gateway with `magpie-rust up`)");
                    }
                } else {
                    println!("\nPrivacy:\n  · Disabled  (enable with `magpie-rust privacy on`)");
                }
                if share_enabled {
                    let keys = reg_for_share.as_ref().map_or(0, |r| r.caller_keys.len());
                    println!("\nLAN Sharing:\n  ✓ Enabled  (listen: {addr}, {keys} caller key(s))");
                }
                println!("\nClients:");
                let mismatches = data
                    .get("client_port_mismatches")
                    .and_then(Value::as_object);
                if let Some(clients) = data["clients"].as_object() {
                    for name in ["claude", "codex", "opencode", "gemini"] {
                        if let Some(active) = clients.get(name).and_then(Value::as_bool) {
                            if active {
                                println!("  ✓ {name:<9} connected");
                            } else if let Some(wired) =
                                mismatches.and_then(|m| m.get(name)).and_then(Value::as_str)
                            {
                                println!(
                                    "  ! {name:<9} points to http://{wired} (gateway is on http://{addr})"
                                );
                            } else {
                                println!("  ✗ {name:<9} not connected");
                            }
                        }
                    }
                }
                if mismatches.is_some_and(|m| !m.is_empty()) {
                    println!(
                        "  Hint: re-bind mismatched client(s) to http://{addr} (e.g. `MAGPIE_RUST_LISTEN={addr} magpie-rust claude <provider/model>`) or restart the gateway on their port."
                    );
                }
            }
        }
        Command::Up { listen } => {
            if (!addr.ip().is_loopback() && !share_enabled) || addr.port() == 0 {
                return Err(
                    "up requires a fixed loopback listen address (or enable LAN sharing with `magpie-rust share on --listen 0.0.0.0:8787`)."
                        .into(),
                );
            }
            if let Some(data) = status {
                println!("Already running http://{addr} PID {}", data["pid"]);
                return Ok(());
            }
            if path.exists() {
                if is_running_lock_held(&path) {
                    let detail = managed_listen.map_or_else(
                        || {
                            "existing gateway lease found. Run `magpie-rust down` before restarting with `magpie-rust up`.".to_owned()
                        },
                        |active| {
                            format!(
                                "existing gateway lease found (running on http://{active}). Run `magpie-rust down` before restarting with `magpie-rust up`."
                            )
                        },
                    );
                    return Err(detail.into());
                }
                // Previous gateway died abruptly (e.g. SIGKILL / crash) and released its OS
                // `.running` lock, leaving a stale `.pid` lease behind. Clean it up so `up` recovers.
                let _ = fs::remove_file(&path);
                let _ = fs::remove_file(listen_path(&path));
                let _ = fs::remove_file(path.with_extension("running"));
            }
            let log_path = path.with_extension("log");
            let log = fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(&log_path)?;
            let log_start = log.metadata().map(|m| m.len()).unwrap_or(0);
            let mut child = Process::new(env::current_exe()?);
            #[cfg(unix)]
            {
                use std::os::unix::process::CommandExt;
                child.process_group(0);
            }
            #[cfg(windows)]
            {
                use std::os::windows::process::CommandExt;
                isolate_pipes()?;
                child.creation_flags(0x08000000); // CREATE_NO_WINDOW
            }
            child.arg("serve");
            if let Some(listen_addr) = listen {
                child.arg("--listen").arg(listen_addr.to_string());
            }
            let mut child = child
                .env(LEASE, &path)
                .stdin(Stdio::null())
                .stdout(log.try_clone()?)
                .stderr(log)
                .spawn()?;
            let id = child.id();
            if let Err(e) = clients::write(&path, id.to_string().as_bytes(), true) {
                let _ = child.kill();
                let _ = child.wait();
                return Err(e.into());
            }
            if let Err(e) = clients::write(&listen_path(&path), addr.to_string().as_bytes(), true) {
                let _ = fs::remove_file(&path);
                let _ = child.kill();
                let _ = child.wait();
                return Err(e.into());
            }
            let require_local = reg_for_share
                .as_ref()
                .is_some_and(|r| r.share.require_key_local);
            let deadline = std::time::Instant::now() + Duration::from_secs(5);
            while std::time::Instant::now() < deadline {
                if child.try_wait()?.is_some() {
                    break;
                }
                if rt
                    .block_on(http.get(format!("http://{probe_addr}/healthz")).send())
                    .is_ok_and(|r| r.status() == 200)
                    && (require_local || inspect().is_some_and(|s| s["pid"] == id))
                {
                    println!("Running http://{addr} PID {id}");
                    return Ok(());
                }
                std::thread::sleep(Duration::from_millis(30));
            }
            let _ = fs::remove_file(&path);
            let _ = fs::remove_file(listen_path(&path));
            let _ = child.kill();
            let _ = child.wait();
            let detail = read_startup_error(&log_path, log_start)
                .map(|msg| format!("{msg} (log: {})", log_path.display()))
                .unwrap_or_else(|| {
                    format!(
                        "gateway failed to start. Check {} or run `magpie-rust doctor`.",
                        log_path.display()
                    )
                });
            return Err(io::Error::other(detail).into());
        }
        _ => unreachable!(),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::extract_startup_error;

    #[test]
    fn extract_startup_error_surfaces_clap_error_instead_of_help_hint() {
        let log = "\nerror: invalid value 'bogus' for '--shared-idempotency'\n  [possible values: true, false, 1, 0, yes, no]\n\nFor more information, try '--help'.\n";
        let extracted = extract_startup_error(log).unwrap();
        assert!(extracted.contains("invalid value 'bogus'"), "{extracted}");
        assert!(extracted.contains("--shared-idempotency"), "{extracted}");
        assert!(!extracted.contains("For more information"), "{extracted}");
    }

    #[test]
    fn extract_startup_error_preserves_runtime_error_and_skips_json() {
        let log = "{\"event\":\"starting\"}\nmagpie-rust: 127.0.0.1:8787 is already in use\n";
        assert_eq!(
            extract_startup_error(log).as_deref(),
            Some("127.0.0.1:8787 is already in use")
        );
    }
}
