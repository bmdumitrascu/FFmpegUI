//! The main window's child controls.

use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::UI::WindowsAndMessaging::{
    BS_AUTOCHECKBOX, BS_PUSHBUTTON, ES_AUTOHSCROLL, ES_NUMBER, ES_READONLY, WS_TABSTOP,
};
use windows::core::{PCWSTR, w};

use super::console::Console;
use super::file_list::FileList;
use super::layout::Layout;
use super::stream_list::StreamList;
use crate::ui::controls;
use crate::ui::fonts::Fonts;
use crate::ui::painter::Kind;
use crate::ui::theme::{self, Rgb};

// 1 and 2 are IDOK and IDCANCEL, which the keyboard sends.
pub const FILTER: i32 = 10;
pub const CLEAR: i32 = 11;
pub const FILES: i32 = 12;
pub const INPUT: i32 = 13;
pub const BROWSE: i32 = 14;
pub const OUTPUT: i32 = 15;
pub const CODEC: i32 = 16;
pub const BITRATE: i32 = 17;
pub const BITRATE_DROP: i32 = 18;
pub const CONTAINER: i32 = 19;
pub const STREAMS: i32 = 20;
pub const AUDIO_BITRATE: i32 = 21;
pub const AUDIO_CODEC: i32 = 22;
pub const STEREO: i32 = 23;
pub const NORMALIZE: i32 = 24;
pub const SUBTITLES: i32 = 25;
pub const DELETE_ORIGINAL: i32 = 26;
pub const PARALLEL: i32 = 27;
pub const SHOW_OUTPUT: i32 = 28;
pub const PRIMARY: i32 = 29;
pub const CANCEL: i32 = 30;
pub const CONSOLE: i32 = 31;

const FILTER_GLYPH: &str = "\u{E71C}";
const TRASH_GLYPH: &str = "\u{E74D}";

pub struct Widgets {
    pub filter: HWND,
    pub clear: HWND,
    pub files: FileList,
    pub input: HWND,
    pub browse: HWND,
    pub output: HWND,
    pub codec: HWND,
    pub bitrate: HWND,
    pub bitrate_drop: HWND,
    pub container: HWND,
    pub streams: StreamList,
    pub audio_bitrate: HWND,
    pub audio_codec: HWND,
    pub stereo: HWND,
    pub normalize: HWND,
    pub subtitles: HWND,
    pub delete_original: HWND,
    pub parallel: HWND,
    pub show_output: HWND,
    pub primary: HWND,
    pub cancel: HWND,
    pub console: Console,
}

impl Widgets {
    /// Created in the order Tab goes through them.
    pub fn new(window: HWND) -> windows::core::Result<Self> {
        let child = |class: PCWSTR, label: PCWSTR, style: i32, id| {
            controls::create(window, class, label, style as u32 | WS_TABSTOP.0, id)
        };
        let button = |label, id| child(w!("BUTTON"), label, BS_PUSHBUTTON, id);
        let checkbox = |label, id| child(w!("BUTTON"), label, BS_AUTOCHECKBOX, id);
        let edit = |style, id| child(w!("EDIT"), w!(""), ES_AUTOHSCROLL | style, id);
        Ok(Self {
            filter: button(w!("Filter"), FILTER)?,
            clear: button(w!("Clear"), CLEAR)?,
            files: FileList::new(window, FILES)?,
            input: edit(ES_READONLY, INPUT)?,
            browse: button(w!("..."), BROWSE)?,
            output: edit(0, OUTPUT)?,
            codec: button(w!(""), CODEC)?,
            bitrate: edit(ES_NUMBER, BITRATE)?,
            bitrate_drop: button(w!("Bitrates"), BITRATE_DROP)?,
            container: button(w!(""), CONTAINER)?,
            streams: StreamList::new(window, STREAMS)?,
            audio_bitrate: button(w!(""), AUDIO_BITRATE)?,
            audio_codec: button(w!(""), AUDIO_CODEC)?,
            stereo: checkbox(w!("Downmix to stereo"), STEREO)?,
            normalize: checkbox(w!("Normalize audio"), NORMALIZE)?,
            subtitles: checkbox(w!("Preserve subtitles"), SUBTITLES)?,
            delete_original: checkbox(w!("Delete original"), DELETE_ORIGINAL)?,
            parallel: checkbox(w!("Process audio conversions in parallel"), PARALLEL)?,
            show_output: checkbox(w!("Show FFmpeg output"), SHOW_OUTPUT)?,
            primary: button(w!("Convert"), PRIMARY)?,
            cancel: button(w!("Cancel"), CANCEL)?,
            console: Console::new(window, CONSOLE)?,
        })
    }

    pub fn set_fonts(&self, fonts: &Fonts) {
        let texts = [self.input, self.output, self.bitrate, self.streams.control()];
        for control in texts {
            controls::set_font(control, fonts.text);
        }
        controls::set_font(self.files.control(), fonts.text);
        controls::set_font(self.console.control(), fonts.mono);
    }

    pub fn place(&self, layout: &Layout, scale: impl Fn(i32) -> i32) {
        // A text box sits inside the frame drawn around it.
        let inside = |frame: RECT, right: i32| RECT {
            left: frame.left + scale(9),
            top: frame.top + scale(7),
            right: frame.right - right,
            bottom: frame.bottom - scale(7),
        };
        controls::place(self.input, inside(layout.input_field, scale(9)));
        controls::place(self.output, inside(layout.output_field, scale(9)));
        controls::place(self.bitrate, inside(layout.bitrate_field, scale(27)));
        let areas = [
            (self.filter, layout.filter),
            (self.clear, layout.clear),
            (self.browse, layout.browse),
            (self.codec, layout.video_codec),
            (self.bitrate_drop, layout.bitrate_drop),
            (self.container, layout.container),
            (self.audio_bitrate, layout.audio_bitrate),
            (self.audio_codec, layout.audio_codec),
            (self.stereo, layout.stereo),
            (self.normalize, layout.normalize),
            (self.subtitles, layout.subtitles),
            (self.delete_original, layout.delete_original),
            (self.parallel, layout.parallel),
            (self.show_output, layout.show_output),
            (self.primary, layout.primary),
            (self.cancel, layout.cancel),
        ];
        for (control, area) in areas {
            controls::place(control, area);
        }
        // These two share their areas with their scrollbars.
        self.files.place(layout.file_list);
        self.console.place(layout.console, &scale);
        self.streams.place(layout.stream_frame, &scale);
    }
}

/// How each button is drawn, and what is behind it.
pub fn look(id: i32) -> Option<(Kind, Rgb)> {
    let kind = match id {
        FILTER => Kind::Icon(FILTER_GLYPH, theme::CONTROL_TEXT),
        CLEAR => Kind::Icon(TRASH_GLYPH, theme::CLEAR_SYMBOL),
        CODEC | CONTAINER | AUDIO_BITRATE | AUDIO_CODEC => Kind::Dropdown,
        STEREO | NORMALIZE | SUBTITLES | DELETE_ORIGINAL | PARALLEL | SHOW_OUTPUT => Kind::Checkbox,
        BROWSE | PRIMARY | CANCEL => Kind::Standard,
        BITRATE_DROP => return Some((Kind::Arrow, theme::FIELD)),
        _ => return None,
    };
    Some((kind, theme::BACKGROUND))
}
