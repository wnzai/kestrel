//! Non-intrusive stable-version update checker and upgrade guidance.
//!
//! Privacy & safety guarantees:
//! - Read-only HTTPS GET to GitHub's public `releases/latest` endpoint (or
//!   `MAGPIE_RUST_UPDATE_URL` in tests), sending only a static `User-Agent`
//!   and `Accept` header — zero user data, OS info, version, or identifiers.
//! - Stable releases only (`vMAJOR.MINOR.PATCH`, rejecting drafts & prereleases).
//! - Rate-limited (24 h cooldown + HTTP 403/429 backoff), strict 3 s timeout,
//!   and non-blocking when offline.
//! - Never downloads binaries or performs silent installation.
//! - CLI reminders write to `stderr` only when both `stdout` and `stderr` are
//!   interactive terminals and neither `CI` nor `MAGPIE_RUST_NO_UPDATE_CHECK` is set.

use std::{
    cmp::Ordering,
    env, fs,
    io::{self, IsTerminal, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use clap::{Args, ValueEnum};
use reqwest::Url;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::{clients, setup};

pub const DEFAULT_RELEASE_API_URL: &str =
    "https://api.github.com/repos/wnzai/magpie-rust/releases/latest";
pub const RELEASES_BASE_URL: &str = "https://github.com/wnzai/magpie-rust/releases";
pub const AUTO_CHECK_INTERVAL_SECS: u64 = 24 * 60 * 60;
const MIN_BACKOFF_SECS: u64 = 15 * 60;
const DEFAULT_BACKOFF_SECS: u64 = 60 * 60;
const MAX_BACKOFF_SECS: u64 = 24 * 60 * 60;
const CONNECT_TIMEOUT: Duration = Duration::from_secs(2);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(3);

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum ToggleState {
    On,
    Off,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, ValueEnum)]
pub enum Surface {
    #[default]
    Cli,
    Desktop,
}

#[derive(Args)]
pub struct UpdateArgs {
    /// Print machine-readable JSON instead of human-readable text.
    #[arg(long)]
    pub json: bool,
    /// Explicitly run a live check against GitHub Releases (default for `update` / `upgrade`).
    #[arg(long)]
    pub check: bool,
    /// Use the 24-hour local cache when fresh (for non-blocking automatic checks).
    #[arg(long)]
    pub cached: bool,
    /// Skip network requests and inspect only locally cached version state.
    #[arg(long)]
    pub offline: bool,
    /// Enable or disable automatic non-intrusive update checks (`on` or `off`).
    #[arg(long, value_enum)]
    pub auto: Option<ToggleState>,
    /// Skip reminders for a specific version (for example `0.9.3` or `v0.9.3`).
    #[arg(long)]
    pub skip: Option<String>,
    /// Clear any skipped or dismissed version.
    #[arg(long)]
    pub clear_skip: bool,
    /// Internal: record a dismissed version for Desktop UI.
    #[arg(long, hide = true)]
    pub dismiss: Option<String>,
    /// Internal: tailor upgrade guidance for CLI or Desktop.
    #[arg(long, hide = true, value_enum, default_value_t = Surface::Cli)]
    pub surface: Surface,
    /// Internal: silently refresh the local cache in the background and exit 0.
    #[arg(long, hide = true)]
    pub refresh_cache: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SemVer {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
    pub pre: Option<String>,
}

impl SemVer {
    pub fn parse(raw: &str) -> Option<Self> {
        let trimmed = raw.trim().strip_prefix('v').unwrap_or(raw.trim());
        let trimmed = trimmed.split('+').next()?;
        let (core, pre) = match trimmed.split_once('-') {
            Some((c, p)) if !p.is_empty() => (c, Some(p.to_owned())),
            Some(_) => return None,
            None => (trimmed, None),
        };
        let mut parts = core.split('.');
        let major = parse_num(parts.next()?)?;
        let minor = parse_num(parts.next()?)?;
        let patch = parse_num(parts.next()?)?;
        if parts.next().is_some() {
            return None;
        }
        Some(Self {
            major,
            minor,
            patch,
            pre,
        })
    }

    pub fn is_stable(&self) -> bool {
        self.pre.is_none()
    }

    pub fn normalized(&self) -> String {
        match &self.pre {
            Some(pre) => format!("{}.{}.{}-{pre}", self.major, self.minor, self.patch),
            None => format!("{}.{}.{}", self.major, self.minor, self.patch),
        }
    }
}

fn parse_num(s: &str) -> Option<u64> {
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    if s.len() > 1 && s.starts_with('0') {
        return None;
    }
    s.parse().ok()
}

impl Ord for SemVer {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.major, self.minor, self.patch)
            .cmp(&(other.major, other.minor, other.patch))
            .then_with(|| match (&self.pre, &other.pre) {
                (None, None) => Ordering::Equal,
                (None, Some(_)) => Ordering::Greater,
                (Some(_), None) => Ordering::Less,
                (Some(a), Some(b)) => compare_prerelease(a, b),
            })
    }
}

