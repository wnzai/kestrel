//! LAN sharing (`magpie-rust share on|off|status`), per-caller API keys (`magpie-rust key add|list|remove`),
//! constant-time SHA-256 key verification, and UTC quota window calculations.
//!
//! Security model:
//! - Caller keys are generated with 192 bits of entropy (`mgp_<48 hex>`), displayed once on
//!   creation, and stored on disk strictly as SHA-256 hex hashes.
//! - Incoming keys are hashed and compared in constant time across all stored keys.
//! - Caller keys are never written to stderr logs, `usage.jsonl`, or `/api/status`.
//! - When LAN sharing is active, non-loopback requests to both proxy routes and `/api/status`
//!   require a valid caller key (loopback can also require a key via `--require-key-local`).
//! - The mobile kill-switch (`mobile/companion.py`) keeps its separate LAN HTTPS server with
//!   pairing-code authentication and HttpOnly `__Host-magpie` session cookies.

use std::{
    collections::BTreeMap,
    net::{IpAddr, SocketAddr, UdpSocket},
    time::{SystemTime, UNIX_EPOCH},
};

use axum::http::{HeaderMap, header};
use clap::{Args, Subcommand};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::{registry, setup};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ShareConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub listen: Option<String>,
    #[serde(default)]
    pub require_key_local: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CallerKey {
    pub name: String,
    /// Lowercase hex SHA-256 digest of the raw caller key. Raw keys are never persisted.
    pub key_hash: String,
    /// Non-secret prefix for display (first 10 characters, e.g. `mgp_a1b2c3`).
    pub key_prefix: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub daily_tokens: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub monthly_usd: Option<f64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub models: Vec<String>,
    #[serde(default)]
    pub created_unix_ms: u128,
}

impl CallerKey {
    pub fn public_json(&self) -> Value {
        json!({
            "name": self.name,
            "key_prefix": self.key_prefix,
            "daily_tokens": self.daily_tokens,
            "monthly_usd": self.monthly_usd,
            "models": self.models,
            "created_unix_ms": self.created_unix_ms,
        })
    }

    pub fn allows_model(&self, target_spec: Option<&str>, model: Option<&str>) -> bool {
        if self.models.is_empty() {
            return true;
        }
        for allowed in &self.models {
            if allowed == "*" {
                return true;
            }
            if let Some(spec) = target_spec
                && spec.eq_ignore_ascii_case(allowed)
            {
                return true;
            }
            if let Some(m) = model
                && m.eq_ignore_ascii_case(allowed)
            {
                return true;
            }
        }
        false
    }
}

/// Returns current UNIX time in milliseconds, honoring optional `MAGPIE_RUST_CLOCK_OFFSET_SECS`
/// (used by deterministic quota-reset tests).
pub fn now_unix_ms() -> u128 {
    let base = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();
    if let Ok(raw) = std::env::var("MAGPIE_RUST_CLOCK_OFFSET_SECS")
        && let Ok(offset) = raw.trim().parse::<i64>()
    {
        if offset >= 0 {
            return base.saturating_add((offset as u128) * 1000);
        } else {
            return base.saturating_sub((offset.unsigned_abs() as u128) * 1000);
        }
    }
    base
}

/// Generates a 192-bit random caller key (`mgp_<48 hex chars>`).
pub fn generate_caller_key() -> Result<String, String> {
    let mut bytes = [0u8; 24];
    fill_random_bytes(&mut bytes)?;
    let mut key = String::with_capacity(4 + 48);
    key.push_str("mgp_");
    for b in bytes {
        use std::fmt::Write;
        let _ = write!(&mut key, "{b:02x}");
    }
    Ok(key)
}

#[cfg(unix)]
fn fill_random_bytes(dest: &mut [u8]) -> Result<(), String> {
    use std::io::Read;
    let mut f = std::fs::File::open("/dev/urandom")
        .map_err(|e| format!("cannot open /dev/urandom for key generation: {e}"))?;
    f.read_exact(dest)
        .map_err(|e| format!("cannot read random bytes for key generation: {e}"))
}

