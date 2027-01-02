//! Reading what FFmpeg writes: its progress fields and its log.

use std::collections::VecDeque;

const MAX_LINES: usize = 80;
const MAX_REPORTED_LINES: usize = 10;

const ERROR_TERMS: [&str; 8] = [
    "error",
    "failed",
    "could not",
    "does not support",
    "minimum required",
    "nothing was written",
    "invalid argument",
    "not implemented",
];

const OTHER_FIELDS: [&str; 8] =
    ["bitrate", "speed", "fps", "frame", "dup_frames", "drop_frames", "out_time", "total_size"];

#[derive(Debug, PartialEq)]
pub enum Line {
    /// A message of FFmpeg's own.
    Log,
    ProgressField,
    /// The field that ends a block of progress fields.
    ProgressReport,
}

/// Reads the key=value lines written by FFmpeg's -progress option.
pub struct Progress {
    duration_seconds: u64,
    position_microseconds: i64,
    ended: bool,
}

impl Progress {
    pub fn new(duration_seconds: u64) -> Self {
        Self { duration_seconds, position_microseconds: 0, ended: false }
    }

    pub fn percent(&self) -> f64 {
        if self.ended {
            return 100.0;
        }
        if self.duration_seconds == 0 {
            return 0.0;
        }
        let seconds = self.position_microseconds as f64 / 1_000_000.0;
        (seconds / self.duration_seconds as f64 * 100.0).clamp(0.0, 100.0)
    }

    pub fn read(&mut self, line: &str) -> Line {
        let Some((key, value)) = line.split_once('=') else { return Line::Log };
        match key {
            // FFmpeg writes microseconds under both names.
            "out_time_us" | "out_time_ms" => {
                if let Ok(position) = value.trim().parse() {
                    self.position_microseconds = position;
                }
                Line::ProgressField
            }
            "progress" => {
                self.ended = value.trim() == "end";
                Line::ProgressReport
            }
            _ if OTHER_FIELDS.contains(&key) || key.starts_with("stream_") => Line::ProgressField,
            _ => Line::Log,
        }
    }
}

/// Keeps the last lines FFmpeg wrote, to explain a failure.
#[derive(Default)]
pub struct Log {
    lines: VecDeque<String>,
}

impl Log {
    pub fn add(&mut self, line: &str) {
        self.lines.push_back(line.to_string());
        if self.lines.len() > MAX_LINES {
            self.lines.pop_front();
        }
    }

    pub fn lines(&self) -> impl DoubleEndedIterator<Item = &str> {
        self.lines.iter().map(String::as_str)
    }

    pub fn describe_failure(&self) -> String {
        let mut errors: Vec<&str> = Vec::new();
        for line in self.lines() {
            let lower = line.to_lowercase();
            if ERROR_TERMS.iter().any(|term| lower.contains(term)) && !errors.contains(&line) {
                errors.push(line);
            }
        }
        if errors.is_empty() {
            errors = self.lines().collect();
        }
        errors[errors.len().saturating_sub(MAX_REPORTED_LINES)..].join("\r\n")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn progress_follows_the_position() {
        let mut progress = Progress::new(10);
        assert_eq!(progress.read("out_time_us=2500000"), Line::ProgressField);
        assert_eq!(progress.read("progress=continue"), Line::ProgressReport);
        assert_eq!(progress.percent(), 25.0);
        assert_eq!(progress.read("[x] something = odd"), Line::Log);
    }

    #[test]
    fn a_failure_is_described_by_its_errors() {
        let mut log = Log::default();
        for line in ["frame info", "Error: boom", "Error: boom", "more"] {
            log.add(line);
        }
        assert_eq!(log.describe_failure(), "Error: boom");
    }
}
