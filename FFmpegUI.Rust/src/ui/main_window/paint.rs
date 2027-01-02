//! What the main window draws itself: list and console boxes, labels, field frames and progress.

use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Gdi::{
    DRAW_TEXT_FORMAT, DT_CENTER, DT_END_ELLIPSIS, DT_LEFT, DT_NOPREFIX, DT_RIGHT, DT_SINGLELINE,
    DT_VCENTER, HFONT,
};

use super::layout::Layout;
use crate::ui::painter::Painter;
use crate::ui::screen::Screen;
use crate::ui::theme::{self, Rgb};

const EMPTY_GLYPH: &str = "\u{E8B2}";

pub struct Picture<'a> {
    pub painter: &'a Painter<'a>,
    pub layout: &'a Layout,
    pub screen: &'a Screen,
    /// Which of the input, output and bitrate fields has the keyboard or the mouse.
    pub lit: [bool; 3],
    /// How far the spinner has turned, in degrees.
    pub turned: f32,
}

impl Picture<'_> {
    pub fn paint(&self) {
        self.boxes();
        self.files();
        self.fields();
        self.labels();
        if self.screen.run.running {
            self.progress();
        }
    }

    /// Where the file list and the console stand.
    fn boxes(&self) {
        for area in [self.layout.list_frame, self.layout.console_frame] {
            self.frame(area, theme::SUNKEN);
        }
    }

    /// The header of the file list, and what stands in for an empty list.
    fn files(&self) {
        let (painter, layout) = (self.painter, self.layout);
        let count = match self.screen.files.rows.len() {
            0 => String::new(),
            1 => "1 file".to_string(),
            count => format!("{count} files"),
        };
        self.label(&count, layout.file_count);
        if self.screen.files.filtering {
            let width = painter.scale(2);
            painter.canvas.arc(layout.spinner, self.turned, 100.0, theme::HOVER, width);
        }
        if self.screen.files.rows.is_empty() {
            let area = layout.file_list;
            let middle = (area.top + area.bottom) / 2;
            let icon = RECT { top: middle - painter.scale(40), bottom: middle, ..area };
            let format = DT_CENTER | DT_VCENTER | DT_SINGLELINE;
            let font = painter.fonts.large_icons;
            painter.canvas.text(EMPTY_GLYPH, icon, font, theme::FAINT_TEXT, format);
            let hint = RECT {
                top: middle + painter.scale(8),
                bottom: middle + painter.scale(28),
                ..area
            };
            let font = painter.fonts.label;
            self.line("Drop videos or folders here", hint, font, theme::SECONDARY_TEXT, DT_CENTER);
        }
    }

    fn fields(&self) {
        let (painter, layout, item) = (self.painter, self.layout, &self.screen.item);
        let [input, output, bitrate] = self.lit;
        painter.field(layout.input_field, input, false);
        painter.field(layout.output_field, output, !item.editable);
        painter.field(layout.bitrate_field, bitrate, !item.can_encode);
        let fill = if item.can_choose_streams { theme::FIELD } else { theme::SUNKEN };
        self.frame(layout.stream_frame, fill);
    }

    fn labels(&self) {
        let (painter, layout) = (self.painter, self.layout);
        let named = [
            ("Input file", layout.input_label),
            ("Output file", layout.output_label),
            ("Video stream", layout.video_labels[0]),
            ("Bitrate", layout.video_labels[1]),
            ("Container", layout.video_labels[2]),
            ("Audio streams", layout.audio_title),
            ("Bitrate", layout.audio_labels[0]),
            ("Codec", layout.audio_labels[1]),
        ];
        for (label, area) in named {
            self.label(label, area);
        }
        let (estimate, font) = (&self.screen.item.estimate, painter.fonts.italic);
        self.line(estimate, layout.estimate, font, theme::CHECK_DISABLED, DT_RIGHT);
    }

    fn progress(&self) {
        let (painter, layout, run) = (self.painter, self.layout, &self.screen.run);
        let color = if run.paused { theme::CAUTION } else { theme::PROGRESS };
        painter.bar(layout.bar, run.percent / 100.0, color);
        let percent = format!("{:.0}%", run.percent);
        self.line(&percent, layout.bar, painter.fonts.bold, theme::CONTROL_TEXT, DT_CENTER);
        let font = painter.fonts.text;
        let output = &self.screen.item.output_name;
        self.line(output, layout.run_output, font, theme::FAINT_TEXT, DT_LEFT);
        self.line(&run.status, layout.run_status, font, theme::TEXT, DT_LEFT);
        self.line(&self.screen.item.sizes, layout.run_sizes, font, theme::TEXT, DT_RIGHT);
    }

    fn frame(&self, area: RECT, fill: Rgb) {
        let painter = self.painter;
        let radius = painter.scale(3);
        painter.canvas.fill(area, radius, fill);
        painter.canvas.outline(area, radius, theme::FIELD_BORDER, painter.scale(1));
    }

    fn label(&self, text: &str, area: RECT) {
        self.line(text, area, self.painter.fonts.label, theme::TEXT, DT_LEFT);
    }

    fn line(&self, text: &str, area: RECT, font: HFONT, color: Rgb, align: DRAW_TEXT_FORMAT) {
        let format = DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX | DT_END_ELLIPSIS | align;
        self.painter.canvas.text(text, area, font, color, format);
    }
}