#[cfg(not(unix))]
fn fill_random_bytes(dest: &mut [u8]) -> Result<(), String> {
    use std::collections::hash_map::RandomState;
    use std::hash::{BuildHasher, Hasher};
    // std's RandomState initializes from OS CSPRNG (BCryptGenRandom on Windows).
    // Mix multiple fresh RandomStates with SHA-256 to derive 24 unpredictable bytes.
    let mut hasher = Sha256::new();
    for round in 0u32..4 {
        let state = RandomState::new();
        let mut h = state.build_hasher();
        h.write_u32(round);
        hasher.update(h.finish().to_le_bytes());
    }
    hasher.update(now_unix_ms().to_le_bytes());
    hasher.update(std::process::id().to_le_bytes());
    let digest = hasher.finalize();
    dest.copy_from_slice(&digest[..dest.len()]);
    Ok(())
}

pub fn hash_key(raw: &str) -> [u8; 32] {
    Sha256::digest(raw.as_bytes()).into()
}

pub fn hash_key_hex(raw: &str) -> String {
    let digest = hash_key(raw);
    let mut out = String::with_capacity(64);
    for b in digest {
        use std::fmt::Write;
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}

fn decode_hex_32(hex: &str) -> Option<[u8; 32]> {
    if hex.len() != 64 {
        return None;
    }
    let bytes = hex.as_bytes();
    let mut out = [0u8; 32];
    for i in 0..32 {
        let hi = from_hex_digit(bytes[i * 2])?;
        let lo = from_hex_digit(bytes[i * 2 + 1])?;
        out[i] = (hi << 4) | lo;
    }
    Some(out)
}

fn from_hex_digit(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

/// Constant-time comparison of two 32-byte SHA-256 digests.
pub fn constant_time_eq(a: &[u8; 32], b: &[u8; 32]) -> bool {
    let mut diff = 0u8;
    for i in 0..32 {
        diff |= a[i] ^ b[i];
    }
    diff == 0
}

/// Verifies a presented caller key against all stored caller keys without short-circuiting.
pub fn verify_caller_key<'a>(
    keys: &'a BTreeMap<String, CallerKey>,
    presented: &str,
) -> Option<&'a CallerKey> {
    let trimmed = presented.trim();
    if trimmed.is_empty() {
        return None;
    }
    let presented_hash = hash_key(trimmed);
    let mut matched: Option<&'a CallerKey> = None;
    for entry in keys.values() {
        if let Some(stored_hash) = decode_hex_32(&entry.key_hash)
            && constant_time_eq(&presented_hash, &stored_hash)
        {
            matched = Some(entry);
        }
    }
    matched
}

/// Source header where a caller key was presented.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeySource {
    XMagpieKey,
    Authorization,
    XApiKey,
}

/// Extracts a caller key candidate from request headers.
/// Priority: `x-magpie-key` > `Authorization: Bearer <token>` > `x-api-key`.
pub fn extract_caller_key(headers: &HeaderMap) -> Option<(String, KeySource)> {
    if let Some(val) = headers
        .get("x-magpie-key")
        .and_then(|v| v.to_str().ok())
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        return Some((val.to_owned(), KeySource::XMagpieKey));
    }
    if let Some(val) = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .map(str::trim)
        .and_then(|s| {
            s.strip_prefix("Bearer ")
                .or_else(|| s.strip_prefix("bearer "))
        })
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        return Some((val.to_owned(), KeySource::Authorization));
    }
    if let Some(val) = headers
        .get("x-api-key")
        .and_then(|v| v.to_str().ok())
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        return Some((val.to_owned(), KeySource::XApiKey));
    }
    None
}

/// Best-effort detection of the primary non-loopback LAN IPv4 address (zero network packets sent).
pub fn detect_lan_ip() -> Option<IpAddr> {
    let sock = UdpSocket::bind("0.0.0.0:0").ok()?;
    sock.connect("8.8.8.8:80").ok()?;
    let ip = sock.local_addr().ok()?.ip();
    if !ip.is_loopback() && !ip.is_unspecified() {
        Some(ip)
    } else {
        None
    }
}

