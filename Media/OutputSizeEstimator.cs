using FFmpegUI.Models;

namespace FFmpegUI.Media
{
    /// <summary>
    /// Estimates how large a file will be with its current settings.
    /// </summary>
    public static class OutputSizeEstimator
    {
        public static void Update(WorkItem item)
        {
            var audioSize = item.AudioSettings.Streams.Sum(stream => AudioSize(stream, item.Duration));
            item.EstimatedOutputFileSize = Math.Floor(audioSize + VideoSize(item));
        }

        private static double AudioSize(AudioStream stream, int seconds)
        {
            if (!stream.IsKept)
                return 0;

            return stream.IsEncoded ? EncodedSize(stream.Bitrate, seconds) : stream.Size;
        }

        private static double VideoSize(WorkItem item)
        {
            return item.KeepVideo
                ? item.VideoSettings.Size
                : EncodedSize(item.VideoSettings.Bitrate, item.Duration);
        }

        private static double EncodedSize(double kilobitsPerSecond, int seconds)
        {
            return kilobitsPerSecond * seconds / 1024 / 8;
        }
    }
}
