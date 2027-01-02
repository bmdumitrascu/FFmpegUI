//! Acts on what background work tells and asks.

use std::sync::mpsc::Sender;
use std::time::Duration;

use windows::Win32::System::Diagnostics::Debug::MessageBeep;
use windows::Win32::UI::WindowsAndMessaging::MB_ICONEXCLAMATION;

use super::App;
use crate::convert::job::{ItemEnd, Job};
use crate::events::{Event, RunEnd};
use crate::model::item::ItemId;

/// The most events taken for one message, so that input gets its turn between them.
const BATCH: usize = 64;

impl App {
    pub(super) fn take_events(&self) {
        for _ in 0..BATCH {
            let Ok(event) = self.inbox.try_recv() else { return };
            let download_over = matches!(event, Event::DownloadEnded);
            self.report(event);
            // The download's dialog closes only once its message loop gets to go on.
            if download_over {
                break;
            }
        }
        // More may wait than were taken here.
        self.reporter.wake();
    }

    fn report(&self, event: Event) {
        match event {
            // A reply fails only if the thread that asked is gone.
            Event::List { pick, reply } => {
                let _ = reply.send(self.library.borrow().listed(pick));
            }
            Event::Begin { id, reply } => self.begin(id, reply),
            Event::Encoding(id) => self.change(|library| library.encoding(id)),
            Event::Analyzing(percent) => {
                self.run.borrow_mut().monitor.analyzing(percent);
                self.refresh();
            }
            Event::Progress { id, percent, elapsed } => self.progressed(id, percent, elapsed),
            Event::Log(line) => self.window.append_text(&line),
            Event::Ended { id, end } => self.ended(id, end),
            Event::Confirm { title, message, reply } => {
                let _ = reply.send(self.prompts.confirm(title, &message));
            }
            Event::DownloadStarted => self.prompts.download_started(),
            Event::Download { status, percent } => {
                self.prompts.download_progress(status, percent);
            }
            Event::DownloadEnded => self.prompts.download_ended(),
            Event::RunEnded(end) => self.run_ended(end),
            Event::Filtered { examined, matching } => {
                self.filtering.set(false);
                self.change(|library| library.keep_matching(&examined, &matching));
            }
            Event::Files(files) => self.change(|library| library.add_dropped(files)),
        }
    }

    fn begin(&self, id: ItemId, reply: Sender<Option<Result<Job, String>>>) {
        let begun = self.library.borrow_mut().begin(id);
        if let Some(job) = &begun {
            self.count_files();
            self.run.borrow_mut().monitor.file_started();
            self.change(|_| {});
            if let Ok(job) = job {
                let heading = "---------------------------";
                let text = format!("Converting {}\r\n{heading}\r\n\r\n", job.input_name);
                self.window.show_text(&text);
            }
        }
        let _ = reply.send(begun);
    }

    // Files can be added and removed during a run.
    fn count_files(&self) {
        let total = self.library.borrow().queue.items().len();
        self.run.borrow_mut().monitor.total = total;
    }

    fn progressed(&self, id: ItemId, percent: f64, elapsed: Duration) {
        self.count_files();
        let name = self.library.borrow().output_name(id);
        let report = self.run.borrow_mut().monitor.progressed(id, &name, percent, elapsed);
        if let Some(report) = report {
            self.window.show_text(&report);
        }
        self.refresh();
    }

    fn ended(&self, id: ItemId, end: ItemEnd) {
        let mut read = Ok(());
        self.change(|library| read = library.ended(id, end));
        if let Err(message) = read {
            self.prompts.tell("Error", &message);
        }
    }

    fn run_ended(&self, end: RunEnd) {
        self.run.borrow_mut().finish();
        self.refresh();
        match end {
            RunEnd::Finished(summary) => {
                // No sound is no reason to keep the summary back.
                let _ = unsafe { MessageBeep(MB_ICONEXCLAMATION) };
                self.prompts.tell("Info", &summary);
            }
            RunEnd::Stopped => {}
            RunEnd::Cancelled => self.prompts.tell("Info", "Operation cancelled"),
            RunEnd::Failed { title, message } => self.prompts.tell(title, &message),
        }
    }
}
