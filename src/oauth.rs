//! Pure-Rust OAuth subscription credential storage, CLI import, JWT inspection,
//! and lock-serialized automatic token refresh (zero browser runtime dependencies).
//!
//! Security & privacy invariants:
//! - Credentials live only inside `magpie.json` (written atomically with mode `0600`).
//! - `access_token`, `refresh_token`, `id_token`, `account_id`, emails, and org
//!   domains are NEVER printed to stdout, stderr, logs, `/api/status`, or `--json`.
//! - Concurrent refreshes for the same provider serialize behind an async mutex
//!   with double-checked locking so only a single token refresh request is issued.

use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use clap::{Args, Subcommand, ValueEnum};
use reqwest::Url;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::{
    registry::{self, AuthMode, Protocol, Provider},
    upstream_url,
};

pub const CODEX_DEFAULT_BASE_URL: &str = "https://chatgpt.com/backend-api/codex";
pub const CODEX_DEFAULT_TOKEN_URL: &str = "https://auth.openai.com/oauth/token";
pub const CODEX_DEFAULT_CLIENT_ID: &str = "app_EMoamEEZ73f0CkXaXp7hrann";

pub const CLAUDE_DEFAULT_BASE_URL: &str = "https://api.anthropic.com";
pub const CLAUDE_DEFAULT_TOKEN_URL: &str = "https://console.anthropic.com/v1/oauth/token";
pub const CLAUDE_OAUTH_BETA_HEADER: &str = "oauth-2025-04-20";

pub const GEMINI_DEFAULT_BASE_URL: &str = "https://generativelanguage.googleapis.com/v1beta/openai";
pub const GEMINI_DEFAULT_TOKEN_URL: &str = "https://oauth2.googleapis.com/token";

/// Proactive refresh window before JWT expiry (seconds).
pub const REFRESH_LEEWAY_SECS: u64 = 120;

pub const REFRESH_TIMEOUT: Duration = Duration::from_secs(15);

/// Maximum bytes accepted from an OAuth token refresh endpoint (256 KiB).
/// Prevents unbounded memory allocation or >1 MiB body DoS on refresh.
pub const MAX_REFRESH_RESPONSE_BYTES: usize = 256 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ValueEnum)]
#[serde(rename_all = "kebab-case")]
pub enum OAuthProviderKind {
    Codex,
    Claude,
    Gemini,
}

impl OAuthProviderKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Codex => "codex",
            Self::Claude => "claude",
            Self::Gemini => "gemini",
        }
    }

    pub fn default_provider_name(self) -> &'static str {
        match self {
            Self::Codex => "codex-oauth",
            Self::Claude => "claude-oauth",
            Self::Gemini => "gemini-oauth",
        }
    }

    pub fn default_protocol(self) -> Protocol {
        match self {
            Self::Codex => Protocol::OpenaiResponses,
            Self::Claude => Protocol::Anthropic,
            Self::Gemini => Protocol::Openai,
        }
    }

    pub fn default_base_url(self) -> &'static str {
        match self {
            Self::Codex => CODEX_DEFAULT_BASE_URL,
            Self::Claude => CLAUDE_DEFAULT_BASE_URL,
            Self::Gemini => GEMINI_DEFAULT_BASE_URL,
        }
    }

    pub fn default_token_url(self) -> &'static str {
        match self {
            Self::Codex => CODEX_DEFAULT_TOKEN_URL,
            Self::Claude => CLAUDE_DEFAULT_TOKEN_URL,
            Self::Gemini => GEMINI_DEFAULT_TOKEN_URL,
        }
    }

    pub fn default_models(self) -> Vec<String> {
        match self {
            Self::Codex => vec![
                "gpt-5.4".to_owned(),
                "gpt-5.3-codex".to_owned(),
                "gpt-5.2-codex".to_owned(),
                "gpt-5.1-codex-max".to_owned(),
                "gpt-5.1-codex".to_owned(),
                "gpt-5.1-codex-mini".to_owned(),
                "gpt-5.2".to_owned(),
            ],
            Self::Claude => vec![
                "claude-opus-4-6".to_owned(),
                "claude-sonnet-4-6".to_owned(),
                "claude-haiku-4-5".to_owned(),
            ],
            Self::Gemini => vec!["gemini-2.5-pro".to_owned(), "gemini-2.5-flash".to_owned()],
        }
    }

    pub fn relogin_hint(self) -> &'static str {
        match self {
            Self::Codex => "Run `codex login` and then `magpie-rust auth import codex`.",
            Self::Claude => {
                "Run `claude` to sign in again and then `magpie-rust auth import claude`."
            }
            Self::Gemini => {
                "Run `gemini` to sign in again and then `magpie-rust auth import gemini`."
            }
        }
    }
}

/// Persisted OAuth subscription credentials on a `Provider` (stored inside 0600 `magpie.json`).
/// Never serialized into public views, logs, or status responses.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OAuthConfig {
    pub provider: OAuthProviderKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub access_token: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refresh_token: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id_token: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_secret: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub token_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_at_unix_s: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plan: Option<String>,
}

impl OAuthConfig {
    pub fn has_credentials(&self) -> bool {
        self.access_token
            .as_deref()
            .is_some_and(|s| !s.trim().is_empty())
            || self
                .refresh_token
                .as_deref()
                .is_some_and(|s| !s.trim().is_empty())
    }

    pub fn has_refresh_token(&self) -> bool {
        self.refresh_token
            .as_deref()
            .is_some_and(|s| !s.trim().is_empty())
    }

    pub fn effective_access_token(&self) -> Option<&str> {
        self.access_token
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
    }

    pub fn effective_account_id(&self) -> Option<String> {
        if let Some(id) = self
            .account_id
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            return Some(id.to_owned());
        }
        self.access_token
            .as_deref()
            .and_then(extract_jwt_chatgpt_account_id)
            .or_else(|| {
                self.id_token
                    .as_deref()
                    .and_then(extract_jwt_chatgpt_account_id)
            })
    }

    pub fn effective_token_url(&self) -> &str {
        self.token_url
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| self.provider.default_token_url())
    }

    pub fn effective_client_id(&self) -> Option<&str> {
        self.client_id
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .or(match self.provider {
                OAuthProviderKind::Codex => Some(CODEX_DEFAULT_CLIENT_ID),
                OAuthProviderKind::Claude | OAuthProviderKind::Gemini => None,
            })
    }

    pub fn effective_expires_at(&self) -> Option<u64> {
        self.expires_at_unix_s
            .or_else(|| self.access_token.as_deref().and_then(extract_jwt_exp))
    }

    pub fn is_expired(&self, now_s: u64) -> bool {
        self.effective_expires_at().is_some_and(|exp| now_s >= exp)
    }

    pub fn needs_refresh(&self, now_s: u64) -> bool {
        if !self.has_refresh_token() {
            return false;
        }
        if self.effective_access_token().is_none() {
            return true;
        }
        self.effective_expires_at()
            .is_some_and(|exp| now_s.saturating_add(REFRESH_LEEWAY_SECS) >= exp)
    }

    pub fn status_label(&self, now_s: u64) -> &'static str {
        if !self.has_credentials() {
            "missing"
        } else if self.effective_access_token().is_none() {
            "refresh_required"
        } else if self.is_expired(now_s) {
            "expired"
        } else if self.needs_refresh(now_s) {
            "expiring_soon"
        } else {
            "valid"
        }
    }

    /// Strictly redacted public JSON metadata (ZERO tokens, ZERO account_id, ZERO emails).
    pub fn public_json(&self) -> Value {
        let now_s = now_unix_s();
        let exp = self.effective_expires_at();
        json!({
            "provider": self.provider.as_str(),
            "configured": self.has_credentials(),
            "status": self.status_label(now_s),
            "has_access_token": self.effective_access_token().is_some(),
            "has_refresh_token": self.has_refresh_token(),
            "account_id_configured": self.effective_account_id().is_some(),
            "expires_at_unix_s": exp,
            "expired": self.is_expired(now_s),
            "plan": self.plan,
        })
    }
}

pub fn now_unix_s() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

