//! Backward-compatibility migration layer for pre-v0.8.0 (`kestrel`) installations.
//!
//! This is the sole module in the codebase that knows about legacy `kestrel`
//! environment variables, config directories, backup/marker files, headers,
//! gate files, and model prefixes. On first run it automatically migrates
//! legacy state to `magpie-rust` paths and prints a single-line notice to stderr.

use std::{
    env, fs, io,
    path::{Path, PathBuf},
};

use serde_json::Value;

pub const LEGACY_TASK_HEADER: &str = "x-kestrel-task-id";
pub const LEGACY_AGENT_HEADER: &str = "x-kestrel-agent";
pub const LEGACY_STATUS_ROUTE: &str = "/kestrel/status";

/// Pairs of `(canonical MAGPIE_RUST_*, legacy KESTREL_*)` environment variables.
pub const ENV_ALIASES: &[(&str, &str)] = &[
    ("MAGPIE_RUST_HOME", "KESTREL_HOME"),
    ("MAGPIE_RUST_CONFIG", "KESTREL_CONFIG"),
    ("MAGPIE_RUST_LISTEN", "KESTREL_LISTEN"),
    ("MAGPIE_RUST_UPSTREAM", "KESTREL_UPSTREAM"),
    (
        "MAGPIE_RUST_ANTHROPIC_UPSTREAM",
        "KESTREL_ANTHROPIC_UPSTREAM",
    ),
    ("MAGPIE_RUST_OPENAI_UPSTREAM", "KESTREL_OPENAI_UPSTREAM"),
    (
        "MAGPIE_RUST_FALLBACK_UPSTREAMS",
        "KESTREL_FALLBACK_UPSTREAMS",
    ),
    ("MAGPIE_RUST_MAX_REQUEST_BYTES", "KESTREL_MAX_REQUEST_BYTES"),
    ("MAGPIE_RUST_MAX_TASK_REQUESTS", "KESTREL_MAX_TASK_REQUESTS"),
    (
        "MAGPIE_RUST_MAX_TASK_INPUT_BYTES",
        "KESTREL_MAX_TASK_INPUT_BYTES",
    ),
    (
        "MAGPIE_RUST_DUPLICATE_WINDOW_MS",
        "KESTREL_DUPLICATE_WINDOW_MS",
    ),
    (
        "MAGPIE_RUST_MAX_IDENTICAL_REQUESTS",
        "KESTREL_MAX_IDENTICAL_REQUESTS",
    ),
    (
        "MAGPIE_RUST_SHARED_IDEMPOTENCY",
        "KESTREL_SHARED_IDEMPOTENCY",
    ),
    ("MAGPIE_RUST_FAILOVER_ON_5XX", "KESTREL_FAILOVER_ON_5XX"),
    ("MAGPIE_RUST_MAX_ATTEMPTS", "KESTREL_MAX_ATTEMPTS"),
    ("MAGPIE_RUST_RETRIES", "KESTREL_RETRIES"),
    ("MAGPIE_RUST_ANTHROPIC_API_KEY", "KESTREL_ANTHROPIC_API_KEY"),
    ("MAGPIE_RUST_OPENAI_API_KEY", "KESTREL_OPENAI_API_KEY"),
    ("MAGPIE_RUST_SESSION_TTL_SECS", "KESTREL_SESSION_TTL_SECS"),
    (
        "MAGPIE_RUST_SESSION_MAX_ENTRIES",
        "KESTREL_SESSION_MAX_ENTRIES",
    ),
    ("MAGPIE_RUST_PERSIST_SESSIONS", "KESTREL_PERSIST_SESSIONS"),
    (
        "MAGPIE_RUST_SESSION_STORE_PATH",
        "KESTREL_SESSION_STORE_PATH",
    ),
];

pub const LEGACY_ROUTE_KEYS: &[&str] = &[
    "KESTREL_UPSTREAM",
    "KESTREL_ANTHROPIC_UPSTREAM",
    "KESTREL_OPENAI_UPSTREAM",
    "KESTREL_FALLBACK_UPSTREAMS",
];

/// Translates a legacy `KESTREL_*` setting key to its canonical `MAGPIE_RUST_*` name.
pub fn canonicalize_key(key: &str) -> Option<&'static str> {
    ENV_ALIASES
        .iter()
        .find_map(|(new_key, legacy_key)| (key == *legacy_key).then_some(*new_key))
}

/// Strips a legacy `kestrel/` model prefix from older OpenCode configs.
pub fn strip_model_prefix(model: &str) -> Option<&str> {
    model.strip_prefix("kestrel/")
}

/// Returns true if a provider/group/profile name collides with the legacy name.
pub fn is_legacy_reserved_name(name: &str) -> bool {
    name == "kestrel"
}

/// Propagates any set `KESTREL_*` environment variables into unset `MAGPIE_RUST_*`
/// variables. Must be called before spawning any threads.
///
/// # Safety
/// Must be called on the main thread before any background threads are spawned.
pub unsafe fn migrate_env_vars() {
    let mut migrated = Vec::new();
    for (new_key, legacy_key) in ENV_ALIASES {
        if env::var_os(new_key).is_none()
            && let Some(val) = env::var_os(legacy_key).filter(|v| !v.is_empty())
        {
            // SAFETY: caller guarantees single-threaded startup before runtime creation.
            unsafe { env::set_var(new_key, val) };
            migrated.push(*legacy_key);
        }
    }
    if !migrated.is_empty() {
        crate::paths::write_stderr_line(format_args!(
            "magpie-rust: migrated from legacy environment variables ({}) -> MAGPIE_RUST_*",
            migrated.join(", ")
        ));
    }
}

