mod background;
mod bridge;
mod clients;
mod dashboard_html;
mod decompress;
mod gate;
mod gemini;
mod import;
mod ledger;
mod legacy;
mod oauth;
mod observability;
mod paths;
mod pricing;
mod privacy;
mod registry;
mod routes;
mod sessions;
mod setup;
mod share;
mod sse;
mod status;
mod task;
mod update;
mod upstream_quota;
mod usage;
mod wizard;

use std::{
    collections::HashMap,
    error::Error,
    net::SocketAddr,
    process::ExitCode,
    sync::{Arc, Mutex},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use axum::{
    Json, Router,
    body::{Body, Bytes, to_bytes},
    extract::{Request, State},
    http::{HeaderMap, HeaderValue, Method, StatusCode, header},
    response::{IntoResponse, Response},
    routing::get,
};
use clap::{Args, CommandFactory, FromArgMatches, Parser, Subcommand, error::ErrorKind};
use futures_util::{Stream, StreamExt, pin_mut};
use http_body_util::LengthLimitError;
use reqwest::Url;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

const QUICK_START: &str = "\
Quick start:
  magpie-rust setup
  magpie-rust provider add deepseek --api-key-env DEEPSEEK_API_KEY
  magpie-rust group add opus-pool models=anthropic/claude-opus-5-5,deepseek/deepseek-v4 routing=failover
  magpie-rust claude group/opus-pool
  magpie-rust up && magpie-rust doctor && magpie-rust quota

Settings come from flags, then MAGPIE_RUST_* environment variables, then
the config file (MAGPIE_RUST_CONFIG, default ~/.config/magpie-rust/magpie-rust.env).";

const MAIN_HELP_TEMPLATE: &str = "\
{about-with-newline}
Usage: {usage}

Start:
  setup          Interactive first-run wizard (provider, agent, start, smoke test)
  import-magpie  Import providers, key pools, quotaGroups, and OAuth logins from original Magpie
  auth           Import and inspect official subscription OAuth accounts (Codex / Claude / Gemini)
  up             Start the configured gateway in the background
  down           Stop the managed gateway

Routing:
  provider    Manage named upstream providers and multi-account pools
  group       Manage failover, round-robin, usage, and pace routing groups
  claude      Bind Claude Code to <provider/model | group/name | passthrough>
  codex       Bind Codex CLI to <provider/model | group/name | passthrough>
  opencode    Bind OpenCode to <provider/model | group/name | passthrough>
  gemini      Bind Gemini CLI to <provider/model | group/name | passthrough>
  use         Bind an agent (`use <agent> <target>`) or activate a saved profile
  save        Save current agent routes as a named scene profile
  privacy     Toggle in-memory secret redaction (`on` / `off` / `status`)
  price       View or override model pricing ($/M tokens) for quota costs
  share       Toggle LAN sharing (`on` / `off` / `status`)
  key         Manage per-caller API keys and daily/monthly quotas (`add` / `list` / `remove`)

Observe:
  status      Show gateway status, alerts, privacy redactions, and connected clients
  doctor      Diagnose port, config, upstream reachability, and client wiring
  quota       Show tokens, USD cost, cache savings, burn rate, quotas, and --watch monitor
  tail        Stream live sanitized request traces (-n, -f/--follow, --json, --errors-only)
  update      Check for stable updates and show upgrade instructions (alias: `upgrade`)

Options:
{options}
{after-help}";

/// Pure-Rust multi-provider AI gateway for Claude Code, Codex, OpenCode, and Gemini CLI:
/// provider pools, failover/usage groups, cross-protocol bridges, privacy redaction, and cost ledger.
#[derive(Parser)]
#[command(version, help_template = MAIN_HELP_TEMPLATE, after_help = QUICK_START)]
struct Cli {
    #[command(subcommand)]
    command: Command,
    /// Isolate gateway and client configuration under this directory.
    #[arg(long, global = true, env = "MAGPIE_RUST_HOME")]
    home: Option<std::path::PathBuf>,
}

#[derive(Subcommand)]
enum Command {
    /// Interactive first-run setup wizard (also supports `--yes` for scripts and CI).
    Setup(wizard::SetupArgs),
    /// Import providers, multi-key pools, models, quotaGroups, and OAuth logins from original Magpie.
    ImportMagpie(import::ImportMagpieArgs),
    /// Import, inspect, and refresh official subscription OAuth accounts (pure Rust, zero browser runtime).
    Auth {
        #[command(subcommand)]
        command: oauth::AuthCmd,
    },
    /// Run the gateway in the foreground.
    #[command(hide = true, after_help = QUICK_START)]
    Serve(Config),
    /// Start the configured gateway in the background.
    Up {
        /// Address to listen on (overrides MAGPIE_RUST_LISTEN and configured address).
        #[arg(long)]
        listen: Option<SocketAddr>,
    },
    /// Stop only the managed gateway.
    Down,
    /// Show gateway, client and recent traffic information.
    Status {
        #[arg(long)]
        json: bool,
        /// Skip non-blocking update check notices and background cache refresh.
        #[arg(long)]
        offline: bool,
    },
    /// Write a config file plus Codex and OpenCode snippets that point at the gateway.
    #[command(hide = true)]
    Init(setup::Init),
    /// Back up client files and set local API endpoints.
    #[command(hide = true)]
    Connect(clients::Client),
    /// Restore client files if they have not changed since connect.
    #[command(hide = true)]
    Disconnect(clients::Client),
    /// Diagnose client wiring, configuration, port and TCP reachability.
    Doctor {
        #[arg(long)]
        clients_only: bool,
        /// Print raw machine-readable JSON instead of the human checklist.
        #[arg(long)]
        json: bool,
        /// Skip non-blocking update check notices and background cache refresh.
        #[arg(long)]
        offline: bool,
        /// Test an unsaved set of URLs instead of the saved routes.
        #[arg(long, requires = "upstream")]
        preview: bool,
        #[arg(long,value_parser=upstream_url,requires="preview")]
        upstream: Option<Url>,
        #[command(flatten)]
        routes: routes::Routes,
    },
    /// Replace only the routing section of an existing configuration.
    #[command(hide = true)]
    Configure {
        #[arg(long,value_parser=upstream_url)]
        upstream: Url,
        #[command(flatten)]
        routes: routes::Routes,
    },
    /// Manage named upstream providers and multi-account pools.
    Provider {
        #[command(subcommand)]
        command: registry::ProviderCmd,
    },
    /// Manage named failover / round-robin / usage routing groups (`group/<name>`).
    Group {
        #[command(subcommand)]
        command: registry::GroupCmd,
    },
    /// Bind an agent (`use <agent> <target>`) or activate a saved profile (`use <profile>`).
    Use(registry::UseArgs),
    /// Shortcut for `profile save <name>`: save current agent routes as a named profile.
    Save(registry::SaveShortcutArgs),
    /// Shortcut: bind Claude Code to `<provider/model | group/name>` and wire losslessly.
    Claude(registry::AgentShortcutArgs),
    /// Shortcut: bind Codex CLI to `<provider/model | group/name>` and wire losslessly.
    Codex(registry::AgentShortcutArgs),
    /// Shortcut: bind OpenCode to `<provider/model | group/name>` and wire losslessly.
    Opencode(registry::AgentShortcutArgs),
    /// Shortcut: bind Gemini CLI to `<provider/model | group/name>` and wire losslessly.
    Gemini(registry::AgentShortcutArgs),
    /// Save, list, or switch full-stack agent routing scene profiles (`work`, `budget`, `local`, ...).
    #[command(hide = true)]
    Profile {
        #[command(subcommand)]
        command: registry::ProfileCmd,
    },
    /// Toggle in-memory privacy redaction (`on` / `off` / `status`).
    Privacy {
        #[command(subcommand)]
        command: registry::PrivacyCmd,
    },
    /// View built-in model pricing or override rates (`price set <provider/model> --input $/M --output $/M`).
    Price {
        #[command(subcommand)]
        command: pricing::PriceCmd,
    },
    /// Enable or disable LAN sharing (`share on [--listen 0.0.0.0:8787] [--require-key-local]`).
    Share {
        #[command(subcommand)]
        command: share::ShareCmd,
    },
    /// Manage per-caller API keys and token/USD quotas for LAN sharing (`key add|list|remove`).
    Key {
        #[command(subcommand)]
        command: share::KeyCmd,
    },
    /// Show real persisted usage, USD cost, cache savings, burn rate, upstream quotas, alerts, and `--watch` live dashboard.
    Quota(ledger::QuotaArgs),
    /// Tail live sanitized request traces from the gateway ring buffer (`-n`, `-f`, `--json`, `--errors-only`).
    Tail(status::TailArgs),
    /// Check for stable updates and print platform-appropriate upgrade instructions (no silent install).
    #[command(alias = "upgrade")]
    Update(update::UpdateArgs),
}

#[derive(Args)]
struct Config {
    /// Address to listen on. Keep it on 127.0.0.1: the gateway has no client authentication.
    #[arg(long, env = "MAGPIE_RUST_LISTEN", default_value = "127.0.0.1:8787")]
    listen: SocketAddr,
    /// Base URL of the OpenAI- or Anthropic-compatible API, without /v1
    /// (for example https://api.anthropic.com or http://127.0.0.1:8080).
    #[arg(long, env = "MAGPIE_RUST_UPSTREAM", value_parser = upstream_url)]
    upstream: Url,
    #[command(flatten)]
    routes: routes::Routes,
    /// Largest request body, in bytes, forwarded in a single request.
    #[arg(long, env = "MAGPIE_RUST_MAX_REQUEST_BYTES", default_value_t = 1_048_576, value_parser = clap::value_parser!(u64).range(1..=67_108_864))]
    max_request_bytes: u64,
    /// Requests allowed per X-Magpie-Task-Id.
    #[arg(long, env = "MAGPIE_RUST_MAX_TASK_REQUESTS", default_value_t = 32, value_parser = clap::value_parser!(u32).range(1..))]
    max_task_requests: u32,
    /// Total request-body bytes allowed per X-Magpie-Task-Id.
    #[arg(long, env = "MAGPIE_RUST_MAX_TASK_INPUT_BYTES", default_value_t = 8_388_608, value_parser = clap::value_parser!(u64).range(1..=1_099_511_627_776))]
    max_task_input_bytes: u64,
    /// Window for counting identical requests, in milliseconds. 0 disables duplicate blocking.
    #[arg(long, env = "MAGPIE_RUST_DUPLICATE_WINDOW_MS", default_value_t = 2_000)]
    duplicate_window_ms: u64,
    /// Identical requests allowed inside the duplicate window.
    #[arg(long, env = "MAGPIE_RUST_MAX_IDENTICAL_REQUESTS", default_value_t = 3, value_parser = clap::value_parser!(u32).range(1..))]
    max_identical_requests: u32,
    /// Private directory shared with the optional companion. Missing gate file blocks requests.
    #[arg(long)]
    control_dir: Option<std::path::PathBuf>,
    /// Allow keyed writes to fail over only when every target shares deduplication.
    #[arg(long, env = "MAGPIE_RUST_SHARED_IDEMPOTENCY", action = clap::ArgAction::SetTrue, value_parser = parse_bool_flag)]
    shared_idempotency: bool,
    /// Explicitly allow group POST requests to fail over on ambiguous 5xx / timeout errors
    /// without an Idempotency-Key (may double-bill if the first upstream already processed it).
    #[arg(long, env = "MAGPIE_RUST_FAILOVER_ON_5XX", action = clap::ArgAction::SetTrue, value_parser = parse_bool_flag)]
    failover_on_5xx: bool,
    /// Upper bound on connection attempts per request.
    #[arg(long, env = "MAGPIE_RUST_MAX_ATTEMPTS", default_value_t = 1, value_parser = clap::value_parser!(u32).range(1..=10))]
    max_attempts: u32,
    /// Retries after an upstream connection failure. HTTP errors are never retried.
    #[arg(long, env = "MAGPIE_RUST_RETRIES", default_value_t = 0, value_parser = clap::value_parser!(u32).range(0..=9))]
    retries: u32,
    /// Seconds to wait for upstream response headers before returning 504 Gateway Timeout.
    #[arg(long, env = "MAGPIE_RUST_UPSTREAM_TIMEOUT_SECS", default_value_t = 120, value_parser = clap::value_parser!(u64).range(1..=3_600))]
    upstream_timeout_secs: u64,
    /// Independent API key used only when forwarding to an Anthropic upstream.
    #[arg(long, env = "MAGPIE_RUST_ANTHROPIC_API_KEY", hide_env_values = true)]
    anthropic_api_key: Option<String>,
    /// Independent API key used only when forwarding to an OpenAI upstream.
    #[arg(long, env = "MAGPIE_RUST_OPENAI_API_KEY", hide_env_values = true)]
    openai_api_key: Option<String>,
    /// TTL in seconds for local Responses API session chaining (`previous_response_id`, `conversation`).
    #[arg(long, env = "MAGPIE_RUST_SESSION_TTL_SECS", default_value_t = 3_600)]
    session_ttl_secs: u64,
    /// Maximum stored Responses sessions / conversations kept in memory (LRU eviction).
    #[arg(long, env = "MAGPIE_RUST_SESSION_MAX_ENTRIES", default_value_t = 1_024, value_parser = clap::value_parser!(u32).range(1..=65_536))]
    session_max_entries: u32,
    /// Persist local Responses sessions to disk (`responses-sessions.json` in config dir).
    #[arg(long, env = "MAGPIE_RUST_PERSIST_SESSIONS", action = clap::ArgAction::SetTrue, value_parser = parse_bool_flag)]
    persist_sessions: bool,
    /// Explicit file path for persisting local Responses sessions (implies persistence).
    #[arg(long, env = "MAGPIE_RUST_SESSION_STORE_PATH")]
    session_store_path: Option<std::path::PathBuf>,
    /// Enable in-memory privacy redaction (also controlled by `magpie-rust privacy on|off`).
    #[arg(long, env = "MAGPIE_RUST_PRIVACY", action = clap::ArgAction::SetTrue, value_parser = parse_bool_flag)]
    privacy: bool,
    /// Enable LAN sharing authentication enforcement (also controlled by `magpie-rust share on|off`).
    #[arg(long, env = "MAGPIE_RUST_SHARE", action = clap::ArgAction::SetTrue, value_parser = parse_bool_flag)]
    share: bool,
    /// Require a valid caller key even for localhost (`127.0.0.1`) requests when LAN sharing is active.
    #[arg(long, env = "MAGPIE_RUST_REQUIRE_KEY_LOCAL", action = clap::ArgAction::SetTrue, value_parser = parse_bool_flag)]
    require_key_local: bool,
}

fn parse_bool_flag(raw: &str) -> Result<bool, String> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "true" | "1" | "yes" | "on" => Ok(true),
        "false" | "0" | "no" | "off" => Ok(false),
        _ => Err("expected one of: true, false, 1, 0, yes, no".to_owned()),
    }
}

fn upstream_url(input: &str) -> Result<Url, String> {
    let url = Url::parse(input).map_err(|err| err.to_string())?;
    if !matches!(url.scheme(), "http" | "https")
        || url.host().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return Err(
            "expected an http:// or https:// base URL such as http://127.0.0.1:8080, without credentials, query, or fragment"
                .into(),
        );
    }
    if url.path().trim_end_matches('/').ends_with("/v1") {
        return Err(format!(
            "drop the trailing /v1: clients already send /v1/... paths, so use {}",
            url.as_str().trim_end_matches('/').trim_end_matches("/v1")
        ));
    }
    Ok(url)
}

struct Gateway {
    gate: Option<tokio::sync::watch::Receiver<gate::Gate>>,
    config: Config,
    listen: SocketAddr,
    started: Instant,
    client: reqwest::Client,
    tasks: Arc<task::Ledger>,
    recent: Mutex<HashMap<[u8; 32], (Instant, u32)>>,
    requests: Arc<status::Recent>,
    rate_limits: Arc<observability::RateLimitStore>,
    cooldowns: Arc<observability::CooldownStore>,
    health: Vec<Arc<status::Health>>,
    history: Mutex<routes::History>,
    registry: Arc<registry::RegistryStore>,
    oauth: Arc<oauth::OAuthManager>,
    usage_ledger: Arc<ledger::UsageLedger>,
    sessions: Arc<sessions::SessionStore>,
    privacy: Arc<privacy::PrivacyVault>,
}

impl Gateway {
    pub fn privacy_enabled(&self, reg: &registry::Registry) -> bool {
        self.config.privacy || reg.privacy_enabled
    }

    pub fn share_enabled(&self, reg: &registry::Registry) -> bool {
        self.config.share || reg.share.enabled || !self.listen.ip().is_loopback()
    }

    pub fn require_key_local(&self, reg: &registry::Registry) -> bool {
        self.config.require_key_local || reg.share.require_key_local
    }
}

