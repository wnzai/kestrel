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

# BEGIN Kestrel managed profile
[model_providers.kestrel]
name = "Kestrel"
base_url = "{base}/v1"
env_key = "OPENAI_API_KEY"
wire_api = "responses"

[profiles.kestrel]
model_provider = "kestrel"
{model_line}# END Kestrel managed profile
"#
            );
            installed.parse::<toml_edit::DocumentMut>().map_err(|_| {
                io::Error::other(
                    "cannot append Kestrel profile without conflicting with existing tables",
                )
            })?;
            return Ok(installed.into_bytes());
        }
        doc["openai_base_url"] = toml_edit::value(format!("{base}/v1"));
        if let Some(m) = target {
            doc["model"] = toml_edit::value(m);
        }
        return Ok(format!("# Kestrel managed endpoint\n{doc}").into_bytes());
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
        let backup = suffix(".kestrel.bak");
        let marker = suffix(".kestrel.json");
        let before = read(&path)?;
        let saved = read(&backup)?;
        let meta = read(&marker)?
            .map(|bytes| serde_json::from_slice(&bytes))
            .transpose()?;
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
            m["managed"] == "kestrel"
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
                    "configuration or backup changed; review .kestrel.bak before restoring",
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
    fn apply_target(&self, addr: SocketAddr, target: &str) -> io::Result<()> {
        if read(&self.path)? != self.before {
            return Err(io::Error::other("configuration changed"));
        }
        if self.meta.is_some() || self.saved.is_some() {
            if !self.intact() {
                return Err(io::Error::other(
                    "configuration or backup changed; review .kestrel.bak before restoring",
                ));
            }
            let existed = self.meta.as_ref().unwrap()["existed"] == true;
            let original = self.saved.as_deref().unwrap_or_default();
            let patched = patch(self.name, existed.then_some(original), addr, Some(target))?;
            let meta = json!({
                "managed": "kestrel",
                "listen": addr,
                "existed": existed,
                "original": digest(original),
                "installed": digest(&patched),
                "target": target,
            });
            write(&self.path, &patched, false)?;
            write(&self.marker, &serde_json::to_vec(&meta)?, false)?;
            return Ok(());
        }
        let original = self.before.as_deref().unwrap_or_default();
        let patched = patch(self.name, self.before.as_deref(), addr, Some(target))?;
        let meta = json!({
            "managed": "kestrel",
            "listen": addr,
            "existed": self.before.is_some(),
            "original": digest(original),
            "installed": digest(&patched),
            "target": target,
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
            let meta = json!({"managed":"kestrel","listen":addr,"existed":self.before.is_some(),"original":digest(original),"installed":digest(data)});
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
) -> Result<(), String> {
    println!("{}", report(home, action, clients_only)?);
    Ok(())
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
    let addr = env::var("KESTREL_LISTEN")
        .unwrap_or_else(|_| "127.0.0.1:8787".into())
        .parse::<SocketAddr>()
        .map_err(|_| "invalid KESTREL_LISTEN")?;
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
    file.apply_target(addr, target)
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
                    .push(json!(format!("kestrel connect {name}")));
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
                .push(json!("kestrel serve --listen 127.0.0.1:8788"));
        }
        if let Ok(Cli {
            command: Command::Serve(config),
            ..
        }) = Cli::try_parse_from(["kestrel", "serve"])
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
                    .push(json!("kestrel serve --upstream http://127.0.0.1:8080"));
            }
            report["upstreams"] = json!(checks);
            report["configured"] = json!(true);
        } else {
            report["configured"] = json!(false);
            report["fixes"]
                .as_array_mut()
                .unwrap()
                .push(json!("kestrel init --upstream http://127.0.0.1:8080"));
        }
    }
    Ok(report)
}