// ---------- UTC calendar & reset window helpers (Howard Hinnant algorithm, zero deps) ----------

const MS_PER_SEC: u128 = 1_000;
const SECS_PER_DAY: i64 = 86_400;

/// Converts days since 1970-01-01 to `(year, month 1..=12, day 1..=31)`.
pub fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = y + i64::from(m <= 2);
    (y, m as u32, d as u32)
}

/// Converts `(year, month 1..=12, day 1..=31)` to days since 1970-01-01.
pub fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    let y = y - i64::from(m <= 2);
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = (y - era * 400) as u64;
    let m_adj = if m > 2 { m - 3 } else { m + 9 } as u64;
    let doy = (153 * m_adj + 2) / 5 + u64::from(d) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe as i64 - 719_468
}

/// Formats a UNIX timestamp (milliseconds) as UTC RFC 3339 (`YYYY-MM-DDTHH:MM:SSZ`).
pub fn format_utc_iso8601(unix_ms: u128) -> String {
    let secs = (unix_ms / MS_PER_SEC) as i64;
    let days = secs.div_euclid(SECS_PER_DAY);
    let rem = secs.rem_euclid(SECS_PER_DAY);
    let (y, m, d) = civil_from_days(days);
    let hh = rem / 3600;
    let mm = (rem % 3600) / 60;
    let ss = rem % 60;
    format!("{y:04}-{m:02}-{d:02}T{hh:02}:{mm:02}:{ss:02}Z")
}

/// Returns `(window_start_ms, window_end_ms)` for the current UTC day.
pub fn utc_day_window(now_ms: u128) -> (u128, u128) {
    let secs = (now_ms / MS_PER_SEC) as i64;
    let days = secs.div_euclid(SECS_PER_DAY);
    let start = (days * SECS_PER_DAY) as u128 * MS_PER_SEC;
    let end = ((days + 1) * SECS_PER_DAY) as u128 * MS_PER_SEC;
    (start, end)
}

/// Returns `(window_start_ms, window_end_ms)` for the current ISO UTC week (Monday 00:00Z).
pub fn utc_week_window(now_ms: u128) -> (u128, u128) {
    let secs = (now_ms / MS_PER_SEC) as i64;
    let days = secs.div_euclid(SECS_PER_DAY);
    // 1970-01-01 was Thursday (day index 3 if Monday=0).
    let days_since_monday = (days + 3).rem_euclid(7);
    let monday = days - days_since_monday;
    let start = (monday * SECS_PER_DAY) as u128 * MS_PER_SEC;
    let end = ((monday + 7) * SECS_PER_DAY) as u128 * MS_PER_SEC;
    (start, end)
}

/// Returns `(window_start_ms, window_end_ms)` for the current UTC calendar month.
pub fn utc_month_window(now_ms: u128) -> (u128, u128) {
    let secs = (now_ms / MS_PER_SEC) as i64;
    let days = secs.div_euclid(SECS_PER_DAY);
    let (y, m, _) = civil_from_days(days);
    let start_days = days_from_civil(y, m, 1);
    let (ny, nm) = if m == 12 { (y + 1, 1) } else { (y, m + 1) };
    let end_days = days_from_civil(ny, nm, 1);
    let start = (start_days * SECS_PER_DAY) as u128 * MS_PER_SEC;
    let end = (end_days * SECS_PER_DAY) as u128 * MS_PER_SEC;
    (start, end)
}

// ---------- CLI Subcommands ----------

#[derive(Subcommand)]
pub enum ShareCmd {
    /// Enable LAN sharing so other devices on your local network can connect with caller keys.
    On(ShareOnArgs),
    /// Disable LAN sharing and return to loopback-only listening (`127.0.0.1`).
    Off,
    /// Show LAN sharing status, listen address, and caller key count.
    Status {
        #[arg(long)]
        json: bool,
    },
}

#[derive(Args)]
pub struct ShareOnArgs {
    /// Address to listen on when sharing on LAN (default `0.0.0.0:8787`).
    #[arg(long)]
    pub listen: Option<SocketAddr>,
    /// Also require a valid caller key for localhost (`127.0.0.1`) requests.
    #[arg(long)]
    pub require_key_local: bool,
}

