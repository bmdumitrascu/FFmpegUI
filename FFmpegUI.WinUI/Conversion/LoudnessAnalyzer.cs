using FFmpegUI.Conversion;
using FFmpegUI.Models;
using System.Globalization;
using System.Text.RegularExpressions;

namespace FFmpegUI.WinUI.Conversion
{
    /// <summary>
    /// Measures the loudness of the audio exactly as it will be encoded, with an audio-only
    /// EBU R128 scan. Applying the resulting constant gain keeps the dynamics and is far cheaper
    /// than FFmpeg's loudnorm filter.
    /// </summary>
    public sealed partial class LoudnessAnalyzer
    {
        private readonly IConversionObserver _observer;
        private readonly FFmpegRunner _ffmpeg;

        public LoudnessAnalyzer(IConversionObserver observer, FFmpegRunner ffmpeg)
        {
            _observer = observer;
            _ffmpeg = ffmpeg;
        }

        public async Task<LoudnessMeasurements> AnalyzeAsync(WorkItem item, AudioStream stream, CancellationToken cancellation)
        {
            var log = new FFmpegLog();
            var exitCode = await _ffmpeg.RunAsync(
                item, BuildArguments(item, stream), log.Add, ProgressReader(item), cancellation);

            if (exitCode != 0)
                throw Failure($"Loudness analysis failed for {item.InputDisplay}.", log);

            return ParseSummary(item, log);
        }

        private static string BuildArguments(WorkItem item, AudioStream stream)
        {
            var downmix = stream.IsStereo ? "aformat=channel_layouts=stereo," : "";

            // Progress goes to stdout, leaving stderr for the loudness summary.
            return "-nostdin -hide_banner -nostats -stats_period 2 -progress pipe:1 -loglevel info " +
                $"-i \"{item.Input}\" " +
                $"-map 0:a:{stream.Index} " +
                $"-af \"{downmix}ebur128=peak=sample:framelog=quiet\" " +
                "-vn -sn -dn -f null NUL";
        }

        private Action<string> ProgressReader(WorkItem item)
        {
            var parser = new FFmpegProgressParser(item.Duration);

            return line =>
            {
                if (parser.Read(line) == FFmpegLineKind.ProgressReport)
                    _observer.AnalysisProgressed(parser.Percent);
            };
        }

        private static LoudnessMeasurements ParseSummary(WorkItem item, FFmpegLog log)
        {
            var output = log.ToString();

            if (LastValue(LoudnessPattern(), output) is not { } loudness || LastValue(PeakPattern(), output) is not { } peak)
                throw Failure($"FFmpeg did not return valid EBU R128 measurements for {item.InputDisplay}.", log);

            return new LoudnessMeasurements(loudness, peak);
        }

        // The summary comes last, so the last match is the one that counts.
        private static double? LastValue(Regex pattern, string output)
        {
            var text = pattern.Matches(output).LastOrDefault()?.Groups["value"].Value;

            return double.TryParse(text, NumberStyles.Float, CultureInfo.InvariantCulture, out var value) && double.IsFinite(value)
                ? value
                : null;
        }

        private static InvalidOperationException Failure(string message, FFmpegLog log)
        {
            return new InvalidOperationException(message + Environment.NewLine + log.DescribeFailure());
        }

        [GeneratedRegex(@"\bI:\s*(?<value>-?(?:\d+(?:\.\d+)?|inf))\s*LUFS", RegexOptions.IgnoreCase)]
        private static partial Regex LoudnessPattern();

        [GeneratedRegex(@"\bPeak:\s*(?<value>-?(?:\d+(?:\.\d+)?|inf))\s*dBFS", RegexOptions.IgnoreCase)]
        private static partial Regex PeakPattern();
    }
}