pub fn run_cli(bin_name: &'static str) -> ExitCode {
    // Migrate legacy environment variables before reading any settings.
    // SAFETY: runs on the main thread before any runtime or threads exist.
    unsafe { legacy::migrate_env_vars() };
    // Resolve the isolation root before reading any settings.
    let mut args = std::env::args_os().skip(1);
    let mut home = std::env::var_os("MAGPIE_RUST_HOME").filter(|v| !v.is_empty());
    let mut subcommand = None;
    let mut preview = false;
    let mut has_upstream_arg = false;
    let mut has_listen_arg = false;
    while let Some(arg) = args.next() {
        if arg == "--home" {
            let Some(path) = args.next() else {
                return fatal(bin_name, "missing --home directory");
            };
            home = Some(path);
        } else if let Some(value) = arg.to_str().and_then(|v| v.strip_prefix("--home=")) {
            home = Some(value.into());
        } else if arg == "--preview" {
            preview = true;
        } else if arg == "--upstream" || arg.to_str().is_some_and(|v| v.starts_with("--upstream="))
        {
            has_upstream_arg = true;
        } else if arg == "--listen" || arg.to_str().is_some_and(|v| v.starts_with("--listen=")) {
            has_listen_arg = true;
        } else if subcommand.is_none() {
            subcommand = Some(arg);
        }
    }
    if let Some(home) = home {
        if home.is_empty() {
            return fatal(bin_name, "empty --home");
        }
        let cfg_base = std::path::PathBuf::from(&home).join(".config");
        legacy::migrate_config_dir(&cfg_base);
        let cfg = paths::config_path_in_config_dir(&cfg_base);
        // SAFETY: this runs before creating threads, as below.
        unsafe {
            std::env::set_var("MAGPIE_RUST_HOME", &home);
            std::env::set_var("MAGPIE_RUST_CONFIG", &cfg);
        }
    } else {
        legacy::migrate_default_config_dir();
    }
    let cmd = subcommand.as_deref().and_then(|s| s.to_str());
    let replace = cmd == Some("configure") || (cmd == Some("doctor") && preview);
    let config = if matches!(
        cmd,
        Some("configure" | "disconnect" | "down" | "update" | "upgrade" | "import-magpie" | "auth")
    ) {
        None
    } else {
        match setup::load() {
            Ok(config) => config,
            Err(err) => return fatal(bin_name, &err),
        }
    };
    if replace {
        // SAFETY: no runtime or threads exist at this point.
        unsafe {
            for key in setup::ROUTE_KEYS
                .iter()
                .chain(legacy::LEGACY_ROUTE_KEYS.iter())
            {
                std::env::remove_var(key);
            }
        }
    }
    let config_file = config.map(|(path, settings)| {
        for (key, value) in settings {
            if replace && setup::ROUTE_KEYS.contains(&key.as_str()) {
                continue;
            }
            let canonical = setup::canonical_key(&key);
            // SAFETY: no other threads exist yet; the runtime starts below.
            unsafe { std::env::set_var(canonical, value) };
        }
        path
    });
    let mut registry_error: Option<String> = None;
    // Allow provider-pool-only setups to run `serve` or `doctor` without a separate `magpie-rust.env`.
    if matches!(cmd, Some("serve" | "doctor"))
        && !has_upstream_arg
        && !preview
        && std::env::var_os("MAGPIE_RUST_UPSTREAM").is_none()
    {
        match registry::load_default_upstream() {
            Ok(Some(default_upstream)) => {
                // SAFETY: no other threads exist yet.
                unsafe { std::env::set_var("MAGPIE_RUST_UPSTREAM", default_upstream) };
            }
            Ok(None) => {}
            Err(err) => registry_error = Some(err),
        }
    }
    // If LAN sharing is configured in magpie.json and --listen / MAGPIE_RUST_LISTEN wasn't set,
    // default `serve` to the configured share listen address (e.g. 0.0.0.0:8787).
    if cmd == Some("serve")
        && !has_listen_arg
        && std::env::var_os("MAGPIE_RUST_LISTEN").is_none()
        && let Ok(reg) = registry::load()
        && reg.share.enabled
        && let Some(listen) = reg.share.listen
    {
        // SAFETY: no other threads exist yet.
        unsafe { std::env::set_var("MAGPIE_RUST_LISTEN", listen) };
    }
    let matches = match Cli::command()
        .name(bin_name)
        .bin_name(bin_name)
        .try_get_matches()
    {
        Ok(matches) => matches,
        Err(err)
            if err.kind() == ErrorKind::MissingRequiredArgument
                && err.to_string().contains("--upstream") =>
        {
            if let Some(reg_err) = registry_error {
                return fatal(bin_name, &reg_err);
            }
            let place = setup::config_path().map_or_else(
                || "a config file".to_owned(),
                |path| path.display().to_string(),
            );
            return fatal(
                bin_name,
                &format!(
                    "no upstream configured. Run `{bin_name} setup` for interactive onboarding, \
                     or `{bin_name} provider add <name> ...`, \
                     or `{bin_name} init --upstream <URL>` to write {place}, \
                     or pass --upstream <URL>, or set MAGPIE_RUST_UPSTREAM."
                ),
            );
        }
        Err(err) => err.exit(),
    };
    let cli = match Cli::from_arg_matches(&matches) {
        Ok(cli) => cli,
        Err(err) => err.exit(),
    };
    let done = |r: Result<(), String>| match r {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => fatal(bin_name, &e),
    };
    match cli.command {
        Command::Setup(args) => {
            let interactive = !args.yes;
            let code = done(wizard::run(args, cli.home));
            if code == ExitCode::SUCCESS && interactive {
                update::maybe_notify_cli_stderr();
            }
            code
        }
        Command::ImportMagpie(args) => done(import::run(args, cli.home)),
        Command::Auth { command } => done(oauth::run_auth(command, cli.home)),
        Command::Up { listen } => {
            let code =
                done(background::run(Command::Up { listen }, cli.home).map_err(|e| e.to_string()));
            if code == ExitCode::SUCCESS {
                update::maybe_notify_cli_stderr();
            }
            code
        }
        Command::Down => done(background::run(Command::Down, cli.home).map_err(|e| e.to_string())),
        Command::Status { json, offline } => {
            let code = done(
                background::run(Command::Status { json, offline }, cli.home)
                    .map_err(|e| e.to_string()),
            );
            if code == ExitCode::SUCCESS && !json && !offline {
                update::maybe_notify_cli_stderr();
            }
            code
        }
        Command::Connect(c) => {
            paths::write_stderr_line(format_args!(
                "Tip: use `{bin_name} <claude|codex|opencode|gemini> <target>` or `{bin_name} setup` instead of `connect`."
            ));
            let json = c.json;
            done(clients::run(cli.home, Some((c, true)), false, json, false))
        }
        Command::Disconnect(c) => {
            let json = c.json;
            done(clients::run(cli.home, Some((c, false)), false, json, false))
        }
        Command::Doctor {
            clients_only,
            json,
            offline,
            preview,
            upstream,
            routes,
        } => {
            if let Some(url) = upstream {
                // SAFETY: the CLI has not started the runtime yet.
                unsafe {
                    std::env::set_var("MAGPIE_RUST_UPSTREAM", url.as_str());
                    for (key, value) in setup::parse(&routes.settings()).expect("validated routes")
                    {
                        std::env::set_var(setup::canonical_key(&key), value);
                    }
                }
            }
            let code = done(clients::run(cli.home, None, clients_only, json, preview));
            if code == ExitCode::SUCCESS && !json && !clients_only && !offline {
                update::maybe_notify_cli_stderr();
            }
            code
        }
        Command::Configure { upstream, routes } => {
            paths::write_stderr_line(format_args!(
                "Tip: use `{bin_name} provider add` and `{bin_name} group add` (or `{bin_name} setup`) instead of `configure`."
            ));
            done(setup::configure(upstream, routes))
        }
        Command::Init(args) => {
            paths::write_stderr_line(format_args!(
                "Tip: use `{bin_name} setup` (interactive) or `{bin_name} provider add` instead of `init`."
            ));
            match setup::init(args) {
                Ok(()) => ExitCode::SUCCESS,
                Err(err) => fatal(bin_name, &err),
            }
        }
        Command::Provider { command } => done(registry::run_provider(command)),
        Command::Group { command } => done(registry::run_group(command)),
        Command::Use(args) => done(registry::run_use(args, cli.home)),
        Command::Save(args) => done(registry::run_save(args, cli.home)),
        Command::Claude(args) => done(registry::run_agent_shortcut("claude", args, cli.home)),
        Command::Codex(args) => done(registry::run_agent_shortcut("codex", args, cli.home)),
        Command::Opencode(args) => done(registry::run_agent_shortcut("opencode", args, cli.home)),
        Command::Gemini(args) => done(registry::run_agent_shortcut("gemini", args, cli.home)),
        Command::Profile { command } => {
            paths::write_stderr_line(format_args!(
                "Tip: use `{bin_name} save <name>` and `{bin_name} use <name>` as shortcuts for `profile`."
            ));
            done(registry::run_profile(command, cli.home))
        }
        Command::Privacy { command } => done(registry::run_privacy(command)),
        Command::Price { command } => done(pricing::run_price(command)),
        Command::Share { command } => done(share::run_share(command)),
        Command::Key { command } => done(share::run_key(command)),
        Command::Quota(args) => {
            let silent_notify =
                args.json || args.reset || args.offline || args.watch || args.export.is_some();
            let code = done(ledger::run_quota(args));
            if code == ExitCode::SUCCESS && !silent_notify {
                update::maybe_notify_cli_stderr();
            }
            code
        }
        Command::Tail(args) => done(status::run_tail(args)),
        Command::Update(args) => done(update::run(args)),
        Command::Serve(config) => {
            let runtime = tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .build()
                .expect("tokio runtime");
            match runtime.block_on(serve(config, config_file)) {
                Ok(()) => ExitCode::SUCCESS,
                Err(err) => fatal(bin_name, &err.to_string()),
            }
        }
    }
}

fn fatal(bin_name: &str, message: &str) -> ExitCode {
    paths::write_stderr_line(format_args!("{bin_name}: {message}"));
    ExitCode::FAILURE
}

async fn serve(
    config: Config,
    config_file: Option<std::path::PathBuf>,
) -> Result<(), Box<dyn Error>> {
    let registry_path = registry::registry_path();
    let registry = Arc::new(registry::RegistryStore::open(registry_path.clone())?);
    let oauth = Arc::new(oauth::OAuthManager::new(registry_path));
    let _managed = background::running_lock()?;
    let alt_port = if config.listen.port() < u16::MAX {
        config.listen.port() + 1
    } else {
        8788
    };
    let listener = match tokio::net::TcpListener::bind(config.listen).await {
        Ok(listener) => listener,
        Err(err) if err.kind() == std::io::ErrorKind::AddrInUse => {
            return Err(format!(
                "{} is already in use, probably by another magpie-rust. Run `magpie-rust down` to stop it, or start on a free port with `magpie-rust up --listen 127.0.0.1:{alt_port}` (or `MAGPIE_RUST_LISTEN=127.0.0.1:{alt_port}`).",
                config.listen
            )
            .into());
        }
        Err(err) => {
            return Err(format!(
                "cannot listen on {}: {err}. Try `magpie-rust up --listen 127.0.0.1:{alt_port}` or run `magpie-rust doctor`.",
                config.listen
            )
            .into());
        }
    };
    let client = reqwest::Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .retry(reqwest::retry::never())
        .connect_timeout(Duration::from_secs(10))
        .build()?;
    let address = listener.local_addr()?;
    let usage_ledger = Arc::new(ledger::UsageLedger::open(ledger::ledger_dir()));
    let persist_path = config.session_store_path.clone().or_else(|| {
        config
            .persist_sessions
            .then(|| ledger::ledger_dir().map(|d| d.join("responses-sessions.json")))
            .flatten()
    });
    let sessions = Arc::new(sessions::SessionStore::open(sessions::SessionConfig {
        ttl: Duration::from_secs(config.session_ttl_secs),
        max_entries: config.session_max_entries as usize,
        persist_path,
    }));
    let state = Arc::new(Gateway {
        gate: config.control_dir.as_deref().map(gate::watch),
        health: config
            .targets(None)
            .iter()
            .map(|_| Arc::default())
            .collect(),
        config,
        listen: address,
        started: Instant::now(),
        client,
        tasks: Arc::default(),
        recent: Mutex::new(HashMap::new()),
        requests: Arc::new(status::Recent::default()),
        rate_limits: Arc::new(observability::RateLimitStore::default()),
        cooldowns: Arc::new(observability::CooldownStore::default()),
        history: Mutex::default(),
        registry,
        oauth,
        usage_ledger,
        sessions,
        privacy: Arc::new(privacy::PrivacyVault::new()),
    });
    paths::write_stderr_line(json!({
        "event": "listening",
        "address": address,
        "upstream": state.config.upstream.origin().ascii_serialization(),
        "config_file": config_file,
        "message": format!(
            "Magpie-Rust is forwarding http://{address} to {}. Point clients at http://{address}.",
            state.config.upstream.origin().ascii_serialization().trim_end_matches('/')
        ),
    }));
    for (health, url) in state.health.iter().zip(state.config.targets(None)) {
        tokio::spawn(Arc::clone(health).watch(url.clone()));
    }
    let app = Router::new()
        .route("/healthz", get(|| async { "ok\n" }))
        .route(legacy::LEGACY_STATUS_ROUTE, get(status::handler))
        .route("/api/status", get(status::handler))
        .route("/api/quota", get(status::quota_handler))
        .route("/api/recent", get(status::recent_handler))
        .route("/api/events", get(status::events_handler))
        .route("/dashboard", get(status::dashboard_handler))
        .route("/favicon.ico", get(|| async { StatusCode::NO_CONTENT }))
        .fallback(logged_proxy)
        .with_state(state);
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(background::shutdown())
    .await?;
    Ok(())
}

fn public_path(path: &str) -> &str {
    let stripped = strip_agent_prefix(path).1;
    match stripped {
        "/v1/messages"
        | "/bridge/v1/messages"
        | "/bridge/v1/chat/completions"
        | "/bridge/v1/responses"
        | "/v1/chat/completions"
        | "/v1/responses"
        | "/v1/models" => stripped,
        p if gemini::parse_route(p).is_some() => "/v1beta/models:generateContent",
        _ => "/other",
    }
}

/// Strips optional `/agent/<name>` path prefix (e.g. `/agent/claude/v1/messages`).
fn strip_agent_prefix(path: &str) -> (Option<&str>, &str) {
    if let Some(rest) = path.strip_prefix("/agent/")
        && let Some((agent, tail)) = rest.split_once('/')
        && !agent.is_empty()
        && tail.starts_with("v1/")
    {
        return (Some(agent), &rest[agent.len()..]);
    }
    (None, path)
}

fn log(route: &str, status: StatusCode, estimate: u64, attempts: u32, reason: Option<&str>) {
    let time = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    paths::write_stderr_line(json!({
        "event": "request",
        "time_unix_ms": time.as_millis(),
        "route": public_path(route),
        "status": status.as_u16(),
        "estimate_bytes": estimate,
        "attempts": attempts,
        "reason": reason,
    }));
}

/// Status for requests the gateway itself refuses (budgets, duplicates, bad task IDs).
///
/// Claude Code, Codex, and OpenCode all print `error.message` for a 400 and
/// stop. With 429 they treat the refusal as an upstream rate limit: Codex hides
/// the message and OpenCode keeps retrying.
const REJECTED: StatusCode = StatusCode::BAD_REQUEST;

/// Explains a rejection in one sentence that tells the user what to change.
fn message(reason: &str, estimate: u64, limit: u64) -> String {
    let text = match reason {
        "request_bytes_exceeded" => format!(
            "request body is {estimate} bytes, over the per-request limit of {limit}. Restart magpie-rust with a larger --max-request-bytes (or MAGPIE_RUST_MAX_REQUEST_BYTES)."
        ),
        "task_requests_exceeded" => format!(
            "this task already used its {limit} requests. Start a new X-Magpie-Task-Id, or restart magpie-rust with a larger --max-task-requests."
        ),
        "task_input_bytes_exceeded" => format!(
            "this task would reach {estimate} request-body bytes, over its limit of {limit}. Start a new X-Magpie-Task-Id, or restart magpie-rust with a larger --max-task-input-bytes."
        ),
        "duplicate_request" => format!(
            "identical request #{estimate} inside the duplicate window (limit {limit}). The client looks stuck in a retry loop. Change the prompt, wait for --duplicate-window-ms, or raise --max-identical-requests."
        ),
        "duplicate_tracker_capacity" => format!(
            "already tracking {limit} distinct recent requests. Wait for --duplicate-window-ms to pass, or set --duplicate-window-ms 0 to disable duplicate blocking."
        ),
        "task_tracker_capacity" => format!(
            "already tracking {limit} tasks. Restart magpie-rust to clear task budgets, or send requests without X-Magpie-Task-Id."
        ),
        "upstream_connect_failed" => format!(
            "could not connect to the upstream after {estimate} attempt(s). Check --upstream or run `magpie-rust doctor` to verify reachability."
        ),
        "header_timeout" => format!(
            "upstream did not send response headers within {limit}s (504 Gateway Timeout). Request was not replayed to avoid duplicate billing; retry or raise --upstream-timeout-secs (MAGPIE_RUST_UPSTREAM_TIMEOUT_SECS)."
        ),
        "invalid_upstream_json" => "the upstream returned a truncated or invalid JSON response body (502 Bad Gateway).".to_owned(),
        "upstream_body_error" => "the upstream connection closed before the full response body arrived (502 Bad Gateway).".to_owned(),
        "upstream_decompression_budget_exceeded" => "the gateway response decoding budget is exhausted (502 Bad Gateway).".to_owned(),
        "upstream_json_too_large" => "the upstream JSON response exceeded the maximum inspectable size (502 Bad Gateway).".to_owned(),
        "invalid_bridge_json" => "the upstream returned a JSON response that could not be translated for this protocol (502 Bad Gateway).".to_owned(),
        "all_accounts_in_cooldown" => "all accounts in the routing group are cooling down after HTTP 429; retry after Retry-After.".to_owned(),
        "upstream_request_failed" => "the upstream request failed before a response arrived. Run `magpie-rust doctor` to check upstream status and URLs.".to_owned(),
        "request_body_error" => "the request body could not be read. Retry the request or check `magpie-rust status`.".to_owned(),
        "invalid_request_json" => "request body must be a valid non-empty JSON object.".to_owned(),
        "invalid_task_id" => "X-Magpie-Task-Id must be sent once, as 1-64 characters of A-Z, a-z, 0-9, '.', '_' or '-'.".to_owned(),
        "unsupported_sse_encoding" => "the upstream compressed an SSE stream with an unsupported Content-Encoding that Magpie-Rust cannot decode (502 Bad Gateway).".to_owned(),
        "unsupported_content_encoding" => "the upstream returned an unsupported Content-Encoding that Magpie-Rust cannot decode (502 Bad Gateway).".to_owned(),
        "unknown_route_group" => "unknown routing group. Create it with `magpie-rust group add <name> --models ...` or inspect `magpie-rust group list`.".to_owned(),
        "unknown_provider" => "unknown provider prefix in model. Check configured providers with `magpie-rust provider list`, or add one with `magpie-rust provider add <name> ...`.".to_owned(),
        "empty_route_group" => "routing group has no enabled provider targets. Check `magpie-rust group list` and `magpie-rust provider list`.".to_owned(),
        "provider_disabled" => "selected provider is disabled. Re-enable it with `magpie-rust provider add <name> ...`.".to_owned(),
        "missing_provider_credential" => "cross-protocol target provider has no API key configured. Run `magpie-rust provider add <name> --api-key-env <ENV>` or `magpie-rust setup`.".to_owned(),
        "passthrough_cross_protocol_blocked" => "passthrough providers only forward a client's own credentials to their matching same-protocol endpoint; never cross-protocol. Configure an API-key provider with `magpie-rust provider add <name> --api-key-env <ENV>`.".to_owned(),
        "bridge_translation_failed" => "request could not be translated for the target provider protocol. Check `magpie-rust provider list` and `magpie-rust doctor`.".to_owned(),
        other => other.to_owned(),
    };
    format!("Magpie-Rust: {text}")
}

/// Builds a rejection that Anthropic and OpenAI SDK clients both display.
fn failure(status: StatusCode, reason: &str, estimate: u64, limit: u64, unit: &str) -> Response {
    let error_type = if status.is_server_error() {
        "api_error"
    } else if status == StatusCode::UNAUTHORIZED {
        "authentication_error"
    } else {
        "invalid_request_error"
    };
    let mut response = (
        status,
        [("x-should-retry", "false")],
        Json(json!({"type": "error", "error": {
            "type": error_type,
            "code": reason,
            "message": message(reason, estimate, limit),
            "reason": reason,
            "estimate": estimate,
            "limit": limit,
            "unit": unit,
        }})),
    )
        .into_response();
    response
        .extensions_mut()
        .insert(status::Rejected(static_reason(reason)));
    response
}

fn invalid_json_failure(reason: &'static str, detail: String, estimate: u64) -> Response {
    let mut response = (
        REJECTED,
        [("x-should-retry", "false")],
        Json(json!({"type": "error", "error": {
            "type": "invalid_request_error",
            "code": reason,
            "message": format!("Magpie-Rust: {detail}"),
            "reason": reason,
            "estimate": estimate,
            "limit": 0,
            "unit": "bytes",
        }})),
    )
        .into_response();
    response.extensions_mut().insert(status::Rejected(reason));
    response
}

/// Maps a rejection reason to its `'static` name for the request log.
fn static_reason(reason: &str) -> &'static str {
    const REASONS: &[&str] = &[
        "request_bytes_exceeded",
        "task_requests_exceeded",
        "task_input_bytes_exceeded",
        "duplicate_request",
        "duplicate_tracker_capacity",
        "task_tracker_capacity",
        "upstream_connect_failed",
        "header_timeout",
        "invalid_upstream_json",
        "upstream_body_error",
        "upstream_decompression_budget_exceeded",
        "upstream_json_too_large",
        "invalid_bridge_json",
        "all_accounts_in_cooldown",
        "upstream_request_failed",
        "request_body_error",
        "invalid_request_json",
        "invalid_task_id",
        "unsupported_sse_encoding",
        "unsupported_content_encoding",
        "unknown_route_group",
        "unknown_provider",
        "empty_route_group",
        "provider_disabled",
        "missing_provider_credential",
        "oauth_refresh_failed",
        "codex_oauth_requires_responses",
        "passthrough_cross_protocol_blocked",
        "bridge_translation_failed",
        "invalid_caller_key",
        "caller_model_forbidden",
        "caller_daily_tokens_exceeded",
        "caller_monthly_usd_exceeded",
    ];
    REASONS
        .iter()
        .find(|known| **known == reason)
        .copied()
        .unwrap_or("rejected")
}

/// Forwards a request and records it (without query string or body) for
/// `/api/status` and `/api/events`. Forwarded responses register their own
/// full trace entry with streaming completion; blocked/early responses are
/// recorded here.
async fn logged_proxy(State(state): State<Arc<Gateway>>, request: Request) -> Response {
    let started = Instant::now();
    let method = request.method().as_str().to_owned();
    let (path_agent, stripped_route) = strip_agent_prefix(request.uri().path());
    let path = public_path(request.uri().path()).to_owned();
    let header_agent = request
        .headers()
        .get("x-magpie-agent")
        .or_else(|| request.headers().get(legacy::LEGACY_AGENT_HEADER))
        .and_then(|v| v.to_str().ok())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    let agent = header_agent
        .or_else(|| path_agent.map(str::to_owned))
        .unwrap_or_else(|| infer_agent(stripped_route).to_owned());
    let ua = request
        .headers()
        .get(header::USER_AGENT)
        .and_then(|v| v.to_str().ok())
        .map(str::to_owned);
    let client = observability::normalize_client(&agent, ua.as_deref()).to_owned();
    let task = task::identify(request.headers())
        .ok()
        .flatten()
        .map(|(_, id)| id);
    let response = gate::forward(Arc::clone(&state), request).await;
    if response
        .extensions()
        .get::<status::TraceRecorded>()
        .is_none()
    {
        let reason = response
            .extensions()
            .get::<status::Rejected>()
            .map(|rejected| rejected.0);
        state.requests.push(
            &method,
            &path,
            &client,
            &agent,
            response.status(),
            started,
            reason,
            task,
        );
    }
    response
}

