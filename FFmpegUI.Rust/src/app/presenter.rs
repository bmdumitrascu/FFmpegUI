//! Builds the screen from the state.

use super::library::Library;
use super::run::Run;
use crate::model::audio::AudioStream;
use crate::model::item::{Status, WorkItem};
use crate::model::video::CONTAINERS;
use crate::ui::screen::{FileRow, Files, ItemView, Mark, RunView, Screen, StreamRow};

pub fn screen(library: &Library, run: &Run, filtering: bool) -> Screen {
    Screen {
        title: run.monitor.title().to_string(),
        files: files(library, run.options.parallel_audio(), filtering),
        item: library
            .queue
            .focused()
            .map_or_else(ItemView::default, |item| item_view(item, library, run.running)),
        run: run_view(library, run),
    }
}

fn files(library: &Library, parallel: bool, filtering: bool) -> Files {
    let queue = &library.queue;
    let position = |id| queue.items().iter().position(|item| item.id() == id);
    Files {
        rows: queue.items().iter().map(|item| row(item, parallel)).collect(),
        selected: queue.selection().iter().filter_map(|&id| position(id)).collect(),
        focused: queue.focused_id().and_then(position),
        filtering,
    }
}

fn row(item: &WorkItem, parallel: bool) -> FileRow {
    let side_by_side = parallel && item.keeps_video() && !item.keeps_audio_untouched();
    let mark = match item.status {
        Status::Failed => Mark::Failed,
        _ if side_by_side => Mark::Parallel,
        _ => Mark::None,
    };
    FileRow { name: item.input_name(), mark, processed: item.status == Status::Processed }
}

fn item_view(item: &WorkItem, library: &Library, running: bool) -> ItemView {
    let editable = item.status != Status::Processing;
    let streams = item.audio.streams();
    let stream = item.audio.selected();
    let container = item.extension();
    ItemView {
        input_name: item.input_name(),
        output_name: item.output_name().to_string(),
        editable,
        codec: Some(item.video.codec),
        bitrate: Some(item.video.bitrate),
        // Only the containers that can be picked are named.
        container: if CONTAINERS.contains(&container) { container.to_string() } else { String::new() },
        can_encode: !item.keeps_video() && !running,
        streams: streams.iter().map(stream_row).collect(),
        stream: stream.map(|_| item.audio.selected_index()),
        audio_bitrate: stream.map(|stream| stream.bitrate),
        audio_codec: stream.map(|stream| stream.codec),
        stereo: stream.is_some_and(|stream| stream.is_stereo),
        normalized: stream.is_some_and(|stream| stream.is_normalized),
        can_choose_streams: editable && library.can_choose_streams(),
        can_choose_encoding: editable && stream.is_some_and(|stream| stream.is_kept),
        can_process: editable && stream.is_some_and(AudioStream::is_encoded),
        subtitles: item.preserve_subtitles,
        estimate: format!("Estimated file size ~ {} MB", item.estimate_mb),
        sizes: format!("~  {} MB / {} MB", item.estimate_mb, item.file_size_mb()),
    }
}

fn stream_row(stream: &AudioStream) -> StreamRow {
    StreamRow {
        description: stream.description.clone(),
        is_kept: stream.is_kept,
        summary: stream.summary(),
    }
}

fn run_view(library: &Library, run: &Run) -> RunView {
    let named = library.queue.focused().is_some_and(|item| !item.output_name().trim().is_empty());
    RunView {
        running: run.running,
        paused: run.control.is_paused(),
        parallel: run.options.parallel_audio(),
        delete_original: run.options.delete_original(),
        show_output: run.options.show_output(),
        percent: run.monitor.percent(),
        status: run.monitor.status().to_string(),
        can_convert: !run.running && named,
    }
}
