use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use tauri::{
    AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, WebviewUrl,
    WebviewWindow, WebviewWindowBuilder,
};

use crate::monitors;
use crate::state::{AppState, WindowSnapshot};
use crate::settings::DockSide;

const PANEL_LABEL: &str = "panel";
const EDGE_PREFIX: &str = "edge-";

fn broadcast(app: &AppHandle, state: &AppState) {
    let snapshot = state.window_snapshot();
    let _ = app.emit("panel-state", snapshot);
}

pub fn broadcast_state(app: &AppHandle) {
    let state = app.state::<AppState>();
    broadcast(app, &state);
}

fn set_edge_windows_visible(app: &AppHandle, visible: bool) {
    let settings = app.state::<AppState>().settings.read().unwrap().clone();
    for (label, window) in app.webview_windows() {
        if !label.starts_with(EDGE_PREFIX) {
            continue;
        }
        if visible {
            let _ = window.show();
            if let (Ok(position), Ok(size)) = (window.outer_position(), window.outer_size()) {
                if let Some(area) = monitors::work_area_for_window_center(
                    app,
                    position,
                    size.width,
                    size.height,
                ) {
                    let physical_width = ((settings.trigger_width as f64) * area.scale_factor)
                        .round()
                        .max(4.0) as i32;
                    let x = match settings.dock_side {
                        DockSide::Right => area.right - physical_width,
                        DockSide::Left => area.left,
                    };
                    make_edge_popup(
                        &window,
                        x,
                        area.top,
                        physical_width,
                        area.height(),
                        settings.dock_side == DockSide::Left,
                    );
                }
            }
        } else {
            let _ = window.hide();
        }
    }
}

fn edge_window_position(area: &monitors::WorkArea, width: i32, side: DockSide) -> i32 {
    match side {
        DockSide::Right => area.right - width,
        DockSide::Left => area.left,
    }
}

pub fn create_edge_windows(app: &AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    let settings = app.state::<AppState>().settings.read().unwrap().clone();
    let trigger_width = settings.trigger_width.max(4) as i32;
    let areas = monitors::work_areas(app);

    for (index, area) in areas.iter().enumerate() {
        let label = format!("{EDGE_PREFIX}{index}");
        if let Some(existing) = app.get_webview_window(&label) {
            let _ = existing.close();
        }

        let physical_width = ((trigger_width as f64) * area.scale_factor).round().max(4.0) as i32;
        let x = edge_window_position(area, physical_width, settings.dock_side);
        let window = WebviewWindowBuilder::new(
            app,
            &label,
            WebviewUrl::App("index.html".into()),
        )
        .title("PromptFloat Edge")
        .decorations(false)
        .transparent(false)
        .resizable(false)
        .always_on_top(true)
        .focused(false)
        .visible(false)
        .shadow(false)
        .build()?;

        window.set_size(PhysicalSize::new(physical_width as u32, area.height() as u32))?;
        window.set_position(PhysicalPosition::new(x, area.top))?;
        hide_from_taskbar(&window);
        let _ = window.set_focusable(false);
        let _ = window.show();
        make_edge_popup(
            &window,
            x,
            area.top,
            physical_width,
            area.height(),
            settings.dock_side == DockSide::Left,
        );
    }

    Ok(())
}

fn panel_geometry(
    app: &AppHandle,
    area: &monitors::WorkArea,
) -> (i32, i32, i32, i32, i32) {
    let settings = app.state::<AppState>().settings.read().unwrap().clone();
    let scale = area.scale_factor.max(0.75);
    let margin = (10.0 * scale) as i32;

    let max_width = (area.width() - margin * 2).max(320);
    let max_height = (area.height() - margin * 2).max(260);
    let width = ((settings.panel_width * scale) as i32)
        .clamp(360, max_width);
    let height = ((settings.panel_height * scale) as i32)
        .clamp(280, max_height);

    let y = area.top + (area.height() - height) / 2;
    let visible_x = match settings.dock_side {
        DockSide::Right => area.right - width,
        DockSide::Left => area.left,
    };
    let hidden_x = match settings.dock_side {
        DockSide::Right => area.right,
        DockSide::Left => area.left - width,
    };
    (visible_x, hidden_x, y, width, height)
}