/// Pure-Rust Base64URL decoder (RFC 4648 §5, with or without `=` padding).
pub fn base64url_decode(input: &str) -> Option<Vec<u8>> {
    let bytes = input.trim().as_bytes();
    let mut vals = Vec::with_capacity(bytes.len());
    for &b in bytes {
        let v = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'-' | b'+' => 62,
            b'_' | b'/' => 63,
            b'=' => break,
            b' ' | b'\n' | b'\r' | b'\t' => continue,
            _ => return None,
        };
        vals.push(v);
    }
    let mut out = Vec::with_capacity((vals.len() * 3) / 4);
    let mut i = 0;
    while i + 4 <= vals.len() {
        let n = ((vals[i] as u32) << 18)
            | ((vals[i + 1] as u32) << 12)
            | ((vals[i + 2] as u32) << 6)
            | (vals[i + 3] as u32);
        out.push(((n >> 16) & 0xff) as u8);
        out.push(((n >> 8) & 0xff) as u8);
        out.push((n & 0xff) as u8);
        i += 4;
    }
    let rem = vals.len() - i;
    if rem == 1 {
        return None;
    } else if rem == 2 {
        let n = ((vals[i] as u32) << 18) | ((vals[i + 1] as u32) << 12);
        out.push(((n >> 16) & 0xff) as u8);
    } else if rem == 3 {
        let n =
            ((vals[i] as u32) << 18) | ((vals[i + 1] as u32) << 12) | ((vals[i + 2] as u32) << 6);
        out.push(((n >> 16) & 0xff) as u8);
        out.push(((n >> 8) & 0xff) as u8);
    }
    Some(out)
}

/// Decodes the payload JSON of a JWT without verifying signature (metadata extraction only).
pub fn decode_jwt_payload(jwt: &str) -> Option<Value> {
    let mut parts = jwt.trim().split('.');
    let _header = parts.next()?;
    let payload = parts.next()?;
    let _sig = parts.next()?;
    let decoded = base64url_decode(payload)?;
    serde_json::from_slice(&decoded).ok()
}

pub fn extract_jwt_exp(jwt: &str) -> Option<u64> {
    decode_jwt_payload(jwt)?.get("exp").and_then(Value::as_u64)
}

pub fn extract_jwt_chatgpt_account_id(jwt: &str) -> Option<String> {
    let payload = decode_jwt_payload(jwt)?;
    payload
        .get("https://api.openai.com/auth")
        .and_then(|v| v.get("chatgpt_account_id"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

fn sanitize_plan_label(raw: Option<&str>) -> Option<String> {
    let s = raw?.trim().to_ascii_lowercase();
    if s.is_empty()
        || s.len() > 24
        || s.contains('@')
        || s.contains('.')
        || !s
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b' '))
    {
        return None;
    }
    Some(s)
}

pub fn extract_jwt_plan(jwt: &str) -> Option<String> {
    let payload = decode_jwt_payload(jwt)?;
    let raw = payload
        .get("https://api.openai.com/auth")
        .and_then(|v| v.get("chatgpt_plan_type"))
        .and_then(Value::as_str);
    sanitize_plan_label(raw)
}

fn normalize_epoch_secs(raw: u64) -> u64 {
    // Millisecond timestamps (e.g. Claude `expiresAt`, Gemini `expiry_date`) > 10^11.
    if raw > 100_000_000_000 {
        raw / 1000
    } else {
        raw
    }
}

fn non_empty_str<'a>(obj: &'a serde_json::Map<String, Value>, keys: &[&str]) -> Option<&'a str> {
    keys.iter().find_map(|k| {
        obj.get(*k)
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
    })
}

fn normalize_codex_base_url(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim().trim_end_matches('/');
    let stripped = trimmed.strip_suffix("/responses").unwrap_or(trimmed);
    let url = upstream_url(stripped)?;
    Ok(url.as_str().trim_end_matches('/').to_owned())
}

fn validate_token_url(raw: &str) -> Result<String, String> {
    let url = Url::parse(raw.trim()).map_err(|e| format!("invalid OAuth token URL: {e}"))?;
    let is_https = url.scheme() == "https";
    let is_local_http = url.scheme() == "http"
        && url.host_str().is_some_and(|h| {
            let clean = h.trim_start_matches('[').trim_end_matches(']');
            clean.eq_ignore_ascii_case("localhost")
                || clean
                    .parse::<std::net::IpAddr>()
                    .is_ok_and(|ip| ip.is_loopback())
        });
    if !is_https && !is_local_http {
        return Err("OAuth token URL must use https:// (or loopback http:// in tests)".into());
    }
    Ok(url.as_str().to_owned())
}

/// Parses OpenAI Codex CLI `~/.codex/auth.json` into an `OAuthConfig`.
pub fn parse_codex_auth_value(root: &Value) -> Result<OAuthConfig, String> {
    let obj = root
        .as_object()
        .ok_or_else(|| "invalid Codex auth.json: expected JSON object".to_owned())?;
    let tokens = obj.get("tokens").and_then(Value::as_object).unwrap_or(obj);

    let access_token = non_empty_str(tokens, &["access_token", "accessToken"]).map(str::to_owned);
    let refresh_token =
        non_empty_str(tokens, &["refresh_token", "refreshToken"]).map(str::to_owned);
    let id_token = non_empty_str(tokens, &["id_token", "idToken"]).map(str::to_owned);
    if access_token.is_none() && refresh_token.is_none() {
        return Err(
            "Codex auth.json contains neither access_token nor refresh_token (run `codex login` first)"
                .into(),
        );
    }

    let account_id = non_empty_str(tokens, &["account_id", "accountId"])
        .map(str::to_owned)
        .or_else(|| {
            access_token
                .as_deref()
                .and_then(extract_jwt_chatgpt_account_id)
        })
        .or_else(|| id_token.as_deref().and_then(extract_jwt_chatgpt_account_id));

    let prov = tokens
        .get("oauth_provenance")
        .and_then(Value::as_object)
        .or_else(|| obj.get("oauth_provenance").and_then(Value::as_object));
    let client_id = prov
        .and_then(|p| non_empty_str(p, &["client_id", "clientId"]))
        .or_else(|| non_empty_str(tokens, &["client_id", "clientId"]))
        .map(str::to_owned)
        .or_else(|| Some(CODEX_DEFAULT_CLIENT_ID.to_owned()));

    let token_url = prov
        .and_then(|p| non_empty_str(p, &["issuer"]))
        .and_then(|issuer| {
            let candidate = format!("{}/oauth/token", issuer.trim_end_matches('/'));
            validate_token_url(&candidate).ok()
        })
        .unwrap_or_else(|| CODEX_DEFAULT_TOKEN_URL.to_owned());

    let expires_at_unix_s = tokens
        .get("expires_at")
        .or_else(|| tokens.get("expiresAt"))
        .and_then(Value::as_u64)
        .map(normalize_epoch_secs)
        .or_else(|| access_token.as_deref().and_then(extract_jwt_exp));

    let plan = access_token
        .as_deref()
        .and_then(extract_jwt_plan)
        .or_else(|| id_token.as_deref().and_then(extract_jwt_plan));

    Ok(OAuthConfig {
        provider: OAuthProviderKind::Codex,
        access_token,
        refresh_token,
        id_token,
        account_id,
        client_id,
        client_secret: None,
        token_url: Some(token_url),
        expires_at_unix_s,
        plan,
    })
}

