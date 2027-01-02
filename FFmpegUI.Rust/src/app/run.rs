//! The conversion run as the interface holds it: its switches, its progress, its thread.

use std::sync::Arc;

use super::worker::{self, Worker};
use crate::convert::monitor::Monitor;
use crate::convert::options::Options;
use crate::events::{Event, Reporter};
use crate::process::control::Control;
use crate::process::job_object::KillOnExit;

pub struct Run {
    pub running: bool,
    pub monitor: Monitor,
    pub options: Arc<Options>,
    pub control: Arc<Control>,
    kill_on_exit: Arc<KillOnExit>,
}

impl Run {
    pub fn new() -> Self {
        Self {
            running: false,
            monitor: Monitor::default(),
            options: Arc::default(),
            control: Arc::default(),
            kill_on_exit: Arc::new(KillOnExit::new()),
        }
    }

    /// Converts the listed files in the background, telling the reporter how it goes.
    pub fn start(&mut self, files: usize, reporter: Reporter) {
        self.control.reset();
        self.monitor.start(self.options.parallel_audio(), files);
        self.running = true;
        let worker = Worker {
            control: self.control.clone(),
            options: self.options.clone(),
            kill_on_exit: self.kill_on_exit.clone(),
            reporter: reporter.clone(),
        };
        std::thread::spawn(move || reporter.send(Event::RunEnded(worker::work(worker))));
    }

    pub fn finish(&mut self) {
        self.running = false;
        self.monitor.finish();
    }
}
