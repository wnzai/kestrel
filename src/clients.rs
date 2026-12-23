//! Reversible endpoint overrides. The marker lives next to the file because
//! some clients reject unknown JSON keys. Never put credentials in the marker.
use crate::{Cli, Command, status};
use clap::{Args, Parser};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    env, fs,
    io::{self, Write},
    net::SocketAddr,
    path::{Path, PathBuf},
};
use tempfile::NamedTempFile;

#[derive(Args)]
pub struct Client {
    #[arg(value_parser=["claude","codex","opencode","gemini","all"])]
    pub client: String,
    /// Print raw machine-readable JSON instead of the human checklist.
    #[arg(long)]
    pub json: bool,
}
fn digest(data: &[u8]) -> String {
    format!("{:x}", Sha256::digest(data))
}

pub fn write(path: &Path, data: &[u8], new: bool) -> io::Result<()> {
    let dir = path.parent().unwrap_or(Path::new("."));
    fs::create_dir_all(dir)?;
    let mut tmp = NamedTempFile::new_in(dir)?;
    tmp.write_all(data)?;
    tmp.as_file().sync_all()?;
    if new {
        tmp.persist_noclobber(path)?;
    } else {
        tmp.persist(path)?;
    }
    Ok(())
}
fn read(p: &Path) -> io::Result<Option<Vec<u8>>> {
    match p.symlink_metadata() {
        Ok(meta) if meta.is_file() => fs::read(p).map(Some),
        Ok(_) => Err(io::Error::other("refusing a symlink or non-file")),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

fn patch(
    name: &str,
    original: Option<&[u8]>,
    addr: SocketAddr,
    target: Option<&str>,
) -> io::Result<Vec<u8>> {
    let base = format!("http://{addr}");
    if name == "codex" {
        let raw = std::str::from_utf8(original.unwrap_or_default())
            .map_err(|_| io::Error::other("expected UTF-8 TOML"))?;
        let mut doc = raw
            .parse::<toml_edit::DocumentMut>()
            .map_err(|_| io::Error::other("invalid Codex TOML"))?;
        if doc
            .get("model_provider")
            .is_some_and(|p| p.as_str() != Some("openai"))
        {
            let model_line = target
                .map(|m| format!("model = \"{m}\"\n"))
                .unwrap_or_default();
            // Append to the original bytes so even CRLF and comment spacing survive.
            let installed = format!(
                r#"{raw}

# BEGIN Magpie-Rust managed profile
[model_providers.kestrel]
name = "Magpie-Rust"
base_url = "{base}/v1"
env_key = "OPENAI_API_KEY"
wire_api = "responses"

[profiles.kestrel]
model_provider = "kestrel"
{model_line}# END Magpie-Rust managed profile
"#
            );
            installed.parse::<toml_edit::DocumentMut>().map_err(|_| {
                io::Error::other(
                    "cannot append Magpie-Rust profile without conflicting with existing tables",
                )
            })?;
            return Ok(installed.into_bytes());
        }
        doc["openai_base_url"] = toml_edit::value(format!("{base}/v1"));
        if let Some(m) = target {
            doc["model"] = toml_edit::value(m);
        }
        return Ok(format!("# Magpie-Rust managed endpoint\n{doc}").into_bytes());
    }
    let slice = original
        .filter(|b| !b.iter().all(u8::is_ascii_whitespace))
        .unwrap_or(b"{}");
    let mut doc: Value = serde_json::from_slice(slice)?;
    let mut set = |keys: &[&str], value: Value| -> io::Result<()> {
        let mut node = &mut doc;
        for k in keys {
            node = node
                .as_object_mut()
                .ok_or_else(|| io::Error::other("expected JSON object"))?
                .entry(*k)
                .or_insert(json!({}));
        }
        *node = value;
        Ok(())
    };
    if name == "claude" {
        set(&["env", "ANTHROPIC_BASE_URL"], json!(base))?;
        if let Some(m) = target {
            set(&["env", "ANTHROPIC_MODEL"], json!(m))?;
        }
    } else if name == "gemini" {
        set(&["env", "GEMINI_API_BASE_URL"], json!(base))?;
        set(&["env", "OPENAI_BASE_URL"], json!(format!("{base}/v1")))?;
        if let Some(m) = target {
            set(&["env", "GEMINI_MODEL"], json!(m))?;
            set(&["model"], json!(m))?;
        }
    } else {
        for provider in ["openai", "anthropic"] {
            set(
                &["provider", provider, "options", "baseURL"],
                json!(format!("{base}/v1")),
            )?;
        }
        if let Some(m) = target {
            set(
                &["provider", "kestrel", "npm"],
                json!("@ai-sdk/openai-compatible"),
            )?;
            set(&["provider", "kestrel", "name"], json!("Magpie-Rust"))?;
            set(
                &["provider", "kestrel", "options", "baseURL"],
                json!(format!("{base}/v1")),
            )?;
            set(&["provider", "kestrel", "models", m], json!({ "name": m }))?;
            set(&["model"], json!(format!("kestrel/{m}")))?;
        }
    }
    Ok(serde_json::to_vec_pretty(&doc)?)
}

struct File {
    name: &'static str,
    path: PathBuf,
    backup: PathBuf,
    marker: PathBuf,
    before: Option<Vec<u8>>,
    saved: Option<Vec<u8>>,
    meta: Option<Value>,
}
impl File {
    fn load(name: &'static str, path: PathBuf) -> io::Result<Self> {
        let suffix = |s: &str| {
            let mut p = path.as_os_str().to_owned();
            p.push(s);
            PathBuf::from(p)
        };
        let new_backup = suffix(".magpie-rust.bak");
        let new_marker = suffix(".magpie-rust.json");
        let legacy_backup = suffix(".kestrel.bak");
        let legacy_marker = suffix(".kestrel.json");

        let new_saved = read(&new_backup)?;
        let new_meta = read(&new_marker)?
            .map(|bytes| serde_json::from_slice(&bytes))
            .transpose()?;
        let (backup, marker, saved, meta) = if new_saved.is_some() || new_meta.is_some() {
            (new_backup, new_marker, new_saved, new_meta)
        } else {
            let legacy_saved = read(&legacy_backup)?;
            let legacy_meta = read(&legacy_marker)?
                .map(|bytes| serde_json::from_slice(&bytes))
                .transpose()?;
            if legacy_saved.is_some() || legacy_meta.is_some() {
                (legacy_backup, legacy_marker, legacy_saved, legacy_meta)
            } else {
                (new_backup, new_marker, None, None)
            }
        };
        let before = read(&path)?;
        Ok(Self {
            name,
            path,
            backup,
            marker,
            before,
            saved,
            meta,
        })
    }
    fn intact(&self) -> bool {
        self.meta.as_ref().is_some_and(|m| {
            (m["managed"] == "magpie-rust" || m["managed"] == "kestrel")
                && self
                    .before
                    .as_deref()
                    .is_some_and(|b| digest(b) == m["installed"])
                && self
                    .saved
                    .as_deref()
                    .is_some_and(|b| digest(b) == m["original"])
                && m["existed"].is_boolean()
        })
    }
    fn plan(&self, connect: bool, addr: SocketAddr) -> io::Result<Option<Vec<u8>>> {
        if self.meta.is_some() || self.saved.is_some() {
            if !self.intact() {
                return Err(io::Error::other(
                    "configuration or backup changed; review .magpie-rust.bak (or legacy .kestrel.bak) before restoring",
                ));
            }
            if connect && self.meta.as_ref().unwrap()["listen"] != addr.to_string() {
                return Err(io::Error::other(
                    "disconnect before changing the gateway address",
                ));
            }
            return Ok((!connect).then(Vec::new));
        }
        connect
            .then(|| patch(self.name, self.before.as_deref(), addr, None))
            .transpose()
    }
    fn apply_target(&self, addr: SocketAddr, target: Option<&str>) -> io::Result<()> {
        if read(&self.path)? != self.before {
            return Err(io::Error::other("configuration changed"));
        }
        if self.meta.is_some() || self.saved.is_some() {
            if !self.intact() {
                return Err(io::Error::other(
                    "configuration or backup changed; review .magpie-rust.bak (or legacy .kestrel.bak) before restoring",
                ));
            }
            let existed = self.meta.as_ref().unwrap()["existed"] == true;
            let original = self.saved.as_deref().unwrap_or_default();
            let patched = patch(self.name, existed.then_some(original), addr, target)?;
            let meta = json!({
                "managed": "magpie-rust",
                "listen": addr,
                "existed": existed,
                "original": digest(original),
                "installed": digest(&patched),
                "target": target.unwrap_or("passthrough"),
            });
            write(&self.path, &patched, false)?;
            write(&self.marker, &serde_json::to_vec(&meta)?, false)?;
            return Ok(());
        }
        let original = self.before.as_deref().unwrap_or_default();
        let patched = patch(self.name, self.before.as_deref(), addr, target)?;
        let meta = json!({
            "managed": "magpie-rust",
            "listen": addr,
            "existed": self.before.is_some(),
            "original": digest(original),
            "installed": digest(&patched),
            "target": target.unwrap_or("passthrough"),
        });
        write(&self.backup, original, true)?;
        if let Err(err) = write(&self.marker, &serde_json::to_vec(&meta)?, true) {
            fs::remove_file(&self.backup)?;
            return Err(err);
        }
        if let Err(err) = write(&self.path, &patched, self.before.is_none()) {
            fs::remove_file(&self.marker)?;
            fs::remove_file(&self.backup)?;
            return Err(err);
        }
        Ok(())
    }
    fn apply(&self, connect: bool, data: &[u8], addr: SocketAddr) -> io::Result<()> {
        if read(&self.path)? != self.before {
            return Err(io::Error::other("configuration changed"));
        }
        if connect {
            let original = self.before.as_deref().unwrap_or_default();
            let meta = json!({"managed":"magpie-rust","listen":addr,"existed":self.before.is_some(),"original":digest(original),"installed":digest(data)});
            write(&self.backup, original, true)?;
            if let Err(err) = write(&self.marker, &serde_json::to_vec(&meta)?, true) {
                fs::remove_file(&self.backup)?;
                return Err(err);
            }
            if let Err(err) = write(&self.path, data, self.before.is_none()) {
                fs::remove_file(&self.marker)?;
                fs::remove_file(&self.backup)?;
                return Err(err);
            }
        } else {
            if self.meta.as_ref().unwrap()["existed"] == true {
                write(&self.path, self.saved.as_ref().unwrap(), false)?;
            } else {
                fs::remove_file(&self.path)?;
            }
            fs::remove_file(&self.marker)?;
            fs::remove_file(&self.backup)?;
        }
        Ok(())
    }
}

pub fn run(
    home: Option<PathBuf>,
    action: Option<(Client, bool)>,
    clients_only: bool,
    json_output: bool,
) -> Result<(), String> {
    let mode = action.as_ref().map(|(_, connect)| *connect);
    let data = report(home, action, clients_only)?;
    if json_output {
        println!("{data}");
    } else {
        print!("{}", format_human(&data, mode, clients_only));
    }
    Ok(())
}

fn format_human(data: &Value, mode: Option<bool>, clients_only: bool) -> String {
    let mut out = String::new();
    let listen = data["listen"].as_str().unwrap_or("127.0.0.1:8787");
    let order = ["claude", "codex", "opencode", "gemini"];
    match mode {
        Some(true) => {
            out.push_str(&format!("Magpie-Rust Connect ({listen})\n"));
            if let Some(clients) = data["clients"].as_object() {
                for name in order {
                    if let Some(connected) = clients.get(name).and_then(Value::as_bool) {
                        let mark = if connected { "✓" } else { "✗" };
                        out.push_str(&format!(
                            "  {mark} {name:<9} connected (backup saved to .magpie-rust.bak)\n"
                        ));
                    }
                }
            }
            if let Some(launch) = data["launch"].as_str() {
                out.push_str(&format!("\nLaunch:\n  {launch}\n"));
            }
            out.push_str("\nNext:\n  magpie-rust up && magpie-rust doctor\n");
        }
        Some(false) => {
            out.push_str(&format!("Magpie-Rust Disconnect ({listen})\n"));
            if let Some(clients) = data["clients"].as_object() {
                for name in order {
                    if clients.contains_key(name) {
                        out.push_str(&format!(
                            "  ✓ {name:<9} disconnected (original config restored)\n"
                        ));
                    }
                }
            }
            out.push_str("\nNext:\n  magpie-rust doctor\n");
        }
        None => {
            out.push_str(&format!("Magpie-Rust Doctor ({listen})\n"));
            if !clients_only {
                out.push_str("\nGateway:\n");
                let port_ok = data["port_available"].as_bool().unwrap_or(false);
                if port_ok {
                    out.push_str(&format!("  ✓ Port {listen} is available\n"));
                } else {
                    out.push_str(&format!("  ✗ Port {listen} is already in use\n"));
                }
                let configured = data["configured"].as_bool().unwrap_or(false);
                let registry_error = data["registry_error"].as_str();
                if configured {
                    out.push_str("  ✓ Upstream configured\n");
                } else if registry_error.is_none() {
                    out.push_str("  ✗ No upstream or provider configured\n");
                }
                if let Some(err) = registry_error {
                    out.push_str(&format!("  ✗ {err}\n"));
                }
                if let Some(upstreams) = data["upstreams"].as_array()
                    && !upstreams.is_empty()
                {
                    out.push_str("\nUpstreams:\n");
                    for u in upstreams {
                        let url = u["url"].as_str().unwrap_or("(unknown)");
                        if u["reachable"] == true {
                            let ms = u["connect_ms"]
                                .as_f64()
                                .map(|v| format!(" ({v:.1} ms)"))
                                .unwrap_or_default();
                            out.push_str(&format!("  ✓ {url}{ms}\n"));
                        } else {
                            let err = u["error"].as_str().unwrap_or("unreachable");
                            out.push_str(&format!("  ✗ {url} ({err})\n"));
                        }
                    }
                }
            }
            if let Some(clients) = data["clients"].as_object() {
                out.push_str("\nClients:\n");
                for name in order {
                    if let Some(active) = clients.get(name).and_then(Value::as_bool) {
                        let (mark, state) = if active {
                            ("✓", "connected")
                        } else {
                            ("✗", "not connected")
                        };
                        out.push_str(&format!("  {mark} {name:<9} {state}\n"));
                    }
                }
            }
            let fixes: Vec<&str> = data["fixes"]
                .as_array()
                .map(|a| a.iter().filter_map(Value::as_str).collect())
                .unwrap_or_default();
            if fixes.is_empty() {
                out.push_str("\nAll checks passed.\n");
            } else {
                out.push_str("\nNext steps:\n");
                for fix in fixes {
                    out.push_str(&format!("  {fix}\n"));
                }
            }
        }
    }
    out
}

type ClientPaths = [(&'static str, PathBuf); 4];

fn client_files(home: Option<PathBuf>) -> Result<(SocketAddr, ClientPaths), String> {
    let isolated = home.is_some();
    let var = |key: &str| {
        env::var_os(key)
            .filter(|p| !p.is_empty() && !isolated)
            .map(PathBuf::from)
    };
    let root = home
        .or_else(|| var("HOME"))
        .or_else(|| var("USERPROFILE"))
        .ok_or("set --home")?;
    let addr = env::var("MAGPIE_RUST_LISTEN")
        .or_else(|_| env::var("KESTREL_LISTEN"))
        .unwrap_or_else(|_| "127.0.0.1:8787".into())
        .parse::<SocketAddr>()
        .map_err(|_| "invalid MAGPIE_RUST_LISTEN")?;
    let files = [
        (
            "claude",
            var("CLAUDE_CONFIG_DIR")
                .unwrap_or_else(|| root.join(".claude"))
                .join("settings.json"),
        ),
        (
            "codex",
            var("CODEX_HOME")
                .unwrap_or_else(|| root.join(".codex"))
                .join("config.toml"),
        ),
        (
            "opencode",
            var("OPENCODE_CONFIG").unwrap_or_else(|| {
                var("XDG_CONFIG_HOME")
                    .unwrap_or_else(|| root.join(".config"))
                    .join("opencode/opencode.json")
            }),
        ),
        (
            "gemini",
            var("GEMINI_CONFIG_DIR")
                .unwrap_or_else(|| root.join(".gemini"))
                .join("settings.json"),
        ),
    ];
    Ok((addr, files))
}

/// Losslessly wires (or re-wires) one agent's config to point at the gateway
/// and select `target` (`<provider>/<model>` or `group/<name>`).
pub fn wire_target(home: Option<PathBuf>, agent: &str, target: &str) -> Result<(), String> {
    let (addr, files) = client_files(home)?;
    if !addr.ip().is_loopback() || addr.port() == 0 {
        return Err("wiring requires a fixed loopback address".into());
    }
    let Some((name, path)) = files.into_iter().find(|(n, _)| *n == agent) else {
        return Err(format!("unknown agent '{agent}'"));
    };
    let file = File::load(name, path).map_err(|e| format!("{name}: {e}"))?;
    file.apply_target(addr, Some(target))
        .map_err(|e| format!("{name}: {e}"))
}

/// Losslessly wires one agent's base URL to the gateway without overriding its
/// model selection (for same-agent subscription passthrough mode).
pub fn wire_passthrough(home: Option<PathBuf>, agent: &str) -> Result<(), String> {
    let (addr, files) = client_files(home)?;
    if !addr.ip().is_loopback() || addr.port() == 0 {
        return Err("wiring requires a fixed loopback address".into());
    }
    let Some((name, path)) = files.into_iter().find(|(n, _)| *n == agent) else {
        return Err(format!("unknown agent '{agent}'"));
    };
    let file = File::load(name, path).map_err(|e| format!("{name}: {e}"))?;
    file.apply_target(addr, None)
        .map_err(|e| format!("{name}: {e}"))
}

pub fn report(
    home: Option<PathBuf>,
    action: Option<(Client, bool)>,
    clients_only: bool,
) -> Result<Value, String> {
    let (addr, files) = client_files(home)?;
    let mut report = json!({"clients":{},"listen":addr,"fixes":[]});
    let mut plans = Vec::new();
    for (name, path) in files {
        if let Some((client, _)) = &action
            && client.client != "all"
            && client.client != name
        {
            continue;
        }
        let file = File::load(name, path).map_err(|e| format!("{name}: {e}"))?;
        if name == "codex"
            && matches!(action, Some((_, true)))
            && file
                .before
                .as_deref()
                .and_then(|b| std::str::from_utf8(b).ok())
                .and_then(|s| s.parse::<toml_edit::DocumentMut>().ok())
                .is_some_and(|d| {
                    d.get("model_provider")
                        .is_some_and(|p| p.as_str() != Some("openai"))
                })
        {
            report["launch"] = json!("codex --profile kestrel");
        }
        if let Some((_, connect)) = &action {
            if *connect && (!addr.ip().is_loopback() || addr.port() == 0) {
                return Err("connect requires a fixed loopback address".into());
            }
            if let Some(data) = file
                .plan(*connect, addr)
                .map_err(|e| format!("{name}: {e}"))?
            {
                plans.push((file, *connect, data));
            }
            report["clients"][name] = json!(connect);
        } else {
            let active = file.intact() && file.meta.as_ref().unwrap()["listen"] == addr.to_string();
            report["clients"][name] = json!(active);
            if !active {
                report["fixes"]
                    .as_array_mut()
                    .unwrap()
                    .push(json!(format!("magpie-rust connect {name}")));
            }
        }
    }
    for (file, connect, data) in plans {
        file.apply(connect, &data, addr)
            .map_err(|e| format!("{}: {e}", file.name))?;
    }
    if action.is_none() && !clients_only {
        report["port_available"] = json!(std::net::TcpListener::bind(addr).is_ok());
        if report["port_available"] == false {
            report["fixes"]
                .as_array_mut()
                .unwrap()
                .push(json!("magpie-rust serve --listen 127.0.0.1:8788"));
        }
        let registry_error = crate::registry::load().err();
        if let Some(err) = &registry_error {
            report["registry_error"] = json!(err);
            let fix = crate::registry::registry_path().map_or_else(
                || "Fix magpie.json or restore it from a backup".to_owned(),
                |p| format!("Fix {} or restore magpie.json from a backup", p.display()),
            );
            report["fixes"].as_array_mut().unwrap().push(json!(fix));
        }
        if let Ok(Cli {
            command: Command::Serve(config),
            ..
        }) = Cli::try_parse_from(["magpie-rust", "serve"])
        {
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .map_err(|e| e.to_string())?;
            let checks = runtime.block_on(async {
                futures_util::future::join_all(config.targets(None).into_iter().map(
                    |url| async move {
                        let mut value = status::probe(url).await;
                        value["url"] = json!(url.as_str());
                        value
                    },
                ))
                .await
            });
            if checks.iter().any(|v| v["reachable"] == false) {
                report["fixes"]
                    .as_array_mut()
                    .unwrap()
                    .push(json!("magpie-rust serve --upstream http://127.0.0.1:8080"));
            }
            report["upstreams"] = json!(checks);
            report["configured"] = json!(true);
        } else {
            report["configured"] = json!(false);
            if registry_error.is_none() {
                report["fixes"].as_array_mut().unwrap().push(json!(
                    "magpie-rust provider add deepseek --api-key-env DEEPSEEK_API_KEY"
                ));
                report["fixes"]
                    .as_array_mut()
                    .unwrap()
                    .push(json!("magpie-rust init --upstream http://127.0.0.1:8080"));
            }
        }
    }
    Ok(report)
}
