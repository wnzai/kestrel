//! Multi-provider pool, routing groups, agent bindings, and named scene profiles.
//!
//! Stored in `magpie.json` next to `magpie-rust.env` so `--home` and `MAGPIE_RUST_CONFIG`
//! isolate everything automatically. Inline API keys are never exposed in
//! status endpoints, CLI listings, or stderr logs.

use std::{
    collections::{BTreeMap, HashMap},
    fs::{self, OpenOptions},
    io::{self, Write},
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use clap::{Args, Subcommand, ValueEnum};
use reqwest::Url;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tempfile::NamedTempFile;

use crate::{setup, upstream_url};

const SCHEMA_VERSION: u32 = 1;
const AGENTS: &[&str] = &["claude", "codex", "opencode", "gemini"];

fn default_version() -> u32 {
    SCHEMA_VERSION
}

fn default_priority() -> u32 {
    100
}

fn default_weight() -> u32 {
    1
}

fn default_enabled() -> bool {
    true
}

fn default_strategy() -> GroupStrategy {
    GroupStrategy::Failover
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ValueEnum)]
#[serde(rename_all = "kebab-case")]
pub enum Protocol {
    /// Anthropic Messages API (/v1/messages, x-api-key).
    Anthropic,
    /// OpenAI Chat Completions compatible API (/v1/chat/completions, Bearer).
    Openai,
    /// OpenAI Responses API (/v1/responses, Bearer).
    OpenaiResponses,
}

impl Protocol {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Anthropic => "anthropic",
            Self::Openai => "openai",
            Self::OpenaiResponses => "openai-responses",
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, ValueEnum)]
#[serde(rename_all = "kebab-case")]
pub enum AuthMode {
    /// Use configured api_key_env / api_key (default).
    #[default]
    ApiKey,
    /// Forward the client's own Authorization / x-api-key header verbatim to this
    /// same-protocol upstream without storing or logging credentials.
    Passthrough,
    /// Use imported official subscription OAuth credentials with pure-Rust auto-refresh.
    Oauth,
}

impl AuthMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ApiKey => "api-key",
            Self::Passthrough => "passthrough",
            Self::Oauth => "oauth",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ValueEnum)]
#[serde(rename_all = "kebab-case")]
pub enum QuotaReset {
    /// Resets daily at 00:00:00 UTC.
    Daily,
    /// Resets weekly on Monday at 00:00:00 UTC.
    Weekly,
    /// Resets monthly on the 1st at 00:00:00 UTC.
    Monthly,
}

