//! Dialogs in the shape of Windows 11's: a card with a title and a strip of buttons, over a
//! dimmed window.

mod download;
mod filter;
mod message;
mod smoke;

use std::cell::Cell;
use std::rc::Rc;

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{ClientToScreen, DT_LEFT, DT_SINGLELINE, DT_VCENTER, HDC};
use windows::Win32::UI::Input::KeyboardAndMouse::{EnableWindow, SetFocus};
use windows::Win32::UI::WindowsAndMessaging::{
    BS_PUSHBUTTON, DestroyWindow, EN_KILLFOCUS, EN_SETFOCUS, GetClientRect, IDCANCEL, IDOK,
    SW_SHOW, SetForegroundWindow, SetWindowPos, ShowWindow, WINDOW_EX_STYLE, WM_CLOSE,
    WM_COMMAND, WM_CTLCOLOREDIT, WM_CTLCOLORSTATIC, WM_ERASEBKGND, WM_NOTIFY, WM_PAINT,
    WS_CLIPCHILDREN, WS_POPUP, WS_TABSTOP,
};
use windows::core::{HSTRING, PCWSTR, w};

pub use download::DownloadBody;
pub use filter::FilterBody;
pub use message::MessageBody;

use super::controls;
use super::painter::{Kind, Painter};
use super::skin::Skin;
use super::theme::{self, Rgb};
use super::window::{self, Handler, Style};

const WIDTH: i32 = 420;
const PADDING: i32 = 24;
const TITLE_HEIGHT: i32 = 28;
const TITLE_GAP: i32 = 12;
/// The strip the buttons lie on.
const FOOTER: i32 = 80;
const BUTTON_HEIGHT: i32 = 32;
const BUTTON_GAP: i32 = 8;

/// What a dialog holds between its title and its buttons.
pub trait Body {
    /// Its height in pixels, for a width in pixels.
    fn height(&self, skin: &Skin, width: i32) -> i32;
    fn create(&self, window: HWND, skin: &Skin, area: RECT) -> windows::core::Result<()>;
    /// The last chance to read its controls.
    fn closing(&self) {}
    fn paint(&self, _painter: &Painter, _area: RECT, _focused_id: i32) {}
    /// How a checkbox of the body is drawn.
    fn look(&self, _id: i32) -> Option<(Kind, Rgb)> {
        None
    }
}

#[derive(Clone, Copy)]
pub struct Button {
    pub label: &'static str,
    /// `IDOK` for the main one, which Enter presses; `IDCANCEL` for the one Escape presses.
    pub id: i32,
    /// Has the keyboard when the dialog opens.
    pub main: bool,
}

pub const OK: Button = Button { label: "OK", id: IDCANCEL.0, main: false };
pub const YES: Button = Button { label: "Yes", id: IDOK.0, main: true };
pub const NO: Button = Button { label: "No", id: IDCANCEL.0, main: false };
pub const APPLY: Button = Button { label: "Apply", id: IDOK.0, main: true };
pub const CANCEL: Button = Button { label: "Cancel", id: IDCANCEL.0, main: false };

pub struct Dialog {
    window: HWND,
    owner: HWND,
    title: String,
    body: Rc<dyn Body>,
    buttons: Vec<Button>,
    skin: Skin,
    answer: Cell<Option<i32>>,
    focused_field: Cell<i32>,
}

impl Dialog {
    pub fn new(
        owner: HWND,
        title: &str,
        body: Rc<dyn Body>,
        buttons: &[Button],
    ) -> windows::core::Result<Rc<Self>> {
        let style = Style { style: WS_POPUP | WS_CLIPCHILDREN, ex_style: WINDOW_EX_STYLE(0) };
        let shade = smoke::create(owner)?;
        let window = window::create(style, title, Some(shade))?;
        let dialog = Rc::new(Self {
            window,
            owner,
            title: title.to_string(),
            body,
            buttons: buttons.to_vec(),
            skin: Skin::new(window),
            answer: Cell::new(None),
            focused_field: Cell::new(0),
        });
        window::set_handler(window, dialog.clone());
        dialog.lay_out()?;
        Ok(dialog)
    }

    /// Shows the dialog until a button is pressed or `close` is called; returns the id.
    pub fn run(&self) -> i32 {
        unsafe {
            let _ = EnableWindow(self.owner, false);
            let _ = ShowWindow(self.window, SW_SHOW);
            let _ = SetForegroundWindow(self.window);
        }
        window::run_loop(|| self.answer.get().is_some());
        self.body.closing();
        let shade = smoke::owner_of(self.window);
        unsafe {
            // Before the windows go, so that the owner gets the focus back.
            let _ = EnableWindow(self.owner, true);
            let _ = SetForegroundWindow(self.owner);
            let _ = DestroyWindow(self.window);
            let _ = DestroyWindow(shade);
        }
        self.answer.get().unwrap_or(IDCANCEL.0)
    }

    pub fn close(&self) {
        self.answer.set(Some(IDCANCEL.0));
    }

    /// Redraws after the body's content changed.
    pub fn refresh(&self) {
        controls::redraw(self.window);
    }

