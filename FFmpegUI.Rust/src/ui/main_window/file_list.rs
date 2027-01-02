//! The list of files: a list box with multiple selection whose rows the app draws.

use std::rc::Rc;

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    DT_END_ELLIPSIS, DT_LEFT, DT_NOPREFIX, DT_SINGLELINE, DT_VCENTER,
};
use windows::Win32::UI::Controls::{DRAWITEMSTRUCT, ODS_SELECTED};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, VK_CONTROL, VK_DELETE};
use windows::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::{
    GetClientRect, GetParent, LB_ADDSTRING, LB_GETITEMHEIGHT, LB_GETSELCOUNT, LB_GETSELITEMS,
    LB_GETTOPINDEX, LB_RESETCONTENT, LB_SETCARETINDEX, LB_SETITEMHEIGHT, LB_SETSEL,
    LB_SETTOPINDEX, LBS_EXTENDEDSEL, LBS_HASSTRINGS, LBS_NOINTEGRALHEIGHT, LBS_NOTIFY,
    LBS_OWNERDRAWFIXED, SendMessageW, WM_APP, WM_CHAR, WM_KEYDOWN, WM_MOUSEMOVE, WS_TABSTOP,
};
use windows::core::{HSTRING, w};

use super::tooltip::NameTooltip;
use crate::ui::controls;
use crate::ui::painter::Painter;
use crate::ui::screen::{FileRow, Files, Mark};
use crate::ui::scroll_bar::{ScrollBar, Scrolls};
use crate::ui::theme;

/// Sent to the parent: a key the list does not handle itself, with its virtual code.
pub const WM_FILES_KEY: u32 = WM_APP + 2;
/// Sent to the parent: a typed letter or digit.
pub const WM_FILES_CHAR: u32 = WM_APP + 3;

const ROW_HEIGHT: i32 = 25;

pub struct FileList {
    control: HWND,
    bar: Rc<ScrollBar>,
}

impl FileList {
    pub fn new(parent: HWND, id: i32) -> windows::core::Result<Self> {
        let style = LBS_OWNERDRAWFIXED
            | LBS_HASSTRINGS
            | LBS_NOTIFY
            | LBS_NOINTEGRALHEIGHT
            | LBS_EXTENDEDSEL;
        let style = style as u32 | WS_TABSTOP.0;
        let control = controls::create(parent, w!("LISTBOX"), w!("Files"), style, id)?;
        let tooltip = NameTooltip::attach(control)?;
        let data = tooltip.window().0 as usize;
        unsafe { SetWindowSubclass(control, Some(procedure), 0, data).ok()? };
        Ok(Self { control, bar: ScrollBar::attach(control, Scrolls::List)? })
    }

    pub fn control(&self) -> HWND {
        self.control
    }

    pub fn place(&self, area: RECT) {
        self.bar.place(area);
    }

    pub fn selection(&self) -> Vec<usize> {
        let count = self.send(LB_GETSELCOUNT, 0, 0).max(0) as usize;
        let mut indices = vec![0i32; count];
        if count > 0 {
            self.send(LB_GETSELITEMS, count, indices.as_mut_ptr() as isize);
        }
        indices.into_iter().map(|index| index as usize).collect()
    }

    pub fn set_scale(&self, scale: impl Fn(i32) -> i32) {
        self.send(LB_SETITEMHEIGHT, 0, scale(ROW_HEIGHT) as isize);
    }

    /// Brings the list box up to date; the rows themselves are drawn from the screen.
    pub fn show(&self, old: &Files, new: &Files) {
        let same_names = old.rows.len() == new.rows.len()
            && old.rows.iter().zip(&new.rows).all(|(old, new)| old.name == new.name);
        if !same_names {
            self.fill(&new.rows);
        } else if old.rows != new.rows {
            controls::redraw(self.control);
        }
        let mut wanted = new.selected.clone();
        wanted.sort_unstable();
        if self.selection() != wanted {
            self.select(&wanted, new.focused);
        }
    }

