using FFmpegUI.Models;

namespace FFmpegUI.WinUI.Conversion
{
    /// <param name="GainsDb">The gain of each audio stream to normalize.</param>
    public sealed record EncodeRequest(
        WorkItem Item,
        string OutputFile,
        IReadOnlyDictionary<AudioStream, double> GainsDb,
        bool LogEverything);
}
