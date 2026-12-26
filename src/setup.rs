//! First-run setup: the config file (`magpie-rust.env`) and `magpie-rust init`.

use std::{
    fs,
    io::{self, Write},
    net::SocketAddr,
    path::{Path, PathBuf},
};

use clap::Args;
use reqwest::Url;

/// Settings the config file may contain. Anything else is a typo and is rejected.
/// `KEY`, `VALUE` pairs read from the config file.
pub type Settings = Vec<(String, String)>;

pub const ROUTE_KEYS: &[&str] = &[
    "MAGPIE_RUST_UPSTREAM",
    "MAGPIE_RUST_ANTHROPIC_UPSTREAM",
    "MAGPIE_RUST_OPENAI_UPSTREAM",
    "MAGPIE_RUST_FALLBACK_UPSTREAMS",
];

pub const KEYS: &[&str] = &[
    "MAGPIE_RUST_LISTEN",
    "MAGPIE_RUST_UPSTREAM",
    "MAGPIE_RUST_ANTHROPIC_UPSTREAM",
    "MAGPIE_RUST_OPENAI_UPSTREAM",
    "MAGPIE_RUST_FALLBACK_UPSTREAMS",
    "MAGPIE_RUST_MAX_REQUEST_BYTES",
    "MAGPIE_RUST_MAX_TASK_REQUESTS",
    "MAGPIE_RUST_MAX_TASK_INPUT_BYTES",
    "MAGPIE_RUST_DUPLICATE_WINDOW_MS",
    "MAGPIE_RUST_MAX_IDENTICAL_REQUESTS",
    "MAGPIE_RUST_SHARED_IDEMPOTENCY",
    "MAGPIE_RUST_FAILOVER_ON_5XX",
    "MAGPIE_RUST_MAX_ATTEMPTS",
    "MAGPIE_RUST_RETRIES",
    "MAGPIE_RUST_SESSION_TTL_SECS",
    "MAGPIE_RUST_SESSION_MAX_ENTRIES",
    "MAGPIE_RUST_PERSIST_SESSIONS",
    "MAGPIE_RUST_SESSION_STORE_PATH",
    "MAGPIE_RUST_PRIVACY",
    "MAGPIE_RUST_SHARE",
    "MAGPIE_RUST_REQUIRE_KEY_LOCAL",
];

pub use crate::paths::config_path;

/// Returns the canonical `MAGPIE_RUST_*` name for either a canonical or migrated legacy key.
pub fn canonical_key(key: &str) -> &str {
    crate::legacy::canonicalize_key(key).unwrap_or(key)
}

/// Returns true if the canonical `MAGPIE_RUST_*` environment variable is already set.
pub fn env_is_set(key: &str) -> bool {
    std::env::var_os(canonical_key(key)).is_some()
}

/// Parses `KEY=VALUE` lines. Blank lines and `#` comments are skipped, and a
/// value may be wrapped in single or double quotes.
pub fn parse(text: &str) -> Result<Settings, String> {
    let mut settings = Vec::new();
    for (number, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let line = line.strip_prefix("export ").unwrap_or(line);
        let Some((key, value)) = line.split_once('=') else {
            return Err(format!("line {}: expected KEY=VALUE", number + 1));
        };
        let key = key.trim();
        let canonical = canonical_key(key);
        if !KEYS.contains(&canonical) {
            return Err(format!(
                "line {}: unknown setting {key}. Valid settings: {}",
                number + 1,
                KEYS.join(", ")
            ));
        }
        let value = value.trim();
        let value = [('"', '"'), ('\'', '\'')]
            .iter()
            .find_map(|(open, close)| value.strip_prefix(*open)?.strip_suffix(*close))
            .unwrap_or(value);
        settings.push((canonical.to_owned(), value.to_owned()));
    }
    Ok(settings)
}

/// Reads the config file, if there is one, for settings the environment does
/// not already set. Command-line flags still take precedence over both.
pub fn load() -> Result<Option<(PathBuf, Settings)>, String> {
    let Some(path) = config_path() else {
        return Ok(None);
    };
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(err) => return Err(format!("cannot read {}: {err}", path.display())),
    };
    let settings = parse(&text).map_err(|err| format!("{}: {err}", path.display()))?;
    let unset = settings
        .into_iter()
        .filter(|(key, _)| !env_is_set(key))
        .collect();
    Ok(Some((path, unset)))
}

#[derive(Args)]
pub struct Init {
    /// Base URL of the OpenAI- or Anthropic-compatible API to forward to,
    /// without the /v1 suffix (for example http://127.0.0.1:8080).
    #[arg(long, value_parser = crate::upstream_url)]
    upstream: Url,
    #[command(flatten)]
    routes: crate::routes::Routes,
    /// Address Magpie-Rust will listen on. Clients are configured to use it.
    #[arg(long, default_value = "127.0.0.1:8787")]
    listen: SocketAddr,
    /// Model name written into the Codex and OpenCode snippets. It must be a
    /// model your upstream serves.
    #[arg(long, default_value = "gpt-5.5")]
    model: String,
    /// Overwrite files that already exist.
    #[arg(long)]
    force: bool,
}

