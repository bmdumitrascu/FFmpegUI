//! Converts one file, from the overwrite question to replacing the original.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use super::arguments::{self, Gains};
use super::job::{ItemEnd, ItemResult, Job, Stop};
use super::loudness;
use super::options::Options;
use super::output::{Line, Log, Progress};
use crate::events::{Event, Reporter};
use crate::model::item::{BYTES_PER_MEGABYTE, ItemId, round_hundredths};
use crate::process::control::Control;
use crate::process::job_object::KillOnExit;
use crate::process::{hidden, lines};

/// What became of a file whose turn came.
pub enum Converted {
    Done(ItemResult),
    /// It had left the list.
    Gone,
    /// The user chose to keep the existing output file.
    Declined,
}

pub struct Converter {
    pub ffmpeg: PathBuf,
    pub control: Arc<Control>,
    pub options: Arc<Options>,
    pub reporter: Reporter,
    pub kill_on_exit: Arc<KillOnExit>,
    /// Parallel conversions can each have a question; they are asked one at a time.
    pub asking: Mutex<()>,
}

impl Converter {
    pub fn convert(&self, id: ItemId) -> Result<Converted, Stop> {
        let job = match self.reporter.ask(|reply| Event::Begin { id, reply }) {
            Some(Some(job)) => job.map_err(Stop::Failed)?,
            Some(None) => return Ok(Converted::Gone),
            None => return Err(Stop::Cancelled),
        };
        if !self.clear_output(&job)? {
            return Ok(Converted::Declined);
        }
        self.reporter.send(Event::Encoding(id));
        let started = self.control.active_time();
        if let Err(stop) = self.encode(&job, started) {
            // The conversion error matters more than a partial file that can't be removed.
            let _ = std::fs::remove_file(&job.output);
            let end = match stop {
                Stop::Cancelled => ItemEnd::Cancelled,
                Stop::Failed(_) => ItemEnd::Failed,
            };
            self.reporter.send(Event::Ended { id, end });
            return Err(stop);
        }
        let elapsed = self.control.active_time() - started;
        self.finish(&job, elapsed)
    }

    fn clear_output(&self, job: &Job) -> Result<bool, Stop> {
        // Overwriting would delete the input before it is read.
        if same_path(&job.output, &job.input) {
            let message =
                format!("{} is the input file. Choose another output name.", job.output_name);
            return Err(Stop::Failed(message));
        }
        if !job.output.exists() {
            return Ok(true);
        }
        let _turn = self.asking.lock().unwrap_or_else(PoisonError::into_inner);
        let message = format!("{} already exists. Do you wish to overwrite?", job.output_name);
        let answer = self.reporter.ask(|reply| Event::Confirm {
            title: "File exists",
            message,
            reply,
        });
        if answer != Some(true) {
            return Ok(false);
        }
        std::fs::remove_file(&job.output)?;
        Ok(true)
    }

    fn finish(&self, job: &Job, elapsed: Duration) -> Result<Converted, Stop> {
        let bytes = std::fs::metadata(&job.output)?.len();
        let output_mb = round_hundredths(bytes as f64 / BYTES_PER_MEGABYTE);
        let replaced = self
            .options
            .delete_original()
            .then(|| replace_original(&job.input, &job.output))
            .transpose();
        let (replaced, failure) = match replaced {
            Ok(replaced) => (replaced, None),
            Err(error) => (None, Some(Stop::from(error))),
        };
        let end = ItemEnd::Done { output_mb, replaced };
        self.reporter.send(Event::Ended { id: job.id, end });
        match failure {
            Some(stop) => Err(stop),
            None => {
                let saved_mb = job.file_size_mb - output_mb;
                Ok(Converted::Done(ItemResult { elapsed, saved_mb }))
            }
        }
    }

    fn encode(&self, job: &Job, started: Duration) -> Result<(), Stop> {
        let gains = self.measure_gains(job)?;
        let arguments = arguments::encode(job, &gains, self.options.show_output());
        let mut log = Log::default();
        let mut progress = Progress::new(job.duration_seconds);
        let code = self.run(arguments, None, &mut |line| match progress.read(line) {
            Line::ProgressReport => self.reporter.send(Event::Progress {
                id: job.id,
                percent: progress.percent(),
                elapsed: self.control.active_time().saturating_sub(started),
            }),
            Line::Log => {
                log.add(line);
                if self.options.show_output() {
                    self.reporter.send(Event::Log(line.to_string()));
                }
            }
            Line::ProgressField => {}
        })?;
        if code != 0 {
            return Err(Stop::Failed(format!(
                "FFmpeg failed while converting {}. Exit code: {code}.\r\n\r\n{}",
                job.input_name,
                log.describe_failure()
            )));
        }
        if std::fs::metadata(&job.output).map_or(0, |data| data.len()) == 0 {
            return Err(Stop::Failed(format!(
                "FFmpeg did not produce a valid output file for {}.",
                job.input_name
            )));
        }
        Ok(())
    }