/// Parses Claude Code `~/.claude/.credentials.json` into an `OAuthConfig`.
pub fn parse_claude_credentials_value(root: &Value) -> Result<OAuthConfig, String> {
    let obj = root
        .as_object()
        .ok_or_else(|| "invalid Claude credentials JSON: expected JSON object".to_owned())?;
    let creds = obj
        .get("claudeAiOauth")
        .or_else(|| obj.get("claude_ai_oauth"))
        .or_else(|| obj.get("oauth"))
        .and_then(Value::as_object)
        .unwrap_or(obj);

    let access_token = non_empty_str(creds, &["accessToken", "access_token"]).map(str::to_owned);
    let refresh_token = non_empty_str(creds, &["refreshToken", "refresh_token"]).map(str::to_owned);
    if access_token.is_none() && refresh_token.is_none() {
        return Err("Claude credentials file contains neither accessToken nor refreshToken".into());
    }

    let expires_at_unix_s = creds
        .get("expiresAt")
        .or_else(|| creds.get("expires_at"))
        .and_then(Value::as_u64)
        .map(normalize_epoch_secs)
        .or_else(|| access_token.as_deref().and_then(extract_jwt_exp));

    let client_id = non_empty_str(creds, &["clientId", "client_id"]).map(str::to_owned);
    let plan = sanitize_plan_label(non_empty_str(
        creds,
        &["subscriptionType", "subscription_type", "plan"],
    ));

    Ok(OAuthConfig {
        provider: OAuthProviderKind::Claude,
        access_token,
        refresh_token,
        id_token: None,
        account_id: None,
        client_id,
        client_secret: None,
        token_url: Some(CLAUDE_DEFAULT_TOKEN_URL.to_owned()),
        expires_at_unix_s,
        plan,
    })
}

/// Parses Gemini CLI `~/.gemini/oauth_creds.json` into an `OAuthConfig`.
pub fn parse_gemini_oauth_value(root: &Value) -> Result<OAuthConfig, String> {
    let obj = root
        .as_object()
        .ok_or_else(|| "invalid Gemini oauth_creds.json: expected JSON object".to_owned())?;
    let creds = obj
        .get("credentials")
        .or_else(|| obj.get("tokens"))
        .and_then(Value::as_object)
        .unwrap_or(obj);

    let access_token = non_empty_str(creds, &["access_token", "accessToken"]).map(str::to_owned);
    let refresh_token = non_empty_str(creds, &["refresh_token", "refreshToken"]).map(str::to_owned);
    let id_token = non_empty_str(creds, &["id_token", "idToken"]).map(str::to_owned);
    if access_token.is_none() && refresh_token.is_none() {
        return Err(
            "Gemini oauth_creds.json contains neither access_token nor refresh_token".into(),
        );
    }

    let expires_at_unix_s = creds
        .get("expiry_date")
        .or_else(|| creds.get("expiryDate"))
        .or_else(|| creds.get("expires_at"))
        .or_else(|| creds.get("expiresAt"))
        .and_then(Value::as_u64)
        .map(normalize_epoch_secs)
        .or_else(|| access_token.as_deref().and_then(extract_jwt_exp));

    let client_id = non_empty_str(creds, &["client_id", "clientId"]).map(str::to_owned);
    let client_secret = non_empty_str(creds, &["client_secret", "clientSecret"]).map(str::to_owned);

    Ok(OAuthConfig {
        provider: OAuthProviderKind::Gemini,
        access_token,
        refresh_token,
        id_token,
        account_id: None,
        client_id,
        client_secret,
        token_url: Some(GEMINI_DEFAULT_TOKEN_URL.to_owned()),
        expires_at_unix_s,
        plan: None,
    })
}

/// Builds a `Provider` from an `OAuthConfig` with safe defaults.
pub fn provider_from_oauth(
    name: String,
    mut oauth: OAuthConfig,
    base_url_override: Option<&str>,
    token_url_override: Option<&str>,
) -> Result<Provider, String> {
    registry::validate_name("provider", &name)?;
    if let Some(tok_url) = token_url_override {
        oauth.token_url = Some(validate_token_url(tok_url)?);
    }
    let kind = oauth.provider;
    let base_url = match base_url_override {
        Some(raw) if kind == OAuthProviderKind::Codex => normalize_codex_base_url(raw)?,
        Some(raw) => upstream_url(raw)?.as_str().trim_end_matches('/').to_owned(),
        None => kind.default_base_url().to_owned(),
    };
    Ok(Provider {
        name,
        protocol: kind.default_protocol(),
        base_url,
        auth: AuthMode::Oauth,
        api_key: None,
        api_keys: Vec::new(),
        api_key_env: None,
        oauth: Some(oauth),
        models: kind.default_models(),
        priority: 50,
        weight: 1,
        enabled: true,
        quota_limit: None,
        quota_reset: None,
        quota_groups: Vec::new(),
    })
}

/// Parses original Magpie `~/.config/magpie/logins.json` into OAuth `Provider`s.
///
/// Privacy invariant: provider names are ALWAYS synthesized as `<kind>-oauth` /
/// `<kind>-oauth-<N>` and NEVER derived from `id` or `user` (which often hold
/// email addresses or company domains).
pub fn parse_magpie_logins(text: &str) -> Result<(Vec<Provider>, Vec<String>), String> {
    let root: Value =
        serde_json::from_str(text).map_err(|e| format!("invalid logins.json: {e}"))?;
    let list = match &root {
        Value::Array(arr) => arr.as_slice(),
        Value::Object(map) => map
            .get("logins")
            .and_then(Value::as_array)
            .map(Vec::as_slice)
            .ok_or_else(|| {
                "logins.json must be an array or an object with a 'logins' array".to_owned()
            })?,
        _ => {
            return Err("logins.json must be an array or an object with a 'logins' array".into());
        }
    };

    let mut providers = Vec::new();
    let mut warnings = Vec::new();
    let mut kind_counts: HashMap<OAuthProviderKind, usize> = HashMap::new();

    for (idx, item) in list.iter().enumerate() {
        let Some(obj) = item.as_object() else {
            warnings.push(format!("login entry #{}: skipped non-object", idx + 1));
            continue;
        };
        let auth_val = obj.get("auth").unwrap_or(item);
        let agent_hint =
            non_empty_str(obj, &["agent", "provider", "type"]).map(str::to_ascii_lowercase);
        let kind = match agent_hint.as_deref() {
            Some("codex" | "openai" | "chatgpt") => OAuthProviderKind::Codex,
            Some("claude" | "anthropic" | "claude-code") => OAuthProviderKind::Claude,
            Some("gemini" | "google" | "gemini-cli") => OAuthProviderKind::Gemini,
            Some(other) => {
                warnings.push(format!(
                    "login entry #{}: unsupported agent '{other}' skipped",
                    idx + 1
                ));
                continue;
            }
            None => {
                if auth_val.get("claudeAiOauth").is_some()
                    || auth_val.get("claude_ai_oauth").is_some()
                {
                    OAuthProviderKind::Claude
                } else if auth_val.get("expiry_date").is_some() {
                    OAuthProviderKind::Gemini
                } else {
                    OAuthProviderKind::Codex
                }
            }
        };

        let mut oauth = match kind {
            OAuthProviderKind::Codex => match parse_codex_auth_value(auth_val) {
                Ok(cfg) => cfg,
                Err(err) => {
                    warnings.push(format!("login entry #{} skipped: {err}", idx + 1));
                    continue;
                }
            },
            OAuthProviderKind::Claude => match parse_claude_credentials_value(auth_val) {
                Ok(cfg) => cfg,
                Err(err) => {
                    warnings.push(format!("login entry #{} skipped: {err}", idx + 1));
                    continue;
                }
            },
            OAuthProviderKind::Gemini => match parse_gemini_oauth_value(auth_val) {
                Ok(cfg) => cfg,
                Err(err) => {
                    warnings.push(format!("login entry #{} skipped: {err}", idx + 1));
                    continue;
                }
            },
        };

        if oauth.plan.is_none() {
            oauth.plan = sanitize_plan_label(non_empty_str(obj, &["plan"]));
        }

        let count = kind_counts.entry(kind).or_insert(0);
        *count += 1;
        let name = if *count == 1 {
            kind.default_provider_name().to_owned()
        } else {
            format!("{}-{}", kind.default_provider_name(), *count)
        };
        let provider = provider_from_oauth(name, oauth, None, None)?;
        providers.push(provider);
    }

    Ok((providers, warnings))
}

fn resolve_home_dir(home: Option<&Path>) -> Option<PathBuf> {
    if let Some(h) = home {
        return Some(h.to_path_buf());
    }
    std::env::var_os("HOME")
        .filter(|s| !s.is_empty())
        .or_else(|| std::env::var_os("USERPROFILE").filter(|s| !s.is_empty()))
        .map(PathBuf::from)
}

