use serde::Serialize;
use tauri::{AppHandle, Manager};

use crate::monitors;
use crate::settings::Settings;
use crate::state::WindowSnapshot;
use crate::windows;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub name: &'static str,
    pub version: &'static str,
    pub platform: &'static str,
    pub arch: &'static str,
    pub tauri_version: &'static str,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MonitorInfo {
    pub left: i32,
    pub top: i32,
    pub width: i32,
    pub height: i32,
    pub scale_factor: f64,
    pub primary: bool,
}

#[tauri::command]
pub fn app_info() -> AppInfo {
    AppInfo {
        name: "PromptFloat",
        version: env!("CARGO_PKG_VERSION"),
        platform: std::env::consts::OS,
        arch: std::env::consts::ARCH,
        tauri_version: "Tauri 2",
    }
}

#[tauri::command]
pub fn get_window_state(app: AppHandle) -> WindowSnapshot {
    windows::snapshot(&app)
}

#[tauri::command]
pub fn panel_ready(app: AppHandle) {
    windows::on_panel_ready(&app);
}

#[tauri::command]
pub fn show_panel(app: AppHandle, force: Option<bool>) {
    windows::show_panel(&app, force.unwrap_or(true));
}

#[tauri::command]
pub fn hide_panel(app: AppHandle, force: Option<bool>) {
    windows::hide_panel(&app, force.unwrap_or(true));
}

#[tauri::command]
pub fn toggle_panel(app: AppHandle, force: Option<bool>) {
    windows::toggle_panel(&app, force.unwrap_or(true));
}

#[tauri::command]
pub fn edge_hover(app: AppHandle) {
    windows::show_panel(&app, false);
}

#[tauri::command]
pub fn set_pinned(app: AppHandle, pinned: bool) {
    windows::set_pinned(&app, pinned);
}

#[tauri::command]
pub fn set_always_on_top(app: AppHandle, enabled: bool) {
    windows::set_always_on_top(&app, enabled);
}

#[tauri::command]
pub fn set_interaction(app: AppHandle, kind: String) {
    windows::set_interaction(&app, &kind);
}

#[tauri::command]
pub fn start_dragging(app: AppHandle) {
    windows::start_dragging(&app);
}

#[tauri::command]
pub fn get_settings(app: AppHandle) -> Settings {
    app.state::<crate::state::AppState>()
        .settings
        .read()
        .unwrap()
        .clone()
}

#[tauri::command]
pub fn get_monitors(app: AppHandle) -> Vec<MonitorInfo> {
    monitors::work_areas(&app)
        .into_iter()
        .map(|area| MonitorInfo {
            left: area.left,
            top: area.top,
            width: area.width(),
            height: area.height(),
            scale_factor: area.scale_factor,
            primary: area.primary,
        })
        .collect()
}

#[tauri::command]
pub fn save_settings(app: AppHandle, settings: Settings) -> Settings {
    let settings = settings.sanitized();
    {
        let state = app.state::<crate::state::AppState>();
        {
            let mut current = state.settings.write().unwrap();
            *current = settings.clone();
        }
        {
            let mut runtime = state.runtime.lock().unwrap();
            runtime.pinned = settings.pinned;
            runtime.always_on_top = settings.always_on_top;
        }
    }
    windows::set_always_on_top(&app, settings.always_on_top);
    if let Err(error) = crate::system::apply_shortcut(&app, &settings.global_shortcut) {
        eprintln!("PromptFloat: failed to apply global shortcut: {error}");
    }
    windows::reposition_panel(&app);
    windows::broadcast_state(&app);
    if let Ok(guard) = app
        .state::<crate::state::AppState>()
        .db
        .lock()
    {
        if let Some(conn) = guard.as_ref() {
            if let Err(error) = crate::db::save_settings(conn, &settings) {
                eprintln!("PromptFloat: failed to persist settings: {error}");
            }
        }
    }
    settings
}
#[tauri::command]
pub fn list_documents(app: AppHandle) -> Result<Vec<crate::db::DocumentSummary>, String> {
    let state = app.state::<crate::state::AppState>();
    let guard = state.db.lock().map_err(|_| "database lock poisoned".to_string())?;
    let conn = guard.as_ref().ok_or_else(|| "database unavailable".to_string())?;
    crate::db::list_documents(conn).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn get_document(app: AppHandle, id: String) -> Result<Option<crate::db::DocumentRecord>, String> {
    let state = app.state::<crate::state::AppState>();
    let guard = state.db.lock().map_err(|_| "database lock poisoned".to_string())?;
    let conn = guard.as_ref().ok_or_else(|| "database unavailable".to_string())?;
    crate::db::get_document(conn, &id).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn create_document(app: AppHandle, title: String) -> Result<crate::db::DocumentRecord, String> {
    let state = app.state::<crate::state::AppState>();
    let guard = state.db.lock().map_err(|_| "database lock poisoned".to_string())?;
    let conn = guard.as_ref().ok_or_else(|| "database unavailable".to_string())?;
    crate::db::create_document(conn, &title).map_err(|error| error.to_string())
}

#[tauri::command(rename_all = "camelCase")]
pub fn save_document(
    app: AppHandle,
    id: String,
    title: String,
    content_json: String,
    content_text: String,
    markdown: String,
) -> Result<(), String> {
    let state = app.state::<crate::state::AppState>();
    let guard = state.db.lock().map_err(|_| "database lock poisoned".to_string())?;
    let conn = guard.as_ref().ok_or_else(|| "database unavailable".to_string())?;
    crate::db::save_document(conn, &id, &title, &content_json, &content_text, &markdown)
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn delete_document(app: AppHandle, id: String) -> Result<(), String> {
    let state = app.state::<crate::state::AppState>();
    let guard = state.db.lock().map_err(|_| "database lock poisoned".to_string())?;
    let conn = guard.as_ref().ok_or_else(|| "database unavailable".to_string())?;
    crate::db::delete_document(conn, &id).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn is_portable() -> bool {
    std::env::var_os("PROMPTFLOAT_PORTABLE_DIR").is_some()
}

#[tauri::command]
pub fn get_autostart(app: AppHandle) -> bool {
    crate::system::autostart_enabled(&app)
}

#[tauri::command]
pub fn set_autostart(app: AppHandle, enabled: bool) -> Result<(), String> {
    if std::env::var_os("PROMPTFLOAT_PORTABLE_DIR").is_some() {
        return Err("绿色版不写入开机启动项；请使用快捷方式或手动启动".to_string());
    }
    crate::system::set_autostart(&app, enabled)
}
