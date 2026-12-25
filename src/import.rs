//! One-click migration from original Magpie (`~/.config/magpie/providers.json`
//! and `~/.config/magpie/logins.json`).
//!
//! Imports Anthropic, OpenAI Chat, and OpenAI Responses providers, merges and
//! deduplicates `key` + `keys` into multi-key failover pools, preserves model
//! lists and `quotaGroups` upstream quota probes, imports official OAuth
//! subscription accounts from `logins.json` (unless `--no-logins`), and writes
//! `magpie.json` with strict `0600` permissions on Unix. Raw API keys, OAuth
//! tokens, emails, and account IDs are never echoed to stdout, stderr, or `--json`.

use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

use clap::Args;
use reqwest::Url;
use serde_json::{Value, json};

use crate::{
    registry::{self, AuthMode, Protocol, Provider, QuotaGroup},
    upstream_url,
};

#[derive(Args)]
pub struct ImportMagpieArgs {
    /// Path to original Magpie `providers.json` (defaults to `~/.config/magpie/providers.json`).
    #[arg(long)]
    pub from: Option<PathBuf>,
    /// Optional explicit path to original Magpie `logins.json` (defaults to sibling `logins.json`).
    #[arg(long)]
    pub logins: Option<PathBuf>,
    /// Skip importing OAuth subscription logins from `logins.json`.
    #[arg(long)]
    pub no_logins: bool,
    /// Preview providers that would be imported without writing `magpie.json`.
    #[arg(long)]
    pub dry_run: bool,
    /// Overwrite existing providers in `magpie.json` when names collide.
    #[arg(long)]
    pub overwrite: bool,
    /// Print redacted machine-readable JSON output.
    #[arg(long)]
    pub json: bool,
}

fn default_magpie_providers_path(home: Option<&Path>) -> Option<PathBuf> {
    if let Some(h) = home {
        return Some(h.join(".config").join("magpie").join("providers.json"));
    }
    let get = |key: &str| {
        std::env::var_os(key)
            .filter(|s| !s.is_empty())
            .map(PathBuf::from)
    };
    get("XDG_CONFIG_HOME")
        .or_else(|| get("HOME").map(|p| p.join(".config")))
        .or_else(|| if cfg!(windows) { get("APPDATA") } else { None })
        .or_else(|| get("USERPROFILE").map(|p| p.join(".config")))
        .map(|base| base.join("magpie").join("providers.json"))
}

/// Normalizes an upstream base URL from original Magpie by stripping trailing
/// `/` and trailing `/v1` segments so it matches Magpie-Rust's `base_url` rules.
pub fn normalize_base_url(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    let mut url = Url::parse(trimmed).map_err(|e| format!("invalid URL '{trimmed}': {e}"))?;
    if !matches!(url.scheme(), "http" | "https")
        || url.host().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return Err(format!(
            "unsupported URL '{trimmed}': expected http:// or https:// without credentials, query, or fragment"
        ));
    }
    let stripped_path = url
        .path()
        .trim_end_matches('/')
        .strip_suffix("/v1")
        .unwrap_or_else(|| url.path().trim_end_matches('/'))
        .trim_end_matches('/')
        .to_owned();
    url.set_path(&stripped_path);
    let normalized = url.as_str().trim_end_matches('/').to_owned();
    upstream_url(&normalized)?;
    Ok(normalized)
}

fn sanitize_provider_name(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    if registry::validate_name("provider", trimmed).is_ok() {
        return Ok(trimmed.to_owned());
    }
    let mut cleaned = String::with_capacity(trimmed.len());
    for ch in trimmed.chars() {
        if ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.') {
            cleaned.push(ch);
        } else if !cleaned.ends_with('-') {
            cleaned.push('-');
        }
    }
    let cleaned = cleaned.trim_matches('-').to_owned();
    let candidate = if cleaned.len() > 64 {
        cleaned[..64].trim_end_matches('-').to_owned()
    } else {
        cleaned
    };
    registry::validate_name("provider", &candidate)?;
    Ok(candidate)
}

