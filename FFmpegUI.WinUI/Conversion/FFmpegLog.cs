namespace FFmpegUI.WinUI.Conversion
{
    /// <summary>
    /// Keeps the last lines FFmpeg wrote, to explain a failure.
    /// </summary>
    public sealed class FFmpegLog
    {
        private const int MaxLines = 80;
        private const int MaxReportedLines = 10;

        private static readonly string[] ErrorTerms =
        [
            "error",
            "failed",
            "could not",
            "does not support",
            "minimum required",
            "nothing was written",
            "invalid argument",
            "not implemented"
        ];

        private readonly Queue<string> _lines = new();

        public void Add(string line)
        {
            lock (_lines)
            {
                _lines.Enqueue(line);
                if (_lines.Count > MaxLines)
                    _lines.Dequeue();
            }
        }

        public string DescribeFailure()
        {
            var lines = Snapshot();
            var errors = lines.Where(IsError).Distinct().ToList();

            return string.Join(Environment.NewLine, (errors.Count > 0 ? errors : lines).TakeLast(MaxReportedLines));
        }

        public override string ToString()
        {
            return string.Join(Environment.NewLine, Snapshot());
        }

        private List<string> Snapshot()
        {
            lock (_lines)
                return [.. _lines];
        }

        private static bool IsError(string line)
        {
            return ErrorTerms.Any(term => line.Contains(term, StringComparison.OrdinalIgnoreCase));
        }
    }
}
