//! The audio streams of the focused file: a list box with a checkbox and a summary per row.

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    DT_END_ELLIPSIS, DT_LEFT, DT_NOPREFIX, DT_RIGHT, DT_SINGLELINE, DT_VCENTER, GetDC, HFONT,
    ReleaseDC,
};
use windows::Win32::UI::Controls::{DRAWITEMSTRUCT, ODS_SELECTED};
use windows::Win32::UI::Input::KeyboardAndMouse::{IsWindowEnabled, SetFocus, VK_SPACE};
use windows::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::{
    GetParent, LB_ADDSTRING, LB_GETCURSEL, LB_GETTEXT, LB_GETTEXTLEN, LB_ITEMFROMPOINT,
    LB_RESETCONTENT, LB_SETCURSEL, LB_SETITEMHEIGHT, LBS_HASSTRINGS, LBS_NOINTEGRALHEIGHT,
    LBS_NOTIFY, LBS_OWNERDRAWFIXED, SendMessageW, WM_APP, WM_GETFONT, WM_KEYDOWN,
    WM_LBUTTONDBLCLK, WM_LBUTTONDOWN, WS_TABSTOP, WS_VSCROLL,
};
use windows::core::{HSTRING, w};

use super::layout::STREAM_ROW;
use crate::ui::canvas::Canvas;
use crate::ui::controls;
use crate::ui::painter::{Painter, State};
use crate::ui::screen::StreamRow;
use crate::ui::theme;

/// Sent to the parent: the checkbox of a row was clicked; the row's position.
pub const WM_STREAM_TOGGLE: u32 = WM_APP + 4;

/// Where a row's checkbox starts, how large it is, and where its text starts.
const MARK_LEFT: i32 = 12;
const MARK_SIZE: i32 = 20;
const TEXT_LEFT: i32 = MARK_LEFT + MARK_SIZE + 6;

pub struct StreamList {
    control: HWND,
}

impl StreamList {
    pub fn new(parent: HWND, id: i32) -> windows::core::Result<Self> {
        let style = LBS_OWNERDRAWFIXED | LBS_HASSTRINGS | LBS_NOTIFY | LBS_NOINTEGRALHEIGHT;
        let style = style as u32 | WS_VSCROLL.0 | WS_TABSTOP.0;
        let control = controls::create(parent, w!("LISTBOX"), w!("Audio streams"), style, id)?;
        controls::set_dark(control);
        unsafe { SetWindowSubclass(control, Some(procedure), 0, 0).ok()? };
        Ok(Self { control })
    }

    pub fn control(&self) -> HWND {
        self.control
    }

    pub fn selected(&self) -> Option<usize> {
        usize::try_from(self.send(LB_GETCURSEL, 0, 0)).ok()
    }

    /// Puts the list inside the frame drawn around it.
    pub fn place(&self, frame: RECT, scale: impl Fn(i32) -> i32) {
        let lone = frame.bottom - frame.top <= scale(32);
        let inset = if lone { scale(1) } else { scale(3) };
        let area = RECT {
            left: frame.left + scale(1),
            top: frame.top + inset,
            right: frame.right - scale(1),
            bottom: frame.bottom - inset,
        };
        controls::place(self.control, area);
    }

    pub fn show(
        &self,
        old: &[StreamRow],
        new: &[StreamRow],
        selected: Option<usize>,
        scale: impl Fn(i32) -> i32,
    ) {
        let same_streams = old.len() == new.len()
            && old.iter().zip(new).all(|(old, new)| old.description == new.description);
        if !same_streams {
            self.fill(new, scale);
        } else if old != new {
            controls::redraw(self.control);
        }
        // A lone stream has nothing to stand out from, so it shows no selection.
        let wanted = selected.filter(|_| new.len() > 1);
        if self.selected() != wanted {
            self.send(LB_SETCURSEL, wanted.unwrap_or(usize::MAX), 0);
        }
    }