fn non_empty_str<'a>(obj: &'a serde_json::Map<String, Value>, keys: &[&str]) -> Option<&'a str> {
    keys.iter().find_map(|k| {
        obj.get(*k)
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
    })
}

fn parse_protocol_and_url(
    obj: &serde_json::Map<String, Value>,
) -> Result<(Protocol, String), String> {
    let base_api = non_empty_str(obj, &["baseAPI", "baseApi", "base_api", "protocol"])
        .map(str::to_ascii_lowercase);
    let ant_url = non_empty_str(obj, &["anthropic"]);
    let resp_url = non_empty_str(obj, &["responses", "openaiResponses", "openai_responses"]);
    let oai_url = non_empty_str(obj, &["openai", "chat"]);
    let generic_url = non_empty_str(obj, &["baseURL", "baseUrl", "base_url", "url"]);

    let (protocol, raw_url) = match base_api.as_deref() {
        Some("anthropic" | "messages") => (
            Protocol::Anthropic,
            ant_url.or(generic_url).or(resp_url).or(oai_url),
        ),
        Some("responses" | "openai-responses" | "openai_responses") => (
            Protocol::OpenaiResponses,
            resp_url.or(generic_url).or(oai_url).or(ant_url),
        ),
        Some("openai" | "chat" | "openai-chat" | "chat_completions") => (
            Protocol::Openai,
            oai_url.or(generic_url).or(resp_url).or(ant_url),
        ),
        Some(other) => {
            return Err(format!(
                "unsupported baseAPI '{other}' (expected anthropic, openai, or responses)"
            ));
        }
        None => {
            if let Some(u) = ant_url {
                (Protocol::Anthropic, Some(u))
            } else if let Some(u) = resp_url {
                (Protocol::OpenaiResponses, Some(u))
            } else if let Some(u) = oai_url.or(generic_url) {
                (Protocol::Openai, Some(u))
            } else {
                (Protocol::Openai, None)
            }
        }
    };
    let raw_url = raw_url.ok_or_else(|| "missing upstream URL".to_owned())?;
    let base_url = normalize_base_url(raw_url)?;
    Ok((protocol, base_url))
}

fn extract_keys(obj: &serde_json::Map<String, Value>) -> Vec<String> {
    let mut keys = Vec::new();
    let mut push_unique = |raw: &str| {
        let trimmed = raw.trim();
        if !trimmed.is_empty() && !keys.iter().any(|k| k == trimmed) {
            keys.push(trimmed.to_owned());
        }
    };
    if let Some(primary) = non_empty_str(obj, &["key", "apiKey", "api_key"]) {
        push_unique(primary);
    }
    if let Some(arr) = obj.get("keys").and_then(Value::as_array) {
        for item in arr {
            match item {
                Value::String(s) => push_unique(s),
                Value::Object(map) => {
                    let explicitly_disabled = map.get("enabled").and_then(Value::as_bool)
                        == Some(false)
                        || map.get("disabled").and_then(Value::as_bool) == Some(true);
                    if !explicitly_disabled
                        && let Some(k) = non_empty_str(map, &["key", "apiKey", "api_key"])
                    {
                        push_unique(k);
                    }
                }
                _ => {}
            }
        }
    }
    keys
}

fn extract_models(obj: &serde_json::Map<String, Value>) -> Vec<String> {
    let mut models = Vec::new();
    if let Some(arr) = obj.get("models").and_then(Value::as_array) {
        for item in arr {
            let name = match item {
                Value::String(s) => Some(s.as_str()),
                Value::Object(m) => non_empty_str(m, &["id", "name", "model"]),
                _ => None,
            };
            if let Some(m) = name.map(str::trim).filter(|s| !s.is_empty())
                && !models.iter().any(|existing| existing == m)
            {
                models.push(m.to_owned());
            }
        }
    }
    models
}