fn body_failure(
    route: &str,
    status: StatusCode,
    reason: &str,
    estimate: u64,
    limit: u64,
) -> Response {
    log(route, status, estimate, 0, Some(reason));
    failure(status, reason, estimate, limit, "bytes")
}

impl Gateway {
    fn duplicate_key(
        &self,
        method: &Method,
        uri: &str,
        headers: &HeaderMap,
        body: &Bytes,
        task: Option<&[u8; 32]>,
    ) -> Option<[u8; 32]> {
        (self.config.duplicate_window_ms != 0).then(|| {
            digest(&[
                method.as_str().as_bytes(),
                uri.as_bytes(),
                &task::credentials(headers),
                task.map_or(&[][..], |key| key.as_slice()),
                body.as_ref(),
            ])
        })
    }

    fn check_duplicate(&self, key: Option<[u8; 32]>) -> Result<(), task::Rejection> {
        let Some(key) = key else { return Ok(()) };
        let now = Instant::now();
        let window = Duration::from_millis(self.config.duplicate_window_ms);
        let limit = self.config.max_identical_requests;
        let mut recent = self.recent.lock().expect("duplicate tracker poisoned");
        recent.retain(|_, (first_seen, _)| now.saturating_duration_since(*first_seen) < window);
        const CAPACITY: usize = 4096;
        if recent.len() == CAPACITY && !recent.contains_key(&key) {
            return Err((
                "duplicate_tracker_capacity",
                (CAPACITY + 1) as u64,
                CAPACITY as u64,
                "requests",
            ));
        }
        let (_, seen) = recent.entry(key).or_insert((now, 0));
        if *seen >= limit {
            return Err((
                "duplicate_request",
                u64::from(*seen) + 1,
                u64::from(limit),
                "requests",
            ));
        }
        *seen += 1;
        Ok(())
    }

    /// Un-counts a request that never reached the upstream, so a client that
    /// retries a connect failure sees the upstream error, not `duplicate_request`.
    fn release_duplicate(&self, key: Option<[u8; 32]>) {
        let Some(key) = key else { return };
        let mut recent = self.recent.lock().expect("duplicate tracker poisoned");
        if let Some((_, seen)) = recent.get_mut(&key) {
            *seen = seen.saturating_sub(1);
        }
    }
}

fn digest(fields: &[&[u8]]) -> [u8; 32] {
    let mut digest = Sha256::new();
    for field in fields {
        digest.update(field.len().to_be_bytes());
        digest.update(field);
    }
    digest.finalize().into()
}

fn end_to_end(headers: &HeaderMap) -> HeaderMap {
    let mut forwarded = headers.clone();
    for name in headers
        .get_all(header::CONNECTION)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(','))
    {
        forwarded.remove(name.trim());
    }
    for name in [
        "connection",
        "keep-alive",
        "proxy-connection",
        "proxy-authenticate",
        "proxy-authorization",
        "te",
        "trailer",
        "transfer-encoding",
        "upgrade",
    ] {
        forwarded.remove(name);
    }
    forwarded
}

fn configured_key(key: &Option<String>) -> Option<&str> {
    key.as_deref().map(str::trim).filter(|k| !k.is_empty())
}

fn openai_bridge_headers(api_key: &str, idem: Option<&HeaderValue>) -> Option<HeaderMap> {
    let auth: HeaderValue = format!("Bearer {api_key}").parse().ok()?;
    let mut headers = HeaderMap::new();
    headers.insert(header::CONTENT_TYPE, "application/json".parse().unwrap());
    headers.insert(header::ACCEPT_ENCODING, "identity".parse().unwrap());
    headers.insert(header::AUTHORIZATION, auth);
    if let Some(i) = idem {
        headers.insert("idempotency-key", i.clone());
    }
    Some(headers)
}

fn openai_noauth_headers(idem: Option<&HeaderValue>) -> HeaderMap {
    let mut headers = HeaderMap::new();
    headers.insert(header::CONTENT_TYPE, "application/json".parse().unwrap());
    headers.insert(header::ACCEPT_ENCODING, "identity".parse().unwrap());
    if let Some(i) = idem {
        headers.insert("idempotency-key", i.clone());
    }
    headers
}

fn anthropic_bridge_headers(api_key: &str, idem: Option<&HeaderValue>) -> Option<HeaderMap> {
    let key: HeaderValue = api_key.parse().ok()?;
    let mut headers = HeaderMap::new();
    headers.insert(header::CONTENT_TYPE, "application/json".parse().unwrap());
    headers.insert(header::ACCEPT_ENCODING, "identity".parse().unwrap());
    headers.insert("x-api-key", key);
    headers.insert("anthropic-version", "2023-06-01".parse().unwrap());
    if let Some(i) = idem {
        headers.insert("idempotency-key", i.clone());
    }
    Some(headers)
}

struct CrossPlan<'a> {
    target: &'a Url,
    path: &'static str,
    mode: bridge::Mode,
    body: Bytes,
    headers: HeaderMap,
    streaming: bool,
    include_usage: bool,
}

struct PreparedCandidate {
    provider_name: String,
    group_name: Option<String>,
    model: String,
    key_slot: Option<(usize, usize)>,
    oauth_cfg: Option<oauth::OAuthConfig>,
    codex_collect_sse: bool,
    target: Url,
    path: String,
    mode: Option<bridge::Mode>,
    body: Bytes,
    headers: HeaderMap,
    streaming: bool,
    include_usage: bool,
}

enum PrepError {
    Auth(&'static str),
    ResponsesReject(&'static str, &'static str),
    BridgeReject(&'static str, &'static str),
    Translate,
}

impl PrepError {
    fn describe(&self) -> (&'static str, &'static str) {
        match self {
            Self::Auth(r) => (
                r,
                "provider API key is missing for cross-protocol translation",
            ),
            Self::ResponsesReject(r, d) | Self::BridgeReject(r, d) => (r, d),
            Self::Translate => (
                "bridge_translation_failed",
                "request could not be translated for target provider protocol",
            ),
        }
    }
}

fn apply_oauth_headers(headers: &mut HeaderMap, cfg: &oauth::OAuthConfig) -> Result<(), PrepError> {
    let token = cfg
        .effective_access_token()
        .ok_or(PrepError::Auth("missing_provider_credential"))?;
    let auth_val: HeaderValue = format!("Bearer {token}")
        .parse()
        .map_err(|_| PrepError::Translate)?;
    headers.insert(header::AUTHORIZATION, auth_val);
    headers.remove("x-api-key");
    headers.insert(header::CONTENT_TYPE, "application/json".parse().unwrap());
    headers.insert(header::ACCEPT_ENCODING, "identity".parse().unwrap());

    match cfg.provider {
        oauth::OAuthProviderKind::Codex => {
            headers.remove("chatgpt-account-id");
            if let Some(account_id) = cfg.effective_account_id() {
                let acct_val: HeaderValue = account_id.parse().map_err(|_| PrepError::Translate)?;
                headers.insert("chatgpt-account-id", acct_val);
            }
            headers.insert("openai-beta", "responses=experimental".parse().unwrap());
            headers.insert("originator", "codex_cli_rs".parse().unwrap());
            headers.insert(header::ACCEPT, "text/event-stream".parse().unwrap());
        }
        oauth::OAuthProviderKind::Claude => {
            if !headers.contains_key("anthropic-version") {
                headers.insert("anthropic-version", "2023-06-01".parse().unwrap());
            }
            let merged_beta = match headers
                .get("anthropic-beta")
                .and_then(|v| v.to_str().ok())
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                Some(existing)
                    if existing
                        .split(',')
                        .any(|part| part.trim() == oauth::CLAUDE_OAUTH_BETA_HEADER) =>
                {
                    existing.to_owned()
                }
                Some(existing) => format!("{existing},{}", oauth::CLAUDE_OAUTH_BETA_HEADER),
                None => oauth::CLAUDE_OAUTH_BETA_HEADER.to_owned(),
            };
            if let Ok(val) = merged_beta.parse() {
                headers.insert("anthropic-beta", val);
            }
        }
        oauth::OAuthProviderKind::Gemini => {}
    }
    Ok(())
}

fn clean_oauth_headers(idem: Option<&HeaderValue>) -> HeaderMap {
    let mut h = HeaderMap::new();
    h.insert(header::CONTENT_TYPE, "application/json".parse().unwrap());
    h.insert(header::ACCEPT_ENCODING, "identity".parse().unwrap());
    if let Some(i) = idem {
        h.insert("idempotency-key", i.clone());
    }
    h
}

fn is_safe_unprocessed_failover(reason: &str) -> bool {
    matches!(reason, "http_429" | "quota_exhausted")
}

fn rewrite_model(body: &Bytes, new_model: &str, ensure_chat_stream_usage: bool) -> Option<Bytes> {
    let mut v: Value = serde_json::from_slice(body).ok()?;
    let obj = v.as_object_mut()?;
    if new_model != "*" && new_model != "passthrough" {
        obj.insert("model".into(), json!(new_model));
    }
    if ensure_chat_stream_usage
        && obj.get("stream").and_then(Value::as_bool) == Some(true)
        && obj.get("stream_options").is_none_or(Value::is_null)
    {
        obj.insert("stream_options".into(), json!({"include_usage": true}));
    }
    Some(v.to_string().into())
}

#[allow(clippy::too_many_arguments)]
fn prepare_candidates_for_target(
    route: &str,
    path: &str,
    original_body: &Bytes,
    client_headers: &HeaderMap,
    idem: Option<&HeaderValue>,
    cand: &registry::Candidate,
    sessions: &sessions::SessionStore,
    oauth_mgr: &oauth::OAuthManager,
) -> Result<Vec<PreparedCandidate>, PrepError> {
    if cand.provider.auth == registry::AuthMode::Oauth {
        let raw_oauth = cand
            .provider
            .oauth
            .as_ref()
            .filter(|o| o.has_credentials())
            .ok_or(PrepError::Auth("missing_provider_credential"))?;
        let current_oauth = oauth_mgr.current_config(&cand.provider.name, raw_oauth);
        let single = prepare_candidate_with_key(
            route,
            path,
            original_body,
            client_headers,
            idem,
            cand,
            sessions,
            None,
            None,
            Some(current_oauth),
        )?;
        return Ok(vec![single]);
    }
    let keys = cand.provider.resolve_api_keys();
    if keys.len() <= 1 {
        let single = prepare_candidate_with_key(
            route,
            path,
            original_body,
            client_headers,
            idem,
            cand,
            sessions,
            keys.into_iter().next(),
            None,
            None,
        )?;
        return Ok(vec![single]);
    }
    let total = keys.len();
    let mut out = Vec::with_capacity(total);
    for (idx, key) in keys.into_iter().enumerate() {
        out.push(prepare_candidate_with_key(
            route,
            path,
            original_body,
            client_headers,
            idem,
            cand,
            sessions,
            Some(key),
            Some((idx + 1, total)),
            None,
        )?);
    }
    Ok(out)
}

#[allow(clippy::too_many_arguments)]
fn prepare_candidate_with_key(
    route: &str,
    path: &str,
    original_body: &Bytes,
    client_headers: &HeaderMap,
    idem: Option<&HeaderValue>,
    cand: &registry::Candidate,
    sessions: &sessions::SessionStore,
    provider_key: Option<String>,
    key_slot: Option<(usize, usize)>,
    oauth_cfg: Option<oauth::OAuthConfig>,
) -> Result<PreparedCandidate, PrepError> {
    let target = cand.provider.parsed_url().ok_or(PrepError::Translate)?;
    let is_codex_oauth = oauth_cfg
        .as_ref()
        .is_some_and(|o| o.provider == oauth::OAuthProviderKind::Codex);
    if let Some((_, gemini_streaming)) = gemini::parse_route(route) {
        return match cand.provider.protocol {
            registry::Protocol::Anthropic => {
                if cand.provider.auth == registry::AuthMode::Passthrough {
                    return Err(PrepError::Auth("passthrough_cross_protocol_blocked"));
                }
                let h = if oauth_cfg.is_some() {
                    clean_oauth_headers(idem)
                } else {
                    let key = provider_key.ok_or(PrepError::Auth("missing_provider_credential"))?;
                    anthropic_bridge_headers(&key, idem).ok_or(PrepError::Translate)?
                };
                let translated =
                    gemini::to_anthropic_request(original_body, &cand.model, gemini_streaming)
                        .map_err(|(r, d)| PrepError::BridgeReject(r, d))?;
                Ok(PreparedCandidate {
                    provider_name: cand.provider.name.clone(),
                    group_name: cand.group.clone(),
                    model: cand.model.clone(),
                    key_slot,
                    oauth_cfg,
                    codex_collect_sse: false,
                    target,
                    path: "/v1/messages".to_owned(),
                    mode: Some(bridge::Mode::GeminiToMessages),
                    body: translated,
                    headers: h,
                    streaming: gemini_streaming,
                    include_usage: false,
                })
            }
            registry::Protocol::Openai | registry::Protocol::OpenaiResponses => {
                if cand.provider.auth == registry::AuthMode::Passthrough {
                    return Err(PrepError::Auth("passthrough_cross_protocol_blocked"));
                }
                if is_codex_oauth {
                    return Err(PrepError::BridgeReject(
                        "codex_oauth_requires_responses",
                        "Codex OAuth subscription endpoints support /v1/responses and /v1/messages",
                    ));
                }
                let h = if oauth_cfg.is_some() {
                    clean_oauth_headers(idem)
                } else if let Some(key) = provider_key {
                    openai_bridge_headers(&key, idem).ok_or(PrepError::Translate)?
                } else if cand.provider.is_loopback() {
                    openai_noauth_headers(idem)
                } else {
                    return Err(PrepError::Auth("missing_provider_credential"));
                };
                let translated =
                    gemini::to_openai_chat_request(original_body, &cand.model, gemini_streaming)
                        .map_err(|(r, d)| PrepError::BridgeReject(r, d))?;
                Ok(PreparedCandidate {
                    provider_name: cand.provider.name.clone(),
                    group_name: cand.group.clone(),
                    model: cand.model.clone(),
                    key_slot,
                    oauth_cfg,
                    codex_collect_sse: false,
                    target,
                    path: "/v1/chat/completions".to_owned(),
                    mode: Some(bridge::Mode::GeminiToChat),
                    body: translated,
                    headers: h,
                    streaming: gemini_streaming,
                    include_usage: false,
                })
            }
        };
    }
    let ensure_chat_stream_usage = route == "/v1/chat/completions"
        && matches!(
            cand.provider.protocol,
            registry::Protocol::Openai | registry::Protocol::OpenaiResponses
        );
    let rewritten = rewrite_model(original_body, &cand.model, ensure_chat_stream_usage)
        .ok_or(PrepError::Translate)?;

    match (route, cand.provider.protocol) {
        ("/v1/messages", registry::Protocol::Anthropic) => {
            let mut h = client_headers.clone();
            if cand.provider.auth != registry::AuthMode::Passthrough {
                h.remove(header::COOKIE);
            }
            if oauth_cfg.is_some() {
                // OAuth headers are applied lazily right before dispatch.
            } else if let Some(key) = provider_key {
                let val: HeaderValue = key.parse().map_err(|_| PrepError::Translate)?;
                h.insert("x-api-key", val);
                h.remove(header::AUTHORIZATION);
            }
            if !h.contains_key("anthropic-version") {
                h.insert("anthropic-version", "2023-06-01".parse().unwrap());
            }
            Ok(PreparedCandidate {
                provider_name: cand.provider.name.clone(),
                group_name: cand.group.clone(),
                model: cand.model.clone(),
                key_slot,
                oauth_cfg,
                codex_collect_sse: false,
                target,
                path: path.to_owned(),
                mode: None,
                body: rewritten,
                headers: h,
                streaming: false,
                include_usage: false,
            })
        }
        (
            "/v1/chat/completions",
            registry::Protocol::Openai | registry::Protocol::OpenaiResponses,
        ) => {
            if is_codex_oauth {
                return Err(PrepError::BridgeReject(
                    "codex_oauth_requires_responses",
                    "Codex OAuth subscription endpoints support /v1/responses and /v1/messages",
                ));
            }
            let mut h = client_headers.clone();
            if cand.provider.auth != registry::AuthMode::Passthrough {
                h.remove(header::COOKIE);
            }
            if oauth_cfg.is_some() {
                // OAuth headers are applied lazily right before dispatch.
            } else if let Some(key) = provider_key {
                let val: HeaderValue = format!("Bearer {key}")
                    .parse()
                    .map_err(|_| PrepError::Translate)?;
                h.insert(header::AUTHORIZATION, val);
                h.remove("x-api-key");
            }
            Ok(PreparedCandidate {
                provider_name: cand.provider.name.clone(),
                group_name: cand.group.clone(),
                model: cand.model.clone(),
                key_slot,
                oauth_cfg,
                codex_collect_sse: false,
                target,
                path: path.to_owned(),
                mode: None,
                body: rewritten,
                headers: h,
                streaming: false,
                include_usage: false,
            })
        }
        ("/v1/responses", registry::Protocol::Openai | registry::Protocol::OpenaiResponses) => {
            if is_codex_oauth {
                let (adapted, client_streaming) =
                    oauth::adapt_codex_responses_body(&rewritten).ok_or(PrepError::Translate)?;
                let h = clean_oauth_headers(idem);
                return Ok(PreparedCandidate {
                    provider_name: cand.provider.name.clone(),
                    group_name: cand.group.clone(),
                    model: cand.model.clone(),
                    key_slot,
                    oauth_cfg,
                    codex_collect_sse: !client_streaming,
                    target,
                    path: "/responses".to_owned(),
                    mode: None,
                    body: Bytes::from(adapted),
                    headers: h,
                    streaming: true,
                    include_usage: false,
                });
            }
            let mut h = client_headers.clone();
            if cand.provider.auth != registry::AuthMode::Passthrough {
                h.remove(header::COOKIE);
            }
            if oauth_cfg.is_some() {
                // OAuth headers are applied lazily right before dispatch.
            } else if let Some(key) = provider_key {
                let val: HeaderValue = format!("Bearer {key}")
                    .parse()
                    .map_err(|_| PrepError::Translate)?;
                h.insert(header::AUTHORIZATION, val);
                h.remove("x-api-key");
            }
            Ok(PreparedCandidate {
                provider_name: cand.provider.name.clone(),
                group_name: cand.group.clone(),
                model: cand.model.clone(),
                key_slot,
                oauth_cfg,
                codex_collect_sse: false,
                target,
                path: path.to_owned(),
                mode: None,
                body: rewritten,
                headers: h,
                streaming: false,
                include_usage: false,
            })
        }
        ("/v1/messages", registry::Protocol::Openai) => {
            if cand.provider.auth == registry::AuthMode::Passthrough {
                return Err(PrepError::Auth("passthrough_cross_protocol_blocked"));
            }
            // Cross-protocol: never forward Anthropic x-api-key to an OpenAI provider.
            let h = if oauth_cfg.is_some() {
                clean_oauth_headers(idem)
            } else if let Some(key) = provider_key {
                openai_bridge_headers(&key, idem).ok_or(PrepError::Translate)?
            } else if cand.provider.is_loopback() {
                openai_noauth_headers(idem)
            } else {
                return Err(PrepError::Auth("missing_provider_credential"));
            };
            let (translated, streaming) =
                bridge::request(&rewritten).map_err(|(r, d)| PrepError::BridgeReject(r, d))?;
            Ok(PreparedCandidate {
                provider_name: cand.provider.name.clone(),
                group_name: cand.group.clone(),
                model: cand.model.clone(),
                key_slot,
                oauth_cfg,
                codex_collect_sse: false,
                target,
                path: "/v1/chat/completions".to_owned(),
                mode: Some(bridge::Mode::MessagesToChat),
                body: translated,
                headers: h,
                streaming,
                include_usage: false,
            })
        }
        ("/v1/messages", registry::Protocol::OpenaiResponses) => {
            if cand.provider.auth == registry::AuthMode::Passthrough {
                return Err(PrepError::Auth("passthrough_cross_protocol_blocked"));
            }
            // Cross-protocol: never forward Anthropic x-api-key to an OpenAI Responses provider.
            let (translated, client_streaming) = bridge::messages_to_responses_request(&rewritten)
                .map_err(|(r, d)| PrepError::BridgeReject(r, d))?;
            if is_codex_oauth {
                let (adapted, _) =
                    oauth::adapt_codex_responses_body(&translated).ok_or(PrepError::Translate)?;
                let h = clean_oauth_headers(idem);
                return Ok(PreparedCandidate {
                    provider_name: cand.provider.name.clone(),
                    group_name: cand.group.clone(),
                    model: cand.model.clone(),
                    key_slot,
                    oauth_cfg,
                    codex_collect_sse: !client_streaming,
                    target,
                    path: "/responses".to_owned(),
                    mode: Some(bridge::Mode::MessagesToResponses),
                    body: Bytes::from(adapted),
                    headers: h,
                    streaming: client_streaming,
                    include_usage: false,
                });
            }
            let h = if oauth_cfg.is_some() {
                clean_oauth_headers(idem)
            } else if let Some(key) = provider_key {
                openai_bridge_headers(&key, idem).ok_or(PrepError::Translate)?
            } else if cand.provider.is_loopback() {
                openai_noauth_headers(idem)
            } else {
                return Err(PrepError::Auth("missing_provider_credential"));
            };
            Ok(PreparedCandidate {
                provider_name: cand.provider.name.clone(),
                group_name: cand.group.clone(),
                model: cand.model.clone(),
                key_slot,
                oauth_cfg,
                codex_collect_sse: false,
                target,
                path: "/v1/responses".to_owned(),
                mode: Some(bridge::Mode::MessagesToResponses),
                body: translated,
                headers: h,
                streaming: client_streaming,
                include_usage: false,
            })
        }
        ("/v1/chat/completions", registry::Protocol::Anthropic) => {
            if cand.provider.auth == registry::AuthMode::Passthrough {
                return Err(PrepError::Auth("passthrough_cross_protocol_blocked"));
            }
            // Cross-protocol: never forward OpenAI Authorization to Anthropic.
            let h = if oauth_cfg.is_some() {
                clean_oauth_headers(idem)
            } else {
                let key = provider_key.ok_or(PrepError::Auth("missing_provider_credential"))?;
                anthropic_bridge_headers(&key, idem).ok_or(PrepError::Translate)?
            };
            let (translated, streaming, include_usage) =
                bridge::chat_request(&rewritten).map_err(|(r, d)| PrepError::BridgeReject(r, d))?;
            Ok(PreparedCandidate {
                provider_name: cand.provider.name.clone(),
                group_name: cand.group.clone(),
                model: cand.model.clone(),
                key_slot,
                oauth_cfg,
                codex_collect_sse: false,
                target,
                path: "/v1/messages".to_owned(),
                mode: Some(bridge::Mode::ChatToMessages),
                body: translated,
                headers: h,
                streaming,
                include_usage,
            })
        }
        ("/v1/responses", registry::Protocol::Anthropic) => {
            if cand.provider.auth == registry::AuthMode::Passthrough {
                return Err(PrepError::Auth("passthrough_cross_protocol_blocked"));
            }
            // Cross-protocol: never forward OpenAI Authorization to Anthropic; expand local sessions if present.
            let h = if oauth_cfg.is_some() {
                clean_oauth_headers(idem)
            } else {
                let key = provider_key.ok_or(PrepError::Auth("missing_provider_credential"))?;
                anthropic_bridge_headers(&key, idem).ok_or(PrepError::Translate)?
            };
            let (translated, streaming) =
                bridge::responses_request_with_sessions(&rewritten, Some(sessions))
                    .map_err(|(r, d)| PrepError::ResponsesReject(r, d))?;
            Ok(PreparedCandidate {
                provider_name: cand.provider.name.clone(),
                group_name: cand.group.clone(),
                model: cand.model.clone(),
                key_slot,
                oauth_cfg,
                codex_collect_sse: false,
                target,
                path: "/v1/messages".to_owned(),
                mode: Some(bridge::Mode::ResponsesToMessages),
                body: translated,
                headers: h,
                streaming,
                include_usage: false,
            })
        }
        _ => Err(PrepError::Translate),
    }
}

