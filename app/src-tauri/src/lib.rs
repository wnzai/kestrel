//! Magpie-Rust Desktop: a Tauri shell that starts and stops the bundled `magpie-rust`
//! gateway, writes its config, and shows `/api/status`.

pub mod config;
pub mod gateway;

use std::{collections::BTreeMap, path::PathBuf};

use gateway::{Gateway, GatewayState};
use serde_json::{Value, json};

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
async fn stop_gateway(gateway: tauri::State<'_, Gateway>) -> Result<GatewayState, String> {
    let path = config_path()?;
    Ok(gateway.stop_with_config(&gateway::magpie_binary(), &path))
}

#[tauri::command]
async fn gateway_status(gateway: tauri::State<'_, Gateway>) -> Result<Option<Value>, String> {
    let path = config_path()?;
    gateway.status_with_config(&path)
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
        .setup(|app| {
            use tauri::{Manager, menu::MenuBuilder, tray::TrayIconBuilder};
            let menu = MenuBuilder::new(app)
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
            let tray = TrayIconBuilder::new().icon_templated(tauri::image::Image::from_bytes(
                include_bytes!("../icons/tray-template@2x.png"),
            )?);
            #[cfg(not(target_os = "macos"))]
            let tray = TrayIconBuilder::new().icon(tauri::image::Image::from_bytes(
                include_bytes!("../icons/32x32.png"),
            )?);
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
                                    }
                                } else {
                                    if let Ok(path) = config_path() {
                                        gateway.stop_with_config(&gateway::magpie_binary(), &path);
                                    } else {
                                        gateway.stop();
                                    }
                                }
                            });
                        }
                        "quit" => app.exit(0),
                        "show" | "routes" | "updates" => {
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
