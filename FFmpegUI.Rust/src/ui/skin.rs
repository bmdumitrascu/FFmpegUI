//! Applies the theme to one window: its frame, its painting and its controls.

use std::cell::{Cell, Ref, RefCell};

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT};
use windows::Win32::Graphics::Dwm::{
    DWMWA_BORDER_COLOR, DWMWA_CAPTION_COLOR, DWMWA_USE_IMMERSIVE_DARK_MODE,
    DWMWA_TEXT_COLOR, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND, DWMWINDOWATTRIBUTE,
    DwmSetWindowAttribute,
};
use windows::Win32::Graphics::Gdi::{
    CreateSolidBrush, DeleteObject, HBRUSH, HDC, SetBkColor, SetTextColor,
};
use windows::Win32::UI::Controls::{
    CDDS_PREPAINT, CDIS_DISABLED, CDIS_FOCUS, CDIS_HOT, CDIS_SELECTED, CDRF_DODEFAULT,
    CDRF_SKIPDEFAULT, NM_CUSTOMDRAW, NMCUSTOMDRAW, NMHDR,
};
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::WindowsAndMessaging::{SendMessageW, UISF_HIDEFOCUS, WM_QUERYUISTATE};
use windows::core::BOOL;

use super::canvas::{self, Canvas};
use super::controls;
use super::fonts::Fonts;
use super::painter::{Kind, Painter, State};
use super::theme::{self, Rgb};

pub struct Skin {
    dpi: Cell<u32>,
    fonts: RefCell<Fonts>,
    /// Handed to controls, which need them to outlive the message.
    brushes: RefCell<Vec<(Rgb, HBRUSH)>>,
}

impl Skin {
    /// Also rounds the window's corners and gives it a dark frame and title bar.
    pub fn new(window: HWND) -> Self {
        set_attribute(window, DWMWA_USE_IMMERSIVE_DARK_MODE, &BOOL::from(true));
        set_attribute(window, DWMWA_WINDOW_CORNER_PREFERENCE, &DWMWCP_ROUND);
        set_attribute(window, DWMWA_CAPTION_COLOR, &theme::BACKGROUND.colorref());
        set_attribute(window, DWMWA_TEXT_COLOR, &theme::TEXT.colorref());
        set_attribute(window, DWMWA_BORDER_COLOR, &theme::BUTTON.colorref());
        let dpi = unsafe { GetDpiForWindow(window) }.max(96);
        Self {
            dpi: Cell::new(dpi),
            fonts: RefCell::new(Fonts::new(dpi)),
            brushes: RefCell::default(),
        }
    }

    pub fn dpi(&self) -> u32 {
        self.dpi.get()
    }

    pub fn fonts(&self) -> Ref<'_, Fonts> {
        self.fonts.borrow()
    }

    pub fn scale(&self, value: i32) -> i32 {
        value * self.dpi.get() as i32 / 96
    }

    pub fn set_dpi(&self, dpi: u32) {
        if self.dpi.replace(dpi) != dpi {
            self.fonts.replace(Fonts::new(dpi));
        }
    }

    /// Paints the window off screen first, over `background`, so nothing flickers.
    pub fn paint(&self, window: HWND, background: Rgb, draw: impl FnOnce(&Painter)) {
        canvas::buffered(window, |memory, area| {
            self.draw_on(memory, |painter| {
                painter.canvas.fill(area, 0, background);
                draw(painter);
            });
        });
    }

    /// Runs `draw` on a device context Windows handed out.
    pub fn draw_on(&self, context: HDC, draw: impl FnOnce(&Painter)) {
        let canvas = Canvas::new(context);
        let fonts = self.fonts.borrow();
        draw(&Painter { canvas: &canvas, fonts: &fonts, dpi: self.dpi.get() });
    }

    /// Answers a control that asks for its colours.
    pub fn colors(&self, context: HDC, text: Rgb, behind: Rgb) -> LRESULT {
        unsafe {
            SetTextColor(context, text.colorref());
            SetBkColor(context, behind.colorref());
        }
        LRESULT(self.brush(behind).0 as isize)
    }

    /// Answers a button's request to be drawn; `look` gives its kind and what is behind it.
    pub fn draw_button(
        &self,
        lparam: LPARAM,
        look: impl FnOnce(i32) -> Option<(Kind, Rgb)>,
    ) -> Option<LRESULT> {
        // WM_NOTIFY always points at a header; custom draw extends it.
        let header = unsafe { &*(lparam.0 as *const NMHDR) };
        if header.code != NM_CUSTOMDRAW {
            return None;
        }
        let (kind, surface) = look(header.idFrom as i32)?;
        let draw = unsafe { &*(lparam.0 as *const NMCUSTOMDRAW) };
        if draw.dwDrawStage != CDDS_PREPAINT {
            return Some(LRESULT(CDRF_DODEFAULT as isize));
        }
        let label = controls::text(header.hwndFrom);
        let state = button_state(draw, kind);
        self.draw_on(draw.hdc, |painter| painter.control(kind, draw.rc, &label, state, surface));
        Some(LRESULT(CDRF_SKIPDEFAULT as isize))
    }

    fn brush(&self, color: Rgb) -> HBRUSH {
        let mut brushes = self.brushes.borrow_mut();
        if let Some((_, brush)) = brushes.iter().find(|(held, _)| *held == color) {
            return *brush;
        }
        let brush = unsafe { CreateSolidBrush(color.colorref()) };
        brushes.push((color, brush));
        brush
    }
}

impl Drop for Skin {
    fn drop(&mut self) {
        for (_, brush) in self.brushes.get_mut().drain(..) {
            let _ = unsafe { DeleteObject(brush.into()) };
        }
    }
}

fn button_state(draw: &NMCUSTOMDRAW, kind: Kind) -> State {
    let control = draw.hdr.hwndFrom;
    let has = |flag| draw.uItemState.0 & flag != 0;
    // Windows hides focus outlines until the keyboard is used.
    let ui_state = unsafe { SendMessageW(control, WM_QUERYUISTATE, None, None) };
    State {
        hot: has(CDIS_HOT.0),
        pressed: has(CDIS_SELECTED.0),
        checked: kind == Kind::Checkbox && controls::is_checked(control),
        disabled: has(CDIS_DISABLED.0),
        focus_ring: has(CDIS_FOCUS.0) && ui_state.0 as u32 & UISF_HIDEFOCUS == 0,
    }
}

fn set_attribute<T>(window: HWND, attribute: DWMWINDOWATTRIBUTE, value: &T) {
    // Older Windows ignores what it does not know.
    let _ = unsafe {
        DwmSetWindowAttribute(
            window,
            attribute,
            std::ptr::from_ref(value).cast(),
            size_of::<T>() as u32,
        )
    };
}
