//! A thin scrollbar in the manner of Windows 11, for a list box or a multiline edit that has
//! none of its own: a handle at the right edge, wider under the mouse, there only when needed.

use std::cell::Cell;
use std::rc::Rc;

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    GetDC, GetTextMetricsW, HGDIOBJ, ReleaseDC, SelectObject, TEXTMETRICW,
};
use windows::Win32::UI::Controls::{
    EM_GETFIRSTVISIBLELINE, EM_GETLINECOUNT, EM_GETRECT, EM_LINESCROLL, EM_REPLACESEL,
    WM_MOUSELEAVE,
};
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    ReleaseCapture, SetCapture, TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent,
};
use windows::Win32::UI::Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::{
    GetClientRect, GetParent, LB_ADDSTRING, LB_GETCOUNT, LB_GETITEMHEIGHT, LB_GETTOPINDEX,
    LB_RESETCONTENT, LB_SETTOPINDEX, WINDOW_EX_STYLE, WM_CAPTURECHANGED, WM_ERASEBKGND,
    WM_GETFONT, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WM_MOUSEWHEEL, WM_NCDESTROY,
    WM_PAINT, WM_SETFONT, WM_SETTEXT, WM_SIZE, WS_CHILD,
};

use super::canvas::{self, Canvas};
use super::controls;
use super::theme;
use super::window::{self, Handler, Style};

// At 100 % scaling.
/// What the control gives up to the bar while there is something to scroll.
const STRIP: i32 = 12;
const HANDLE: i32 = 4;
const HANDLE_UNDER_MOUSE: i32 = 8;
const SHORTEST_HANDLE: i32 = 24;
const MARGIN: i32 = 2;
/// Rows or lines for one notch of the wheel.
const WHEEL_ROWS: i32 = 3;
const NOTCH: i32 = 120;

const SUBCLASS: usize = 1;

/// The kind of control being scrolled, which decides how it is asked and told.
#[derive(Clone, Copy)]
pub enum Scrolls {
    List,
    Text,
}

/// How much there is, how much of it shows and where that starts, in rows or lines.
#[derive(Clone, Copy, Default, PartialEq)]
struct Extent {
    total: i32,
    visible: i32,
    first: i32,
}

impl Extent {
    fn overflows(self) -> bool {
        self.total > self.visible
    }
}

pub struct ScrollBar {
    window: HWND,
    target: HWND,
    scrolls: Scrolls,
    /// What the control and the bar share.
    frame: Cell<RECT>,
    extent: Cell<Extent>,
    hot: Cell<bool>,
    /// While the handle is held: where the mouse took it, and what was first then.
    held: Cell<Option<(i32, i32)>>,
    /// Wheel movement not yet turned into rows.
    wheel: Cell<i32>,
}

impl ScrollBar {
    pub fn attach(target: HWND, scrolls: Scrolls) -> windows::core::Result<Rc<Self>> {
        let parent = unsafe { GetParent(target)? };
        let style = Style { style: WS_CHILD, ex_style: WINDOW_EX_STYLE(0) };
        let window = window::create(style, "", Some(parent))?;
        let bar = Rc::new(Self {
            window,
            target,
            scrolls,
            frame: Cell::default(),
            extent: Cell::default(),
            hot: Cell::new(false),
            held: Cell::new(None),
            wheel: Cell::new(0),
        });
        window::set_handler(window, bar.clone());
        // The control's subclass holds the bar until the control is destroyed.
        let held = Rc::into_raw(bar.clone()) as usize;
        unsafe { SetWindowSubclass(target, Some(procedure), SUBCLASS, held).ok()? };
        Ok(bar)
    }

    /// Puts the control, and the bar when there is one, into an area of the parent.
    pub fn place(&self, frame: RECT) {
        self.frame.set(frame);
        self.arrange();
        self.sync();
    }

    /// Follows a change of the content, the position or the room for it.
    fn sync(&self) {
        let extent = self.measure();
        // Stored first: arranging resizes the control, which comes back here.
        let old = self.extent.replace(extent);
        if extent.overflows() != old.overflows() {
            self.arrange();
        } else if extent != old {
            controls::redraw(self.window);
        }
    }

    fn arrange(&self) {
        let frame = self.frame.get();
        let shown = self.extent.get().overflows();
        let right = if shown { frame.right - self.scale(STRIP) } else { frame.right };
        if shown {
            controls::place(self.window, RECT { left: right, ..frame });
        }
        controls::set_visible(self.window, shown);
        controls::place(self.target, RECT { right, ..frame });
        controls::redraw(self.window);
    }

    fn measure(&self) -> Extent {
        let ask = |message| controls::send(self.target, message, 0, 0) as i32;
        let mut area = RECT::default();
        let (total, height, row, first) = match self.scrolls {
            Scrolls::List => {
                let _ = unsafe { GetClientRect(self.target, &mut area) };
                let row = ask(LB_GETITEMHEIGHT);
                (ask(LB_GETCOUNT), area.bottom, row, ask(LB_GETTOPINDEX))
            }
            Scrolls::Text => {
                controls::send(self.target, EM_GETRECT, 0, &raw mut area as isize);
                let height = area.bottom - area.top;
                let first = ask(EM_GETFIRSTVISIBLELINE);
                (ask(EM_GETLINECOUNT), height, line_height(self.target), first)
            }
        };
        Extent { total, visible: (height / row.max(1)).max(1), first }
    }

    fn scroll_to(&self, first: i32) {
        let extent = self.extent.get();
        let first = first.clamp(0, (extent.total - extent.visible).max(0));
        match self.scrolls {
            Scrolls::List => {
                controls::send(self.target, LB_SETTOPINDEX, first as usize, 0);
            }
            Scrolls::Text => {
                let lines = (first - extent.first) as isize;
                controls::send(self.target, EM_LINESCROLL, 0, lines);
            }
        }
        self.sync();
    }

