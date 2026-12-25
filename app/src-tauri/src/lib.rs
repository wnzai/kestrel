//! Magpie-Rust Desktop: a Tauri shell that starts and stops the bundled `magpie-rust`
//! gateway, writes its config, and shows `/api/status`.

pub mod config;
pub mod gateway;

use std::{collections::BTreeMap, path::PathBuf, sync::Mutex, time::Duration};

use gateway::{Gateway, GatewayState};
use serde_json::{Value, json};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TraySummary {
    pub menu_text: String,
    pub title: String,
    pub tooltip: String,
}

fn format_usd_compact(cost: f64) -> String {
    if cost <= 0.0 {
        "$0.00".to_owned()
    } else if cost < 0.01 {
        format!("${cost:.4}")
    } else {
        format!("${cost:.2}")
    }
}

fn format_tokens_compact(n: u64) -> String {
    if n >= 1_000_000 {
        format!("{:.2}M", n as f64 / 1_000_000.0)
    } else if n >= 1_000 {
        format!("{:.1}k", n as f64 / 1_000.0)
    } else {
        n.to_string()
    }
}

/// Builds concise, zero-secret system tray menu text, macOS menu bar title, and tooltip
/// from the live `/api/status` payload so users can see spend and quota risk at a glance.
pub fn format_tray_summary(status: Option<&Value>) -> TraySummary {
    let Some(st) = status else {
        return TraySummary {
            menu_text: "Gateway stopped · 网关已停止".to_owned(),
            title: String::new(),
            tooltip: "Magpie-Rust — Stopped".to_owned(),
        };
    };

    let today = st
        .get("usage_windows")
        .and_then(|w| w.get("today"))
        .or_else(|| st.get("usage_ledger").and_then(|l| l.get("totals")));
    let today_cost = today.and_then(|t| t["cost_usd"].as_f64()).unwrap_or(0.0);
    let today_tokens = today
        .map(|t| {
            t["input_tokens"]
                .as_u64()
                .unwrap_or(0)
                .saturating_add(t["output_tokens"].as_u64().unwrap_or(0))
        })
        .unwrap_or(0);

    let peak_alert = st
        .get("alerts")
        .and_then(Value::as_array)
        .and_then(|arr| arr.first());
    let peak_rl_pct = st
        .get("rate_limits")
        .and_then(Value::as_array)
        .and_then(|arr| {
            arr.iter()
                .filter_map(|w| w["used_percent"].as_f64())
                .max_by(f64::total_cmp)
        });

    let cost_str = format_usd_compact(today_cost);
    let tok_str = format_tokens_compact(today_tokens);

    if let Some(alert) = peak_alert {
        let pct = alert["used_percent"].as_f64().unwrap_or(0.0);
        let crit = alert["severity"].as_str() == Some("critical");
        let badge = if crit { "CRITICAL" } else { "WARN" };
        let menu_text = format!(
            "{} Today {cost_str} · {pct:.0}% quota ({badge})",
            if crit { "!" } else { "⚠" }
        );
        let title = if crit {
            format!("{cost_str} !{pct:.0}%")
        } else {
            format!("{cost_str} {pct:.0}%")
        };
        let tooltip = format!("Magpie-Rust — {menu_text}");
        return TraySummary {
            menu_text,
            title,
            tooltip,
        };
    }

    let menu_text = match peak_rl_pct {
        Some(pct) if pct > 0.0 => format!("Today {cost_str} · {tok_str} tok · peak {pct:.0}%"),
        _ => format!("Today {cost_str} · {tok_str} tok · OK"),
    };
    let title = if today_cost > 0.0 {
        cost_str
    } else {
        String::new()
    };
    let tooltip = format!("Magpie-Rust — {menu_text}");
    TraySummary {
        menu_text,
        title,
        tooltip,
    }
}

struct TrayTelemetry {
    summary_item: Mutex<Option<tauri::menu::MenuItem<tauri::Wry>>>,
}

impl Default for TrayTelemetry {
    fn default() -> Self {
        Self {
            summary_item: Mutex::new(None),
        }
    }
}

fn apply_tray_summary(app: &tauri::AppHandle, status: Option<&Value>) {
    use tauri::Manager;
    let summary = format_tray_summary(status);
    if let Some(telemetry) = app.try_state::<TrayTelemetry>()
        && let Ok(guard) = telemetry.summary_item.lock()
        && let Some(item) = guard.as_ref()
    {
        let _ = item.set_text(&summary.menu_text);
    }
    if let Some(tray) = app.tray_by_id("main-tray") {
        let _ = tray.set_tooltip(Some(summary.tooltip.as_str()));
        #[cfg(target_os = "macos")]
        {
            let title_opt = (!summary.title.is_empty()).then_some(summary.title.as_str());
            let _ = tray.set_title(title_opt);
        }
    }
}

