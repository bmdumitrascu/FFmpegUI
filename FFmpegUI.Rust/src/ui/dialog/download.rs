//! How far the FFmpeg download is.

use std::cell::Cell;

use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Gdi::{DT_LEFT, DT_SINGLELINE, DT_VCENTER};

use super::Body;
use crate::ui::painter::Painter;
use crate::ui::skin::Skin;
use crate::ui::theme;

const HEIGHT: i32 = 40;

pub struct DownloadBody {
    status: Cell<&'static str>,
    percent: Cell<Option<f64>>,
}

impl Default for DownloadBody {
    fn default() -> Self {
        Self { status: Cell::new("Preparing download..."), percent: Cell::new(None) }
    }
}

impl DownloadBody {
    /// With no percentage the bar stays where it is.
    pub fn update(&self, status: &'static str, percent: Option<f64>) {
        self.status.set(status);
        if percent.is_some() {
            self.percent.set(percent);
        }
    }
}

impl Body for DownloadBody {
    fn height(&self, skin: &Skin, _width: i32) -> i32 {
        skin.scale(HEIGHT)
    }

    fn create(&self, _window: HWND, _skin: &Skin, _area: RECT) -> windows::core::Result<()> {
        Ok(())
    }

    fn paint(&self, painter: &Painter, area: RECT, _focused_id: i32) {
        let text = RECT { bottom: area.top + painter.scale(20), ..area };
        let format = DT_LEFT | DT_VCENTER | DT_SINGLELINE;
        let status = self.status.get();
        painter.canvas.text(status, text, painter.fonts.text, theme::TEXT, format);
        let top = area.bottom - painter.scale(6);
        let bar = RECT { top, bottom: top + painter.scale(4), ..area };
        let fraction = self.percent.get().unwrap_or(0.0) / 100.0;
        painter.bar(bar, fraction, theme::PROGRESS);
    }
}
