//! Estimates how large a file will be with its current settings.

use crate::model::item::WorkItem;

pub fn update(item: &mut WorkItem) {
    let seconds = item.duration_seconds;
    let audio: f64 = item
        .audio
        .streams()
        .iter()
        .filter(|stream| stream.is_kept)
        .map(|stream| {
            if stream.is_encoded() { encoded(stream.bitrate, seconds) } else { stream.size_mb }
        })
        .sum();
    let video = if item.keeps_video() {
        item.video.size_mb
    } else {
        encoded(item.video.bitrate, seconds)
    };
    item.estimate_mb = (audio + video).floor();
}

fn encoded(kilobits_per_second: u32, seconds: u64) -> f64 {
    f64::from(kilobits_per_second) * seconds as f64 / 1024.0 / 8.0
}
