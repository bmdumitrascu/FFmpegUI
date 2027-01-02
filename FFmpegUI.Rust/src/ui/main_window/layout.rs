//! Where everything goes in the main window, in pixels.

use windows::Win32::Foundation::RECT;

/// What the positions depend on.
#[derive(Clone, Copy, PartialEq)]
pub struct Shape {
    /// The client area, in pixels.
    pub width: i32,
    pub height: i32,
    pub dpi: u32,
    pub stream_count: usize,
    pub running: bool,
}

/// The height of a stream's row.
pub const STREAM_ROW: i32 = 30;

const PAD: i32 = 10;
/// Between the file list and the settings.
const BETWEEN: i32 = 20;
/// The settings keep this width; the file list takes what the window has beyond it.
const SETTINGS_WIDTH: i32 = 580;
/// Where the file list ends in a window too narrow to give it more.
const NARROWEST_COLUMN: i32 = 350;
/// The width of the labels beside the fields.
const LABELS: i32 = 86;
const GAP: i32 = 10;
/// A field or a dropdown.
const CONTROL: i32 = 32;
/// From the input field to the output field, and from one checkbox to the next.
const ROW: i32 = 36;
/// How far below the input field the video and audio rows start.
const VIDEO: i32 = 74;
const AUDIO: i32 = 112;
/// Between the stream list and the bitrate under it.
const UNDER_STREAMS: i32 = 7;
/// The button after the input field.
const BROWSE: i32 = 30;

#[derive(Clone, Copy, Default)]
pub struct Layout {
    pub file_count: RECT,
    pub spinner: RECT,
    pub filter: RECT,
    pub clear: RECT,
    /// The box the file list stands in.
    pub list_frame: RECT,
    pub file_list: RECT,
    pub input_label: RECT,
    pub input_field: RECT,
    pub browse: RECT,
    pub output_label: RECT,
    pub output_field: RECT,
    pub video_labels: [RECT; 3],
    pub video_codec: RECT,
    pub bitrate_field: RECT,
    pub bitrate_drop: RECT,
    pub container: RECT,
    pub audio_title: RECT,
    pub stream_frame: RECT,
    pub audio_labels: [RECT; 2],
    pub audio_bitrate: RECT,
    pub audio_codec: RECT,
    pub stereo: RECT,
    pub normalize: RECT,
    pub subtitles: RECT,
    pub delete_original: RECT,
    pub parallel: RECT,
    pub show_output: RECT,
    pub estimate: RECT,
    pub primary: RECT,
    pub cancel: RECT,
    /// The box the console stands in.
    pub console_frame: RECT,
    pub console: RECT,
    /// The progress bar, which the percentage is written on.
    pub bar: RECT,
    pub run_output: RECT,
    pub run_status: RECT,
    pub run_sizes: RECT,
}

impl Layout {
    pub fn new(shape: Shape) -> Self {
        let width = shape.width * 96 / shape.dpi as i32;
        let height = shape.height * 96 / shape.dpi as i32;
        let mut layout = Self::default();
        let column = (width - SETTINGS_WIDTH - BETWEEN - PAD).max(NARROWEST_COLUMN);
        let bottom = layout.settings(column + BETWEEN, width - PAD, shape.stream_count);
        layout.files(column, bottom);
        layout.lower(width, height, bottom, shape.running);
        layout.scale(shape.dpi);
        layout
    }

    /// The right column, everything in it ending on one line; returns where it ends.
    fn settings(&mut self, left: i32, right: i32, stream_count: usize) -> i32 {
        self.input(left, right, PAD);
        self.video(left, right, PAD + VIDEO);
        let bottom = self.audio(left, right, PAD + AUDIO, stream_count);
        self.options(left, right, bottom)
    }

    fn input(&mut self, left: i32, right: i32, top: i32) {
        let field_left = left + LABELS;
        let second = top + ROW;
        self.input_label = sized(left, top, LABELS, CONTROL);
        self.input_field = rect(field_left, top, right - BROWSE - 6, top + CONTROL);
        self.browse = sized(right - BROWSE, top + 3, BROWSE, 26);
        self.output_label = sized(left, second, LABELS, CONTROL);
        self.output_field = rect(field_left, second, right, second + CONTROL);
    }

    fn video(&mut self, left: i32, right: i32, top: i32) {
        let container_left = right - 70;
        let container_label = container_left - 65;
        let bitrate_left = container_label - 34 - 70;
        self.video_codec = sized(left + LABELS, top, 178, CONTROL);
        self.bitrate_field = sized(bitrate_left, top, 70, CONTROL);
        self.bitrate_drop = sized(bitrate_left + 70 - 27, top + 1, 26, CONTROL - 2);
        self.container = sized(container_left, top, 70, CONTROL);
        self.video_labels = [
            sized(left, top, LABELS, CONTROL),
            sized(bitrate_left - 45, top, 45, CONTROL),
            sized(container_label, top, 65, CONTROL),
        ];
    }