    // Controls without a scrollbar of their own ignore the wheel.
    fn turn_wheel(&self, wparam: WPARAM) {
        let delta = i32::from((wparam.0 >> 16) as u16 as i16);
        let turned = self.wheel.get() + delta * WHEEL_ROWS;
        self.wheel.set(turned % NOTCH);
        self.scroll_to(self.extent.get().first - turned / NOTCH);
    }

    fn scale(&self, value: i32) -> i32 {
        let dpi = unsafe { GetDpiForWindow(self.window) }.max(96);
        value * dpi as i32 / 96
    }

    /// Where the handle lies in the bar, and how far it can travel.
    fn handle_area(&self) -> Option<(RECT, i32)> {
        let extent = self.extent.get();
        if !extent.overflows() {
            return None;
        }
        let mut area = RECT::default();
        let _ = unsafe { GetClientRect(self.window, &mut area) };
        let margin = self.scale(MARGIN);
        let track = area.bottom - 2 * margin;
        let length = (track * extent.visible / extent.total)
            .max(self.scale(SHORTEST_HANDLE))
            .min(track);
        let travel = track - length;
        let top = margin + travel * extent.first / (extent.total - extent.visible);
        let wide = self.hot.get() || self.held.get().is_some();
        let width = self.scale(if wide { HANDLE_UNDER_MOUSE } else { HANDLE });
        let left = (area.right - width) / 2;
        Some((RECT { left, top, right: left + width, bottom: top + length }, travel))
    }

    fn paint(&self) {
        canvas::buffered(self.window, |context, area| {
            let canvas = Canvas::new(context);
            canvas.fill(area, 0, theme::SUNKEN);
            if let Some((handle, _)) = self.handle_area() {
                let radius = (handle.right - handle.left) / 2;
                canvas.fill(handle, radius, theme::FIELD);
            }
        });
    }

    /// Takes the handle, or moves a screenful towards the click.
    fn press(&self, y: i32) {
        let Some((handle, _)) = self.handle_area() else { return };
        let Extent { visible, first, .. } = self.extent.get();
        if y < handle.top {
            self.scroll_to(first - visible);
        } else if y >= handle.bottom {
            self.scroll_to(first + visible);
        } else {
            self.held.set(Some((y, first)));
            unsafe { SetCapture(self.window) };
        }
    }

    fn move_mouse(&self, y: i32) {
        if let Some((from, first)) = self.held.get() {
            if let Some((_, travel)) = self.handle_area() {
                let extent = self.extent.get();
                let rows = (y - from) * (extent.total - extent.visible) / travel.max(1);
                self.scroll_to(first + rows);
            }
        } else if !self.hot.replace(true) {
            let mut leave = TRACKMOUSEEVENT {
                cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                dwFlags: TME_LEAVE,
                hwndTrack: self.window,
                dwHoverTime: 0,
            };
            // Without it the handle only stays wide.
            let _ = unsafe { TrackMouseEvent(&mut leave) };
            controls::redraw(self.window);
        }
    }

    fn let_go(&self) {
        if self.held.take().is_some() {
            controls::redraw(self.window);
        }
    }
}

impl Handler for ScrollBar {
    fn handle(
        &self,
        _window: HWND,
        message: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> Option<LRESULT> {
        let y = i32::from((lparam.0 >> 16) as u16 as i16);
        match message {
            WM_PAINT => self.paint(),
            WM_ERASEBKGND => return Some(LRESULT(1)),
            WM_MOUSEMOVE => self.move_mouse(y),
            WM_MOUSELEAVE => {
                self.hot.set(false);
                controls::redraw(self.window);
            }
            WM_LBUTTONDOWN => self.press(y),
            WM_LBUTTONUP => {
                let _ = unsafe { ReleaseCapture() };
                self.let_go();
            }
            WM_CAPTURECHANGED => self.let_go(),
            WM_MOUSEWHEEL => self.turn_wheel(wparam),
            _ => return None,
        }
        Some(LRESULT(0))
    }
}

fn line_height(control: HWND) -> i32 {
    let font = HGDIOBJ(controls::send(control, WM_GETFONT, 0, 0) as *mut _);
    let mut metrics = TEXTMETRICW::default();
    unsafe {
        let context = GetDC(Some(control));
        let previous = SelectObject(context, font);
        // A height of zero is taken as one by the caller.
        let _ = GetTextMetricsW(context, &mut metrics);
        SelectObject(context, previous);
        ReleaseDC(Some(control), context);
    }
    metrics.tmHeight
}

/// Watches the control for whatever the bar has to follow.
unsafe extern "system" fn procedure(
    control: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _id: usize,
    held: usize,
) -> LRESULT {
    let bar = held as *const ScrollBar;
    match message {
        WM_MOUSEWHEEL => {
            unsafe { (*bar).turn_wheel(wparam) };
            LRESULT(0)
        }
        WM_NCDESTROY => unsafe {
            let _ = RemoveWindowSubclass(control, Some(procedure), SUBCLASS);
            drop(Rc::from_raw(bar));
            DefSubclassProc(control, message, wparam, lparam)
        },
        WM_PAINT | WM_SIZE | WM_SETFONT | WM_SETTEXT | EM_REPLACESEL | LB_ADDSTRING
        | LB_RESETCONTENT | LB_SETTOPINDEX => unsafe {
            let result = DefSubclassProc(control, message, wparam, lparam);
            (*bar).sync();
            result
        },
        _ => unsafe { DefSubclassProc(control, message, wparam, lparam) },
    }
}
