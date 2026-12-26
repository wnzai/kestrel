//! Interactive and non-interactive (`--yes`) first-run onboarding wizard: `magpie-rust setup`.

use std::{
    env,
    io::{self, BufRead, Write},
    net::SocketAddr,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

use clap::Args;
use reqwest::Url;
use serde_json::{Value, json};

use crate::{
    Command, background, clients,
    registry::{
        self, AuthMode, Group, GroupStrategy, GroupTarget, Protocol, Provider, validate_agent,
        validate_name,
    },
    setup, upstream_url,
};

struct PresetSpec {
    name: &'static str,
    label: &'static str,
    protocol: Protocol,
    base_url: &'static str,
    default_model: &'static str,
    default_env: Option<&'static str>,
}

const PRESETS: &[PresetSpec] = &[
    PresetSpec {
        name: "anthropic",
        label: "Anthropic (Claude)",
        protocol: Protocol::Anthropic,
        base_url: "https://api.anthropic.com",
        default_model: "claude-sonnet-4-6",
        default_env: Some("ANTHROPIC_API_KEY"),
    },
    PresetSpec {
        name: "openai",
        label: "OpenAI (GPT)",
        protocol: Protocol::Openai,
        base_url: "https://api.openai.com",
        default_model: "gpt-5.5",
        default_env: Some("OPENAI_API_KEY"),
    },
    PresetSpec {
        name: "deepseek",
        label: "DeepSeek",
        protocol: Protocol::Openai,
        base_url: "https://api.deepseek.com",
        default_model: "deepseek-v4",
        default_env: Some("DEEPSEEK_API_KEY"),
    },
    PresetSpec {
        name: "gemini",
        label: "Google Gemini",
        protocol: Protocol::Openai,
        base_url: "https://generativelanguage.googleapis.com/v1beta/openai",
        default_model: "gemini-2.5-pro",
        default_env: Some("GEMINI_API_KEY"),
    },
    PresetSpec {
        name: "openrouter",
        label: "OpenRouter",
        protocol: Protocol::Openai,
        base_url: "https://openrouter.ai/api",
        default_model: "anthropic/claude-sonnet-4-6",
        default_env: Some("OPENROUTER_API_KEY"),
    },
    PresetSpec {
        name: "kimi",
        label: "Moonshot Kimi",
        protocol: Protocol::Openai,
        base_url: "https://api.moonshot.cn",
        default_model: "kimi-k2.5",
        default_env: Some("MOONSHOT_API_KEY"),
    },
    PresetSpec {
        name: "glm",
        label: "Zhipu GLM",
        protocol: Protocol::Openai,
        base_url: "https://open.bigmodel.cn/api/paas/v4",
        default_model: "glm-5",
        default_env: Some("ZHIPU_API_KEY"),
    },
    PresetSpec {
        name: "ollama",
        label: "Ollama (local, no API key)",
        protocol: Protocol::Openai,
        base_url: "http://127.0.0.1:11434",
        default_model: "qwen3-coder",
        default_env: None,
    },
];

const KNOWN_KEY_ENVS: &[&str] = &[
    "ANTHROPIC_API_KEY",
    "OPENAI_API_KEY",
    "DEEPSEEK_API_KEY",
    "GEMINI_API_KEY",
    "OPENROUTER_API_KEY",
    "MOONSHOT_API_KEY",
    "ZHIPU_API_KEY",
    "LUMINA_KEY",
];

#[derive(Args)]
pub struct SetupArgs {
    /// Non-interactive mode for scripts and CI (uses flags and sensible defaults).
    #[arg(long, short = 'y')]
    pub yes: bool,
    /// Provider name (preset like anthropic, openai, deepseek, gemini, openrouter, kimi, glm, ollama; or custom).
    #[arg(long)]
    pub provider: Option<String>,
    /// Upstream API protocol (defaults from preset, or openai for custom providers).
    #[arg(long, value_enum)]
    pub protocol: Option<Protocol>,
    /// Upstream base URL without trailing /v1 (required for custom providers).
    #[arg(long, value_parser = upstream_url)]
    pub base_url: Option<Url>,
    /// Environment variable containing the provider API key (preferred over --api-key).
    #[arg(long)]
    pub api_key_env: Option<String>,
    /// Literal API key (or `env:VAR` / `$VAR`). Never printed to stdout or logs.
    #[arg(long)]
    pub api_key: Option<String>,
    /// Model ID to route to on the chosen provider.
    #[arg(long)]
    pub model: Option<String>,
    /// Agent(s) to wire (`claude`, `codex`, `opencode`, `gemini`, `all`, or `none`). Comma-separated.
    #[arg(long, value_delimiter = ',')]
    pub agent: Vec<String>,
    /// Create a routing group `group/<name>` instead of binding a direct model.
    #[arg(long)]
    pub group: Option<String>,
    /// Additional `provider/model` targets for `--group` (comma-separated).
    #[arg(long, value_delimiter = ',')]
    pub group_models: Vec<String>,
    /// Routing strategy for `--group` (`failover`, `round-robin`, or `usage`).
    #[arg(long, value_enum)]
    pub strategy: Option<GroupStrategy>,
    /// Gateway listen address (default 127.0.0.1:8787).
    #[arg(long)]
    pub listen: Option<SocketAddr>,
    /// Save gateway route bindings only without modifying agent config files.
    #[arg(long)]
    pub no_wire: bool,
    /// Do not start the background gateway automatically.
    #[arg(long)]
    pub no_up: bool,
    /// Skip sending the short smoke-test request after starting the gateway.
    #[arg(long)]
    pub skip_test: bool,
}

fn find_preset(name: &str) -> Option<&'static PresetSpec> {
    PRESETS.iter().find(|p| p.name.eq_ignore_ascii_case(name))
}