fn get_panel(app: &AppHandle) -> Option<WebviewWindow> {
    app.get_webview_window(PANEL_LABEL)
}

pub fn panel_bounds(panel: &WebviewWindow) -> Option<(i32, i32, u32, u32)> {
    let position = panel.outer_position().ok()?;
    let size = panel.outer_size().ok()?;
    Some((position.x, position.y, size.width, size.height))
}

fn animate_panel(
    app: AppHandle,
    window: WebviewWindow,
    from_x: i32,
    to_x: i32,
    y: i32,
    duration_ms: u64,
    generation: u64,
    show_after: bool,
) {
    std::thread::spawn(move || {
        let start = Instant::now();
        let duration_ms = duration_ms.max(1) as f64;

        loop {
            let state = app.state::<AppState>();
            if state.animation_generation.load(Ordering::SeqCst) != generation {
                return;
            }

            let elapsed = start.elapsed().as_secs_f64() * 1000.0;
            let t = (elapsed / duration_ms).clamp(0.0, 1.0);
            let eased = 1.0 - (1.0 - t).powi(3);
            let x = from_x + ((to_x - from_x) as f64 * eased).round() as i32;
            if let Err(_error) = window.set_position(PhysicalPosition::new(x, y)) {
            }

            if t >= 1.0 {
                break;
            }
            std::thread::sleep(Duration::from_millis(16));
        }

        let state = app.state::<AppState>();
        if state.animation_generation.load(Ordering::SeqCst) != generation {
            return;
        }

        {
            let mut runtime = state.runtime.lock().unwrap();
            runtime.animating = false;
            if show_after {
                runtime.panel_visible = true;
                runtime.hover_inside = false;
            } else {
                runtime.panel_visible = false;
                runtime.hover_inside = false;
                runtime.suppress_edge_until_leave = true;
                runtime.last_hide = Some(Instant::now());
            }
        }

        if show_after {
            let panel_for_main = window.clone();
            let _ = app.run_on_main_thread(move || {
                let _ = panel_for_main.set_focus();
            });
        } else {
            let window_for_main = window.clone();
            let app_for_main = app.clone();
            let _ = app.run_on_main_thread(move || {
                let _ = window_for_main.hide();
                set_edge_windows_visible(&app_for_main, true);
            });
        }
    });
}

pub fn show_panel(app: &AppHandle, force: bool) {
    let state = app.state::<AppState>();
    let settings = state.settings.read().unwrap().clone();

    {
        let mut runtime = state.runtime.lock().unwrap();
        if !runtime.panel_ready {
            runtime.pending_show = true;
            return;
        }
        if runtime.panel_visible || runtime.animating {
            return;
        }
        if !force {
            if runtime.suppress_edge_until_leave {
                return;
            }
            if let Some(last_hide) = runtime.last_hide {
                if last_hide.elapsed() < Duration::from_millis(420) {
                    return;
                }
            }
        }
        runtime.pending_show = false;
    }

    let area = monitors::cursor_work_area(app)
        .or_else(|| monitors::work_areas(app).into_iter().next());
    let Some(area) = area else {
        return;
    };

    let Some(panel) = get_panel(app) else {
        return;
    };

    let (visible_x, hidden_x, y, width, height) = panel_geometry(app, &area);
    let _ = panel.set_size(PhysicalSize::new(width as u32, height as u32));
    let _ = panel.set_position(PhysicalPosition::new(hidden_x, y));
    set_edge_windows_visible(app, false);
    let _ = panel.show();

    let generation = state.animation_generation.fetch_add(1, Ordering::SeqCst) + 1;
    {
        let mut runtime = state.runtime.lock().unwrap();
        runtime.animating = true;
        runtime.panel_visible = true;
        runtime.hide_deadline = None;
        runtime.suppress_edge_until_leave = false;
    }
    broadcast_state(app);

    if settings.animation_ms == 0 {
        let _ = panel.set_position(PhysicalPosition::new(visible_x, y));
        let mut runtime = state.runtime.lock().unwrap();
        runtime.animating = false;
        runtime.panel_visible = true;
        drop(runtime);
        let panel_main = panel.clone();
        let _ = app.run_on_main_thread(move || {
            let _ = panel_main.set_focus();
        });
        set_edge_windows_visible(app, false);
        broadcast_state(app);
        return;
    }
    animate_panel(
        app.clone(),
        panel,
        hidden_x,
        visible_x,
        y,
        settings.animation_ms,
        generation,
        true,
    );
}

