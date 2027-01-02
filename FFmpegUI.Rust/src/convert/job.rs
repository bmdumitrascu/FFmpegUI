//! What one file's conversion needs, and how it ended.

use std::path::PathBuf;
use std::time::Duration;

use crate::model::audio::AudioSettings;
use crate::model::item::{ItemId, WorkItem};
use crate::model::video::VideoSettings;

/// The item as it was when its turn came.
#[derive(Clone)]
pub struct Job {
    pub id: ItemId,
    pub input: PathBuf,
    pub input_name: String,
    pub output: PathBuf,
    pub output_name: String,
    pub extension: String,
    pub preserve_subtitles: bool,
    pub duration_seconds: u64,
    pub file_size_mb: f64,
    pub audio: AudioSettings,
    pub video: VideoSettings,
}

impl Job {
    pub fn of(item: &WorkItem) -> Self {
        Self {
            id: item.id(),
            input: item.input().to_path_buf(),
            input_name: item.input_name(),
            output: item.output_file(),
            output_name: item.output_name().to_string(),
            extension: item.extension().to_string(),
            preserve_subtitles: item.preserve_subtitles,
            duration_seconds: item.duration_seconds,
            file_size_mb: item.file_size_mb(),
            audio: item.audio.clone(),
            video: item.video.clone(),
        }
    }
}

/// What a finished file took and saved.
#[derive(Clone, Copy)]
pub struct ItemResult {
    pub elapsed: Duration,
    pub saved_mb: f64,
}

/// How a file's conversion ended.
pub enum ItemEnd {
    Done {
        output_mb: f64,
        /// Where the output is now, if it took the original's place.
        replaced: Option<PathBuf>,
    },
    Failed,
    Cancelled,
}

/// Why a run stops early.
#[derive(Debug)]
pub enum Stop {
    Cancelled,
    Failed(String),
}

impl From<std::io::Error> for Stop {
    fn from(error: std::io::Error) -> Self {
        Self::Failed(error.to_string())
    }
}