impl QuotaReset {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Daily => "daily",
            Self::Weekly => "weekly",
            Self::Monthly => "monthly",
        }
    }

    pub fn window(self, now_ms: u128) -> (u128, u128) {
        match self {
            Self::Daily => crate::share::utc_day_window(now_ms),
            Self::Weekly => crate::share::utc_week_window(now_ms),
            Self::Monthly => crate::share::utc_month_window(now_ms),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuotaGroup {
    pub name: String,
    pub url: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub used: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remaining: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub method: Option<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub headers: BTreeMap<String, String>,
}

impl QuotaGroup {
    /// Safe redacted JSON view (never leaks raw header values).
    pub fn public_json(&self) -> Value {
        json!({
            "name": self.name,
            "url": self.url,
            "used": self.used,
            "limit": self.limit,
            "remaining": self.remaining,
            "unit": self.unit,
            "method": self.method.as_deref().unwrap_or("GET"),
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Provider {
    pub name: String,
    pub protocol: Protocol,
    pub base_url: String,
    #[serde(default)]
    pub auth: AuthMode,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub api_key: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub api_keys: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub api_key_env: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub oauth: Option<crate::oauth::OAuthConfig>,
    #[serde(default)]
    pub models: Vec<String>,
    #[serde(default = "default_priority")]
    pub priority: u32,
    #[serde(default = "default_weight")]
    pub weight: u32,
    #[serde(default = "default_enabled")]
    pub enabled: bool,
    /// Optional token allowance per reset window (used by `routing=pace`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quota_limit: Option<u64>,
    /// Reset cadence for `quota_limit` (`daily`, `weekly`, or `monthly`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quota_reset: Option<QuotaReset>,
    /// Optional upstream quota/balance probes (e.g. imported from original Magpie `quotaGroups`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub quota_groups: Vec<QuotaGroup>,
}

fn resolve_key_spec(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Some(env_ref) = trimmed
        .strip_prefix("env:")
        .or_else(|| trimmed.strip_prefix('$'))
    {
        let env_ref = env_ref.trim();
        if env_ref.is_empty() {
            return None;
        }
        return std::env::var(env_ref)
            .ok()
            .map(|v| v.trim().to_owned())
            .filter(|v| !v.is_empty());
    }
    Some(trimmed.to_owned())
}

impl Provider {
    /// Resolves all configured runtime API keys in deterministic failover order
    /// (deduplicated): `api_key_env`, `api_key`, then each entry in `api_keys`.
    /// Passthrough providers never supply stored keys.
    pub fn resolve_api_keys(&self) -> Vec<String> {
        if matches!(self.auth, AuthMode::Passthrough | AuthMode::Oauth) {
            return Vec::new();
        }
        let mut out = Vec::new();
        let mut push_unique = |val: String| {
            if !val.is_empty() && !out.iter().any(|existing| existing == &val) {
                out.push(val);
            }
        };
        if let Some(env_name) = self.api_key_env.as_deref().filter(|s| !s.is_empty())
            && let Ok(val) = std::env::var(env_name)
        {
            let trimmed = val.trim();
            if !trimmed.is_empty() {
                push_unique(trimmed.to_owned());
            }
        }
        if let Some(val) = self.api_key.as_deref().and_then(resolve_key_spec) {
            push_unique(val);
        }
        for extra in &self.api_keys {
            if let Some(val) = resolve_key_spec(extra) {
                push_unique(val);
            }
        }
        out
    }

    /// Resolves the primary runtime API key (first entry of `resolve_api_keys`).
    pub fn resolve_api_key(&self) -> Option<String> {
        self.resolve_api_keys().into_iter().next()
    }

    /// Count of configured (non-empty) key entries without exposing values.
    pub fn configured_key_count(&self) -> usize {
        if matches!(self.auth, AuthMode::Passthrough | AuthMode::Oauth) {
            return 0;
        }
        let mut seen = Vec::new();
        let mut push = |raw: &str| {
            let t = raw.trim();
            if !t.is_empty() && !seen.iter().any(|s| s == t) {
                seen.push(t.to_owned());
            }
        };
        if let Some(env_name) = self.api_key_env.as_deref().filter(|s| !s.trim().is_empty()) {
            push(&format!("env:{}", env_name.trim()));
        }
        if let Some(k) = self.api_key.as_deref() {
            push(k);
        }
        for k in &self.api_keys {
            push(k);
        }
        seen.len()
    }

    pub fn parsed_url(&self) -> Option<Url> {
        upstream_url(&self.base_url).ok()
    }

    pub fn is_loopback(&self) -> bool {
        self.parsed_url().is_some_and(|url| {
            let Some(host) = url.host_str() else {
                return false;
            };
            let trimmed = host.trim_start_matches('[').trim_end_matches(']');
            trimmed.eq_ignore_ascii_case("localhost")
                || trimmed
                    .parse::<std::net::IpAddr>()
                    .is_ok_and(|ip| ip.is_loopback())
        })
    }

    /// Safe redacted JSON view (never leaks raw API keys or OAuth tokens).
    pub fn public_json(&self) -> Value {
        let resolved_keys = self.resolve_api_keys();
        let has_inline = self
            .api_key
            .as_deref()
            .is_some_and(|k| !k.trim().is_empty())
            || self.api_keys.iter().any(|k| !k.trim().is_empty());
        let oauth_pub = self
            .oauth
            .as_ref()
            .map(crate::oauth::OAuthConfig::public_json);
        let oauth_configured = self
            .oauth
            .as_ref()
            .is_some_and(crate::oauth::OAuthConfig::has_credentials);
        let source = if self.auth == AuthMode::Oauth {
            self.oauth
                .as_ref()
                .map(|o| format!("oauth:{}", o.provider.as_str()))
                .unwrap_or_else(|| "oauth".to_owned())
        } else if self.auth == AuthMode::Passthrough {
            "passthrough".to_owned()
        } else if let Some(env_name) = &self.api_key_env {
            format!("env:{env_name}")
        } else if has_inline {
            "inline".to_owned()
        } else {
            "none".to_owned()
        };
        let mut out = json!({
            "name": self.name,
            "protocol": self.protocol.as_str(),
            "auth": self.auth.as_str(),
            "base_url": self.base_url,
            "models": self.models,
            "priority": self.priority,
            "weight": self.weight,
            "enabled": self.enabled,
            "api_key_configured": if self.auth == AuthMode::Oauth { oauth_configured } else { !resolved_keys.is_empty() },
            "api_key_count": resolved_keys.len().max(self.configured_key_count()),
            "api_key_source": source,
            "api_key_env": self.api_key_env,
            "quota_limit": self.quota_limit,
            "quota_reset": self.quota_reset.map(QuotaReset::as_str),
            "quota_groups": self.quota_groups.iter().map(QuotaGroup::public_json).collect::<Vec<_>>(),
        });
        if let Some(o) = oauth_pub {
            out["oauth"] = o;
        }
        out
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ValueEnum)]
#[serde(rename_all = "kebab-case")]
pub enum GroupStrategy {
    Failover,
    RoundRobin,
    Usage,
    Pace,
}

impl GroupStrategy {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Failover => "failover",
            Self::RoundRobin => "round-robin",
            Self::Usage => "usage",
            Self::Pace => "pace",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GroupTarget {
    pub provider: String,
    pub model: String,
}

impl GroupTarget {
    pub fn parse(raw: &str) -> Result<Self, String> {
        let trimmed = raw.trim();
        let Some((provider, model)) = trimmed.split_once('/') else {
            return Err(format!(
                "invalid target '{trimmed}': expected <provider>/<model>"
            ));
        };
        let provider = provider.trim();
        let model = model.trim();
        if provider.is_empty() || model.is_empty() {
            return Err(format!(
                "invalid target '{trimmed}': both provider and model must be non-empty"
            ));
        }
        Ok(Self {
            provider: provider.to_owned(),
            model: model.to_owned(),
        })
    }

    pub fn spec(&self) -> String {
        format!("{}/{}", self.provider, self.model)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Group {
    pub name: String,
    #[serde(default = "default_strategy")]
    pub strategy: GroupStrategy,
    pub targets: Vec<GroupTarget>,
}

impl Group {
    pub fn public_json(&self) -> Value {
        json!({
            "name": self.name,
            "strategy": self.strategy.as_str(),
            "targets": self.targets.iter().map(|t| json!({
                "provider": t.provider,
                "model": t.model,
                "spec": t.spec(),
            })).collect::<Vec<_>>(),
        })
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Profile {
    pub name: String,
    #[serde(default)]
    pub agent_routes: BTreeMap<String, String>,
    #[serde(default)]
    pub saved_unix_ms: u128,
}

impl Profile {
    pub fn public_json(&self, active: bool) -> Value {
        json!({
            "name": self.name,
            "active": active,
            "agent_routes": self.agent_routes,
            "saved_unix_ms": self.saved_unix_ms,
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Registry {
    #[serde(default = "default_version")]
    pub schema_version: u32,
    #[serde(default)]
    pub providers: BTreeMap<String, Provider>,
    #[serde(default)]
    pub groups: BTreeMap<String, Group>,
    #[serde(default)]
    pub agent_routes: BTreeMap<String, String>,
    #[serde(default)]
    pub profiles: BTreeMap<String, Profile>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active_profile: Option<String>,
    #[serde(default)]
    pub privacy_enabled: bool,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub pricing_overrides: BTreeMap<String, crate::pricing::ModelPrice>,
    #[serde(default)]
    pub share: crate::share::ShareConfig,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub caller_keys: BTreeMap<String, crate::share::CallerKey>,
}

impl Default for Registry {
    fn default() -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            providers: BTreeMap::new(),
            groups: BTreeMap::new(),
            agent_routes: BTreeMap::new(),
            profiles: BTreeMap::new(),
            active_profile: None,
            privacy_enabled: false,
            pricing_overrides: BTreeMap::new(),
            share: crate::share::ShareConfig::default(),
            caller_keys: BTreeMap::new(),
        }
    }
}

impl Registry {
    /// Highest-priority enabled provider (lowest `priority`, tie-broken by name).
    pub fn primary_provider(&self) -> Option<&Provider> {
        self.providers
            .values()
            .filter(|p| p.enabled)
            .min_by(|a, b| {
                a.priority
                    .cmp(&b.priority)
                    .then_with(|| a.name.cmp(&b.name))
            })
    }

    pub fn validate_target_spec(&self, spec: &str) -> Result<(), String> {
        let trimmed = spec.trim();
        if let Some(group_name) = trimmed.strip_prefix("group/") {
            if group_name.is_empty() {
                return Err("group name cannot be empty in group/<name>".into());
            }
            if !self.groups.contains_key(group_name) {
                return Err(format!(
                    "unknown route group '{group_name}'. Create it first with `magpie-rust group add {group_name} --models ...`"
                ));
            }
            return Ok(());
        }
        let target = GroupTarget::parse(trimmed)?;
        if !self.providers.contains_key(&target.provider) {
            return Err(format!(
                "unknown provider '{}'. Add it first with `magpie-rust provider add {} ...`",
                target.provider, target.provider
            ));
        }
        Ok(())
    }

    pub fn providers_public_json(&self) -> Vec<Value> {
        let mut list: Vec<_> = self.providers.values().collect();
        list.sort_by(|a, b| {
            a.priority
                .cmp(&b.priority)
                .then_with(|| a.name.cmp(&b.name))
        });
        list.into_iter().map(Provider::public_json).collect()
    }

    pub fn groups_public_json(&self) -> Vec<Value> {
        self.groups.values().map(Group::public_json).collect()
    }

    pub fn profiles_public_json(&self) -> Vec<Value> {
        self.profiles
            .values()
            .map(|p| p.public_json(self.active_profile.as_deref() == Some(p.name.as_str())))
            .collect()
    }

    /// Returns true if binding an agent to `target` must preserve client credentials
    /// and model selection (passthrough provider or a group containing one).
    pub fn target_uses_passthrough(&self, target: &str) -> bool {
        if target == "passthrough" {
            return true;
        }
        if let Some(group_name) = target.strip_prefix("group/") {
            return self.groups.get(group_name).is_some_and(|g| {
                g.targets.iter().any(|t| {
                    self.providers
                        .get(&t.provider)
                        .is_some_and(|p| p.auth == AuthMode::Passthrough)
                })
            });
        }
        if let Ok(parsed) = GroupTarget::parse(target) {
            return self
                .providers
                .get(&parsed.provider)
                .is_some_and(|p| p.auth == AuthMode::Passthrough);
        }
        false
    }
}

/// Resolved provider + model candidate for gateway execution.
#[derive(Debug, Clone)]
pub struct Candidate {
    pub provider: Provider,
    pub model: String,
    pub group: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct FileStamp {
    modified: Option<SystemTime>,
    len: u64,
    ino: u64,
}

fn file_stamp(path: &Path) -> Option<FileStamp> {
    let meta = fs::metadata(path).ok()?;
    #[cfg(unix)]
    let ino = {
        use std::os::unix::fs::MetadataExt;
        meta.ino()
    };
    #[cfg(not(unix))]
    let ino = 0;
    Some(FileStamp {
        modified: meta.modified().ok(),
        len: meta.len(),
        ino,
    })
}

/// Live-reloading registry store used by the running gateway.
pub struct RegistryStore {
    path: Option<PathBuf>,
    state: Mutex<(Option<FileStamp>, Arc<Registry>)>,
    rr_counters: Mutex<HashMap<String, u64>>,
}

impl RegistryStore {
    pub fn open(path: Option<PathBuf>) -> Result<Self, String> {
        let (stamp, registry) = match path.as_deref() {
            Some(p) => load_with_stamp(p)?,
            None => (None, Registry::default()),
        };
        Ok(Self {
            path,
            state: Mutex::new((stamp, Arc::new(registry))),
            rr_counters: Mutex::new(HashMap::new()),
        })
    }

    pub fn snapshot(&self) -> Arc<Registry> {
        let mut guard = self.state.lock().expect("registry lock poisoned");
        if let Some(path) = &self.path {
            let current_stamp = file_stamp(path);
            if current_stamp != guard.0 {
                match load_with_stamp(path) {
                    Ok((new_stamp, reg)) => {
                        *guard = (new_stamp, Arc::new(reg));
                    }
                    Err(_) if current_stamp.is_none() => {
                        *guard = (None, Arc::new(Registry::default()));
                    }
                    Err(_) => {}
                }
            }
        }
        Arc::clone(&guard.1)
    }

    /// Resolves a `group/<name>` or `<provider>/<model>` spec into ordered candidates.
    #[cfg(test)]
    pub fn resolve(&self, spec: &str) -> Result<Option<(Vec<Candidate>, bool)>, &'static str> {
        self.resolve_with_usage(spec, None)
    }

    /// Resolves a `group/<name>` or `<provider>/<model>` spec into ordered candidates,
    /// using the live usage ledger when the group strategy is `usage` (least-used first).
    #[cfg(test)]
    pub fn resolve_with_usage(
        &self,
        spec: &str,
        usage: Option<&crate::ledger::UsageLedger>,
    ) -> Result<Option<(Vec<Candidate>, bool)>, &'static str> {
        let reg = self.snapshot();
        self.resolve_in_registry(&reg, spec, usage)
    }

    /// Resolves a `group/<name>` or `<provider>/<model>` spec using an already-acquired
    /// registry snapshot, avoiding duplicate lock acquisition and `stat()` syscalls on the hot path.
    pub fn resolve_in_registry(
        &self,
        reg: &Registry,
        spec: &str,
        usage: Option<&crate::ledger::UsageLedger>,
    ) -> Result<Option<(Vec<Candidate>, bool)>, &'static str> {
        if let Some(group_name) = spec.strip_prefix("group/") {
            let Some(group) = reg.groups.get(group_name) else {
                return Err("unknown_route_group");
            };
            let enabled_targets: Vec<&GroupTarget> = group
                .targets
                .iter()
                .filter(|t| reg.providers.get(&t.provider).is_some_and(|p| p.enabled))
                .collect();
            if enabled_targets.is_empty() {
                return Err("empty_route_group");
            }
            let ordered: Vec<&GroupTarget> = match group.strategy {
                GroupStrategy::Failover => enabled_targets,
                GroupStrategy::RoundRobin => {
                    // Build weighted ring to pick the primary slot, then preserve
                    // all remaining targets in cyclic order as failover backups.
                    let mut ring = Vec::new();
                    for (idx, target) in enabled_targets.iter().enumerate() {
                        let weight = reg
                            .providers
                            .get(&target.provider)
                            .map_or(1, |p| p.weight.clamp(1, 32));
                        for _ in 0..weight {
                            ring.push(idx);
                        }
                    }
                    let seq = {
                        let mut counters = self.rr_counters.lock().expect("rr lock poisoned");
                        let counter = counters.entry(group_name.to_owned()).or_insert(0);
                        let current = *counter;
                        *counter = counter.wrapping_add(1);
                        current
                    };
                    let start = ring[(seq as usize) % ring.len()];
                    let len = enabled_targets.len();
                    (0..len)
                        .map(|offset| enabled_targets[(start + offset) % len])
                        .collect()
                }
                GroupStrategy::Usage => {
                    // Order least-used target first (lowest total tokens, tie-broken by
                    // lowest request count, then configured declaration order).
                    let mut indexed: Vec<(usize, u64, u64, &GroupTarget)> = enabled_targets
                        .into_iter()
                        .enumerate()
                        .map(|(i, target)| {
                            let (tokens, reqs) = usage
                                .map(|u| u.target_usage(&target.provider, &target.model))
                                .unwrap_or((0, 0));
                            (i, tokens, reqs, target)
                        })
                        .collect();
                    indexed.sort_by_key(|&(idx, tokens, reqs, _)| (tokens, reqs, idx));
                    indexed.into_iter().map(|(_, _, _, t)| t).collect()
                }
                GroupStrategy::Pace => {
                    // Pace routing: prioritize targets with the highest available burn rate
                    // (`remaining_quota / seconds_until_reset`). More remaining quota and sooner
                    // reset deadlines come first; exhausted accounts drop to the end as backups.
                    let now_ms = crate::share::now_unix_ms();
                    let mut scored: Vec<(usize, u8, f64, u64, &GroupTarget)> = enabled_targets
                        .into_iter()
                        .enumerate()
                        .map(|(idx, target)| {
                            let Some(prov) = reg.providers.get(&target.provider) else {
                                return (idx, 0, 0.0, u64::MAX, target);
                            };
                            let (lifetime_tokens, _) = usage
                                .map(|u| u.target_usage(&target.provider, &target.model))
                                .unwrap_or((0, 0));
                            if let Some(limit) = prov.quota_limit.filter(|&l| l > 0) {
                                let reset = prov.quota_reset.unwrap_or(QuotaReset::Daily);
                                let (win_start, win_end) = reset.window(now_ms);
                                let used_in_window = usage
                                    .map(|u| u.provider_window_usage(&prov.name, win_start))
                                    .unwrap_or(0);
                                let remaining = limit.saturating_sub(used_in_window);
                                if remaining == 0 {
                                    // Exhausted within window: place after non-exhausted targets.
                                    (idx, 0, 0.0, used_in_window, target)
                                } else {
                                    let secs_left =
                                        (win_end.saturating_sub(now_ms) / 1_000).max(1) as f64;
                                    let rate = remaining as f64 / secs_left;
                                    (idx, 2, rate, used_in_window, target)
                                }
                            } else {
                                // Unbounded provider without quota_limit: tier 1 (after positive-pace
                                // budgeted accounts, before exhausted accounts), tie-broken by usage.
                                (idx, 1, 0.0, lifetime_tokens, target)
                            }
                        })
                        .collect();
                    scored.sort_by(|a, b| {
                        b.1.cmp(&a.1)
                            .then_with(|| b.2.total_cmp(&a.2))
                            .then_with(|| a.3.cmp(&b.3))
                            .then_with(|| a.0.cmp(&b.0))
                    });
                    scored.into_iter().map(|(_, _, _, _, t)| t).collect()
                }
            };
            let candidates = ordered
                .into_iter()
                .filter_map(|t| {
                    let provider = reg.providers.get(&t.provider)?.clone();
                    Some(Candidate {
                        provider,
                        model: t.model.clone(),
                        group: Some(group_name.to_owned()),
                    })
                })
                .collect();
            return Ok(Some((candidates, true)));
        }

        if let Some((prov_name, model)) = spec.split_once('/')
            && !prov_name.is_empty()
            && !model.is_empty()
        {
            let Some(provider) = reg.providers.get(prov_name) else {
                return Err("unknown_provider");
            };
            if !provider.enabled {
                return Err("provider_disabled");
            }
            return Ok(Some((
                vec![Candidate {
                    provider: provider.clone(),
                    model: model.to_owned(),
                    group: None,
                }],
                false,
            )));
        }

        Ok(None)
    }
}

pub fn registry_path() -> Option<PathBuf> {
    let config = setup::config_path()?;
    Some(
        config
            .parent()
            .unwrap_or(Path::new("."))
            .join("magpie.json"),
    )
}

pub fn load_default_upstream() -> Result<Option<String>, String> {
    let Some(path) = registry_path() else {
        return Ok(None);
    };
    let (_, reg) = load_with_stamp(&path)?;
    Ok(reg.primary_provider().map(|p| p.base_url.clone()))
}

const WINDOWS_FS_MAX_RETRIES: usize = 15;

fn is_transient_windows_fs_error(err: &io::Error) -> bool {
    err.kind() == io::ErrorKind::PermissionDenied || matches!(err.raw_os_error(), Some(5 | 32))
}

fn windows_retry_delay(attempt: usize) -> Duration {
    // Short bounded backoff: 5, 10, 15, 20, 20, ... ms (~270 ms max across 15 retries).
    Duration::from_millis((((attempt + 1) as u64) * 5).min(20))
}

fn target_is_readonly(path: &Path) -> bool {
    fs::metadata(path).is_ok_and(|m| m.permissions().readonly())
}

fn retry_persist_loop<T, F>(
    mut tmp: T,
    max_retries: usize,
    should_retry: impl Fn(&io::Error) -> bool,
    delay_for: impl Fn(usize) -> Duration,
    mut attempt_persist: F,
) -> Result<(), io::Error>
where
    F: FnMut(T) -> Result<(), (T, io::Error)>,
{
    let mut attempt = 0;
    loop {
        match attempt_persist(tmp) {
            Ok(()) => return Ok(()),
            Err((returned_tmp, err)) => {
                if attempt < max_retries && should_retry(&err) {
                    tmp = returned_tmp;
                    std::thread::sleep(delay_for(attempt));
                    attempt += 1;
                    continue;
                }
                return Err(err);
            }
        }
    }
}

fn retry_read_loop<F>(
    max_retries: usize,
    should_retry: impl Fn(&io::Error) -> bool,
    delay_for: impl Fn(usize) -> Duration,
    mut attempt_read: F,
) -> io::Result<String>
where
    F: FnMut() -> io::Result<String>,
{
    let mut attempt = 0;
    loop {
        match attempt_read() {
            Ok(text) => return Ok(text),
            Err(err) => {
                if attempt < max_retries && should_retry(&err) {
                    std::thread::sleep(delay_for(attempt));
                    attempt += 1;
                    continue;
                }
                return Err(err);
            }
        }
    }
}

/// Best-effort shared lock on `magpie.lock` for concurrent readers.
/// Never creates files or directories, and silently falls back to an unlocked
/// read if `magpie.lock` does not exist or the directory is read-only.
fn try_lock_shared_registry_dir(dir: &Path) -> Option<RegistryLockGuard> {
    let lock_path = dir.join("magpie.lock");
    let file = OpenOptions::new().read(true).open(&lock_path).ok()?;
    fs2::FileExt::lock_shared(&file).ok()?;
    Some(RegistryLockGuard(file))
}

fn load_with_stamp_unlocked(path: &Path) -> Result<(Option<FileStamp>, Registry), String> {
    let read_res = retry_read_loop(
        WINDOWS_FS_MAX_RETRIES,
        |err| cfg!(windows) && is_transient_windows_fs_error(err),
        windows_retry_delay,
        || fs::read_to_string(path),
    );
    match read_res {
        Ok(text) => {
            let stamp = file_stamp(path);
            let reg: Registry = serde_json::from_str(&text).map_err(|e| {
                format!(
                    "invalid {}: {e}. Fix this file or restore magpie.json from a backup.",
                    path.display()
                )
            })?;
            Ok((stamp, reg))
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok((None, Registry::default())),
        Err(e) => Err(format!("cannot read {}: {e}", path.display())),
    }
}

fn load_with_stamp(path: &Path) -> Result<(Option<FileStamp>, Registry), String> {
    let _shared = path.parent().and_then(try_lock_shared_registry_dir);
    load_with_stamp_unlocked(path)
}

pub fn load_from_path(path: &Path) -> Result<Registry, String> {
    load_with_stamp(path).map(|(_, reg)| reg)
}

pub fn load() -> Result<Registry, String> {
    let Some(path) = registry_path() else {
        return Ok(Registry::default());
    };
    load_from_path(&path)
}

struct RegistryLockGuard(fs::File);

impl Drop for RegistryLockGuard {
    fn drop(&mut self) {
        let _ = fs2::FileExt::unlock(&self.0);
    }
}

fn lock_registry_dir(dir: &Path, target_path: &Path) -> Result<RegistryLockGuard, String> {
    fs::create_dir_all(dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    let lock_path = dir.join("magpie.lock");
    let lock_file = OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(&lock_path)
        .map_err(|e| format!("cannot write {}: {e}", target_path.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = lock_file.set_permissions(fs::Permissions::from_mode(0o600));
    }
    fs2::FileExt::lock_exclusive(&lock_file)
        .map_err(|e| format!("cannot lock {}: {e}", lock_path.display()))?;
    Ok(RegistryLockGuard(lock_file))
}

/// Runs a read-modify-write update on `path` under an exclusive `magpie.lock`
/// so concurrent CLI writers and gateway OAuth refreshes never clobber each other.
/// The closure returns `(should_save, output)`.
pub fn update_at<T, F>(path: &Path, mutate: F) -> Result<T, String>
where
    F: FnOnce(&mut Registry) -> Result<(bool, T), String>,
{
    let dir = path.parent().unwrap_or(Path::new("."));
    let _guard = lock_registry_dir(dir, path)?;
    let (_, mut reg) = load_with_stamp_unlocked(path)?;
    let (dirty, out) = mutate(&mut reg)?;
    if dirty {
        save_to_path(path, &reg)?;
    }
    Ok(out)
}

/// Runs a locked read-modify-write update on the active `magpie.json`.
pub fn update<T, F>(mutate: F) -> Result<(PathBuf, T), String>
where
    F: FnOnce(&mut Registry) -> Result<(bool, T), String>,
{
    let path = registry_path().ok_or(
        "cannot find a config directory: set HOME, XDG_CONFIG_HOME, or MAGPIE_RUST_CONFIG",
    )?;
    let out = update_at(&path, mutate)?;
    Ok((path, out))
}

pub fn save(reg: &Registry) -> Result<PathBuf, String> {
    let path = registry_path().ok_or(
        "cannot find a config directory: set HOME, XDG_CONFIG_HOME, or MAGPIE_RUST_CONFIG",
    )?;
    let dir = path.parent().unwrap_or(Path::new("."));
    let _guard = lock_registry_dir(dir, &path)?;
    save_to_path(&path, reg)
}

pub fn save_to_path(path: &Path, reg: &Registry) -> Result<PathBuf, String> {
    let dir = path.parent().unwrap_or(Path::new("."));
    fs::create_dir_all(dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    let data = serde_json::to_vec_pretty(reg).map_err(|e| e.to_string())?;
    let mut tmp = NamedTempFile::new_in(dir).map_err(|e| {
        format!(
            "cannot write {}: {}",
            path.display(),
            crate::paths::strip_temp_path(&e)
        )
    })?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = tmp
            .as_file()
            .set_permissions(fs::Permissions::from_mode(0o600));
    }
    tmp.write_all(&data).map_err(|e| {
        format!(
            "cannot write {}: {}",
            path.display(),
            crate::paths::strip_temp_path(&e)
        )
    })?;
    tmp.write_all(b"\n").map_err(|e| {
        format!(
            "cannot write {}: {}",
            path.display(),
            crate::paths::strip_temp_path(&e)
        )
    })?;
    tmp.as_file().sync_all().map_err(|e| {
        format!(
            "cannot sync {}: {}",
            path.display(),
            crate::paths::strip_temp_path(&e)
        )
    })?;
    retry_persist_loop(
        tmp,
        WINDOWS_FS_MAX_RETRIES,
        |err| cfg!(windows) && is_transient_windows_fs_error(err) && !target_is_readonly(path),
        windows_retry_delay,
        |file| {
            file.persist(path)
                .map(|_| ())
                .map_err(|e| (e.file, crate::paths::strip_temp_path(&e.error)))
        },
    )
    .map_err(|e| format!("cannot write {}: {e}", path.display()))?;
    Ok(path.to_path_buf())
}

pub fn preset(name: &str) -> Option<(Protocol, &'static str)> {
    match name {
        "anthropic" => Some((Protocol::Anthropic, "https://api.anthropic.com")),
        "openai" => Some((Protocol::Openai, "https://api.openai.com")),
        "gemini" => Some((
            Protocol::Openai,
            "https://generativelanguage.googleapis.com/v1beta/openai",
        )),
        "openrouter" => Some((Protocol::Openai, "https://openrouter.ai/api")),
        "deepseek" => Some((Protocol::Openai, "https://api.deepseek.com")),
        "kimi" => Some((Protocol::Openai, "https://api.moonshot.cn")),
        "glm" => Some((Protocol::Openai, "https://open.bigmodel.cn/api/paas/v4")),
        "ollama" => Some((Protocol::Openai, "http://127.0.0.1:11434")),
        _ => None,
    }
}

pub fn validate_name(kind: &str, name: &str) -> Result<(), String> {
    if name.is_empty()
        || name.len() > 64
        || matches!(name, "group" | "all" | "magpie" | "magpie-rust")
        || crate::legacy::is_legacy_reserved_name(name)
        || !name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
    {
        return Err(format!(
            "invalid {kind} name '{name}': use 1-64 characters of A-Za-z0-9._- (cannot be reserved)"
        ));
    }
    Ok(())
}

pub fn validate_agent(agent: &str) -> Result<(), String> {
    if AGENTS.contains(&agent) {
        Ok(())
    } else {
        Err(format!(
            "unknown agent '{agent}': expected one of {}. Example: `magpie-rust claude <provider/model>`",
            AGENTS.join(", ")
        ))
    }
}

#[derive(Subcommand)]
pub enum PrivacyCmd {
    /// Enable in-memory privacy redaction for outgoing requests and restoration for replies.
    On,
    /// Disable privacy redaction.
    Off,
    /// Show whether privacy redaction is enabled and how many values were redacted this session.
    Status {
        #[arg(long)]
        json: bool,
    },
}

pub fn run_privacy(cmd: PrivacyCmd) -> Result<(), String> {
    match cmd {
        PrivacyCmd::On => {
            update(|reg| {
                reg.privacy_enabled = true;
                Ok((true, ()))
            })?;
            println!(
                "Privacy redaction enabled (in-memory only; original values never touch disk)."
            );
            println!(
                "Next: check `magpie-rust status` or `magpie-rust quota` to see redaction counts."
            );
            Ok(())
        }
        PrivacyCmd::Off => {
            update(|reg| {
                reg.privacy_enabled = false;
                Ok((true, ()))
            })?;
            println!("Privacy redaction disabled.");
            Ok(())
        }
        PrivacyCmd::Status { json: as_json } => {
            let reg = load()?;
            let live = crate::ledger::query_live_privacy();
            let env_forced = std::env::var("MAGPIE_RUST_PRIVACY").ok().is_some_and(|v| {
                matches!(
                    v.trim().to_ascii_lowercase().as_str(),
                    "1" | "true" | "on" | "yes"
                )
            });
            let enabled = live
                .as_ref()
                .and_then(|v| v["enabled"].as_bool())
                .unwrap_or(reg.privacy_enabled || env_forced);
            let redacted = live
                .as_ref()
                .and_then(|v| v["redacted_count"].as_u64())
                .unwrap_or(0);
            let restored = live
                .as_ref()
                .and_then(|v| v["restored_count"].as_u64())
                .unwrap_or(0);
            let unique = live
                .as_ref()
                .and_then(|v| v["unique_values"].as_u64())
                .unwrap_or(0);
            if as_json {
                let out = json!({
                    "enabled": enabled,
                    "gateway_running": live.is_some(),
                    "redacted_count": redacted,
                    "restored_count": restored,
                    "unique_values": unique,
                });
                println!(
                    "{}",
                    serde_json::to_string_pretty(&out).map_err(|e| e.to_string())?
                );
                return Ok(());
            }
            if enabled {
                if live.is_some() {
                    println!(
                        "Privacy redaction: ON  (this session: {redacted} redactions, {restored} restorations, {unique} unique values in memory)"
                    );
                } else {
                    println!(
                        "Privacy redaction: ON  (gateway stopped — start with `magpie-rust up`)"
                    );
                }
            } else {
                println!("Privacy redaction: OFF  (enable with `magpie-rust privacy on`)");
            }
            Ok(())
        }
    }
}

fn now_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
}

// ---------- CLI Subcommands ----------

#[derive(Subcommand)]
pub enum ProviderCmd {
    /// Add or update a named provider account/endpoint.
    Add(Box<ProviderAddArgs>),
    /// List configured providers (API keys are always redacted).
    List {
        #[arg(long)]
        json: bool,
    },
    /// Show details for one provider (API key redacted).
    Show {
        name: String,
        #[arg(long)]
        json: bool,
    },
    /// Remove a named provider.
    Remove { name: String },
}

#[derive(Args)]
pub struct ProviderAddArgs {
    /// Provider name (presets: anthropic, openai, gemini, openrouter, deepseek, kimi, glm, ollama; or any custom name).
    pub name: String,
    /// API protocol (defaults from preset, or openai for custom providers).
    #[arg(long, value_enum)]
    pub protocol: Option<Protocol>,
    /// Upstream base URL without trailing /v1 (defaults from preset when known).
    #[arg(long, value_parser = upstream_url)]
    pub base_url: Option<Url>,
    /// Authentication mode (`api-key` or `passthrough` to forward the client's own header to its same-protocol official endpoint).
    #[arg(long, value_enum, default_value_t = AuthMode::ApiKey)]
    pub auth: AuthMode,
    /// API key literal, or env reference like `env:ANTHROPIC_API_KEY` / `$ANTHROPIC_API_KEY`.
    #[arg(long)]
    pub api_key: Option<String>,
    /// Comma-separated additional API keys (or `env:VAR` refs) for automatic multi-key failover (429/401/403).
    #[arg(long, value_delimiter = ',')]
    pub api_keys: Vec<String>,
    /// Environment variable holding this provider's API key (preferred over inline keys).
    #[arg(long)]
    pub api_key_env: Option<String>,
    /// Comma-separated model IDs offered by this provider.
    #[arg(long, value_delimiter = ',')]
    pub models: Vec<String>,
    /// Priority (lower number = higher priority, default 100).
    #[arg(long, default_value_t = 100)]
    pub priority: u32,
    /// Relative weight for round-robin routing groups (default 1).
    #[arg(long, default_value_t = 1, value_parser = clap::value_parser!(u32).range(1..=100))]
    pub weight: u32,
    /// Register provider as disabled.
    #[arg(long)]
    pub disabled: bool,
    /// Token allowance per reset window for `routing=pace` groups (e.g. `1000000`).
    #[arg(long)]
    pub quota_limit: Option<u64>,
    /// Quota reset cadence for `routing=pace` (`daily`, `weekly`, or `monthly`).
    #[arg(long, value_enum)]
    pub quota_reset: Option<QuotaReset>,
}

#[derive(Subcommand)]
pub enum GroupCmd {
    /// Add or update a named routing group with failover, round-robin, usage, or pace strategy.
    Add(GroupAddArgs),
    /// List configured routing groups.
    List {
        #[arg(long)]
        json: bool,
    },
    /// Remove a named routing group.
    Remove { name: String },
}

#[derive(Args)]
pub struct GroupAddArgs {
    /// Routing group name (referenced as `group/<name>`).
    pub name: String,
    /// Ordered comma-separated `provider/model` targets (e.g. `anthropic/claude-opus-5-5,openai/gpt-5.2`).
    #[arg(long, alias = "targets", value_delimiter = ',')]
    pub models: Vec<String>,
    /// Routing strategy across targets in the group (`failover`, `round-robin`, `usage`, or `pace`).
    #[arg(long, alias = "routing", value_enum)]
    pub strategy: Option<GroupStrategy>,
    /// Optional yetone/magpie-style arguments (`models=a,b`, `routing=failover|round-robin|usage|pace`).
    #[arg(value_name = "SPEC")]
    pub specs: Vec<String>,
}

#[derive(Subcommand)]
pub enum ProfileCmd {
    /// Save current agent model/group routes as a named scene profile.
    Save {
        name: String,
        /// Optional explicit agent=target overrides (repeatable, e.g. --route claude=group/opus-pool).
        #[arg(long = "route")]
        routes: Vec<String>,
    },
    /// Activate a saved profile and re-wire all bound agents losslessly.
    Use {
        name: String,
        /// Update gateway route bindings only without modifying agent config files.
        #[arg(long)]
        no_wire: bool,
    },
    /// List all saved scene profiles.
    List {
        #[arg(long)]
        json: bool,
    },
    /// Delete a saved profile.
    Remove { name: String },
}

#[derive(Args)]
pub struct UseArgs {
    /// Saved profile name (`use <profile>`), or agent name (`claude|codex|opencode|gemini`) when followed by `<target>`.
    pub first: String,
    /// Target model or route group (`<provider>/<model>` or `group/<name>`) when binding an agent.
    pub target: Option<String>,
    /// Save/switch gateway route bindings only without modifying agent config files.
    #[arg(long)]
    pub no_wire: bool,
}

#[derive(Args)]
pub struct AgentShortcutArgs {
    /// Target model, route group, or `passthrough` (`<provider>/<model>`, `group/<name>`, or `passthrough`). Omit to show current route.
    pub target: Option<String>,
    /// Save the gateway route binding only without modifying the agent's config file.
    #[arg(long)]
    pub no_wire: bool,
}

#[derive(Args)]
pub struct SaveShortcutArgs {
    /// Name of the profile to save (shortcut for `profile save <name>`).
    pub name: String,
    /// Optional explicit agent=target overrides (repeatable, e.g. --route claude=group/opus-pool).
    #[arg(long = "route")]
    pub routes: Vec<String>,
}

pub fn run_provider(cmd: ProviderCmd) -> Result<(), String> {
    match cmd {
        ProviderCmd::Add(args) => {
            let args = *args;
            validate_name("provider", &args.name)?;
            let preset_defaults = preset(&args.name);
            let protocol = args
                .protocol
                .or_else(|| preset_defaults.map(|(p, _)| p))
                .unwrap_or(Protocol::Openai);
            let base_url = match args.base_url {
                Some(u) => u.as_str().trim_end_matches('/').to_owned(),
                None => preset_defaults
                    .map(|(_, url)| url.to_owned())
                    .ok_or_else(|| {
                        format!(
                            "provider '{}' is not a built-in preset; pass --base-url <URL>",
                            args.name
                        )
                    })?,
            };
            let mut api_key = None;
            let mut api_key_env = args.api_key_env.filter(|s| !s.trim().is_empty());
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
                    let env_ref = env_ref.trim();
                    if env_ref.is_empty() {
                        return Err("empty environment variable reference in --api-key".into());
                    }
                    api_key_env = Some(env_ref.to_owned());
                } else {
                    api_key = Some(raw_key.to_owned());
                }
            }
            let mut api_keys: Vec<String> = Vec::new();
            for raw in args.api_keys {
                let trimmed = raw.trim();
                if trimmed.is_empty() {
                    continue;
                }
                if api_key.as_deref() == Some(trimmed) || api_keys.iter().any(|k| k == trimmed) {
                    continue;
                }
                if api_key.is_none()
                    && api_key_env.is_none()
                    && !trimmed.starts_with("env:")
                    && !trimmed.starts_with('$')
                {
                    api_key = Some(trimmed.to_owned());
                } else {
                    api_keys.push(trimmed.to_owned());
                }
            }
            if args.auth == AuthMode::Oauth {
                return Err(
                    "import OAuth subscription accounts with `magpie-rust auth import codex|claude|gemini|magpie` instead of `provider add --auth oauth`"
                        .into(),
                );
            }
            if args.auth == AuthMode::Passthrough
                && (api_key.is_some() || api_key_env.is_some() || !api_keys.is_empty())
            {
                return Err(
                    "--auth passthrough forwards client headers without storing keys; omit --api-key, --api-keys, and --api-key-env"
                        .into(),
                );
            }
            let models: Vec<String> = args
                .models
                .into_iter()
                .map(|m| m.trim().to_owned())
                .filter(|m| !m.is_empty())
                .collect();
            let (_, summary) = update(|reg| {
                let existing_quota_groups = reg
                    .providers
                    .get(&args.name)
                    .map(|p| p.quota_groups.clone())
                    .unwrap_or_default();
                let provider = Provider {
                    name: args.name.clone(),
                    protocol,
                    base_url,
                    auth: args.auth,
                    api_key,
                    api_keys,
                    api_key_env,
                    oauth: None,
                    models,
                    priority: args.priority,
                    weight: args.weight,
                    enabled: !args.disabled,
                    quota_limit: args.quota_limit,
                    quota_reset: args
                        .quota_reset
                        .or_else(|| args.quota_limit.map(|_| QuotaReset::Daily)),
                    quota_groups: existing_quota_groups,
                };
                let summary = provider.public_json();
                reg.providers.insert(args.name.clone(), provider);
                Ok((true, summary))
            })?;
            println!(
                "Saved provider '{}' ({} -> {}, key: {}, priority: {}, weight: {})",
                args.name,
                summary["protocol"].as_str().unwrap_or_default(),
                summary["base_url"].as_str().unwrap_or_default(),
                summary["api_key_source"].as_str().unwrap_or("none"),
                args.priority,
                args.weight,
            );
            Ok(())
        }
        ProviderCmd::List { json: as_json } => {
            let reg = load()?;
            let items = reg.providers_public_json();
            if as_json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&items).map_err(|e| e.to_string())?
                );
                return Ok(());
            }
            if items.is_empty() {
                if let Ok(legacy) = std::env::var("MAGPIE_RUST_UPSTREAM") {
                    println!("No named providers configured yet (using single-upstream {legacy}).");
                    println!(
                        "Add one with: magpie-rust provider add anthropic --api-key-env ANTHROPIC_API_KEY"
                    );
                } else {
                    println!(
                        "No providers configured. Add one with `magpie-rust provider add <name> ...`."
                    );
                }
                return Ok(());
            }
            println!(
                "{:<16} {:<16} {:<36} {:<18} {:<5} {:<4} MODELS",
                "NAME", "PROTOCOL", "BASE URL", "API KEY", "PRIO", "WT"
            );
            for p in items {
                let models = p["models"]
                    .as_array()
                    .map(|a| {
                        a.iter()
                            .filter_map(Value::as_str)
                            .collect::<Vec<_>>()
                            .join(",")
                    })
                    .unwrap_or_default();
                let key_count = p["api_key_count"].as_u64().unwrap_or(0);
                let count_suffix = if key_count > 1 {
                    format!(" ({key_count})")
                } else {
                    String::new()
                };
                let key_state = format!(
                    "{}{}{}",
                    p["api_key_source"].as_str().unwrap_or("none"),
                    count_suffix,
                    if p["api_key_configured"] == true {
                        " ✓"
                    } else {
                        ""
                    }
                );
                println!(
                    "{:<16} {:<16} {:<36} {:<18} {:<5} {:<4} {}",
                    p["name"].as_str().unwrap_or_default(),
                    p["protocol"].as_str().unwrap_or_default(),
                    p["base_url"].as_str().unwrap_or_default(),
                    key_state,
                    p["priority"].as_u64().unwrap_or(100),
                    p["weight"].as_u64().unwrap_or(1),
                    if models.is_empty() { "-" } else { &models },
                );
            }
            Ok(())
        }
        ProviderCmd::Show {
            name,
            json: as_json,
        } => {
            let reg = load()?;
            let Some(p) = reg.providers.get(&name) else {
                return Err(format!(
                    "provider '{name}' not found. Run `magpie-rust provider list` or `magpie-rust provider add {name} ...`."
                ));
            };
            let val = p.public_json();
            if as_json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&val).map_err(|e| e.to_string())?
                );
            } else {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&val).map_err(|e| e.to_string())?
                );
            }
            Ok(())
        }
        ProviderCmd::Remove { name } => {
            update(|reg| {
                if reg.providers.remove(&name).is_none() {
                    return Err(format!(
                        "provider '{name}' not found. Run `magpie-rust provider list` to see configured providers."
                    ));
                }
                Ok((true, ()))
            })?;
            println!("Removed provider '{name}'");
            Ok(())
        }
    }
}

pub fn run_group(cmd: GroupCmd) -> Result<(), String> {
    match cmd {
        GroupCmd::Add(args) => {
            validate_name("group", &args.name)?;
            let mut raw_models = args.models;
            let mut strategy = args.strategy;
            for spec in args.specs {
                if let Some(rest) = spec
                    .strip_prefix("models=")
                    .or_else(|| spec.strip_prefix("targets="))
                {
                    for item in rest.split(',') {
                        let trimmed = item.trim();
                        if !trimmed.is_empty() {
                            raw_models.push(trimmed.to_owned());
                        }
                    }
                } else if let Some(rest) = spec
                    .strip_prefix("routing=")
                    .or_else(|| spec.strip_prefix("strategy="))
                {
                    strategy = Some(match rest.trim().to_ascii_lowercase().as_str() {
                        "failover" => GroupStrategy::Failover,
                        "round-robin" | "round_robin" | "rr" => GroupStrategy::RoundRobin,
                        "usage" | "least-used" | "least_used" => GroupStrategy::Usage,
                        "pace" => GroupStrategy::Pace,
                        other => {
                            return Err(format!(
                                "invalid routing strategy '{other}': expected 'failover', 'round-robin', 'usage', or 'pace'. Example: `magpie-rust group add {} models=... routing=pace`",
                                args.name
                            ));
                        }
                    });
                } else if spec.contains('/') && !spec.contains('=') {
                    for item in spec.split(',') {
                        let trimmed = item.trim();
                        if !trimmed.is_empty() {
                            raw_models.push(trimmed.to_owned());
                        }
                    }
                } else {
                    return Err(format!(
                        "unrecognized group argument '{spec}': use --models a,b / models=a,b and --strategy / routing=failover|round-robin|usage|pace"
                    ));
                }
            }
            let strategy = strategy.unwrap_or(GroupStrategy::Failover);
            let (_, specs) = update(|reg| {
                let mut targets = Vec::new();
                for raw in &raw_models {
                    let target = GroupTarget::parse(raw)?;
                    if !reg.providers.contains_key(&target.provider) {
                        return Err(format!(
                            "provider '{}' referenced by '{}' is not configured. Add it first with `magpie-rust provider add {} ...`",
                            target.provider, raw, target.provider
                        ));
                    }
                    targets.push(target);
                }
                if targets.is_empty() {
                    return Err(
                        "at least one provider/model target is required (pass --models a,b or models=a,b)"
                            .into(),
                    );
                }
                let specs: Vec<String> = targets.iter().map(GroupTarget::spec).collect();
                let group = Group {
                    name: args.name.clone(),
                    strategy,
                    targets,
                };
                reg.groups.insert(args.name.clone(), group);
                Ok((true, specs))
            })?;
            println!(
                "Saved group 'group/{}' (strategy: {}, targets: {})",
                args.name,
                strategy.as_str(),
                specs.join(", ")
            );
            Ok(())
        }
        GroupCmd::List { json: as_json } => {
            let reg = load()?;
            let items = reg.groups_public_json();
            if as_json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&items).map_err(|e| e.to_string())?
                );
                return Ok(());
            }
            if items.is_empty() {
                println!(
                    "No routing groups configured. Create one with `magpie-rust group add <name> --models <provider/model,...>`."
                );
                return Ok(());
            }
            println!("{:<22} {:<14} TARGETS", "GROUP", "STRATEGY");
            for g in items {
                let targets = g["targets"]
                    .as_array()
                    .map(|a| {
                        a.iter()
                            .filter_map(|t| t["spec"].as_str())
                            .collect::<Vec<_>>()
                            .join(" -> ")
                    })
                    .unwrap_or_default();
                println!(
                    "group/{:<16} {:<14} {}",
                    g["name"].as_str().unwrap_or_default(),
                    g["strategy"].as_str().unwrap_or_default(),
                    targets
                );
            }
            Ok(())
        }
        GroupCmd::Remove { name } => {
            let clean = name.strip_prefix("group/").unwrap_or(&name);
            update(|reg| {
                if reg.groups.remove(clean).is_none() {
                    return Err(format!(
                        "group '{clean}' not found. Run `magpie-rust group list` to see configured groups."
                    ));
                }
                Ok((true, ()))
            })?;
            println!("Removed group 'group/{clean}'");
            Ok(())
        }
    }
}