pub fn hide_panel(app: &AppHandle, force: bool) {
    let state = app.state::<AppState>();
    let settings = state.settings.read().unwrap().clone();

    {
        let runtime = state.runtime.lock().unwrap();
        if !runtime.panel_visible && !runtime.animating {
            return;
        }
        if runtime.pinned && !force {
            return;
        }
    }

    let Some(panel) = get_panel(app) else {
        return;
    };
    let Some((current_x, current_y, width, height)) = panel_bounds(&panel) else {
        return;
    };

    let area = monitors::work_area_for_window_center(
        app,
        PhysicalPosition::new(current_x, current_y),
        width,
        height,
    )
    .or_else(|| monitors::cursor_work_area(app))
    .or_else(|| monitors::work_areas(app).into_iter().next());
    let Some(area) = area else {
        return;
    };

    let (_, hidden_x, _, _, _) = panel_geometry(app, &area);
    let generation = state.animation_generation.fetch_add(1, Ordering::SeqCst) + 1;
    {
        let mut runtime = state.runtime.lock().unwrap();
        runtime.animating = true;
        runtime.hide_deadline = None;
    }
    broadcast_state(app);

    if settings.animation_ms == 0 {
        let _ = panel.set_position(PhysicalPosition::new(hidden_x, current_y));
        let _ = panel.hide();
        let mut runtime = state.runtime.lock().unwrap();
        runtime.animating = false;
        runtime.panel_visible = false;
        runtime.suppress_edge_until_leave = true;
        runtime.last_hide = Some(Instant::now());
        runtime.hover_inside = false;
        drop(runtime);
        set_edge_windows_visible(app, true);
        broadcast_state(app);
        return;
    }

    animate_panel(
        app.clone(),
        panel,
        current_x,
        hidden_x,
        current_y,
        settings.animation_ms,
        generation,
        false,
    );
}

pub fn reposition_panel(app: &AppHandle) {
    let Some(panel) = get_panel(app) else {
        return;
    };
    let Some((x, y, width, height)) = panel_bounds(&panel) else {
        return;
    };
    let area = monitors::work_area_for_window_center(
        app,
        PhysicalPosition::new(x, y),
        width,
        height,
    )
    .or_else(|| monitors::cursor_work_area(app))
    .or_else(|| monitors::work_areas(app).into_iter().next());
    let Some(area) = area else {
        return;
    };
    let (visible_x, hidden_x, new_y, new_width, new_height) = panel_geometry(app, &area);
    let _ = panel.set_size(PhysicalSize::new(new_width as u32, new_height as u32));
    let visible = app.state::<AppState>().runtime.lock().unwrap().panel_visible;
    let _ = panel.set_position(PhysicalPosition::new(
        if visible { visible_x } else { hidden_x },
        new_y,
    ));
}

pub fn toggle_panel(app: &AppHandle, force: bool) {
    let state = app.state::<AppState>();
    let visible = {
        let runtime = state.runtime.lock().unwrap();
        runtime.panel_visible
    };
    if visible {
        hide_panel(app, force);
    } else {
        show_panel(app, force);
    }
}

pub fn on_panel_ready(app: &AppHandle) {
    let state = app.state::<AppState>();
    let should_show;
    {
        let mut runtime = state.runtime.lock().unwrap();
        runtime.panel_ready = true;
        should_show = runtime.pending_show
            || cfg!(debug_assertions)
            || !state.settings.read().unwrap().start_hidden;
        runtime.pending_show = false;
    }
    if should_show {
        show_panel(app, true);
    } else {
        broadcast_state(app);
    }
}

