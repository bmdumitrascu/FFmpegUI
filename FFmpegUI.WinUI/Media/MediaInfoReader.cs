using FFmpegUI.Models;
using MediaInfoLib;

namespace FFmpegUI.WinUI.Media
{
    /// <summary>
    /// Fills a work item with what MediaInfo reports about its input file.
    /// </summary>
    public static class MediaInfoReader
    {
        private const double BytesPerMegabyte = 1024 * 1024;

        public static void EnsureLoaded(WorkItem item)
        {
            if (item.Status != WorkItemStatusEnum.Initializing || item.Input is null)
                return;

            var media = new MediaInfo();
            media.Open(item.Input);
            try
            {
                media.Option("Complete", "0");
                ReadAudio(media, item.AudioSettings);
                ReadVideo(media, item.VideoSettings);
                ReadGeneral(media, item);
            }
            finally
            {
                media.Close();
            }

            item.Status = WorkItemStatusEnum.Loaded;
        }

        private static void ReadAudio(MediaInfo media, WorkItemAudioSettings audio)
        {
            var count = media.Count_Get(StreamKind.Audio);
            audio.SetStreams(Enumerable.Range(0, count).Select(i => ReadAudioStream(media, i)));
        }

        private static AudioStream ReadAudioStream(MediaInfo media, int index)
        {
            _ = int.TryParse(media.Get(StreamKind.Audio, index, "BitRate"), out var bitrate);
            _ = short.TryParse(media.Get(StreamKind.Audio, index, "Channels"), out var channels);
            _ = double.TryParse(media.Get(StreamKind.Audio, index, "StreamSize"), out var size);
            var language = media.Get(StreamKind.Audio, index, "Language");

            var bitrateInfo = bitrate == 0 ? "N/A" : $"{bitrate / 1000} kb/s";
            var channelInfo = channels == 2 ? "stereo" : $"{channels} channels";

            return new AudioStream(
                index,
                Math.Round(size / BytesPerMegabyte, 2),
                bitrate,
                $"{language} | {bitrateInfo}, {channelInfo}",
                channels,
                language);
        }

        private static void ReadVideo(MediaInfo media, WorkItemVideoSettings video)
        {
            _ = double.TryParse(media.Get(StreamKind.Video, 0, "StreamSize"), out var size);
            _ = int.TryParse(media.Get(StreamKind.Video, 0, "BitRate"), out var bitrate);

            video.Size = Math.Round(size / BytesPerMegabyte, 2);
            video.SourceBitrate = bitrate;
        }

        private static void ReadGeneral(MediaInfo media, WorkItem item)
        {
            _ = int.TryParse(media.Get(StreamKind.General, 0, "Duration"), out var milliseconds);

            item.Duration = milliseconds / 1000;
            item.EstimatedOutputFileSize = item.FileSize;
            item.MediaInfo = media.Inform();
        }
    }
}
