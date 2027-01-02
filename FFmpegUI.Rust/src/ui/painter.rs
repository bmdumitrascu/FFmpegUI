//! Draws buttons, checkboxes, fields and progress the way the WPF version does.

use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Gdi::{
    DT_CENTER, DT_END_ELLIPSIS, DT_LEFT, DT_NOPREFIX, DT_SINGLELINE, DT_VCENTER,
};

use super::canvas::Canvas;
use super::fonts::Fonts;
use super::theme::{self, Rgb};

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Standard,
    /// A single symbol on a button, in its colour.
    Icon(&'static str, Rgb),
    /// Shows the current choice; an arrow says there are others.
    Dropdown,
    /// The arrow at the end of a field that can also be typed into.
    Arrow,
    Checkbox,
}

#[derive(Clone, Copy, Default)]
pub struct State {
    pub hot: bool,
    pub pressed: bool,
    pub checked: bool,
    pub disabled: bool,
    /// The control has the keyboard, and the user is using the keyboard.
    pub focus_ring: bool,
}

impl State {
    /// The mouse is on it, which a press keeps showing.
    fn under_mouse(self) -> bool {
        !self.disabled && (self.hot || self.pressed)
    }
}

const RADIUS: i32 = 3;

pub struct Painter<'a> {
    pub canvas: &'a Canvas,
    pub fonts: &'a Fonts,
    pub dpi: u32,
}