pub fn set_pinned(app: &AppHandle, pinned: bool) {
    let state = app.state::<AppState>();
    {
        let mut settings = state.settings.write().unwrap();
        settings.pinned = pinned;
        let mut runtime = state.runtime.lock().unwrap();
        runtime.pinned = pinned;
        if !pinned {
            runtime.hide_deadline = None;
        }
    }
    broadcast_state(app);
}

pub fn set_always_on_top(app: &AppHandle, enabled: bool) {
    let state = app.state::<AppState>();
    {
        let mut settings = state.settings.write().unwrap();
        settings.always_on_top = enabled;
        let mut runtime = state.runtime.lock().unwrap();
        runtime.always_on_top = enabled;
    }
    if let Some(panel) = get_panel(app) {
        let _ = panel.set_always_on_top(enabled);
    }
    broadcast_state(app);
}

fn cursor_in_bounds(bounds: Option<(i32, i32, u32, u32)>, x: i32, y: i32) -> bool {
    let Some((left, top, width, height)) = bounds else {
        return false;
    };
    x >= left - 2
        && x <= left + width as i32 + 2
        && y >= top - 2
        && y <= top + height as i32 + 2
}

fn tick(app: &AppHandle) {
    let Some((cursor_x, cursor_y)) = monitors::cursor_position() else {
        return;
    };
    let Some(panel) = get_panel(app) else {
        return;
    };
    // Window and monitor calls dispatch to the event loop. Never perform them
    // while holding RuntimeState, because show_panel also takes that lock from
    // an event-loop command and the two would deadlock.
    let bounds = panel_bounds(&panel);
    let cursor_area = monitors::cursor_work_area(app);
    let state = app.state::<AppState>();
    let settings = state.settings.read().unwrap().clone();

    let mut hide_now = false;
    let mut show_now = false;
    let mut clear_suppress = false;

    {
        let mut runtime = state.runtime.lock().unwrap();
        let now = Instant::now();

        if runtime.panel_visible && !runtime.animating {
            let interacting = runtime
                .interacting_until
                .map(|until| until > now)
                .unwrap_or(false);
            let dragging = runtime
                .dragging_until
                .map(|until| until > now)
                .unwrap_or(false);

            if cursor_in_bounds(bounds, cursor_x, cursor_y) {
                runtime.hover_inside = true;
                runtime.hide_deadline = None;
            } else {
                runtime.hover_inside = false;
                if !runtime.pinned && settings.auto_hide && !interacting && !dragging {
                    let deadline = *runtime
                        .hide_deadline
                        .get_or_insert(now + Duration::from_millis(settings.auto_hide_delay_ms));
                    if now >= deadline {
                        hide_now = true;
                    }
                } else {
                    runtime.hide_deadline = None;
                }
            }
        }

        if !runtime.panel_visible && !runtime.animating {
            if runtime.suppress_edge_until_leave {
                if let Some(area) = cursor_area {
                    let distance = match settings.dock_side {
                        DockSide::Right => (area.right - 1 - cursor_x).abs(),
                        DockSide::Left => (cursor_x - area.left).abs(),
                    };
                    if distance > settings.trigger_width as i32 + 28 {
                        clear_suppress = true;
                    }
                }
            } else {
                let cooldown_ok = runtime
                    .last_hide
                    .map(|last| last.elapsed() > Duration::from_millis(420))
                    .unwrap_or(true);
                if cooldown_ok {
                    if let Some(area) = cursor_area {
                        let near_edge = match settings.dock_side {
                            DockSide::Right => area.close_to_right_edge(
                                cursor_x,
                                cursor_y,
                                (settings.trigger_width as i32 / 2).max(3),
                            ),
                            DockSide::Left => area.close_to_left_edge(
                                cursor_x,
                                cursor_y,
                                (settings.trigger_width as i32 / 2).max(3),
                            ),
                        };
                        if near_edge {
                            show_now = true;
                        }
                    }
                }
            }
        }
    }

    if clear_suppress {
        let mut runtime = state.runtime.lock().unwrap();
        runtime.suppress_edge_until_leave = false;
    }

    if hide_now {
        hide_panel(app, false);
    } else if show_now {
        show_panel(app, false);
    }
}

