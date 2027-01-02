//! What the main window shows and what the user asks of it: plain data in both directions.

use std::path::PathBuf;

use crate::model::audio::{AudioCodec, StreamSetting};
use crate::model::video::VideoCodec;

#[derive(Clone, Default, PartialEq)]
pub struct Screen {
    pub title: String,
    pub files: Files,
    /// The focused file's settings; empty and disabled when there is none.
    pub item: ItemView,
    pub run: RunView,
}

/// How a file stands out in the list.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum Mark {
    #[default]
    None,
    Failed,
    /// It will be converted side by side with others.
    Parallel,
}

#[derive(Clone, Default, PartialEq)]
pub struct FileRow {
    pub name: String,
    pub mark: Mark,
    pub processed: bool,
}

#[derive(Clone, Default, PartialEq)]
pub struct Files {
    pub rows: Vec<FileRow>,
    pub selected: Vec<usize>,
    pub focused: Option<usize>,
    pub filtering: bool,
}

#[derive(Clone, Default, PartialEq)]
pub struct StreamRow {
    pub description: String,
    pub is_kept: bool,
    pub summary: String,
}

#[derive(Clone, Default, PartialEq)]
pub struct ItemView {
    pub input_name: String,
    pub output_name: String,
    /// Whether there is a file and it is not being converted right now.
    pub editable: bool,
    pub codec: Option<VideoCodec>,
    pub bitrate: Option<u32>,
    pub container: String,
    pub can_encode: bool,
    pub streams: Vec<StreamRow>,
    pub stream: Option<usize>,
    pub audio_bitrate: Option<u32>,
    pub audio_codec: Option<AudioCodec>,
    pub stereo: bool,
    pub normalized: bool,
    pub can_choose_streams: bool,
    pub can_choose_encoding: bool,
    pub can_process: bool,
    pub subtitles: bool,
    pub estimate: String,
    pub sizes: String,
}

#[derive(Clone, Default, PartialEq)]
pub struct RunView {
    pub running: bool,
    pub paused: bool,
    pub parallel: bool,
    pub delete_original: bool,
    pub show_output: bool,
    pub percent: f64,
    pub status: String,
    pub can_convert: bool,
}

/// What the user asks for.
pub enum Command {
    Browse,
    Filter,
    Clear,
    Dropped(Vec<PathBuf>),
    RemoveSelected,
    SelectAll,
    /// The rows now selected in the list.
    Select(Vec<usize>),
    TypeSelect(char),
    /// The focused file, or its folder.
    Open { reveal: bool },
    OutputName(String),
    VideoCodec(VideoCodec),
    VideoBitrate(u32),
    Container(&'static str),
    SelectStream(usize),
    ToggleStream(usize),
    Stream(StreamSetting),
    Subtitles(bool),
    Parallel(bool),
    DeleteOriginal(bool),
    ShowOutput(bool),
    /// The main button: starts a run, then pauses and resumes it.
    Primary,
    Cancel,
    Close,
}