pub fn default_credential_path(source: AuthImportSource, home: Option<&Path>) -> Option<PathBuf> {
    let base = resolve_home_dir(home)?;
    match source {
        AuthImportSource::Codex => Some(base.join(".codex").join("auth.json")),
        AuthImportSource::Claude => Some(base.join(".claude").join(".credentials.json")),
        AuthImportSource::Gemini => Some(base.join(".gemini").join("oauth_creds.json")),
        AuthImportSource::Magpie => {
            if home.is_some() {
                return Some(base.join(".config").join("magpie").join("logins.json"));
            }
            std::env::var_os("XDG_CONFIG_HOME")
                .filter(|s| !s.is_empty())
                .map(PathBuf::from)
                .or_else(|| Some(base.join(".config")))
                .map(|cfg| cfg.join("magpie").join("logins.json"))
        }
    }
}

/// Adapts a `/v1/responses` JSON payload for ChatGPT's `/backend-api/codex/responses` endpoint.
///
/// ChatGPT's Codex backend requires:
/// - `store: false`
/// - `stream: true`
/// - non-empty `instructions` string
/// - `input` as an array of items (string inputs are normalized to a user message item)
/// - no `max_output_tokens`, `max_tokens`, `temperature`, or `top_p` fields
///
/// Returns `(adapted_bytes, client_wanted_stream)`.
pub fn adapt_codex_responses_body(body: &[u8]) -> Option<(Vec<u8>, bool)> {
    let mut doc: Value = serde_json::from_slice(body).ok()?;
    let obj = doc.as_object_mut()?;
    let client_streaming = obj.get("stream").and_then(Value::as_bool).unwrap_or(false);

    obj.insert("store".to_owned(), Value::Bool(false));
    obj.insert("stream".to_owned(), Value::Bool(true));

    for unsupported in [
        "max_output_tokens",
        "max_tokens",
        "temperature",
        "top_p",
        "previous_response_id",
        "conversation",
    ] {
        obj.remove(unsupported);
    }

    // Normalize string `input` to standard Responses message item array.
    let mut extracted_system = Vec::new();
    if let Some(input_val) = obj.get_mut("input") {
        match input_val {
            Value::String(text) => {
                let content = std::mem::take(text);
                *input_val = json!([{
                    "type": "message",
                    "role": "user",
                    "content": [{"type": "input_text", "text": content}]
                }]);
            }
            Value::Array(items) => {
                // Move top-level system messages into `instructions` if needed, and normalize string content.
                let mut filtered = Vec::with_capacity(items.len());
                for mut item in std::mem::take(items) {
                    if let Some(map) = item.as_object_mut() {
                        let role = map.get("role").and_then(Value::as_str).unwrap_or_default();
                        if role == "system" {
                            if let Some(s) = map.get("content").and_then(Value::as_str) {
                                if !s.trim().is_empty() {
                                    extracted_system.push(s.to_owned());
                                }
                                continue;
                            }
                            if let Some(arr) = map.get("content").and_then(Value::as_array) {
                                let joined: Vec<&str> = arr
                                    .iter()
                                    .filter_map(|part| part.get("text").and_then(Value::as_str))
                                    .collect();
                                if !joined.is_empty() {
                                    extracted_system.push(joined.join("\n"));
                                }
                                continue;
                            }
                        }
                        if let Some(content_str) = map
                            .get("content")
                            .and_then(Value::as_str)
                            .map(str::to_owned)
                        {
                            let content_type = if role == "assistant" {
                                "output_text"
                            } else {
                                "input_text"
                            };
                            map.insert(
                                "content".to_owned(),
                                json!([{"type": content_type, "text": content_str}]),
                            );
                        }
                    }
                    filtered.push(item);
                }
                *items = filtered;
            }
            _ => {}
        }
    }

    let existing_instructions = obj
        .get("instructions")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    let final_instructions = match (existing_instructions, extracted_system.is_empty()) {
        (Some(inst), true) => inst,
        (Some(inst), false) => format!("{inst}\n\n{}", extracted_system.join("\n\n")),
        (None, false) => extracted_system.join("\n\n"),
        (None, true) => "You are a helpful assistant.".to_owned(),
    };
    obj.insert("instructions".to_owned(), Value::String(final_instructions));

    serde_json::to_vec(&doc).ok().map(|b| (b, client_streaming))
}

/// Collects a Responses API SSE stream (required by ChatGPT Codex backend) into a
/// single non-streaming JSON response object when the downstream caller sent `stream: false`.
pub async fn collect_responses_sse_to_json(mut resp: reqwest::Response) -> Option<Vec<u8>> {
    let mut raw = Vec::new();
    while let Some(chunk) = resp.chunk().await.ok()? {
        if raw.len().saturating_add(chunk.len()) > 16 * 1024 * 1024 {
            return None;
        }
        raw.extend_from_slice(&chunk);
    }
    extract_completed_response_from_sse(&raw)
}

/// Extracts the final Responses JSON object from a raw Responses SSE byte buffer.
///
/// Requires an explicit terminal Responses SSE event (`response.completed`,
/// `response.incomplete`, or `response.failed`); truncated streams without a
/// terminal event return `None` instead of fabricating `"completed"`.
pub fn extract_completed_response_from_sse(raw: &[u8]) -> Option<Vec<u8>> {
    let text = std::str::from_utf8(raw).ok()?;
    let normalized = text.replace("\r\n", "\n");
    let mut completed: Option<Value> = None;

    for block in normalized.split("\n\n") {
        let mut data_lines = Vec::new();
        for line in block.lines() {
            if let Some(rest) = line.strip_prefix("data:") {
                data_lines.push(rest.strip_prefix(' ').unwrap_or(rest));
            }
        }
        if data_lines.is_empty() {
            continue;
        }
        let payload = data_lines.join("\n");
        let trimmed = payload.trim();
        if trimmed.is_empty() || trimmed == "[DONE]" {
            continue;
        }
        let Ok(ev) = serde_json::from_str::<Value>(trimmed) else {
            continue;
        };
        if matches!(
            ev["type"].as_str(),
            Some("response.completed" | "response.incomplete" | "response.failed")
        ) && ev["response"].is_object()
        {
            completed = Some(ev["response"].clone());
        }
    }

    completed.and_then(|final_resp| serde_json::to_vec(&final_resp).ok())
}

// ---------- Concurrent-safe Pure-Rust OAuth Token Refresh Manager ----------

/// Manages in-memory fresh tokens and per-provider serialized refresh locks.
pub struct OAuthManager {
    locks: Mutex<HashMap<String, Arc<tokio::sync::Mutex<()>>>>,
    cache: Mutex<HashMap<String, OAuthConfig>>,
    registry_path: Option<PathBuf>,
}

impl OAuthManager {
    pub fn new(registry_path: Option<PathBuf>) -> Self {
        Self {
            locks: Mutex::new(HashMap::new()),
            cache: Mutex::new(HashMap::new()),
            registry_path,
        }
    }

    fn provider_lock(&self, name: &str) -> Arc<tokio::sync::Mutex<()>> {
        let mut guard = self.locks.lock().expect("oauth locks poisoned");
        Arc::clone(
            guard
                .entry(name.to_owned())
                .or_insert_with(|| Arc::new(tokio::sync::Mutex::new(()))),
        )
    }

    /// Returns the freshest known OAuth config for `provider_name`, preferring
    /// an in-memory refreshed copy if it is newer than `from_registry`.
    pub fn current_config(&self, provider_name: &str, from_registry: &OAuthConfig) -> OAuthConfig {
        let guard = self.cache.lock().expect("oauth cache poisoned");
        if let Some(cached) = guard.get(provider_name) {
            let cached_exp = cached.effective_expires_at().unwrap_or(0);
            let reg_exp = from_registry.effective_expires_at().unwrap_or(0);
            if cached_exp >= reg_exp && cached.effective_access_token().is_some() {
                return cached.clone();
            }
        }
        from_registry.clone()
    }

