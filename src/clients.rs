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

#[cfg(unix)]
fn read_mode(path: &Path) -> io::Result<Option<u32>> {
    use std::os::unix::fs::PermissionsExt;
    match path.symlink_metadata() {
        Ok(meta) if meta.is_file() => Ok(Some(meta.permissions().mode() & 0o777)),
        Ok(_) => Err(io::Error::other("refusing a symlink or non-file")),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

#[cfg(not(unix))]
fn read_mode(_path: &Path) -> io::Result<Option<u32>> {
    Ok(None)
}

fn sidecar_mode(orig_mode: Option<u32>) -> Option<u32> {
    orig_mode.map(|m| m & 0o600)
}

struct ResolvedClientPath {
    write_path: PathBuf,
    is_symlink: bool,
    exists: bool,
}

fn resolve_client_path(path: &Path) -> io::Result<ResolvedClientPath> {
    match path.symlink_metadata() {
        Ok(meta) if meta.is_file() => Ok(ResolvedClientPath {
            write_path: path.to_path_buf(),
            is_symlink: false,
            exists: true,
        }),
        Ok(meta) if meta.file_type().is_symlink() => match fs::metadata(path) {
            Ok(target_meta) if target_meta.is_file() => {
                let canonical = fs::canonicalize(path)?;
                Ok(ResolvedClientPath {
                    write_path: canonical,
                    is_symlink: true,
                    exists: true,
                })
            }
            Ok(_) => Err(io::Error::other(format!(
                "symlink {} points to a non-file",
                path.display()
            ))),
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                let target_desc = fs::read_link(path)
                    .map(|t| format!(" -> {}", t.display()))
                    .unwrap_or_default();
                Err(io::Error::new(
                    io::ErrorKind::NotFound,
                    format!(
                        "dangling symlink {}{} (target does not exist)",
                        path.display(),
                        target_desc
                    ),
                ))
            }
            Err(e) => Err(io::Error::new(
                e.kind(),
                format!("cannot resolve symlink {}: {e}", path.display()),
            )),
        },
        Ok(_) => Err(io::Error::other("refusing a non-file")),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(ResolvedClientPath {
            write_path: path.to_path_buf(),
            is_symlink: false,
            exists: false,
        }),
        Err(e) => Err(e),
    }
}

fn normalize_for_lock(path: &Path) -> PathBuf {
    let mut tail = Vec::new();
    let mut cur = path.to_path_buf();
    loop {
        if let Ok(canon) = fs::canonicalize(&cur) {
            let mut out = canon;
            for part in tail.into_iter().rev() {
                out.push(part);
            }
            return out;
        }
        let Some(name) = cur.file_name().map(|n| n.to_os_string()) else {
            return path.to_path_buf();
        };
        tail.push(name);
        if !cur.pop() {
            return path.to_path_buf();
        }
    }
}

struct ClientLockGuard {
    _file: fs::File,
}

fn lock_dir_for(home: Option<&Path>, client_path: &Path) -> PathBuf {
    if let Some(h) = home {
        return h.join(".config").join("magpie-rust").join("locks");
    }
    if let Some(cfg) = crate::setup::config_path() {
        return cfg.parent().unwrap_or(Path::new(".")).join("locks");
    }
    client_path
        .parent()
        .unwrap_or(Path::new("."))
        .join(".magpie-rust-locks")
}

fn lock_client_path(home: Option<&Path>, client_path: &Path) -> io::Result<ClientLockGuard> {
    let lock_dir = lock_dir_for(home, client_path);
    fs::create_dir_all(&lock_dir)?;
    let key = normalize_for_lock(client_path);
    let lock_path = lock_dir.join(format!(
        "{}.lock",
        digest(key.as_os_str().as_encoded_bytes())
    ));
    let file = fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(&lock_path)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = file.set_permissions(fs::Permissions::from_mode(0o600));
    }
    fs2::FileExt::lock_exclusive(&file)?;
    Ok(ClientLockGuard { _file: file })
}

fn write_with_mode(path: &Path, data: &[u8], new: bool, mode: Option<u32>) -> io::Result<()> {
    let dir = path.parent().unwrap_or(Path::new("."));
    fs::create_dir_all(dir)?;
    let mut tmp = NamedTempFile::new_in(dir).map_err(|e| crate::paths::strip_temp_path(&e))?;
    tmp.write_all(data)?;
    #[cfg(unix)]
    if let Some(bits) = mode {
        use std::os::unix::fs::PermissionsExt;
        tmp.as_file()
            .set_permissions(fs::Permissions::from_mode(bits & 0o777))?;
    }
    #[cfg(not(unix))]
    let _ = mode;
    tmp.as_file().sync_all()?;
    if new {
        tmp.persist_noclobber(path)
            .map_err(|e| crate::paths::strip_temp_path(&e.error))?;
    } else {
        tmp.persist(path)
            .map_err(|e| crate::paths::strip_temp_path(&e.error))?;
    }
    Ok(())
}

