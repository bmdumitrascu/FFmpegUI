namespace FFmpegUI.WinUI.Conversion
{
    public enum FFmpegLineKind
    {
        /// <summary>Ordinary FFmpeg output.</summary>
        Log,

        /// <summary>One value of a progress report that isn't complete yet.</summary>
        ProgressField,

        /// <summary>The last line of a progress report.</summary>
        ProgressReport
    }
}