pub fn init(args: Init) -> Result<(), String> {
    let path = config_path().ok_or(
        "cannot find a config directory: set HOME, XDG_CONFIG_HOME, or MAGPIE_RUST_CONFIG",
    )?;
    let dir = path
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."));
    let base = format!("http://{}", args.listen);
    let upstream = args.upstream.as_str().trim_end_matches('/');
    let model = &args.model;
    if model.is_empty() || model.contains(['"', '\\', '\n']) {
        return Err("--model must be a plain model name".into());
    }
    let files = [
        (
            path.clone(),
            format!(
                "# Magpie-Rust settings, read by `magpie-rust serve`. Environment variables and
# command-line flags override these. See `magpie-rust serve --help`.
MAGPIE_RUST_UPSTREAM={upstream}
MAGPIE_RUST_LISTEN={listen}
{routes}# MAGPIE_RUST_MAX_REQUEST_BYTES=1048576
# MAGPIE_RUST_MAX_TASK_REQUESTS=32
# MAGPIE_RUST_MAX_TASK_INPUT_BYTES=8388608
# MAGPIE_RUST_DUPLICATE_WINDOW_MS=2000
# MAGPIE_RUST_MAX_IDENTICAL_REQUESTS=3
# MAGPIE_RUST_MAX_ATTEMPTS=1
# MAGPIE_RUST_RETRIES=0
",
                routes = args.routes.settings(),
                listen = args.listen
            ),
        ),
        (
            dir.join("codex.config.toml"),
            format!(
                "# Codex profile. Install with:
#   cp codex.config.toml \"${{CODEX_HOME:-$HOME/.codex}}/magpie-rust.config.toml\"
# then run `codex --profile magpie-rust`. The key comes from $OPENAI_API_KEY.
model = \"{model}\"
model_provider = \"magpie-rust\"

[model_providers.magpie-rust]
name = \"Magpie-Rust\"
base_url = \"{base}/v1\"
env_key = \"OPENAI_API_KEY\"
wire_api = \"responses\"
"
            ),
        ),
        (
            dir.join("opencode.json"),
            format!(
                r#"{{
  "$schema": "https://opencode.ai/config.json",
  "provider": {{
    "magpie-rust": {{
      "npm": "@ai-sdk/openai-compatible",
      "name": "Magpie-Rust",
      "options": {{
        "baseURL": "{base}/v1",
        "apiKey": "{{env:OPENAI_API_KEY}}"
      }},
      "models": {{
        "{model}": {{ "name": "{model}" }}
      }}
    }}
  }},
  "model": "magpie-rust/{model}"
}}
"#
            ),
        ),
    ];
    if !args.force
        && let Some((existing, _)) = files.iter().find(|(file, _)| file.exists())
    {
        return Err(format!(
            "{} already exists. Pass --force to overwrite it.",
            existing.display()
        ));
    }
    for (file, _) in &files {
        crate::paths::resolve_for_write(file)
            .map_err(|err| format!("cannot write {}: {err}", file.display()))?;
    }
    for (file, text) in &files {
        crate::clients::write(file, text.as_bytes(), !args.force)
            .map_err(|err| format!("cannot write {}: {err}", file.display()))?;
    }
    let dir = dir.display();
    let mut out = io::stdout().lock();
    let _ = write!(
        out,
        "Wrote {path}
      {dir}/codex.config.toml
      {dir}/opencode.json

Next:
  1. magpie-rust serve             # reads {path}
  2. Point a client at {base}:
     Claude Code:  ANTHROPIC_BASE_URL={base} claude
     Codex:        cp {dir}/codex.config.toml \"${{CODEX_HOME:-$HOME/.codex}}/magpie-rust.config.toml\"
                   codex --profile magpie-rust
     OpenCode:     OPENCODE_CONFIG={dir}/opencode.json opencode
  3. curl {base}/healthz
",
        path = path.display()
    );
    Ok(())
}

pub fn configure(upstream: Url, routes: crate::routes::Routes) -> Result<(), String> {
    let path = config_path().ok_or(
        "missing config path. Set HOME or MAGPIE_RUST_CONFIG, or run `magpie-rust setup`.",
    )?;
    let text = fs::read_to_string(&path).map_err(|e| {
        format!(
            "cannot read {}: {e}. Run `magpie-rust setup` or `magpie-rust init --upstream <URL>` first.",
            path.display()
        )
    })?;
    let mut lines = String::new();
    for line in text.lines() {
        let parsed = parse(line)?;
        if !parsed
            .iter()
            .any(|(key, _)| ROUTE_KEYS.contains(&key.as_str()))
        {
            lines.push_str(line);
            lines.push('\n');
        }
    }
    lines.push_str(&format!(
        "MAGPIE_RUST_UPSTREAM={upstream}\n{}",
        routes.settings()
    ));
    crate::clients::write(&path, lines.as_bytes(), false).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::parse;

    #[test]
    fn parses_comments_quotes_and_export() {
        let settings = parse(
            "# comment\n\nexport MAGPIE_RUST_UPSTREAM=\"http://127.0.0.1:8080\"\nMAGPIE_RUST_RETRIES = '2'\n",
        )
        .unwrap();
        assert_eq!(
            settings,
            [
                (
                    "MAGPIE_RUST_UPSTREAM".into(),
                    "http://127.0.0.1:8080".into()
                ),
                ("MAGPIE_RUST_RETRIES".into(), "2".into()),
            ]
        );
    }

    #[test]
    fn rejects_unknown_keys_and_bad_lines() {
        let err = parse("MAGPIE_RUST_UPSTREM=http://x\n").unwrap_err();
        assert!(
            err.contains("line 1: unknown setting MAGPIE_RUST_UPSTREM"),
            "{err}"
        );
        assert!(parse("just text\n").unwrap_err().contains("KEY=VALUE"));
    }
}
