//! Fills a work item, or a filter's facts, with what MediaInfo reports.

use std::path::Path;

use super::info::{AUDIO, GENERAL, MediaFile, VIDEO};
use crate::model::audio::AudioStream;
use crate::model::filter::Traits;
use crate::model::item::{BYTES_PER_MEGABYTE, Status, WorkItem, round_hundredths};

const STEREO_CHANNELS: u32 = 2;

/// Reads the item's file, unless that has been done.
pub fn ensure_loaded(item: &mut WorkItem) -> Result<(), String> {
    if item.status != Status::Initializing {
        return Ok(());
    }
    let media = MediaFile::open(item.input())?;
    read_audio(&media, item);
    read_video(&media, item);
    read_general(&media, item);
    item.status = Status::Loaded;
    Ok(())
}

/// The facts the filter needs, from a file that has not been loaded into an item.
pub fn traits_of_file(path: &Path) -> Traits {
    // A file that cannot be read has none of what a filter can ask for.
    let Ok(media) = MediaFile::open(path) else { return Traits::default() };
    let audio_count = media.count(AUDIO);
    Traits {
        audio_count,
        has_multichannel_audio: (0..audio_count)
            .any(|i| media.number::<u32>(AUDIO, i, "Channels") > STEREO_CHANNELS),
        video_bitrate: media.number(VIDEO, 0, "BitRate"),
    }
}

/// The same facts from an item already read.
pub fn traits_of_item(item: &WorkItem) -> Traits {
    let streams = item.audio.streams();
    Traits {
        audio_count: streams.len(),
        has_multichannel_audio: streams.iter().any(|stream| stream.channels > STEREO_CHANNELS),
        video_bitrate: f64::from(item.video.source_bitrate),
    }
}

fn read_audio(media: &MediaFile, item: &mut WorkItem) {
    let streams = (0..media.count(AUDIO))
        .map(|index| {
            AudioStream::new(
                megabytes(media.number(AUDIO, index, "StreamSize")),
                media.number(AUDIO, index, "BitRate"),
                media.number(AUDIO, index, "Channels"),
                media.get(AUDIO, index, "Language"),
            )
        })
        .collect();
    item.audio.set_streams(streams);
}

fn read_video(media: &MediaFile, item: &mut WorkItem) {
    item.video.size_mb = megabytes(media.number(VIDEO, 0, "StreamSize"));
    item.video.source_bitrate = media.number(VIDEO, 0, "BitRate");
}

fn read_general(media: &MediaFile, item: &mut WorkItem) {
    // The duration can carry a fraction of a millisecond.
    let milliseconds: f64 = media.number(GENERAL, 0, "Duration");
    item.duration_seconds = (milliseconds / 1000.0) as u64;
    item.estimate_mb = item.file_size_mb();
    item.media_info = media.report();
}

fn megabytes(bytes: f64) -> f64 {
    round_hundredths(bytes / BYTES_PER_MEGABYTE)
}
