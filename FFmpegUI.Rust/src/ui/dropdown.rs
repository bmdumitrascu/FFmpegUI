//! The list a dropdown opens, in the shape of Windows 11's: a rounded card under the box.

use std::cell::Cell;
use std::rc::Rc;

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    DT_END_ELLIPSIS, DT_LEFT, DT_NOPREFIX, DT_SINGLELINE, DT_VCENTER, GetMonitorInfoW,
    MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromRect,
};
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    ReleaseCapture, SetCapture, VK_DOWN, VK_END, VK_ESCAPE, VK_HOME, VK_RETURN, VK_SPACE, VK_TAB,
    VK_UP,
};
use windows::Win32::UI::WindowsAndMessaging::{
    DestroyWindow, DispatchMessageW, GetClientRect, MSG, PostMessageW, SW_HIDE,
    SW_SHOWNOACTIVATE, SWP_NOACTIVATE, SetWindowPos, ShowWindow, WM_CAPTURECHANGED, WM_CHAR,
    WM_CLOSE, WM_ERASEBKGND, WM_KEYDOWN, WM_KEYUP, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE,
    WM_NULL, WM_PAINT, WM_RBUTTONDOWN, WM_SYSKEYDOWN, WM_SYSKEYUP, WS_EX_TOOLWINDOW, WS_POPUP,
};

use super::controls;
use super::painter::Painter;
use super::skin::Skin;
use super::theme;
use super::window::{self, Handler, Style};

// At 100 % scaling.
const ROW: i32 = 28;
/// Above the first row and below the last.
const EDGE: i32 = 3;
const GAP: i32 = 2;
const TEXT_LEFT: i32 = 10;

struct List {
    window: HWND,
    skin: Skin,
    names: Vec<String>,
    /// The row under the mouse, or the one the arrow keys are on; at first the current one.
    lit: Cell<Option<usize>>,
    /// Set once the list is done with: the row picked, if one was.
    outcome: Cell<Option<Option<usize>>>,
}

/// Opens a list under a box, given in screen coordinates. Returns the position picked.
pub fn pick_below(
    owner: HWND,
    frame: RECT,
    names: &[String],
    current: Option<usize>,
) -> Option<usize> {
    // A list that cannot be shown picks nothing.
    let list = List::open(owner, frame, names, current).ok()?;
    list.run();
    list.outcome.get().flatten()
}

impl List {
    fn open(
        owner: HWND,
        frame: RECT,
        names: &[String],
        current: Option<usize>,
    ) -> windows::core::Result<Rc<Self>> {
        let style = Style { style: WS_POPUP, ex_style: WS_EX_TOOLWINDOW };
        let window = window::create(style, "", Some(owner))?;
        let skin = Skin::new(window);
        // The list is not on the owner's screen yet, which can be scaled differently.
        skin.set_dpi(unsafe { GetDpiForWindow(owner) }.max(96));
        let list = Rc::new(Self {
            window,
            skin,
            names: names.to_vec(),
            lit: Cell::new(current),
            outcome: Cell::new(None),
        });
        window::set_handler(window, list.clone());
        list.show(frame);
        Ok(list)
    }

    /// Under the box, or over it when the screen ends too soon.
    fn show(&self, frame: RECT) {
        let scale = |value| self.skin.scale(value);
        let height = self.names.len() as i32 * scale(ROW) + 2 * scale(EDGE);
        let mut info =
            MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        unsafe {
            let monitor = MonitorFromRect(&frame, MONITOR_DEFAULTTONEAREST);
            let _ = GetMonitorInfoW(monitor, &mut info);
        }
        let below = frame.bottom + scale(GAP);
        let top = if below + height <= info.rcWork.bottom {
            below
        } else {
            (frame.top - scale(GAP) - height).max(info.rcWork.top)
        };
        let width = frame.right - frame.left;
        unsafe {
            // Failing leaves a list that cannot be seen, which a click or Escape closes.
            let _ = SetWindowPos(
                self.window,
                None,
                frame.left,
                top,
                width,
                height,
                SWP_NOACTIVATE,
            );
            let _ = ShowWindow(self.window, SW_SHOWNOACTIVATE);
            // As with a menu, the next click is the list's wherever it falls.
            SetCapture(self.window);
        }
    }