fn find_provider_for_bare_model<'a>(
    reg: &'a registry::Registry,
    route: &str,
    model: &str,
) -> Option<&'a registry::Provider> {
    let proto_rank = |p: registry::Protocol| -> u8 {
        match (route, p) {
            ("/v1/messages", registry::Protocol::Anthropic) => 0,
            ("/v1/responses", registry::Protocol::OpenaiResponses) => 0,
            ("/v1/responses", registry::Protocol::Openai) => 1,
            ("/v1/chat/completions", registry::Protocol::Openai) => 0,
            ("/v1/chat/completions", registry::Protocol::OpenaiResponses) => 1,
            _ => 2,
        }
    };
    reg.providers
        .values()
        .filter(|p| p.enabled && p.models.iter().any(|m| m == model))
        .min_by(|a, b| {
            proto_rank(a.protocol)
                .cmp(&proto_rank(b.protocol))
                .then_with(|| a.priority.cmp(&b.priority))
                .then_with(|| a.name.cmp(&b.name))
        })
}

fn infer_agent(route: &str) -> &'static str {
    match route {
        "/v1/messages" | "/bridge/v1/messages" => "claude",
        "/v1/responses" | "/bridge/v1/responses" => "codex",
        r if r.starts_with("/v1/responses/") => "codex",
        "/v1/chat/completions" | "/bridge/v1/chat/completions" => "opencode",
        r if gemini::parse_route(r).is_some() => "gemini",
        _ => "unknown",
    }
}

fn models_list_response(
    reg: &registry::Registry,
    headers: &HeaderMap,
    query: Option<&str>,
) -> Option<Response> {
    if reg.providers.is_empty() && reg.groups.is_empty() {
        return None;
    }

    let mut limit: Option<usize> = None;
    let mut format_override: Option<&str> = None;
    if let Some(q) = query {
        for pair in q.split('&') {
            if let Some((k, v)) = pair.split_once('=') {
                if k == "limit"
                    && let Ok(n) = v.parse::<usize>()
                {
                    limit = Some(n);
                } else if k == "format" {
                    format_override = Some(v);
                }
            }
        }
    }

    let is_anthropic = match format_override {
        Some(f) if f.eq_ignore_ascii_case("anthropic") => true,
        Some(f) if f.eq_ignore_ascii_case("openai") => false,
        _ => {
            headers.contains_key("anthropic-version")
                || headers.contains_key("x-api-key")
                || headers
                    .get(header::USER_AGENT)
                    .and_then(|v| v.to_str().ok())
                    .is_some_and(|ua| {
                        let lower = ua.to_ascii_lowercase();
                        lower.contains("claude") || lower.contains("anthropic")
                    })
        }
    };

    struct ModelEntry {
        id: String,
        display_name: String,
        description: String,
        owned_by: String,
    }

    let mut entries: Vec<ModelEntry> = Vec::new();
    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();

    let mut providers: Vec<&registry::Provider> =
        reg.providers.values().filter(|p| p.enabled).collect();
    providers.sort_by(|a, b| {
        a.priority
            .cmp(&b.priority)
            .then_with(|| a.name.cmp(&b.name))
    });

    for p in &providers {
        for m in &p.models {
            let id = format!("{}/{}", p.name, m);
            if seen.insert(id.clone()) {
                entries.push(ModelEntry {
                    id,
                    display_name: format!("{m} ({})", p.name),
                    description: format!("Provider {} ({})", p.name, p.protocol.as_str()),
                    owned_by: p.name.clone(),
                });
            }
        }
    }

    // Also include provider/model targets referenced in groups or agent routes even if
    // the provider was registered without an explicit --models list.
    for g in reg.groups.values() {
        for t in &g.targets {
            if let Some(p) = reg.providers.get(&t.provider).filter(|p| p.enabled) {
                let id = t.spec();
                if seen.insert(id.clone()) {
                    entries.push(ModelEntry {
                        id,
                        display_name: format!("{} ({})", t.model, p.name),
                        description: format!("Provider {} ({})", p.name, p.protocol.as_str()),
                        owned_by: p.name.clone(),
                    });
                }
            }
        }
    }
    for spec in reg.agent_routes.values() {
        if !spec.starts_with("group/")
            && let Some((prov, model)) = spec.split_once('/')
            && !model.is_empty()
            && model != "*"
            && model != "passthrough"
            && let Some(p) = reg.providers.get(prov).filter(|p| p.enabled)
        {
            let id = format!("{prov}/{model}");
            if seen.insert(id.clone()) {
                entries.push(ModelEntry {
                    id,
                    display_name: format!("{model} ({})", p.name),
                    description: format!("Provider {} ({})", p.name, p.protocol.as_str()),
                    owned_by: p.name.clone(),
                });
            }
        }
    }

    for g in reg.groups.values() {
        let enabled_targets: Vec<String> = g
            .targets
            .iter()
            .filter(|t| reg.providers.get(&t.provider).is_some_and(|p| p.enabled))
            .map(registry::GroupTarget::spec)
            .collect();
        if enabled_targets.is_empty() {
            continue;
        }
        let id = format!("group/{}", g.name);
        if seen.insert(id.clone()) {
            entries.push(ModelEntry {
                id: id.clone(),
                display_name: format!("{id} ({})", g.strategy.as_str()),
                description: format!(
                    "{} group: {}",
                    g.strategy.as_str(),
                    enabled_targets.join(" -> ")
                ),
                owned_by: "magpie-rust-group".to_owned(),
            });
        }
    }

    let total = entries.len();
    let has_more = if let Some(max) = limit {
        if max < total {
            entries.truncate(max);
            true
        } else {
            false
        }
    } else {
        false
    };

    let body = if is_anthropic {
        let first_id = entries.first().map(|e| e.id.clone());
        let last_id = entries.last().map(|e| e.id.clone());
        let data: Vec<Value> = entries
            .into_iter()
            .map(|e| {
                json!({
                    "id": e.id,
                    "type": "model",
                    "display_name": e.display_name,
                    "description": e.description,
                    "created_at": "2026-01-01T00:00:00Z",
                })
            })
            .collect();
        json!({
            "data": data,
            "has_more": has_more,
            "first_id": first_id,
            "last_id": last_id,
        })
    } else {
        let data: Vec<Value> = entries
            .into_iter()
            .map(|e| {
                json!({
                    "id": e.id,
                    "object": "model",
                    "created": 1_767_225_600u64,
                    "owned_by": e.owned_by,
                    "display_name": e.display_name,
                    "description": e.description,
                })
            })
            .collect();
        json!({
            "object": "list",
            "data": data,
        })
    };

    Some(([(header::CACHE_CONTROL, "no-store")], Json(body)).into_response())
}

fn caller_auth_error(status: StatusCode, code: &'static str, msg: String) -> Response {
    let error_type = if status == StatusCode::UNAUTHORIZED {
        "authentication_error"
    } else {
        "permission_error"
    };
    let mut response = (
        status,
        [("x-should-retry", "false")],
        Json(json!({
            "type": "error",
            "error": {
                "type": error_type,
                "code": code,
                "message": format!("Magpie-Rust: {msg}"),
            }
        })),
    )
        .into_response();
    response.extensions_mut().insert(status::Rejected(code));
    response
}

fn caller_quota_exceeded(
    code: &'static str,
    limit_name: &'static str,
    caller: &str,
    used: Value,
    limit: Value,
    reset_ms: u128,
    now_ms: u128,
) -> Response {
    let reset_in_secs = (reset_ms.saturating_sub(now_ms) / 1_000).max(1);
    let reset_at = share::format_utc_iso8601(reset_ms);
    let msg = format!(
        "Magpie-Rust: caller '{caller}' exceeded {limit_name} limit ({used}/{limit}). Resets at {reset_at} (in {reset_in_secs}s)."
    );
    let mut response = (
        StatusCode::TOO_MANY_REQUESTS,
        [
            ("x-should-retry", "false"),
            ("retry-after", &reset_in_secs.to_string()),
        ],
        Json(json!({
            "type": "error",
            "error": {
                "type": "rate_limit_error",
                "code": code,
                "limit_name": limit_name,
                "caller": caller,
                "used": used,
                "limit": limit,
                "reset_at": reset_at,
                "reset_in_seconds": reset_in_secs,
                "message": msg,
            }
        })),
    )
        .into_response();
    response.extensions_mut().insert(status::Rejected(code));
    response
}

const MAX_JSON_BODY_BYTES: usize = 16 * 1024 * 1024;
const MAX_BRIDGE_JSON_BODY_BYTES: usize = 4 * 1024 * 1024;

fn response_media_type(headers: &HeaderMap) -> String {
    headers
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split(';').next())
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase()
}

fn is_json_media_type(media_type: &str) -> bool {
    media_type == "application/json" || media_type.ends_with("+json")
}

async fn read_validated_json_body(
    response: reqwest::Response,
    decoding: decompress::Decoding,
    max_bytes: usize,
) -> Result<(Bytes, Value), &'static str> {
    let bytes = decoding.read(response, max_bytes).await?;
    let parsed = serde_json::from_slice(&bytes).map_err(|_| "invalid_upstream_json")?;
    Ok((bytes, parsed))
}

enum UpstreamOutcome {
    Streaming(reqwest::Response, decompress::Decoding),
    BufferedJson {
        status: StatusCode,
        headers: HeaderMap,
        bytes: Bytes,
        completed_response: Option<Value>,
        upstream_tokens: usage::Tokens,
    },
}

fn all_accounts_in_cooldown_response(
    group: Option<&str>,
    retry_after_secs: u64,
    skipped_targets: &[String],
) -> Response {
    let scope = group.map_or_else(|| "the target pool".to_owned(), |g| format!("group '{g}'"));
    let msg = format!(
        "Magpie-Rust: all accounts in {scope} are cooling down after HTTP 429; retry after {retry_after_secs}s."
    );
    let mut response = (
        StatusCode::TOO_MANY_REQUESTS,
        [("retry-after", retry_after_secs.to_string())],
        Json(json!({
            "type": "error",
            "error": {
                "type": "rate_limit_error",
                "code": "all_accounts_in_cooldown",
                "reason": "all_accounts_in_cooldown",
                "retry_after_seconds": retry_after_secs,
                "message": msg,
            }
        })),
    )
        .into_response();
    if !skipped_targets.is_empty()
        && let Ok(val) = skipped_targets.join(",").parse()
    {
        response
            .headers_mut()
            .insert("x-magpie-skipped-targets", val);
    }
    response
        .extensions_mut()
        .insert(status::Rejected("all_accounts_in_cooldown"));
    response
}