    /// Ensures a valid access token before forwarding, refreshing proactively if
    /// near expiry or missing an access token. Serializes concurrent refreshes per provider.
    pub async fn ensure_fresh_with_timeout(
        &self,
        client: &reqwest::Client,
        provider_name: &str,
        from_registry: &OAuthConfig,
        timeout: Duration,
    ) -> Result<OAuthConfig, String> {
        let current = self.current_config(provider_name, from_registry);
        if !current.needs_refresh(now_unix_s()) {
            return Ok(current);
        }
        let stale_token = current.access_token.clone();
        self.refresh_provider_inner(
            client,
            provider_name,
            &current,
            stale_token.as_deref(),
            false,
            timeout,
        )
        .await
    }

    /// Refreshes the OAuth token for `provider_name` under a per-provider async mutex.
    ///
    /// If another concurrent task already refreshed away from `failed_access_token`
    /// (or populated a valid fresh token when `failed_access_token` was `None` and
    /// `force` is `false`), returns the already-refreshed credentials without making
    /// a duplicate token request.
    pub async fn refresh_provider_with_timeout(
        &self,
        client: &reqwest::Client,
        provider_name: &str,
        fallback_cfg: &OAuthConfig,
        failed_access_token: Option<&str>,
        force: bool,
        timeout: Duration,
    ) -> Result<OAuthConfig, String> {
        self.refresh_provider_inner(
            client,
            provider_name,
            fallback_cfg,
            failed_access_token,
            force,
            timeout,
        )
        .await
    }

    async fn refresh_provider_inner(
        &self,
        client: &reqwest::Client,
        provider_name: &str,
        fallback_cfg: &OAuthConfig,
        failed_access_token: Option<&str>,
        force: bool,
        timeout: Duration,
    ) -> Result<OAuthConfig, String> {
        let lock = self.provider_lock(provider_name);
        let _guard = lock.lock().await;

        // Double-checked locking: check if another in-flight task already refreshed.
        let latest = self.latest_under_lock(provider_name, fallback_cfg);
        let now_s = now_unix_s();
        if !force {
            let token_usable =
                latest.effective_access_token().is_some() && !latest.needs_refresh(now_s);
            let replaced_failed = match failed_access_token {
                Some(failed) => latest.effective_access_token() != Some(failed),
                None => true,
            };
            if token_usable && replaced_failed {
                return Ok(latest);
            }
        }

        let refreshed = execute_token_refresh_with_timeout(client, &latest, timeout).await?;

        // Update in-memory cache first so even read-only disks stay working.
        self.cache
            .lock()
            .expect("oauth cache poisoned")
            .insert(provider_name.to_owned(), refreshed.clone());

        // Atomically persist updated credentials to 0600 magpie.json.
        if let Some(path) = self.registry_path.as_deref()
            && let Err(err) = persist_refreshed_oauth(path, provider_name, &refreshed)
        {
            crate::paths::write_stderr_line(json!({
                "event": "oauth_persist_warning",
                "provider": provider_name,
                "message": err,
            }));
        }

        Ok(refreshed)
    }

    fn latest_under_lock(&self, provider_name: &str, fallback_cfg: &OAuthConfig) -> OAuthConfig {
        if let Some(cached) = self
            .cache
            .lock()
            .expect("oauth cache poisoned")
            .get(provider_name)
            .cloned()
        {
            let cached_exp = cached.effective_expires_at().unwrap_or(0);
            let fb_exp = fallback_cfg.effective_expires_at().unwrap_or(0);
            if cached_exp >= fb_exp && cached.effective_access_token().is_some() {
                return cached;
            }
        }
        if let Some(path) = self.registry_path.as_deref()
            && let Ok(text) = fs::read_to_string(path)
            && let Ok(reg) = serde_json::from_str::<registry::Registry>(&text)
            && let Some(prov) = reg.providers.get(provider_name)
            && let Some(oauth) = &prov.oauth
        {
            return oauth.clone();
        }
        fallback_cfg.clone()
    }
}

/// Performs a pure-Rust OAuth 2.0 `refresh_token` exchange against `cfg.effective_token_url()`.
/// Enforces strict timeout and response body size cap; never includes token values in errors.
pub async fn execute_token_refresh_with_timeout(
    client: &reqwest::Client,
    cfg: &OAuthConfig,
    timeout: Duration,
) -> Result<OAuthConfig, String> {
    let refresh_token = cfg
        .refresh_token
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| {
            format!(
                "no refresh_token stored for {} OAuth provider. {}",
                cfg.provider.as_str(),
                cfg.provider.relogin_hint()
            )
        })?;
    let token_url = validate_token_url(cfg.effective_token_url())?;

    let req = match cfg.provider {
        OAuthProviderKind::Codex => {
            let mut body = serde_json::Map::new();
            body.insert("grant_type".to_owned(), json!("refresh_token"));
            body.insert("refresh_token".to_owned(), json!(refresh_token));
            body.insert("scope".to_owned(), json!("openid profile email"));
            if let Some(cid) = cfg.effective_client_id() {
                body.insert("client_id".to_owned(), json!(cid));
            }
            client
                .post(&token_url)
                .timeout(timeout)
                .header(reqwest::header::CONTENT_TYPE, "application/json")
                .header(reqwest::header::ACCEPT, "application/json")
                .body(Value::Object(body).to_string())
        }
        OAuthProviderKind::Claude => {
            let mut body = serde_json::Map::new();
            body.insert("grant_type".to_owned(), json!("refresh_token"));
            body.insert("refresh_token".to_owned(), json!(refresh_token));
            if let Some(cid) = cfg.effective_client_id() {
                body.insert("client_id".to_owned(), json!(cid));
            }
            client
                .post(&token_url)
                .timeout(timeout)
                .header(reqwest::header::CONTENT_TYPE, "application/json")
                .header(reqwest::header::ACCEPT, "application/json")
                .body(Value::Object(body).to_string())
        }
        OAuthProviderKind::Gemini => {
            let mut form: Vec<(&str, &str)> = vec![
                ("grant_type", "refresh_token"),
                ("refresh_token", refresh_token),
            ];
            if let Some(cid) = cfg.effective_client_id() {
                form.push(("client_id", cid));
            }
            if let Some(secret) = cfg
                .client_secret
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                form.push(("client_secret", secret));
            }
            let encoded = encode_form_urlencoded(&form);
            client
                .post(&token_url)
                .timeout(timeout)
                .header(
                    reqwest::header::CONTENT_TYPE,
                    "application/x-www-form-urlencoded",
                )
                .header(reqwest::header::ACCEPT, "application/json")
                .body(encoded)
        }
    };

    let deadline = tokio::time::Instant::now() + timeout;
    let mut resp = req.send().await.map_err(|_| {
        format!(
            "OAuth token refresh request failed (network/timeout). {}",
            cfg.provider.relogin_hint()
        )
    })?;
    let status = resp.status();
    if let Some(len) = resp.content_length()
        && len as usize > MAX_REFRESH_RESPONSE_BYTES
    {
        return Err(format!(
            "OAuth token refresh response exceeded maximum allowed size ({MAX_REFRESH_RESPONSE_BYTES} bytes). {}",
            cfg.provider.relogin_hint()
        ));
    }
    let mut bytes = Vec::new();
    loop {
        let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
        if remaining.is_zero() {
            return Err(format!(
                "OAuth token refresh request failed (network/timeout). {}",
                cfg.provider.relogin_hint()
            ));
        }
        match tokio::time::timeout(remaining, resp.chunk()).await {
            Ok(Ok(Some(chunk))) => {
                if bytes.len().saturating_add(chunk.len()) > MAX_REFRESH_RESPONSE_BYTES {
                    return Err(format!(
                        "OAuth token refresh response exceeded maximum allowed size ({MAX_REFRESH_RESPONSE_BYTES} bytes). {}",
                        cfg.provider.relogin_hint()
                    ));
                }
                bytes.extend_from_slice(&chunk);
            }
            Ok(Ok(None)) => break,
            Ok(Err(_)) => {
                return Err(format!(
                    "OAuth token refresh response could not be read. {}",
                    cfg.provider.relogin_hint()
                ));
            }
            Err(_) => {
                return Err(format!(
                    "OAuth token refresh request failed (network/timeout). {}",
                    cfg.provider.relogin_hint()
                ));
            }
        }
    }

    if !status.is_success() {
        let code = serde_json::from_slice::<Value>(&bytes)
            .ok()
            .and_then(|v| {
                v.get("error")
                    .and_then(Value::as_str)
                    .or_else(|| {
                        v.get("error")
                            .and_then(|e| e.get("code"))
                            .and_then(Value::as_str)
                    })
                    .map(str::to_owned)
            })
            .filter(|c| {
                c.len() <= 64
                    && c.bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
            });
        let detail = match code {
            Some(c) => format!("HTTP {} ({c})", status.as_u16()),
            None => format!("HTTP {}", status.as_u16()),
        };
        return Err(format!(
            "OAuth token refresh rejected ({detail}). {}",
            cfg.provider.relogin_hint()
        ));
    }

    let doc: Value = serde_json::from_slice(&bytes).map_err(|_| {
        format!(
            "OAuth token refresh returned invalid JSON. {}",
            cfg.provider.relogin_hint()
        )
    })?;
    let obj = doc
        .as_object()
        .ok_or_else(|| "OAuth token refresh returned non-object JSON".to_owned())?;

    let new_access = non_empty_str(obj, &["access_token", "accessToken"])
        .map(str::to_owned)
        .ok_or_else(|| {
            format!(
                "OAuth token refresh response missing access_token. {}",
                cfg.provider.relogin_hint()
            )
        })?;
    let new_refresh = non_empty_str(obj, &["refresh_token", "refreshToken"])
        .map(str::to_owned)
        .or_else(|| cfg.refresh_token.clone());
    let new_id_token = non_empty_str(obj, &["id_token", "idToken"])
        .map(str::to_owned)
        .or_else(|| cfg.id_token.clone());

    let now_s = now_unix_s();
    let new_expires_at = extract_jwt_exp(&new_access)
        .or_else(|| {
            obj.get("expires_in")
                .and_then(Value::as_u64)
                .map(|secs| now_s.saturating_add(secs))
        })
        .or(cfg.expires_at_unix_s);

    let new_account_id = extract_jwt_chatgpt_account_id(&new_access)
        .or_else(|| {
            new_id_token
                .as_deref()
                .and_then(extract_jwt_chatgpt_account_id)
        })
        .or_else(|| cfg.account_id.clone());

    let new_plan = extract_jwt_plan(&new_access)
        .or_else(|| new_id_token.as_deref().and_then(extract_jwt_plan))
        .or_else(|| cfg.plan.clone());

    Ok(OAuthConfig {
        provider: cfg.provider,
        access_token: Some(new_access),
        refresh_token: new_refresh,
        id_token: new_id_token,
        account_id: new_account_id,
        client_id: cfg.client_id.clone(),
        client_secret: cfg.client_secret.clone(),
        token_url: cfg.token_url.clone(),
        expires_at_unix_s: new_expires_at,
        plan: new_plan,
    })
}