fn config_path() -> Result<PathBuf, String> {
    config::config_path()
        .ok_or_else(|| "cannot find a config directory: set HOME or MAGPIE_RUST_CONFIG".into())
}

#[tauri::command]
fn load_setup() -> Result<config::Setup, String> {
    Ok(config::load(&config_path()?))
}

#[tauri::command]
fn save_setup(setup: config::SetupInput) -> Result<Value, String> {
    config::validate_listen(&setup.listen)?;
    let path = gateway::init(
        &gateway::magpie_binary(),
        &config_path()?,
        &setup.upstream,
        &setup.listen,
        &setup.model,
    )?;
    Ok(json!({"path": path}))
}

#[tauri::command]
async fn wiring(
    action: String,
    client: String,
    routes: Option<BTreeMap<String, String>>,
) -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let binary = gateway::magpie_binary();
        let path = config_path()?;
        if let Some(routes) = routes
            && action == "doctor"
        {
            return gateway::diagnose(&binary, &path, &routes);
        }
        gateway::wiring(&binary, &path, None, &action, &client)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
fn save_settings(
    settings: BTreeMap<String, u64>,
    routes: BTreeMap<String, String>,
) -> Result<(), String> {
    gateway::configure(&gateway::magpie_binary(), &config_path()?, &routes)?;
    config::save_settings(&config_path()?, &settings)
}

#[tauri::command]
async fn gateway_state(gateway: tauri::State<'_, Gateway>) -> Result<GatewayState, String> {
    let path = config_path()?;
    Ok(gateway.state_with_config(&path))
}

#[tauri::command]
async fn start_gateway(gateway: tauri::State<'_, Gateway>) -> Result<GatewayState, String> {
    Ok(gateway.start(&gateway::magpie_binary(), &config_path()?))
}

#[tauri::command]
async fn stop_gateway(
    app: tauri::AppHandle,
    gateway: tauri::State<'_, Gateway>,
) -> Result<GatewayState, String> {
    let path = config_path()?;
    let st = gateway.stop_with_config(&gateway::magpie_binary(), &path);
    apply_tray_summary(&app, None);
    Ok(st)
}

#[tauri::command]
async fn gateway_status(
    app: tauri::AppHandle,
    gateway: tauri::State<'_, Gateway>,
) -> Result<Option<Value>, String> {
    let path = config_path()?;
    let res = gateway.status_with_config(&path)?;
    apply_tray_summary(&app, res.as_ref());
    Ok(res)
}

#[tauri::command]
async fn gateway_quota(
    gateway: tauri::State<'_, Gateway>,
    window: Option<String>,
    format: Option<String>,
) -> Result<Option<String>, String> {
    let path = config_path()?;
    gateway.quota_with_config(
        &path,
        window.as_deref().unwrap_or("all"),
        format.as_deref().unwrap_or("json"),
    )
}

#[tauri::command]
async fn check_update(manual: bool) -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        gateway::check_update(&gateway::magpie_binary(), &config_path()?, manual)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn set_update_pref(
    action: String,
    version: Option<String>,
    enabled: Option<bool>,
) -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        gateway::set_update_pref(
            &gateway::magpie_binary(),
            &config_path()?,
            &action,
            version.as_deref(),
            enabled,
        )
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
fn open_release_url(url: String) -> Result<(), String> {
    gateway::open_release_url(&url)
}