    pub fn draw(&self, item: &DRAWITEMSTRUCT, painter: &Painter, row: &FileRow) {
        let area = item.rcItem;
        let scale = |value| painter.scale(value);
        let chosen = item.itemState.0 & ODS_SELECTED.0 != 0;
        painter.canvas.fill(area, 0, if chosen { theme::BUTTON } else { theme::SUNKEN });
        let color = match row.mark {
            Mark::Failed => theme::CRITICAL,
            Mark::Parallel => theme::CAUTION,
            Mark::None => theme::CONTROL_TEXT,
        };
        let text = RECT { left: area.left + scale(6), right: area.right - scale(26), ..area };
        let format = DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX | DT_END_ELLIPSIS;
        painter.canvas.text(&row.name, text, painter.fonts.text, color, format);
        if row.processed {
            let top = area.top + (area.bottom - area.top - scale(20)) / 2;
            painter.tick(area.right - scale(22), top, theme::CHECK);
        }
    }

    fn fill(&self, rows: &[FileRow]) {
        let first_shown = self.send(LB_GETTOPINDEX, 0, 0);
        self.send(LB_RESETCONTENT, 0, 0);
        for row in rows {
            let name = HSTRING::from(row.name.as_str());
            self.send(LB_ADDSTRING, 0, name.as_ptr() as isize);
        }
        // Filling again leaves the view where it was scrolled to.
        self.send(LB_SETTOPINDEX, first_shown.max(0) as usize, 0);
    }

    fn select(&self, indices: &[usize], focused: Option<usize>) {
        self.send(LB_SETSEL, 0, -1);
        for &index in indices {
            self.send(LB_SETSEL, 1, index as isize);
        }
        if let Some(focused) = focused {
            self.send(LB_SETCARETINDEX, focused, 0);
            self.reveal(focused);
        }
    }

    /// Scrolls until the whole row shows: the list box settles for a sliver of it.
    fn reveal(&self, index: usize) {
        let mut area = RECT::default();
        if unsafe { GetClientRect(self.control, &mut area) }.is_err() {
            return;
        }
        let height = self.send(LB_GETITEMHEIGHT, 0, 0).max(1) as i32;
        let fits = (area.bottom / height).max(1) as usize;
        let top = self.send(LB_GETTOPINDEX, 0, 0).max(0) as usize;
        let wanted = top.clamp((index + 1).saturating_sub(fits), index);
        self.send(LB_SETTOPINDEX, wanted, 0);
    }

    fn send(&self, message: u32, first: usize, second: isize) -> isize {
        controls::send(self.control, message, first, second)
    }
}

unsafe extern "system" fn procedure(
    list: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _id: usize,
    tooltip: usize,
) -> LRESULT {
    let tell_parent = |message: u32| {
        if let Ok(parent) = unsafe { GetParent(list) } {
            unsafe { SendMessageW(parent, message, Some(wparam), None) };
        }
    };
    match message {
        WM_KEYDOWN => {
            let control = unsafe { GetKeyState(i32::from(VK_CONTROL.0)) } < 0;
            let key = wparam.0 as u16;
            if key == VK_DELETE.0 || (control && key == u16::from(b'A')) {
                tell_parent(WM_FILES_KEY);
                return LRESULT(0);
            }
        }
        WM_CHAR => {
            // The list box has its own search by typing, which would change the selection.
            if char::from_u32(wparam.0 as u32).is_some_and(char::is_alphanumeric) {
                tell_parent(WM_FILES_CHAR);
            }
            return LRESULT(0);
        }
        WM_MOUSEMOVE => NameTooltip::follow(HWND(tooltip as *mut _), list, lparam, ROW_HEIGHT),
        _ => {}
    }
    unsafe { DefSubclassProc(list, message, wparam, lparam) }
}