    /// Handles messages, keeping the keys for itself, until something is picked or not.
    fn run(&self) {
        window::pump(|| self.outcome.get().is_some(), |message| self.deliver(message));
        let _ = unsafe { DestroyWindow(self.window) };
    }

    // The keyboard stays with the owner's control, so keys are taken before they get there.
    fn deliver(&self, message: &MSG) {
        match message.message {
            WM_KEYDOWN => self.key(message.wParam.0 as u16),
            // Alt leaves the list.
            WM_SYSKEYDOWN => self.close(None),
            WM_KEYUP | WM_SYSKEYUP | WM_CHAR => {}
            _ => {
                unsafe { DispatchMessageW(message) };
            }
        }
    }

    fn key(&self, key: u16) {
        let last = self.names.len().saturating_sub(1);
        let lit = self.lit.get();
        match key {
            key if key == VK_UP.0 => self.light(Some(lit.map_or(last, |row| row.saturating_sub(1)))),
            key if key == VK_DOWN.0 => self.light(Some(lit.map_or(0, |row| (row + 1).min(last)))),
            key if key == VK_HOME.0 => self.light(Some(0)),
            key if key == VK_END.0 => self.light(Some(last)),
            key if key == VK_RETURN.0 || key == VK_SPACE.0 => self.close(lit),
            key if key == VK_ESCAPE.0 || key == VK_TAB.0 => self.close(None),
            _ => {}
        }
    }

    fn light(&self, row: Option<usize>) {
        if self.lit.replace(row) != row {
            controls::redraw(self.window);
        }
    }

    fn close(&self, picked: Option<usize>) {
        if self.outcome.get().is_some() {
            return;
        }
        // Before letting go of the mouse, which reports back here.
        self.outcome.set(Some(picked));
        unsafe {
            let _ = ReleaseCapture();
            let _ = ShowWindow(self.window, SW_HIDE);
            // The loop looks at the outcome after a message, and this may not come from one.
            let _ = PostMessageW(Some(self.window), WM_NULL, WPARAM(0), LPARAM(0));
        }
    }

    /// The row at a mouse position, which can lie outside the list.
    fn row_at(&self, position: LPARAM) -> Option<usize> {
        let x = i32::from(position.0 as u16 as i16);
        let y = i32::from((position.0 >> 16) as u16 as i16);
        let mut area = RECT::default();
        let _ = unsafe { GetClientRect(self.window, &mut area) };
        let top = self.skin.scale(EDGE);
        if x < 0 || x >= area.right || y < top {
            return None;
        }
        let row = ((y - top) / self.skin.scale(ROW)) as usize;
        (row < self.names.len()).then_some(row)
    }

    fn paint(&self, painter: &Painter) {
        let mut area = RECT::default();
        let _ = unsafe { GetClientRect(self.window, &mut area) };
        for (index, name) in self.names.iter().enumerate() {
            let top = painter.scale(EDGE) + index as i32 * painter.scale(ROW);
            let row = RECT { top, bottom: top + painter.scale(ROW), ..area };
            if self.lit.get() == Some(index) {
                painter.highlight(row);
            }
            let text = RECT { left: painter.scale(TEXT_LEFT), ..row };
            let format = DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX | DT_END_ELLIPSIS;
            painter.canvas.text(name, text, painter.fonts.text, theme::CONTROL_TEXT, format);
        }
    }
}

impl Handler for List {
    fn handle(
        &self,
        window: HWND,
        message: u32,
        _wparam: WPARAM,
        lparam: LPARAM,
    ) -> Option<LRESULT> {
        match message {
            WM_PAINT => self.skin.paint(window, theme::FIELD, |painter| self.paint(painter)),
            WM_ERASEBKGND => return Some(LRESULT(1)),
            WM_MOUSEMOVE => self.light(self.row_at(lparam)),
            WM_LBUTTONDOWN | WM_RBUTTONDOWN if self.row_at(lparam).is_none() => self.close(None),
            WM_LBUTTONUP => {
                if let Some(row) = self.row_at(lparam) {
                    self.close(Some(row));
                }
            }
            // Another window took the mouse, as on Alt+Tab.
            WM_CAPTURECHANGED | WM_CLOSE => self.close(None),
            _ => return None,
        }
        Some(LRESULT(0))
    }
}
