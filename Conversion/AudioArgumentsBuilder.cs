using FFmpegUI.Models;
using System.Globalization;

namespace FFmpegUI.Conversion
{
    /// <summary>
    /// Builds the part of the FFmpeg command line that copies or encodes each kept audio stream.
    /// </summary>
    public static class AudioArgumentsBuilder
    {
        /// <param name="gainsDb">The gain of each stream to normalize.</param>
        public static string Build(WorkItemAudioSettings audio, IReadOnlyDictionary<AudioStream, double> gainsDb)
        {
            var kept = audio.Streams.Where(stream => stream.IsKept).ToList();

            if (kept.Count == 0)
                return "-an";

            if (audio.IsUntouched)
                return "-map 0:a? -c:a copy";

            return string.Join(' ', kept.Select((stream, outputIndex) => StreamArguments(stream, outputIndex, gainsDb)));
        }

        // The map picks an input stream; everything after it is about its position in the output.
        private static string StreamArguments(AudioStream stream, int outputIndex, IReadOnlyDictionary<AudioStream, double> gainsDb)
        {
            var output = $"a:{outputIndex}";
            var map = $"-map 0:a:{stream.Index}";

            if (stream.IsCopied)
                return $"{map} -c:{output} copy";

            var encoding = $"{map} -c:{output} {stream.Codec.Value} " +
                $"-metadata:s:{output} title=\"[{stream.Bitrate}k]\" -b:{output} {stream.Bitrate}k";

            if (gainsDb.TryGetValue(stream, out var gainDb))
                return $"{encoding} -filter:{output} \"{GainFilter(gainDb, stream.IsStereo)}\"";

            return stream.IsStereo ? $"{encoding} -ac:{output} 2" : encoding;
        }

        // Downmixing before the gain keeps the signal the same as the one that was analyzed.
        private static string GainFilter(double gainDb, bool downmix)
        {
            var volume = $"volume={gainDb.ToString("0.###", CultureInfo.InvariantCulture)}dB";
            return downmix ? $"aformat=channel_layouts=stereo,{volume}" : volume;
        }
    }
}
