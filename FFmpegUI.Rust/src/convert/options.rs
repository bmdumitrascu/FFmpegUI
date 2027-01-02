//! The options that apply to a whole run. Worker threads read them while the user changes them.

use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Default)]
pub struct Options {
    parallel_audio: AtomicBool,
    delete_original: AtomicBool,
    show_output: AtomicBool,
}

impl Options {
    pub fn parallel_audio(&self) -> bool {
        self.parallel_audio.load(Ordering::Relaxed)
    }

    pub fn delete_original(&self) -> bool {
        self.delete_original.load(Ordering::Relaxed)
    }

    pub fn show_output(&self) -> bool {
        self.show_output.load(Ordering::Relaxed)
    }

    pub fn set_parallel_audio(&self, value: bool) {
        self.parallel_audio.store(value, Ordering::Relaxed);
        // The output of several processes at once can't be shown.
        if value {
            self.set_show_output(false);
        }
    }

    pub fn set_delete_original(&self, value: bool) {
        self.delete_original.store(value, Ordering::Relaxed);
    }

    pub fn set_show_output(&self, value: bool) {
        self.show_output.store(value, Ordering::Relaxed);
    }
}