/// Detects which supported coding agents appear installed on this machine.
pub fn detect_installed_agents(home: Option<&Path>) -> Vec<(&'static str, bool)> {
    let root = home
        .map(Path::to_path_buf)
        .or_else(|| env::var_os("HOME").map(PathBuf::from))
        .or_else(|| env::var_os("USERPROFILE").map(PathBuf::from));
    [
        ("claude", ".claude"),
        ("codex", ".codex"),
        ("opencode", ".config/opencode"),
        ("gemini", ".gemini"),
    ]
    .into_iter()
    .map(|(bin, rel_dir)| {
        let on_path = command_exists(bin);
        let has_dir = root.as_ref().is_some_and(|r| r.join(rel_dir).exists());
        (bin, on_path || has_dir)
    })
    .collect()
}

fn command_exists(name: &str) -> bool {
    let Some(path_var) = env::var_os("PATH") else {
        return false;
    };
    for dir in env::split_paths(&path_var) {
        let candidate = dir.join(name);
        if candidate.is_file() {
            return true;
        }
        #[cfg(windows)]
        {
            for ext in ["exe", "cmd", "bat"] {
                if dir.join(format!("{name}.{ext}")).is_file() {
                    return true;
                }
            }
        }
    }
    false
}

fn detect_available_key_envs(preferred: Option<&str>) -> Vec<String> {
    let mut found = Vec::new();
    let mut check = |name: &str| {
        if let Ok(val) = env::var(name)
            && !val.trim().is_empty()
            && !found.iter().any(|existing| existing == name)
        {
            found.push(name.to_owned());
        }
    };
    if let Some(pref) = preferred {
        check(pref);
    }
    for &name in KNOWN_KEY_ENVS {
        check(name);
    }
    found
}

fn prompt_line(
    reader: &mut impl BufRead,
    out: &mut impl Write,
    question: &str,
    default: Option<&str>,
) -> Result<String, String> {
    match default {
        Some(def) if !def.is_empty() => write!(out, "{question} [{def}]: "),
        _ => write!(out, "{question}: "),
    }
    .map_err(|e| e.to_string())?;
    out.flush().map_err(|e| e.to_string())?;
    let mut line = String::new();
    reader.read_line(&mut line).map_err(|e| e.to_string())?;
    let trimmed = line.trim();
    if trimmed.is_empty() {
        Ok(default.unwrap_or_default().to_owned())
    } else {
        Ok(trimmed.to_owned())
    }
}

