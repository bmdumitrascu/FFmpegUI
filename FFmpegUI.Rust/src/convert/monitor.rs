//! How a run is going: percentage, window title, status line and the parallel report.

use std::time::Duration;

use super::runner::clock;
use crate::model::item::ItemId;

pub const IDLE_TITLE: &str = "FFmpeg UI";

#[derive(Default)]
pub struct Monitor {
    parallel: bool,
    /// Each file converting side by side: its id, output name and percentage.
    percents: Vec<(ItemId, String, f64)>,
    started: usize,
    /// The number of files listed, which can change during a run.
    pub total: usize,
    percent: f64,
    status: String,
    title: String,
}

impl Monitor {
    pub fn percent(&self) -> f64 {
        self.percent
    }

    pub fn status(&self) -> &str {
        &self.status
    }

    pub fn title(&self) -> &str {
        if self.title.is_empty() { IDLE_TITLE } else { &self.title }
    }

    pub fn start(&mut self, parallel: bool, total: usize) {
        *self = Self { parallel, total, ..Self::default() };
    }

    pub fn finish(&mut self) {
        self.title.clear();
    }

    pub fn file_started(&mut self) {
        self.started += 1;
        if !self.parallel {
            self.percent = 0.0;
        }
    }

    pub fn analyzing(&mut self, percent: f64) {
        self.percent = percent;
        self.title = format!("{percent:.1}% Analyzing audio {}", self.position());
        self.status = format!("Analyzing audio {}", self.position());
    }

    /// Returns the report to show when several files run side by side.
    pub fn progressed(
        &mut self,
        id: ItemId,
        name: &str,
        percent: f64,
        elapsed: Duration,
    ) -> Option<String> {
        self.status = format!("Processing {}:  {}", self.position(), clock(elapsed));
        if !self.parallel {
            self.percent = percent;
            self.title = format!("{percent:.1}% Converting {}", self.position());
            return None;
        }
        match self.percents.iter_mut().find(|entry| entry.0 == id) {
            Some(entry) => entry.2 = percent,
            None => self.percents.push((id, name.to_string(), percent)),
        }
        let total: f64 = self.percents.iter().map(|entry| entry.2).sum();
        self.percent = total / self.percents.len() as f64;
        let active = self.percents.iter().filter(|entry| entry.2 < 100.0).count();
        self.title = format!("{:.1}% Converting ({active} active)", self.percent);
        let lines: Vec<_> = self.percents.iter().map(describe).collect();
        Some(lines.join("\r\n"))
    }

    fn position(&self) -> String {
        format!("{}/{}", self.started, self.total)
    }
}

fn describe((_, name, percent): &(ItemId, String, f64)) -> String {
    let state =
        if *percent >= 100.0 { "COMPLETE".to_string() } else { format!("{percent:.1}%") };
    format!("Converting {name}... {state}")
}
