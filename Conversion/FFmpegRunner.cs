using FFmpegUI.Models;
using System.Diagnostics;

namespace FFmpegUI.Conversion
{
    /// <summary>
    /// Runs FFmpeg for one file, holding it while the run is paused and stopping it when cancelled.
    /// </summary>
    public sealed class FFmpegRunner
    {
        private readonly ConversionPauser _pauser;

        public FFmpegRunner(ConversionPauser pauser)
        {
            _pauser = pauser;
        }

        public async Task<int> RunAsync(
            WorkItem item,
            string arguments,
            Action<string> onError,
            Action<string>? onOutput,
            CancellationToken cancellation)
        {
            cancellation.ThrowIfCancellationRequested();
            await _pauser.WaitWhilePausedAsync(cancellation);

            // Killing the process, rather than abandoning the wait, means FFmpeg has let go of
            // the partial output file by the time the caller deletes it.
            using var registration = cancellation.Register(item.Process.Kill);
            var exitCode = await RunPausableAsync(item, arguments, onError, onOutput);

            cancellation.ThrowIfCancellationRequested();
            return exitCode;
        }

        private async Task<int> RunPausableAsync(WorkItem item, string arguments, Action<string> onError, Action<string>? onOutput)
        {
            var run = Worker.RunFFmpeg(item, arguments, LineHandler(onError)!, LineHandler(onOutput));
            _pauser.Add(item.Process);
            try
            {
                return await run;
            }
            finally
            {
                _pauser.Remove(item.Process);
            }
        }

        private static DataReceivedEventHandler? LineHandler(Action<string>? onLine)
        {
            if (onLine is null)
                return null;

            return (_, e) =>
            {
                if (!string.IsNullOrWhiteSpace(e.Data))
                    onLine(e.Data);
            };
        }
    }
}
