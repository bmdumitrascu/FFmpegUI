using FFmpegUI.Models;

namespace FFmpegUI.BulkEdit
{
    /// <summary>
    /// Copies one setting of an audio stream to the stream at the same position in another file.
    /// </summary>
    public static class AudioSettingsCopier
    {
        public static void Copy(AudioStreamChange change, WorkItemAudioSettings audio)
        {
            var source = change.Stream;
            if (audio.Streams.ElementAtOrDefault(source.Index) is not { } target)
                return;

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