pub fn run(args: SetupArgs, home: Option<PathBuf>) -> Result<(), String> {
    let stdin = io::stdin();
    let mut reader = stdin.lock();
    let stdout = io::stdout();
    let mut out = stdout.lock();
    run_with_io(args, home, &mut reader, &mut out)
}

pub fn run_with_io(
    args: SetupArgs,
    home: Option<PathBuf>,
    reader: &mut impl BufRead,
    out: &mut impl Write,
) -> Result<(), String> {
    writeln!(out, "Magpie-Rust Setup").map_err(|e| e.to_string())?;
    writeln!(out, "=================").map_err(|e| e.to_string())?;

    let mut reg = registry::load()?;

    // 1. Choose provider (preset or custom)
    let provider_name = if let Some(name) = args.provider {
        name.trim().to_owned()
    } else if args.yes {
        // Pick first preset whose env var is set, else deepseek.
        PRESETS
            .iter()
            .find(|p| {
                p.default_env
                    .is_some_and(|e| env::var(e).is_ok_and(|v| !v.trim().is_empty()))
            })
            .map_or("deepseek", |p| p.name)
            .to_owned()
    } else {
        writeln!(out, "\n1. Choose an upstream provider:").map_err(|e| e.to_string())?;
        for (idx, p) in PRESETS.iter().enumerate() {
            let env_hint = p
                .default_env
                .filter(|e| env::var(e).is_ok_and(|v| !v.trim().is_empty()))
                .map(|e| format!("  (${e} detected)"))
                .unwrap_or_default();
            writeln!(
                out,
                "  [{}] {:<12} — {}{}",
                idx + 1,
                p.name,
                p.label,
                env_hint
            )
            .map_err(|e| e.to_string())?;
        }
        writeln!(
            out,
            "  [{}] {:<12} — Custom OpenAI / Anthropic endpoint",
            PRESETS.len() + 1,
            "custom"
        )
        .map_err(|e| e.to_string())?;
        let choice = prompt_line(reader, out, "Provider (number or name)", Some("1"))?;
        if let Ok(num) = choice.parse::<usize>()
            && (1..=PRESETS.len()).contains(&num)
        {
            PRESETS[num - 1].name.to_owned()
        } else if choice == (PRESETS.len() + 1).to_string() || choice.eq_ignore_ascii_case("custom")
        {
            prompt_line(reader, out, "Custom provider name", Some("custom-api"))?
        } else {
            choice
        }
    };
    validate_name("provider", &provider_name)?;

    let preset = find_preset(&provider_name);

    // Protocol & base URL
    let protocol = if let Some(p) = args.protocol {
        p
    } else if let Some(pr) = preset {
        pr.protocol
    } else if args.yes {
        Protocol::Openai
    } else {
        let p_str = prompt_line(
            reader,
            out,
            "Protocol (anthropic / openai / openai-responses)",
            Some("openai"),
        )?;
        match p_str.trim().to_ascii_lowercase().as_str() {
            "anthropic" => Protocol::Anthropic,
            "openai-responses" | "responses" => Protocol::OpenaiResponses,
            "openai" | "" => Protocol::Openai,
            other => {
                return Err(format!(
                    "unknown protocol '{other}': expected anthropic, openai, or openai-responses. Re-run `magpie-rust setup --protocol anthropic|openai|openai-responses`."
                ));
            }
        }
    };

    let base_url = if let Some(u) = args.base_url {
        u.as_str().trim_end_matches('/').to_owned()
    } else if let Some(pr) = preset {
        pr.base_url.to_owned()
    } else if args.yes {
        return Err(format!(
            "custom provider '{provider_name}' requires --base-url <URL>. Run `magpie-rust setup --yes --provider {provider_name} --base-url https://...`."
        ));
    } else {
        let raw = prompt_line(reader, out, "Base URL (without trailing /v1)", None)?;
        let parsed = upstream_url(&raw).map_err(|e| {
            format!("invalid base URL '{raw}': {e}. Re-run `magpie-rust setup` with an http:// or https:// base URL.")
        })?;
        parsed.as_str().trim_end_matches('/').to_owned()
    };

    // API key (env var preferred, or pasted key)
    let mut api_key: Option<String> = None;
    let mut api_key_env: Option<String> = args
        .api_key_env
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    if let Some(raw_key) = args
        .api_key
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        if let Some(env_ref) = raw_key
            .strip_prefix("env:")
            .or_else(|| raw_key.strip_prefix('$'))
        {
            api_key_env = Some(env_ref.trim().to_owned());
        } else {
            api_key = Some(raw_key.to_owned());
        }
    }

    let is_local_noauth = provider_name.eq_ignore_ascii_case("ollama")
        || base_url.starts_with("http://127.0.0.1")
        || base_url.starts_with("http://localhost");

    if api_key.is_none() && api_key_env.is_none() && !is_local_noauth {
        let detected_envs = detect_available_key_envs(preset.and_then(|p| p.default_env));
        if args.yes {
            if let Some(first_env) = detected_envs.first() {
                api_key_env = Some(first_env.clone());
            } else if let Some(default_env) = preset.and_then(|p| p.default_env) {
                api_key_env = Some(default_env.to_owned());
            } else {
                return Err(format!(
                    "no API key specified for '{provider_name}'. Pass `--api-key-env <VAR>` (or `--api-key <KEY>`) to `magpie-rust setup`."
                ));
            }
        } else {
            writeln!(
                out,
                "\n2. Configure API key for '{provider_name}' (never printed to logs):"
            )
            .map_err(|e| e.to_string())?;
            let default_hint = detected_envs
                .first()
                .map(String::as_str)
                .or_else(|| preset.and_then(|p| p.default_env));
            if !detected_envs.is_empty() {
                writeln!(
                    out,
                    "  Detected environment variables: {}",
                    detected_envs.join(", ")
                )
                .map_err(|e| e.to_string())?;
            }
            let prompt = if let Some(hint) = default_hint {
                format!("Enter env var name (e.g. {hint}) or paste API key directly")
            } else {
                "Enter env var name (e.g. MY_API_KEY) or paste API key directly".to_owned()
            };
            let entered = prompt_line(reader, out, &prompt, default_hint)?;
            if entered.is_empty() {
                // Leave unset
            } else if let Some(env_ref) = entered
                .strip_prefix("env:")
                .or_else(|| entered.strip_prefix('$'))
            {
                api_key_env = Some(env_ref.trim().to_owned());
            } else if looks_like_env_var_name(&entered) {
                api_key_env = Some(entered);
            } else {
                api_key = Some(entered);
            }
        }
    }

    // Model ID
    let default_model = preset.map_or(
        match protocol {
            Protocol::Anthropic => "claude-sonnet-4-6",
            Protocol::Openai | Protocol::OpenaiResponses => "gpt-5.5",
        },
        |p| p.default_model,
    );
    let model = if let Some(m) = args.model {
        m.trim().to_owned()
    } else if args.yes {
        default_model.to_owned()
    } else {
        prompt_line(reader, out, "Model ID", Some(default_model))?
    };
    if model.is_empty() {
        return Err(
            "model ID cannot be empty. Re-run `magpie-rust setup --model <model-id>`.".into(),
        );
    }

    // Save primary provider
    let provider = Provider {
        name: provider_name.clone(),
        protocol,
        base_url: base_url.clone(),
        auth: AuthMode::ApiKey,
        api_key,
        api_keys: Vec::new(),
        api_key_env: api_key_env.clone(),
        oauth: None,
        models: vec![model.clone()],
        priority: 100,
        weight: 1,
        enabled: true,
        quota_limit: None,
        quota_reset: None,
        quota_groups: Vec::new(),
    };
    reg.providers.insert(provider_name.clone(), provider);
    let primary_spec = format!("{provider_name}/{model}");

    // 2. Direct model or failover/routing group
    let route_target = if let Some(group_name) = args.group {
        validate_name("group", &group_name)?;
        let mut targets = vec![GroupTarget {
            provider: provider_name.clone(),
            model: model.clone(),
        }];
        for raw in &args.group_models {
            let t = GroupTarget::parse(raw)?;
            if !reg.providers.contains_key(&t.provider) {
                return Err(format!(
                    "group backup provider '{}' is not configured yet. Add it first with `magpie-rust provider add {} ...`.",
                    t.provider, t.provider
                ));
            }
            if !targets.contains(&t) {
                targets.push(t);
            }
        }
        let strategy = args.strategy.unwrap_or(GroupStrategy::Failover);
        reg.groups.insert(
            group_name.clone(),
            Group {
                name: group_name.clone(),
                strategy,
                targets,
            },
        );
        format!("group/{group_name}")
    } else if args.yes {
        primary_spec.clone()
    } else {
        writeln!(out, "\n3. Routing mode:").map_err(|e| e.to_string())?;
        writeln!(out, "  [1] Direct model ({primary_spec})").map_err(|e| e.to_string())?;
        writeln!(
            out,
            "  [2] Create a failover / routing group (group/<name>)"
        )
        .map_err(|e| e.to_string())?;
        let mode = prompt_line(reader, out, "Choose routing mode", Some("1"))?;
        if mode == "2" || mode.eq_ignore_ascii_case("group") {
            let gname = prompt_line(reader, out, "Group name", Some("default-pool"))?;
            validate_name("group", &gname)?;
            let strat_str = prompt_line(
                reader,
                out,
                "Strategy (failover / round-robin / usage)",
                Some("failover"),
            )?;
            let strategy = match strat_str.trim().to_ascii_lowercase().as_str() {
                "round-robin" | "rr" => GroupStrategy::RoundRobin,
                "usage" | "least-used" => GroupStrategy::Usage,
                _ => GroupStrategy::Failover,
            };
            let mut targets = vec![GroupTarget {
                provider: provider_name.clone(),
                model: model.clone(),
            }];
            let existing_others: Vec<String> = reg
                .providers
                .values()
                .filter(|p| p.name != provider_name)
                .map(|p| {
                    let m = p.models.first().map_or("default", String::as_str);
                    format!("{}/{m}", p.name)
                })
                .collect();
            let extra_hint = if existing_others.is_empty() {
                None
            } else {
                Some(existing_others.join(","))
            };
            let extra = prompt_line(
                reader,
                out,
                "Optional backup targets (comma-separated provider/model, leave blank to add later)",
                extra_hint.as_deref(),
            )?;
            for item in extra.split(',').map(str::trim).filter(|s| !s.is_empty()) {
                let t = GroupTarget::parse(item)?;
                if !reg.providers.contains_key(&t.provider) {
                    return Err(format!(
                        "backup provider '{}' is not configured yet. Add it with `magpie-rust provider add {} ...` and re-run `magpie-rust group add {gname} ...`.",
                        t.provider, t.provider
                    ));
                }
                if !targets.contains(&t) {
                    targets.push(t);
                }
            }
            reg.groups.insert(
                gname.clone(),
                Group {
                    name: gname.clone(),
                    strategy,
                    targets,
                },
            );
            format!("group/{gname}")
        } else {
            primary_spec.clone()
        }
    };

    // Save registry before wiring agents / starting gateway
    registry::save(&reg)?;

    // 3. Detect & choose agents to wire
    let detected = detect_installed_agents(home.as_deref());
    let selected_agents: Vec<String> = if !args.agent.is_empty() {
        let mut list = Vec::new();
        for raw in &args.agent {
            let a = raw.trim().to_ascii_lowercase();
            if a.is_empty() || a == "none" {
                continue;
            }
            if a == "all" {
                list = vec![
                    "claude".into(),
                    "codex".into(),
                    "opencode".into(),
                    "gemini".into(),
                ];
                break;
            }
            validate_agent(&a)?;
            if !list.contains(&a) {
                list.push(a);
            }
        }
        list
    } else if args.yes {
        let auto: Vec<String> = detected
            .iter()
            .filter(|(_, found)| *found)
            .map(|(name, _)| (*name).to_owned())
            .collect();
        if auto.is_empty() {
            vec!["claude".into()]
        } else {
            auto
        }
    } else {
        writeln!(
            out,
            "\n4. Select coding agents to wire (detected on this machine):"
        )
        .map_err(|e| e.to_string())?;
        let mut defaults = Vec::new();
        for (name, found) in &detected {
            let tag = if *found { "installed" } else { "not detected" };
            writeln!(out, "  - {name:<10} ({tag})").map_err(|e| e.to_string())?;
            if *found {
                defaults.push(*name);
            }
        }
        let default_str = if defaults.is_empty() {
            "claude".to_owned()
        } else {
            defaults.join(",")
        };
        let picked = prompt_line(
            reader,
            out,
            "Agents to wire (comma-separated: claude,codex,opencode,gemini,all,none)",
            Some(&default_str),
        )?;
        let mut list = Vec::new();
        for raw in picked.split(',').map(str::trim).filter(|s| !s.is_empty()) {
            let a = raw.to_ascii_lowercase();
            if a == "none" {
                list.clear();
                break;
            }
            if a == "all" {
                list = vec![
                    "claude".into(),
                    "codex".into(),
                    "opencode".into(),
                    "gemini".into(),
                ];
                break;
            }
            validate_agent(&a)?;
            if !list.contains(&a) {
                list.push(a);
            }
        }
        list
    };

    // Configure listen address if explicitly requested
    let listen_addr: SocketAddr = if let Some(addr) = args.listen {
        if !addr.ip().is_loopback() || addr.port() == 0 {
            return Err("--listen must be a fixed loopback address such as 127.0.0.1:8787.".into());
        }
        // Persist MAGPIE_RUST_LISTEN into magpie-rust.env so `up` and `status` share it.
        if let Some(cfg_path) = setup::config_path() {
            let mut lines = if let Ok(existing) = std::fs::read_to_string(&cfg_path) {
                existing
                    .lines()
                    .filter(|l| !l.trim_start().starts_with("MAGPIE_RUST_LISTEN="))
                    .map(str::to_owned)
                    .collect::<Vec<_>>()
            } else {
                Vec::new()
            };
            lines.push(format!("MAGPIE_RUST_LISTEN={addr}"));
            let mut content = lines.join("\n");
            content.push('\n');
            clients::write(&cfg_path, content.as_bytes(), false).map_err(|e| e.to_string())?;
        }
        // SAFETY: setup runs single-threaded before creating any runtime.
        unsafe { env::set_var("MAGPIE_RUST_LISTEN", addr.to_string()) };
        addr
    } else {
        env::var("MAGPIE_RUST_LISTEN")
            .unwrap_or_else(|_| "127.0.0.1:8787".into())
            .parse()
            .map_err(|_| {
                "invalid MAGPIE_RUST_LISTEN. Set MAGPIE_RUST_LISTEN=127.0.0.1:8787 or pass --listen 127.0.0.1:8787.".to_owned()
            })?
    };

    for agent in &selected_agents {
        registry::bind_agent(agent, &route_target, args.no_wire, home.clone())?;
    }

    writeln!(
        out,
        "\nSaved provider '{provider_name}' ({}) -> {route_target}",
        protocol.as_str()
    )
    .map_err(|e| e.to_string())?;
    if !selected_agents.is_empty() {
        writeln!(
            out,
            "Wired agents: {} (backups in .magpie-rust.bak)",
            selected_agents.join(", ")
        )
        .map_err(|e| e.to_string())?;
    }

    // 4. Start gateway automatically and send a short smoke test request
    if !args.no_up {
        writeln!(out, "\nStarting gateway on http://{listen_addr}...")
            .map_err(|e| e.to_string())?;
        background::run(
            Command::Up {
                listen: args.listen,
            },
            home,
        )
        .map_err(|e| e.to_string())?;

        if !args.skip_test {
            writeln!(out, "Sending short test request to {route_target}...")
                .map_err(|e| e.to_string())?;
            let result = run_smoke_test(listen_addr, protocol, &route_target);
            match result {
                Ok(ok) => {
                    writeln!(
                        out,
                        "✓ Test passed (HTTP 200, {:.0} ms, reply: {:?})",
                        ok.elapsed_ms, ok.preview
                    )
                    .map_err(|e| e.to_string())?;
                }
                Err(reason) => {
                    writeln!(out, "✗ Test failed: {reason}").map_err(|e| e.to_string())?;
                }
            }
        }
    }

    // 5. Print 3 lines of "What you can do next"
    let first_agent = selected_agents.first().map_or("claude", String::as_str);
    writeln!(out, "\nNext steps:").map_err(|e| e.to_string())?;
    writeln!(
        out,
        "  1. Run `{first_agent}` directly — requests now route via http://{listen_addr} ({route_target})."
    )
    .map_err(|e| e.to_string())?;
    writeln!(
        out,
        "  2. Check health, tokens, and cost: `magpie-rust status` · `magpie-rust quota` · `magpie-rust doctor`."
    )
    .map_err(|e| e.to_string())?;
    writeln!(
        out,
        "  3. Enable in-memory secret redaction or add failover backups: `magpie-rust privacy on` · `magpie-rust group add ...`."
    )
    .map_err(|e| e.to_string())?;

    Ok(())
}