impl Painter<'_> {
    pub fn scale(&self, value: i32) -> i32 {
        value * self.dpi as i32 / 96
    }

    /// A control over a surface of the given colour.
    pub fn control(&self, kind: Kind, area: RECT, label: &str, state: State, surface: Rgb) {
        self.canvas.fill(area, 0, surface);
        match kind {
            Kind::Standard => self.push_button(area, label, state),
            Kind::Icon(symbol, color) => self.icon_button(area, symbol, color, state),
            Kind::Dropdown => self.dropdown(area, label, state),
            Kind::Arrow => self.field_arrow(area, state),
            Kind::Checkbox => self.checkbox(area, label, state),
        }
        if state.focus_ring {
            let radius = self.scale(RADIUS + 1);
            self.canvas.outline(area, radius, theme::CONTROL_TEXT, self.scale(1));
        }
    }

    /// The frame of a text field, blue while the keyboard or the mouse is on it.
    pub fn field(&self, area: RECT, lit: bool, disabled: bool) {
        let fill = if disabled { theme::SUNKEN } else { theme::FIELD };
        let edge = if lit && !disabled { theme::HOVER } else { theme::FIELD_BORDER };
        self.frame(area, fill, edge);
    }

    /// The 20 pixel box of a checkbox.
    pub fn check_box(&self, mark: RECT, state: State) {
        let fill = if state.disabled { theme::SUNKEN } else { theme::FIELD };
        let edge = if state.under_mouse() { theme::HOVER } else { theme::FIELD_BORDER };
        self.frame(mark, fill, edge);
        if state.checked {
            let color = if state.disabled { theme::CHECK_DISABLED } else { theme::CHECK };
            self.tick(mark.left, mark.top, color);
        }
    }

    /// The tick of a 20 pixel box whose corner is given.
    pub fn tick(&self, left: i32, top: i32, color: Rgb) {
        let through = [(6, 10), (9, 13), (14, 7)]
            .map(|(x, y)| ((left + self.scale(x)) as f32, (top + self.scale(y)) as f32));
        self.canvas.polyline(&through, color, self.scale(3) as f32);
    }

    /// A progress bar, `fraction` of it filled.
    pub fn bar(&self, area: RECT, fraction: f64, color: Rgb) {
        self.canvas.fill(area, 0, theme::FIELD);
        let width = f64::from(area.right - area.left) * fraction.clamp(0.0, 1.0);
        self.canvas.fill(RECT { right: area.left + width as i32, ..area }, 0, color);
        self.canvas.outline(area, 0, theme::FIELD_BORDER, self.scale(1));
    }

    /// The line of a dropdown list that the mouse or the arrow keys are on.
    pub fn highlight(&self, area: RECT) {
        let inner = RECT { left: area.left + self.scale(2), right: area.right - self.scale(2), ..area };
        self.canvas.fill(inner, 0, theme::HOVER);
        let edge = RECT { right: inner.left + self.scale(2), ..inner };
        self.canvas.fill(edge, 0, theme::HOVER_EDGE);
    }

    fn frame(&self, area: RECT, fill: Rgb, edge: Rgb) {
        let radius = self.scale(RADIUS);
        self.canvas.fill(area, radius, fill);
        self.canvas.outline(area, radius, edge, self.scale(1));
    }

    fn button_frame(&self, area: RECT, state: State) {
        let (fill, edge) = match state {
            State { disabled: true, .. } => (theme::SUNKEN, theme::SUNKEN),
            _ if state.under_mouse() => (theme::HOVER, theme::HOVER),
            _ => (theme::BUTTON, theme::BUTTON_BORDER),
        };
        self.frame(area, fill, edge);
    }

    fn push_button(&self, area: RECT, label: &str, state: State) {
        self.button_frame(area, state);
        let format = DT_CENTER | DT_VCENTER | DT_SINGLELINE;
        self.canvas.text(label, area, self.fonts.label, text_color(state), format);
    }

    fn icon_button(&self, area: RECT, symbol: &str, color: Rgb, state: State) {
        self.button_frame(area, state);
        let color = if state.disabled { theme::FAINT_TEXT } else { color };
        let format = DT_CENTER | DT_VCENTER | DT_SINGLELINE;
        self.canvas.text(symbol, area, self.fonts.small_icons, color, format);
    }

    fn dropdown(&self, area: RECT, label: &str, state: State) {
        let fill = if state.disabled { theme::SUNKEN } else { theme::FIELD };
        let edge = if state.under_mouse() { theme::HOVER } else { theme::FIELD_BORDER };
        self.frame(area, fill, edge);
        let arrow = RECT { left: area.right - self.scale(27), ..area };
        let text = RECT { left: area.left + self.scale(10), right: arrow.left, ..area };
        let format = DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX | DT_END_ELLIPSIS;
        self.canvas.text(label, text, self.fonts.text, text_color(state), format);
        self.arrow(arrow, state);
    }

    fn field_arrow(&self, area: RECT, state: State) {
        if state.disabled {
            self.canvas.fill(area, 0, theme::SUNKEN);
        }
        self.arrow(area, state);
    }

    /// A small triangle pointing down, in the middle of the area.
    fn arrow(&self, area: RECT, state: State) {
        let x = (area.left + area.right) as f32 / 2.0;
        let y = (area.top + area.bottom) as f32 / 2.0;
        let half = self.scale(9) as f32 / 2.0;
        let rise = self.scale(5) as f32 / 2.0;
        let corners = [(x - half, y - rise), (x + half, y - rise), (x, y + rise)];
        self.canvas.polygon(&corners, text_color(state));
    }

    /// A box on the left with its label beside it.
    fn checkbox(&self, area: RECT, label: &str, state: State) {
        let size = self.scale(20);
        let left = area.left + self.scale(2);
        let top = area.top + (area.bottom - area.top - size) / 2;
        let mark = RECT { left, top, right: left + size, bottom: top + size };
        self.check_box(mark, state);
        let text_area = RECT { left: mark.right + self.scale(8), ..area };
        let format = DT_LEFT | DT_VCENTER | DT_SINGLELINE;
        self.canvas.text(label, text_area, self.fonts.label, text_color(state), format);
    }
}

fn text_color(state: State) -> Rgb {
    if state.disabled { theme::FAINT_TEXT } else { theme::CONTROL_TEXT }
}
