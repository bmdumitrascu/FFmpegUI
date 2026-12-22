using FFmpegUI.Models;
using MediaInfoLib;

namespace FFmpegUI.WinUI.Media
{
    /// <summary>
    /// The facts about a file that the filter looks at.
    /// </summary>
    public sealed record MediaTraits(int AudioCount, bool HasMultichannelAudio, double VideoBitrate)
    {
        private const int StereoChannels = 2;

        public static MediaTraits Of(WorkItem item)
        {
            return item.Status == WorkItemStatusEnum.Initializing
                ? FromFile(item.Input!)
                : FromLoadedItem(item);
        }

        private static MediaTraits FromLoadedItem(WorkItem item)
        {
            var streams = item.AudioSettings.Streams;

            return new MediaTraits(
                streams.Count,
                streams.Any(stream => stream.Channels > StereoChannels),
                item.VideoSettings.SourceBitrate);
        }

        // Reads without touching the item, so it can run away from the UI thread.
        private static MediaTraits FromFile(string path)
        {
            var media = new MediaInfo();
            media.Open(path);
            try
            {
                var audioCount = media.Count_Get(StreamKind.Audio);
                _ = double.TryParse(media.Get(StreamKind.Video, 0, "BitRate"), out var videoBitrate);

                return new MediaTraits(
                    audioCount,
                    Enumerable.Range(0, audioCount).Any(i => IsMultichannel(media, i)),
                    videoBitrate);
            }
            finally
            {
                media.Close();
            }
        }

        private static bool IsMultichannel(MediaInfo media, int index)
        {
            return int.TryParse(media.Get(StreamKind.Audio, index, "Channels"), out var channels)
                && channels > StereoChannels;
        }
    }
}