fn encode_form_urlencoded(pairs: &[(&str, &str)]) -> String {
    let mut out = String::new();
    for (idx, (k, v)) in pairs.iter().enumerate() {
        if idx > 0 {
            out.push('&');
        }
        percent_encode_into(k, &mut out);
        out.push('=');
        percent_encode_into(v, &mut out);
    }
    out
}

fn percent_encode_into(input: &str, out: &mut String) {
    for &b in input.as_bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push('%');
            const HEX: &[u8; 16] = b"0123456789ABCDEF";
            out.push(HEX[(b >> 4) as usize] as char);
            out.push(HEX[(b & 0x0f) as usize] as char);
        }
    }
}

/// Atomically persists refreshed OAuth tokens into `magpie.json` (mode 0600)
/// under a sibling lock file so concurrent writers cannot clobber each other.
pub fn persist_refreshed_oauth(
    registry_path: &Path,
    provider_name: &str,
    updated: &OAuthConfig,
) -> Result<(), String> {
    registry::update_at(registry_path, |reg| {
        let Some(prov) = reg.providers.get_mut(provider_name) else {
            return Ok((false, ()));
        };
        prov.oauth = Some(updated.clone());
        Ok((true, ()))
    })
}

// ---------- CLI `magpie-rust auth` Subcommands ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum AuthImportSource {
    Codex,
    Claude,
    Gemini,
    Magpie,
}

impl AuthImportSource {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Codex => "codex",
            Self::Claude => "claude",
            Self::Gemini => "gemini",
            Self::Magpie => "magpie",
        }
    }
}

#[derive(Subcommand)]
pub enum AuthCmd {
    /// Import official subscription OAuth credentials from local CLI files (0600, never echoed).
    Import(AuthImportArgs),
    /// Show configured OAuth subscription accounts and detected local CLI credential files.
    Status {
        #[arg(long)]
        json: bool,
    },
    /// Manually refresh an OAuth subscription provider's access token in pure Rust.
    Refresh {
        /// Provider name to refresh (e.g. `codex-oauth`).
        provider: String,
        #[arg(long)]
        json: bool,
    },
}

#[derive(Args)]
pub struct AuthImportArgs {
    /// Credential source (`codex`, `claude`, `gemini`, or `magpie`).
    #[arg(value_enum)]
    pub source: AuthImportSource,
    /// Explicit path to credential JSON (defaults to ~/.codex/auth.json, ~/.claude/.credentials.json, ~/.gemini/oauth_creds.json, or ~/.config/magpie/logins.json).
    #[arg(long)]
    pub from: Option<PathBuf>,
    /// Custom provider name (defaults to `codex-oauth`, `claude-oauth`, `gemini-oauth`).
    #[arg(long)]
    pub name: Option<String>,
    /// Override upstream base URL (for example `https://chatgpt.com/backend-api/codex`).
    #[arg(long)]
    pub base_url: Option<String>,
    /// Override OAuth token refresh endpoint URL.
    #[arg(long)]
    pub token_url: Option<String>,
    /// Preview import without writing `magpie.json`.
    #[arg(long)]
    pub dry_run: bool,
    /// Overwrite existing non-OAuth or colliding providers in `magpie.json`.
    #[arg(long)]
    pub overwrite: bool,
    /// Print redacted machine-readable JSON output.
    #[arg(long)]
    pub json: bool,
}

pub fn run_auth(cmd: AuthCmd, home: Option<PathBuf>) -> Result<(), String> {
    match cmd {
        AuthCmd::Import(args) => run_auth_import(args, home),
        AuthCmd::Status { json: as_json } => run_auth_status(as_json, home),
        AuthCmd::Refresh {
            provider,
            json: as_json,
        } => run_auth_refresh(&provider, as_json),
    }
}