fn extract_quota_groups(obj: &serde_json::Map<String, Value>) -> Vec<QuotaGroup> {
    let mut groups = Vec::new();
    let arr = obj
        .get("quotaGroups")
        .or_else(|| obj.get("quota_groups"))
        .and_then(Value::as_array);
    let Some(arr) = arr else {
        return groups;
    };
    for item in arr {
        let Some(map) = item.as_object() else {
            continue;
        };
        let Some(raw_url) = non_empty_str(map, &["url"]) else {
            continue;
        };
        let Ok(parsed) = Url::parse(raw_url) else {
            continue;
        };
        if !matches!(parsed.scheme(), "http" | "https")
            || parsed.host().is_none()
            || !parsed.username().is_empty()
            || parsed.password().is_some()
        {
            continue;
        }
        let name = non_empty_str(map, &["name"]).unwrap_or("quota").to_owned();
        let used = non_empty_str(map, &["used"]).map(str::to_owned);
        let limit = non_empty_str(map, &["limit"]).map(str::to_owned);
        let remaining = non_empty_str(map, &["remaining"]).map(str::to_owned);
        let unit = non_empty_str(map, &["unit"]).map(str::to_owned);
        let method = non_empty_str(map, &["method"]).map(|m| m.to_ascii_uppercase());
        let mut headers = BTreeMap::new();
        if let Some(hdrs) = map.get("headers").and_then(Value::as_object) {
            for (k, v) in hdrs {
                if let Some(val) = v.as_str().map(str::trim).filter(|s| !s.is_empty()) {
                    headers.insert(k.trim().to_owned(), val.to_owned());
                }
            }
        }
        groups.push(QuotaGroup {
            name,
            url: raw_url.to_owned(),
            used,
            limit,
            remaining,
            unit,
            method,
            headers,
        });
    }
    groups
}

/// Parses an original Magpie `providers.json` document into Magpie-Rust `Provider`s.
pub fn parse_magpie_providers(text: &str) -> Result<(Vec<Provider>, Vec<String>), String> {
    let root: Value =
        serde_json::from_str(text).map_err(|e| format!("invalid providers.json: {e}"))?;
    let list = match &root {
        Value::Array(arr) => arr.as_slice(),
        Value::Object(map) => map
            .get("providers")
            .and_then(Value::as_array)
            .map(Vec::as_slice)
            .ok_or_else(|| {
                "providers.json must be an array or an object with a 'providers' array".to_owned()
            })?,
        _ => {
            return Err(
                "providers.json must be an array or an object with a 'providers' array".into(),
            );
        }
    };

    let mut providers = Vec::new();
    let mut warnings = Vec::new();
    let mut seen_names = Vec::new();

    for (idx, item) in list.iter().enumerate() {
        let Some(obj) = item.as_object() else {
            warnings.push(format!("entry #{}: skipped non-object provider", idx + 1));
            continue;
        };
        let raw_name = non_empty_str(obj, &["id", "name"])
            .ok_or_else(|| format!("entry #{}: missing provider id/name", idx + 1))?;
        let name = match sanitize_provider_name(raw_name) {
            Ok(n) => n,
            Err(err) => {
                warnings.push(format!("entry '{}' skipped: {err}", raw_name));
                continue;
            }
        };
        if seen_names.iter().any(|existing| existing == &name) {
            warnings.push(format!("duplicate provider '{}' in source ignored", name));
            continue;
        }
        let (protocol, base_url) = match parse_protocol_and_url(obj) {
            Ok(v) => v,
            Err(err) => {
                warnings.push(format!("provider '{}' skipped: {err}", name));
                continue;
            }
        };
        let mut keys = extract_keys(obj);
        let api_key = if keys.is_empty() {
            None
        } else {
            Some(keys.remove(0))
        };
        let models = extract_models(obj);
        let quota_groups = extract_quota_groups(obj);
        let enabled = !(obj.get("enabled").and_then(Value::as_bool) == Some(false)
            || obj.get("disabled").and_then(Value::as_bool) == Some(true));

        seen_names.push(name.clone());
        providers.push(Provider {
            name,
            protocol,
            base_url,
            auth: AuthMode::ApiKey,
            api_key,
            api_keys: keys,
            api_key_env: None,
            oauth: None,
            models,
            priority: 100,
            weight: 1,
            enabled,
            quota_limit: None,
            quota_reset: None,
            quota_groups,
        });
    }

    Ok((providers, warnings))
}

