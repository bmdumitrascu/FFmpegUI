//! Turns the summary of an EBU R128 scan into a constant gain, which keeps the dynamics and
//! is far cheaper than FFmpeg's loudnorm filter.

use super::output::Log;

const TARGET_INTEGRATED_LOUDNESS: f64 = -23.0;
const TARGET_SAMPLE_PEAK: f64 = -1.5;

/// The gain that reaches the target loudness without pushing the peak over its limit.
pub fn gain_db(log: &Log) -> Option<f64> {
    let loudness = last_value(log, "I:", "LUFS")?;
    let peak = last_value(log, "Peak:", "dBFS")?;
    Some((TARGET_INTEGRATED_LOUDNESS - loudness).min(TARGET_SAMPLE_PEAK - peak))
}

// The summary comes last, so the last match is the one that counts.
fn last_value(log: &Log, label: &str, unit: &str) -> Option<f64> {
    log.lines().rev().find_map(|line| value(line, label, unit)).filter(|value| value.is_finite())
}

/// The number in a line such as `I: -19.8 LUFS`.
fn value(line: &str, label: &str, unit: &str) -> Option<f64> {
    let (before, after) = line.split_once(label)?;
    if before.ends_with(|character: char| character.is_alphanumeric()) {
        return None;
    }
    let (number, _) = after.split_once(unit)?;
    number.trim().parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_gain_stops_at_the_peak_limit() {
        let mut log = Log::default();
        for line in ["    I:         -30.0 LUFS", "    Peak:       -4.0 dBFS"] {
            log.add(line);
        }
        assert_eq!(gain_db(&log), Some(2.5));
    }

    #[test]
    fn silence_has_no_gain() {
        let mut log = Log::default();
        log.add("I: -70.0 LUFS");
        log.add("Peak: -inf dBFS");
        assert_eq!(gain_db(&log), None);
    }
}
