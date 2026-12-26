//! Reads and writes the same `magpie-rust.env` file as `magpie-rust init`.

use std::{collections::BTreeMap, fs, path::Path};

use serde::{Deserialize, Serialize};

/// Budget and retry settings the Settings tab edits, with Magpie-Rust's defaults.
pub const SETTINGS: &[(&str, &str, u64)] = &[
    (
        "max_request_bytes",
        "MAGPIE_RUST_MAX_REQUEST_BYTES",
        1_048_576,
    ),
    ("max_task_requests", "MAGPIE_RUST_MAX_TASK_REQUESTS", 32),
    (
        "max_task_input_bytes",
        "MAGPIE_RUST_MAX_TASK_INPUT_BYTES",
        8_388_608,
    ),
    (
        "duplicate_window_ms",
        "MAGPIE_RUST_DUPLICATE_WINDOW_MS",
        2_000,
    ),
    (
        "max_identical_requests",
        "MAGPIE_RUST_MAX_IDENTICAL_REQUESTS",
        3,
    ),
    ("max_attempts", "MAGPIE_RUST_MAX_ATTEMPTS", 1),
    ("retries", "MAGPIE_RUST_RETRIES", 0),
];

#[derive(Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Setup {
    pub configured: bool,
    pub upstream: String,
    pub listen: String,
    pub model: String,
    pub config_dir: String,
    #[serde(default)]
    pub app_version: String,
    pub routes: BTreeMap<String, String>,
    pub settings: BTreeMap<String, u64>,
}

#[derive(Debug, Deserialize)]
pub struct SetupInput {
    pub upstream: String,
    pub listen: String,
    pub model: String,
}

#[path = "../../../src/paths.rs"]
mod paths;
pub use paths::config_path;

fn parse(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .filter_map(|line| line.strip_prefix("export ").unwrap_or(line).split_once('='))
        .map(|(key, value)| {
            let value = value.trim();
            let value = value
                .strip_prefix('"')
                .and_then(|v| v.strip_suffix('"'))
                .or_else(|| value.strip_prefix('\'').and_then(|v| v.strip_suffix('\'')))
                .unwrap_or(value);
            (key.trim().to_owned(), value.to_owned())
        })
        .collect()
}

/// Model name stored in the Codex snippet `magpie-rust init` wrote, if any.
fn model_from(dir: &Path) -> Option<String> {
    let text = fs::read_to_string(dir.join("codex.config.toml")).ok()?;
    text.lines()
        .find_map(|line| line.trim().strip_prefix("model = \""))
        .and_then(|rest| rest.strip_suffix('"'))
        .map(str::to_owned)
}

/// Fallback primary provider from `magpie.json` (written by `magpie-rust setup` / `provider add`),
/// matching `src/registry.rs::primary_provider()` priority ordering.
fn registry_primary(dir: &Path) -> Option<(String, Option<String>)> {
    let text = fs::read_to_string(dir.join("magpie.json")).ok()?;
    let doc: serde_json::Value = serde_json::from_str(&text).ok()?;
    let providers = doc.get("providers")?.as_object()?;
    let mut enabled: Vec<(u64, &str, &str, Option<&str>)> = providers
        .values()
        .filter(|p| p.get("enabled").and_then(|v| v.as_bool()).unwrap_or(true))
        .filter_map(|p| {
            let name = p.get("name")?.as_str()?;
            let url = p.get("base_url")?.as_str()?;
            if url.trim().is_empty() {
                return None;
            }
            let priority = p.get("priority").and_then(|v| v.as_u64()).unwrap_or(100);
            let model = p
                .get("models")
                .and_then(|m| m.as_array())
                .and_then(|a| a.first())
                .and_then(|m| m.as_str());
            Some((priority, name, url, model))
        })
        .collect();
    enabled.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(b.1)));
    enabled
        .first()
        .map(|(_, _, url, model)| ((*url).to_owned(), model.map(str::to_owned)))
}

pub fn load(path: &Path) -> Setup {
    let dir = path.parent().unwrap_or(Path::new("."));
    let values = fs::read_to_string(path)
        .map(|text| parse(&text))
        .unwrap_or_default();
    let registry_fallback = (!values.contains_key("MAGPIE_RUST_UPSTREAM"))
        .then(|| registry_primary(dir))
        .flatten();
    let settings = SETTINGS
        .iter()
        .map(|(name, key, default)| {
            let value = values
                .get(*key)
                .and_then(|v| v.parse().ok())
                .unwrap_or(*default);
            ((*name).to_owned(), value)
        })
        .collect();
    let upstream = values
        .get("MAGPIE_RUST_UPSTREAM")
        .cloned()
        .or_else(|| registry_fallback.as_ref().map(|(u, _)| u.clone()))
        .unwrap_or_default();
    let configured = !upstream.is_empty();
    Setup {
        routes: [
            ("openai-upstream", "MAGPIE_RUST_OPENAI_UPSTREAM"),
            ("anthropic-upstream", "MAGPIE_RUST_ANTHROPIC_UPSTREAM"),
            ("fallback", "MAGPIE_RUST_FALLBACK_UPSTREAMS"),
        ]
        .into_iter()
        .map(|(k, v)| (k.into(), values.get(v).cloned().unwrap_or_default()))
        .collect(),
        configured,
        upstream,
        listen: values
            .get("MAGPIE_RUST_LISTEN")
            .cloned()
            .unwrap_or_else(|| "127.0.0.1:8787".into()),
        model: model_from(dir)
            .or_else(|| registry_fallback.and_then(|(_, m)| m))
            .unwrap_or_else(|| "gpt-5.5".into()),
        config_dir: dir.display().to_string(),
        app_version: env!("CARGO_PKG_VERSION").to_owned(),
        settings,
    }
}

