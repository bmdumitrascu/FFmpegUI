//! The FFmpeg command lines: converting a file, and measuring a stream's loudness.

use std::ffi::OsString;

use super::job::Job;
use crate::model::audio::{AudioSettings, AudioStream};
use crate::model::video::{VideoCodec, VideoSettings};

/// The gain, in dB, of each audio stream to normalize, by its position.
pub type Gains = Vec<(usize, f64)>;

const STEREO: &str = "aformat=channel_layouts=stereo";

/// Builds the command line that converts one file. Progress goes to stderr, next to
/// FFmpeg's own messages.
pub fn encode(job: &Job, gains: &Gains, log_everything: bool) -> Vec<OsString> {
    let mut arguments = Arguments::default();
    arguments.words("-nostdin -hide_banner -nostats -progress pipe:2 -loglevel");
    arguments.word(if log_everything { "info" } else { "warning" });
    if job.video.codec == VideoCodec::Nvenc {
        arguments.words("-hwaccel cuda -hwaccel_output_format cuda");
    }
    arguments.word("-i");
    arguments.0.push(job.input.clone().into());
    subtitles(&mut arguments, job);
    arguments.words("-map 0:v:0");
    video(&mut arguments, &job.video);
    audio(&mut arguments, &job.audio, gains);
    arguments.0.push(job.output.clone().into());
    arguments.0
}

/// An audio-only EBU R128 scan of a stream exactly as it will be encoded. Progress goes
/// to stdout, leaving stderr for the summary.
pub fn loudness(job: &Job, index: usize, stream: &AudioStream) -> Vec<OsString> {
    let mut arguments = Arguments::default();
    arguments.words("-nostdin -hide_banner -nostats -stats_period 2 -progress pipe:1");
    arguments.words("-loglevel info -i");
    arguments.0.push(job.input.clone().into());
    arguments.words("-map");
    arguments.word(&format!("0:a:{index}"));
    let downmix = if stream.is_stereo { format!("{STEREO},") } else { String::new() };
    arguments.word("-af");
    arguments.word(&format!("{downmix}ebur128=peak=sample:framelog=quiet"));
    arguments.words("-vn -sn -dn -f null NUL");
    arguments.0
}

#[derive(Default)]
struct Arguments(Vec<OsString>);

impl Arguments {
    fn word(&mut self, word: &str) {
        self.0.push(word.into());
    }

    /// Arguments that hold no spaces of their own.
    fn words(&mut self, words: &str) {
        for word in words.split_whitespace() {
            self.word(word);
        }
    }
}

fn subtitles(arguments: &mut Arguments, job: &Job) {
    if !job.preserve_subtitles {
        return;
    }
    // Without the interleave limit, sparse subtitles leave gaps in the audio of an mkv.
    arguments.words(if job.extension.eq_ignore_ascii_case(".mkv") {
        "-map 0:s? -c:s copy -max_interleave_delta 0"
    } else {
        "-map 0:s? -c:s mov_text"
    });
}

fn video(arguments: &mut Arguments, video: &VideoSettings) {
    let bitrate = video.bitrate;
    match video.codec {
        VideoCodec::Copy => arguments.words("-c:v copy"),
        VideoCodec::X265 => {
            arguments.words(&format!("-c:v libx265 -b:v {bitrate}k -preset medium"));
        }
        VideoCodec::Nvenc => arguments.words(&format!(
            "-c:v hevc_nvenc -b:v {bitrate}k -preset p4 -rc vbr -bf 0 \
             -spatial-aq 1 -temporal-aq 1 -rc-lookahead 0"
        )),
    }
}

fn audio(arguments: &mut Arguments, audio: &AudioSettings, gains: &Gains) {
    let kept = audio.streams().iter().enumerate().filter(|(_, stream)| stream.is_kept);
    if !audio.streams().iter().any(|stream| stream.is_kept) {
        return arguments.word("-an");
    }
    if audio.is_untouched() {
        return arguments.words("-map 0:a? -c:a copy");
    }
    for (output, (input, stream)) in kept.enumerate() {
        let gain = gains.iter().find(|(index, _)| *index == input).map(|(_, gain)| *gain);
        audio_stream(arguments, stream, input, output, gain);
    }
}

// The map picks an input stream; everything after it is about its position in the output.
fn audio_stream(
    arguments: &mut Arguments,
    stream: &AudioStream,
    input: usize,
    output: usize,
    gain: Option<f64>,
) {
    let output = format!("a:{output}");
    arguments.words(&format!("-map 0:a:{input} -c:{output}"));
    if stream.is_copied() {
        return arguments.word("copy");
    }
    for word in stream.codec.encoder_arguments() {
        arguments.word(word);
    }
    let bitrate = stream.bitrate;
    arguments.words(&format!(
        "-metadata:s:{output} title=[{bitrate}k] -b:{output} {bitrate}k"
    ));
    if let Some(gain) = gain {
        arguments.word(&format!("-filter:{output}"));
        arguments.word(&gain_filter(gain, stream.is_stereo));
    } else if stream.is_stereo {
        arguments.words(&format!("-ac:{output} 2"));
    }
}

// Downmixing before the gain keeps the signal the same as the one that was analyzed.
fn gain_filter(gain_db: f64, downmix: bool) -> String {
    let rounded = (gain_db * 1000.0).round() / 1000.0;
    let volume = format!("volume={rounded}dB");
    if downmix { format!("{STEREO},{volume}") } else { volume }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::audio::StreamSetting;

    fn job(audio: AudioSettings) -> Job {
        Job {
            id: 1,
            input: "in file.mkv".into(),
            input_name: "in file.mkv".into(),
            output: "out.mkv".into(),
            output_name: "out.mkv".into(),
            extension: ".mkv".into(),
            preserve_subtitles: false,
            duration_seconds: 10,
            file_size_mb: 1.0,
            audio,
            video: VideoSettings::default(),
        }
    }

    fn two_streams() -> AudioSettings {
        let mut audio = AudioSettings::default();
        let stream = AudioStream::new(1.0, 640_000, 6, "en".into());
        audio.set_streams(vec![stream.clone(), stream]);
        audio
    }

    fn line(job: &Job, gains: &Gains) -> String {
        let words = encode(job, gains, false);
        words.iter().map(|word| word.to_string_lossy()).collect::<Vec<_>>().join(" ")
    }

    #[test]
    fn untouched_audio_is_copied_whole() {
        assert!(line(&job(two_streams()), &Vec::new()).ends_with("-map 0:a? -c:a copy out.mkv"));
    }

    #[test]
    fn output_positions_skip_dropped_streams() {
        let mut audio = two_streams();
        audio.apply(0, StreamSetting::Kept(false));
        audio.apply(1, StreamSetting::Bitrate(384));
        let expected = "-map 0:a:1 -c:a:0 eac3 -metadata:s:a:0 title=[384k] -b:a:0 384k \
                        -filter:a:0 aformat=channel_layouts=stereo,volume=-2.5dB out.mkv";
        assert!(line(&job(audio), &vec![(1, -2.5)]).ends_with(expected));
    }
}