impl PartialOrd for SemVer {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn compare_prerelease(a: &str, b: &str) -> Ordering {
    for (pa, pb) in a.split('.').zip(b.split('.')) {
        let ord = match (parse_num(pa), parse_num(pb)) {
            (Some(na), Some(nb)) => na.cmp(&nb),
            (Some(_), None) => Ordering::Less,
            (None, Some(_)) => Ordering::Greater,
            (None, None) => pa.cmp(pb),
        };
        if ord != Ordering::Equal {
            return ord;
        }
    }
    a.split('.').count().cmp(&b.split('.').count())
}

/// Returns true only when `candidate` is a strict stable release newer than `current`.
pub fn is_newer_stable(current: &str, candidate: &str) -> bool {
    let (Some(cur), Some(cand)) = (SemVer::parse(current), SemVer::parse(candidate)) else {
        return false;
    };
    cand.is_stable() && cand > cur
}

fn default_schema_version() -> u32 {
    1
}

fn default_auto_check() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateState {
    #[serde(default = "default_schema_version")]
    pub schema_version: u32,
    #[serde(default = "default_auto_check")]
    pub auto_check: bool,
    #[serde(default)]
    pub last_checked_unix_s: u64,
    #[serde(default)]
    pub backoff_until_unix_s: u64,
    #[serde(default)]
    pub latest_version: Option<String>,
    #[serde(default)]
    pub release_url: Option<String>,
    #[serde(default)]
    pub skipped_version: Option<String>,
    #[serde(default)]
    pub dismissed_version: Option<String>,
}

impl Default for UpdateState {
    fn default() -> Self {
        Self {
            schema_version: 1,
            auto_check: true,
            last_checked_unix_s: 0,
            backoff_until_unix_s: 0,
            latest_version: None,
            release_url: None,
            skipped_version: None,
            dismissed_version: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CheckStatus {
    UpdateAvailable,
    UpToDate,
    Disabled,
    RateLimited,
    Offline,
}

#[derive(Debug, Clone, Serialize)]
pub struct UpdateReport {
    pub current_version: String,
    pub latest_version: Option<String>,
    pub update_available: bool,
    pub status: CheckStatus,
    pub cached: bool,
    pub auto_check: bool,
    pub skipped_version: Option<String>,
    pub dismissed_version: Option<String>,
    pub release_url: String,
    pub install_method: String,
    pub upgrade_command: String,
    pub checked_at_unix_s: u64,
    pub retry_after_unix_s: Option<u64>,
}

pub fn state_path() -> Option<PathBuf> {
    setup::config_path().and_then(|p| p.parent().map(|d| d.join("update-check.json")))
}

pub fn load_state() -> UpdateState {
    let Some(path) = state_path() else {
        return UpdateState::default();
    };
    fs::read_to_string(&path)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

pub fn save_state(state: &UpdateState) -> Result<(), String> {
    let Some(path) = state_path() else {
        return Err(
            "cannot locate config directory: set HOME, XDG_CONFIG_HOME, or MAGPIE_RUST_CONFIG"
                .into(),
        );
    };
    let bytes = serde_json::to_vec_pretty(state).map_err(|e| e.to_string())?;
    clients::write(&path, &bytes, false)
        .map_err(|e| format!("cannot write {}: {e}", path.display()))
}

fn now_unix_s() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

pub fn current_version() -> String {
    env::var("MAGPIE_RUST_CURRENT_VERSION_OVERRIDE")
        .ok()
        .filter(|v| SemVer::parse(v).is_some())
        .map(|v| SemVer::parse(&v).unwrap().normalized())
        .unwrap_or_else(|| env!("CARGO_PKG_VERSION").to_owned())
}

pub fn env_disabled() -> bool {
    env::var("MAGPIE_RUST_NO_UPDATE_CHECK")
        .ok()
        .is_some_and(|v| {
            let v = v.trim();
            !v.is_empty()
                && !matches!(
                    v.to_ascii_lowercase().as_str(),
                    "0" | "false" | "no" | "off"
                )
        })
}

fn ci_env_active() -> bool {
    env::var("CI").ok().is_some_and(|v| {
        let v = v.trim();
        !v.is_empty() && !matches!(v.to_ascii_lowercase().as_str(), "0" | "false")
    })
}

fn endpoint_url() -> Result<Url, String> {
    let raw = env::var("MAGPIE_RUST_UPDATE_URL")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| DEFAULT_RELEASE_API_URL.to_owned());
    let url = Url::parse(&raw).map_err(|e| format!("invalid update URL: {e}"))?;
    let is_https = url.scheme() == "https";
    let is_local_http = url.scheme() == "http"
        && url.host_str().is_some_and(|h| {
            h.eq_ignore_ascii_case("localhost")
                || h.trim_start_matches('[')
                    .trim_end_matches(']')
                    .parse::<std::net::IpAddr>()
                    .is_ok_and(|ip| ip.is_loopback())
        });
    if !is_https && !is_local_http {
        return Err("update URL must use HTTPS (or loopback HTTP for local testing)".into());
    }
    Ok(url)
}

pub fn sanitize_release_url(candidate: Option<&str>, version: Option<&str>) -> String {
    if let Some(url) = candidate
        && url.starts_with(RELEASES_BASE_URL)
        && !url.contains(char::is_whitespace)
    {
        return url.to_owned();
    }
    if let Some(ver) = version.and_then(SemVer::parse).filter(SemVer::is_stable) {
        return format!("{RELEASES_BASE_URL}/tag/v{}", ver.normalized());
    }
    format!("{RELEASES_BASE_URL}/latest")
}

fn effective_exe_path() -> Option<PathBuf> {
    if let Some(over) = env::var_os("MAGPIE_RUST_TEST_EXE_PATH").filter(|v| !v.is_empty()) {
        return Some(PathBuf::from(over));
    }
    env::current_exe().ok()
}

pub fn detect_install_method(exe: Option<&Path>, surface: Surface) -> &'static str {
    if surface == Surface::Desktop {
        if cfg!(target_os = "macos") {
            return "desktop-macos";
        }
        if cfg!(windows) {
            return "desktop-windows";
        }
        return "desktop-linux";
    }
    if let Some(path) = exe {
        let canonical = fs::canonicalize(path).ok();
        let candidates: Vec<std::borrow::Cow<'_, str>> = [Some(path), canonical.as_deref()]
            .into_iter()
            .flatten()
            .map(|p| p.to_string_lossy())
            .collect();
        for s in &candidates {
            if s.contains("/Cellar/magpie-rust/")
                || s.contains("/opt/homebrew/")
                || s.contains("/home/linuxbrew/")
                || s.contains("/usr/local/Homebrew/")
            {
                return "homebrew";
            }
        }
        for s in &candidates {
            if s.contains("/.cargo/bin/") || s.contains("\\.cargo\\bin\\") {
                return "cargo";
            }
        }
    }
    if cfg!(windows) {
        "windows-zip"
    } else {
        "install-script"
    }
}

pub fn upgrade_command(method: &str, latest: Option<&str>, release_url: &str) -> String {
    let tag = latest
        .and_then(SemVer::parse)
        .filter(SemVer::is_stable)
        .map(|v| format!("v{}", v.normalized()));
    match method {
        "homebrew" => "brew update && brew upgrade wnzai/tap/magpie-rust".to_owned(),
        "cargo" => "cargo install --locked --git https://github.com/wnzai/magpie-rust".to_owned(),
        "windows-zip" => format!(
            "Download magpie-rust-windows-x86_64.zip + .sha256 from {release_url}, verify SHA-256, and extract"
        ),
        "desktop-macos" => match tag {
            Some(t) => format!(
                "curl -fsSL https://raw.githubusercontent.com/wnzai/magpie-rust/{t}/scripts/install.sh | sh -s -- --desktop {t}"
            ),
            None => "curl -fsSL https://raw.githubusercontent.com/wnzai/magpie-rust/main/scripts/install.sh | sh -s -- --desktop".to_owned(),
        },
        "desktop-windows" => format!(
            "Download magpie-rust-desktop-windows-x64.msi (or .exe) from {release_url} and run the installer"
        ),
        "desktop-linux" => format!(
            "Download magpie-rust-desktop-linux-x64.AppImage or .deb from {release_url}"
        ),
        _ => match tag {
            Some(t) => format!(
                "curl -fsSL https://raw.githubusercontent.com/wnzai/magpie-rust/{t}/scripts/install.sh | sh -s -- {t}"
            ),
            None => "curl -fsSL https://raw.githubusercontent.com/wnzai/magpie-rust/main/scripts/install.sh | sh".to_owned(),
        },
    }
}

enum FetchOutcome {
    Stable {
        version: String,
        release_url: String,
    },
    NoStableRelease,
    RateLimited {
        backoff_until_unix_s: u64,
    },
    Offline,
}

fn parse_backoff_secs(headers: &reqwest::header::HeaderMap, now: u64) -> u64 {
    if let Some(secs) = headers
        .get(reqwest::header::RETRY_AFTER)
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.trim().parse::<u64>().ok())
    {
        return now.saturating_add(secs.clamp(MIN_BACKOFF_SECS, MAX_BACKOFF_SECS));
    }
    if let Some(reset) = headers
        .get("x-ratelimit-reset")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.trim().parse::<u64>().ok())
        && reset > now
    {
        let delta = (reset - now).clamp(MIN_BACKOFF_SECS, MAX_BACKOFF_SECS);
        return now.saturating_add(delta);
    }
    now.saturating_add(DEFAULT_BACKOFF_SECS)
}

fn fetch_latest_stable(now: u64) -> FetchOutcome {
    let Ok(url) = endpoint_url() else {
        return FetchOutcome::Offline;
    };
    let Ok(rt) = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    else {
        return FetchOutcome::Offline;
    };
    rt.block_on(async move {
        let Ok(client) = reqwest::Client::builder()
            .connect_timeout(CONNECT_TIMEOUT)
            .timeout(REQUEST_TIMEOUT)
            .redirect(reqwest::redirect::Policy::limited(3))
            .build()
        else {
            return FetchOutcome::Offline;
        };
        // Privacy invariant: send NO version, OS, arch, hostname, cookie, or token.
        let resp = match client
            .get(url)
            .header(reqwest::header::USER_AGENT, "magpie-rust-update-check")
            .header(reqwest::header::ACCEPT, "application/vnd.github+json")
            .send()
            .await
        {
            Ok(resp) => resp,
            Err(_) => return FetchOutcome::Offline,
        };
        let status = resp.status();
        if status.as_u16() == 429 || status.as_u16() == 403 {
            let backoff_until_unix_s = parse_backoff_secs(resp.headers(), now);
            return FetchOutcome::RateLimited {
                backoff_until_unix_s,
            };
        }
        if !status.is_success() {
            return FetchOutcome::Offline;
        }
        let Ok(bytes) = resp.bytes().await else {
            return FetchOutcome::Offline;
        };
        if bytes.len() > 262_144 {
            return FetchOutcome::Offline;
        }
        let Ok(doc) = serde_json::from_slice::<Value>(&bytes) else {
            return FetchOutcome::Offline;
        };
        if doc["draft"].as_bool() == Some(true) || doc["prerelease"].as_bool() == Some(true) {
            return FetchOutcome::NoStableRelease;
        }
        let Some(tag) = doc["tag_name"].as_str() else {
            return FetchOutcome::NoStableRelease;
        };
        let Some(ver) = SemVer::parse(tag).filter(SemVer::is_stable) else {
            return FetchOutcome::NoStableRelease;
        };
        let normalized = ver.normalized();
        let release_url = sanitize_release_url(doc["html_url"].as_str(), Some(&normalized));
        FetchOutcome::Stable {
            version: normalized,
            release_url,
        }
    })
}

fn build_report(
    state: &UpdateState,
    current: &str,
    status: CheckStatus,
    cached: bool,
    surface: Surface,
    now: u64,
) -> UpdateReport {
    let latest_version = state
        .latest_version
        .as_deref()
        .and_then(SemVer::parse)
        .filter(SemVer::is_stable)
        .map(|v| v.normalized());
    let update_available = latest_version
        .as_deref()
        .is_some_and(|latest| is_newer_stable(current, latest));
    let effective_status = if matches!(status, CheckStatus::UpdateAvailable | CheckStatus::UpToDate)
    {
        if update_available {
            CheckStatus::UpdateAvailable
        } else {
            CheckStatus::UpToDate
        }
    } else {
        status
    };
    let release_url = sanitize_release_url(state.release_url.as_deref(), latest_version.as_deref());
    let exe = effective_exe_path();
    let method = detect_install_method(exe.as_deref(), surface);
    let cmd = upgrade_command(method, latest_version.as_deref(), &release_url);
    let retry_after_unix_s =
        (state.backoff_until_unix_s > now).then_some(state.backoff_until_unix_s);
    UpdateReport {
        current_version: current.to_owned(),
        latest_version,
        update_available,
        status: effective_status,
        cached,
        auto_check: state.auto_check && !env_disabled(),
        skipped_version: state.skipped_version.clone(),
        dismissed_version: state.dismissed_version.clone(),
        release_url,
        install_method: method.to_owned(),
        upgrade_command: cmd,
        checked_at_unix_s: state.last_checked_unix_s,
        retry_after_unix_s,
    }
}

pub fn check(cached_only: bool, surface: Surface) -> UpdateReport {
    let now = now_unix_s();
    let current = current_version();
    let mut state = load_state();

    if cached_only {
        if !state.auto_check || env_disabled() {
            return build_report(&state, &current, CheckStatus::Disabled, true, surface, now);
        }
        if state.backoff_until_unix_s > now {
            return build_report(
                &state,
                &current,
                CheckStatus::RateLimited,
                true,
                surface,
                now,
            );
        }
        let fresh = state.last_checked_unix_s > 0
            && now.saturating_sub(state.last_checked_unix_s) < AUTO_CHECK_INTERVAL_SECS;
        if fresh {
            return build_report(&state, &current, CheckStatus::UpToDate, true, surface, now);
        }
    }

    let outcome = fetch_latest_stable(now);
    let status = match outcome {
        FetchOutcome::Stable {
            version,
            release_url,
        } => {
            state.last_checked_unix_s = now;
            state.backoff_until_unix_s = 0;
            state.latest_version = Some(version);
            state.release_url = Some(release_url);
            let _ = save_state(&state);
            CheckStatus::UpToDate
        }
        FetchOutcome::NoStableRelease => {
            state.last_checked_unix_s = now;
            state.backoff_until_unix_s = 0;
            let _ = save_state(&state);
            CheckStatus::UpToDate
        }
        FetchOutcome::RateLimited {
            backoff_until_unix_s,
        } => {
            state.backoff_until_unix_s = backoff_until_unix_s;
            let _ = save_state(&state);
            CheckStatus::RateLimited
        }
        FetchOutcome::Offline => CheckStatus::Offline,
    };

    build_report(&state, &current, status, false, surface, now)
}

pub fn run(args: UpdateArgs) -> Result<(), String> {
    if args.refresh_cache {
        if !env_disabled() {
            let state = load_state();
            let now = now_unix_s();
            let due = state.auto_check
                && now >= state.backoff_until_unix_s
                && now.saturating_sub(state.last_checked_unix_s) >= AUTO_CHECK_INTERVAL_SECS;
            if due {
                let _ = check(false, Surface::Cli);
            }
        }
        return Ok(());
    }

    let mut state = load_state();
    let mut mutated = false;
    if let Some(toggle) = args.auto {
        state.auto_check = toggle == ToggleState::On;
        mutated = true;
    }
    if let Some(ref raw) = args.skip {
        let Some(ver) = SemVer::parse(raw).filter(SemVer::is_stable) else {
            return Err(format!(
                "invalid version '{raw}': expected a stable version such as 0.9.3"
            ));
        };
        state.skipped_version = Some(ver.normalized());
        mutated = true;
    }
    if let Some(ref raw) = args.dismiss {
        let Some(ver) = SemVer::parse(raw).filter(SemVer::is_stable) else {
            return Err(format!(
                "invalid version '{raw}': expected a stable version such as 0.9.3"
            ));
        };
        state.dismissed_version = Some(ver.normalized());
        mutated = true;
    }
    if args.clear_skip {
        state.skipped_version = None;
        state.dismissed_version = None;
        mutated = true;
    }
    if mutated {
        save_state(&state)?;
        let report = build_report(
            &state,
            &current_version(),
            if state.auto_check && !env_disabled() {
                CheckStatus::UpToDate
            } else {
                CheckStatus::Disabled
            },
            true,
            args.surface,
            now_unix_s(),
        );
        if args.json {
            println!(
                "{}",
                serde_json::to_string(&report).map_err(|e| e.to_string())?
            );
        } else {
            if let Some(toggle) = args.auto {
                println!(
                    "Automatic update checks: {}",
                    if toggle == ToggleState::On {
                        "ON (stable releases, once every 24 h, no user data sent)"
                    } else {
                        "OFF"
                    }
                );
            }
            if let Some(v) = &args.skip {
                println!(
                    "Skipped update reminders for v{}.",
                    SemVer::parse(v).unwrap().normalized()
                );
            }
            if args.clear_skip {
                println!("Cleared skipped update version.");
            }
        }
        return Ok(());
    }

    let report = if args.offline {
        let now = now_unix_s();
        let status = if state.latest_version.is_some() {
            CheckStatus::UpToDate
        } else {
            CheckStatus::Offline
        };
        build_report(&state, &current_version(), status, true, args.surface, now)
    } else {
        check(args.cached && !args.check, args.surface)
    };
    if args.json {
        println!(
            "{}",
            serde_json::to_string(&report).map_err(|e| e.to_string())?
        );
        return Ok(());
    }

    println!("Magpie-Rust Update Check");
    println!("  Current version: v{}", report.current_version);
    println!("  Install channel: {}", report.install_method);
    match report.status {
        CheckStatus::UpdateAvailable => {
            let latest = report.latest_version.as_deref().unwrap_or("unknown");
            println!("  Latest stable:   v{latest} (update available)");
            println!("\nUpgrade (configuration in ~/.config/magpie-rust is preserved):");
            println!("  {}", report.upgrade_command);
            println!("  Release notes & checksums: {}", report.release_url);
            println!(
                "\nSilence reminders: `magpie-rust update --skip {latest}` or `magpie-rust update --auto off`."
            );
        }
        CheckStatus::UpToDate => {
            if let Some(latest) = &report.latest_version {
                println!("  Latest stable:   v{latest}");
            }
            println!("  Status:          Up to date (no newer stable release found).");
        }
        CheckStatus::RateLimited => {
            println!("  Status:          Rate limited by GitHub API; backing off automatically.");
            println!("  Releases:        {}", report.release_url);
        }
        CheckStatus::Offline => {
            println!("  Status:          Offline or update server unreachable (non-blocking).");
            println!("  Releases:        {}", report.release_url);
        }
        CheckStatus::Disabled => {
            println!("  Status:          Automatic update checks are disabled.");
            println!(
                "  Tip:             Run `magpie-rust update` without `--cached` to check manually."
            );
        }
    }
    Ok(())
}

/// Non-intrusive CLI reminder for interactive human commands only.
///
/// Guarantees:
/// - Writes only to `stderr`, never `stdout`.
/// - No-op when `stdout` or `stderr` is not a TTY (pipes/scripts/redirection).
/// - No-op in CI (`CI` set) or when opted out (`MAGPIE_RUST_NO_UPDATE_CHECK` or `auto_check=false`).
/// - Never blocks on network: reads local cache in 0 ms and spawns a detached
///   background refresh if the 24 h cache is stale.
pub fn maybe_notify_cli_stderr() {
    if env_disabled() || ci_env_active() {
        return;
    }
    let interactive = io::stdout().is_terminal() && io::stderr().is_terminal();
    let force_for_test = env::var("MAGPIE_RUST_TEST_FORCE_TTY").as_deref() == Ok("1");
    if !interactive && !force_for_test {
        return;
    }
    let state = load_state();
    if !state.auto_check {
        return;
    }
    let now = now_unix_s();
    let current = current_version();

    if let Some(latest) = state
        .latest_version
        .as_deref()
        .and_then(SemVer::parse)
        .filter(SemVer::is_stable)
        .map(|v| v.normalized())
        && is_newer_stable(&current, &latest)
        && state.skipped_version.as_deref() != Some(latest.as_str())
    {
        let exe = effective_exe_path();
        let method = detect_install_method(exe.as_deref(), Surface::Cli);
        let release_url = sanitize_release_url(state.release_url.as_deref(), Some(&latest));
        let cmd = upgrade_command(method, Some(&latest), &release_url);
        let mut err = io::stderr().lock();
        let _ = writeln!(
            err,
            "\nUpdate available: v{current} -> v{latest}\n  Upgrade ({method}): {cmd}\n  Release: {release_url}  (silence: `magpie-rust update --skip {latest}` or `--auto off`)"
        );
    }

    let due = now >= state.backoff_until_unix_s
        && now.saturating_sub(state.last_checked_unix_s) >= AUTO_CHECK_INTERVAL_SECS;
    if due && env::var("MAGPIE_RUST_TEST_NO_BG_REFRESH").as_deref() != Ok("1") {
        spawn_background_refresh();
    }
}

fn spawn_background_refresh() {
    let Ok(exe) = env::current_exe() else {
        return;
    };
    let mut cmd = Command::new(exe);
    cmd.args(["update", "--refresh-cache"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        cmd.process_group(0);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    let _ = cmd.spawn();
}

/// Public summary JSON helper for tests and diagnostics.
#[allow(dead_code)]
pub fn state_json(state: &UpdateState) -> Value {
    json!(state)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semver_ordering_and_stable_filtering() {
        assert!(is_newer_stable("0.9.2", "0.9.3"));
        assert!(is_newer_stable("0.9.2", "v0.10.0"));
        assert!(is_newer_stable("0.9.2", "1.0.0"));
        assert!(is_newer_stable("0.9.3-rc.1", "0.9.3"));
        // Same version or older -> false
        assert!(!is_newer_stable("0.9.2", "0.9.2"));
        assert!(!is_newer_stable("0.9.3", "0.9.2"));
        assert!(!is_newer_stable("0.9.3-rc.1", "0.9.2"));
        // Pre-releases are NEVER offered as updates
        assert!(!is_newer_stable("0.9.2", "0.9.3-rc.1"));
        assert!(!is_newer_stable("0.9.2", "v1.0.0-alpha.1"));
        // Malformed strings rejected
        assert!(!is_newer_stable("0.9.2", "v0.9"));
        assert!(!is_newer_stable("0.9.2", "v0.09.3"));
        assert!(!is_newer_stable("0.9.2", "not-a-version"));
    }

    #[test]
    fn release_url_validation_rejects_untrusted_hosts() {
        assert_eq!(
            sanitize_release_url(
                Some("https://github.com/wnzai/magpie-rust/releases/tag/v0.9.3"),
                Some("0.9.3")
            ),
            "https://github.com/wnzai/magpie-rust/releases/tag/v0.9.3"
        );
        assert_eq!(
            sanitize_release_url(Some("https://evil.example/payload"), Some("0.9.3")),
            "https://github.com/wnzai/magpie-rust/releases/tag/v0.9.3"
        );
        assert_eq!(
            sanitize_release_url(Some("javascript:alert(1)"), None),
            "https://github.com/wnzai/magpie-rust/releases/latest"
        );
    }

    #[test]
    fn install_method_detection_maps_to_non_silent_commands() {
        let brew = detect_install_method(
            Some(Path::new(
                "/opt/homebrew/Cellar/magpie-rust/0.9.2/bin/magpie-rust",
            )),
            Surface::Cli,
        );
        assert_eq!(brew, "homebrew");
        assert!(
            upgrade_command(
                brew,
                Some("0.9.3"),
                "https://github.com/wnzai/magpie-rust/releases/tag/v0.9.3"
            )
            .contains("brew upgrade wnzai/tap/magpie-rust")
        );

        let cargo = detect_install_method(
            Some(Path::new("/Users/dev/.cargo/bin/magpie-rust")),
            Surface::Cli,
        );
        assert_eq!(cargo, "cargo");
        assert!(
            upgrade_command(
                cargo,
                Some("0.9.3"),
                "https://github.com/wnzai/magpie-rust/releases/tag/v0.9.3"
            )
            .contains("cargo install")
        );

        let script = detect_install_method(
            Some(Path::new("/Users/dev/.local/bin/magpie-rust")),
            Surface::Cli,
        );
        if cfg!(windows) {
            assert_eq!(script, "windows-zip");
        } else {
            assert_eq!(script, "install-script");
            assert!(
                upgrade_command(
                    script,
                    Some("0.9.3"),
                    "https://github.com/wnzai/magpie-rust/releases/tag/v0.9.3"
                )
                .contains("install.sh")
            );
        }
    }
}
