use std::sync::atomic::{AtomicBool, AtomicU64};
use std::sync::{Mutex, RwLock};
use std::time::Instant;

use serde::Serialize;

use crate::db;
use crate::settings::Settings;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WindowSnapshot {
    pub panel_visible: bool,
    pub panel_ready: bool,
    pub pinned: bool,
    pub always_on_top: bool,
    pub animating: bool,
    pub dock_side: String,
    pub edge_hover: bool,
}

#[derive(Debug, Default)]
pub struct RuntimeState {
    pub panel_visible: bool,
    pub panel_ready: bool,
    pub pending_show: bool,
    pub animating: bool,
    pub pinned: bool,
    pub always_on_top: bool,
    pub dragging_until: Option<Instant>,
    pub interacting_until: Option<Instant>,
    pub hover_inside: bool,
    pub hide_deadline: Option<Instant>,
    pub suppress_edge_until_leave: bool,
    pub last_hide: Option<Instant>,
}

pub struct AppState {
    pub settings: RwLock<Settings>,
    pub runtime: Mutex<RuntimeState>,
    pub animation_generation: AtomicU64,
    pub ai_request_id: AtomicU64,
    pub ai_cancel: AtomicBool,
    pub db: Mutex<Option<rusqlite::Connection>>,
}

impl AppState {
    pub fn new(db: Option<rusqlite::Connection>) -> Self {
        let settings = db
            .as_ref()
            .and_then(db::load_settings)
            .unwrap_or_default()
            .sanitized();
        let pinned = settings.pinned;
        let always_on_top = settings.always_on_top;
        let mut runtime = RuntimeState::default();
        runtime.pinned = pinned;
        runtime.always_on_top = always_on_top;
        runtime.panel_ready = false;
        #[cfg(debug_assertions)]
        {
            // Development convenience: keep the panel on screen while inspecting
            // windows and edge behavior. Set PROMPTFLOAT_DEV_UNPINNED=1 to test
            // auto-hide. Release builds still start hidden/unpinned.
            if std::env::var_os("PROMPTFLOAT_DEV_UNPINNED").is_none() {
                runtime.pinned = true;
            }
        }

        Self {
            settings: RwLock::new(settings),
            runtime: Mutex::new(runtime),
            animation_generation: AtomicU64::new(0),
            ai_request_id: AtomicU64::new(0),
            ai_cancel: AtomicBool::new(false),
            db: Mutex::new(db),
        }
    }

    pub fn window_snapshot(&self) -> WindowSnapshot {
        let runtime = self.runtime.lock().unwrap();
        let settings = self.settings.read().unwrap();
        WindowSnapshot {
            panel_visible: runtime.panel_visible,
            panel_ready: runtime.panel_ready,
            pinned: runtime.pinned,
            always_on_top: runtime.always_on_top,
            animating: runtime.animating,
            dock_side: settings.dock_side.as_str().to_string(),
            edge_hover: runtime.hover_inside,
        }
    }
}