//! Which text field the mouse is over, for the blue edge its frame gets.

use std::cell::Cell;

use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::Graphics::Gdi::{PtInRect, ScreenToClient};
use windows::Win32::UI::WindowsAndMessaging::{
    GetCursorPos, IsChild, KillTimer, SetTimer, WindowFromPoint,
};

pub const HOVER_TIMER: usize = 2;
const CHECK_MILLISECONDS: u32 = 60;

#[derive(Default)]
pub struct FieldHover {
    over: Cell<Option<usize>>,
}

impl FieldHover {
    /// The position, among the frames last looked at, of the one the mouse is over.
    pub fn over(&self) -> Option<usize> {
        self.over.get()
    }

    /// Looks where the mouse is, and says whether the answer changed. While it is over a
    /// field a timer asks again, as a mouse that leaves the window sends no message.
    pub fn look(&self, window: HWND, frames: [RECT; 3]) -> bool {
        let over = position(window).and_then(|point| {
            frames.iter().position(|frame| unsafe { PtInRect(frame, point) }.as_bool())
        });
        if self.over.replace(over) == over {
            return false;
        }
        unsafe {
            if over.is_some() {
                SetTimer(Some(window), HOVER_TIMER, CHECK_MILLISECONDS, None);
            } else {
                // The timer is already gone if this fails.
                let _ = KillTimer(Some(window), HOVER_TIMER);
            }
        }
        true
    }
}

/// The mouse in the window's own coordinates, unless another window is in front of it there.
fn position(window: HWND) -> Option<POINT> {
    let mut point = POINT::default();
    unsafe {
        GetCursorPos(&mut point).ok()?;
        let under = WindowFromPoint(point);
        if under != window && !IsChild(window, under).as_bool() {
            return None;
        }
        ScreenToClient(window, &mut point).ok().ok()?;
    }
    Some(point)
}
