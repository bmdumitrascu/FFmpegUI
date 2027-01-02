//! The pictures Windows shows for the main window: in its title bar and on the taskbar.

use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::HiDpi::GetSystemMetricsForDpi;
use windows::Win32::UI::WindowsAndMessaging::{
    DestroyIcon, HICON, ICON_BIG, ICON_SMALL, IMAGE_ICON, LR_DEFAULTCOLOR, LoadImageW, SM_CXICON,
    SM_CXSMICON, SYSTEM_METRICS_INDEX, SendMessageW, WM_SETICON,
};
use windows::core::PCWSTR;

use crate::ui::{picture, window};

/// Gives a window both pictures at this scaling.
pub fn set(main: HWND, dpi: u32) {
    let size = |metric: SYSTEM_METRICS_INDEX| unsafe { GetSystemMetricsForDpi(metric, dpi) };
    // The title bar's is see-through, with a film strip light enough to show on the dark bar.
    replace(main, ICON_SMALL, picture::icon(size(SM_CXSMICON)));
    // The taskbar keeps the exe's, as WPF has it; without this it would take the title bar's.
    replace(main, ICON_BIG, exe_icon(size(SM_CXICON)));
}

/// The icon built into the exe. A failed load leaves the window without one of its own.
fn exe_icon(size: i32) -> HICON {
    let Ok(instance) = window::instance() else {
        return HICON::default();
    };
    let resource = PCWSTR(1 as *const u16);
    let loaded = unsafe {
        LoadImageW(Some(instance), resource, IMAGE_ICON, size, size, LR_DEFAULTCOLOR)
    };
    loaded.map(|handle| HICON(handle.0)).unwrap_or_default()
}

fn replace(main: HWND, kind: u32, icon: HICON) {
    let previous = unsafe {
        SendMessageW(main, WM_SETICON, Some(WPARAM(kind as usize)), Some(LPARAM(icon.0 as isize)))
    };
    if previous.0 != 0 {
        let _ = unsafe { DestroyIcon(HICON(previous.0 as *mut _)) };
    }
}
