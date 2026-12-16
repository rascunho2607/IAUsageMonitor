//! Isolated Windows native Win32 helpers for the independent Desktop Pet window:
//! - `apply_pet_window_styles`: applies `WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TOPMOST`
//!   so the pet floats smoothly over other applications without stealing window/keyboard focus
//!   or appearing in the Windows taskbar / Alt+Tab list.
//! - `move_window_no_activate`: repositions the pet window using `SetWindowPos` with
//!   `SWP_NOACTIVATE | SWP_NOSIZE | SWP_NOZORDER` for flicker-free, focus-safe motion.
//! - `enumerate_work_areas`: uses `EnumDisplayMonitors` + `GetMonitorInfoW` to return every
//!   monitor's usable work area (`rcWork`, excluding taskbars) for multi-monitor roaming.
//! - `get_cursor_position`: reads global screen cursor coordinates via `GetCursorPos`.

use crate::models::{CursorPoint, MonitorWorkArea};

#[cfg(windows)]
pub fn enforce_pet_window_styles(hwnd: isize) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetWindowLongPtrW, SetWindowLongPtrW, SetWindowPos, GWL_EXSTYLE, HWND_TOPMOST,
        SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, WS_EX_APPWINDOW,
        WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
    };

    unsafe {
        let handle = hwnd as *mut std::ffi::c_void;
        let current = GetWindowLongPtrW(handle, GWL_EXSTYLE);
        let updated = (current & !(WS_EX_APPWINDOW as isize))
            | (WS_EX_NOACTIVATE as isize)
            | (WS_EX_TOOLWINDOW as isize)
            | (WS_EX_TOPMOST as isize);
        SetWindowLongPtrW(handle, GWL_EXSTYLE, updated);
        SetWindowPos(
            handle,
            HWND_TOPMOST,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_FRAMECHANGED,
        );
    }
}

#[cfg(windows)]
pub fn show_pet_window_no_activate(hwnd: isize) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{ShowWindow, SW_SHOWNOACTIVATE};

    enforce_pet_window_styles(hwnd);
    unsafe {
        ShowWindow(hwnd as *mut std::ffi::c_void, SW_SHOWNOACTIVATE);
    }
    enforce_pet_window_styles(hwnd);
}

#[cfg(windows)]
pub fn get_window_rect(hwnd: isize) -> Option<(i32, i32, i32, i32)> {
    use windows_sys::Win32::Foundation::RECT;
    use windows_sys::Win32::UI::WindowsAndMessaging::GetWindowRect;

    let mut rect = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    let ok = unsafe { GetWindowRect(hwnd as *mut std::ffi::c_void, &mut rect) };
    if ok != 0 {
        Some((rect.left, rect.top, rect.right - rect.left, rect.bottom - rect.top))
    } else {
        None
    }
}

#[cfg(windows)]
pub fn move_window_no_activate(hwnd: isize, x: i32, y: i32) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SetWindowPos, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOSIZE,
    };

    unsafe {
        let handle = hwnd as *mut std::ffi::c_void;
        SetWindowPos(
            handle,
            HWND_TOPMOST,
            x,
            y,
            0,
            0,
            SWP_NOSIZE | SWP_NOACTIVATE,
        );
    }
}

#[cfg(windows)]
pub fn enumerate_work_areas() -> Vec<MonitorWorkArea> {
    use std::mem::size_of;
    use windows_sys::Win32::Foundation::{BOOL, LPARAM, RECT};
    use windows_sys::Win32::Graphics::Gdi::{
        EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITORINFO,
    };

    const MONITORINFOF_PRIMARY: u32 = 1;

    unsafe extern "system" fn callback(
        hmonitor: HMONITOR,
        _hdc: HDC,
        _rect: *mut RECT,
        data: LPARAM,
    ) -> BOOL {
        let list = &mut *(data as *mut Vec<MonitorWorkArea>);
        let mut info: MONITORINFO = std::mem::zeroed();
        info.cbSize = size_of::<MONITORINFO>() as u32;
        if GetMonitorInfoW(hmonitor, &mut info) != 0 {
            list.push(MonitorWorkArea {
                left: info.rcWork.left,
                top: info.rcWork.top,
                right: info.rcWork.right,
                bottom: info.rcWork.bottom,
                is_primary: (info.dwFlags & MONITORINFOF_PRIMARY) != 0,
            });
        }
        1
    }

    let mut monitors: Vec<MonitorWorkArea> = Vec::new();
    unsafe {
        EnumDisplayMonitors(
            std::ptr::null_mut(),
            std::ptr::null(),
            Some(callback),
            (&mut monitors as *mut Vec<MonitorWorkArea>) as LPARAM,
        );
    }
    monitors
}

