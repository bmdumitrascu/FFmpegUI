//! Which files to keep on the list.

#[derive(Clone, Copy, Debug, Default)]
pub struct Filter {
    pub size_mb_at_least: Option<f64>,
    pub video_kbps_at_least: Option<f64>,
    pub multiple_audio: bool,
    pub multichannel_audio: bool,
}

/// The facts about a file that the filter looks at.
#[derive(Clone, Copy, Debug, Default)]
pub struct Traits {
    pub audio_count: usize,
    pub has_multichannel_audio: bool,
    /// In bits per second.
    pub video_bitrate: f64,
}

impl Filter {
    /// Whether a file meets every condition.
    pub fn matches(&self, file_size_mb: f64, traits: Traits) -> bool {
        self.size_mb_at_least.is_none_or(|size| file_size_mb >= size)
            && self.video_kbps_at_least.is_none_or(|kbps| traits.video_bitrate / 1000.0 >= kbps)
            && (!self.multiple_audio || traits.audio_count > 1)
            && (!self.multichannel_audio || traits.has_multichannel_audio)
    }
}