fn run_auth_import(args: AuthImportArgs, home: Option<PathBuf>) -> Result<(), String> {
    let source_path = match args.from {
        Some(p) => p,
        None => default_credential_path(args.source, home.as_deref()).ok_or_else(|| {
            format!(
                "cannot locate default {} credential file; pass --from <path>",
                args.source.as_str()
            )
        })?,
    };
    let text = fs::read_to_string(&source_path)
        .map_err(|e| format!("cannot read {}: {e}", source_path.display()))?;

    let (parsed, warnings) = match args.source {
        AuthImportSource::Magpie => {
            let (mut list, warns) = parse_magpie_logins(&text)?;
            if let Some(custom_name) = args.name.as_deref() {
                if list.len() == 1 {
                    registry::validate_name("provider", custom_name)?;
                    list[0].name = custom_name.to_owned();
                } else if list.len() > 1 {
                    return Err(
                        "--name can only be used when logins.json contains a single login entry"
                            .into(),
                    );
                }
            }
            if args.base_url.is_some() || args.token_url.is_some() {
                let mut updated = Vec::with_capacity(list.len());
                for p in list {
                    let oauth = p.oauth.expect("oauth provider");
                    updated.push(provider_from_oauth(
                        p.name,
                        oauth,
                        args.base_url.as_deref(),
                        args.token_url.as_deref(),
                    )?);
                }
                list = updated;
            }
            (list, warns)
        }
        AuthImportSource::Codex | AuthImportSource::Claude | AuthImportSource::Gemini => {
            let doc: Value = serde_json::from_str(&text)
                .map_err(|e| format!("invalid JSON in {}: {e}", source_path.display()))?;
            let oauth = match args.source {
                AuthImportSource::Codex => parse_codex_auth_value(&doc)?,
                AuthImportSource::Claude => parse_claude_credentials_value(&doc)?,
                AuthImportSource::Gemini => parse_gemini_oauth_value(&doc)?,
                AuthImportSource::Magpie => unreachable!(),
            };
            let name = args
                .name
                .unwrap_or_else(|| oauth.provider.default_provider_name().to_owned());
            let prov = provider_from_oauth(
                name,
                oauth,
                args.base_url.as_deref(),
                args.token_url.as_deref(),
            )?;
            (vec![prov], Vec::new())
        }
    };

    let mut imported = Vec::new();
    let mut overwritten = Vec::new();
    let mut skipped = Vec::new();
    let mut summaries = Vec::new();

    let saved_path = if args.dry_run {
        let reg = registry::load()?;
        for prov in parsed {
            let name = prov.name.clone();
            let existing = reg.providers.get(&name);
            let action = match existing {
                None => {
                    imported.push(name.clone());
                    "imported"
                }
                Some(prev)
                    if args.overwrite
                        || (args.source != AuthImportSource::Magpie
                            && prev.auth == AuthMode::Oauth) =>
                {
                    overwritten.push(name.clone());
                    "updated"
                }
                Some(_) => {
                    skipped.push(name.clone());
                    "skipped"
                }
            };
            let pub_json = prov.public_json();
            summaries.push(json!({
                "name": name,
                "action": action,
                "protocol": pub_json["protocol"],
                "auth": pub_json["auth"],
                "base_url": pub_json["base_url"],
                "oauth": pub_json["oauth"],
                "models": pub_json["models"],
            }));
        }
        registry::registry_path()
    } else {
        let (path, ()) = registry::update(|reg| {
            let mut dirty = false;
            for prov in parsed {
                let name = prov.name.clone();
                let existing = reg.providers.get(&name);
                let action = match existing {
                    None => {
                        imported.push(name.clone());
                        "imported"
                    }
                    Some(prev)
                        if args.overwrite
                            || (args.source != AuthImportSource::Magpie
                                && prev.auth == AuthMode::Oauth) =>
                    {
                        overwritten.push(name.clone());
                        "updated"
                    }
                    Some(_) => {
                        skipped.push(name.clone());
                        "skipped"
                    }
                };
                let pub_json = prov.public_json();
                summaries.push(json!({
                    "name": name,
                    "action": action,
                    "protocol": pub_json["protocol"],
                    "auth": pub_json["auth"],
                    "base_url": pub_json["base_url"],
                    "oauth": pub_json["oauth"],
                    "models": pub_json["models"],
                }));
                if action != "skipped" {
                    reg.providers.insert(prov.name.clone(), prov);
                    dirty = true;
                }
            }
            Ok((dirty, ()))
        })?;
        Some(path)
    };

    if args.json {
        let out = json!({
            "source_kind": args.source.as_str(),
            "source": source_path.display().to_string(),
            "target": saved_path.as_ref().map(|p| p.display().to_string()),
            "dry_run": args.dry_run,
            "overwrite": args.overwrite,
            "imported": imported,
            "updated": overwritten,
            "skipped": skipped,
            "warnings": warnings,
            "providers": summaries,
        });
        println!(
            "{}",
            serde_json::to_string_pretty(&out).map_err(|e| e.to_string())?
        );
        return Ok(());
    }

    let mode = if args.dry_run { " (dry run)" } else { "" };
    println!(
        "Magpie-Rust auth import ({}){mode}: {}",
        args.source.as_str(),
        source_path.display()
    );
    for item in &summaries {
        let action = item["action"].as_str().unwrap_or("imported");
        let name = item["name"].as_str().unwrap_or_default();
        let proto = item["protocol"].as_str().unwrap_or_default();
        let url = item["base_url"].as_str().unwrap_or_default();
        let status = item["oauth"]["status"].as_str().unwrap_or("unknown");
        let has_rt = item["oauth"]["has_refresh_token"]
            .as_bool()
            .unwrap_or(false);
        println!(
            "  [{action:<8}] {name:<16} {proto:<16} {url}  (oauth: {status}, refresh: {})",
            if has_rt { "yes" } else { "no" }
        );
    }
    for warn in &warnings {
        println!("  warning: {warn}");
    }
    if !args.dry_run
        && (!imported.is_empty() || !overwritten.is_empty())
        && let Some(path) = &saved_path
    {
        println!(
            "Saved {} OAuth subscription provider(s) to {} (mode 0600, tokens redacted).",
            imported.len() + overwritten.len(),
            path.display()
        );
    }
    Ok(())
}

fn run_auth_status(as_json: bool, home: Option<PathBuf>) -> Result<(), String> {
    let reg = registry::load()?;
    let oauth_providers: Vec<Value> = reg
        .providers
        .values()
        .filter(|p| p.auth == AuthMode::Oauth)
        .map(Provider::public_json)
        .collect();

    let detected: Vec<Value> = [
        AuthImportSource::Codex,
        AuthImportSource::Claude,
        AuthImportSource::Gemini,
        AuthImportSource::Magpie,
    ]
    .into_iter()
    .map(|src| {
        let path = default_credential_path(src, home.as_deref());
        let exists = path.as_deref().is_some_and(Path::is_file);
        json!({
            "source": src.as_str(),
            "path": path.map(|p| p.display().to_string()),
            "detected": exists,
        })
    })
    .collect();

    if as_json {
        let out = json!({
            "oauth_providers": oauth_providers,
            "local_sources": detected,
        });
        println!(
            "{}",
            serde_json::to_string_pretty(&out).map_err(|e| e.to_string())?
        );
        return Ok(());
    }

    println!("Magpie-Rust OAuth Subscription Accounts");
    if oauth_providers.is_empty() {
        println!("  (none configured yet)");
    } else {
        println!(
            "  {:<16} {:<10} {:<14} {:<9} {:<9} BASE URL",
            "PROVIDER", "KIND", "STATUS", "REFRESH", "ACCOUNT"
        );
        for p in &oauth_providers {
            let oauth = &p["oauth"];
            println!(
                "  {:<16} {:<10} {:<14} {:<9} {:<9} {}",
                p["name"].as_str().unwrap_or_default(),
                oauth["provider"].as_str().unwrap_or("oauth"),
                oauth["status"].as_str().unwrap_or("unknown"),
                if oauth["has_refresh_token"] == true {
                    "yes"
                } else {
                    "no"
                },
                if oauth["account_id_configured"] == true {
                    "set"
                } else {
                    "-"
                },
                p["base_url"].as_str().unwrap_or_default(),
            );
        }
    }
    println!("\nLocal CLI credential files:");
    for d in &detected {
        let src = d["source"].as_str().unwrap_or_default();
        let path = d["path"].as_str().unwrap_or("-");
        let state = if d["detected"] == true {
            format!("detected  (import: `magpie-rust auth import {src}`)")
        } else {
            "not found".to_owned()
        };
        println!("  {src:<8} {path:<44} {state}");
    }
    Ok(())
}

