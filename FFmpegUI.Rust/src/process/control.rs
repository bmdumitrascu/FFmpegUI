//! Pauses and cancels a run by freezing or ending its processes, and keeps the clock that
//! stops while paused.

use std::os::windows::io::AsRawHandle;
use std::process::Child;
use std::sync::{Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use windows::Win32::Foundation::HANDLE;
use windows::Win32::System::Threading::TerminateProcess;

windows::core::link!("ntdll.dll" "system" fn NtSuspendProcess(process: HANDLE) -> i32);
windows::core::link!("ntdll.dll" "system" fn NtResumeProcess(process: HANDLE) -> i32);

#[derive(Default)]
pub struct Control {
    state: Mutex<State>,
    resumed: Condvar,
}

#[derive(Default)]
struct State {
    /// Handles of the running processes, as numbers so any thread may use them.
    processes: Vec<isize>,
    paused: bool,
    cancelled: bool,
    clock: Clock,
}

/// Registered until dropped; drop it before the process handle goes.
pub struct Registration<'a> {
    control: &'a Control,
    process: isize,
}

impl Control {
    pub fn is_paused(&self) -> bool {
        self.state().paused
    }

    pub fn is_cancelled(&self) -> bool {
        self.state().cancelled
    }

    /// How long the run has been going, without its pauses.
    pub fn active_time(&self) -> Duration {
        self.state().clock.elapsed()
    }

    /// Gets ready for a new run.
    pub fn reset(&self) {
        let mut state = self.state();
        state.paused = false;
        state.cancelled = false;
        state.clock = Clock::default();
        state.clock.start();
    }

    pub fn toggle_pause(&self) {
        let mut state = self.state();
        state.paused = !state.paused;
        if state.paused {
            state.clock.stop();
            // A process that has just ended is left alone.
            state.each(|process| unsafe { NtSuspendProcess(process) });
        } else {
            state.each(|process| unsafe { NtResumeProcess(process) });
            state.clock.start();
            self.resumed.notify_all();
        }
    }

    pub fn cancel(&self) {
        let mut state = self.state();
        state.cancelled = true;
        state.each(|process| unsafe { TerminateProcess(process, 1) });
        self.resumed.notify_all();
    }

    /// Waits while the run is paused; false when it has been cancelled instead.
    pub fn wait_while_paused(&self) -> bool {
        let state = self.state();
        let state = self
            .resumed
            .wait_while(state, |state| state.paused && !state.cancelled)
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        !state.cancelled
    }

    pub fn register(&self, child: &Child) -> Registration<'_> {
        let process = child.as_raw_handle() as isize;
        let mut state = self.state();
        state.processes.push(process);
        // The run may have been cancelled or paused while the process was starting.
        let handle = HANDLE(process as *mut _);
        if state.cancelled {
            let _ = unsafe { TerminateProcess(handle, 1) };
        } else if state.paused {
            unsafe { NtSuspendProcess(handle) };
        }
        Registration { control: self, process }
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

impl State {
    fn each<T>(&self, mut act: impl FnMut(HANDLE) -> T) {
        for &process in &self.processes {
            let _ = act(HANDLE(process as *mut _));
        }
    }
}

impl Drop for Registration<'_> {
    fn drop(&mut self) {
        self.control.state().processes.retain(|&process| process != self.process);
    }
}

#[derive(Default)]
struct Clock {
    before: Duration,
    since: Option<Instant>,
}

impl Clock {
    fn elapsed(&self) -> Duration {
        self.before + self.since.map_or(Duration::ZERO, |since| since.elapsed())
    }

    fn start(&mut self) {
        self.since = Some(Instant::now());
    }

    fn stop(&mut self) {
        self.before = self.elapsed();
        self.since = None;
    }
}