#[derive(Subcommand)]
pub enum KeyCmd {
    /// Generate a new caller API key (displayed once; stored on disk strictly as a SHA-256 hash).
    Add(KeyAddArgs),
    /// List configured caller keys and their quota/model limits (never shows raw keys or hashes).
    List {
        #[arg(long)]
        json: bool,
    },
    /// Revoke and delete a caller key by name.
    Remove { name: String },
}

#[derive(Args)]
pub struct KeyAddArgs {
    /// Caller name (e.g. `laptop`, `teammate`, `ci-bot`).
    pub name: String,
    /// Maximum tokens (input + output) allowed per UTC day before returning HTTP 429.
    #[arg(long)]
    pub daily_tokens: Option<u64>,
    /// Maximum estimated USD spend allowed per UTC month before returning HTTP 429.
    #[arg(long)]
    pub monthly_usd: Option<f64>,
    /// Comma-separated allowed models/groups (e.g. `deepseek/deepseek-v4,group/opus-pool`).
    #[arg(long, value_delimiter = ',')]
    pub models: Vec<String>,
}

pub fn run_share(cmd: ShareCmd) -> Result<(), String> {
    match cmd {
        ShareCmd::On(args) => {
            let (_, (listen, require_key_local, caller_key_count)) = registry::update(|reg| {
                let listen = args
                    .listen
                    .or_else(|| {
                        reg.share
                            .listen
                            .as_deref()
                            .and_then(|s| s.parse::<SocketAddr>().ok())
                    })
                    .unwrap_or_else(|| "0.0.0.0:8787".parse().unwrap());
                if listen.port() == 0 {
                    return Err(
                        "--listen requires a fixed port such as `0.0.0.0:8787`. Run `magpie-rust share on --listen 0.0.0.0:8787`."
                            .into(),
                    );
                }
                reg.share.enabled = true;
                reg.share.listen = Some(listen.to_string());
                reg.share.require_key_local = args.require_key_local;
                Ok((
                    true,
                    (listen, reg.share.require_key_local, reg.caller_keys.len()),
                ))
            })?;

            // Keep magpie-rust.env in sync if it already sets MAGPIE_RUST_LISTEN.
            sync_env_listen(&listen.to_string())?;

            let lan_ip = detect_lan_ip();
            println!("LAN sharing enabled (listen: {listen})");
            if let Some(ip) = lan_ip {
                println!("  LAN URL:   http://{ip}:{}", listen.port());
            } else {
                println!("  LAN URL:   http://<your-lan-ip>:{}", listen.port());
            }
            println!(
                "  Localhost: {}",
                if require_key_local {
                    "caller key required (--require-key-local)"
                } else {
                    "exempt from caller key (pass --require-key-local to enforce)"
                }
            );
            println!(
                "  Security:  non-loopback requests to API routes and /api/status require a valid caller key; mobile kill-switch uses separate LAN HTTPS pairing."
            );
            if caller_key_count == 0 {
                println!(
                    "Next: create a caller key with `magpie-rust key add <name> --daily-tokens 100000`, then restart with `magpie-rust down && magpie-rust up`."
                );
            } else {
                println!(
                    "Next: restart the gateway with `magpie-rust down && magpie-rust up` ({caller_key_count} caller key(s) configured)."
                );
            }
            Ok(())
        }
        ShareCmd::Off => {
            let (_, port) = registry::update(|reg| {
                let port = reg
                    .share
                    .listen
                    .as_deref()
                    .and_then(|s| s.parse::<SocketAddr>().ok())
                    .map_or(8787, |a| a.port());
                reg.share.enabled = false;
                reg.share.require_key_local = false;
                reg.share.listen = None;
                Ok((true, port))
            })?;
            sync_env_listen(&format!("127.0.0.1:{port}"))?;
            println!("LAN sharing disabled (listen restored to 127.0.0.1:{port}).");
            println!("Next: restart the gateway with `magpie-rust down && magpie-rust up`.");
            Ok(())
        }
        ShareCmd::Status { json: as_json } => {
            let reg = registry::load()?;
            let listen = reg
                .share
                .listen
                .clone()
                .unwrap_or_else(|| "127.0.0.1:8787".to_owned());
            let lan_ip = detect_lan_ip().map(|ip| ip.to_string());
            if as_json {
                let out = json!({
                    "enabled": reg.share.enabled,
                    "listen": listen,
                    "lan_ip": lan_ip,
                    "require_key_local": reg.share.require_key_local,
                    "caller_keys": reg.caller_keys.len(),
                });
                println!(
                    "{}",
                    serde_json::to_string_pretty(&out).map_err(|e| e.to_string())?
                );
                return Ok(());
            }
            if reg.share.enabled {
                println!("LAN sharing: ON  (listen: {listen})");
                if let Some(ip) = lan_ip
                    && let Ok(addr) = listen.parse::<SocketAddr>()
                {
                    println!("  LAN URL:           http://{ip}:{}", addr.port());
                }
                println!("  Require key local: {}", reg.share.require_key_local);
                println!("  Caller keys:       {}", reg.caller_keys.len());
            } else {
                println!(
                    "LAN sharing: OFF (loopback only; enable with `magpie-rust share on --listen 0.0.0.0:8787`)"
                );
            }
            Ok(())
        }
    }
}