#[allow(clippy::too_many_arguments)]
fn record_upstream_body_failure(
    state: &Gateway,
    method: &Method,
    route: &str,
    estimate: u64,
    attempts: u32,
    req_started: Instant,
    task_id: Option<String>,
    ticket: Option<task::Ticket>,
    mut ledger_ctx: ledger::RecordContext,
    active_mode: Option<bridge::Mode>,
    reason: &'static str,
    did_failover: bool,
    redacted_count: u64,
    did_oauth_refresh: bool,
    failover_diag_headers: &[(&'static str, String)],
) -> Response {
    let duration_ms = req_started.elapsed().as_secs_f64() * 1000.0;
    ledger_ctx.ttfb_ms = Some((duration_ms * 1000.0).round() / 1000.0);
    state.usage_ledger.record_completion_detailed(
        &ledger_ctx,
        StatusCode::BAD_GATEWAY.as_u16(),
        true,
        0,
        None,
        None,
        None,
        None,
        Some(duration_ms),
    );
    if let Some(t) = ticket {
        state.tasks.record_output(t, 0, usage::Tokens::default());
    }
    let mut flags = Vec::new();
    if did_failover {
        flags.push("failover".to_owned());
    }
    if redacted_count > 0 {
        flags.push("redacted".to_owned());
    }
    if did_oauth_refresh {
        flags.push("oauth_refresh".to_owned());
    }
    state.requests.push_trace(
        status::TraceStart {
            method: method.as_str().to_owned(),
            path: public_path(route).to_owned(),
            client: ledger_ctx.client.clone(),
            agent: ledger_ctx.agent.clone(),
            request_model: ledger_ctx.request_model.clone(),
            provider: Some(ledger_ctx.provider.clone()),
            routed_model: ledger_ctx.model.clone(),
            account: ledger_ctx.account.clone(),
            group: ledger_ctx.group.clone(),
            status: StatusCode::BAD_GATEWAY.as_u16(),
            ttfb_ms: duration_ms,
            reason: Some(reason),
            task: task_id,
            flags,
        },
        true,
    );
    log(
        route,
        StatusCode::BAD_GATEWAY,
        estimate,
        attempts,
        Some(reason),
    );
    let mut resp = if let Some(mode) = active_mode {
        bridge::mode_error(mode, StatusCode::BAD_GATEWAY)
    } else {
        failure(
            StatusCode::BAD_GATEWAY,
            reason,
            attempts.into(),
            attempts.into(),
            "attempts",
        )
    };
    for (name, value) in failover_diag_headers {
        if let Ok(val) = value.parse() {
            resp.headers_mut().insert(*name, val);
        }
    }
    resp.extensions_mut().insert(status::TraceRecorded);
    resp
}

async fn proxy(State(state): State<Arc<Gateway>>, request: Request) -> Response {
    let req_started = Instant::now();
    let (parts, body) = request.into_parts();
    let raw_route = parts.uri.path();
    let (path_agent, route) = strip_agent_prefix(raw_route);
    let reg_snap = state.registry.snapshot();
    let peer_is_loopback = parts
        .extensions
        .get::<axum::extract::ConnectInfo<SocketAddr>>()
        .is_none_or(|info| info.0.ip().is_loopback());
    let share_active = state.share_enabled(&reg_snap);
    let require_local = state.require_key_local(&reg_snap);
    let extracted_key = share::extract_caller_key(&parts.headers);
    let explicit_caller_key = extracted_key
        .as_ref()
        .is_some_and(|(k, src)| *src == share::KeySource::XMagpieKey || k.starts_with("mgp_"));
    let must_auth = (share_active && (!peer_is_loopback || require_local)) || explicit_caller_key;
    let mut authenticated_caller: Option<share::CallerKey> = None;
    let mut strip_key_source: Option<share::KeySource> = None;
    if must_auth {
        let Some((raw_key, src)) = extracted_key else {
            log(
                route,
                StatusCode::UNAUTHORIZED,
                0,
                0,
                Some("invalid_caller_key"),
            );
            return caller_auth_error(
                StatusCode::UNAUTHORIZED,
                "invalid_caller_key",
                "missing caller key. Create one with `magpie-rust key add <name>` and pass it via `Authorization: Bearer <key>`, `x-api-key`, or `x-magpie-key`.".into(),
            );
        };
        let Some(caller) = share::verify_caller_key(&reg_snap.caller_keys, &raw_key) else {
            log(
                route,
                StatusCode::UNAUTHORIZED,
                0,
                0,
                Some("invalid_caller_key"),
            );
            return caller_auth_error(
                StatusCode::UNAUTHORIZED,
                "invalid_caller_key",
                "invalid caller key. Check active keys with `magpie-rust key list` or create one with `magpie-rust key add <name>`.".into(),
            );
        };
        // Check per-caller daily token and monthly USD limits before reading body or forwarding.
        let now_ms = share::now_unix_ms();
        if let Some(daily_limit) = caller.daily_tokens {
            let (day_start, day_end) = share::utc_day_window(now_ms);
            let (used_tokens, _) = state
                .usage_ledger
                .caller_window_usage(&caller.name, day_start);
            if used_tokens >= daily_limit {
                log(
                    route,
                    StatusCode::TOO_MANY_REQUESTS,
                    0,
                    0,
                    Some("caller_daily_tokens_exceeded"),
                );
                return caller_quota_exceeded(
                    "caller_daily_tokens_exceeded",
                    "daily_tokens",
                    &caller.name,
                    json!(used_tokens),
                    json!(daily_limit),
                    day_end,
                    now_ms,
                );
            }
        }
        if let Some(monthly_limit) = caller.monthly_usd {
            let (month_start, month_end) = share::utc_month_window(now_ms);
            let (_, used_usd) = state
                .usage_ledger
                .caller_window_usage(&caller.name, month_start);
            if used_usd >= monthly_limit {
                log(
                    route,
                    StatusCode::TOO_MANY_REQUESTS,
                    0,
                    0,
                    Some("caller_monthly_usd_exceeded"),
                );
                return caller_quota_exceeded(
                    "caller_monthly_usd_exceeded",
                    "monthly_usd",
                    &caller.name,
                    json!((used_usd * 10_000.0).round() / 10_000.0),
                    json!(monthly_limit),
                    month_end,
                    now_ms,
                );
            }
        }
        authenticated_caller = Some(caller.clone());
        strip_key_source = Some(src);
    }

    if parts.method == Method::GET
        && route == "/v1/models"
        && let Some(resp) = models_list_response(&reg_snap, &parts.headers, parts.uri.query())
    {
        log(route, StatusCode::OK, 0, 0, None);
        return resp;
    }
    let raw_path = parts
        .uri
        .path_and_query()
        .map_or("/", |value| value.as_str());
    let path = if path_agent.is_some() {
        let prefix_len = raw_route.len() - route.len();
        &raw_path[prefix_len..]
    } else {
        raw_path
    };
    let header_agent = parts
        .headers
        .get("x-magpie-agent")
        .or_else(|| parts.headers.get(legacy::LEGACY_AGENT_HEADER))
        .and_then(|v| v.to_str().ok())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    let explicit_agent = header_agent.or_else(|| path_agent.map(str::to_owned));
    let resolved_agent = explicit_agent
        .clone()
        .unwrap_or_else(|| infer_agent(route).to_owned());
    let user_agent = parts
        .headers
        .get(header::USER_AGENT)
        .and_then(|v| v.to_str().ok())
        .map(str::to_owned);
    let client_name =
        observability::normalize_client(&resolved_agent, user_agent.as_deref()).to_owned();

    let task_key = match task::identify(&parts.headers) {
        Ok(key) => key,
        Err(()) => {
            let reason = "invalid_task_id";
            log(route, REJECTED, 0, 0, Some(reason));
            return failure(REJECTED, reason, 0, 64, "characters");
        }
    };
    let task_id_str = task_key.as_ref().map(|(_, id)| id.clone());
    let limit = state.config.max_request_bytes;
    let declared = parts
        .headers
        .get(header::CONTENT_LENGTH)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse::<u64>().ok());
    if let Some(size) = declared.filter(|size| *size > limit) {
        return body_failure(route, REJECTED, "request_bytes_exceeded", size, limit);
    }
    let body = match to_bytes(body, limit as usize).await {
        Ok(body) => body,
        Err(err)
            if err
                .source()
                .is_some_and(|source| source.is::<LengthLimitError>()) =>
        {
            return body_failure(route, REJECTED, "request_bytes_exceeded", limit + 1, limit);
        }
        Err(_) => {
            return body_failure(
                route,
                StatusCode::BAD_REQUEST,
                "request_body_error",
                0,
                limit,
            );
        }
    };
    let estimate = body.len() as u64;
    let parsed_json_body: Option<Value> = if parts.method == Method::POST
        && matches!(
            route,
            "/v1/messages" | "/v1/chat/completions" | "/v1/responses"
        ) {
        if body.iter().all(u8::is_ascii_whitespace) {
            let reason = "invalid_request_json";
            log(route, REJECTED, estimate, 0, Some(reason));
            return invalid_json_failure(
                reason,
                format!("request body for POST {route} is empty; expected a JSON object."),
                estimate,
            );
        }
        match serde_json::from_slice::<Value>(&body) {
            Ok(val) if val.is_object() => Some(val),
            Ok(_) => {
                let reason = "invalid_request_json";
                log(route, REJECTED, estimate, 0, Some(reason));
                return invalid_json_failure(
                    reason,
                    format!("request body for POST {route} must be a JSON object."),
                    estimate,
                );
            }
            Err(err) => {
                let reason = "invalid_request_json";
                log(route, REJECTED, estimate, 0, Some(reason));
                return invalid_json_failure(
                    reason,
                    format!("invalid JSON request body for POST {route}: {err}."),
                    estimate,
                );
            }
        }
    } else {
        None
    };
    let duplicate_key = state.duplicate_key(
        &parts.method,
        path,
        &parts.headers,
        &body,
        task_key.as_ref().map(|(key, _)| key),
    );
    let ticket = match state.tasks.admit(
        task_key.as_ref(),
        estimate,
        state.config.max_task_requests.into(),
        state.config.max_task_input_bytes,
        || state.check_duplicate(duplicate_key),
    ) {
        Ok(ticket) => ticket,
        Err((reason, count, cap, unit)) => {
            log(route, REJECTED, estimate, 0, Some(reason));
            return failure(REJECTED, reason, count, cap, unit);
        }
    };

    let mut headers = end_to_end(&parts.headers);
    headers.remove(task::HEADER);
    headers.remove(legacy::LEGACY_TASK_HEADER);
    headers.remove("x-magpie-agent");
    headers.remove(legacy::LEGACY_AGENT_HEADER);
    headers.remove("x-magpie-key");
    if let Some(src) = strip_key_source {
        match src {
            share::KeySource::Authorization => {
                headers.remove(header::AUTHORIZATION);
            }
            share::KeySource::XApiKey => {
                headers.remove("x-api-key");
            }
            share::KeySource::XMagpieKey => {}
        }
    }
    headers.remove(header::HOST);
    headers.remove(header::CONTENT_LENGTH);
    // Inspect SSE as plain text even if the downstream accepts compression.
    headers.insert(header::ACCEPT_ENCODING, "identity".parse().unwrap());
    let idem = headers.get("idempotency-key").cloned();
    if route.starts_with("/bridge/v1/responses/") {
        let reason = "unsupported_stateful_responses";
        log(route, REJECTED, estimate, 0, Some(reason));
        return bridge::responses_reject(
            reason,
            "stateful response sub-resources (retrieve, delete, cancel, input_items) are not supported by the stateless Responses bridge",
        );
    }
    let explicit_mode = match route {
        "/bridge/v1/messages" => Some(bridge::Mode::MessagesToChat),
        "/bridge/v1/chat/completions" => Some(bridge::Mode::ChatToMessages),
        "/bridge/v1/responses" => Some(bridge::Mode::ResponsesToMessages),
        _ => None,
    };

    let gemini_route = gemini::parse_route(route);
    let request_model = gemini_route.as_ref().map(|(m, _)| m.clone()).or_else(|| {
        if let Some(v) = &parsed_json_body {
            v["model"].as_str().map(str::to_owned)
        } else {
            serde_json::from_slice::<Value>(&body)
                .ok()
                .and_then(|v| v["model"].as_str().map(str::to_owned))
        }
    });
    let pending_responses_turn = if parts.method == Method::POST
        && matches!(route, "/v1/responses" | "/bridge/v1/responses")
    {
        sessions::capture_request_turn(&body)
    } else {
        None
    };

    let privacy_on = state.privacy_enabled(&reg_snap);
    let (body, redacted_count) = if privacy_on && parts.method == Method::POST {
        state.privacy.redact_request_json(&body)
    } else {
        (body, 0)
    };

    let replay = matches!(parts.method, Method::GET | Method::HEAD)
        || state.config.shared_idempotency
            && idem
                .as_ref()
                .and_then(|v| v.to_str().ok())
                .is_some_and(|v| !v.trim().is_empty());
    let attempt_limit = state.config.max_attempts.min(state.config.retries + 1);
    let mut attempts = 0;

    // Check multi-provider / routing-group / agent-route dispatch first.
    // Match on path only so query parameters such as Claude Code's `?beta=true` are preserved.
    let mut pool_dispatch: Option<(Vec<PreparedCandidate>, bool, Vec<String>)> = None;
    if explicit_mode.is_none()
        && parts.method == Method::POST
        && (matches!(
            route,
            "/v1/messages" | "/v1/chat/completions" | "/v1/responses"
        ) || gemini_route.is_some())
    {
        let reg = &reg_snap;
        let explicit_gateway_prefix = request_model.as_deref().is_some_and(|m| {
            m.starts_with("magpie-rust/")
                || m.starts_with("magpie/")
                || legacy::strip_model_prefix(m).is_some()
        });
        let normalized_model = request_model.as_deref().map(|m| {
            m.strip_prefix("magpie-rust/")
                .or_else(|| m.strip_prefix("magpie/"))
                .or_else(|| legacy::strip_model_prefix(m))
                .unwrap_or(m)
        });
        let bound_agent_route = explicit_agent
            .as_deref()
            .and_then(|agent| reg.agent_routes.get(agent))
            .or_else(|| reg.agent_routes.get(&resolved_agent))
            .or_else(|| {
                (route == "/v1/chat/completions"
                    && explicit_agent.is_none()
                    && !reg.agent_routes.contains_key("opencode"))
                .then(|| reg.agent_routes.get("gemini"))
                .flatten()
            });
        let target_spec: Option<String> = if let Some(m) = normalized_model
            && m.starts_with("group/")
        {
            Some(m.to_owned())
        } else if let Some(m) = normalized_model
            && let Some((prov, rest)) = m.split_once('/')
            && !prov.is_empty()
            && !rest.is_empty()
            && reg.providers.contains_key(prov)
        {
            Some(m.to_owned())
        } else if let Some(m) = normalized_model
            && let Some((prov, rest)) = m.split_once('/')
            && !prov.is_empty()
            && !rest.is_empty()
            && !reg.providers.is_empty()
            && (explicit_gateway_prefix
                || (!bound_agent_route.is_some_and(|b| b == "passthrough" || b.ends_with("/*"))
                    && !reg
                        .providers
                        .values()
                        .any(|p| p.enabled && p.models.iter().any(|pm| pm == m))))
        {
            Some(m.to_owned())
        } else if let Some(bound) = bound_agent_route {
            Some(bound.clone())
        } else if let Some(m) = normalized_model
            && let Some(prov) = find_provider_for_bare_model(reg, route, m)
        {
            Some(format!("{}/{m}", prov.name))
        } else {
            None
        };

        if let Some(caller) = &authenticated_caller
            && !caller.allows_model(target_spec.as_deref(), request_model.as_deref())
        {
            log(
                route,
                StatusCode::FORBIDDEN,
                estimate,
                0,
                Some("caller_model_forbidden"),
            );
            return caller_auth_error(
                StatusCode::FORBIDDEN,
                "caller_model_forbidden",
                format!(
                    "caller '{}' is not permitted to use this model (allowed: {}). Update with `magpie-rust key add {} --models ...`.",
                    caller.name,
                    caller.models.join(", "),
                    caller.name
                ),
            );
        }

        if let Some(spec) = target_spec {
            match state
                .registry
                .resolve_in_registry(&reg_snap, &spec, Some(&state.usage_ledger))
            {
                Err(reason) => {
                    log(route, REJECTED, estimate, 0, Some(reason));
                    return failure(REJECTED, reason, 0, 0, "routes");
                }
                Ok(Some((candidates, is_group))) => {
                    let mut prepared = Vec::new();
                    let mut skipped_targets = Vec::new();
                    let mut first_err: Option<PrepError> = None;
                    for cand in &candidates {
                        match prepare_candidates_for_target(
                            route,
                            path,
                            &body,
                            &headers,
                            idem.as_ref(),
                            cand,
                            &state.sessions,
                            &state.oauth,
                        ) {
                            Ok(mut list) => prepared.append(&mut list),
                            Err(e) => {
                                let (code, detail) = e.describe();
                                paths::write_stderr_line(json!({
                                    "event": "candidate_skipped",
                                    "group": cand.group,
                                    "provider": cand.provider.name,
                                    "model": cand.model,
                                    "protocol": cand.provider.protocol.as_str(),
                                    "route": public_path(route),
                                    "reason": code,
                                    "detail": detail,
                                }));
                                skipped_targets.push(format!("{}:{code}", cand.provider.name));
                                if first_err.is_none() {
                                    first_err = Some(e);
                                }
                            }
                        }
                    }
                    if prepared.is_empty() {
                        let skipped_hdr = skipped_targets.join(",");
                        let mut resp = match first_err {
                            Some(PrepError::ResponsesReject(reason, detail)) => {
                                log(route, REJECTED, estimate, 0, Some(reason));
                                bridge::responses_reject(reason, detail)
                            }
                            Some(PrepError::BridgeReject(reason, detail)) => {
                                log(route, REJECTED, estimate, 0, Some(reason));
                                (
                                    REJECTED,
                                    [("x-should-retry", "false")],
                                    Json(json!({
                                        "type": "error",
                                        "error": {
                                            "type": "invalid_request_error",
                                            "code": reason,
                                            "message": format!("Magpie-Rust: cross-protocol bridge rejected request: {detail}"),
                                        }
                                    })),
                                )
                                    .into_response()
                            }
                            Some(PrepError::Auth(reason)) => {
                                log(route, StatusCode::UNAUTHORIZED, estimate, 0, Some(reason));
                                failure(StatusCode::UNAUTHORIZED, reason, 0, 0, "credentials")
                            }
                            _ => {
                                let reason = "bridge_translation_failed";
                                log(route, REJECTED, estimate, 0, Some(reason));
                                failure(REJECTED, reason, 0, 0, "request")
                            }
                        };
                        if !skipped_hdr.is_empty()
                            && let Ok(val) = skipped_hdr.parse()
                        {
                            resp.headers_mut().insert("x-magpie-skipped-targets", val);
                        }
                        return resp;
                    }
                    pool_dispatch = Some((prepared, is_group, skipped_targets));
                }
                Ok(None) => {}
            }
        }
    }

    let allow_5xx_replay = replay || state.config.failover_on_5xx;
    let mut failover_diag_headers: Vec<(&'static str, String)> = Vec::new();
    let mut did_failover = false;
    let mut did_oauth_refresh = false;
    let mut retry_after_override: Option<u64> = None;

    let (
        upstream_outcome,
        active_mode,
        active_streaming,
        active_include_usage,
        active_is_codex_oauth,
        active_codex_collect_sse,
        mut ledger_ctx,
        routed_meta,
    ) = if let Some((mut prepared, is_group, mut skipped_targets)) = pool_dispatch {
        let original_cooldown_keys: Vec<String> = prepared
            .iter()
            .map(|c| observability::cooldown_key(&c.provider_name, c.key_slot))
            .collect();
        if is_group || prepared.len() > 1 {
            let mut ready = Vec::with_capacity(prepared.len());
            let mut cooling: Vec<(String, u64)> = Vec::new();
            let first_provider = prepared[0].provider_name.clone();
            let first_group = prepared[0].group_name.clone();
            let first_model = prepared[0].model.clone();
            let first_account = if let Some(ref ocfg) = prepared[0].oauth_cfg {
                Some(format!("oauth:{}", ocfg.provider.as_str()))
            } else {
                prepared[0]
                    .key_slot
                    .map(|(slot, total)| format!("key{slot}/{total}"))
            };
            for cand in prepared {
                let ck = observability::cooldown_key(&cand.provider_name, cand.key_slot);
                if let Some(rem_ms) = state.cooldowns.remaining_ms(&ck) {
                    let rem_secs = rem_ms.div_ceil(1_000).max(1);
                    skipped_targets.push(format!("{ck}:cooldown_{rem_secs}s"));
                    cooling.push((ck, rem_ms));
                } else {
                    ready.push(cand);
                }
            }
            if ready.is_empty() {
                let min_rem_ms = cooling.iter().map(|(_, ms)| *ms).min().unwrap_or(1_000);
                let retry_after_secs = min_rem_ms.div_ceil(1_000).max(1);
                let cd_ctx = ledger::RecordContext {
                    provider: first_provider,
                    group: first_group.clone(),
                    agent: resolved_agent.clone(),
                    client: client_name.clone(),
                    caller: authenticated_caller.as_ref().map(|c| c.name.clone()),
                    model: Some(first_model),
                    request_model: request_model.clone(),
                    account: first_account,
                    route: public_path(route).to_owned(),
                    input_bytes: estimate,
                    price: None,
                    ttfb_ms: None,
                };
                state.usage_ledger.record_completion(
                    &cd_ctx,
                    StatusCode::TOO_MANY_REQUESTS.as_u16(),
                    true,
                    0,
                    None,
                    None,
                );
                if let Some(t) = ticket {
                    state.tasks.record_output(t, 0, usage::Tokens::default());
                }
                log(
                    route,
                    StatusCode::TOO_MANY_REQUESTS,
                    estimate,
                    0,
                    Some("all_accounts_in_cooldown"),
                );
                return all_accounts_in_cooldown_response(
                    first_group.as_deref(),
                    retry_after_secs,
                    &skipped_targets,
                );
            }
            prepared = ready;
        }
        let mut idx = 0usize;
        let mut local_attempts = 0u32;
        let mut oauth_ready_for_idx = false;
        let mut oauth_refreshed_for_idx = false;
        let total_targets = prepared.len();
        let chosen_response = loop {
            let cand_provider_name = prepared[idx].provider_name.clone();
            let cand_group_name = prepared[idx].group_name.clone();
            let cand_model = prepared[idx].model.clone();
            let cand_key_slot = prepared[idx].key_slot;
            let cand_account = if let Some(ref ocfg) = prepared[idx].oauth_cfg {
                Some(format!("oauth:{}", ocfg.provider.as_str()))
            } else {
                cand_key_slot.map(|(slot, total)| format!("key{slot}/{total}"))
            };
            let cand_target = prepared[idx].target.clone();
            let cand_path = prepared[idx].path.clone();
            let cand_mode = prepared[idx].mode;
            let next_meta = prepared
                .get(idx + 1)
                .map(|n| (n.provider_name.clone(), n.key_slot, n.target.clone()));
            let cand_ctx = ledger::RecordContext {
                provider: cand_provider_name.clone(),
                group: cand_group_name.clone(),
                agent: resolved_agent.clone(),
                client: client_name.clone(),
                caller: authenticated_caller.as_ref().map(|c| c.name.clone()),
                model: Some(cand_model.clone()),
                request_model: request_model.clone(),
                account: cand_account,
                route: public_path(route).to_owned(),
                input_bytes: estimate,
                price: pricing::resolve_price_for_auth(
                    &reg_snap.pricing_overrides,
                    &cand_provider_name,
                    Some(cand_model.as_str()),
                    prepared[idx].oauth_cfg.is_some(),
                ),
                ttfb_ms: None,
            };
            let refresh_timeout =
                Duration::from_secs(state.config.upstream_timeout_secs).min(oauth::REFRESH_TIMEOUT);
            if !oauth_ready_for_idx && let Some(raw_ocfg) = prepared[idx].oauth_cfg.clone() {
                match state
                    .oauth
                    .ensure_fresh_with_timeout(
                        &state.client,
                        &cand_provider_name,
                        &raw_ocfg,
                        refresh_timeout,
                    )
                    .await
                {
                    Ok(fresh_cfg) => {
                        if let Err(err) =
                            apply_oauth_headers(&mut prepared[idx].headers, &fresh_cfg)
                        {
                            let (code, detail) = err.describe();
                            paths::write_stderr_line(json!({
                                "event": "candidate_skipped",
                                "group": cand_group_name,
                                "provider": cand_provider_name,
                                "model": cand_model,
                                "route": public_path(route),
                                "reason": code,
                                "detail": detail,
                            }));
                            skipped_targets.push(format!("{cand_provider_name}:{code}"));
                            if let Some((ref next_provider, _, ref next_target)) = next_meta {
                                state.usage_ledger.record_failover(&cand_ctx, 401);
                                state.history.lock().unwrap().change_named(
                                    &cand_target,
                                    next_target,
                                    code,
                                    cand_group_name.as_deref(),
                                    &cand_provider_name,
                                    next_provider,
                                );
                                idx += 1;
                                local_attempts = 0;
                                oauth_ready_for_idx = false;
                                oauth_refreshed_for_idx = false;
                                continue;
                            }
                            state.usage_ledger.record_completion(
                                &cand_ctx,
                                StatusCode::UNAUTHORIZED.as_u16(),
                                true,
                                0,
                                None,
                                None,
                            );
                            log(
                                route,
                                StatusCode::UNAUTHORIZED,
                                estimate,
                                attempts,
                                Some(code),
                            );
                            return failure(StatusCode::UNAUTHORIZED, code, 0, 0, "credentials");
                        }
                        prepared[idx].oauth_cfg = Some(fresh_cfg);
                        oauth_ready_for_idx = true;
                    }
                    Err(refresh_err) => {
                        paths::write_stderr_line(json!({
                            "event": "oauth_refresh_failed",
                            "provider": cand_provider_name,
                            "detail": refresh_err,
                        }));
                        skipped_targets.push(format!("{cand_provider_name}:oauth_refresh_failed"));
                        if let Some((ref next_provider, _, ref next_target)) = next_meta {
                            state.usage_ledger.record_failover(&cand_ctx, 401);
                            state.history.lock().unwrap().change_named(
                                &cand_target,
                                next_target,
                                "oauth_refresh_failed",
                                cand_group_name.as_deref(),
                                &cand_provider_name,
                                next_provider,
                            );
                            idx += 1;
                            local_attempts = 0;
                            oauth_ready_for_idx = false;
                            oauth_refreshed_for_idx = false;
                            continue;
                        }
                        state.usage_ledger.record_completion(
                            &cand_ctx,
                            StatusCode::UNAUTHORIZED.as_u16(),
                            true,
                            0,
                            None,
                            None,
                        );
                        log(
                            route,
                            StatusCode::UNAUTHORIZED,
                            estimate,
                            attempts,
                            Some("oauth_refresh_failed"),
                        );
                        let mut resp = caller_auth_error(
                            StatusCode::UNAUTHORIZED,
                            "oauth_refresh_failed",
                            refresh_err,
                        );
                        if !skipped_targets.is_empty()
                            && let Ok(val) = skipped_targets.join(",").parse()
                        {
                            resp.headers_mut().insert("x-magpie-skipped-targets", val);
                        }
                        return resp;
                    }
                }
            }
            let cand_oauth = prepared[idx].oauth_cfg.clone();
            let cand_headers = prepared[idx].headers.clone();
            let cand_body = prepared[idx].body.clone();
            attempts += 1;
            local_attempts += 1;
            let req = state
                .client
                .request(
                    parts.method.clone(),
                    format!(
                        "{}{}",
                        cand_target.as_str().trim_end_matches('/'),
                        cand_path
                    ),
                )
                .headers(cand_headers)
                .body(cand_body)
                .send();
            let timeout_secs = state.config.upstream_timeout_secs;
            let sent = match tokio::time::timeout(Duration::from_secs(timeout_secs), req).await {
                Ok(result) => result,
                Err(_) => {
                    if let Some((next_provider, _, next_target)) =
                        next_meta.as_ref().filter(|_| allow_5xx_replay)
                    {
                        state.usage_ledger.record_failover(&cand_ctx, 504);
                        state.history.lock().unwrap().change_named(
                            &cand_target,
                            next_target,
                            "header_timeout",
                            cand_group_name.as_deref(),
                            &cand_provider_name,
                            next_provider,
                        );
                        idx += 1;
                        local_attempts = 0;
                        oauth_ready_for_idx = false;
                        oauth_refreshed_for_idx = false;
                        continue;
                    }
                    state.usage_ledger.record_completion(
                        &cand_ctx,
                        StatusCode::GATEWAY_TIMEOUT.as_u16(),
                        true,
                        0,
                        None,
                        None,
                    );
                    log(
                        route,
                        StatusCode::GATEWAY_TIMEOUT,
                        estimate,
                        attempts,
                        Some("header_timeout"),
                    );
                    if let Some(mode) = cand_mode {
                        return bridge::mode_error(mode, StatusCode::GATEWAY_TIMEOUT);
                    }
                    return failure(
                        StatusCode::GATEWAY_TIMEOUT,
                        "header_timeout",
                        timeout_secs,
                        timeout_secs,
                        "seconds",
                    );
                }
            };
            match sent {
                Ok(response) => {
                    // Reactive pure-Rust OAuth token refresh on HTTP 401 (serialized per provider).
                    if response.status() == StatusCode::UNAUTHORIZED
                        && !oauth_refreshed_for_idx
                        && let Some(ref ocfg) = cand_oauth
                    {
                        oauth_refreshed_for_idx = true;
                        let failed_tok = ocfg.access_token.clone();
                        match state
                            .oauth
                            .refresh_provider_with_timeout(
                                &state.client,
                                &cand_provider_name,
                                ocfg,
                                failed_tok.as_deref(),
                                false,
                                refresh_timeout,
                            )
                            .await
                        {
                            Ok(fresh_cfg) => {
                                if apply_oauth_headers(&mut prepared[idx].headers, &fresh_cfg)
                                    .is_ok()
                                {
                                    prepared[idx].oauth_cfg = Some(fresh_cfg);
                                    paths::write_stderr_line(json!({
                                        "event": "oauth_token_refreshed",
                                        "provider": cand_provider_name,
                                    }));
                                    failover_diag_headers
                                        .push(("x-magpie-oauth-refreshed", "1".to_owned()));
                                    did_oauth_refresh = true;
                                    continue;
                                }
                            }
                            Err(refresh_err) => {
                                paths::write_stderr_line(json!({
                                    "event": "oauth_refresh_failed",
                                    "provider": cand_provider_name,
                                    "detail": refresh_err,
                                }));
                                if let Some((ref next_provider, _, ref next_target)) = next_meta {
                                    state.usage_ledger.record_failover(&cand_ctx, 401);
                                    state.history.lock().unwrap().change_named(
                                        &cand_target,
                                        next_target,
                                        "oauth_refresh_failed",
                                        cand_group_name.as_deref(),
                                        &cand_provider_name,
                                        next_provider,
                                    );
                                    idx += 1;
                                    local_attempts = 0;
                                    oauth_ready_for_idx = false;
                                    oauth_refreshed_for_idx = false;
                                    continue;
                                }
                                state.usage_ledger.record_completion(
                                    &cand_ctx,
                                    StatusCode::UNAUTHORIZED.as_u16(),
                                    true,
                                    0,
                                    None,
                                    None,
                                );
                                log(
                                    route,
                                    StatusCode::UNAUTHORIZED,
                                    estimate,
                                    attempts,
                                    Some("oauth_refresh_failed"),
                                );
                                return caller_auth_error(
                                    StatusCode::UNAUTHORIZED,
                                    "oauth_refresh_failed",
                                    refresh_err,
                                );
                            }
                        }
                    }

                    // Passively capture upstream rate-limit and subscription window headers
                    // on every response (including 429s before failover).
                    state
                        .rate_limits
                        .observe_headers(&cand_provider_name, response.headers());
                    if response.status() == StatusCode::TOO_MANY_REQUESTS {
                        let ck = observability::cooldown_key(&cand_provider_name, cand_key_slot);
                        if let Some(cd) = state.cooldowns.record_429(
                            &ck,
                            &cand_provider_name,
                            cand_ctx.account.as_deref(),
                            cand_group_name.as_deref(),
                            response.headers(),
                        ) {
                            paths::write_stderr_line(json!({
                                "event": "account_cooldown",
                                "key": cd.key,
                                "provider": cd.provider,
                                "account": cd.account,
                                "group": cd.group,
                                "retry_after_seconds": cd.retry_after_seconds,
                            }));
                        }
                    }

                    let status_code = response.status().as_u16();
                    let next_is_same_provider_key =
                        next_meta.as_ref().is_some_and(|(np, nks, _)| {
                            *np == cand_provider_name && *nks != cand_key_slot
                        });
                    let oauth_group_auth_failover =
                        is_group && cand_oauth.is_some() && next_meta.is_some();
                    let (response, reason) =
                        if (is_group || allow_5xx_replay || next_is_same_provider_key)
                            && next_meta.is_some()
                        {
                            routes::classify_for_failover(
                                response,
                                next_is_same_provider_key || oauth_group_auth_failover,
                            )
                            .await
                        } else {
                            (response, None)
                        };
                    if let (Some((next_provider, next_key_slot, next_target)), Some(reason)) =
                        (&next_meta, reason)
                    {
                        let can_failover = if (next_is_same_provider_key
                            && matches!(
                                reason,
                                "http_429" | "quota_exhausted" | "http_401" | "http_403"
                            ))
                            || (oauth_group_auth_failover
                                && matches!(reason, "http_401" | "http_403"))
                        {
                            true
                        } else if is_group {
                            is_safe_unprocessed_failover(reason) || allow_5xx_replay
                        } else {
                            allow_5xx_replay
                        };
                        if can_failover {
                            did_failover = true;
                            state.usage_ledger.record_failover(&cand_ctx, status_code);
                            let from_label = match cand_key_slot {
                                Some((slot, total)) if next_is_same_provider_key => {
                                    format!("{}#key{slot}/{total}", cand_provider_name)
                                }
                                _ => cand_provider_name.clone(),
                            };
                            let to_label = match next_key_slot {
                                Some((slot, total)) if next_is_same_provider_key => {
                                    format!("{}#key{slot}/{total}", next_provider)
                                }
                                _ => next_provider.clone(),
                            };
                            state.history.lock().unwrap().change_named(
                                &cand_target,
                                next_target,
                                reason,
                                cand_group_name.as_deref(),
                                &from_label,
                                &to_label,
                            );
                            idx += 1;
                            local_attempts = 0;
                            oauth_ready_for_idx = false;
                            oauth_refreshed_for_idx = false;
                            continue;
                        }
                        paths::write_stderr_line(json!({
                            "event": "failover_blocked",
                            "group": cand_group_name,
                            "provider": cand_provider_name,
                            "next_provider": next_provider,
                            "reason": reason,
                            "detail": "5xx_requires_idempotency_or_failover_on_5xx",
                        }));
                        failover_diag_headers.push((
                            "x-magpie-failover-skipped",
                            format!("{reason}:requires_idempotency_or_failover_on_5xx"),
                        ));
                    } else if next_meta.is_none()
                        && !skipped_targets.is_empty()
                        && (status_code == 429 || status_code >= 500)
                    {
                        failover_diag_headers.push((
                            "x-magpie-failover-skipped",
                            format!("backup_skipped:{}", skipped_targets.join(",")),
                        ));
                    }
                    if let Some((slot, total)) = cand_key_slot {
                        failover_diag_headers
                            .push(("x-magpie-key-slot", format!("{slot}/{total}")));
                    }
                    if !skipped_targets.is_empty() {
                        failover_diag_headers
                            .push(("x-magpie-skipped-targets", skipped_targets.join(",")));
                    }
                    if response.status() == StatusCode::TOO_MANY_REQUESTS
                        && (is_group || original_cooldown_keys.len() > 1)
                    {
                        let all_rem: Option<Vec<u64>> = original_cooldown_keys
                            .iter()
                            .map(|k| state.cooldowns.remaining_ms(k))
                            .collect();
                        if let Some(rems) = all_rem
                            && let Some(min_ms) = rems.into_iter().min()
                        {
                            let min_secs = min_ms.div_ceil(1_000).max(1);
                            retry_after_override = Some(min_secs);
                        }
                    }
                    let resp_status = response.status();
                    let resp_media = response_media_type(response.headers());

                    let cand_is_codex_oauth = prepared[idx]
                        .oauth_cfg
                        .as_ref()
                        .is_some_and(|o| o.provider == oauth::OAuthProviderKind::Codex);
                    let resp_is_sse = resp_media == "text/event-stream"
                        || (cand_is_codex_oauth
                            && resp_status == StatusCode::OK
                            && resp_media.is_empty());
                    let resp_no_body = parts.method == Method::HEAD
                        || matches!(
                            resp_status,
                            StatusCode::NO_CONTENT | StatusCode::NOT_MODIFIED
                        );
                    let resp_codex_collect = prepared[idx].codex_collect_sse
                        && resp_status == StatusCode::OK
                        && resp_is_sse;
                    let mut response = response;
                    let decoding =
                        decompress::prepare(response.headers_mut(), resp_no_body, resp_is_sse);
                    if let Err(reason) = decoding {
                        if let Some((ref next_provider, next_key_slot, ref next_target)) = next_meta
                            && allow_5xx_replay
                        {
                            did_failover = true;
                            state.usage_ledger.record_failover(&cand_ctx, 502);
                            let from_label = match cand_key_slot {
                                Some((slot, total)) if next_is_same_provider_key => {
                                    format!("{}#key{slot}/{total}", cand_provider_name)
                                }
                                _ => cand_provider_name.clone(),
                            };
                            let to_label = match next_key_slot {
                                Some((slot, total)) if next_is_same_provider_key => {
                                    format!("{}#key{slot}/{total}", next_provider)
                                }
                                _ => next_provider.clone(),
                            };
                            state.history.lock().unwrap().change_named(
                                &cand_target,
                                next_target,
                                reason,
                                cand_group_name.as_deref(),
                                &from_label,
                                &to_label,
                            );
                            idx += 1;
                            local_attempts = 0;
                            oauth_ready_for_idx = false;
                            oauth_refreshed_for_idx = false;
                            continue;
                        }
                        if let Some((ref next_provider, _, _)) = next_meta {
                            paths::write_stderr_line(json!({
                                "event": "failover_blocked",
                                "group": cand_group_name,
                                "provider": cand_provider_name,
                                "next_provider": next_provider,
                                "reason": reason,
                                "detail": "5xx_requires_idempotency_or_failover_on_5xx",
                            }));
                            failover_diag_headers.push((
                                "x-magpie-failover-skipped",
                                format!("{reason}:requires_idempotency_or_failover_on_5xx"),
                            ));
                        }
                        return record_upstream_body_failure(
                            &state,
                            &parts.method,
                            route,
                            estimate,
                            attempts,
                            req_started,
                            task_id_str,
                            ticket,
                            cand_ctx,
                            cand_mode,
                            reason,
                            did_failover,
                            redacted_count,
                            did_oauth_refresh,
                            &failover_diag_headers,
                        );
                    }
                    let decoding = decoding.expect("failed decoding handled above");
                    let should_validate_json = !resp_no_body
                        && !resp_is_sse
                        && !resp_codex_collect
                        && resp_status.is_success()
                        && (is_json_media_type(&resp_media)
                            || (cand_mode.is_some()
                                && resp_status == StatusCode::OK
                                && !prepared[idx].streaming));
                    if should_validate_json {
                        let resp_headers = response.headers().clone();
                        let max_bytes = if cand_mode.is_some() {
                            MAX_BRIDGE_JSON_BODY_BYTES
                        } else {
                            MAX_JSON_BODY_BYTES
                        };
                        match read_validated_json_body(response, decoding, max_bytes).await {
                            Ok((raw_bytes, parsed_val)) => {
                                let upstream_tokens = usage::Tokens::from_json(&parsed_val);
                                if let Some(mode) = cand_mode {
                                    if let Some(translated) =
                                        bridge::translate_json_value(mode, parsed_val)
                                    {
                                        let completed_response = if pending_responses_turn.is_some()
                                        {
                                            serde_json::from_slice::<Value>(&translated)
                                                .ok()
                                                .filter(|v| {
                                                    v.get("object").and_then(Value::as_str)
                                                        == Some("response")
                                                })
                                        } else {
                                            None
                                        };
                                        state.history.lock().unwrap().current =
                                            Some(cand_target.origin().ascii_serialization());
                                        break (
                                            UpstreamOutcome::BufferedJson {
                                                status: resp_status,
                                                headers: resp_headers,
                                                bytes: translated,
                                                completed_response,
                                                upstream_tokens,
                                            },
                                            idx,
                                            cand_ctx,
                                        );
                                    }
                                    let reason = "invalid_bridge_json";
                                    if let Some((ref next_provider, next_key_slot, ref next_target)) =
                                        next_meta
                                        && allow_5xx_replay
                                    {
                                        did_failover = true;
                                        state.usage_ledger.record_failover(&cand_ctx, 502);
                                        let from_label = match cand_key_slot {
                                            Some((slot, total)) if next_is_same_provider_key => {
                                                format!("{}#key{slot}/{total}", cand_provider_name)
                                            }
                                            _ => cand_provider_name.clone(),
                                        };
                                        let to_label = match next_key_slot {
                                            Some((slot, total)) if next_is_same_provider_key => {
                                                format!("{}#key{slot}/{total}", next_provider)
                                            }
                                            _ => next_provider.clone(),
                                        };
                                        state.history.lock().unwrap().change_named(
                                            &cand_target,
                                            next_target,
                                            reason,
                                            cand_group_name.as_deref(),
                                            &from_label,
                                            &to_label,
                                        );
                                        idx += 1;
                                        local_attempts = 0;
                                        oauth_ready_for_idx = false;
                                        oauth_refreshed_for_idx = false;
                                        continue;
                                    }
                                    if let Some((ref next_provider, _, _)) = next_meta {
                                        paths::write_stderr_line(json!({
                                            "event": "failover_blocked",
                                            "group": cand_group_name,
                                            "provider": cand_provider_name,
                                            "next_provider": next_provider,
                                            "reason": reason,
                                            "detail": "5xx_requires_idempotency_or_failover_on_5xx",
                                        }));
                                        failover_diag_headers.push((
                                            "x-magpie-failover-skipped",
                                            format!(
                                                "{reason}:requires_idempotency_or_failover_on_5xx"
                                            ),
                                        ));
                                    }
                                    return record_upstream_body_failure(
                                        &state,
                                        &parts.method,
                                        route,
                                        estimate,
                                        attempts,
                                        req_started,
                                        task_id_str,
                                        ticket,
                                        cand_ctx,
                                        cand_mode,
                                        reason,
                                        did_failover,
                                        redacted_count,
                                        did_oauth_refresh,
                                        &failover_diag_headers,
                                    );
                                }
                                let completed_response = if pending_responses_turn.is_some()
                                    && parsed_val.get("object").and_then(Value::as_str)
                                        == Some("response")
                                {
                                    Some(parsed_val)
                                } else {
                                    None
                                };
                                state.history.lock().unwrap().current =
                                    Some(cand_target.origin().ascii_serialization());
                                break (
                                    UpstreamOutcome::BufferedJson {
                                        status: resp_status,
                                        headers: resp_headers,
                                        bytes: raw_bytes,
                                        completed_response,
                                        upstream_tokens,
                                    },
                                    idx,
                                    cand_ctx,
                                );
                            }
                            Err(reason) => {
                                if let Some((ref next_provider, next_key_slot, ref next_target)) =
                                    next_meta
                                    && allow_5xx_replay
                                {
                                    did_failover = true;
                                    state.usage_ledger.record_failover(&cand_ctx, 502);
                                    let from_label = match cand_key_slot {
                                        Some((slot, total)) if next_is_same_provider_key => {
                                            format!("{}#key{slot}/{total}", cand_provider_name)
                                        }
                                        _ => cand_provider_name.clone(),
                                    };
                                    let to_label = match next_key_slot {
                                        Some((slot, total)) if next_is_same_provider_key => {
                                            format!("{}#key{slot}/{total}", next_provider)
                                        }
                                        _ => next_provider.clone(),
                                    };
                                    state.history.lock().unwrap().change_named(
                                        &cand_target,
                                        next_target,
                                        reason,
                                        cand_group_name.as_deref(),
                                        &from_label,
                                        &to_label,
                                    );
                                    idx += 1;
                                    local_attempts = 0;
                                    oauth_ready_for_idx = false;
                                    oauth_refreshed_for_idx = false;
                                    continue;
                                }
                                if let Some((ref next_provider, _, _)) = next_meta {
                                    paths::write_stderr_line(json!({
                                        "event": "failover_blocked",
                                        "group": cand_group_name,
                                        "provider": cand_provider_name,
                                        "next_provider": next_provider,
                                        "reason": reason,
                                        "detail": "5xx_requires_idempotency_or_failover_on_5xx",
                                    }));
                                    failover_diag_headers.push((
                                        "x-magpie-failover-skipped",
                                        format!("{reason}:requires_idempotency_or_failover_on_5xx"),
                                    ));
                                }
                                return record_upstream_body_failure(
                                    &state,
                                    &parts.method,
                                    route,
                                    estimate,
                                    attempts,
                                    req_started,
                                    task_id_str,
                                    ticket,
                                    cand_ctx,
                                    cand_mode,
                                    reason,
                                    did_failover,
                                    redacted_count,
                                    did_oauth_refresh,
                                    &failover_diag_headers,
                                );
                            }
                        }
                    }
                    state.history.lock().unwrap().current =
                        Some(cand_target.origin().ascii_serialization());
                    break (
                        UpstreamOutcome::Streaming(response, decoding),
                        idx,
                        cand_ctx,
                    );
                }
                Err(err) if err.is_connect() && local_attempts < attempt_limit => continue,
                Err(err) => {
                    let next_distinct_idx = if err.is_connect() {
                        prepared[(idx + 1)..]
                            .iter()
                            .position(|c| c.target != cand_target)
                            .map(|off| idx + 1 + off)
                    } else {
                        next_meta.as_ref().map(|_| idx + 1)
                    };
                    if let Some(next_i) = next_distinct_idx
                        && (err.is_connect() || (allow_5xx_replay && err.is_timeout()))
                    {
                        let next_cand = &prepared[next_i];
                        let reason = if err.is_timeout() {
                            "timeout"
                        } else {
                            "connect_failed"
                        };
                        state.usage_ledger.record_failover(&cand_ctx, 502);
                        did_failover = true;
                        state.history.lock().unwrap().change_named(
                            &cand_target,
                            &next_cand.target,
                            reason,
                            cand_group_name.as_deref(),
                            &cand_provider_name,
                            &next_cand.provider_name,
                        );
                        idx = next_i;
                        local_attempts = 0;
                        oauth_ready_for_idx = false;
                        oauth_refreshed_for_idx = false;
                        continue;
                    }
                    if err.is_connect() {
                        state.release_duplicate(duplicate_key);
                    }
                    let reason = if err.is_connect() {
                        "upstream_connect_failed"
                    } else {
                        "upstream_request_failed"
                    };
                    state.usage_ledger.record_completion(
                        &cand_ctx,
                        StatusCode::BAD_GATEWAY.as_u16(),
                        true,
                        0,
                        None,
                        None,
                    );
                    log(
                        route,
                        StatusCode::BAD_GATEWAY,
                        estimate,
                        attempts,
                        Some(reason),
                    );
                    if let Some(mode) = cand_mode {
                        return bridge::mode_error(mode, StatusCode::BAD_GATEWAY);
                    }
                    return failure(
                        StatusCode::BAD_GATEWAY,
                        reason,
                        attempts.into(),
                        u64::from(attempt_limit) * total_targets as u64,
                        "attempts",
                    );
                }
            }
        };
        let (resp, chosen_idx, ctx) = chosen_response;
        let chosen = &prepared[chosen_idx];
        let is_codex_oauth = chosen
            .oauth_cfg
            .as_ref()
            .is_some_and(|o| o.provider == oauth::OAuthProviderKind::Codex);
        (
            resp,
            chosen.mode,
            chosen.streaming,
            chosen.include_usage,
            is_codex_oauth,
            chosen.codex_collect_sse,
            ctx,
            Some((
                chosen.provider_name.clone(),
                chosen.model.clone(),
                chosen.group_name.clone(),
            )),
        )
    } else {
        // Legacy single-upstream & explicit `/bridge/v1/*` path (preserved 100% intact).
        let (
            mut active_mode,
            mut req_path,
            mut req_body,
            mut req_headers,
            mut active_streaming,
            mut active_include_usage,
        ) = match explicit_mode {
            Some(bridge::Mode::MessagesToChat) => {
                if parts.method != Method::POST || parts.uri.query().is_some() {
                    return bridge::error(REJECTED);
                }
                let Ok((converted, streaming)) = bridge::request(&body) else {
                    return bridge::error(REJECTED);
                };
                let bridge_headers = if let Some(key) = configured_key(&state.config.openai_api_key)
                {
                    let Some(h) = openai_bridge_headers(key, idem.as_ref()) else {
                        return bridge::error(REJECTED);
                    };
                    h
                } else {
                    let auth = headers.get(header::AUTHORIZATION).cloned();
                    let key = headers.get("x-api-key").cloned();
                    let mut h = HeaderMap::new();
                    h.insert(header::CONTENT_TYPE, "application/json".parse().unwrap());
                    h.insert(header::ACCEPT_ENCODING, "identity".parse().unwrap());
                    if let Some(a) = auth {
                        h.insert(header::AUTHORIZATION, a);
                    } else if let Some(k) = key {
                        let Some(a) = k
                            .to_str()
                            .ok()
                            .and_then(|v| format!("Bearer {v}").parse().ok())
                        else {
                            return bridge::error(REJECTED);
                        };
                        h.insert(header::AUTHORIZATION, a);
                    }
                    if let Some(i) = idem.as_ref() {
                        h.insert("idempotency-key", i.clone());
                    }
                    h
                };
                (
                    Some(bridge::Mode::MessagesToChat),
                    "/v1/chat/completions",
                    converted,
                    bridge_headers,
                    streaming,
                    false,
                )
            }
            Some(bridge::Mode::ChatToMessages) => {
                if parts.method != Method::POST || parts.uri.query().is_some() {
                    return bridge::chat_error(REJECTED);
                }
                let Ok((converted, streaming, include_usage)) = bridge::chat_request(&body) else {
                    return bridge::chat_error(REJECTED);
                };
                let bridge_headers =
                    if let Some(key) = configured_key(&state.config.anthropic_api_key) {
                        let Some(h) = anthropic_bridge_headers(key, idem.as_ref()) else {
                            return bridge::chat_error(REJECTED);
                        };
                        h
                    } else if let Some(key) = headers
                        .get("x-api-key")
                        .and_then(|v| v.to_str().ok())
                        .map(str::trim)
                        .filter(|v| !v.is_empty())
                    {
                        let Some(h) = anthropic_bridge_headers(key, idem.as_ref()) else {
                            return bridge::chat_error(REJECTED);
                        };
                        h
                    } else {
                        // Never forward OpenAI Authorization credentials to Anthropic.
                        log(
                            route,
                            StatusCode::UNAUTHORIZED,
                            estimate,
                            0,
                            Some("missing_anthropic_credential"),
                        );
                        return bridge::chat_error(StatusCode::UNAUTHORIZED);
                    };
                (
                    Some(bridge::Mode::ChatToMessages),
                    "/v1/messages",
                    converted,
                    bridge_headers,
                    streaming,
                    include_usage,
                )
            }
            Some(bridge::Mode::ResponsesToMessages) => {
                if parts.method != Method::POST || parts.uri.query().is_some() {
                    let reason = "unsupported_stateful_responses";
                    log(route, REJECTED, estimate, 0, Some(reason));
                    return bridge::responses_reject(
                        reason,
                        "only POST /bridge/v1/responses without query parameters is supported",
                    );
                }
                let (converted, streaming) =
                    match bridge::responses_request_with_sessions(&body, Some(&state.sessions)) {
                        Ok(parsed) => parsed,
                        Err((reason, detail)) => {
                            log(route, REJECTED, estimate, 0, Some(reason));
                            return bridge::responses_reject(reason, detail);
                        }
                    };
                let bridge_headers =
                    if let Some(key) = configured_key(&state.config.anthropic_api_key) {
                        let Some(h) = anthropic_bridge_headers(key, idem.as_ref()) else {
                            return bridge::responses_error(REJECTED);
                        };
                        h
                    } else if let Some(key) = headers
                        .get("x-api-key")
                        .and_then(|v| v.to_str().ok())
                        .map(str::trim)
                        .filter(|v| !v.is_empty())
                    {
                        let Some(h) = anthropic_bridge_headers(key, idem.as_ref()) else {
                            return bridge::responses_error(REJECTED);
                        };
                        h
                    } else {
                        // Never forward OpenAI Authorization credentials to Anthropic.
                        log(
                            route,
                            StatusCode::UNAUTHORIZED,
                            estimate,
                            0,
                            Some("missing_anthropic_credential"),
                        );
                        return bridge::responses_error(StatusCode::UNAUTHORIZED);
                    };
                (
                    Some(bridge::Mode::ResponsesToMessages),
                    "/v1/messages",
                    converted,
                    bridge_headers,
                    streaming,
                    false,
                )
            }
            Some(
                bridge::Mode::MessagesToResponses
                | bridge::Mode::GeminiToMessages
                | bridge::Mode::GeminiToChat,
            ) => unreachable!(),
            None => (None, path, body, headers, false, false),
        };
        let targets = state.config.targets(Some(if explicit_mode.is_some() {
            req_path
        } else {
            route
        }));
        let cross_plan: Option<CrossPlan<'_>> =
            if explicit_mode.is_none() && parts.method == Method::POST {
                match route {
                    "/v1/chat/completions" if parts.uri.query().is_none() => state
                        .config
                        .routes
                        .anthropic_upstream
                        .as_ref()
                        .filter(|url| !targets.contains(url))
                        .and_then(|url| {
                            let key = configured_key(&state.config.anthropic_api_key)?;
                            let ant_headers = anthropic_bridge_headers(key, idem.as_ref())?;
                            let (translated, streaming, include_usage) =
                                bridge::chat_request(&req_body).ok()?;
                            Some(CrossPlan {
                                target: url,
                                path: "/v1/messages",
                                mode: bridge::Mode::ChatToMessages,
                                body: translated,
                                headers: ant_headers,
                                streaming,
                                include_usage,
                            })
                        }),
                    "/v1/messages" => state
                        .config
                        .routes
                        .openai_upstream
                        .as_ref()
                        .filter(|url| !targets.contains(url))
                        .and_then(|url| {
                            let key = configured_key(&state.config.openai_api_key)?;
                            let oa_headers = openai_bridge_headers(key, idem.as_ref())?;
                            let (translated, streaming) = bridge::request(&req_body).ok()?;
                            Some(CrossPlan {
                                target: url,
                                path: "/v1/chat/completions",
                                mode: bridge::Mode::MessagesToChat,
                                body: translated,
                                headers: oa_headers,
                                streaming,
                                include_usage: false,
                            })
                        }),
                    "/v1/responses" if parts.uri.query().is_none() => state
                        .config
                        .routes
                        .anthropic_upstream
                        .as_ref()
                        .filter(|url| !targets.contains(url))
                        .and_then(|url| {
                            let key = configured_key(&state.config.anthropic_api_key)?;
                            let ant_headers = anthropic_bridge_headers(key, idem.as_ref())?;
                            let (translated, streaming) = bridge::responses_request_with_sessions(
                                &req_body,
                                Some(&state.sessions),
                            )
                            .ok()?;
                            Some(CrossPlan {
                                target: url,
                                path: "/v1/messages",
                                mode: bridge::Mode::ResponsesToMessages,
                                body: translated,
                                headers: ant_headers,
                                streaming,
                                include_usage: false,
                            })
                        }),
                    _ => None,
                }
            } else {
                None
            };
        let mut index = 0;
        let mut used_cross = false;
        let mut local_attempts = 0;
        let total_targets = targets.len() + usize::from(cross_plan.is_some());
        let (resp, final_target) = loop {
            let target = if used_cross {
                cross_plan.as_ref().unwrap().target
            } else {
                targets[index]
            };
            let next = if used_cross {
                None
            } else {
                targets
                    .get(index + 1)
                    .copied()
                    .or_else(|| cross_plan.as_ref().map(|plan| plan.target))
            };
            attempts += 1;
            local_attempts += 1;
            let request = state
                .client
                .request(
                    parts.method.clone(),
                    format!("{}{}", target.as_str().trim_end_matches('/'), req_path),
                )
                .headers(req_headers.clone())
                .body(req_body.clone())
                .send();
            let timeout_secs = state.config.upstream_timeout_secs;
            let sent = match tokio::time::timeout(Duration::from_secs(timeout_secs), request).await
            {
                Ok(result) => result,
                Err(_) => {
                    if let Some(next) = next.filter(|_| replay) {
                        did_failover = true;
                        let ctx = ledger::RecordContext {
                            provider: target.origin().ascii_serialization(),
                            group: None,
                            agent: resolved_agent.clone(),
                            client: client_name.clone(),
                            caller: authenticated_caller.as_ref().map(|c| c.name.clone()),
                            model: request_model.clone(),
                            request_model: request_model.clone(),
                            account: None,
                            route: public_path(route).to_owned(),
                            input_bytes: estimate,
                            price: None,
                            ttfb_ms: None,
                        };
                        state.usage_ledger.record_failover(&ctx, 504);
                        state
                            .history
                            .lock()
                            .unwrap()
                            .change(target, next, "header_timeout");
                        if index + 1 < targets.len() {
                            index += 1;
                        } else if let Some(plan) = cross_plan.as_ref() {
                            used_cross = true;
                            active_mode = Some(plan.mode);
                            active_streaming = plan.streaming;
                            active_include_usage = plan.include_usage;
                            req_path = plan.path;
                            req_body = plan.body.clone();
                            req_headers = plan.headers.clone();
                        }
                        local_attempts = 0;
                        continue;
                    }
                    log(
                        route,
                        StatusCode::GATEWAY_TIMEOUT,
                        estimate,
                        attempts,
                        Some("header_timeout"),
                    );
                    if let Some(mode) = active_mode {
                        return bridge::mode_error(mode, StatusCode::GATEWAY_TIMEOUT);
                    }
                    return failure(
                        StatusCode::GATEWAY_TIMEOUT,
                        "header_timeout",
                        timeout_secs,
                        timeout_secs,
                        "seconds",
                    );
                }
            };
            match sent {
                Ok(response) => {
                    state.rate_limits.observe_headers(
                        &target.origin().ascii_serialization(),
                        response.headers(),
                    );
                    let status_code = response.status().as_u16();
                    let (response, reason) = if replay && next.is_some() {
                        routes::classify(response).await
                    } else {
                        (response, None)
                    };
                    if let (Some(next), Some(reason)) = (next, reason) {
                        did_failover = true;
                        let ctx = ledger::RecordContext {
                            provider: target.origin().ascii_serialization(),
                            group: None,
                            agent: resolved_agent.clone(),
                            client: client_name.clone(),
                            caller: authenticated_caller.as_ref().map(|c| c.name.clone()),
                            model: request_model.clone(),
                            request_model: request_model.clone(),
                            account: None,
                            route: public_path(route).to_owned(),
                            input_bytes: estimate,
                            price: None,
                            ttfb_ms: None,
                        };
                        state.usage_ledger.record_failover(&ctx, status_code);
                        state.history.lock().unwrap().change(target, next, reason);
                        if index + 1 < targets.len() {
                            index += 1;
                        } else if let Some(plan) = cross_plan.as_ref() {
                            used_cross = true;
                            active_mode = Some(plan.mode);
                            active_streaming = plan.streaming;
                            active_include_usage = plan.include_usage;
                            req_path = plan.path;
                            req_body = plan.body.clone();
                            req_headers = plan.headers.clone();
                        }
                        local_attempts = 0;
                        continue;
                    }
                    let resp_status = response.status();
                    let resp_media = response_media_type(response.headers());

                    let resp_is_sse = resp_media == "text/event-stream";
                    let resp_no_body = parts.method == Method::HEAD
                        || matches!(
                            resp_status,
                            StatusCode::NO_CONTENT | StatusCode::NOT_MODIFIED
                        );
                    let mut response = response;
                    let decoding =
                        decompress::prepare(response.headers_mut(), resp_no_body, resp_is_sse);
                    if let Err(reason) = decoding {
                        let origin = target.origin().ascii_serialization();
                        let legacy_ctx = ledger::RecordContext {
                            provider: origin.clone(),
                            group: None,
                            agent: resolved_agent.clone(),
                            client: client_name.clone(),
                            caller: authenticated_caller.as_ref().map(|c| c.name.clone()),
                            model: request_model.clone(),
                            request_model: request_model.clone(),
                            account: None,
                            route: public_path(route).to_owned(),
                            input_bytes: estimate,
                            price: pricing::resolve_price(
                                &reg_snap.pricing_overrides,
                                &origin,
                                request_model.as_deref(),
                            ),
                            ttfb_ms: None,
                        };
                        if let Some(next) = next.filter(|_| replay) {
                            did_failover = true;
                            state.usage_ledger.record_failover(&legacy_ctx, 502);
                            state.history.lock().unwrap().change(target, next, reason);
                            if index + 1 < targets.len() {
                                index += 1;
                            } else if let Some(plan) = cross_plan.as_ref() {
                                used_cross = true;
                                active_mode = Some(plan.mode);
                                active_streaming = plan.streaming;
                                active_include_usage = plan.include_usage;
                                req_path = plan.path;
                                req_body = plan.body.clone();
                                req_headers = plan.headers.clone();
                            }
                            local_attempts = 0;
                            continue;
                        }
                        return record_upstream_body_failure(
                            &state,
                            &parts.method,
                            route,
                            estimate,
                            attempts,
                            req_started,
                            task_id_str,
                            ticket,
                            legacy_ctx,
                            active_mode,
                            reason,
                            did_failover,
                            redacted_count,
                            did_oauth_refresh,
                            &failover_diag_headers,
                        );
                    }
                    let decoding = decoding.expect("failed decoding handled above");
                    let should_validate_json = !resp_no_body
                        && !resp_is_sse
                        && resp_status.is_success()
                        && (is_json_media_type(&resp_media)
                            || (active_mode.is_some()
                                && resp_status == StatusCode::OK
                                && !active_streaming));
                    if should_validate_json {
                        let resp_headers = response.headers().clone();
                        let max_bytes = if active_mode.is_some() {
                            MAX_BRIDGE_JSON_BODY_BYTES
                        } else {
                            MAX_JSON_BODY_BYTES
                        };
                        let origin = target.origin().ascii_serialization();
                        let legacy_ctx = || ledger::RecordContext {
                            provider: origin.clone(),
                            group: None,
                            agent: resolved_agent.clone(),
                            client: client_name.clone(),
                            caller: authenticated_caller.as_ref().map(|c| c.name.clone()),
                            model: request_model.clone(),
                            request_model: request_model.clone(),
                            account: None,
                            route: public_path(route).to_owned(),
                            input_bytes: estimate,
                            price: pricing::resolve_price(
                                &reg_snap.pricing_overrides,
                                &origin,
                                request_model.as_deref(),
                            ),
                            ttfb_ms: None,
                        };
                        match read_validated_json_body(response, decoding, max_bytes).await {
                            Ok((raw_bytes, parsed_val)) => {
                                let upstream_tokens = usage::Tokens::from_json(&parsed_val);
                                if let Some(mode) = active_mode {
                                    if let Some(translated) =
                                        bridge::translate_json_value(mode, parsed_val)
                                    {
                                        let completed_response = if pending_responses_turn.is_some()
                                        {
                                            serde_json::from_slice::<Value>(&translated)
                                                .ok()
                                                .filter(|v| {
                                                    v.get("object").and_then(Value::as_str)
                                                        == Some("response")
                                                })
                                        } else {
                                            None
                                        };
                                        state.history.lock().unwrap().current =
                                            Some(target.origin().ascii_serialization());
                                        break (
                                            UpstreamOutcome::BufferedJson {
                                                status: resp_status,
                                                headers: resp_headers,
                                                bytes: translated,
                                                completed_response,
                                                upstream_tokens,
                                            },
                                            origin,
                                        );
                                    }
                                    let reason = "invalid_bridge_json";
                                    if let Some(next) = next.filter(|_| replay) {
                                        did_failover = true;
                                        state.usage_ledger.record_failover(&legacy_ctx(), 502);
                                        state.history.lock().unwrap().change(target, next, reason);
                                        if index + 1 < targets.len() {
                                            index += 1;
                                        } else if let Some(plan) = cross_plan.as_ref() {
                                            used_cross = true;
                                            active_mode = Some(plan.mode);
                                            active_streaming = plan.streaming;
                                            active_include_usage = plan.include_usage;
                                            req_path = plan.path;
                                            req_body = plan.body.clone();
                                            req_headers = plan.headers.clone();
                                        }
                                        local_attempts = 0;
                                        continue;
                                    }
                                    return record_upstream_body_failure(
                                        &state,
                                        &parts.method,
                                        route,
                                        estimate,
                                        attempts,
                                        req_started,
                                        task_id_str,
                                        ticket,
                                        legacy_ctx(),
                                        active_mode,
                                        reason,
                                        did_failover,
                                        redacted_count,
                                        did_oauth_refresh,
                                        &failover_diag_headers,
                                    );
                                }
                                let completed_response = if pending_responses_turn.is_some()
                                    && parsed_val.get("object").and_then(Value::as_str)
                                        == Some("response")
                                {
                                    Some(parsed_val)
                                } else {
                                    None
                                };
                                state.history.lock().unwrap().current =
                                    Some(target.origin().ascii_serialization());
                                break (
                                    UpstreamOutcome::BufferedJson {
                                        status: resp_status,
                                        headers: resp_headers,
                                        bytes: raw_bytes,
                                        completed_response,
                                        upstream_tokens,
                                    },
                                    origin,
                                );
                            }
                            Err(reason) => {
                                if let Some(next) = next.filter(|_| replay) {
                                    did_failover = true;
                                    state.usage_ledger.record_failover(&legacy_ctx(), 502);
                                    state.history.lock().unwrap().change(target, next, reason);
                                    if index + 1 < targets.len() {
                                        index += 1;
                                    } else if let Some(plan) = cross_plan.as_ref() {
                                        used_cross = true;
                                        active_mode = Some(plan.mode);
                                        active_streaming = plan.streaming;
                                        active_include_usage = plan.include_usage;
                                        req_path = plan.path;
                                        req_body = plan.body.clone();
                                        req_headers = plan.headers.clone();
                                    }
                                    local_attempts = 0;
                                    continue;
                                }
                                return record_upstream_body_failure(
                                    &state,
                                    &parts.method,
                                    route,
                                    estimate,
                                    attempts,
                                    req_started,
                                    task_id_str,
                                    ticket,
                                    legacy_ctx(),
                                    active_mode,
                                    reason,
                                    did_failover,
                                    redacted_count,
                                    did_oauth_refresh,
                                    &failover_diag_headers,
                                );
                            }
                        }
                    }
                    state.history.lock().unwrap().current =
                        Some(target.origin().ascii_serialization());
                    break (
                        UpstreamOutcome::Streaming(response, decoding),
                        target.origin().ascii_serialization(),
                    );
                }
                Err(err) if err.is_connect() && local_attempts < attempt_limit => continue,
                Err(err) => {
                    if let Some(next) = next
                        && (err.is_connect() || (replay && err.is_timeout()))
                    {
                        did_failover = true;
                        let ctx = ledger::RecordContext {
                            provider: target.origin().ascii_serialization(),
                            group: None,
                            agent: resolved_agent.clone(),
                            client: client_name.clone(),
                            caller: authenticated_caller.as_ref().map(|c| c.name.clone()),
                            model: request_model.clone(),
                            request_model: request_model.clone(),
                            account: None,
                            route: public_path(route).to_owned(),
                            input_bytes: estimate,
                            price: None,
                            ttfb_ms: None,
                        };
                        state.usage_ledger.record_failover(&ctx, 502);
                        state.history.lock().unwrap().change(
                            target,
                            next,
                            if err.is_timeout() {
                                "timeout"
                            } else {
                                "connect_failed"
                            },
                        );
                        if index + 1 < targets.len() {
                            index += 1;
                        } else if let Some(plan) = cross_plan.as_ref() {
                            used_cross = true;
                            active_mode = Some(plan.mode);
                            active_streaming = plan.streaming;
                            active_include_usage = plan.include_usage;
                            req_path = plan.path;
                            req_body = plan.body.clone();
                            req_headers = plan.headers.clone();
                        }
                        local_attempts = 0;
                        continue;
                    }
                    if err.is_connect() {
                        state.release_duplicate(duplicate_key);
                    }
                    let reason = if err.is_connect() {
                        "upstream_connect_failed"
                    } else {
                        "upstream_request_failed"
                    };
                    log(
                        route,
                        StatusCode::BAD_GATEWAY,
                        estimate,
                        attempts,
                        Some(reason),
                    );
                    if let Some(mode) = active_mode {
                        return bridge::mode_error(mode, StatusCode::BAD_GATEWAY);
                    }
                    return failure(
                        StatusCode::BAD_GATEWAY,
                        reason,
                        attempts.into(),
                        u64::from(attempt_limit) * total_targets as u64,
                        "attempts",
                    );
                }
            }
        };
        let price = pricing::resolve_price(
            &reg_snap.pricing_overrides,
            &final_target,
            request_model.as_deref(),
        );
        let ctx = ledger::RecordContext {
            provider: final_target,
            group: None,
            agent: resolved_agent.clone(),
            client: client_name.clone(),
            caller: authenticated_caller.as_ref().map(|c| c.name.clone()),
            model: request_model.clone(),
            request_model: request_model.clone(),
            account: None,
            route: public_path(route).to_owned(),
            input_bytes: estimate,
            price,
            ttfb_ms: None,
        };
        (
            resp,
            active_mode,
            active_streaming,
            active_include_usage,
            false,
            false,
            ctx,
            None,
        )
    };

    let restore_privacy = privacy_on && state.privacy.has_entries();
    let original_route = route;
    let route_owned = public_path(route).to_owned();

    let (status, mut headers, body) = match upstream_outcome {
        UpstreamOutcome::BufferedJson {
            status,
            headers: resp_headers,
            bytes,
            completed_response,
            upstream_tokens,
        } => {
            let header_tokens = usage::Tokens::from_headers(&resp_headers);
            let translating = active_mode.is_some();
            let bytes = if restore_privacy {
                state.privacy.restore_json_bytes(&bytes)
            } else {
                bytes
            };
            let mut headers = if translating {
                let mut h = HeaderMap::new();
                h.insert(header::CONTENT_TYPE, "application/json".parse().unwrap());
                h
            } else {
                end_to_end(&resp_headers)
            };
            headers.remove(header::CONTENT_LENGTH);
            headers.insert(header::CONTENT_LENGTH, bytes.len().into());

            let ttfb_ms = req_started.elapsed().as_secs_f64() * 1000.0;
            ledger_ctx.ttfb_ms = Some((ttfb_ms * 1000.0).round() / 1000.0);
            let mut trace_flags = Vec::new();
            if did_failover {
                trace_flags.push("failover".to_owned());
            }
            if redacted_count > 0 {
                trace_flags.push("redacted".to_owned());
            }
            if did_oauth_refresh {
                trace_flags.push("oauth_refresh".to_owned());
            }
            let trace_seq = state.requests.push_trace(
                status::TraceStart {
                    method: parts.method.as_str().to_owned(),
                    path: public_path(route).to_owned(),
                    client: ledger_ctx.client.clone(),
                    agent: ledger_ctx.agent.clone(),
                    request_model: ledger_ctx.request_model.clone(),
                    provider: Some(ledger_ctx.provider.clone()),
                    routed_model: ledger_ctx.model.clone(),
                    account: ledger_ctx.account.clone(),
                    group: ledger_ctx.group.clone(),
                    status: status.as_u16(),
                    ttfb_ms,
                    reason: None,
                    task: task_id_str.clone(),
                    flags: trace_flags,
                },
                false,
            );
            let mut report = usage::Report::new(
                route,
                status,
                ticket.map(|ticket| (Arc::clone(&state.tasks), ticket)),
                Some(bytes.len() as u64),
                false,
            )
            .with_started(req_started)
            .with_trace(Arc::clone(&state.requests), trace_seq)
            .with_usage_ledger(
                Arc::clone(&state.usage_ledger),
                ledger_ctx,
                header_tokens,
            );
            if let Some(turn) = pending_responses_turn {
                report = report.with_session_capture(Arc::clone(&state.sessions), turn);
            }
            let chunk = usage::Chunk {
                bytes,
                tokens: upstream_tokens,
                completed_response,
                parsed: None,
            };
            let body = response_stream(
                futures_util::stream::iter([Ok::<_, std::io::Error>(chunk)]),
                report,
            );
            (status, headers, body)
        }
        UpstreamOutcome::Streaming(upstream, decoding) => {
            let status = upstream.status();
            let header_tokens = usage::Tokens::from_headers(upstream.headers());
            let media_type = response_media_type(upstream.headers());
            // ChatGPT's `/backend-api/codex/responses` always streams SSE on HTTP 200 and
            // sometimes omits the `Content-Type` response header.
            let is_sse = media_type == "text/event-stream"
                || (active_is_codex_oauth && status == StatusCode::OK && media_type.is_empty());
            let codex_sse_to_json = active_codex_collect_sse && status == StatusCode::OK && is_sse;
            if let Some(mode) = active_mode
                && (status != StatusCode::OK || (!codex_sse_to_json && active_streaming != is_sse))
            {
                let code = if status.is_client_error() || status.is_server_error() {
                    status
                } else {
                    StatusCode::BAD_GATEWAY
                };
                state.usage_ledger.record_completion(
                    &ledger_ctx,
                    code.as_u16(),
                    true,
                    0,
                    header_tokens.input(),
                    header_tokens.output(),
                );
                log(
                    route,
                    code,
                    estimate,
                    attempts,
                    Some("bridge_upstream_error"),
                );
                let mut err_resp = bridge::mode_error(mode, code);
                if code == StatusCode::TOO_MANY_REQUESTS {
                    if let Some(secs) = retry_after_override
                        && let Ok(val) = secs.to_string().parse()
                    {
                        err_resp.headers_mut().insert(header::RETRY_AFTER, val);
                    } else if let Some(ra) = upstream.headers().get(header::RETRY_AFTER) {
                        err_resp
                            .headers_mut()
                            .insert(header::RETRY_AFTER, ra.clone());
                    }
                }
                return err_resp;
            }
            let no_body = parts.method == Method::HEAD
                || matches!(status, StatusCode::NO_CONTENT | StatusCode::NOT_MODIFIED);
            if codex_sse_to_json && !no_body {
                let collected =
                    decoding
                        .read(upstream, MAX_JSON_BODY_BYTES)
                        .await
                        .and_then(|raw| {
                            oauth::extract_completed_response_from_sse(&raw)
                                .ok_or("invalid_responses_sse")
                        });
                let Ok(collected) = collected else {
                    return record_upstream_body_failure(
                        &state,
                        &parts.method,
                        original_route,
                        estimate,
                        attempts,
                        req_started,
                        task_id_str,
                        ticket,
                        ledger_ctx,
                        active_mode,
                        collected.unwrap_err(),
                        did_failover,
                        redacted_count,
                        did_oauth_refresh,
                        &failover_diag_headers,
                    );
                };
                let parsed_collected: Option<Value> = serde_json::from_slice(&collected).ok();
                let upstream_tokens = parsed_collected
                    .as_ref()
                    .map(usage::Tokens::from_json)
                    .unwrap_or_default();
                let bytes: Bytes = if active_mode == Some(bridge::Mode::MessagesToResponses) {
                    let Some(translated) = bridge::messages_from_responses_json_bytes(&collected)
                    else {
                        return record_upstream_body_failure(
                            &state,
                            &parts.method,
                            original_route,
                            estimate,
                            attempts,
                            req_started,
                            task_id_str,
                            ticket,
                            ledger_ctx,
                            active_mode,
                            "invalid_bridge_json",
                            did_failover,
                            redacted_count,
                            did_oauth_refresh,
                            &failover_diag_headers,
                        );
                    };
                    translated
                } else {
                    Bytes::from(collected)
                };
                let bytes = if restore_privacy {
                    state.privacy.restore_json_bytes(&bytes)
                } else {
                    bytes
                };
                let mut headers = HeaderMap::new();
                headers.insert(header::CONTENT_TYPE, "application/json".parse().unwrap());
                headers.insert(header::CONTENT_LENGTH, bytes.len().into());
                let ttfb_ms = req_started.elapsed().as_secs_f64() * 1000.0;
                ledger_ctx.ttfb_ms = Some((ttfb_ms * 1000.0).round() / 1000.0);
                let mut trace_flags = Vec::new();
                if did_failover {
                    trace_flags.push("failover".to_owned());
                }
                if redacted_count > 0 {
                    trace_flags.push("redacted".to_owned());
                }
                if did_oauth_refresh {
                    trace_flags.push("oauth_refresh".to_owned());
                }
                let trace_seq = state.requests.push_trace(
                    status::TraceStart {
                        method: parts.method.as_str().to_owned(),
                        path: public_path(route).to_owned(),
                        client: ledger_ctx.client.clone(),
                        agent: ledger_ctx.agent.clone(),
                        request_model: ledger_ctx.request_model.clone(),
                        provider: Some(ledger_ctx.provider.clone()),
                        routed_model: ledger_ctx.model.clone(),
                        account: ledger_ctx.account.clone(),
                        group: ledger_ctx.group.clone(),
                        status: status.as_u16(),
                        ttfb_ms,
                        reason: None,
                        task: task_id_str.clone(),
                        flags: trace_flags,
                    },
                    false,
                );
                let mut report = usage::Report::new(
                    route,
                    status,
                    ticket.map(|ticket| (Arc::clone(&state.tasks), ticket)),
                    Some(bytes.len() as u64),
                    false,
                )
                .with_started(req_started)
                .with_trace(Arc::clone(&state.requests), trace_seq)
                .with_usage_ledger(
                    Arc::clone(&state.usage_ledger),
                    ledger_ctx,
                    header_tokens,
                );
                if let Some(turn) = pending_responses_turn {
                    report = report.with_session_capture(Arc::clone(&state.sessions), turn);
                }
                let completed_response = parsed_collected
                    .filter(|v| v.get("object").and_then(Value::as_str) == Some("response"));
                let body = response_stream(
                    futures_util::stream::iter([Ok::<_, std::io::Error>(usage::Chunk {
                        bytes,
                        tokens: upstream_tokens,
                        completed_response,
                        parsed: None,
                    })]),
                    report,
                );
                (status, headers, body)
            } else {
                let translating = active_mode.is_some();
                let mut headers = if translating {
                    let mut h = HeaderMap::new();
                    h.insert(
                        header::CONTENT_TYPE,
                        if is_sse {
                            "text/event-stream"
                        } else {
                            "application/json"
                        }
                        .parse()
                        .unwrap(),
                    );
                    h
                } else {
                    end_to_end(upstream.headers())
                };
                if status == StatusCode::TOO_MANY_REQUESTS
                    && let Some(secs) = retry_after_override
                    && let Ok(val) = secs.to_string().parse()
                {
                    headers.insert(header::RETRY_AFTER, val);
                }
                let inspect_json = !no_body && is_json_media_type(&media_type);
                let expected_bytes = if no_body {
                    Some(0)
                } else if is_sse || translating || decoding.is_encoded() {
                    None
                } else {
                    upstream.content_length()
                };
                let ttfb_ms = req_started.elapsed().as_secs_f64() * 1000.0;
                ledger_ctx.ttfb_ms = Some((ttfb_ms * 1000.0).round() / 1000.0);
                let mut trace_flags = Vec::new();
                if did_failover {
                    trace_flags.push("failover".to_owned());
                }
                if redacted_count > 0 {
                    trace_flags.push("redacted".to_owned());
                }
                if did_oauth_refresh {
                    trace_flags.push("oauth_refresh".to_owned());
                }
                let trace_seq = state.requests.push_trace(
                    status::TraceStart {
                        method: parts.method.as_str().to_owned(),
                        path: public_path(route).to_owned(),
                        client: ledger_ctx.client.clone(),
                        agent: ledger_ctx.agent.clone(),
                        request_model: ledger_ctx.request_model.clone(),
                        provider: Some(ledger_ctx.provider.clone()),
                        routed_model: ledger_ctx.model.clone(),
                        account: ledger_ctx.account.clone(),
                        group: ledger_ctx.group.clone(),
                        status: status.as_u16(),
                        ttfb_ms,
                        reason: None,
                        task: task_id_str.clone(),
                        flags: trace_flags,
                    },
                    false,
                );
                let mut report = usage::Report::new(
                    route,
                    status,
                    ticket.map(|ticket| (Arc::clone(&state.tasks), ticket)),
                    expected_bytes,
                    inspect_json,
                )
                .with_started(req_started)
                .with_trace(Arc::clone(&state.requests), trace_seq)
                .with_usage_ledger(
                    Arc::clone(&state.usage_ledger),
                    ledger_ctx,
                    header_tokens,
                );
                if let Some(turn) = pending_responses_turn {
                    report = report.with_session_capture(Arc::clone(&state.sessions), turn);
                }
                let report_error =
                    move |reason| log(&route_owned, status, estimate, attempts, Some(reason));
                let body = if is_sse && !no_body {
                    // Invalid SSE terminates the response body after the original status and headers.
                    headers.remove(header::CONTENT_LENGTH);
                    if !headers.contains_key(header::CONTENT_TYPE) {
                        headers.insert(header::CONTENT_TYPE, "text/event-stream".parse().unwrap());
                    }
                    let sse_mode = if (active_mode.is_none()
                        && (original_route == "/v1/responses"
                            || original_route.starts_with("/v1/responses/")))
                        || active_mode == Some(bridge::Mode::MessagesToResponses)
                    {
                        sse::Mode::Responses
                    } else if status.is_success()
                        && ((active_mode.is_none() && original_route == "/v1/messages")
                            || matches!(
                                active_mode,
                                Some(
                                    bridge::Mode::ChatToMessages
                                        | bridge::Mode::ResponsesToMessages
                                        | bridge::Mode::GeminiToMessages
                                )
                            ))
                    {
                        sse::Mode::Messages
                    } else if status.is_success()
                        && ((active_mode.is_none() && original_route == "/v1/chat/completions")
                            || matches!(
                                active_mode,
                                Some(bridge::Mode::MessagesToChat | bridge::Mode::GeminiToChat)
                            ))
                    {
                        sse::Mode::ChatCompletions
                    } else {
                        sse::Mode::Default
                    };
                    let events = sse::validated(decoding.stream(upstream), sse_mode, report_error);
                    let vault = restore_privacy.then(|| Arc::clone(&state.privacy));
                    macro_rules! finish_sse {
                        ($stream:expr) => {
                            if let Some(v) = vault {
                                response_stream(privacy::restore_sse_stream($stream, v), report)
                            } else {
                                response_stream($stream, report)
                            }
                        };
                    }
                    match active_mode {
                        Some(bridge::Mode::MessagesToChat) => finish_sse!(bridge::stream(events)),
                        Some(bridge::Mode::MessagesToResponses) => {
                            finish_sse!(bridge::messages_from_responses_stream(events))
                        }
                        Some(bridge::Mode::ChatToMessages) => {
                            finish_sse!(bridge::chat_stream(events, active_include_usage))
                        }
                        Some(bridge::Mode::ResponsesToMessages) => {
                            finish_sse!(bridge::responses_stream(events))
                        }
                        Some(bridge::Mode::GeminiToMessages) => {
                            finish_sse!(gemini::from_anthropic_stream(events))
                        }
                        Some(bridge::Mode::GeminiToChat) => {
                            finish_sse!(gemini::from_openai_chat_stream(events))
                        }
                        None => finish_sse!(events),
                    }
                } else {
                    response_stream(
                        decoding.stream(upstream).map(move |result| {
                            if result.is_err() {
                                report_error("upstream_body_error");
                            }
                            result.map(usage::Chunk::from)
                        }),
                        report,
                    )
                };
                (status, headers, body)
            }
        }
    };
    log(original_route, status, estimate, attempts, None);
    for name in ["x-magpie-task-requests", "x-magpie-task-input-bytes"] {
        headers.remove(name);
    }
    if let Some(ticket) = ticket {
        headers.insert("x-magpie-task-requests", ticket.requests.into());
        headers.insert("x-magpie-task-input-bytes", ticket.input_bytes.into());
    }
    if let Some((provider, model, group)) = routed_meta {
        if let Ok(val) = provider.parse() {
            headers.insert("x-magpie-provider", val);
        }
        if let Ok(val) = model.parse() {
            headers.insert("x-magpie-model", val);
        }
        if let Some(g) = group
            && let Ok(val) = g.parse()
        {
            headers.insert("x-magpie-group", val);
        }
    }
    for (name, value) in failover_diag_headers {
        if let Ok(val) = value.parse() {
            headers.insert(name, val);
        }
    }
    let mut response = Response::new(body);
    *response.status_mut() = status;
    *response.headers_mut() = headers;
    response
        .headers_mut()
        .insert("x-magpie-estimate-bytes", estimate.into());
    response
        .headers_mut()
        .insert("x-magpie-limit-bytes", limit.into());
    response.extensions_mut().insert(status::TraceRecorded);
    response
}

fn response_stream<E>(
    stream: impl Stream<Item = Result<usage::Chunk, E>> + Send + 'static,
    mut report: usage::Report,
) -> Body
where
    E: Into<axum::BoxError> + Send + 'static,
{
    Body::from_stream(async_stream::stream! {
        pin_mut!(stream);
        while let Some(result) = stream.next().await {
            match result {
                Ok(chunk) => {
                    report.observe(&chunk);
                    yield Ok(chunk.bytes);
                }
                Err(err) => {
                    report.failed();
                    // Flush earlier bytes before the body error closes the connection.
                    tokio::task::yield_now().await;
                    yield Err(err);
                    return;
                }
            }
        }
        report.eof();
    })
}

#[cfg(test)]
mod bool_flag_tests {
    use super::*;

    #[test]
    fn parse_bool_flag_accepts_common_boolish_values() {
        for truthy in ["true", "TRUE", "1", "yes", "Yes", "on", " 1 "] {
            assert_eq!(parse_bool_flag(truthy), Ok(true), "{truthy}");
        }
        for falsy in ["false", "FALSE", "0", "no", "No", "off", " 0 "] {
            assert_eq!(parse_bool_flag(falsy), Ok(false), "{falsy}");
        }
        for bad in ["", "maybe", "2", "truthy"] {
            let err = parse_bool_flag(bad).unwrap_err();
            assert!(err.contains("true, false, 1, 0, yes, no"), "{bad}: {err}");
        }
    }

    #[test]
    fn serve_bool_cli_flags_work_without_value_argument() {
        let cli = Cli::try_parse_from([
            "magpie-rust",
            "serve",
            "--upstream",
            "http://127.0.0.1:8080",
            "--shared-idempotency",
            "--failover-on-5xx",
            "--persist-sessions",
            "--privacy",
            "--share",
            "--require-key-local",
        ])
        .unwrap();
        let Command::Serve(cfg) = cli.command else {
            panic!("expected serve");
        };
        assert!(cfg.shared_idempotency);
        assert!(cfg.failover_on_5xx);
        assert!(cfg.persist_sessions);
        assert!(cfg.privacy);
        assert!(cfg.share);
        assert!(cfg.require_key_local);
    }
}
