using FFmpegUI.Models;

namespace FFmpegUI.BulkEdit
{
    /// <summary>
    /// Tells whether files have the same audio streams: the same number of streams,
    /// with the same bitrate and language at each position.
    /// </summary>
    public static class AudioStreamMatcher
    {
        public static bool AllMatch(IReadOnlyList<WorkItem> items)
        {
            return items.Count == 0
                || items.All(item => SameStreams(items[0].AudioSettings.Streams, item.AudioSettings.Streams));
        }

        private static bool SameStreams(IList<AudioStream> first, IList<AudioStream> second)
        {
            return first.Count == second.Count
                && first.Zip(second).All(pair => SameStream(pair.First, pair.Second));
        }

        private static bool SameStream(AudioStream first, AudioStream second)
        {
            return first.SourceBitrate == second.SourceBitrate
                && string.Equals(first.Language, second.Language, StringComparison.OrdinalIgnoreCase);
        }
    }
}
