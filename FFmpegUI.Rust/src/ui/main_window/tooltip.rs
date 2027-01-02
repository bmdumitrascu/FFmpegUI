//! Shows the whole name of a row that is too long for the file list.

use windows::Win32::Foundation::{HWND, LPARAM, RECT};
use windows::Win32::Graphics::Gdi::{DT_SINGLELINE, GetDC, HFONT, ReleaseDC};
use windows::Win32::UI::Controls::{
    TTF_IDISHWND, TTF_SUBCLASS, TTM_ADDTOOLW, TTM_GETTEXTW, TTM_POP, TTM_UPDATETIPTEXTW,
    TTTOOLINFOW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CW_USEDEFAULT, CreateWindowExW, GetClientRect, LB_GETITEMHEIGHT, LB_GETTEXT, LB_GETTEXTLEN,
    LB_ITEMFROMPOINT, WM_GETFONT, WS_EX_TOPMOST, WS_POPUP,
};
use windows::core::{PWSTR, w};

use crate::ui::canvas::Canvas;
use crate::ui::controls;

/// What a row keeps for its padding and check mark, at the unscaled row height.
const ROW_MARGINS: i32 = 32;
const HELD: usize = 1024;

pub struct NameTooltip {
    window: HWND,
}

impl NameTooltip {
    /// A tooltip over the whole list.
    pub fn attach(list: HWND) -> windows::core::Result<Self> {
        let window = unsafe {
            CreateWindowExW(
                WS_EX_TOPMOST,
                w!("tooltips_class32"),
                None,
                WS_POPUP,
                CW_USEDEFAULT,
                CW_USEDEFAULT,
                CW_USEDEFAULT,
                CW_USEDEFAULT,
                Some(list),
                None,
                None,
                None,
            )?
        };
        controls::set_dark(window);
        let mut empty = [0u16];
        let mut tool = tool_of(list, &mut empty);
        controls::send(window, TTM_ADDTOOLW, 0, &raw mut tool as isize);
        Ok(Self { window })
    }

    pub fn window(&self) -> HWND {
        self.window
    }

    /// Gives the tooltip the name of the row under the mouse, if the row cuts it off.
    pub fn follow(tooltip: HWND, list: HWND, position: LPARAM, row_height: i32) {
        let mut name = cut_off_name(list, position, row_height);
        let mut held = vec![0u16; HELD];
        let mut tool = tool_of(list, &mut held);
        controls::send(tooltip, TTM_GETTEXTW, HELD, &raw mut tool as isize);
        let old = held.iter().take_while(|&&unit| unit != 0);
        if !old.eq(name.iter().take_while(|&&unit| unit != 0)) {
            let mut tool = tool_of(list, &mut name);
            controls::send(tooltip, TTM_POP, 0, 0);
            controls::send(tooltip, TTM_UPDATETIPTEXTW, 0, &raw mut tool as isize);
        }
    }
}

fn tool_of(list: HWND, text: &mut [u16]) -> TTTOOLINFOW {
    TTTOOLINFOW {
        // Without the last field, which only newer versions know.
        cbSize: (size_of::<TTTOOLINFOW>() - size_of::<*mut ()>()) as u32,
        uFlags: TTF_IDISHWND | TTF_SUBCLASS,
        hwnd: list,
        uId: list.0 as usize,
        lpszText: PWSTR(text.as_mut_ptr()),
        ..Default::default()
    }
}

/// The name, ending in a zero, or just the zero when the row shows all of it.
fn cut_off_name(list: HWND, position: LPARAM, row_height: i32) -> Vec<u16> {
    let found = controls::send(list, LB_ITEMFROMPOINT, 0, position.0);
    let (index, outside) = ((found & 0xFFFF) as usize, (found >> 16) & 0xFFFF != 0);
    let length = controls::send(list, LB_GETTEXTLEN, index, 0);
    if outside || length <= 0 || length as usize >= HELD {
        return vec![0];
    }
    let mut name = vec![0u16; length as usize + 1];
    controls::send(list, LB_GETTEXT, index, name.as_mut_ptr() as isize);
    let mut area = RECT::default();
    let width = unsafe {
        let _ = GetClientRect(list, &mut area);
        let context = GetDC(Some(list));
        let font = HFONT(controls::send(list, WM_GETFONT, 0, 0) as *mut _);
        let text = String::from_utf16_lossy(&name[..length as usize]);
        let (width, _) = Canvas::new(context).measure(&text, font, 0, DT_SINGLELINE);
        ReleaseDC(Some(list), context);
        width
    };
    let margins = ROW_MARGINS * controls::send(list, LB_GETITEMHEIGHT, 0, 0) as i32 / row_height;
    if width <= area.right - margins { vec![0] } else { name }
}
