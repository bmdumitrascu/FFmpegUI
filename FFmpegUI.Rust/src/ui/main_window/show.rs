//! Brings the controls up to date with a screen.

use windows::Win32::UI::WindowsAndMessaging::{KillTimer, SetTimer};

use super::MainWindow;
use crate::model::video::VideoCodec;
use crate::ui::controls;
use crate::ui::screen::{ItemView, RunView, Screen};

pub const SPINNER_TIMER: usize = 1;
const SPINNER_MILLISECONDS: u32 = 40;

impl MainWindow {
    pub fn show(&self, screen: Screen) {
        // The drawing reads the new screen, so it is in place before any control changes.
        let old = self.shown.replace(screen.clone());
        self.updating.set(true);
        let reshaped = old.item.streams.len() != screen.item.streams.len()
            || old.run.running != screen.run.running;
        // First, as the file list scrolls to its selection by the height it has.
        if reshaped {
            self.lay_out();
        }
        self.show_files(&old, &screen);
        self.show_item(&old.item, &screen.item);
        self.show_run(&screen.run, screen.files.rows.is_empty());
        controls::set_text(self.window, &screen.title);
        if !reshaped {
            controls::redraw(self.window);
        }
        self.updating.set(false);
    }

    fn show_files(&self, old: &Screen, new: &Screen) {
        let list = &self.widgets.files;
        list.show(&old.files, &new.files);
        // With no files the window draws its hint where the list is.
        controls::set_visible(list.control(), !new.files.rows.is_empty());
        if old.files.filtering != new.files.filtering {
            let window = Some(self.window);
            if new.files.filtering {
                unsafe { SetTimer(window, SPINNER_TIMER, SPINNER_MILLISECONDS, None) };
            } else {
                // The timer is already gone if this fails.
                let _ = unsafe { KillTimer(window, SPINNER_TIMER) };
            }
        }
    }

    fn show_item(&self, old: &ItemView, item: &ItemView) {
        let widgets = &self.widgets;
        controls::set_text(widgets.input, &item.input_name);
        controls::set_text(widgets.output, &item.output_name);
        controls::set_enabled(widgets.output, item.editable);
        self.show_video(item);
        let scale = |value| self.skin.scale(value);
        widgets.streams.show(&old.streams, &item.streams, item.stream, scale);
        controls::set_enabled(widgets.streams.control(), item.can_choose_streams);
        self.show_audio(item);
        controls::set_checked(widgets.subtitles, item.subtitles);
        controls::set_enabled(widgets.subtitles, item.editable);
    }

    fn show_video(&self, item: &ItemView) {
        let widgets = &self.widgets;
        controls::set_text(widgets.codec, item.codec.map_or("", VideoCodec::label));
        controls::set_enabled(widgets.codec, item.editable);
        let bitrate = item.bitrate.map(|bitrate| bitrate.to_string()).unwrap_or_default();
        controls::set_text(widgets.bitrate, &bitrate);
        controls::set_text(widgets.container, &item.container);
        for control in [widgets.bitrate, widgets.bitrate_drop, widgets.container] {
            controls::set_enabled(control, item.can_encode);
        }
    }

    fn show_audio(&self, item: &ItemView) {
        let widgets = &self.widgets;
        let bitrate = match item.audio_bitrate {
            None => String::new(),
            Some(0) => "Copy".to_string(),
            Some(bitrate) => bitrate.to_string(),
        };
        controls::set_text(widgets.audio_bitrate, &bitrate);
        let codec = item.audio_codec.map_or("", |codec| codec.name());
        controls::set_text(widgets.audio_codec, codec);
        controls::set_enabled(widgets.audio_bitrate, item.can_choose_encoding);
        controls::set_enabled(widgets.audio_codec, item.can_choose_encoding);
        controls::set_checked(widgets.stereo, item.stereo);
        controls::set_checked(widgets.normalize, item.normalized);
        controls::set_enabled(widgets.stereo, item.can_process);
        controls::set_enabled(widgets.normalize, item.can_process);
    }

    fn show_run(&self, run: &RunView, no_files: bool) {
        let widgets = &self.widgets;
        controls::set_checked(widgets.parallel, run.parallel);
        controls::set_checked(widgets.delete_original, run.delete_original);
        controls::set_checked(widgets.show_output, run.show_output);
        controls::set_enabled(widgets.parallel, !run.running);
        controls::set_enabled(widgets.show_output, !run.parallel);
        let primary = match (run.running, run.paused) {
            (false, _) => "Convert",
            (true, false) => "Pause",
            (true, true) => "Resume",
        };
        controls::set_text(widgets.primary, primary);
        controls::set_enabled(widgets.primary, run.running || run.can_convert);
        controls::set_enabled(widgets.cancel, run.running);
        controls::set_enabled(widgets.browse, !run.running);
        controls::set_enabled(widgets.filter, !no_files);
        controls::set_enabled(widgets.clear, !no_files);
    }
}