    /// Sizes the dialog for its body, centres it on the owner and creates the controls.
    fn lay_out(&self) -> windows::core::Result<()> {
        let scale = |value| self.skin.scale(value);
        let width = scale(WIDTH);
        let inner = width - 2 * scale(PADDING);
        let body_height = self.body.height(&self.skin, inner);
        let footer = if self.buttons.is_empty() { 0 } else { scale(FOOTER) };
        let top = scale(PADDING + TITLE_HEIGHT + TITLE_GAP);
        let height = top + body_height + scale(PADDING) + footer;

        let mut area = RECT::default();
        let _ = unsafe { GetClientRect(self.owner, &mut area) };
        let mut corner = POINT::default();
        let _ = unsafe { ClientToScreen(self.owner, &mut corner) };
        let x = corner.x + (area.right - width) / 2;
        let y = corner.y + (area.bottom - height) / 2;
        unsafe { SetWindowPos(self.window, None, x, y, width, height, Default::default())? };

        let left = scale(PADDING);
        let body = RECT { left, top, right: left + inner, bottom: top + body_height };
        self.body.create(self.window, &self.skin, body)?;
        self.create_buttons(width, height)
    }

    // Buttons share the strip in halves; a lone one takes the right half.
    fn create_buttons(&self, width: i32, height: i32) -> windows::core::Result<()> {
        let scale = |value| self.skin.scale(value);
        let slot = (width - 2 * scale(PADDING) - scale(BUTTON_GAP)) / 2;
        let first_slot = 2usize.saturating_sub(self.buttons.len());
        let top = height - scale(FOOTER) + scale(PADDING);
        for (index, button) in self.buttons.iter().enumerate() {
            let label = HSTRING::from(button.label);
            let control = controls::create(
                self.window,
                w!("BUTTON"),
                PCWSTR(label.as_ptr()),
                BS_PUSHBUTTON as u32 | WS_TABSTOP.0,
                button.id,
            )?;
            let left = scale(PADDING) + (first_slot + index) as i32 * (slot + scale(BUTTON_GAP));
            let area = RECT { left, top, right: left + slot, bottom: top + scale(BUTTON_HEIGHT) };
            controls::place(control, area);
            controls::set_font(control, self.skin.fonts().label);
            if button.main || self.buttons.len() == 1 {
                let _ = unsafe { SetFocus(Some(control)) };
            }
        }
        Ok(())
    }

    fn paint(&self, painter: &Painter) {
        let mut area = RECT::default();
        let _ = unsafe { GetClientRect(self.window, &mut area) };
        let footer = if self.buttons.is_empty() { 0 } else { painter.scale(FOOTER) };
        let strip = RECT { top: area.bottom - footer, ..area };
        painter.canvas.fill(strip, 0, theme::SUNKEN);
        let left = painter.scale(PADDING);
        let title = RECT {
            left,
            top: painter.scale(PADDING),
            right: area.right - left,
            bottom: painter.scale(PADDING + TITLE_HEIGHT),
        };
        let format = DT_LEFT | DT_VCENTER | DT_SINGLELINE;
        painter.canvas.text(&self.title, title, painter.fonts.title, theme::TEXT, format);
        let body = RECT {
            left,
            top: painter.scale(PADDING + TITLE_HEIGHT + TITLE_GAP),
            right: area.right - left,
            bottom: area.bottom - footer - painter.scale(PADDING),
        };
        self.body.paint(painter, body, self.focused_field.get());
    }

    fn look(&self, id: i32) -> Option<(Kind, Rgb)> {
        match self.buttons.iter().find(|button| button.id == id) {
            Some(_) => Some((Kind::Standard, theme::SUNKEN)),
            None => self.body.look(id),
        }
    }

    fn command(&self, wparam: WPARAM) {
        let id = (wparam.0 & 0xFFFF) as i32;
        let notice = ((wparam.0 >> 16) & 0xFFFF) as u32;
        if notice == EN_SETFOCUS || notice == EN_KILLFOCUS {
            self.focused_field.set(if notice == EN_SETFOCUS { id } else { 0 });
            self.refresh();
        } else if id == IDOK.0 {
            // Enter presses the main button, or the only one.
            let main = self.buttons.iter().find(|button| button.id == IDOK.0);
            if let Some(button) = main.or(self.buttons.first()) {
                self.answer.set(Some(button.id));
            }
        } else if id == IDCANCEL.0 && !self.buttons.is_empty() {
            self.answer.set(Some(id));
        }
    }
}

impl Handler for Dialog {
    fn handle(
        &self,
        window: HWND,
        message: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> Option<LRESULT> {
        let context = HDC(wparam.0 as *mut _);
        match message {
            WM_PAINT => self.skin.paint(window, theme::BACKGROUND, |painter| self.paint(painter)),
            WM_ERASEBKGND => return Some(LRESULT(1)),
            WM_COMMAND => self.command(wparam),
            WM_NOTIFY => return self.skin.draw_button(lparam, |id| self.look(id)),
            WM_CTLCOLOREDIT => {
                return Some(self.skin.colors(context, theme::TEXT, theme::FIELD));
            }
            WM_CTLCOLORSTATIC => {
                return Some(self.skin.colors(context, theme::TEXT, theme::BACKGROUND));
            }
            // Alt+F4; the download cannot be left halfway.
            WM_CLOSE if !self.buttons.is_empty() => self.close(),
            WM_CLOSE => {}
            _ => return None,
        }
        Some(LRESULT(0))
    }
}
