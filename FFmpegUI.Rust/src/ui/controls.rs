//! Small operations on child controls.

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    HFONT, InvalidateRect, RDW_ALLCHILDREN, RDW_ERASE, RDW_INVALIDATE, RedrawWindow,
};
use windows::Win32::UI::Controls::{BST_CHECKED, BST_UNCHECKED, SetWindowTheme};
use windows::Win32::UI::Input::KeyboardAndMouse::{EnableWindow, GetFocus, IsWindowEnabled};
use windows::Win32::UI::WindowsAndMessaging::{
    BM_GETCHECK, BM_SETCHECK, CreateWindowExW, GetDlgCtrlID, GetWindowRect, GetWindowTextLengthW,
    GetWindowTextW, HMENU, MoveWindow, SW_HIDE, SW_SHOWNA, SendMessageW, SetWindowTextW,
    ShowWindow, WINDOW_EX_STYLE, WINDOW_STYLE, WM_SETFONT, WS_CHILD, WS_VISIBLE,
};
use windows::core::{HSTRING, PCWSTR, w};

/// A visible child. Its size is set later.
pub fn create(
    parent: HWND,
    class: PCWSTR,
    text: PCWSTR,
    style: u32,
    id: i32,
) -> windows::core::Result<HWND> {
    // A child window's "menu" is its id.
    let id = HMENU(id as isize as *mut _);
    unsafe {
        CreateWindowExW(
            WINDOW_EX_STYLE(0),
            class,
            text,
            WINDOW_STYLE(style) | WS_CHILD | WS_VISIBLE,
            0,
            0,
            0,
            0,
            Some(parent),
            Some(id),
            None,
            None,
        )
    }
}

pub fn send(control: HWND, message: u32, first: usize, second: isize) -> isize {
    let (first, second) = (Some(WPARAM(first)), Some(LPARAM(second)));
    let LRESULT(result) = unsafe { SendMessageW(control, message, first, second) };
    result
}

pub fn id(control: HWND) -> i32 {
    unsafe { GetDlgCtrlID(control) }
}

/// Where a control is on the screen.
pub fn screen_area(control: HWND) -> RECT {
    let mut area = RECT::default();
    // The screen's corner will do for a control that cannot be found.
    let _ = unsafe { GetWindowRect(control, &mut area) };
    area
}

pub fn place(control: HWND, area: RECT) {
    let (width, height) = (area.right - area.left, area.bottom - area.top);
    // It stays where it was if this fails.
    let _ = unsafe { MoveWindow(control, area.left, area.top, width, height, true) };
}

pub fn set_font(control: HWND, font: HFONT) {
    send(control, WM_SETFONT, font.0 as usize, 1);
}

/// Gives a control's scroll bar or tooltip the dark look.
pub fn set_dark(control: HWND) {
    // Without it the control keeps its light look.
    let _ = unsafe { SetWindowTheme(control, w!("DarkMode_Explorer"), None) };
}

pub fn set_checked(control: HWND, checked: bool) {
    if is_checked(control) != checked {
        let state = if checked { BST_CHECKED } else { BST_UNCHECKED };
        send(control, BM_SETCHECK, state.0 as usize, 0);
        redraw(control);
    }
}

pub fn is_checked(control: HWND) -> bool {
    send(control, BM_GETCHECK, 0, 0) == BST_CHECKED.0 as isize
}

pub fn set_enabled(control: HWND, enabled: bool) {
    if unsafe { IsWindowEnabled(control) }.as_bool() != enabled {
        let _ = unsafe { EnableWindow(control, enabled) };
        redraw(control);
    }
}

pub fn set_visible(control: HWND, visible: bool) {
    let command = if visible { SW_SHOWNA } else { SW_HIDE };
    let _ = unsafe { ShowWindow(control, command) };
}

pub fn has_focus(control: HWND) -> bool {
    unsafe { GetFocus() == control }
}

pub fn redraw(control: HWND) {
    let _ = unsafe { InvalidateRect(Some(control), None, true) };
}

/// Redraws a window and everything in it, as after its controls have moved: each by itself
/// would draw only what it newly covers, leaving pieces of where things were.
pub fn redraw_all(window: HWND) {
    let flags = RDW_INVALIDATE | RDW_ERASE | RDW_ALLCHILDREN;
    let _ = unsafe { RedrawWindow(Some(window), None, None, flags) };
}

pub fn text(control: HWND) -> String {
    unsafe {
        let mut text = vec![0; GetWindowTextLengthW(control) as usize + 1];
        let length = GetWindowTextW(control, &mut text);
        String::from_utf16_lossy(&text[..length as usize])
    }
}

/// Leaves a control that already says this alone, so a text box keeps its caret.
pub fn set_text(control: HWND, value: &str) {
    if text(control) != value {
        // The old text stays if this fails.
        let _ = unsafe { SetWindowTextW(control, &HSTRING::from(value)) };
        redraw(control);
    }
}
