namespace FFmpegUI.WinUI.Media
{
    /// <summary>
    /// Turns dropped files and folders into the video files they hold.
    /// </summary>
    public static class VideoFileFinder
    {
        private static readonly HashSet<string> VideoExtensions = new(StringComparer.OrdinalIgnoreCase)
        {
            ".mp4", ".mkv", ".avi", ".mov", ".wmv", ".flv", ".webm", ".mpeg", ".mpg", ".3gp"
        };

        public static IEnumerable<string> Find(IEnumerable<string> paths)
        {
            return paths.SelectMany(FilesAt).Where(file => VideoExtensions.Contains(Path.GetExtension(file)));
        }

        private static IEnumerable<string> FilesAt(string path)
        {
            return Directory.Exists(path)
                ? Directory.EnumerateFiles(path, "*.*", SearchOption.AllDirectories)
                : [path];
        }
    }
}
