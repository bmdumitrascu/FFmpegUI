//! What background work tells, and asks of, the user interface.

use std::path::PathBuf;
use std::sync::mpsc::{Sender, channel};
use std::time::Duration;

use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_APP};

use crate::convert::job::{ItemEnd, Job};
use crate::model::item::ItemId;

/// The window message that says there are events to take.
pub const WM_EVENTS: u32 = WM_APP + 1;

/// Which files a run wants listed.
#[derive(Clone, Copy, PartialEq)]
pub enum Pick {
    All,
    /// Video copied, audio not: what can run side by side.
    AudioOnly,
    VideoEncoded,
}

/// How a run ended.
pub enum RunEnd {
    /// With what to tell the user.
    Finished(String),
    /// The user stopped it at a question.
    Stopped,
    Cancelled,
    Failed { title: &'static str, message: String },
}

pub enum Event {
    /// The listed files a run picks from, in order.
    List { pick: Pick, reply: Sender<Vec<ItemId>> },
    /// A file's turn has come. No job if it has left the list.
    Begin { id: ItemId, reply: Sender<Option<Result<Job, String>>> },
    Encoding(ItemId),
    Analyzing(f64),
    Progress { id: ItemId, percent: f64, elapsed: Duration },
    Log(String),
    Ended { id: ItemId, end: ItemEnd },
    Confirm { title: &'static str, message: String, reply: Sender<bool> },
    DownloadStarted,
    Download { status: &'static str, percent: Option<f64> },
    DownloadEnded,
    RunEnded(RunEnd),
    /// The files that passed the filter.
    Filtered { examined: Vec<ItemId>, matching: Vec<ItemId> },
    /// Files dropped or picked.
    Files(Vec<PathBuf>),
}

#[derive(Clone)]
pub struct Reporter {
    events: Sender<Event>,
    /// The window to wake, as a number so any thread may hold it.
    window: isize,
}

impl Reporter {
    pub fn new(events: Sender<Event>, window: HWND) -> Self {
        Self { events, window: window.0 as isize }
    }

    pub fn send(&self, event: Event) {
        // The receiver is only gone while the app is closing.
        if self.events.send(event).is_ok() {
            self.wake();
        }
    }

    /// Has the window look for events.
    pub fn wake(&self) {
        let window = HWND(self.window as *mut _);
        // Fails only for a window that is gone, which takes nothing any more.
        let _ = unsafe { PostMessageW(Some(window), WM_EVENTS, WPARAM(0), LPARAM(0)) };
    }

    /// Sends a question and waits for its answer; none while the app is closing.
    pub fn ask<T>(&self, question: impl FnOnce(Sender<T>) -> Event) -> Option<T> {
        let (reply, answer) = channel();
        self.send(question(reply));
        answer.recv().ok()
    }
}