    pub fn draw(&self, item: &DRAWITEMSTRUCT, painter: &Painter, row: &StreamRow) {
        let area = item.rcItem;
        let scale = |value| painter.scale(value);
        let disabled = !unsafe { IsWindowEnabled(self.control) }.as_bool();
        let behind = if disabled { theme::SUNKEN } else { theme::FIELD };
        painter.canvas.fill(area, 0, behind);
        if item.itemState.0 & ODS_SELECTED.0 != 0 {
            let inner = RECT { left: area.left + scale(1), right: area.right - scale(1), ..area };
            painter.canvas.fill(inner, scale(3), theme::BUTTON);
        }
        let top = area.top + (area.bottom - area.top - scale(MARK_SIZE)) / 2;
        let mark = RECT {
            left: area.left + scale(MARK_LEFT),
            top,
            right: area.left + scale(MARK_LEFT + MARK_SIZE),
            bottom: top + scale(MARK_SIZE),
        };
        let state = State { checked: row.is_kept, disabled, ..State::default() };
        painter.check_box(mark, state);
        let format = DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX | DT_END_ELLIPSIS;
        let color = if disabled { theme::FAINT_TEXT } else { theme::CONTROL_TEXT };
        let left = area.left + scale(TEXT_LEFT);
        let text = RECT { left, right: area.right - scale(110), ..area };
        painter.canvas.text(&row.description, text, painter.fonts.text, color, format);
        let format = DT_RIGHT | DT_VCENTER | DT_SINGLELINE;
        let color = if disabled { theme::FAINT_TEXT } else { theme::SECONDARY_TEXT };
        let summary = RECT { right: area.right - scale(10), ..area };
        painter.canvas.text(&row.summary, summary, painter.fonts.text, color, format);
    }

    fn fill(&self, rows: &[StreamRow], scale: impl Fn(i32) -> i32) {
        self.send(LB_RESETCONTENT, 0, 0);
        self.send(LB_SETITEMHEIGHT, 0, scale(STREAM_ROW) as isize);
        for row in rows {
            let description = HSTRING::from(row.description.as_str());
            self.send(LB_ADDSTRING, 0, description.as_ptr() as isize);
        }
    }

    fn send(&self, message: u32, first: usize, second: isize) -> isize {
        controls::send(self.control, message, first, second)
    }
}

/// The row whose checkbox or label is under the mouse.
fn toggled_row(list: HWND, position: LPARAM) -> Option<usize> {
    let found = controls::send(list, LB_ITEMFROMPOINT, 0, position.0);
    let (index, outside) = ((found & 0xFFFF) as usize, (found >> 16) & 0xFFFF != 0);
    let length = controls::send(list, LB_GETTEXTLEN, index, 0);
    if outside || length < 0 {
        return None;
    }
    let mut text = vec![0u16; length as usize + 1];
    controls::send(list, LB_GETTEXT, index, text.as_mut_ptr() as isize);
    let text = String::from_utf16_lossy(&text[..length as usize]);
    let (width, line) = unsafe {
        let context = GetDC(Some(list));
        let font = HFONT(controls::send(list, WM_GETFONT, 0, 0) as *mut _);
        let size = Canvas::new(context).measure(&text, font, 0, DT_SINGLELINE);
        ReleaseDC(Some(list), context);
        size
    };
    let x = (position.0 & 0xFFFF) as i16 as i32;
    // A line of the 13 pixel font is 17 pixels high, which gives the screen's scale.
    (x < TEXT_LEFT * line / 17 + width).then_some(index)
}

unsafe extern "system" fn procedure(
    list: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _id: usize,
    _data: usize,
) -> LRESULT {
    let toggled = match message {
        WM_LBUTTONDOWN | WM_LBUTTONDBLCLK => toggled_row(list, lparam),
        WM_KEYDOWN if wparam.0 == usize::from(VK_SPACE.0) => {
            usize::try_from(controls::send(list, LB_GETCURSEL, 0, 0)).ok().or(Some(0))
        }
        _ => None,
    };
    if let Some(index) = toggled
        && let Ok(parent) = unsafe { GetParent(list) }
    {
        // The click is the checkbox's alone, and leaves the selection as it is.
        unsafe {
            let _ = SetFocus(Some(list));
            SendMessageW(parent, WM_STREAM_TOGGLE, Some(WPARAM(index)), None);
        }
        return LRESULT(0);
    }
    unsafe { DefSubclassProc(list, message, wparam, lparam) }
}
