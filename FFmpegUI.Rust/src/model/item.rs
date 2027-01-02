//! One file of the list: its names, sizes, settings and how far it got.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use super::audio::AudioSettings;
use super::video::{VideoCodec, VideoSettings};

pub type ItemId = u64;

pub const BYTES_PER_MEGABYTE: f64 = 1024.0 * 1024.0;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Status {
    /// Its media info has not been read yet.
    #[default]
    Initializing,
    Loaded,
    Processing,
    Processed,
    Failed,
}

pub struct WorkItem {
    id: ItemId,
    input: PathBuf,
    output_folder: PathBuf,
    /// The output name without extension, as it was before any typing.
    output_stem: String,
    output_name: String,
    extension: String,
    file_size_mb: f64,
    pub preserve_subtitles: bool,
    pub estimate_mb: f64,
    pub duration_seconds: u64,
    pub audio: AudioSettings,
    pub video: VideoSettings,
    pub media_info: String,
    pub status: Status,
}

impl WorkItem {
    pub fn new(id: ItemId, input: PathBuf) -> Self {
        let mut item = Self {
            id,
            input: PathBuf::new(),
            output_folder: PathBuf::new(),
            output_stem: String::new(),
            output_name: String::new(),
            extension: String::new(),
            file_size_mb: 0.0,
            preserve_subtitles: true,
            estimate_mb: 0.0,
            duration_seconds: 0,
            audio: AudioSettings::default(),
            video: VideoSettings::default(),
            media_info: String::new(),
            status: Status::Initializing,
        };
        item.set_input(input);
        item
    }

    pub fn id(&self) -> ItemId {
        self.id
    }

    pub fn input(&self) -> &Path {
        &self.input
    }

    pub fn input_name(&self) -> String {
        self.input.file_name().unwrap_or_default().to_string_lossy().into_owned()
    }

    pub fn output_name(&self) -> &str {
        &self.output_name
    }

    /// With its dot, or empty.
    pub fn extension(&self) -> &str {
        &self.extension
    }

    pub fn output_file(&self) -> PathBuf {
        self.output_folder.join(&self.output_name)
    }

    pub fn file_size_mb(&self) -> f64 {
        self.file_size_mb
    }

    pub fn keeps_audio_untouched(&self) -> bool {
        self.audio.is_untouched()
    }

    pub fn keeps_video(&self) -> bool {
        self.video.codec == VideoCodec::Copy
    }

    /// Points the item at another file, which starts it over; the same path changes nothing.
    pub fn set_input(&mut self, input: PathBuf) {
        if input == self.input {
            return;
        }
        let text = |part: Option<&OsStr>| part.unwrap_or_default().to_string_lossy().into_owned();
        self.extension = match text(input.extension()) {
            extension if extension.is_empty() => extension,
            extension => format!(".{extension}"),
        };
        self.output_folder = input.parent().map(Path::to_path_buf).unwrap_or_default();
        self.output_stem = format!("{}_1", text(input.file_stem()));
        self.output_name = format!("{}{}", self.output_stem, self.extension);
        let bytes = std::fs::metadata(&input).map_or(0, |data| data.len());
        self.file_size_mb = round_hundredths(bytes as f64 / BYTES_PER_MEGABYTE);
        self.input = input;
        self.status = Status::Initializing;
    }

    pub fn set_output_name(&mut self, name: String) {
        self.output_name = name;
    }

    pub fn set_extension(&mut self, extension: &str) {
        if self.extension == extension {
            return;
        }
        self.extension = extension.to_string();
        if self.status != Status::Initializing {
            self.output_name = format!("{}{}", self.output_stem, self.extension);
        }
    }

    pub fn set_file_size_mb(&mut self, size: f64) {
        self.file_size_mb = size;
    }
}

pub fn round_hundredths(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_output_gets_a_suffix_and_follows_the_container() {
        let mut item = WorkItem::new(1, PathBuf::from(r"C:\films\a.b.mkv"));
        assert_eq!(item.output_name(), "a.b_1.mkv");
        item.status = Status::Loaded;
        item.set_output_name("mine.mkv".to_string());
        item.set_extension(".mp4");
        assert_eq!(item.output_name(), "a.b_1.mp4");
        assert_eq!(item.output_file(), PathBuf::from(r"C:\films\a.b_1.mp4"));
    }
}