    fn measure_gains(&self, job: &Job) -> Result<Gains, Stop> {
        let mut gains = Gains::new();
        let streams = job.audio.streams().iter().enumerate();
        for (index, stream) in streams.filter(|(_, stream)| stream.needs_normalization()) {
            let mut log = Log::default();
            let mut progress = Progress::new(job.duration_seconds);
            let mut report = |line: &str| {
                if progress.read(line) == Line::ProgressReport {
                    self.reporter.send(Event::Analyzing(progress.percent()));
                }
            };
            let arguments = arguments::loudness(job, index, stream);
            let code = self.run(arguments, Some(&mut report), &mut |line| log.add(line))?;
            let failure = |what: &str| {
                let message = format!("{what} {}.\r\n{}", job.input_name, log.describe_failure());
                Stop::Failed(message)
            };
            if code != 0 {
                return Err(failure("Loudness analysis failed for"));
            }
            let gain = loudness::gain_db(&log)
                .ok_or_else(|| failure("FFmpeg did not return valid EBU R128 measurements for"))?;
            gains.push((index, gain));
        }
        Ok(gains)
    }

    /// Runs FFmpeg, holding it while the run is paused and ending it when cancelled.
    fn run(
        &self,
        arguments: Vec<OsString>,
        on_output: Option<&mut dyn FnMut(&str)>,
        on_error: &mut (dyn FnMut(&str) + Send),
    ) -> Result<i32, Stop> {
        if !self.control.wait_while_paused() {
            return Err(Stop::Cancelled);
        }
        let stdout = if on_output.is_some() { Stdio::piped() } else { Stdio::null() };
        let mut child = hidden(&self.ffmpeg)
            .args(arguments)
            .stdout(stdout)
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|error| Stop::Failed(format!("Failed to start FFmpeg: {error}")))?;
        self.kill_on_exit.adopt(&child);
        let registration = self.control.register(&child);
        let errors = child.stderr.take().expect("stderr is piped");
        match (child.stdout.take(), on_output) {
            (Some(output), Some(on_output)) => std::thread::scope(|scope| {
                scope.spawn(|| lines::read(errors, on_error));
                lines::read(output, on_output);
            }),
            _ => lines::read(errors, on_error),
        }
        let status = child.wait()?;
        drop(registration);
        if self.control.is_cancelled() {
            return Err(Stop::Cancelled);
        }
        Ok(status.code().unwrap_or(-1))
    }
}

fn same_path(first: &Path, second: &Path) -> bool {
    first.to_string_lossy().to_lowercase() == second.to_string_lossy().to_lowercase()
}

/// Puts a converted file in the place of its original, and says where it is now.
fn replace_original(original: &Path, converted: &Path) -> std::io::Result<PathBuf> {
    let mut replacement = match converted.extension() {
        Some(extension) => original.with_extension(extension),
        None => original.with_extension(""),
    };
    if same_path(&replacement, original) {
        std::fs::rename(converted, original)?;
        return Ok(original.to_path_buf());
    }
    // The name with the new extension can belong to another file, which must survive.
    if replacement.exists() {
        replacement = converted.to_path_buf();
    } else {
        std::fs::rename(converted, &replacement)?;
    }
    std::fs::remove_file(original)?;
    Ok(replacement)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replacing_spares_another_file_of_the_new_name() {
        let folder = std::env::temp_dir().join(format!("ffmpegui-replace-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let [original, other, converted] =
            ["a.avi", "a.mkv", "a_1.mkv"].map(|name| folder.join(name));
        for file in [&original, &other, &converted] {
            std::fs::write(file, "x").unwrap();
        }
        assert_eq!(replace_original(&original, &converted).unwrap(), converted);
        assert!(!original.exists() && other.exists());
        std::fs::remove_dir_all(folder).unwrap();
    }
}
