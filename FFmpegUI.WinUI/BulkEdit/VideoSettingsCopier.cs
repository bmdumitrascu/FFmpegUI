using FFmpegUI.Models;

namespace FFmpegUI.WinUI.BulkEdit
{
    /// <summary>
    /// Copies one video setting from one file's video settings to another's.
    /// </summary>
    public static class VideoSettingsCopier
    {
        public static void Copy(WorkItemVideoSettings source, WorkItemVideoSettings target, string? propertyName)
        {
            switch (propertyName)
            {
                case nameof(WorkItemVideoSettings.Codec):
                    target.Codec = source.Codec;
                    break;
                case nameof(WorkItemVideoSettings.Bitrate):
                    target.Bitrate = source.Bitrate;
                    break;
            }
        }
    }
}
