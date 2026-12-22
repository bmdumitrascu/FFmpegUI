using FFmpegUI.Conversion;
using FFmpegUI.Models;

namespace FFmpegUI.WinUI.Conversion
{
    /// <summary>
    /// Builds the FFmpeg command line that converts one file.
    /// </summary>
    public static class EncodeArgumentsBuilder
    {
        private const short X265 = 1;
        private const short Nvenc = 2;

        public static string Build(EncodeRequest request)
        {
            var item = request.Item;

            // Progress goes to stderr, next to FFmpeg's own messages.
            string[] parts =
            [
                "-nostdin -hide_banner -nostats -progress pipe:2",
                request.LogEverything ? "-loglevel info" : "-loglevel warning",
                item.VideoSettings.Codec == Nvenc ? "-hwaccel cuda -hwaccel_output_format cuda" : "",
                $"-i \"{item.Input}\"",
                SubtitleArguments(item),
                "-map 0:v:0",
                VideoArguments(item.VideoSettings),
                AudioArgumentsBuilder.Build(item.AudioSettings, request.GainsDb),
                $"\"{request.OutputFile}\""
            ];

            return string.Join(' ', parts.Where(part => part.Length > 0));
        }

        private static string SubtitleArguments(WorkItem item)
        {
            if (!item.PreserveSubtitles)
                return "";

            var isMkv = (item.OutputExtension ?? ".mkv").Equals(".mkv", StringComparison.OrdinalIgnoreCase);

            // Without the interleave limit, sparse subtitles leave gaps in the audio of an mkv.
            return isMkv
                ? "-map 0:s? -c:s copy -max_interleave_delta 0"
                : "-map 0:s? -c:s mov_text";
        }

        private static string VideoArguments(WorkItemVideoSettings video)
        {
            return video.Codec switch
            {
                X265 => $"-c:v libx265 -b:v {video.Bitrate}k -preset medium",
                Nvenc => $"-c:v hevc_nvenc -b:v {video.Bitrate}k -preset p4 -rc vbr -bf 0 " +
                    "-spatial-aq 1 -temporal-aq 1 -rc-lookahead 0",
                _ => "-c:v copy"
            };
        }
    }
}
