using FFmpegUI.Models;

namespace FFmpegUI.WinUI.Conversion
{
    /// <summary>
    /// Is told how a run is going. Everything but <see cref="ItemStarted"/> is called from the
    /// threads that read FFmpeg's output.
    /// </summary>
    public interface IConversionObserver
    {
        void ItemStarted(WorkItem item);

        void AnalysisProgressed(double percent);

        void ConversionProgressed(WorkItem item, double percent, TimeSpan elapsed);

        void LogReceived(string line);
    }
}
