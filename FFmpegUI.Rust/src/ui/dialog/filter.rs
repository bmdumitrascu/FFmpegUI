//! The filter's conditions.

use std::cell::Cell;

use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Gdi::{DT_LEFT, DT_SINGLELINE, DT_VCENTER};
use windows::Win32::UI::WindowsAndMessaging::{BS_AUTOCHECKBOX, ES_AUTOHSCROLL, WS_TABSTOP};
use windows::core::{PCWSTR, w};

use super::Body;
use crate::model::filter::Filter;
use crate::ui::controls;
use crate::ui::painter::{Kind, Painter};
use crate::ui::skin::Skin;
use crate::ui::theme::{self, Rgb};

const SIZE_ID: i32 = 100;
const BITRATE_ID: i32 = 101;
const MULTIPLE_ID: i32 = 102;
const MULTICHANNEL_ID: i32 = 103;

const LABEL: i32 = 20;
const FIELD: i32 = 32;
const GAP: i32 = 12;
/// A number field with its label above it, and the gap below.
const NUMBER: i32 = LABEL + 4 + FIELD + GAP;
const HEIGHT: i32 = 2 * NUMBER + 32 + GAP + 32;

#[derive(Default)]
pub struct FilterBody {
    /// The size field, the bitrate field and the two checkboxes, once created.
    controls: Cell<[HWND; 4]>,
    entered: Cell<Filter>,
}

impl FilterBody {
    /// What had been entered when the dialog closed.
    pub fn filter(&self) -> Filter {
        self.entered.get()
    }
}

/// Where a number field's frame lies, by its position.
fn field_area(scale: impl Fn(i32) -> i32, area: RECT, index: i32) -> RECT {
    let top = area.top + scale(index * NUMBER + LABEL + 4);
    RECT { top, bottom: top + scale(FIELD), ..area }
}

impl Body for FilterBody {
    fn height(&self, skin: &Skin, _width: i32) -> i32 {
        skin.scale(HEIGHT)
    }

    fn create(&self, window: HWND, skin: &Skin, area: RECT) -> windows::core::Result<()> {
        let scale = |value| skin.scale(value);
        let place = |class: PCWSTR, label: PCWSTR, style: u32, id, area| {
            let control = controls::create(window, class, label, style | WS_TABSTOP.0, id)?;
            controls::set_font(control, skin.fonts().text);
            controls::place(control, area);
            windows::core::Result::Ok(control)
        };
        let number = |id, index| {
            let frame = field_area(scale, area, index);
            let inner = RECT {
                left: frame.left + scale(11),
                top: frame.top + scale(6),
                right: frame.right - scale(11),
                bottom: frame.bottom - scale(6),
            };
            place(w!("EDIT"), w!(""), ES_AUTOHSCROLL as u32, id, inner)
        };
        let checkbox = |label, id, row: i32| {
            let top = area.top + scale(2 * NUMBER + row * (32 + GAP));
            let spot = RECT { top, bottom: top + scale(32), ..area };
            place(w!("BUTTON"), label, BS_AUTOCHECKBOX as u32, id, spot)
        };
        self.controls.set([
            number(SIZE_ID, 0)?,
            number(BITRATE_ID, 1)?,
            checkbox(w!("Has multiple audio streams"), MULTIPLE_ID, 0)?,
            checkbox(w!("Has multi-channel audio (>2)"), MULTICHANNEL_ID, 1)?,
        ]);
        Ok(())
    }

    // An empty or unreadable number asks for nothing.
    fn closing(&self) {
        let [size, bitrate, multiple, multichannel] = self.controls.get();
        let number = |field| {
            let text = controls::text(field).trim().replace(',', ".");
            text.parse::<f64>().ok().filter(|value| *value >= 0.0)
        };
        self.entered.set(Filter {
            size_mb_at_least: number(size),
            video_kbps_at_least: number(bitrate),
            multiple_audio: controls::is_checked(multiple),
            multichannel_audio: controls::is_checked(multichannel),
        });
    }

    fn paint(&self, painter: &Painter, area: RECT, focused_id: i32) {
        let labels = [
            ("File size greater than (MB)", SIZE_ID),
            ("Video bitrate greater than (kb/s)", BITRATE_ID),
        ];
        for (index, (label, id)) in labels.into_iter().enumerate() {
            let frame = field_area(|value| painter.scale(value), area, index as i32);
            let text = RECT {
                top: frame.top - painter.scale(LABEL + 4),
                bottom: frame.top - painter.scale(4),
                ..frame
            };
            let format = DT_LEFT | DT_VCENTER | DT_SINGLELINE;
            painter.canvas.text(label, text, painter.fonts.text, theme::TEXT, format);
            painter.field(frame, focused_id == id, false);
        }
    }

    fn look(&self, id: i32) -> Option<(Kind, Rgb)> {
        matches!(id, MULTIPLE_ID | MULTICHANNEL_ID).then_some((Kind::Checkbox, theme::BACKGROUND))
    }
}