/// Rewrites budget settings in `magpie-rust.env`, keeping other lines and comments.
/// Creates `magpie-rust.env` if only `magpie.json` exists.
pub fn save_settings(path: &Path, settings: &BTreeMap<String, u64>) -> Result<(), String> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(err) => return Err(format!("cannot read {}: {err}", path.display())),
    };
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|err| format!("cannot create {}: {err}", parent.display()))?;
    }
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    for (name, key, _) in SETTINGS {
        let Some(value) = settings.get(*name) else {
            continue;
        };
        let line = format!("{key}={value}");
        let existing = lines.iter().position(|l| {
            let l = l.trim_start_matches('#').trim();
            l.strip_prefix(key)
                .is_some_and(|rest| rest.trim_start().starts_with('='))
        });
        match existing {
            Some(index) => lines[index] = line,
            None => lines.push(line),
        }
    }
    let mut out = lines.join("\n");
    out.push('\n');
    paths::write_atomic(path, out.as_bytes(), false, None)
        .map_err(|err| format!("cannot write {}: {err}", path.display()))
}

pub fn validate_listen(listen: &str) -> Result<(), String> {
    let addr: std::net::SocketAddr = listen
        .parse()
        .map_err(|_| format!("{listen} is not an address like 127.0.0.1:8787"))?;
    if !addr.ip().is_loopback() {
        return Err("Magpie-Rust Desktop only listens on 127.0.0.1 or ::1".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_defaults_and_values_written_by_magpie_rust_init() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("magpie-rust.env");
        assert!(!load(&path).configured);
        fs::write(
            &path,
            "# comment\nMAGPIE_RUST_UPSTREAM=http://127.0.0.1:8080\nMAGPIE_RUST_LISTEN=127.0.0.1:9000\n# MAGPIE_RUST_MAX_TASK_REQUESTS=32\nMAGPIE_RUST_RETRIES='2'\n",
        )
        .unwrap();
        fs::write(
            dir.path().join("codex.config.toml"),
            "model = \"mock-model\"\n",
        )
        .unwrap();
        let setup = load(&path);
        assert!(setup.configured);
        assert_eq!(setup.upstream, "http://127.0.0.1:8080");
        assert_eq!(setup.listen, "127.0.0.1:9000");
        assert_eq!(setup.model, "mock-model");
        assert_eq!(setup.settings["retries"], 2);
        assert_eq!(setup.settings["max_task_requests"], 32);
    }

    #[test]
    fn save_settings_replaces_commented_and_existing_lines() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("magpie-rust.env");
        let target = dir.path().join("settings");
        fs::write(&target, "# keep me\nMAGPIE_RUST_UPSTREAM=http://x\n# MAGPIE_RUST_MAX_TASK_REQUESTS=32\nMAGPIE_RUST_RETRIES=0\n").unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink("settings", &path).unwrap();
        #[cfg(not(unix))]
        fs::rename(&target, &path).unwrap();
        let settings = BTreeMap::from([
            ("max_task_requests".to_owned(), 8),
            ("retries".to_owned(), 2),
            ("duplicate_window_ms".to_owned(), 0),
        ]);
        save_settings(&path, &settings).unwrap();
        #[cfg(unix)]
        assert!(path.is_symlink());
        let text = fs::read_to_string(&path).unwrap();
        assert!(text.contains(
            "# keep me\nMAGPIE_RUST_UPSTREAM=http://x\nMAGPIE_RUST_MAX_TASK_REQUESTS=8\nMAGPIE_RUST_RETRIES=2\n"
        ));
        assert!(text.contains("MAGPIE_RUST_DUPLICATE_WINDOW_MS=0"));
        assert_eq!(load(&path).settings["max_task_requests"], 8);
    }

    #[test]
    fn listen_must_be_loopback() {
        assert!(validate_listen("127.0.0.1:8787").is_ok());
        assert!(validate_listen("[::1]:8787").is_ok());
        assert!(validate_listen("0.0.0.0:8787").is_err());
        assert!(validate_listen("localhost").is_err());
    }
}