fn run_auth_refresh(provider_name: &str, as_json: bool) -> Result<(), String> {
    let reg = registry::load()?;
    let prov = reg.providers.get(provider_name).ok_or_else(|| {
        format!(
            "provider '{provider_name}' not found. Run `magpie-rust auth status` to list OAuth accounts."
        )
    })?;
    if prov.auth != AuthMode::Oauth {
        return Err(format!(
            "provider '{provider_name}' uses auth mode '{}', not oauth",
            prov.auth.as_str()
        ));
    }
    let oauth_cfg = prov
        .oauth
        .as_ref()
        .ok_or_else(|| format!("provider '{provider_name}' has no OAuth credentials configured"))?;

    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| format!("cannot start async runtime: {e}"))?;
    let client = reqwest::Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(REFRESH_TIMEOUT)
        .build()
        .map_err(|e| e.to_string())?;

    let manager = OAuthManager::new(registry::registry_path());
    let refreshed = rt.block_on(manager.refresh_provider_with_timeout(
        &client,
        provider_name,
        oauth_cfg,
        None,
        true,
        REFRESH_TIMEOUT,
    ))?;
    let pub_oauth = refreshed.public_json();

    if as_json {
        let out = json!({
            "provider": provider_name,
            "refreshed": true,
            "oauth": pub_oauth,
        });
        println!(
            "{}",
            serde_json::to_string_pretty(&out).map_err(|e| e.to_string())?
        );
    } else {
        println!(
            "Refreshed OAuth token for '{}' (status: {}, expires_at: {}, saved mode 0600).",
            provider_name,
            pub_oauth["status"].as_str().unwrap_or("valid"),
            pub_oauth["expires_at_unix_s"]
                .as_u64()
                .map_or_else(|| "unknown".to_owned(), |v| v.to_string()),
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fake_jwt(payload: Value) -> String {
        fn b64url(data: &[u8]) -> String {
            const TBL: &[u8; 64] =
                b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
            let mut out = String::new();
            let mut i = 0;
            while i + 3 <= data.len() {
                let n =
                    ((data[i] as u32) << 16) | ((data[i + 1] as u32) << 8) | (data[i + 2] as u32);
                out.push(TBL[((n >> 18) & 63) as usize] as char);
                out.push(TBL[((n >> 12) & 63) as usize] as char);
                out.push(TBL[((n >> 6) & 63) as usize] as char);
                out.push(TBL[(n & 63) as usize] as char);
                i += 3;
            }
            let rem = data.len() - i;
            if rem == 1 {
                let n = (data[i] as u32) << 16;
                out.push(TBL[((n >> 18) & 63) as usize] as char);
                out.push(TBL[((n >> 12) & 63) as usize] as char);
            } else if rem == 2 {
                let n = ((data[i] as u32) << 16) | ((data[i + 1] as u32) << 8);
                out.push(TBL[((n >> 18) & 63) as usize] as char);
                out.push(TBL[((n >> 12) & 63) as usize] as char);
                out.push(TBL[((n >> 6) & 63) as usize] as char);
            }
            out
        }
        format!(
            "{}.{}.sig",
            b64url(br#"{"alg":"RS256","typ":"JWT"}"#),
            b64url(payload.to_string().as_bytes())
        )
    }

    #[test]
    fn decodes_codex_auth_jwt_metadata_and_redacts_public_json() {
        let jwt = fake_jwt(json!({
            "exp": 1_999_999_999u64,
            "https://api.openai.com/auth": {
                "chatgpt_account_id": "acct-mock-secret-id",
                "chatgpt_plan_type": "plus"
            }
        }));
        let doc = json!({
            "auth_mode": "chatgpt",
            "tokens": {
                "access_token": jwt,
                "refresh_token": "rt-mock-secret",
                "id_token": "id-mock-secret",
                "oauth_provenance": {
                    "issuer": "https://auth.openai.com",
                    "client_id": "app_mock_client"
                },
                "account_id": "acct-mock-secret-id"
            }
        });
        let cfg = parse_codex_auth_value(&doc).unwrap();
        assert_eq!(cfg.provider, OAuthProviderKind::Codex);
        assert_eq!(cfg.expires_at_unix_s, Some(1_999_999_999));
        assert_eq!(
            cfg.effective_account_id().as_deref(),
            Some("acct-mock-secret-id")
        );
        assert_eq!(cfg.plan.as_deref(), Some("plus"));

        let pub_str = cfg.public_json().to_string();
        assert!(!pub_str.contains("rt-mock-secret"));
        assert!(!pub_str.contains("id-mock-secret"));
        assert!(!pub_str.contains("acct-mock-secret-id"));
        assert!(!pub_str.contains(&jwt));
    }

    #[test]
    fn parses_claude_and_gemini_credentials_and_magpie_logins_without_pii_names() {
        let claude = parse_claude_credentials_value(&json!({
            "claudeAiOauth": {
                "accessToken": "sk-ant-oat-mock",
                "refreshToken": "sk-ant-ort-mock",
                "expiresAt": 1_900_000_000_000u64,
                "subscriptionType": "max"
            }
        }))
        .unwrap();
        assert_eq!(claude.provider, OAuthProviderKind::Claude);
        assert_eq!(claude.expires_at_unix_s, Some(1_900_000_000));
        assert_eq!(claude.plan.as_deref(), Some("max"));

        let gemini = parse_gemini_oauth_value(&json!({
            "access_token": "ya29.mock",
            "refresh_token": "1//mock-rt",
            "expiry_date": 1_950_000_000_000u64
        }))
        .unwrap();
        assert_eq!(gemini.provider, OAuthProviderKind::Gemini);
        assert_eq!(gemini.expires_at_unix_s, Some(1_950_000_000));

        let logins = json!([
            {
                "id": "person@secret-corp.invalid",
                "agent": "codex",
                "user": "person@secret-corp.invalid",
                "plan": "pro",
                "auth": {
                    "tokens": {
                        "access_token": "tok-1",
                        "refresh_token": "rt-1",
                        "account_id": "acct-1"
                    }
                }
            },
            {
                "id": "other@secret-corp.invalid",
                "agent": "codex",
                "auth": {
                    "tokens": {
                        "access_token": "tok-2",
                        "refresh_token": "rt-2"
                    }
                }
            }
        ]);
        let (providers, warnings) = parse_magpie_logins(&logins.to_string()).unwrap();
        assert!(warnings.is_empty(), "{warnings:?}");
        assert_eq!(providers.len(), 2);
        assert_eq!(providers[0].name, "codex-oauth");
        assert_eq!(providers[1].name, "codex-oauth-2");
        for p in &providers {
            let s = p.public_json().to_string();
            assert!(!s.contains("secret-corp"));
            assert!(!s.contains("person"));
            assert!(!s.contains("tok-1"));
            assert!(!s.contains("rt-1"));
            assert!(!s.contains("acct-1"));
        }
    }

    #[test]
    fn adapts_codex_responses_body_and_collects_sse_to_json() {
        let req = json!({
            "model": "gpt-5.3-codex",
            "input": "Reply with exactly: pong",
            "max_output_tokens": 16,
            "temperature": 0.2
        });
        let (adapted, client_stream) =
            adapt_codex_responses_body(req.to_string().as_bytes()).unwrap();
        assert!(!client_stream);
        let parsed: Value = serde_json::from_slice(&adapted).unwrap();
        assert_eq!(parsed["store"], false);
        assert_eq!(parsed["stream"], true);
        assert!(parsed.get("max_output_tokens").is_none());
        assert!(parsed.get("temperature").is_none());
        assert!(
            parsed["instructions"]
                .as_str()
                .is_some_and(|s| !s.is_empty())
        );
        assert_eq!(parsed["input"][0]["role"], "user");
        assert_eq!(
            parsed["input"][0]["content"][0]["text"],
            "Reply with exactly: pong"
        );

        let sse = concat!(
            "event: response.created\n",
            "data: {\"type\":\"response.created\",\"response\":{\"id\":\"resp_x\",\"status\":\"in_progress\"}}\n\n",
            "event: response.output_text.delta\n",
            "data: {\"type\":\"response.output_text.delta\",\"delta\":\"pong\"}\n\n",
            "event: response.completed\n",
            "data: {\"type\":\"response.completed\",\"response\":{\"id\":\"resp_x\",\"object\":\"response\",\"status\":\"completed\",\"output\":[{\"type\":\"message\",\"role\":\"assistant\",\"content\":[{\"type\":\"output_text\",\"text\":\"pong\"}]}],\"usage\":{\"input_tokens\":4,\"output_tokens\":1,\"total_tokens\":5}}}\n\n"
        );
        let json_bytes = extract_completed_response_from_sse(sse.as_bytes()).unwrap();
        let resp: Value = serde_json::from_slice(&json_bytes).unwrap();
        assert_eq!(resp["id"], "resp_x");
        assert_eq!(resp["status"], "completed");
        assert_eq!(resp["output"][0]["content"][0]["text"], "pong");
    }
}