pub fn start_monitor_loop(app: AppHandle) {
    std::thread::spawn(move || loop {
        std::thread::sleep(Duration::from_millis(55));
        tick(&app);
    });
}

pub fn set_interaction(app: &AppHandle, kind: &str) {
    let state = app.state::<AppState>();
    let now = Instant::now();
    let mut runtime = state.runtime.lock().unwrap();
    match kind {
        "typing" | "selecting" => {
            runtime.interacting_until = Some(now + Duration::from_millis(1600));
        }
        "dragging_start" => {
            runtime.dragging_until = Some(now + Duration::from_secs(8));
        }
        "dragging_end" => {
            runtime.dragging_until = None;
        }
        "idle" => {
            runtime.interacting_until = None;
        }
        _ => {}
    }
}

pub fn start_dragging(app: &AppHandle) {
    set_interaction(app, "dragging_start");
    if let Some(panel) = get_panel(app) {
        let _ = panel.start_dragging();
    }
}

pub fn snapshot(app: &AppHandle) -> WindowSnapshot {
    app.state::<AppState>().window_snapshot()
}
#[cfg(windows)]
pub fn hide_from_taskbar(window: &WebviewWindow) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetWindowLongPtrW, SetWindowLongPtrW, GWL_EXSTYLE, WS_EX_APPWINDOW, WS_EX_TOOLWINDOW,
    };

    let Ok(hwnd) = window.hwnd() else {
        return;
    };
    let raw = hwnd.0 as *mut core::ffi::c_void;
    unsafe {
        let style = GetWindowLongPtrW(raw, GWL_EXSTYLE);
        let next = (style | WS_EX_TOOLWINDOW as isize) & !(WS_EX_APPWINDOW as isize);
        SetWindowLongPtrW(raw, GWL_EXSTYLE, next);
    }
}

#[cfg(not(windows))]
pub fn hide_from_taskbar(_window: &WebviewWindow) {}

#[cfg(windows)]
fn make_edge_popup(
    window: &WebviewWindow,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    left_side: bool,
) {
    use std::ffi::c_void;
    use windows_sys::Win32::Foundation::RECT;
    use windows_sys::Win32::Graphics::Gdi::{CreateRectRgn, DeleteObject, SetWindowRgn};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetWindowLongPtrW, GetWindowRect, SetWindowLongPtrW, SetWindowPos, GWL_STYLE, HWND_TOPMOST,
        SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_SHOWWINDOW, WS_CAPTION, WS_MAXIMIZEBOX, WS_MINIMIZEBOX,
        WS_POPUP, WS_SYSMENU, WS_THICKFRAME, WS_VISIBLE,
    };

    let Ok(hwnd) = window.hwnd() else {
        return;
    };
    let raw = hwnd.0 as *mut c_void;
    unsafe {
        let style = GetWindowLongPtrW(raw, GWL_STYLE);
        let remove =
            (WS_CAPTION | WS_THICKFRAME | WS_SYSMENU | WS_MINIMIZEBOX | WS_MAXIMIZEBOX) as isize;
        let next = (style & !remove) | (WS_POPUP | WS_VISIBLE) as isize;
        SetWindowLongPtrW(raw, GWL_STYLE, next);
        SetWindowPos(
            raw,
            HWND_TOPMOST,
            x,
            y,
            width,
            height,
            SWP_FRAMECHANGED | SWP_SHOWWINDOW | SWP_NOACTIVATE,
        );

        let mut rect = RECT::default();
        if GetWindowRect(raw, &mut rect) != 0 {
            let actual_width = (rect.right - rect.left).max(1);
            let visible = width.clamp(4, actual_width);
            let (left, right) = if left_side {
                (0, visible)
            } else {
                (actual_width - visible, actual_width)
            };
            let region = CreateRectRgn(left, 0, right, rect.bottom - rect.top);
            if !region.is_null() {
                SetWindowRgn(raw, region, 1);
                DeleteObject(region);
            }
        }
    }
}

#[cfg(not(windows))]
fn make_edge_popup(_window: &WebviewWindow, _x: i32, _y: i32, _width: i32, _height: i32) {}
