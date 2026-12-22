namespace FFmpegUI.WinUI.Conversion
{
    public sealed record ConversionSummary(int FileCount, TimeSpan Elapsed, double SavedMegabytes)
    {
        public override string ToString()
        {
            var files = FileCount == 1 ? "file" : "files";
            var saved = Math.Abs(SavedMegabytes) > 1024
                ? $"{Math.Round(SavedMegabytes / 1024, 2)} GB"
                : $"{Math.Round(SavedMegabytes, 2)} MB";

            return $"Done. Processed {FileCount} {files} in {Elapsed:hh\\:mm\\:ss}{Environment.NewLine}" +
                $"Cumulated file size reduction: {saved}";
        }
    }
}
