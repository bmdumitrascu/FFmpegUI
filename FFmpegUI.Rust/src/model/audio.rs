//! The audio streams of a file, and what to do with each.

/// The bitrates to pick from, in kb/s. Zero copies the stream as it is.
pub const BITRATES: [u32; 8] = [0, 192, 256, 320, 384, 448, 512, 640];

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum AudioCodec {
    #[default]
    Eac3,
    Ac3,
    Aac,
}

impl AudioCodec {
    pub const ALL: [Self; 3] = [Self::Eac3, Self::Ac3, Self::Aac];

    pub fn name(self) -> &'static str {
        match self {
            Self::Eac3 => "eac3",
            Self::Ac3 => "ac3",
            Self::Aac => "aac",
        }
    }

    /// What follows `-c:a:N`.
    pub fn encoder_arguments(self) -> &'static [&'static str] {
        match self {
            Self::Eac3 => &["eac3"],
            Self::Ac3 => &["ac3"],
            Self::Aac => &["aac", "-aac_coder", "fast"],
        }
    }
}

/// One choice made for a stream.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum StreamSetting {
    Kept(bool),
    Bitrate(u32),
    Codec(AudioCodec),
    Stereo(bool),
    Normalized(bool),
}

#[derive(Clone, Debug)]
pub struct AudioStream {
    pub size_mb: f64,
    pub channels: u32,
    pub language: String,
    pub description: String,
    pub is_kept: bool,
    /// The bitrate to encode with, or 0 to copy the stream as it is.
    pub bitrate: u32,
    pub codec: AudioCodec,
    pub is_stereo: bool,
    pub is_normalized: bool,
}

impl AudioStream {
    pub fn new(size_mb: f64, source_bitrate: u32, channels: u32, language: String) -> Self {
        let bitrate = match source_bitrate {
            0 => "N/A".to_string(),
            bits => format!("{} kb/s", bits / 1000),
        };
        let layout = match channels {
            2 => "stereo".to_string(),
            count => format!("{count} channels"),
        };
        Self {
            size_mb,
            channels,
            description: format!("{language} | {bitrate}, {layout}"),
            language,
            is_kept: true,
            bitrate: 0,
            codec: AudioCodec::default(),
            is_stereo: true,
            is_normalized: true,
        }
    }

    pub fn is_copied(&self) -> bool {
        self.is_kept && self.bitrate == 0
    }

    pub fn is_encoded(&self) -> bool {
        self.is_kept && self.bitrate > 0
    }

    pub fn needs_normalization(&self) -> bool {
        self.is_encoded() && self.is_normalized
    }

    pub fn summary(&self) -> String {
        if self.is_encoded() {
            format!("{} {}k", self.codec.name(), self.bitrate)
        } else if self.is_copied() {
            "Copy".to_string()
        } else {
            String::new()
        }
    }

    fn set(&mut self, setting: StreamSetting) {
        match setting {
            StreamSetting::Kept(kept) => self.is_kept = kept,
            StreamSetting::Bitrate(bitrate) => self.bitrate = bitrate,
            StreamSetting::Codec(codec) => self.codec = codec,
            StreamSetting::Stereo(stereo) => self.is_stereo = stereo,
            StreamSetting::Normalized(normalized) => self.is_normalized = normalized,
        }
    }
}

/// The streams of one file, and which of them is being edited.
#[derive(Clone, Debug, Default)]
pub struct AudioSettings {
    streams: Vec<AudioStream>,
    selected: usize,
}

impl AudioSettings {
    pub fn streams(&self) -> &[AudioStream] {
        &self.streams
    }

    pub fn selected_index(&self) -> usize {
        self.selected
    }

    pub fn selected(&self) -> Option<&AudioStream> {
        self.streams.get(self.selected)
    }

    /// Whether the output gets all the audio exactly as it is.
    pub fn is_untouched(&self) -> bool {
        self.streams.iter().all(AudioStream::is_copied)
    }

    pub fn set_streams(&mut self, streams: Vec<AudioStream>) {
        self.streams = streams;
        self.selected = 0;
    }

    pub fn select(&mut self, index: usize) {
        if index < self.streams.len() {
            self.selected = index;
        }
    }

    /// Changes the stream at a position, if there is one.
    pub fn apply(&mut self, index: usize, setting: StreamSetting) {
        let Some(stream) = self.streams.get_mut(index) else { return };
        stream.set(setting);
        // Whoever keeps a stream goes on to choose its settings.
        if setting == StreamSetting::Kept(true) {
            self.selected = index;
        }
    }

    pub fn apply_to_kept(&mut self, setting: StreamSetting) {
        for stream in self.streams.iter_mut().filter(|stream| stream.is_kept) {
            stream.set(setting);
        }
    }

    /// Makes sure the stream being edited is one that is kept, if there is any.
    pub fn select_kept(&mut self) {
        if self.selected().is_some_and(|stream| !stream.is_kept)
            && let Some(index) = self.streams.iter().position(|stream| stream.is_kept)
        {
            self.selected = index;
        }
    }
}
