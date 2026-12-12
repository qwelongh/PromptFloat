use tauri::{
    menu::{MenuBuilder, MenuItemBuilder},
    tray::TrayIconBuilder,
    AppHandle, Emitter, Manager,
};

use crate::windows;

pub fn setup_tray(app: &AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    let open = MenuItemBuilder::with_id("open", "打开 PromptFloat").build(app)?;
    let hide = MenuItemBuilder::with_id("hide", "隐藏 PromptFloat").build(app)?;
    let settings = MenuItemBuilder::with_id("settings", "设置").build(app)?;
    let quit = MenuItemBuilder::with_id("quit", "退出").build(app)?;
    let menu = MenuBuilder::new(app)
        .items(&[&open, &hide, &settings])
        .separator()
        .item(&quit)
        .build()?;

    let mut builder = TrayIconBuilder::with_id("promptfloat")
        .menu(&menu)
        .show_menu_on_left_click(true)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "open" => windows::show_panel(app, true),
            "hide" => windows::hide_panel(app, true),
            "settings" => {
                windows::show_panel(app, true);
                let _ = app.emit_to("panel", "open-settings", ());
            }
            "quit" => app.exit(0),
            _ => {}
        });

    let icon = app.default_window_icon().cloned().or_else(|| {
        tauri::image::Image::from_bytes(include_bytes!("../icons/icon.png")).ok()
    });
    if let Some(icon) = icon {
        builder = builder.icon(icon);
    }

    builder.build(app)?;
    Ok(())
}

pub fn setup_shortcut(app: &AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    let shortcut = app
        .state::<crate::state::AppState>()
        .settings
        .read()
        .unwrap()
        .global_shortcut
        .clone();
    if let Err(error) = apply_shortcut(app, &shortcut) {
        eprintln!("PromptFloat: global shortcut registration failed: {error}");
    }
    Ok(())
}

pub fn apply_shortcut(app: &AppHandle, shortcut: &str) -> Result<(), String> {
    use tauri_plugin_global_shortcut::GlobalShortcutExt;
    app.global_shortcut()
        .unregister_all()
        .map_err(|error| error.to_string())?;
    if shortcut.trim().is_empty() {
        return Ok(());
    }
    app.global_shortcut()
        .register(shortcut.trim())
        .map_err(|error| error.to_string())
}

pub fn autostart_enabled(app: &AppHandle) -> bool {
    use tauri_plugin_autostart::ManagerExt;
    app.autolaunch().is_enabled().unwrap_or(false)
}

pub fn set_autostart(app: &AppHandle, enabled: bool) -> Result<(), String> {
    use tauri_plugin_autostart::ManagerExt;
    if enabled {
        app.autolaunch()
            .enable()
            .map_err(|error| error.to_string())
    } else {
        app.autolaunch()
            .disable()
            .map_err(|error| error.to_string())
    }
}