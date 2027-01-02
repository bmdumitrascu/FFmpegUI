//! The files, what is selected among them, and what is changed on them.

use std::path::PathBuf;

use crate::bulk::BulkEditor;
use crate::convert::job::{ItemEnd, Job};
use crate::events::Pick;
use crate::media::reader;
use crate::model::audio::StreamSetting;
use crate::model::item::{ItemId, Status, WorkItem};
use crate::model::queue::Queue;
use crate::model::video::VideoSetting;

#[derive(Default)]
pub struct Library {
    pub queue: Queue,
    bulk: BulkEditor,
    /// The selection as it was last followed.
    followed: Vec<ItemId>,
}

impl Library {
    pub fn can_choose_streams(&self) -> bool {
        self.bulk.can_choose_streams(&self.queue)
    }

    pub fn add_picked(&mut self, files: Vec<PathBuf>) {
        self.queue.add(files);
        self.queue.select_index(0);
    }

    pub fn add_dropped(&mut self, files: Vec<PathBuf>) {
        self.queue.add(files);
        self.queue.select_last();
    }

    /// Reads what a changed selection needs. Returns the text the console is to show, if the
    /// focused file is another one.
    pub fn follow_selection(&mut self) -> Result<Option<String>, String> {
        if self.queue.selection() == self.followed {
            return Ok(None);
        }
        let refocused = self.queue.focused_id() != self.followed.first().copied();
        self.followed = self.queue.selection().to_vec();
        let text = if refocused { Some(self.read_focused()?) } else { None };
        self.bulk.selection_changed(&mut self.queue)?;
        Ok(text)
    }

    fn read_focused(&mut self) -> Result<String, String> {
        let Some(item) = self.queue.focused_mut() else { return Ok(String::new()) };
        reader::ensure_loaded(item)?;
        Ok(item.media_info.clone())
    }

    pub fn set_output_name(&mut self, name: String) {
        if let Some(item) = self.queue.focused_mut() {
            item.set_output_name(name);
        }
    }

    pub fn set_container(&mut self, extension: &str) {
        if let Some(item) = self.queue.focused_mut() {
            item.set_extension(extension);
        }
    }

    pub fn set_subtitles(&mut self, preserve: bool) {
        if let Some(item) = self.queue.focused_mut() {
            item.preserve_subtitles = preserve;
        }
    }

    pub fn set_video(&mut self, setting: VideoSetting) {
        self.bulk.video(&mut self.queue, setting);
    }

    pub fn select_stream(&mut self, index: usize) {
        if let Some(item) = self.queue.focused_mut() {
            item.audio.select(index);
        }
    }

    pub fn toggle_stream(&mut self, index: usize) {
        let stream = self.queue.focused().and_then(|item| item.audio.streams().get(index));
        if let Some(kept) = stream.map(|stream| stream.is_kept) {
            self.bulk.audio(&mut self.queue, index, StreamSetting::Kept(!kept));
        }
    }

    /// Changes the stream being edited.
    pub fn set_stream(&mut self, setting: StreamSetting) {
        if let Some(index) = self.queue.focused().map(|item| item.audio.selected_index()) {
            self.bulk.audio(&mut self.queue, index, setting);
        }
    }

    /// Takes off the list the examined files that did not match a filter.
    pub fn keep_matching(&mut self, examined: &[ItemId], matching: &[ItemId]) {
        let kept: Vec<ItemId> = self
            .queue
            .items()
            .iter()
            .map(WorkItem::id)
            // Files added while the filter ran were not examined.
            .filter(|id| !examined.contains(id) || matching.contains(id))
            .collect();
        self.queue.retain(&kept);
    }

    pub fn listed(&self, pick: Pick) -> Vec<ItemId> {
        let wanted = |item: &&WorkItem| match pick {
            Pick::All => true,
            Pick::AudioOnly => item.keeps_video() && !item.keeps_audio_untouched(),
            Pick::VideoEncoded => !item.keeps_video(),
        };
        self.queue.items().iter().filter(wanted).map(WorkItem::id).collect()
    }

    /// Selects a file whose turn has come and describes its conversion; nothing if it has left
    /// the list.
    pub fn begin(&mut self, id: ItemId) -> Option<Result<Job, String>> {
        let item = self.queue.get_mut(id)?;
        let job = match reader::ensure_loaded(item) {
            Ok(()) => {
                item.status = Status::Loaded;
                Ok(Job::of(item))
            }
            Err(error) => {
                item.status = Status::Failed;
                Err(error)
            }
        };
        self.queue.select_only(id);
        Some(job)
    }

    pub fn encoding(&mut self, id: ItemId) {
        if let Some(item) = self.queue.get_mut(id) {
            item.status = Status::Processing;
        }
    }

    pub fn ended(&mut self, id: ItemId, end: ItemEnd) -> Result<(), String> {
        let Some(item) = self.queue.get_mut(id) else { return Ok(()) };
        match end {
            ItemEnd::Failed => item.status = Status::Failed,
            ItemEnd::Cancelled => item.status = Status::Loaded,
            ItemEnd::Done { output_mb, replaced } => {
                item.status = Status::Processed;
                if let Some(replaced) = replaced {
                    return read_again(item, replaced, output_mb);
                }
            }
        }
        Ok(())
    }

    /// Empty for a file that has left the list.
    pub fn output_name(&self, id: ItemId) -> String {
        self.queue.get(id).map(|item| item.output_name().to_string()).unwrap_or_default()
    }
}

/// The output took the original's place: the item now describes it.
fn read_again(item: &mut WorkItem, file: PathBuf, size_mb: f64) -> Result<(), String> {
    item.set_input(file);
    item.set_file_size_mb(size_mb);
    // The path can be the same as before, which starts nothing over by itself.
    item.status = Status::Initializing;
    let read = reader::ensure_loaded(item);
    item.status = Status::Processed;
    read
}