    fn audio(&mut self, left: i32, right: i32, top: i32, stream_count: usize) -> i32 {
        let rows = stream_count as i32 * STREAM_ROW;
        let frame = if stream_count <= 1 { CONTROL } else { (rows + 6).min(126) };
        let control = top + frame + UNDER_STREAMS;
        let field_left = left + LABELS;
        let codec_left = field_left + 138;
        // As wide as its box and label, so the label ends on the column's edge.
        let normalize_left = right - 120;
        self.audio_title = sized(left, top, LABELS, CONTROL);
        self.stream_frame = rect(field_left, top, right, top + frame);
        self.audio_labels =
            [sized(left, control, LABELS, CONTROL), sized(field_left + 94, control, 44, CONTROL)];
        self.audio_bitrate = sized(field_left, control, 78, CONTROL);
        self.audio_codec = sized(codec_left, control, 78, CONTROL);
        self.stereo = sized(normalize_left - GAP - 135, control, 135, CONTROL);
        self.normalize = rect(normalize_left, control, right, control + CONTROL);
        control + CONTROL
    }

    /// The checkboxes in one column, with the estimate and the buttons to their right.
    fn options(&mut self, left: i32, right: i32, above: i32) -> i32 {
        // The box of a checkbox lines up with the labels' left edge.
        let row = |below: i32| sized(left - 2, above + below, 260, CONTROL);
        self.subtitles = row(6);
        self.parallel = row(6 + ROW);
        self.delete_original = row(6 + 2 * ROW);
        // The last stands a little further down, in the taller row of the buttons.
        self.show_output = row(8 + 3 * ROW);
        let third = self.delete_original;
        self.estimate = rect(third.right + GAP, third.top, right, third.bottom);
        // Centred on the last checkbox.
        let buttons = self.show_output.top - 4;
        let bottom = buttons + 40;
        self.cancel = rect(right - 100, buttons, right, bottom);
        self.primary =
            rect(self.cancel.left - GAP - 100, buttons, self.cancel.left - GAP, bottom);
        bottom
    }

    /// The file list, ending where the settings beside it do.
    fn files(&mut self, column: i32, bottom: i32) {
        let header = PAD;
        self.file_count = sized(PAD + 2, header, 90, 24);
        self.spinner = sized(PAD + 96, header + 4, 16, 16);
        self.clear = sized(column - 32, header, 32, 24);
        self.filter = sized(self.clear.left - 5 - 32, header, 32, 24);
        self.list_frame = rect(PAD, header + 24 + 6, column, bottom);
        self.file_list = inset(self.list_frame, 1, 3);
    }

    /// The console, and under it the progress of a run.
    fn lower(&mut self, width: i32, height: i32, settings_bottom: i32, running: bool) {
        let right = width - PAD;
        let mut bottom = height - PAD;
        if running {
            let top = bottom - 52;
            let text = top + 34;
            self.bar = rect(PAD, top, right, top + 28);
            self.run_output = rect(PAD, text, right - 430, text + 18);
            self.run_status = rect(right - 414, text, right - 210, text + 18);
            self.run_sizes = rect(right - 200, text, right, text + 18);
            bottom = top - GAP;
        }
        let top = settings_bottom + GAP;
        self.console_frame = rect(PAD, top, right, bottom.max(top));
        let frame = self.console_frame;
        self.console =
            rect(frame.left + 7, frame.top + 4, frame.right - 2, (frame.bottom - 4).max(top + 4));
    }

    /// The frames of the text fields: input, output and bitrate.
    pub fn text_fields(&self) -> [RECT; 3] {
        [self.input_field, self.output_field, self.bitrate_field]
    }

    fn scale(&mut self, dpi: u32) {
        let scale = |area: &mut RECT| {
            for side in [&mut area.left, &mut area.top, &mut area.right, &mut area.bottom] {
                *side = *side * dpi as i32 / 96;
            }
        };
        self.video_labels.iter_mut().for_each(scale);
        self.audio_labels.iter_mut().for_each(scale);
        let areas = [
            &mut self.file_count,
            &mut self.spinner,
            &mut self.filter,
            &mut self.clear,
            &mut self.list_frame,
            &mut self.file_list,
            &mut self.input_label,
            &mut self.input_field,
            &mut self.browse,
            &mut self.output_label,
            &mut self.output_field,
            &mut self.video_codec,
            &mut self.bitrate_field,
            &mut self.bitrate_drop,
            &mut self.container,
            &mut self.audio_title,
            &mut self.stream_frame,
            &mut self.audio_bitrate,
            &mut self.audio_codec,
            &mut self.stereo,
            &mut self.normalize,
            &mut self.subtitles,
            &mut self.delete_original,
            &mut self.parallel,
            &mut self.show_output,
            &mut self.estimate,
            &mut self.primary,
            &mut self.cancel,
            &mut self.console_frame,
            &mut self.console,
            &mut self.bar,
            &mut self.run_output,
            &mut self.run_status,
            &mut self.run_sizes,
        ];
        areas.into_iter().for_each(scale);
    }
}

fn rect(left: i32, top: i32, right: i32, bottom: i32) -> RECT {
    RECT { left, top, right, bottom }
}

fn sized(left: i32, top: i32, width: i32, height: i32) -> RECT {
    rect(left, top, left + width, top + height)
}

fn inset(area: RECT, x: i32, y: i32) -> RECT {
    rect(area.left + x, area.top + y, area.right - x, area.bottom - y)
}