/// Migrates a legacy `<base>/kestrel/` configuration directory to
/// `<base>/magpie-rust/` if the legacy directory exists and the new directory
/// does not yet exist.
pub fn migrate_config_dir(base: &Path) {
    let legacy_dir = base.join("kestrel");
    let new_dir = base.join("magpie-rust");
    if !legacy_dir.is_dir() || new_dir.exists() {
        return;
    }
    if fs::create_dir_all(&new_dir).is_err() {
        return;
    }
    let Ok(entries) = fs::read_dir(&legacy_dir) else {
        return;
    };
    let mut copied_any = false;
    for entry in entries.flatten() {
        let src = entry.path();
        if !src.is_file() {
            continue;
        }
        let Some(name) = src.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if name == "kestrel.env" {
            if let Ok(text) = fs::read_to_string(&src) {
                let converted = rewrite_legacy_env_file(&text);
                if fs::write(new_dir.join("magpie-rust.env"), converted).is_ok() {
                    copied_any = true;
                }
            }
        } else if name == "kestrel.gate" {
            if fs::copy(&src, new_dir.join("magpie-rust.gate")).is_ok() {
                copied_any = true;
            }
        } else if !name.ends_with(".pid")
            && !name.ends_with(".lock")
            && !name.ends_with(".running")
            && !name.ends_with(".log")
            && fs::copy(&src, new_dir.join(name)).is_ok()
        {
            copied_any = true;
        }
    }
    if copied_any {
        crate::paths::write_stderr_line(format_args!(
            "magpie-rust: migrated from legacy config ({} -> {})",
            legacy_dir.display(),
            new_dir.display()
        ));
    }
}

/// Migrates the default user config directory if `MAGPIE_RUST_CONFIG` is not explicitly set.
pub fn migrate_default_config_dir() {
    if env::var_os("MAGPIE_RUST_CONFIG").is_some_and(|v| !v.is_empty()) {
        return;
    }
    let get = |key: &str| {
        env::var_os(key)
            .filter(|s| !s.is_empty())
            .map(PathBuf::from)
    };
    let base = get("XDG_CONFIG_HOME")
        .or_else(|| get("HOME").map(|p| p.join(".config")))
        .or_else(|| if cfg!(windows) { get("APPDATA") } else { None })
        .or_else(|| get("USERPROFILE").map(|p| p.join(".config")));
    if let Some(base) = base {
        migrate_config_dir(&base);
    }
}

/// Rewrites `KESTREL_*` keys in a legacy `kestrel.env` file to `MAGPIE_RUST_*`.
pub fn rewrite_legacy_env_file(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for line in text.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("# ") {
            if let Some((key, val)) = rest.split_once('=')
                && let Some(canonical) = canonicalize_key(key.trim())
            {
                out.push_str("# ");
                out.push_str(canonical);
                out.push('=');
                out.push_str(val);
                out.push('\n');
                continue;
            }
        } else if !trimmed.starts_with('#') {
            let (prefix, body) = match trimmed.strip_prefix("export ") {
                Some(r) => ("export ", r),
                None => ("", trimmed),
            };
            if let Some((key, val)) = body.split_once('=')
                && let Some(canonical) = canonicalize_key(key.trim())
            {
                out.push_str(prefix);
                out.push_str(canonical);
                out.push('=');
                out.push_str(val);
                out.push('\n');
                continue;
            }
        }
        out.push_str(line);
        out.push('\n');
    }
    out
}

/// Migrates legacy `<path>.kestrel.bak` and `<path>.kestrel.json` sidecar backup
/// files to `<path>.magpie-rust.bak` and `<path>.magpie-rust.json`, preserving
/// exact original bytes and hashes so `disconnect` restores byte-for-byte.
pub fn migrate_client_backup(path: &Path) -> io::Result<bool> {
    let suffix = |s: &str| {
        let mut p = path.as_os_str().to_owned();
        p.push(s);
        PathBuf::from(p)
    };
    let new_backup = suffix(".magpie-rust.bak");
    let new_marker = suffix(".magpie-rust.json");
    if new_backup.exists() || new_marker.exists() {
        return Ok(false);
    }
    let legacy_backup = suffix(".kestrel.bak");
    let legacy_marker = suffix(".kestrel.json");
    let has_bak = legacy_backup.symlink_metadata().is_ok_and(|m| m.is_file());
    let has_meta = legacy_marker.symlink_metadata().is_ok_and(|m| m.is_file());
    if !has_bak && !has_meta {
        return Ok(false);
    }
    if has_bak {
        let bytes = fs::read(&legacy_backup)?;
        crate::clients::write(&new_backup, &bytes, false)?;
    }
    if has_meta {
        let bytes = fs::read(&legacy_marker)?;
        let out_bytes = match serde_json::from_slice::<Value>(&bytes) {
            Ok(mut val) => {
                if val.get("managed").and_then(Value::as_str) == Some("kestrel") {
                    val["managed"] = Value::String("magpie-rust".to_owned());
                }
                serde_json::to_vec(&val)?
            }
            Err(_) => bytes,
        };
        crate::clients::write(&new_marker, &out_bytes, false)?;
    }
    if has_bak {
        let _ = fs::remove_file(&legacy_backup);
    }
    if has_meta {
        let _ = fs::remove_file(&legacy_marker);
    }
    crate::paths::write_stderr_line(format_args!(
        "magpie-rust: migrated from legacy backup for {} (.kestrel.bak -> .magpie-rust.bak)",
        path.display()
    ));
    Ok(true)
}

/// Reads legacy `kestrel.gate` when `magpie-rust.gate` does not yet exist.
pub fn read_legacy_gate(dir: &Path) -> Option<String> {
    fs::read_to_string(dir.join("kestrel.gate")).ok()
}
