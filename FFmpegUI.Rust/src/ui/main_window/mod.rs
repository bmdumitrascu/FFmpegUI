//! The main window: shows a screen, and turns what the user does into commands.

mod console;
mod field_hover;
mod file_list;
mod input;
mod layout;
mod paint;
mod show;
mod stream_list;
mod title_icons;
mod tooltip;
mod watermark;
mod widgets;

use std::cell::{Cell, RefCell};

use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow,
};
use windows::Win32::UI::HiDpi::AdjustWindowRectExForDpi;
use windows::Win32::UI::Shell::DragAcceptFiles;
use windows::Win32::UI::WindowsAndMessaging::{
    GetClientRect, SW_SHOW, SetForegroundWindow, SetWindowPos, ShowWindow, WINDOW_EX_STYLE,
    WS_CLIPCHILDREN, WS_OVERLAPPEDWINDOW,
};

use field_hover::FieldHover;
pub use input::Input;
use layout::{Layout, Shape};
use widgets::Widgets;

use super::controls;
use super::screen::Screen;
use super::skin::Skin;
use super::window::{self, Style};
use crate::convert::monitor::IDLE_TITLE;

/// The size of the inside it opens at, at 100 % scaling: with the title bar, the WPF window's.
const SIZE: [i32; 2] = [970, 769];
/// As narrow as the inside gets.
const NARROWEST: i32 = 970;

pub struct MainWindow {
    window: HWND,
    skin: Skin,
    widgets: Widgets,
    /// What is on screen now; the drawing reads it.
    shown: RefCell<Screen>,
    layout: Cell<Layout>,
    shape: Cell<Option<Shape>>,
    /// Set while the controls are being filled, when what they report is not the user's.
    updating: Cell<bool>,
    /// How far the spinner has turned.
    turned: Cell<f32>,
    hover: FieldHover,
}

impl MainWindow {
    /// A hidden window with its controls. The caller gives it its handler, then opens it.
    pub fn new() -> windows::core::Result<Self> {
        let style = Style {
            style: WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN,
            ex_style: WINDOW_EX_STYLE(0),
        };
        let window = window::create(style, IDLE_TITLE, None)?;
        let skin = Skin::new(window);
        let widgets = Widgets::new(window)?;
        unsafe { DragAcceptFiles(window, true) };
        Ok(Self {
            window,
            skin,
            widgets,
            shown: RefCell::default(),
            layout: Cell::default(),
            shape: Cell::new(None),
            updating: Cell::new(false),
            turned: Cell::new(0.0),
            hover: FieldHover::default(),
        })
    }

    pub fn window(&self) -> HWND {
        self.window
    }

    /// The console, which is filled directly: its text is too large to compare.
    pub fn show_text(&self, text: &str) {
        self.widgets.console.show(text);
    }

    pub fn append_text(&self, line: &str) {
        self.widgets.console.append(line);
    }

    /// Shows the window in the middle of its screen.
    pub fn open(&self) {
        self.apply_scale();
        let work = self.work_area();
        let [width, height] = self.outer_size(SIZE);
        let width = width.min(work.right - work.left);
        let height = height.min(work.bottom - work.top);
        let x = work.left + (work.right - work.left - width) / 2;
        let y = work.top + (work.bottom - work.top - height) / 2;
        unsafe {
            // Failing leaves the window where it was created.
            let _ = SetWindowPos(self.window, None, x, y, width, height, Default::default());
            let _ = ShowWindow(self.window, SW_SHOW);
            let _ = SetForegroundWindow(self.window);
        }
    }

    /// The size of the whole window around an inside of this size at 100 % scaling.
    fn outer_size(&self, inside: [i32; 2]) -> [i32; 2] {
        let [width, height] = inside.map(|value| self.skin.scale(value));
        let mut area = RECT { left: 0, top: 0, right: width, bottom: height };
        let ex_style = WINDOW_EX_STYLE(0);
        // Failing leaves the inside a little smaller than asked.
        let _ = unsafe {
            AdjustWindowRectExForDpi(&mut area, WS_OVERLAPPEDWINDOW, false, ex_style, self.skin.dpi())
        };
        [area.right - area.left, area.bottom - area.top]
    }

    fn work_area(&self) -> RECT {
        let mut info =
            MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        unsafe {
            let monitor = MonitorFromWindow(self.window, MONITOR_DEFAULTTONEAREST);
            let _ = GetMonitorInfoW(monitor, &mut info);
        }
        info.rcWork
    }

    /// Gives the controls the fonts and row heights of the current scaling.
    fn apply_scale(&self) {
        let scale = |value| self.skin.scale(value);
        self.widgets.set_fonts(&self.skin.fonts());
        self.widgets.files.set_scale(scale);
        title_icons::set(self.window, self.skin.dpi());
        self.lay_out();
    }

    fn lay_out(&self) {
        let mut area = RECT::default();
        let _ = unsafe { GetClientRect(self.window, &mut area) };
        if area.right == 0 {
            return;
        }
        let shown = self.shown.borrow();
        let shape = Shape {
            width: area.right,
            height: area.bottom,
            dpi: self.skin.dpi(),
            stream_count: shown.item.streams.len(),
            running: shown.run.running,
        };
        drop(shown);
        let layout = Layout::new(shape);
        self.shape.set(Some(shape));
        self.layout.set(layout);
        self.widgets.place(&layout, |value| self.skin.scale(value));
        controls::redraw_all(self.window);
    }
}
