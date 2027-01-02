//! The dim layer Windows 11 lays over a window behind its dialog.

use std::rc::Rc;

use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{ClientToScreen, HDC};
use windows::Win32::UI::WindowsAndMessaging::{
    GW_OWNER, GetClientRect, GetWindow, LWA_ALPHA, SWP_NOACTIVATE, SWP_SHOWWINDOW,
    SetLayeredWindowAttributes, SetWindowPos, WM_ERASEBKGND, WS_EX_LAYERED, WS_EX_TOOLWINDOW,
    WS_POPUP,
};

use crate::ui::canvas::Canvas;
use crate::ui::theme::Rgb;
use crate::ui::window::{self, Handler, Style};

const OPACITY: u8 = 96;

struct Black;

impl Handler for Black {
    fn handle(
        &self,
        window: HWND,
        message: u32,
        wparam: WPARAM,
        _lparam: LPARAM,
    ) -> Option<LRESULT> {
        if message != WM_ERASEBKGND {
            return None;
        }
        let mut area = RECT::default();
        let _ = unsafe { GetClientRect(window, &mut area) };
        Canvas::new(HDC(wparam.0 as *mut _)).fill(area, 0, Rgb(0));
        Some(LRESULT(1))
    }
}

/// Covers the owner's client area, and shows.
pub fn create(owner: HWND) -> windows::core::Result<HWND> {
    let style = Style { style: WS_POPUP, ex_style: WS_EX_LAYERED | WS_EX_TOOLWINDOW };
    let shade = window::create(style, "", Some(owner))?;
    window::set_handler(shade, Rc::new(Black));
    let mut area = RECT::default();
    let mut corner = POINT::default();
    unsafe {
        let _ = GetClientRect(owner, &mut area);
        let _ = ClientToScreen(owner, &mut corner);
        SetLayeredWindowAttributes(shade, COLORREF(0), OPACITY, LWA_ALPHA)?;
        let flags = SWP_NOACTIVATE | SWP_SHOWWINDOW;
        SetWindowPos(shade, None, corner.x, corner.y, area.right, area.bottom, flags)?;
    }
    Ok(shade)
}

/// The layer a dialog was opened over.
pub fn owner_of(dialog: HWND) -> HWND {
    unsafe { GetWindow(dialog, GW_OWNER) }.unwrap_or_default()
}
