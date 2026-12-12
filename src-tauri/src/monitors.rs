use tauri::{AppHandle, PhysicalPosition};

#[cfg(windows)]
use windows_sys::Win32::Foundation::{POINT, RECT};
#[cfg(windows)]
use windows_sys::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MonitorFromPoint, MONITORINFO, MONITOR_DEFAULTTONEAREST,
};
#[cfg(windows)]
use windows_sys::Win32::UI::WindowsAndMessaging::{GetCursorPos, MONITORINFOF_PRIMARY};

#[derive(Debug, Clone, Copy)]
pub struct WorkArea {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
    pub scale_factor: f64,
    pub primary: bool,
}

impl WorkArea {
    pub fn width(&self) -> i32 {
        (self.right - self.left).max(1)
    }

    pub fn height(&self) -> i32 {
        (self.bottom - self.top).max(1)
    }

    pub fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.left && x < self.right && y >= self.top && y < self.bottom
    }

    pub fn close_to_left_edge(&self, x: i32, y: i32, tolerance: i32) -> bool {
        self.contains(x, y) && (x - self.left).abs() <= tolerance
    }

    pub fn close_to_right_edge(&self, x: i32, y: i32, tolerance: i32) -> bool {
        self.contains(x, y) && (self.right - 1 - x).abs() <= tolerance
    }
}

#[cfg(windows)]
fn monitor_info_for_point(x: i32, y: i32) -> Option<(RECT, RECT, bool)> {
    unsafe {
        let hmon = MonitorFromPoint(
            POINT { x, y },
            MONITOR_DEFAULTTONEAREST,
        );
        if hmon.is_null() {
            return None;
        }
        let mut info: MONITORINFO = std::mem::zeroed();
        info.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
        if GetMonitorInfoW(hmon, &mut info) == 0 {
            return None;
        }
        Some((
            info.rcMonitor,
            info.rcWork,
            (info.dwFlags & MONITORINFOF_PRIMARY) != 0,
        ))
    }
}

#[cfg(not(windows))]
fn monitor_info_for_point(_x: i32, _y: i32) -> Option<(RectLike, RectLike, bool)> {
    None
}

#[cfg(not(windows))]
#[derive(Debug, Clone, Copy)]
struct RectLike {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

pub fn cursor_position() -> Option<(i32, i32)> {
    #[cfg(windows)]
    {
        let mut point = POINT { x: 0, y: 0 };
        if unsafe { GetCursorPos(&mut point) } != 0 {
            return Some((point.x, point.y));
        }
        None
    }
    #[cfg(not(windows))]
    {
        None
    }
}

fn scale_for_monitor(app: &AppHandle, monitor_rect: (i32, i32, i32, i32)) -> f64 {
    let (left, top, right, bottom) = monitor_rect;
    let monitors = app.available_monitors().unwrap_or_default();
    for monitor in monitors {
        let position = monitor.position();
        let size = monitor.size();
        let m_left = position.x;
        let m_top = position.y;
        let m_right = m_left + size.width as i32;
        let m_bottom = m_top + size.height as i32;
        if m_left == left && m_top == top && m_right == right && m_bottom == bottom {
            return monitor.scale_factor();
        }
    }
    1.0
}

#[cfg(windows)]
pub fn work_area_for_point(app: &AppHandle, x: i32, y: i32) -> Option<WorkArea> {
    let (monitor_rect, work_rect, primary) = monitor_info_for_point(x, y)?;
    let scale = scale_for_monitor(
        app,
        (
            monitor_rect.left,
            monitor_rect.top,
            monitor_rect.right,
            monitor_rect.bottom,
        ),
    );
    Some(WorkArea {
        left: work_rect.left,
        top: work_rect.top,
        right: work_rect.right,
        bottom: work_rect.bottom,
        scale_factor: scale,
        primary,
    })
}

#[cfg(not(windows))]
pub fn work_area_for_point(_app: &AppHandle, _x: i32, _y: i32) -> Option<WorkArea> {
    None
}

pub fn cursor_work_area(app: &AppHandle) -> Option<WorkArea> {
    let (x, y) = cursor_position()?;
    work_area_for_point(app, x, y)
}

pub fn work_areas(app: &AppHandle) -> Vec<WorkArea> {
    let monitors = app.available_monitors().unwrap_or_default();
    let mut result = Vec::new();
    for monitor in monitors {
        let position = monitor.position();
        let size = monitor.size();
        let center_x = position.x + size.width as i32 / 2;
        let center_y = position.y + size.height as i32 / 2;
        if let Some(area) = work_area_for_point(app, center_x, center_y) {
            result.push(area);
        }
    }
    if result.is_empty() {
        if let Some(area) = cursor_work_area(app) {
            result.push(area);
        }
    }
    result
}

pub fn work_area_for_window_center(app: &AppHandle, position: PhysicalPosition<i32>, width: u32, height: u32) -> Option<WorkArea> {
    let x = position.x + width as i32 / 2;
    let y = position.y + height as i32 / 2;
    work_area_for_point(app, x, y)
}