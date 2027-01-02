//! Decides the order in which files are converted, and which run at the same time.

use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use super::converter::{Converted, Converter};
use super::job::{ItemResult, Stop};
use crate::events::{Event, Pick};
use crate::model::item::ItemId;

pub struct Runner<'a> {
    converter: &'a Converter,
    results: Mutex<Vec<ItemResult>>,
}

impl<'a> Runner<'a> {
    pub fn new(converter: &'a Converter) -> Self {
        Self { converter, results: Mutex::default() }
    }

    /// What was done, or nothing when the user stopped at an existing output file.
    pub fn run(self) -> Result<Option<String>, Stop> {
        let finished = if self.converter.options.parallel_audio() {
            // Audio-only conversions run side by side; the ones that encode video follow.
            self.run_side_by_side()?;
            self.run_in_order(Pick::VideoEncoded)?
        } else {
            self.run_in_order(Pick::All)?
        };
        Ok(finished.then(|| self.summary()))
    }

    fn run_side_by_side(&self) -> Result<(), Stop> {
        let ids = self.list(Pick::AudioOnly)?;
        let cores = std::thread::available_parallelism().map_or(1, |count| count.get());
        let workers = (cores / 2).max(1).min(ids.len());
        let next = AtomicUsize::new(0);
        // Every file gets its turn; the first failure is reported once they have all had it.
        let failure = Mutex::new(None);
        std::thread::scope(|scope| {
            for _ in 0..workers {
                scope.spawn(|| {
                    while let Some(&id) = ids.get(next.fetch_add(1, Ordering::Relaxed)) {
                        if self.converter.control.is_cancelled() {
                            break;
                        }
                        if let Err(stop) = self.convert(id) {
                            failure.lock().unwrap().get_or_insert(stop);
                        }
                    }
                });
            }
        });
        if self.converter.control.is_cancelled() {
            return Err(Stop::Cancelled);
        }
        failure.into_inner().unwrap().map_or(Ok(()), Err)
    }

    // Lists the files again each time, so those added or removed during the run count.
    fn run_in_order(&self, pick: Pick) -> Result<bool, Stop> {
        let mut attempted: Vec<ItemId> = Vec::new();
        loop {
            let listed = self.list(pick)?;
            let Some(next) = listed.into_iter().find(|id| !attempted.contains(id)) else {
                return Ok(true);
            };
            if self.converter.control.is_cancelled() {
                return Err(Stop::Cancelled);
            }
            attempted.push(next);
            if !self.convert(next)? {
                return Ok(false);
            }
        }
    }

    /// False when the user declined to overwrite.
    fn convert(&self, id: ItemId) -> Result<bool, Stop> {
        match self.converter.convert(id)? {
            Converted::Done(result) => self.results.lock().unwrap().push(result),
            Converted::Gone => {}
            Converted::Declined => return Ok(false),
        }
        Ok(true)
    }

    fn list(&self, pick: Pick) -> Result<Vec<ItemId>, Stop> {
        let listed = self.converter.reporter.ask(|reply| Event::List { pick, reply });
        listed.ok_or(Stop::Cancelled)
    }

    fn summary(&self) -> String {
        let results = self.results.lock().unwrap();
        let elapsed = results.iter().map(|result| result.elapsed).sum();
        let saved_mb = results.iter().map(|result| result.saved_mb).sum();
        summarize(results.len(), elapsed, saved_mb)
    }
}

fn summarize(count: usize, elapsed: Duration, saved_mb: f64) -> String {
    let files = if count == 1 { "file" } else { "files" };
    let saved = if saved_mb.abs() > 1024.0 {
        format!("{} GB", crate::model::item::round_hundredths(saved_mb / 1024.0))
    } else {
        format!("{} MB", crate::model::item::round_hundredths(saved_mb))
    };
    format!(
        "Done. Processed {count} {files} in {}\r\nCumulated file size reduction: {saved}",
        clock(elapsed)
    )
}

/// `hh:mm:ss`.
pub fn clock(time: Duration) -> String {
    let seconds = time.as_secs();
    format!("{:02}:{:02}:{:02}", seconds / 3600 % 24, seconds / 60 % 60, seconds % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_summary_names_the_time_and_the_saving() {
        let text = summarize(1, Duration::from_secs(3723), 1536.0);
        assert_eq!(
            text,
            "Done. Processed 1 file in 01:02:03\r\nCumulated file size reduction: 1.5 GB"
        );
    }
}