#[cfg(windows)]
pub fn get_cursor_position() -> Option<CursorPoint> {
    use windows_sys::Win32::Foundation::POINT;
    use windows_sys::Win32::UI::WindowsAndMessaging::GetCursorPos;

    let mut pt = POINT { x: 0, y: 0 };
    let ok = unsafe { GetCursorPos(&mut pt) };
    if ok != 0 {
        Some(CursorPoint { x: pt.x, y: pt.y })
    } else {
        None
    }
}

#[cfg(not(windows))]
pub fn enforce_pet_window_styles(_hwnd: isize) {}

#[cfg(not(windows))]
pub fn show_pet_window_no_activate(_hwnd: isize) {}

#[cfg(not(windows))]
pub fn get_window_rect(_hwnd: isize) -> Option<(i32, i32, i32, i32)> {
    None
}

#[cfg(not(windows))]
pub fn move_window_no_activate(_hwnd: isize, _x: i32, _y: i32) {}

#[cfg(not(windows))]
pub fn enumerate_work_areas() -> Vec<MonitorWorkArea> {
    Vec::new()
}

#[cfg(not(windows))]
pub fn get_cursor_position() -> Option<CursorPoint> {
    None
}

/// Clamps a physical `(x, y)` coordinate so a window of size `(win_w, win_h)` stays completely
/// inside the nearest monitor work area, preventing the pet from getting lost off-screen.
pub fn clamp_to_work_areas(
    x: i32,
    y: i32,
    win_w: i32,
    win_h: i32,
    areas: &[MonitorWorkArea],
) -> (i32, i32) {
    if areas.is_empty() {
        return (x.max(0), y.max(0));
    }

    let cx = x + win_w / 2;
    let cy = y + win_h / 2;

    // Pick monitor containing center, or nearest monitor by squared distance
    let target = areas
        .iter()
        .find(|m| cx >= m.left && cx <= m.right && cy >= m.top && cy <= m.bottom)
        .or_else(|| {
            areas.iter().min_by_key(|m| {
                let dx = if cx < m.left {
                    m.left - cx
                } else if cx > m.right {
                    cx - m.right
                } else {
                    0
                };
                let dy = if cy < m.top {
                    m.top - cy
                } else if cy > m.bottom {
                    cy - m.bottom
                } else {
                    0
                };
                (dx as i64) * (dx as i64) + (dy as i64) * (dy as i64)
            })
        })
        .unwrap_or(&areas[0]);

    let max_x = (target.right - win_w).max(target.left);
    let max_y = (target.bottom - win_h).max(target.top);
    (x.clamp(target.left, max_x), y.clamp(target.top, max_y))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamps_pet_inside_multi_monitor_work_areas() {
        let areas = vec![
            MonitorWorkArea {
                left: 0,
                top: 0,
                right: 1920,
                bottom: 1032,
                is_primary: true,
            },
            MonitorWorkArea {
                left: 1920,
                top: 0,
                right: 3840,
                bottom: 1032,
                is_primary: false,
            },
        ];

        // Inside second monitor
        assert_eq!(clamp_to_work_areas(2500, 500, 96, 106, &areas), (2500, 500));
        // Below taskbar on primary monitor -> sits cleanly at bottom work area edge
        assert_eq!(clamp_to_work_areas(100, 1200, 96, 106, &areas), (100, 926));
        // Past far right edge of second monitor
        assert_eq!(clamp_to_work_areas(3900, 100, 96, 106, &areas), (3744, 100));
    }
}