fn looks_like_env_var_name(s: &str) -> bool {
    if s.is_empty() || s.len() > 64 {
        return false;
    }
    let bytes = s.as_bytes();
    (bytes[0].is_ascii_uppercase() || bytes[0] == b'_')
        && bytes
            .iter()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || *b == b'_')
}

struct SmokeResult {
    elapsed_ms: f64,
    preview: String,
}

fn run_smoke_test(
    listen: SocketAddr,
    protocol: Protocol,
    target_spec: &str,
) -> Result<SmokeResult, String> {
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| e.to_string())?;
    let client = reqwest::Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(30))
        .build()
        .map_err(|e| e.to_string())?;

    let (path, payload, is_anthropic) = match protocol {
        Protocol::Anthropic => (
            "/v1/messages",
            json!({
                "model": target_spec,
                "max_tokens": 8,
                "messages": [{"role": "user", "content": "Reply with OK"}]
            }),
            true,
        ),
        Protocol::OpenaiResponses => (
            "/v1/responses",
            json!({
                "model": target_spec,
                "max_output_tokens": 16,
                "input": "Reply with OK"
            }),
            false,
        ),
        Protocol::Openai => (
            "/v1/chat/completions",
            json!({
                "model": target_spec,
                "max_tokens": 8,
                "messages": [{"role": "user", "content": "Reply with OK"}]
            }),
            false,
        ),
    };

    let url = format!("http://{listen}{path}");
    let started = Instant::now();
    rt.block_on(async {
        let mut req = client
            .post(&url)
            .header("content-type", "application/json")
            .header("x-magpie-agent", "setup");
        if is_anthropic {
            req = req
                .header("x-api-key", "magpie-rust-setup-probe")
                .header("anthropic-version", "2023-06-01");
        } else {
            req = req.header("authorization", "Bearer magpie-rust-setup-probe");
        }
        let resp = req
            .body(payload.to_string())
            .send()
            .await
            .map_err(|e| format!("could not reach gateway at {url} ({e}). Run `magpie-rust doctor`."))?;
        let status = resp.status();
        let body = resp.bytes().await.unwrap_or_default();
        let elapsed_ms = started.elapsed().as_secs_f64() * 1000.0;
        if !status.is_success() {
            let detail = serde_json::from_slice::<Value>(&body)
                .ok()
                .and_then(|v| {
                    v["error"]["message"]
                        .as_str()
                        .or_else(|| v["message"].as_str())
                        .or_else(|| v["detail"].as_str())
                        .map(str::to_owned)
                })
                .unwrap_or_else(|| {
                    let s = String::from_utf8_lossy(&body);
                    s.chars().take(160).collect()
                });
            let hint = match status.as_u16() {
                401 | 403 => "Check your API key env var or re-run `magpie-rust setup`.",
                422 | 429 => "Upstream quota/rate limit hit. Add a backup provider with `magpie-rust group add ...` or retry later.",
                _ => "Run `magpie-rust doctor` to inspect upstream reachability and config.",
            };
            return Err(format!("HTTP {} — {detail}. {hint}", status.as_u16()));
        }
        let preview = serde_json::from_slice::<Value>(&body)
            .ok()
            .and_then(|v| {
                v["content"][0]["text"]
                    .as_str()
                    .or_else(|| v["choices"][0]["message"]["content"].as_str())
                    .or_else(|| v["output"][0]["content"][0]["text"].as_str())
                    .or_else(|| v["output_text"].as_str())
                    .map(|s| s.trim().chars().take(60).collect::<String>())
            })
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "ok".to_owned());
        Ok(SmokeResult {
            elapsed_ms,
            preview,
        })
    })
}
