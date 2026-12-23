using FFmpegUI.Models;

namespace FFmpegUI.BulkEdit
{
    /// <summary>
    /// Copies one setting of an audio stream to the streams of a selected file.
    /// </summary>
    public static class AudioSettingsCopier
    {
        /// <param name="streamsMatch">
        /// Whether the selected files have the same streams. If so, the setting goes to the stream at the
        /// same position. If not, it goes to every kept stream, and which ones are kept stays as it is.
        /// </param>
        public static void Copy(AudioStreamChange change, WorkItemAudioSettings audio, bool streamsMatch)
        {
            if (streamsMatch)
                CopyToSamePosition(change, audio);
            else if (change.PropertyName != nameof(AudioStream.IsKept))
                CopyToKept(change, audio);
        }

        private static void CopyToSamePosition(AudioStreamChange change, WorkItemAudioSettings audio)
        {
            if (audio.Streams.ElementAtOrDefault(change.Stream.Index) is { } target)
                CopySetting(change, target);
        }

        private static void CopyToKept(AudioStreamChange change, WorkItemAudioSettings audio)
        {
            foreach (var stream in audio.Streams.Where(stream => stream.IsKept))
                CopySetting(change, stream);
        }

        private static void CopySetting(AudioStreamChange change, AudioStream target)
        {
            var source = change.Stream;

            switch (change.PropertyName)
            {
                case nameof(AudioStream.IsKept):
                    target.IsKept = source.IsKept;
                    break;
                case nameof(AudioStream.Bitrate):
                    target.Bitrate = source.Bitrate;
                    break;
                case nameof(AudioStream.Codec):
                    target.Codec = source.Codec;
                    break;
                case nameof(AudioStream.IsStereo):
                    target.IsStereo = source.IsStereo;
                    break;
                case nameof(AudioStream.IsNormalized):
                    target.IsNormalized = source.IsNormalized;
                    break;
            }
        }
    }
}