pub fn run(args: ImportMagpieArgs, home: Option<PathBuf>) -> Result<(), String> {
    let source_path = match args.from {
        Some(p) => p,
        None => default_magpie_providers_path(home.as_deref())
            .ok_or("cannot locate ~/.config/magpie/providers.json; pass --from <path>")?,
    };
    let logins_path = args.logins.clone().or_else(|| {
        source_path
            .parent()
            .map(|dir| dir.join("logins.json"))
            .filter(|p| p.is_file())
    });
    let has_oauth_logins = logins_path.as_deref().is_some_and(Path::is_file);

    let (mut parsed, mut warnings) = if source_path.is_file() {
        let text = fs::read_to_string(&source_path)
            .map_err(|e| format!("cannot read {}: {e}", source_path.display()))?;
        parse_magpie_providers(&text)?
    } else if !args.no_logins && has_oauth_logins {
        (Vec::new(), Vec::new())
    } else {
        return Err(format!(
            "cannot read {}: file not found",
            source_path.display()
        ));
    };

    let mut oauth_logins_parsed = 0usize;
    if !args.no_logins
        && let Some(lp) = logins_path.as_deref().filter(|p| p.is_file())
    {
        let logins_text =
            fs::read_to_string(lp).map_err(|e| format!("cannot read {}: {e}", lp.display()))?;
        let (login_providers, login_warnings) = crate::oauth::parse_magpie_logins(&logins_text)?;
        warnings.extend(login_warnings);
        for lp_prov in login_providers {
            if parsed.iter().any(|existing| existing.name == lp_prov.name) {
                warnings.push(format!(
                    "OAuth login '{}' collided with a provider name in providers.json and was skipped",
                    lp_prov.name
                ));
                continue;
            }
            oauth_logins_parsed += 1;
            parsed.push(lp_prov);
        }
    }

    let mut imported = Vec::new();
    let mut overwritten = Vec::new();
    let mut skipped = Vec::new();
    let mut oauth_imported = Vec::new();
    let mut summaries = Vec::new();

    let saved_path = if args.dry_run {
        let reg = registry::load()?;
        for provider in parsed {
            let name = provider.name.clone();
            let is_oauth = provider.auth == AuthMode::Oauth;
            let existed = reg.providers.contains_key(&name);
            let action = if existed && !args.overwrite {
                skipped.push(name.clone());
                "skipped"
            } else if existed {
                overwritten.push(name.clone());
                if is_oauth {
                    oauth_imported.push(name.clone());
                }
                "overwritten"
            } else {
                imported.push(name.clone());
                if is_oauth {
                    oauth_imported.push(name.clone());
                }
                "imported"
            };
            let pub_json = provider.public_json();
            let mut entry = json!({
                "name": name,
                "action": action,
                "protocol": pub_json["protocol"],
                "auth": pub_json["auth"],
                "base_url": pub_json["base_url"],
                "api_key_count": pub_json["api_key_count"],
                "models": pub_json["models"],
                "quota_groups": pub_json["quota_groups"],
                "enabled": pub_json["enabled"],
            });
            if pub_json.get("oauth").is_some() {
                entry["oauth"] = pub_json["oauth"].clone();
            }
            summaries.push(entry);
        }
        registry::registry_path()
    } else {
        let (path, ()) = registry::update(|reg| {
            let mut dirty = false;
            for provider in parsed {
                let name = provider.name.clone();
                let is_oauth = provider.auth == AuthMode::Oauth;
                let existed = reg.providers.contains_key(&name);
                let action = if existed && !args.overwrite {
                    skipped.push(name.clone());
                    "skipped"
                } else if existed {
                    overwritten.push(name.clone());
                    if is_oauth {
                        oauth_imported.push(name.clone());
                    }
                    "overwritten"
                } else {
                    imported.push(name.clone());
                    if is_oauth {
                        oauth_imported.push(name.clone());
                    }
                    "imported"
                };
                let pub_json = provider.public_json();
                let mut entry = json!({
                    "name": name,
                    "action": action,
                    "protocol": pub_json["protocol"],
                    "auth": pub_json["auth"],
                    "base_url": pub_json["base_url"],
                    "api_key_count": pub_json["api_key_count"],
                    "models": pub_json["models"],
                    "quota_groups": pub_json["quota_groups"],
                    "enabled": pub_json["enabled"],
                });
                if pub_json.get("oauth").is_some() {
                    entry["oauth"] = pub_json["oauth"].clone();
                }
                summaries.push(entry);
                if action != "skipped" {
                    reg.providers.insert(provider.name.clone(), provider);
                    dirty = true;
                }
            }
            Ok((dirty, ()))
        })?;
        Some(path)
    };

    if args.json {
        let out = json!({
            "source": source_path.display().to_string(),
            "logins_source": logins_path.as_ref().map(|p| p.display().to_string()),
            "target": saved_path.as_ref().map(|p| p.display().to_string()),
            "dry_run": args.dry_run,
            "overwrite": args.overwrite,
            "no_logins": args.no_logins,
            "imported": imported,
            "overwritten": overwritten,
            "skipped": skipped,
            "warnings": warnings,
            "oauth_logins_detected": has_oauth_logins,
            "oauth_logins_found": oauth_logins_parsed,
            "oauth_logins_imported": oauth_imported,
            "providers": summaries,
        });
        println!(
            "{}",
            serde_json::to_string_pretty(&out).map_err(|e| e.to_string())?
        );
        return Ok(());
    }

    let mode = if args.dry_run { " (dry run)" } else { "" };
    println!("Magpie-Rust import-magpie{mode}: {}", source_path.display());
    if summaries.is_empty() {
        println!("  (no importable providers found)");
    } else {
        for item in &summaries {
            let action = item["action"].as_str().unwrap_or("imported");
            let name = item["name"].as_str().unwrap_or_default();
            let proto = item["protocol"].as_str().unwrap_or_default();
            let url = item["base_url"].as_str().unwrap_or_default();
            let auth = item["auth"].as_str().unwrap_or("api-key");
            let model_count = item["models"].as_array().map_or(0, Vec::len);
            if auth == "oauth" {
                let oauth_status = item["oauth"]["status"].as_str().unwrap_or("configured");
                let has_rt = item["oauth"]["has_refresh_token"]
                    .as_bool()
                    .unwrap_or(false);
                println!(
                    "  [{action:<11}] {name:<16} {proto:<16} {url}  (oauth: {oauth_status}, refresh: {}, {model_count} model(s))",
                    if has_rt { "yes" } else { "no" }
                );
            } else {
                let key_count = item["api_key_count"].as_u64().unwrap_or(0);
                let qg_count = item["quota_groups"].as_array().map_or(0, Vec::len);
                let key_label = if key_count == 1 {
                    "1 key".to_owned()
                } else {
                    format!("{key_count} keys")
                };
                let qg_label = if qg_count > 0 {
                    format!(", {qg_count} quota group(s)")
                } else {
                    String::new()
                };
                println!(
                    "  [{action:<11}] {name:<16} {proto:<16} {url}  ({key_label}, {model_count} model(s){qg_label})"
                );
            }
        }
    }
    for warn in &warnings {
        println!("  warning: {warn}");
    }
    if !skipped.is_empty() {
        println!("  Skipped existing provider(s) (pass --overwrite to replace them).");
    }
    if !args.dry_run
        && (!imported.is_empty() || !overwritten.is_empty())
        && let Some(path) = &saved_path
    {
        println!(
            "Saved {} provider(s) to {} (mode 0600, raw keys and OAuth tokens never echoed).",
            imported.len() + overwritten.len(),
            path.display()
        );
    }
    if has_oauth_logins && args.no_logins {
        println!(
            "Note: logins.json was detected and skipped due to --no-logins (import anytime with `magpie-rust auth import magpie`)."
        );
    } else if oauth_logins_parsed > 0 {
        println!(
            "Imported {oauth_logins_parsed} official OAuth subscription account(s) from logins.json (pure-Rust auto-refresh enabled; check `magpie-rust auth status`)."
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_trailing_v1_and_slashes() {
        assert_eq!(
            normalize_base_url("https://api.example.invalid/v1").unwrap(),
            "https://api.example.invalid"
        );
        assert_eq!(
            normalize_base_url("https://api.example.invalid/v1/").unwrap(),
            "https://api.example.invalid"
        );
        assert_eq!(
            normalize_base_url("https://api.example.invalid/sub/v1").unwrap(),
            "https://api.example.invalid/sub"
        );
        assert_eq!(
            normalize_base_url("https://api.example.invalid/").unwrap(),
            "https://api.example.invalid"
        );
    }

    #[test]
    fn parses_anthropic_responses_multi_keys_and_quota_groups_without_duplicates() {
        let sample = json!({
            "providers": [
                {
                    "id": "mock-responses",
                    "name": "mock-responses",
                    "key": "sk-key-one",
                    "keys": [
                        {"key": "sk-key-one"},
                        {"key": "sk-key-two"},
                        {"key": "sk-key-disabled", "disabled": true},
                        "sk-key-three"
                    ],
                    "responses": "https://responses.example.invalid/v1",
                    "baseAPI": "responses",
                    "models": ["gpt-mock-a", "gpt-mock-b", "gpt-mock-a"]
                },
                {
                    "id": "mock-claude",
                    "name": "mock-claude",
                    "key": "sk-ant-only",
                    "anthropic": "https://anthropic.example.invalid/",
                    "baseAPI": "anthropic",
                    "models": ["claude-mock-1"],
                    "quotaGroups": [
                        {
                            "name": "DailyBudget",
                            "url": "https://anthropic.example.invalid/key/info",
                            "used": "$info.spend",
                            "limit": "$info.max_budget"
                        }
                    ]
                }
            ]
        });

        let (providers, warnings) = parse_magpie_providers(&sample.to_string()).unwrap();
        assert!(warnings.is_empty(), "{warnings:?}");
        assert_eq!(providers.len(), 2);

        let resp = &providers[0];
        assert_eq!(resp.name, "mock-responses");
        assert_eq!(resp.protocol, Protocol::OpenaiResponses);
        assert_eq!(resp.base_url, "https://responses.example.invalid");
        assert_eq!(
            resp.resolve_api_keys(),
            vec!["sk-key-one", "sk-key-two", "sk-key-three"]
        );
        assert_eq!(resp.models, vec!["gpt-mock-a", "gpt-mock-b"]);
        let resp_pub = resp.public_json().to_string();
        assert!(!resp_pub.contains("sk-key-one"));
        assert!(!resp_pub.contains("sk-key-two"));
        assert!(!resp_pub.contains("sk-key-three"));

        let ant = &providers[1];
        assert_eq!(ant.name, "mock-claude");
        assert_eq!(ant.protocol, Protocol::Anthropic);
        assert_eq!(ant.base_url, "https://anthropic.example.invalid");
        assert_eq!(ant.resolve_api_keys(), vec!["sk-ant-only"]);
        assert_eq!(ant.quota_groups.len(), 1);
        assert_eq!(ant.quota_groups[0].name, "DailyBudget");
        assert_eq!(ant.quota_groups[0].used.as_deref(), Some("$info.spend"));
        assert_eq!(
            ant.quota_groups[0].limit.as_deref(),
            Some("$info.max_budget")
        );
    }
}
