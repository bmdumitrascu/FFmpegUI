namespace FFmpegUI.WinUI.Conversion
{
    /// <summary>
    /// Reads the key=value lines written by FFmpeg's -progress option.
    /// </summary>
    public sealed class FFmpegProgressParser
    {
        private const double MicrosecondsPerSecond = 1_000_000;

        private static readonly HashSet<string> OtherFields =
        [
            "bitrate", "speed", "fps", "frame", "dup_frames", "drop_frames", "out_time", "total_size"
        ];

        private readonly double _durationSeconds;
        private long _positionMicroseconds;
        private bool _isEnd;

        public double Percent
        {
            get
            {
                if (_isEnd)
                    return 100;

                return _durationSeconds > 0
                    ? Math.Clamp(_positionMicroseconds / MicrosecondsPerSecond / _durationSeconds * 100, 0, 100)
                    : 0;
            }
        }

        public FFmpegProgressParser(double durationSeconds)
        {
            _durationSeconds = durationSeconds;
        }

        public FFmpegLineKind Read(string line)
        {
            var separator = line.IndexOf('=');
            if (separator <= 0)
                return FFmpegLineKind.Log;

            var key = line[..separator];
            var value = line[(separator + 1)..].Trim();

            switch (key)
            {
                // FFmpeg writes microseconds under both names.
                case "out_time_us":
                case "out_time_ms":
                    if (long.TryParse(value, out var position))
                        _positionMicroseconds = position;
                    return FFmpegLineKind.ProgressField;

                case "progress":
                    _isEnd = value == "end";
                    return FFmpegLineKind.ProgressReport;

                default:
                    return IsOtherField(key) ? FFmpegLineKind.ProgressField : FFmpegLineKind.Log;
            }
        }

        private static bool IsOtherField(string key)
        {
            return OtherFields.Contains(key) || key.StartsWith("stream_", StringComparison.Ordinal);
        }
    }
}