pub fn bind_agent(
    agent: &str,
    target: &str,
    no_wire: bool,
    home: Option<PathBuf>,
) -> Result<(), String> {
    validate_agent(agent)?;
    if target == "passthrough" {
        let (prov_name, protocol, base_url) = match agent {
            "claude" => (
                "claude-sub",
                Protocol::Anthropic,
                "https://api.anthropic.com",
            ),
            "codex" => (
                "codex-sub",
                Protocol::OpenaiResponses,
                "https://api.openai.com",
            ),
            "opencode" => ("openai-sub", Protocol::Openai, "https://api.openai.com"),
            "gemini" => (
                "gemini-sub",
                Protocol::Openai,
                "https://generativelanguage.googleapis.com/v1beta/openai",
            ),
            _ => unreachable!(),
        };
        let spec = format!("{prov_name}/*");
        update(|reg| {
            reg.providers
                .entry(prov_name.to_owned())
                .or_insert_with(|| Provider {
                    name: prov_name.to_owned(),
                    protocol,
                    base_url: base_url.to_owned(),
                    auth: AuthMode::Passthrough,
                    api_key: None,
                    api_keys: Vec::new(),
                    api_key_env: None,
                    oauth: None,
                    models: Vec::new(),
                    priority: default_priority(),
                    weight: default_weight(),
                    enabled: true,
                    quota_limit: None,
                    quota_reset: None,
                    quota_groups: Vec::new(),
                });
            if !no_wire {
                crate::clients::wire_passthrough(home, agent)?;
            }
            reg.agent_routes.insert(agent.to_owned(), spec.clone());
            Ok((true, ()))
        })?;
        println!(
            "Bound agent '{}' -> '{}' (subscription passthrough — client auth forwarded verbatim, never stored or logged){}",
            agent,
            spec,
            if no_wire {
                " [gateway route only]"
            } else {
                " [lossless .magpie-rust.bak wiring updated]"
            }
        );
        return Ok(());
    }
    let (_, uses_passthrough) = update(|reg| {
        reg.validate_target_spec(target)?;
        let uses_passthrough = reg.target_uses_passthrough(target);
        if !no_wire {
            if uses_passthrough {
                crate::clients::wire_passthrough(home, agent)?;
            } else {
                crate::clients::wire_target(home, agent, target)?;
            }
        }
        reg.agent_routes.insert(agent.to_owned(), target.to_owned());
        Ok((true, uses_passthrough))
    })?;
    println!(
        "Bound agent '{}' -> '{}'{}",
        agent,
        target,
        match (no_wire, uses_passthrough) {
            (true, false) => " (gateway route only)",
            (true, true) => " (passthrough gateway route only)",
            (false, true) =>
                " (passthrough wiring — client auth & model preserved, backup saved to .magpie-rust.bak)",
            (false, false) => " (gateway route + lossless .magpie-rust.bak wiring updated)",
        }
    );
    Ok(())
}