pub fn write(path: &Path, data: &[u8], new: bool) -> io::Result<()> {
    write_with_mode(path, data, new, None)
}
fn read(p: &Path) -> io::Result<Option<Vec<u8>>> {
    match p.symlink_metadata() {
        Ok(meta) if meta.is_file() => fs::read(p).map(Some),
        Ok(_) => Err(io::Error::other("refusing a symlink or non-file")),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

fn apply_line_endings(text: String, crlf: bool) -> String {
    if !crlf {
        return text;
    }
    text.replace("\r\n", "\n").replace('\n', "\r\n")
}

fn patch(
    name: &str,
    original: Option<&[u8]>,
    addr: SocketAddr,
    target: Option<&str>,
) -> io::Result<Vec<u8>> {
    let base = format!("http://{addr}");
    if matches!(name, "codex" | "codex-profile") {
        let raw = std::str::from_utf8(original.unwrap_or_default())
            .map_err(|_| io::Error::other("expected UTF-8 TOML"))?;
        let crlf = raw.contains("\r\n");
        let mut doc = raw
            .parse::<toml_edit::DocumentMut>()
            .map_err(|_| io::Error::other("invalid Codex TOML"))?;
        if name == "codex-profile" || target.is_some() {
            if let Some(m) = target.filter(|m| !m.ends_with("/*")) {
                doc["model"] = toml_edit::value(m);
            }
            doc["model_provider"] = toml_edit::value("magpie-rust");
            if !doc.contains_key("model_providers") {
                let mut mp = toml_edit::Table::new();
                mp.set_implicit(true);
                doc["model_providers"] = toml_edit::Item::Table(mp);
            }
            if let Some(mp_table) = doc["model_providers"].as_table_mut() {
                let mut entry = toml_edit::Table::new();
                entry["name"] = toml_edit::value("Magpie-Rust");
                entry["base_url"] = toml_edit::value(format!("{base}/v1"));
                entry["wire_api"] = toml_edit::value("responses");
                entry["requires_openai_auth"] = toml_edit::value(false);
                mp_table.insert("magpie-rust", toml_edit::Item::Table(entry));
            } else {
                doc["model_providers"]["magpie-rust"]["name"] = toml_edit::value("Magpie-Rust");
                doc["model_providers"]["magpie-rust"]["base_url"] =
                    toml_edit::value(format!("{base}/v1"));
                doc["model_providers"]["magpie-rust"]["wire_api"] = toml_edit::value("responses");
                doc["model_providers"]["magpie-rust"]["requires_openai_auth"] =
                    toml_edit::value(false);
            }
        } else {
            doc["openai_base_url"] = toml_edit::value(format!("{base}/v1"));
        }
        let out = apply_line_endings(format!("# Magpie-Rust managed endpoint\n{doc}"), crlf);
        return Ok(out.into_bytes());
    }
    if name == "gemini-env" {
        let raw = std::str::from_utf8(original.unwrap_or_default())
            .map_err(|_| io::Error::other("expected UTF-8 .env"))?;
        let crlf = raw.contains("\r\n");
        let nl = if crlf { "\r\n" } else { "\n" };
        let mut lines: Vec<String> = raw
            .lines()
            .filter(|l| {
                let t = l.trim();
                !t.starts_with("GOOGLE_GEMINI_BASE_URL=") && !t.starts_with("GEMINI_API_KEY=")
            })
            .map(str::to_owned)
            .collect();
        lines.push(format!("GOOGLE_GEMINI_BASE_URL={base}"));
        if target.is_some() {
            let has_key = raw.lines().any(|l| {
                l.trim()
                    .strip_prefix("GEMINI_API_KEY=")
                    .is_some_and(|v| !v.trim().is_empty())
            });
            if has_key {
                if let Some(line) = raw
                    .lines()
                    .find(|l| l.trim().starts_with("GEMINI_API_KEY="))
                {
                    lines.push(line.to_owned());
                }
            } else {
                lines.push("GEMINI_API_KEY=magpie-rust-local".into());
            }
        }
        let mut out = lines.join(nl);
        out.push_str(nl);
        return Ok(out.into_bytes());
    }
    let slice = original
        .filter(|b| !b.iter().all(u8::is_ascii_whitespace))
        .unwrap_or(b"{}");
    let mut doc: Value = serde_json::from_slice(slice)?;
    let claude_has_cred = doc.get("env").and_then(Value::as_object).is_some_and(|e| {
        e.contains_key("ANTHROPIC_API_KEY") || e.contains_key("ANTHROPIC_AUTH_TOKEN")
    });
    fn set_path(doc: &mut Value, keys: &[&str], value: Value) -> io::Result<()> {
        let mut node = doc;
        for k in keys {
            node = node
                .as_object_mut()
                .ok_or_else(|| io::Error::other("expected JSON object"))?
                .entry(*k)
                .or_insert(json!({}));
        }
        *node = value;
        Ok(())
    }
    if name == "claude" {
        // Ensure loopback traffic to the local gateway bypasses any shell HTTP_PROXY/HTTPS_PROXY.
        let merged_no_proxy = |existing: Option<&str>| -> String {
            let mut entries: Vec<String> = existing
                .unwrap_or_default()
                .split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
                .collect();
            for host in ["127.0.0.1", "localhost", "::1"] {
                if !entries.iter().any(|e| e.eq_ignore_ascii_case(host)) {
                    entries.push(host.to_owned());
                }
            }
            entries.join(",")
        };
        let existing_upper = doc
            .get("env")
            .and_then(|e| e.get("NO_PROXY"))
            .and_then(Value::as_str)
            .map(str::to_owned);
        let existing_lower = doc
            .get("env")
            .and_then(|e| e.get("no_proxy"))
            .and_then(Value::as_str)
            .map(str::to_owned);
        set_path(&mut doc, &["env", "ANTHROPIC_BASE_URL"], json!(base))?;
        set_path(
            &mut doc,
            &["env", "NO_PROXY"],
            json!(merged_no_proxy(existing_upper.as_deref())),
        )?;
        if existing_lower.is_some() {
            set_path(
                &mut doc,
                &["env", "no_proxy"],
                json!(merged_no_proxy(existing_lower.as_deref())),
            )?;
        }
        if let Some(m) = target {
            if !m.ends_with("/*") {
                set_path(&mut doc, &["env", "ANTHROPIC_MODEL"], json!(m))?;
            }
            set_path(
                &mut doc,
                &["env", "CLAUDE_CODE_ENABLE_GATEWAY_MODEL_DISCOVERY"],
                json!("1"),
            )?;
            // When Magpie-Rust injects upstream provider credentials, suppress any
            // external apiKeyHelper while wired so Claude Code does not fail or hit
            // auth conflicts; `.magpie-rust.bak` restores apiKeyHelper byte-for-byte on disconnect.
            if let Some(obj) = doc.as_object_mut() {
                obj.remove("apiKeyHelper");
            }
            if !claude_has_cred {
                set_path(
                    &mut doc,
                    &["env", "ANTHROPIC_AUTH_TOKEN"],
                    json!("magpie-rust-local"),
                )?;
            }
            let lower = m.to_ascii_lowercase();
            let recognized_claude = lower.contains("claude-") || m.ends_with("/*");
            if !recognized_claude {
                set_path(
                    &mut doc,
                    &["env", "CLAUDE_CODE_MAX_CONTEXT_TOKENS"],
                    json!("200000"),
                )?;
                let behaves_as = if lower.contains("haiku") {
                    "claude-haiku-4-5"
                } else if lower.contains("sonnet") {
                    "claude-sonnet-4-6"
                } else {
                    "claude-opus-5-5"
                };
                let new_option = json!({
                    "model": m,
                    "label": m,
                    "description": "Magpie-Rust gateway route",
                    "behavesAs": behaves_as,
                });
                let mut merged_options = vec![new_option];
                if let Some(existing) = doc
                    .get("modelPicker")
                    .and_then(|mp| mp.get("options"))
                    .and_then(Value::as_array)
                {
                    for item in existing {
                        if item.get("model").and_then(Value::as_str) != Some(m) {
                            merged_options.push(item.clone());
                        }
                    }
                }
                set_path(
                    &mut doc,
                    &["modelPicker", "options"],
                    Value::Array(merged_options),
                )?;
            }
        }
    } else if name == "gemini" {
        set_path(
            &mut doc,
            &["security", "auth", "selectedType"],
            json!("gemini-api-key"),
        )?;
        if let Some(m) = target {
            set_path(&mut doc, &["model", "name"], json!(m))?;
        }
    } else {
        for provider in ["openai", "anthropic"] {
            set_path(
                &mut doc,
                &["provider", provider, "options", "baseURL"],
                json!(format!("{base}/v1")),
            )?;
        }
        if let Some(m) = target {
            set_path(
                &mut doc,
                &["provider", "magpie-rust", "npm"],
                json!("@ai-sdk/openai-compatible"),
            )?;
            set_path(
                &mut doc,
                &["provider", "magpie-rust", "name"],
                json!("Magpie-Rust"),
            )?;
            set_path(
                &mut doc,
                &["provider", "magpie-rust", "options", "baseURL"],
                json!(format!("{base}/v1")),
            )?;
            set_path(
                &mut doc,
                &["provider", "magpie-rust", "options", "apiKey"],
                json!("magpie-rust-local"),
            )?;
            set_path(
                &mut doc,
                &["provider", "magpie-rust", "models", m],
                json!({ "name": m }),
            )?;
            set_path(&mut doc, &["model"], json!(format!("magpie-rust/{m}")))?;
        }
    }
    Ok(serde_json::to_vec_pretty(&doc)?)
}

struct File {
    name: &'static str,
    path: PathBuf,
    write_path: PathBuf,
    is_symlink: bool,
    backup: PathBuf,
    marker: PathBuf,
    before: Option<Vec<u8>>,
    before_mode: Option<u32>,
    saved: Option<Vec<u8>>,
    meta: Option<Value>,
}
impl File {
    fn load(name: &'static str, path: PathBuf) -> io::Result<Self> {
        let file = Self::load_path(name, path)?;
        if name != "codex" {
            return Ok(file);
        }
        let profile = file.path.with_file_name("magpie-rust.config.toml");
        // Keep tracking the same file even if the user edits the base config.
        if file.meta.is_some() || file.saved.is_some() {
            return Ok(file);
        }
        if profile
            .with_extension("toml.magpie-rust.json")
            .try_exists()?
            || profile
                .with_extension("toml.magpie-rust.bak")
                .try_exists()?
        {
            return Self::load_path("codex-profile", profile);
        }
        let Some(raw) = file.before.as_deref() else {
            return Ok(file);
        };
        let Some(doc) = std::str::from_utf8(raw)
            .ok()
            .and_then(|s| s.parse::<toml_edit::DocumentMut>().ok())
        else {
            return Ok(file);
        };
        if doc
            .get("model_provider")
            .is_some_and(|p| !matches!(p.as_str(), Some("openai" | "magpie-rust")))
        {
            return Self::load_path("codex-profile", profile);
        }
        Ok(file)
    }

    fn load_path(name: &'static str, path: PathBuf) -> io::Result<Self> {
        let _ = crate::legacy::migrate_client_backup(&path)?;
        let suffix = |s: &str| {
            let mut p = path.as_os_str().to_owned();
            p.push(s);
            PathBuf::from(p)
        };
        let backup = suffix(".magpie-rust.bak");
        let marker = suffix(".magpie-rust.json");
        let saved = read(&backup)?;
        let meta = read(&marker)?
            .map(|bytes| serde_json::from_slice(&bytes))
            .transpose()?;
        let resolved = resolve_client_path(&path)?;
        let before = if resolved.exists {
            Some(fs::read(&resolved.write_path)?)
        } else {
            None
        };
        let before_mode = if resolved.exists {
            read_mode(&resolved.write_path)?
        } else {
            None
        };
        Ok(Self {
            name,
            path,
            write_path: resolved.write_path,
            is_symlink: resolved.is_symlink,
            backup,
            marker,
            before,
            before_mode,
            saved,
            meta,
        })
    }
    fn verify_unchanged(&self) -> io::Result<()> {
        let current = resolve_client_path(&self.path)?;
        if current.write_path != self.write_path || current.is_symlink != self.is_symlink {
            return Err(io::Error::other("configuration changed"));
        }
        let current_bytes = if current.exists {
            Some(fs::read(&current.write_path)?)
        } else {
            None
        };
        if current_bytes != self.before {
            return Err(io::Error::other("configuration changed"));
        }
        Ok(())
    }
    fn target_mode(&self) -> Option<u32> {
        self.meta
            .as_ref()
            .and_then(|m| m.get("mode"))
            .and_then(Value::as_u64)
            .and_then(|v| u32::try_from(v).ok())
            .map(|m| m & 0o777)
            .or(self.before_mode)
    }
    fn intact(&self) -> bool {
        self.meta.as_ref().is_some_and(|m| {
            m["managed"] == "magpie-rust"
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
    fn ensure_writable(&self) -> io::Result<()> {
        if self.name == "codex-profile" && self.before.is_some() && self.meta.is_none() {
            return Err(io::Error::other(
                "refusing to overwrite existing magpie-rust.config.toml",
            ));
        }
        if self.before.is_none() {
            return Ok(());
        }
        let meta = fs::symlink_metadata(&self.write_path)?;
        if !meta.is_file() {
            return Err(io::Error::other("refusing a non-file"));
        }
        if meta.permissions().readonly() {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                format!(
                    "{} is read-only; make it writable before modifying client config",
                    self.write_path.display()
                ),
            ));
        }
        fs::OpenOptions::new()
            .write(true)
            .open(&self.write_path)
            .map_err(|err| {
                if err.kind() == io::ErrorKind::PermissionDenied {
                    io::Error::new(
                        io::ErrorKind::PermissionDenied,
                        format!(
                            "{} is not writable; check file permissions before modifying client config",
                            self.write_path.display()
                        ),
                    )
                } else {
                    err
                }
            })?;
        Ok(())
    }
    fn check_codex_profile(&self) -> io::Result<()> {
        if self.name == "codex"
            && self.meta.is_some()
            && self
                .before
                .as_deref()
                .and_then(|b| std::str::from_utf8(b).ok())
                .is_some_and(|s| s.contains("# BEGIN Magpie-Rust managed profile"))
        {
            return Err(io::Error::other(
                "legacy Codex profile detected. Run `magpie-rust disconnect codex` and bind Codex again to create magpie-rust.config.toml",
            ));
        }
        if self.name == "codex-profile" {
            let raw = fs::read_to_string(self.path.with_file_name("config.toml"))?;
            let doc = raw
                .parse::<toml_edit::DocumentMut>()
                .map_err(|_| io::Error::other("invalid Codex TOML"))?;
            if doc.get("profile").and_then(|p| p.as_str()) == Some("magpie-rust")
                || doc
                    .get("profiles")
                    .and_then(|p| p.get("magpie-rust"))
                    .is_some()
            {
                return Err(io::Error::other(
                    "existing legacy Codex profile magpie-rust conflicts with the new profile",
                ));
            }
        }
        Ok(())
    }

    fn plan(&self, connect: bool, addr: SocketAddr) -> io::Result<Option<Vec<u8>>> {
        if connect {
            self.check_codex_profile()?;
        }
        if self.meta.is_some() || self.saved.is_some() {
            if !self.intact() {
                return Err(io::Error::other(
                    "configuration or backup changed; review .magpie-rust.bak and run `magpie-rust doctor` before restoring",
                ));
            }
            if connect && self.meta.as_ref().unwrap()["listen"] != addr.to_string() {
                return Err(io::Error::other(
                    "run `magpie-rust disconnect all` before changing the gateway address",
                ));
            }
            if !connect && self.meta.as_ref().is_some_and(|m| m["existed"] == true) {
                self.ensure_writable()?;
            }
            return Ok((!connect).then(Vec::new));
        }
        if connect {
            self.ensure_writable()?;
        }
        connect
            .then(|| patch(self.name, self.before.as_deref(), addr, None))
            .transpose()
    }
    fn apply_target(&self, addr: SocketAddr, target: Option<&str>) -> io::Result<()> {
        self.check_codex_profile()?;
        self.verify_unchanged()?;
        self.ensure_writable()?;
        if self.meta.is_some() || self.saved.is_some() {
            if !self.intact() {
                return Err(io::Error::other(
                    "configuration or backup changed; review .magpie-rust.bak before restoring",
                ));
            }
            let existed = self.meta.as_ref().unwrap()["existed"] == true;
            let original = self.saved.as_deref().unwrap_or_default();
            let orig_mode = existed.then(|| self.target_mode()).flatten();
            let patched = patch(self.name, existed.then_some(original), addr, target)?;
            let mut meta = json!({
                "managed": "magpie-rust",
                "listen": addr,
                "existed": existed,
                "original": digest(original),
                "installed": digest(&patched),
                "target": target.unwrap_or("passthrough"),
            });
            if let Some(m) = orig_mode {
                meta["mode"] = json!(m);
            }
            write_with_mode(&self.write_path, &patched, false, orig_mode)?;
            write_with_mode(
                &self.marker,
                &serde_json::to_vec(&meta)?,
                false,
                sidecar_mode(orig_mode),
            )?;
            return Ok(());
        }
        let original = self.before.as_deref().unwrap_or_default();
        let orig_mode = self.before_mode;
        let sidecar = sidecar_mode(orig_mode);
        let patched = patch(self.name, self.before.as_deref(), addr, target)?;
        let mut meta = json!({
            "managed": "magpie-rust",
            "listen": addr,
            "existed": self.before.is_some(),
            "original": digest(original),
            "installed": digest(&patched),
            "target": target.unwrap_or("passthrough"),
        });
        if let Some(m) = orig_mode {
            meta["mode"] = json!(m);
        }
        write_with_mode(&self.backup, original, true, sidecar)?;
        if let Err(err) = write_with_mode(&self.marker, &serde_json::to_vec(&meta)?, true, sidecar)
        {
            let _ = fs::remove_file(&self.backup);
            return Err(err);
        }
        if let Err(err) =
            write_with_mode(&self.write_path, &patched, self.before.is_none(), orig_mode)
        {
            let _ = fs::remove_file(&self.marker);
            let _ = fs::remove_file(&self.backup);
            return Err(err);
        }
        Ok(())
    }
    fn apply(&self, connect: bool, data: &[u8], addr: SocketAddr) -> io::Result<()> {
        self.verify_unchanged()?;
        if connect || self.meta.as_ref().is_some_and(|m| m["existed"] == true) {
            self.ensure_writable()?;
        }
        if connect {
            let original = self.before.as_deref().unwrap_or_default();
            let orig_mode = self.before_mode;
            let sidecar = sidecar_mode(orig_mode);
            let mut meta = json!({"managed":"magpie-rust","listen":addr,"existed":self.before.is_some(),"original":digest(original),"installed":digest(data)});
            if let Some(m) = orig_mode {
                meta["mode"] = json!(m);
            }
            write_with_mode(&self.backup, original, true, sidecar)?;
            if let Err(err) =
                write_with_mode(&self.marker, &serde_json::to_vec(&meta)?, true, sidecar)
            {
                let _ = fs::remove_file(&self.backup);
                return Err(err);
            }
            if let Err(err) =
                write_with_mode(&self.write_path, data, self.before.is_none(), orig_mode)
            {
                let _ = fs::remove_file(&self.marker);
                let _ = fs::remove_file(&self.backup);
                return Err(err);
            }
        } else {
            if self.meta.as_ref().unwrap()["existed"] == true {
                write_with_mode(
                    &self.write_path,
                    self.saved.as_ref().unwrap(),
                    false,
                    self.target_mode(),
                )?;
            } else {
                if self.is_symlink {
                    return Err(io::Error::other("refusing to remove a symlink"));
                }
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
    preview: bool,
) -> Result<(), String> {
    let mode = action.as_ref().map(|(_, connect)| *connect);
    let data = report(home, action, clients_only, preview)?;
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
                let restored = data["restored"].as_object();
                for name in order {
                    if clients.contains_key(name) {
                        let did_restore = restored
                            .and_then(|r| r.get(name))
                            .and_then(Value::as_bool)
                            .unwrap_or(true);
                        if did_restore {
                            out.push_str(&format!(
                                "  ✓ {name:<9} disconnected (original config restored)\n"
                            ));
                        } else {
                            out.push_str(&format!("  · {name:<9} not connected (skipped)\n"));
                        }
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
                if let Some(pid) = data["gateway_pid"].as_u64() {
                    out.push_str(&format!("  ✓ Gateway running on {listen} (PID {pid})\n"));
                } else if port_ok {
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
                        let label = u["provider"]
                            .as_str()
                            .map(|p| format!("{p}  {url}"))
                            .unwrap_or_else(|| url.to_owned());
                        let missing_env = u["missing_api_key_env"].as_str();
                        if u["reachable"] == true {
                            let ms = u["connect_ms"]
                                .as_f64()
                                .map(|v| format!(" ({v:.1} ms)"))
                                .unwrap_or_default();
                            if let Some(env_name) = missing_env {
                                out.push_str(&format!(
                                    "  ! {label}{ms} (missing env var {env_name})\n"
                                ));
                            } else {
                                out.push_str(&format!("  ✓ {label}{ms}\n"));
                            }
                        } else {
                            let err = u["error"].as_str().unwrap_or("unreachable");
                            if let Some(env_name) = missing_env {
                                out.push_str(&format!(
                                    "  ✗ {label} ({err}; missing env var {env_name})\n"
                                ));
                            } else {
                                out.push_str(&format!("  ✗ {label} ({err})\n"));
                            }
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

type ClientPaths = [(&'static str, PathBuf); 5];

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
        .unwrap_or_else(|_| "127.0.0.1:8787".into())
        .parse::<SocketAddr>()
        .map_err(|_| "invalid MAGPIE_RUST_LISTEN")?;
    let gemini_dir = var("GEMINI_CONFIG_DIR").unwrap_or_else(|| root.join(".gemini"));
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
        ("gemini", gemini_dir.join("settings.json")),
        ("gemini-env", gemini_dir.join(".env")),
    ];
    Ok((addr, files))
}

fn matches_client(entry_name: &str, client: &str) -> bool {
    client == "all" || entry_name == client || (client == "gemini" && entry_name == "gemini-env")
}

/// Losslessly wires (or re-wires) one agent's config to point at the gateway
/// and select `target` (`<provider>/<model>` or `group/<name>`).
pub fn wire_target(home: Option<PathBuf>, agent: &str, target: &str) -> Result<(), String> {
    wire(home, agent, Some(target))
}

/// Losslessly wires one agent's base URL to the gateway without overriding its
/// model selection (for same-agent subscription passthrough mode).
pub fn wire_passthrough(home: Option<PathBuf>, agent: &str) -> Result<(), String> {
    wire(home, agent, None)
}

fn wire(home: Option<PathBuf>, agent: &str, target: Option<&str>) -> Result<(), String> {
    let lock_home = home.clone();
    let (addr, files) = client_files(home)?;
    if !addr.ip().is_loopback() || addr.port() == 0 {
        return Err("wiring requires a fixed loopback address".into());
    }
    let matched: Vec<_> = files
        .into_iter()
        .filter(|(n, _)| matches_client(n, agent))
        .collect();
    if matched.is_empty() {
        return Err(format!("unknown agent '{agent}'"));
    }
    let mut _locks = Vec::with_capacity(matched.len());
    for (name, path) in &matched {
        _locks.push(
            lock_client_path(lock_home.as_deref(), path).map_err(|e| format!("{name}: {e}"))?,
        );
    }
    for (name, path) in matched {
        let file = File::load(name, path).map_err(|e| format!("{name}: {e}"))?;
        file.apply_target(addr, target)
            .map_err(|e| format!("{name}: {e}"))?;
        if file.name == "codex-profile" {
            println!("Launch: codex --profile magpie-rust");
        }
    }
    Ok(())
}

pub fn report(
    home: Option<PathBuf>,
    action: Option<(Client, bool)>,
    clients_only: bool,
    preview: bool,
) -> Result<Value, String> {
    let lock_home = home.clone();
    let (addr, files) = client_files(home)?;
    let mut report = json!({"clients":{},"listen":addr,"fixes":[]});
    let mut _locks = Vec::new();
    if let Some((client, _)) = &action {
        for (name, path) in &files {
            if matches_client(name, &client.client) {
                _locks.push(
                    lock_client_path(lock_home.as_deref(), path)
                        .map_err(|e| format!("{name}: {e}"))?,
                );
            }
        }
    }
    let mut plans = Vec::new();
    let mut restored_clients = std::collections::BTreeSet::new();
    let mut any_client_connected = false;
    for (name, path) in files {
        if let Some((client, _)) = &action
            && !matches_client(name, &client.client)
        {
            continue;
        }
        let file = File::load(name, path).map_err(|e| format!("{name}: {e}"))?;
        if file.name == "codex-profile" && matches!(action, Some((_, true))) {
            report["launch"] = json!("codex --profile magpie-rust");
        }
        if let Some((_, connect)) = &action {
            if *connect && (!addr.ip().is_loopback() || addr.port() == 0) {
                return Err("connect requires a fixed loopback address".into());
            }
            if let Some(data) = file
                .plan(*connect, addr)
                .map_err(|e| format!("{name}: {e}"))?
            {
                if !*connect {
                    let logical = if name == "gemini-env" { "gemini" } else { name };
                    restored_clients.insert(logical);
                }
                plans.push((file, *connect, data));
            }
            if name != "gemini-env" {
                report["clients"][name] = json!(connect);
            }
        } else if name != "gemini-env" {
            let active = file.intact() && file.meta.as_ref().unwrap()["listen"] == addr.to_string();
            if active {
                any_client_connected = true;
            }
            report["clients"][name] = json!(active);
        }
    }
    for (file, connect, data) in plans {
        file.apply(connect, &data, addr)
            .map_err(|e| format!("{}: {e}", file.name))?;
    }
    if matches!(action, Some((_, false))) {
        let mut restored = serde_json::Map::new();
        if let Some(clients_map) = report["clients"].as_object() {
            for name in clients_map.keys() {
                restored.insert(
                    name.clone(),
                    json!(restored_clients.contains(name.as_str())),
                );
            }
        }
        report["restored"] = Value::Object(restored);
    }
    if action.is_none() && clients_only && !any_client_connected {
        let fixes = report["fixes"].as_array_mut().unwrap();
        fixes.push(json!("magpie-rust setup"));
        fixes.push(json!(
            "magpie-rust claude <provider/model>  # or codex / opencode / gemini"
        ));
    }
    if action.is_none() && !clients_only {
        let registry_result = crate::registry::load();
        let (share_enabled, registry_error) = match &registry_result {
            Ok(reg) => (reg.share.enabled, None),
            Err(err) => (false, Some(err.clone())),
        };
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|e| e.to_string())?;
        let mut port_available = std::net::TcpListener::bind(addr).is_ok();
        let managed_pid = if !port_available || share_enabled {
            runtime.block_on(crate::background::managed_gateway_pid(addr, share_enabled))
        } else {
            None
        };
        if managed_pid.is_some() {
            port_available = false;
        }
        report["port_available"] = json!(port_available);
        report["gateway_running"] = json!(managed_pid.is_some());
        report["gateway_pid"] = json!(managed_pid);
        if let Some(err) = &registry_error {
            report["registry_error"] = json!(err);
            let fix = crate::registry::registry_path().map_or_else(
                || "Fix magpie.json or restore it from a backup".to_owned(),
                |p| format!("Fix {} or restore magpie.json from a backup", p.display()),
            );
            report["fixes"].as_array_mut().unwrap().push(json!(fix));
        }
        if !port_available && managed_pid.is_none() {
            let alt_port = if addr.port() < u16::MAX {
                addr.port() + 1
            } else {
                8788
            };
            report["fixes"].as_array_mut().unwrap().push(json!(format!(
                "magpie-rust down  # or: magpie-rust up --listen 127.0.0.1:{alt_port}"
            )));
        }
        struct DoctorTarget {
            provider: Option<String>,
            url: reqwest::Url,
            api_key_env: Option<(String, bool)>,
        }
        let mut targets: Vec<DoctorTarget> = Vec::new();
        let mut missing_env_vars: Vec<String> = Vec::new();
        let mut first_target_hint: Option<String> = None;
        if !preview && let Ok(reg) = &registry_result {
            let mut enabled: Vec<&crate::registry::Provider> =
                reg.providers.values().filter(|p| p.enabled).collect();
            enabled.sort_by(|a, b| {
                a.priority
                    .cmp(&b.priority)
                    .then_with(|| a.name.cmp(&b.name))
            });
            for p in enabled {
                if first_target_hint.is_none() {
                    first_target_hint = Some(match p.models.first() {
                        Some(model) => format!("{}/{model}", p.name),
                        None => format!("{}/<model>", p.name),
                    });
                }
                let api_key_env_info = if p.auth == crate::registry::AuthMode::ApiKey {
                    p.api_key_env
                        .as_deref()
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .map(|env_name| {
                            let is_set = env::var(env_name)
                                .ok()
                                .is_some_and(|v| !v.trim().is_empty());
                            if !is_set && !missing_env_vars.iter().any(|v| v == env_name) {
                                missing_env_vars.push(env_name.to_owned());
                            }
                            (env_name.to_owned(), is_set)
                        })
                } else {
                    None
                };
                if let Some(url) = p.parsed_url() {
                    targets.push(DoctorTarget {
                        provider: Some(p.name.clone()),
                        url,
                        api_key_env: api_key_env_info,
                    });
                }
            }
        }
        if let Ok(Cli {
            command: Command::Serve(config),
            ..
        }) = Cli::try_parse_from(["magpie-rust", "serve"])
        {
            for url in config.targets(None) {
                if !targets.iter().any(|existing| &existing.url == url) {
                    targets.push(DoctorTarget {
                        provider: None,
                        url: url.clone(),
                        api_key_env: None,
                    });
                }
            }
        }
        if !missing_env_vars.is_empty() {
            report["missing_api_key_envs"] = json!(missing_env_vars);
        }
        if !targets.is_empty() {
            let checks = runtime.block_on(async {
                futures_util::future::join_all(targets.into_iter().map(|target| async move {
                    let mut value = status::probe(&target.url).await;
                    value["url"] = json!(target.url.as_str());
                    if let Some(name) = target.provider {
                        value["provider"] = json!(name);
                    }
                    if let Some((env_name, is_set)) = target.api_key_env {
                        value["api_key_env"] = json!(env_name);
                        value["api_key_env_set"] = json!(is_set);
                        if !is_set {
                            value["missing_api_key_env"] = json!(env_name);
                        }
                    }
                    value
                }))
                .await
            });
            for env_name in &missing_env_vars {
                report["fixes"]
                    .as_array_mut()
                    .unwrap()
                    .push(json!(format!("export {env_name}=<your-api-key>")));
            }
            if checks.iter().any(|v| v["reachable"] == false) {
                report["fixes"].as_array_mut().unwrap().push(json!(
                    "Check unreachable upstream URL or network connectivity"
                ));
            }
            if !any_client_connected {
                let target_hint = first_target_hint.as_deref().unwrap_or("<provider/model>");
                report["fixes"].as_array_mut().unwrap().push(json!(format!(
                    "magpie-rust claude {target_hint}  # or codex / opencode / gemini"
                )));
            }
            if managed_pid.is_none() && port_available {
                report["fixes"]
                    .as_array_mut()
                    .unwrap()
                    .push(json!("magpie-rust up"));
            }
            report["upstreams"] = json!(checks);
            report["configured"] = json!(true);
        } else {
            report["configured"] = json!(false);
            if registry_error.is_none() {
                report["fixes"]
                    .as_array_mut()
                    .unwrap()
                    .push(json!("magpie-rust setup"));
                report["fixes"].as_array_mut().unwrap().push(json!(
                    "magpie-rust provider add deepseek --api-key-env DEEPSEEK_API_KEY"
                ));
            }
        }
    }
    Ok(report)
}
