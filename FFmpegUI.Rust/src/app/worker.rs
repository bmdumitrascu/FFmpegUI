//! The thread of a run: finds or installs FFmpeg, then converts.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use crate::convert::converter::Converter;
use crate::convert::job::Stop;
use crate::convert::options::Options;
use crate::convert::runner::Runner;
use crate::events::{Event, Reporter, RunEnd};
use crate::ffmpeg::{install, locate};
use crate::process::control::Control;
use crate::process::job_object::KillOnExit;

const SETUP_FAILED: &str = "FFmpeg setup failed";

/// What the thread takes with it.
pub struct Worker {
    pub control: Arc<Control>,
    pub options: Arc<Options>,
    pub kill_on_exit: Arc<KillOnExit>,
    pub reporter: Reporter,
}

pub fn work(worker: Worker) -> RunEnd {
    match find_ffmpeg(&worker.reporter) {
        Ok(Some(ffmpeg)) => convert(worker, ffmpeg),
        Ok(None) => RunEnd::Stopped,
        Err(message) => RunEnd::Failed { title: SETUP_FAILED, message },
    }
}

/// Nothing when the user does not want it installed.
fn find_ffmpeg(reporter: &Reporter) -> Result<Option<PathBuf>, String> {
    if let Some(found) = locate::ffmpeg() {
        return Ok(Some(found));
    }
    let answer = reporter.ask(|reply| Event::Confirm {
        title: "FFmpeg required",
        message: "FFmpeg was not found. Download and install a local copy now?".to_string(),
        reply,
    });
    if answer != Some(true) {
        return Ok(None);
    }
    install_ffmpeg(reporter).map(Some)
}

fn install_ffmpeg(reporter: &Reporter) -> Result<PathBuf, String> {
    reporter.send(Event::DownloadStarted);
    let installed = install::download_and_install(&mut |status, percent| {
        reporter.send(Event::Download { status, percent });
    });
    reporter.send(Event::DownloadEnded);
    installed
        .and_then(|()| locate::ffmpeg().ok_or_else(|| "It does not run.".to_string()))
        .map_err(|error| format!("FFmpeg could not be installed: {error}"))
}

fn convert(worker: Worker, ffmpeg: PathBuf) -> RunEnd {
    let converter = Converter {
        ffmpeg,
        control: worker.control,
        options: worker.options,
        reporter: worker.reporter,
        kill_on_exit: worker.kill_on_exit,
        asking: Mutex::default(),
    };
    match Runner::new(&converter).run() {
        Ok(Some(summary)) => RunEnd::Finished(summary),
        Ok(None) => RunEnd::Stopped,
        Err(Stop::Cancelled) => RunEnd::Cancelled,
        Err(Stop::Failed(message)) => RunEnd::Failed { title: "Conversion failed", message },
    }
}