pub fn run() {
    tauri::Builder::default()
        .manage(Gateway::default())
        .manage(TrayTelemetry::default())
        .setup(|app| {
            use tauri::{
                Manager,
                menu::{MenuBuilder, MenuItem},
                tray::TrayIconBuilder,
            };
            let summary_item = MenuItem::with_id(
                app,
                "telemetry",
                "Magpie-Rust · Starting…",
                true,
                None::<&str>,
            )?;
            if let Ok(mut slot) = app.state::<TrayTelemetry>().summary_item.lock() {
                *slot = Some(summary_item.clone());
            }
            let menu = MenuBuilder::new(app)
                .item(&summary_item)
                .separator()
                .text("show", "Status / 状态")
                .text("routes", "Switch upstream… / 切换上游")
                .text("updates", "Check for updates… / 检查更新")
                .separator()
                .text("pause", "Pause gateway / 暂停")
                .text("resume", "Start or resume / 启动或恢复")
                .separator()
                .text("quit", "Quit / 退出")
                .build()?;
            // Monochrome template icon on macOS so AppKit tints it for light/dark menu bars.
            #[cfg(target_os = "macos")]
            let tray = TrayIconBuilder::with_id("main-tray").icon_templated(
                tauri::image::Image::from_bytes(include_bytes!("../icons/tray-template@2x.png"))?,
            );
            #[cfg(not(target_os = "macos"))]
            let tray = TrayIconBuilder::with_id("main-tray").icon(
                tauri::image::Image::from_bytes(include_bytes!("../icons/32x32.png"))?,
            );
            tray.tooltip("Magpie-Rust")
                .menu(&menu)
                .on_menu_event(|app, event| {
                    let id = event.id().as_ref();
                    match id {
                        "pause" | "resume" => {
                            let app = app.clone();
                            let resume = id == "resume";
                            tauri::async_runtime::spawn_blocking(move || {
                                let gateway = app.state::<Gateway>();
                                if resume {
                                    if let Ok(path) = config_path() {
                                        gateway.start(&gateway::magpie_binary(), &path);
                                        let st = gateway.status_with_config(&path).ok().flatten();
                                        apply_tray_summary(&app, st.as_ref());
                                    }
                                } else {
                                    if let Ok(path) = config_path() {
                                        gateway.stop_with_config(&gateway::magpie_binary(), &path);
                                    } else {
                                        gateway.stop();
                                    }
                                    apply_tray_summary(&app, None);
                                }
                            });
                        }
                        "quit" => app.exit(0),
                        "telemetry" | "show" | "routes" | "updates" => {
                            if let Some(w) = app.get_webview_window("main") {
                                let _ = w.show();
                                let _ = w.unminimize();
                                let _ = w.set_focus();
                                let _ = w.eval(if id == "routes" {
                                    r#"document.querySelector('[data-tab="settings"]')?.click()"#
                                } else if id == "updates" {
                                    r#"document.querySelector('[data-tab="settings"]')?.click(); setTimeout(() => document.querySelector('[data-action="check-update"]')?.click(), 60);"#
                                } else {
                                    r#"document.querySelector('[data-tab="dashboard"]')?.click()"#
                                });
                            }
                        }
                        _ => {}
                    }
                })
                .build(app)?;

            // Lightweight background tray refresher so spend & 80%/90% alerts stay live
            // even while the main window is closed/hidden to the menu bar.
            let handle = app.handle().clone();
            std::thread::spawn(move || {
                loop {
                    if let Ok(path) = config_path() {
                        let st = handle
                            .state::<Gateway>()
                            .status_with_config(&path)
                            .ok()
                            .flatten();
                        apply_tray_summary(&handle, st.as_ref());
                    }
                    std::thread::sleep(Duration::from_secs(10));
                }
            });
            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event
                && window.hide().is_ok()
            {
                api.prevent_close();
            }
        })
        .invoke_handler(tauri::generate_handler![
            load_setup,
            save_setup,
            wiring,
            save_settings,
            gateway_state,
            start_gateway,
            stop_gateway,
            gateway_status,
            gateway_quota,
            check_update,
            set_update_pref,
            open_release_url
        ])
        .build(tauri::generate_context!())
        .expect("error while building Magpie-Rust Desktop")
        .run(|app, event| {
            if let tauri::RunEvent::Exit = event {
                use tauri::Manager;
                app.state::<Gateway>().stop();
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn formats_tray_summary_for_stopped_normal_warning_and_critical_states() {
        let stopped = format_tray_summary(None);
        assert!(stopped.menu_text.contains("stopped"));
        assert!(stopped.title.is_empty());

        let normal = format_tray_summary(Some(&json!({
            "usage_windows": {
                "today": { "cost_usd": 0.42, "input_tokens": 100000, "output_tokens": 25000 }
            },
            "rate_limits": [{ "used_percent": 45.0 }],
            "alerts": []
        })));
        assert_eq!(normal.title, "$0.42");
        assert!(normal.menu_text.contains("$0.42"));
        assert!(normal.menu_text.contains("125.0k"));
        assert!(normal.menu_text.contains("45%"));

        let warn = format_tray_summary(Some(&json!({
            "usage_windows": { "today": { "cost_usd": 1.85, "input_tokens": 50000, "output_tokens": 5000 } },
            "alerts": [{ "severity": "warning", "used_percent": 84.0 }]
        })));
        assert_eq!(warn.title, "$1.85 84%");
        assert!(warn.menu_text.contains("WARN"));

        let crit = format_tray_summary(Some(&json!({
            "usage_windows": { "today": { "cost_usd": 4.2, "input_tokens": 50000, "output_tokens": 5000 } },
            "alerts": [{ "severity": "critical", "used_percent": 93.0 }]
        })));
        assert_eq!(crit.title, "$4.20 !93%");
        assert!(crit.menu_text.contains("CRITICAL"));
    }
}
