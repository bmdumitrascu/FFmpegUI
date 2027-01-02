//! The text panel: media info of the focused file, or what FFmpeg says.

use std::rc::Rc;

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::UI::Controls::{EM_REPLACESEL, EM_SETLIMITTEXT, EM_SETMARGINS, EM_SETSEL};
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Input::KeyboardAndMouse::VK_ESCAPE;
use windows::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::{
    DLGC_WANTALLKEYS, DLGC_WANTTAB, EC_RIGHTMARGIN, ES_AUTOVSCROLL, ES_MULTILINE, ES_READONLY,
    GetWindowTextLengthW, WM_GETDLGCODE, WM_KEYDOWN, WM_SETFONT, WS_TABSTOP,
};
use windows::core::{HSTRING, w};

use super::watermark::Watermark;
use crate::ui::controls;
use crate::ui::scroll_bar::{ScrollBar, Scrolls};

/// How much text is held, in UTF-16 units; the oldest goes first.
const LIMIT: usize = 200_000;

pub struct Console {
    control: HWND,
    bar: Rc<ScrollBar>,
    watermark: Watermark,
}

impl Console {
    pub fn new(parent: HWND, id: i32) -> windows::core::Result<Self> {
        let style = (ES_MULTILINE | ES_READONLY | ES_AUTOVSCROLL) as u32 | WS_TABSTOP.0;
        let control = controls::create(parent, w!("EDIT"), w!(""), style, id)?;
        controls::send(control, EM_SETLIMITTEXT, 2 * LIMIT, 0);
        unsafe { SetWindowSubclass(control, Some(procedure), 0, 0).ok()? };
        let bar = ScrollBar::attach(control, Scrolls::Text)?;
        Ok(Self { control, bar, watermark: Watermark::new(parent)? })
    }

    pub fn control(&self) -> HWND {
        self.control
    }

    pub fn place(&self, area: RECT, scale: impl Fn(i32) -> i32) {
        self.bar.place(area);
        self.watermark.place(area, scale);
    }

    /// Replaces the text, and shows it from the top.
    pub fn show(&self, text: &str) {
        controls::set_text(self.control, &with_returns(text));
    }

    /// Adds a line at the end and follows it.
    pub fn append(&self, line: &str) {
        let length = self.length();
        if length > LIMIT {
            self.replace(0, length - LIMIT / 2, "");
        }
        let end = self.length();
        self.replace(end, end, &with_returns(&format!("{line}\n")));
    }

    fn length(&self) -> usize {
        unsafe { GetWindowTextLengthW(self.control) as usize }
    }

    fn replace(&self, from: usize, to: usize, text: &str) {
        let text = HSTRING::from(text);
        controls::send(self.control, EM_SETSEL, from, to as isize);
        controls::send(self.control, EM_REPLACESEL, 0, text.as_ptr() as isize);
    }
}

/// An edit control breaks lines only at a carriage return and line feed.
fn with_returns(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\r', "\n").replace('\n', "\r\n")
}

// A multiline edit would otherwise keep Tab, and close the window on Escape.
unsafe extern "system" fn procedure(
    control: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _id: usize,
    _data: usize,
) -> LRESULT {
    match message {
        WM_KEYDOWN if wparam.0 == usize::from(VK_ESCAPE.0) => LRESULT(0),
        WM_GETDLGCODE => {
            let LRESULT(code) = unsafe { DefSubclassProc(control, message, wparam, lparam) };
            LRESULT(code & !((DLGC_WANTTAB | DLGC_WANTALLKEYS) as isize))
        }
        // Setting the font resets the margins; the text stops as far from the panel's
        // outline on the right as it starts on the left.
        WM_SETFONT => {
            let result = unsafe { DefSubclassProc(control, message, wparam, lparam) };
            let right = 8 * unsafe { GetDpiForWindow(control) } / 96;
            let margins = (right << 16) as isize;
            controls::send(control, EM_SETMARGINS, EC_RIGHTMARGIN as usize, margins);
            result
        }
        _ => unsafe { DefSubclassProc(control, message, wparam, lparam) },
    }
}
