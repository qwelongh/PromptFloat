#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod ai;
mod commands;
mod credentials;
mod db;
mod monitors;
mod settings;
mod state;
mod system;
mod tools;
mod windows;

use std::fs;
use std::path::PathBuf;

use tauri::Manager;

use state::AppState;

fn portable_data_root() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?;
    if dir.join("portable.mode").is_file() {
        Some(dir.join("data"))
    } else {
        None
    }
}

fn ensure_portable_env() {
    if let Some(root) = portable_data_root() {
        let _ = fs::create_dir_all(&root);
        let webview = root.join("webview2");
        let _ = fs::create_dir_all(&webview);
        std::env::set_var("PROMPTFLOAT_PORTABLE_DIR", &root);
        std::env::set_var("PROMPTFLOAT_DATA_DIR", &root);
        std::env::set_var("PROMPTFLOAT_WEBVIEW_DATA_DIR", &webview);
    }
}

fn ensure_webview_data_dir() {
    let base = std::env::var_os("PROMPTFLOAT_WEBVIEW_DATA_DIR")
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("LOCALAPPDATA")
                .map(PathBuf::from)
                .map(|root| root.join("PromptFloat").join("WebView2"))
        })
        .unwrap_or_else(|| std::env::temp_dir().join("PromptFloat").join("WebView2"));
    if fs::create_dir_all(&base).is_ok()
        && std::env::var_os("WEBVIEW2_USER_DATA_FOLDER").is_none()
    {
        std::env::set_var("WEBVIEW2_USER_DATA_FOLDER", &base);
    }
}

fn main() {
    ensure_portable_env();
    ensure_webview_data_dir();
    let database = match db::open() {
        Ok(connection) => Some(connection),
        Err(error) => {
            eprintln!("PromptFloat: failed to open local database: {error}");
            None
        }
    };
    let state = AppState::new(database);

    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _argv, _cwd| {
            windows::show_panel(app, true);
        }))
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            None,
        ))
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _shortcut, event| {
                    if event.state == tauri_plugin_global_shortcut::ShortcutState::Pressed {
                        windows::toggle_panel(app, true);
                    }
                })
                .build(),
        )
        .manage(state)
        .invoke_handler(tauri::generate_handler![
            commands::app_info,
            commands::get_window_state,
            commands::panel_ready,
            commands::show_panel,
            commands::hide_panel,
            commands::toggle_panel,
            commands::edge_hover,
            commands::set_pinned,
            commands::set_always_on_top,
            commands::set_interaction,
            commands::start_dragging,
            commands::get_settings,
            commands::get_monitors,
            commands::save_settings,
            commands::is_portable,
            commands::get_autostart,
            commands::set_autostart,
            commands::list_documents,
            commands::get_document,
            commands::create_document,
            commands::save_document,
            commands::delete_document,
            ai::save_api_key,
            ai::has_api_key,
            ai::delete_api_key,
            ai::test_ai_connection,
            ai::start_ai_chat,
            ai::stop_ai_chat,
            tools::get_time_info,
            tools::get_weather,
        ])
        .setup(|app| {
            let handle = app.handle().clone();
            if let Some(panel) = app.get_webview_window("panel") {
                windows::hide_from_taskbar(&panel);
                let always_on_top = app
                    .state::<AppState>()
                    .settings
                    .read()
                    .unwrap()
                    .always_on_top;
                let _ = panel.set_always_on_top(always_on_top);
            }
            if let Err(error) = windows::create_edge_windows(&handle) {
                eprintln!("PromptFloat: failed to create edge windows: {error}");
            }
            windows::start_monitor_loop(handle.clone());
            if let Err(error) = system::setup_tray(&handle) {
                return Err(error);
            }
            if let Err(error) = system::setup_shortcut(&handle) {
                return Err(error);
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                if window.label() == "panel" {
                    api.prevent_close();
                    let app = window.app_handle().clone();
                    windows::hide_panel(&app, true);
                }
            }
        })
        .run(tauri::generate_context!())
        .expect("failed to run PromptFloat");
}