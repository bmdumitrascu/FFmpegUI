//! Applies each settings change made to the focused file to all the selected files.

use crate::media::{estimate, reader};
use crate::model::audio::{AudioSettings, StreamSetting};
use crate::model::item::{ItemId, WorkItem};
use crate::model::queue::Queue;
use crate::model::video::VideoSetting;

#[derive(Default)]
pub struct BulkEditor {
    /// Whether the selected files have the same audio streams.
    streams_match: bool,
}

impl BulkEditor {
    /// A stream choice can be shared only by files whose audio streams match.
    pub fn can_choose_streams(&self, queue: &Queue) -> bool {
        queue.selection().len() <= 1 || self.streams_match
    }

    pub fn selection_changed(&mut self, queue: &mut Queue) -> Result<(), String> {
        let selection = queue.selection().to_vec();
        if selection.len() <= 1 {
            return Ok(());
        }
        // Matching needs the streams of every selected file, not only the focused one.
        for &id in &selection {
            if let Some(item) = queue.get_mut(id) {
                reader::ensure_loaded(item)?;
            }
        }
        self.streams_match = all_match(queue, &selection);
        // Files with different streams can only share how their kept streams are encoded.
        if !self.streams_match {
            change_all(queue, &selection, |item| item.audio.select_kept());
        }
        Ok(())
    }

    /// Changes the focused file's stream at a position, and the other selected files with it.
    pub fn audio(&self, queue: &mut Queue, index: usize, setting: StreamSetting) {
        let Some(focused) = queue.focused_id() else { return };
        let streams_match = self.can_choose_streams(queue);
        let selection = queue.selection().to_vec();
        change_all(queue, &selection, |item| {
            if item.id() == focused || streams_match {
                item.audio.apply(index, setting);
            } else {
                copy_to_kept(&mut item.audio, setting);
            }
        });
    }

    pub fn video(&self, queue: &mut Queue, setting: VideoSetting) {
        let selection = queue.selection().to_vec();
        change_all(queue, &selection, |item| item.video.apply(setting));
    }
}

/// Which streams are kept stays as it is in files whose streams differ.
fn copy_to_kept(audio: &mut AudioSettings, setting: StreamSetting) {
    if !matches!(setting, StreamSetting::Kept(_)) {
        audio.apply_to_kept(setting);
    }
}

fn change_all(queue: &mut Queue, ids: &[ItemId], mut change: impl FnMut(&mut WorkItem)) {
    for &id in ids {
        if let Some(item) = queue.get_mut(id) {
            change(item);
            estimate::update(item);
        }
    }
}

/// The same number of streams, with the same language at each position.
fn all_match(queue: &Queue, ids: &[ItemId]) -> bool {
    let mut languages = ids.iter().filter_map(|&id| queue.get(id)).map(|item| {
        let streams = item.audio.streams().iter();
        streams.map(|stream| stream.language.to_lowercase()).collect::<Vec<_>>()
    });
    let Some(first) = languages.next() else { return true };
    languages.all(|other| other == first)
}
