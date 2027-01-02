//! What to do with the video stream of a file.

/// The bitrates offered, in kb/s; any other can be typed.
pub const BITRATES: [u32; 11] =
    [15000, 12000, 10000, 8000, 6000, 5000, 4000, 3000, 2500, 2000, 1500];

/// The containers a re-encoded file can go into.
pub const CONTAINERS: [&str; 2] = [".mp4", ".mkv"];

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum VideoCodec {
    #[default]
    Copy,
    X265,
    Nvenc,
}

impl VideoCodec {
    pub const ALL: [Self; 3] = [Self::Copy, Self::X265, Self::Nvenc];

    pub fn label(self) -> &'static str {
        match self {
            Self::Copy => "Copy",
            Self::X265 => "HEVC (x265)",
            Self::Nvenc => "Nvidia NVENC",
        }
    }
}

/// One choice made for the video.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum VideoSetting {
    Codec(VideoCodec),
    Bitrate(u32),
}

#[derive(Clone, Debug)]
pub struct VideoSettings {
    pub codec: VideoCodec,
    pub bitrate: u32,
    pub size_mb: f64,
    /// In bits per second, as the file says.
    pub source_bitrate: u32,
}

impl Default for VideoSettings {
    fn default() -> Self {
        Self { codec: VideoCodec::Copy, bitrate: 6000, size_mb: 0.0, source_bitrate: 0 }
    }
}

impl VideoSettings {
    pub fn apply(&mut self, setting: VideoSetting) {
        match setting {
            VideoSetting::Codec(codec) => self.codec = codec,
            VideoSetting::Bitrate(bitrate) => self.bitrate = bitrate,
        }
    }
}