pub fn run_agent_shortcut(
    agent: &str,
    args: AgentShortcutArgs,
    home: Option<PathBuf>,
) -> Result<(), String> {
    validate_agent(agent)?;
    match args.target {
        Some(target) => bind_agent(agent, &target, args.no_wire, home),
        None => {
            let reg = load()?;
            match reg.agent_routes.get(agent) {
                Some(target) => println!("{agent} -> {target}"),
                None => println!(
                    "{agent}: no model or group bound yet. Run `magpie-rust {agent} <provider/model|group/name>`."
                ),
            }
            Ok(())
        }
    }
}

pub fn run_use(args: UseArgs, home: Option<PathBuf>) -> Result<(), String> {
    match args.target {
        Some(target) => bind_agent(&args.first, &target, args.no_wire, home),
        None => run_profile(
            ProfileCmd::Use {
                name: args.first,
                no_wire: args.no_wire,
            },
            home,
        ),
    }
}

pub fn run_save(args: SaveShortcutArgs, home: Option<PathBuf>) -> Result<(), String> {
    run_profile(
        ProfileCmd::Save {
            name: args.name,
            routes: args.routes,
        },
        home,
    )
}

pub fn run_profile(cmd: ProfileCmd, home: Option<PathBuf>) -> Result<(), String> {
    match cmd {
        ProfileCmd::Save { name, routes } => {
            validate_name("profile", &name)?;
            let (_, route_count) = update(|reg| {
                let mut agent_routes = reg.agent_routes.clone();
                for entry in routes {
                    let Some((agent, target)) = entry.split_once('=') else {
                        return Err(format!(
                            "invalid --route '{entry}': expected <agent>=<provider/model|group/name>"
                        ));
                    };
                    let agent = agent.trim();
                    let target = target.trim();
                    validate_agent(agent)?;
                    reg.validate_target_spec(target)?;
                    agent_routes.insert(agent.to_owned(), target.to_owned());
                }
                let count = agent_routes.len();
                let profile = Profile {
                    name: name.clone(),
                    agent_routes,
                    saved_unix_ms: now_ms(),
                };
                reg.profiles.insert(name.clone(), profile);
                reg.active_profile = Some(name.clone());
                Ok((true, count))
            })?;
            println!(
                "Saved profile '{}' with {} agent route(s)",
                name, route_count
            );
            Ok(())
        }
        ProfileCmd::Use { name, no_wire } => {
            let (_, route_count) = update(|reg| {
                let Some(profile) = reg.profiles.get(&name).cloned() else {
                    return Err(format!(
                        "profile '{name}' not found. Run `magpie-rust save {name}` first or check `magpie-rust profile list`."
                    ));
                };
                for target in profile.agent_routes.values() {
                    reg.validate_target_spec(target)?;
                }
                if !no_wire {
                    for (agent, target) in &profile.agent_routes {
                        if reg.target_uses_passthrough(target) {
                            crate::clients::wire_passthrough(home.clone(), agent)?;
                        } else {
                            crate::clients::wire_target(home.clone(), agent, target)?;
                        }
                    }
                }
                let count = profile.agent_routes.len();
                reg.agent_routes = profile.agent_routes;
                reg.active_profile = Some(name.clone());
                Ok((true, count))
            })?;
            println!(
                "Switched to profile '{}' ({} agent route(s){})",
                name,
                route_count,
                if no_wire {
                    ", gateway routes only"
                } else {
                    ", agent configs re-wired"
                }
            );
            Ok(())
        }
        ProfileCmd::List { json: as_json } => {
            let reg = load()?;
            let items = reg.profiles_public_json();
            if as_json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&items).map_err(|e| e.to_string())?
                );
                return Ok(());
            }
            if items.is_empty() {
                println!("No profiles saved. Save one with `magpie-rust profile save <name>`.");
                return Ok(());
            }
            println!("{:<18} {:<8} ROUTES", "PROFILE", "ACTIVE");
            for p in items {
                let routes = p["agent_routes"]
                    .as_object()
                    .map(|m| {
                        m.iter()
                            .map(|(k, v)| format!("{k}={}", v.as_str().unwrap_or_default()))
                            .collect::<Vec<_>>()
                            .join(", ")
                    })
                    .unwrap_or_default();
                println!(
                    "{:<18} {:<8} {}",
                    p["name"].as_str().unwrap_or_default(),
                    if p["active"] == true { "*" } else { "" },
                    if routes.is_empty() { "-" } else { &routes },
                );
            }
            Ok(())
        }
        ProfileCmd::Remove { name } => {
            update(|reg| {
                if reg.profiles.remove(&name).is_none() {
                    return Err(format!(
                        "profile '{name}' not found. Run `magpie-rust profile list` to see saved profiles."
                    ));
                }
                if reg.active_profile.as_deref() == Some(name.as_str()) {
                    reg.active_profile = None;
                }
                Ok((true, ()))
            })?;
            println!("Removed profile '{name}'");
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_robin_respects_weights_and_includes_all_failover_backups() {
        let mut reg = Registry::default();
        reg.providers.insert(
            "p1".into(),
            Provider {
                name: "p1".into(),
                protocol: Protocol::Openai,
                base_url: "http://127.0.0.1:9001".into(),
                auth: AuthMode::ApiKey,
                api_key: Some("k1".into()),
                api_keys: Vec::new(),
                api_key_env: None,
                oauth: None,
                models: vec!["m1".into()],
                priority: 10,
                weight: 2,
                enabled: true,
                quota_limit: None,
                quota_reset: None,
                quota_groups: Vec::new(),
            },
        );
        reg.providers.insert(
            "p2".into(),
            Provider {
                name: "p2".into(),
                protocol: Protocol::Anthropic,
                base_url: "http://127.0.0.1:9002".into(),
                auth: AuthMode::ApiKey,
                api_key: Some("k2".into()),
                api_keys: Vec::new(),
                api_key_env: None,
                oauth: None,
                models: vec!["m2".into()],
                priority: 20,
                weight: 1,
                enabled: true,
                quota_limit: None,
                quota_reset: None,
                quota_groups: Vec::new(),
            },
        );
        reg.groups.insert(
            "pool".into(),
            Group {
                name: "pool".into(),
                strategy: GroupStrategy::RoundRobin,
                targets: vec![
                    GroupTarget {
                        provider: "p1".into(),
                        model: "m1".into(),
                    },
                    GroupTarget {
                        provider: "p2".into(),
                        model: "m2".into(),
                    },
                ],
            },
        );

        let store = RegistryStore {
            path: None,
            state: Mutex::new((None, Arc::new(reg))),
            rr_counters: Mutex::new(HashMap::new()),
        };

        let mut primaries = Vec::new();
        for _ in 0..3 {
            let (cands, is_group) = store.resolve("group/pool").unwrap().unwrap();
            assert!(is_group);
            assert_eq!(cands.len(), 2);
            primaries.push(cands[0].provider.name.clone());
        }
        assert_eq!(primaries, vec!["p1", "p1", "p2"]);
    }

    #[test]
    fn provider_public_json_never_exposes_inline_api_key() {
        let p = Provider {
            name: "openai".into(),
            protocol: Protocol::Openai,
            base_url: "https://api.openai.com".into(),
            auth: AuthMode::ApiKey,
            api_key: Some("sk-super-secret-value".into()),
            api_keys: Vec::new(),
            api_key_env: None,
            oauth: None,
            models: vec!["gpt-5.2".into()],
            priority: 10,
            weight: 1,
            enabled: true,
            quota_limit: None,
            quota_reset: None,
            quota_groups: Vec::new(),
        };
        let pub_json = p.public_json();
        assert!(!pub_json.to_string().contains("sk-super-secret-value"));
        assert_eq!(pub_json["api_key_configured"], true);
        assert_eq!(pub_json["api_key_source"], "inline");
    }

    #[test]
    fn pace_prefers_higher_remaining_per_time_over_usage_order() {
        let mut reg = Registry::default();
        // monthly_big has 150k remaining over a whole month; daily_urgent has 100k remaining today.
        // At any point where > 1.5 days remain in the month, daily_urgent has a higher burn rate
        // (remaining / secs_until_reset) even if monthly_big has more absolute quota or 0 prior usage.
        reg.providers.insert(
            "monthly_big".into(),
            Provider {
                name: "monthly_big".into(),
                protocol: Protocol::Openai,
                base_url: "http://127.0.0.1:9101".into(),
                auth: AuthMode::ApiKey,
                api_key: Some("k1".into()),
                api_keys: Vec::new(),
                api_key_env: None,
                oauth: None,
                models: vec!["m".into()],
                priority: 10,
                weight: 1,
                enabled: true,
                quota_limit: Some(150_000),
                quota_reset: Some(QuotaReset::Monthly),
                quota_groups: Vec::new(),
            },
        );
        reg.providers.insert(
            "daily_urgent".into(),
            Provider {
                name: "daily_urgent".into(),
                protocol: Protocol::Openai,
                base_url: "http://127.0.0.1:9102".into(),
                auth: AuthMode::ApiKey,
                api_key: Some("k2".into()),
                api_keys: Vec::new(),
                api_key_env: None,
                oauth: None,
                models: vec!["m".into()],
                priority: 20,
                weight: 1,
                enabled: true,
                quota_limit: Some(100_000),
                quota_reset: Some(QuotaReset::Daily),
                quota_groups: Vec::new(),
            },
        );
        reg.groups.insert(
            "pace-pool".into(),
            Group {
                name: "pace-pool".into(),
                strategy: GroupStrategy::Pace,
                targets: vec![
                    GroupTarget {
                        provider: "monthly_big".into(),
                        model: "m".into(),
                    },
                    GroupTarget {
                        provider: "daily_urgent".into(),
                        model: "m".into(),
                    },
                ],
            },
        );
        reg.groups.insert(
            "usage-pool".into(),
            Group {
                name: "usage-pool".into(),
                strategy: GroupStrategy::Usage,
                targets: vec![
                    GroupTarget {
                        provider: "monthly_big".into(),
                        model: "m".into(),
                    },
                    GroupTarget {
                        provider: "daily_urgent".into(),
                        model: "m".into(),
                    },
                ],
            },
        );

        let dir = tempfile::tempdir().unwrap();
        let ledger = crate::ledger::UsageLedger::open(Some(dir.path().to_path_buf()));
        // Give daily_urgent 20,000 tokens of prior usage (80k remaining today), while monthly_big has 0 usage.
        let ctx = crate::ledger::RecordContext {
            provider: "daily_urgent".into(),
            group: None,
            agent: "claude".into(),
            client: "Claude Code".into(),
            caller: None,
            model: Some("m".into()),
            request_model: Some("m".into()),
            account: None,
            route: "/v1/chat/completions".into(),
            input_bytes: 100,
            price: None,
            ttfb_ms: None,
        };
        ledger.record_completion(&ctx, 200, false, 100, Some(15_000), Some(5_000));

        let store = RegistryStore {
            path: None,
            state: Mutex::new((None, Arc::new(reg))),
            rr_counters: Mutex::new(HashMap::new()),
        };

        // `usage` picks monthly_big (0 < 20,000 used tokens).
        let (usage_cands, _) = store
            .resolve_with_usage("group/usage-pool", Some(&ledger))
            .unwrap()
            .unwrap();
        assert_eq!(usage_cands[0].provider.name, "monthly_big");

        // `pace` compares remaining / seconds_until_reset: if > 2 days remain in the month,
        // daily_urgent (80k / <=1d) beats monthly_big (150k / >2d).
        let now_ms = crate::share::now_unix_ms();
        let (_, day_end) = QuotaReset::Daily.window(now_ms);
        let (_, month_end) = QuotaReset::Monthly.window(now_ms);
        let daily_rate = 80_000.0 / ((day_end.saturating_sub(now_ms) / 1000).max(1) as f64);
        let monthly_rate = 150_000.0 / ((month_end.saturating_sub(now_ms) / 1000).max(1) as f64);
        let (pace_cands, _) = store
            .resolve_with_usage("group/pace-pool", Some(&ledger))
            .unwrap()
            .unwrap();
        let expected = if daily_rate > monthly_rate {
            "daily_urgent"
        } else {
            "monthly_big"
        };
        assert_eq!(pace_cands[0].provider.name, expected);
    }

    #[test]
    fn persist_and_read_retry_recover_from_transient_windows_errors() {
        let mut persist_calls = 0usize;
        let res = retry_persist_loop(
            "temp-payload".to_owned(),
            WINDOWS_FS_MAX_RETRIES,
            is_transient_windows_fs_error,
            |_| Duration::from_millis(0),
            |payload| {
                assert_eq!(payload, "temp-payload");
                persist_calls += 1;
                match persist_calls {
                    1 => Err((
                        payload,
                        io::Error::new(io::ErrorKind::PermissionDenied, "busy"),
                    )),
                    2 => Err((payload, io::Error::from_raw_os_error(5))),
                    3 => Err((payload, io::Error::from_raw_os_error(32))),
                    _ => Ok(()),
                }
            },
        );
        assert!(
            res.is_ok(),
            "transient persist errors should recover: {res:?}"
        );
        assert_eq!(persist_calls, 4);

        let mut read_calls = 0usize;
        let read_res = retry_read_loop(
            WINDOWS_FS_MAX_RETRIES,
            is_transient_windows_fs_error,
            |_| Duration::from_millis(0),
            || {
                read_calls += 1;
                match read_calls {
                    1 => Err(io::Error::from_raw_os_error(5)),
                    2 => Err(io::Error::from_raw_os_error(32)),
                    _ => Ok("{\"schema_version\":1}".to_owned()),
                }
            },
        );
        assert_eq!(read_res.unwrap(), "{\"schema_version\":1}");
        assert_eq!(read_calls, 3);
    }

    #[test]
    fn persist_retry_short_circuits_on_non_transient_or_readonly_and_bounds_retries() {
        // Non-transient error fails immediately on attempt 1.
        let mut non_transient_calls = 0usize;
        let err = retry_persist_loop(
            (),
            WINDOWS_FS_MAX_RETRIES,
            is_transient_windows_fs_error,
            |_| Duration::from_millis(0),
            |t| {
                non_transient_calls += 1;
                Err((t, io::Error::new(io::ErrorKind::NotFound, "missing")))
            },
        )
        .unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::NotFound);
        assert_eq!(non_transient_calls, 1);

        // Read-only target file short-circuits retry immediately (zero retries).
        let dir = tempfile::tempdir().unwrap();
        let ro_file = dir.path().join("magpie.json");
        fs::write(&ro_file, "{}\n").unwrap();
        let mut perms = fs::metadata(&ro_file).unwrap().permissions();
        perms.set_readonly(true);
        fs::set_permissions(&ro_file, perms).unwrap();
        assert!(target_is_readonly(&ro_file));

        let mut ro_calls = 0usize;
        let err = retry_persist_loop(
            (),
            WINDOWS_FS_MAX_RETRIES,
            |e| is_transient_windows_fs_error(e) && !target_is_readonly(&ro_file),
            |_| Duration::from_millis(0),
            |t| {
                ro_calls += 1;
                Err((t, io::Error::from_raw_os_error(5)))
            },
        )
        .unwrap_err();
        assert_eq!(err.raw_os_error(), Some(5));
        assert_eq!(ro_calls, 1);

        // Restore write permission so TempDir cleanup succeeds on Windows.
        #[allow(clippy::permissions_set_readonly_false)]
        {
            let mut rw = fs::metadata(&ro_file).unwrap().permissions();
            rw.set_readonly(false);
            fs::set_permissions(&ro_file, rw).unwrap();
        }

        // Persistent transient errors stop after exactly max_retries + 1 attempts.
        let mut exhaust_calls = 0usize;
        let err = retry_persist_loop(
            (),
            3,
            is_transient_windows_fs_error,
            |_| Duration::from_millis(0),
            |t| {
                exhaust_calls += 1;
                Err((t, io::Error::from_raw_os_error(32)))
            },
        )
        .unwrap_err();
        assert_eq!(err.raw_os_error(), Some(32));
        assert_eq!(exhaust_calls, 4);
    }

    #[test]
    fn shared_lock_reads_succeed_in_readonly_dir_and_under_concurrent_updates() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("magpie.json");

        // Concurrent readers (RegistryStore::snapshot + load_from_path) and writers (update_at)
        // never deadlock and preserve every update.
        save_to_path(&path, &Registry::default()).unwrap();
        let store = Arc::new(RegistryStore::open(Some(path.clone())).unwrap());
        let stop = Arc::new(std::sync::atomic::AtomicBool::new(false));

        let reader_store = Arc::clone(&store);
        let reader_path = path.clone();
        let reader_stop = Arc::clone(&stop);
        let reader = std::thread::spawn(move || {
            let mut reads = 0usize;
            while !reader_stop.load(std::sync::atomic::Ordering::Relaxed) {
                let _ = reader_store.snapshot();
                let _ = load_from_path(&reader_path).unwrap();
                reads += 1;
            }
            reads
        });

        for i in 0..16 {
            update_at(&path, |reg| {
                reg.providers.insert(
                    format!("p-{i}"),
                    Provider {
                        name: format!("p-{i}"),
                        protocol: Protocol::Openai,
                        base_url: "http://127.0.0.1:19999".into(),
                        auth: AuthMode::ApiKey,
                        api_key: Some(format!("sk-{i}")),
                        api_keys: Vec::new(),
                        api_key_env: None,
                        oauth: None,
                        models: vec!["m".into()],
                        priority: 100,
                        weight: 1,
                        enabled: true,
                        quota_limit: None,
                        quota_reset: None,
                        quota_groups: Vec::new(),
                    },
                );
                Ok((true, ()))
            })
            .unwrap();
        }
        stop.store(true, std::sync::atomic::Ordering::Relaxed);
        let reads = reader.join().unwrap();
        assert!(reads > 0);
        assert_eq!(store.snapshot().providers.len(), 16);

        // Read-only directory without magpie.lock remains readable without creating lock files.
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let ro_dir = dir.path().join("ro-no-lock");
            fs::create_dir_all(&ro_dir).unwrap();
            let ro_path = ro_dir.join("magpie.json");
            save_to_path(&ro_path, &Registry::default()).unwrap();
            fs::set_permissions(&ro_dir, fs::Permissions::from_mode(0o555)).unwrap();

            assert!(load_from_path(&ro_path).is_ok());
            assert!(!ro_dir.join("magpie.lock").exists());
            let write_err = update_at(&ro_path, |reg| {
                reg.privacy_enabled = true;
                Ok((true, ()))
            })
            .unwrap_err();
            let expected_prefix = format!("cannot write {}: ", ro_path.display());
            let suffix = write_err
                .strip_prefix(&expected_prefix)
                .unwrap_or_else(|| panic!("unexpected read-only error: {write_err}"));
            assert!(
                !suffix.contains(".tmp") && !suffix.contains("at path"),
                "leaked temp path in error suffix: {write_err}"
            );

            fs::set_permissions(&ro_dir, fs::Permissions::from_mode(0o755)).unwrap();
        }
    }
}