fn sync_env_listen(listen: &str) -> Result<(), String> {
    let Some(cfg_path) = setup::config_path() else {
        return Ok(());
    };
    if !crate::paths::resolve_file(&cfg_path)
        .map_err(|e| format!("cannot read {}: {e}", cfg_path.display()))?
        .exists
    {
        return Ok(());
    }
    let existing = std::fs::read_to_string(&cfg_path).map_err(|e| e.to_string())?;
    let mut lines: Vec<String> = existing
        .lines()
        .filter(|l| !l.trim_start().starts_with("MAGPIE_RUST_LISTEN="))
        .map(str::to_owned)
        .collect();
    lines.push(format!("MAGPIE_RUST_LISTEN={listen}"));
    let mut content = lines.join("\n");
    content.push('\n');
    crate::clients::write(&cfg_path, content.as_bytes(), false).map_err(|e| e.to_string())
}

pub fn run_key(cmd: KeyCmd) -> Result<(), String> {
    match cmd {
        KeyCmd::Add(args) => {
            registry::validate_name("caller key", &args.name)?;
            if let Some(usd) = args.monthly_usd
                && (!usd.is_finite() || usd <= 0.0)
            {
                return Err(
                    "--monthly-usd must be a positive number. Example: `magpie-rust key add alice --monthly-usd 25`."
                        .into(),
                );
            }
            if let Some(toks) = args.daily_tokens
                && toks == 0
            {
                return Err(
                    "--daily-tokens must be greater than 0. Example: `magpie-rust key add alice --daily-tokens 100000`."
                        .into(),
                );
            }
            let raw_key = generate_caller_key()?;
            let key_hash = hash_key_hex(&raw_key);
            let key_prefix = raw_key.chars().take(10).collect::<String>();
            let models: Vec<String> = args
                .models
                .into_iter()
                .map(|m| m.trim().to_owned())
                .filter(|m| !m.is_empty())
                .collect();
            let entry = CallerKey {
                name: args.name.clone(),
                key_hash,
                key_prefix,
                daily_tokens: args.daily_tokens,
                monthly_usd: args.monthly_usd,
                models: models.clone(),
                created_unix_ms: now_unix_ms(),
            };
            registry::update(|reg| {
                reg.caller_keys.insert(args.name.clone(), entry);
                Ok((true, ()))
            })?;
            println!("Created caller key '{}'", args.name);
            println!("  Key (shown once — save it now): {raw_key}");
            if let Some(d) = args.daily_tokens {
                println!("  Daily token limit:  {d}");
            }
            if let Some(m) = args.monthly_usd {
                println!("  Monthly USD limit:  ${m:.2}");
            }
            if !models.is_empty() {
                println!("  Allowed models:     {}", models.join(", "));
            }
            println!("  Storage:            SHA-256 hash only (raw key is never stored on disk)");
            Ok(())
        }
        KeyCmd::List { json: as_json } => {
            let reg = registry::load()?;
            let items: Vec<Value> = reg
                .caller_keys
                .values()
                .map(CallerKey::public_json)
                .collect();
            if as_json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&items).map_err(|e| e.to_string())?
                );
                return Ok(());
            }
            if items.is_empty() {
                println!(
                    "No caller keys configured. Create one with `magpie-rust key add <name> [--daily-tokens N] [--monthly-usd X]`."
                );
                return Ok(());
            }
            println!(
                "{:<16} {:<14} {:>14} {:>13} MODELS",
                "NAME", "PREFIX", "DAILY TOKENS", "MONTHLY USD"
            );
            for k in reg.caller_keys.values() {
                let dt = k
                    .daily_tokens
                    .map_or_else(|| "unlimited".to_owned(), |v| v.to_string());
                let mu = k
                    .monthly_usd
                    .map_or_else(|| "unlimited".to_owned(), |v| format!("${v:.2}"));
                let ms = if k.models.is_empty() {
                    "*".to_owned()
                } else {
                    k.models.join(",")
                };
                println!(
                    "{:<16} {:<14} {:>14} {:>13} {}",
                    k.name,
                    format!("{}...", k.key_prefix),
                    dt,
                    mu,
                    ms
                );
            }
            Ok(())
        }
        KeyCmd::Remove { name } => {
            registry::update(|reg| {
                if reg.caller_keys.remove(&name).is_none() {
                    return Err(format!(
                        "caller key '{name}' not found. Run `magpie-rust key list` to see active caller keys."
                    ));
                }
                Ok((true, ()))
            })?;
            println!("Removed caller key '{name}'");
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hashes_and_verifies_caller_keys_in_constant_time() {
        let raw = generate_caller_key().unwrap();
        assert!(raw.starts_with("mgp_"));
        assert_eq!(raw.len(), 52);

        let mut map = BTreeMap::new();
        map.insert(
            "alice".to_owned(),
            CallerKey {
                name: "alice".to_owned(),
                key_hash: hash_key_hex(&raw),
                key_prefix: raw.chars().take(10).collect(),
                daily_tokens: Some(10_000),
                monthly_usd: Some(5.0),
                models: vec!["deepseek/deepseek-v4".to_owned()],
                created_unix_ms: 0,
            },
        );

        let found = verify_caller_key(&map, &raw).expect("valid key should match");
        assert_eq!(found.name, "alice");
        assert!(verify_caller_key(&map, "mgp_wrongkey").is_none());
        assert!(verify_caller_key(&map, "").is_none());
        assert!(found.allows_model(Some("deepseek/deepseek-v4"), Some("deepseek-v4")));
        assert!(!found.allows_model(Some("anthropic/claude-opus-5-5"), Some("claude-opus-5-5")));
    }

    #[test]
    fn utc_windows_and_iso8601_formatting_are_exact() {
        // 2026-12-24T12:30:00Z (Thursday)
        let days = days_from_civil(2026, 12, 24);
        let ts_ms = ((days * SECS_PER_DAY + 12 * 3600 + 30 * 60) as u128) * 1000;
        assert_eq!(format_utc_iso8601(ts_ms), "2026-12-24T12:30:00Z");

        let (d_start, d_end) = utc_day_window(ts_ms);
        assert_eq!(format_utc_iso8601(d_start), "2026-12-24T00:00:00Z");
        assert_eq!(format_utc_iso8601(d_end), "2026-12-25T00:00:00Z");

        let (w_start, w_end) = utc_week_window(ts_ms);
        // Monday of that week is 2026-12-21, next Monday is 2026-12-28
        assert_eq!(format_utc_iso8601(w_start), "2026-12-21T00:00:00Z");
        assert_eq!(format_utc_iso8601(w_end), "2026-12-28T00:00:00Z");

        let (m_start, m_end) = utc_month_window(ts_ms);
        assert_eq!(format_utc_iso8601(m_start), "2026-12-01T00:00:00Z");
        assert_eq!(format_utc_iso8601(m_end), "2027-01-01T00:00:00Z");
    }
}
