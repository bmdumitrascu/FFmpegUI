using FFmpegUI.Mvvm;
using System.Diagnostics;

namespace FFmpegUI.Conversion
{
    /// <summary>
    /// Pauses a run by freezing its FFmpeg processes, and keeps the clock that stops meanwhile.
    /// Used from the UI thread; only <see cref="ActiveTime"/> is read from others.
    /// </summary>
    public sealed class ConversionPauser : BindableBase
    {
        private readonly HashSet<AppProcess> _running = [];
        private readonly Stopwatch _clock = new();
        private TaskCompletionSource _resumed = new();
        private bool _isPaused;

        public bool IsPaused
        {
            get => _isPaused;
            private set => SetProperty(ref _isPaused, value);
        }

        /// <summary>How long the run has been going, without its pauses.</summary>
        public TimeSpan ActiveTime => _clock.Elapsed;

        public void Reset()
        {
            _clock.Restart();
            IsPaused = false;
        }

        public void Toggle()
        {
            if (IsPaused)
                Resume();
            else
                Pause();
        }

        public Task WaitWhilePausedAsync(CancellationToken cancellation)
        {
            return IsPaused ? _resumed.Task.WaitAsync(cancellation) : Task.CompletedTask;
        }

        public void Add(AppProcess process)
        {
            _running.Add(process);
        }

        public void Remove(AppProcess process)
        {
            _running.Remove(process);
        }

        private void Pause()
        {
            _resumed = new TaskCompletionSource();
            IsPaused = true;
            _clock.Stop();

            foreach (var process in _running)
                ProcessFreezer.Freeze(process.Process);
        }

        private void Resume()
        {
            foreach (var process in _running)
                ProcessFreezer.Unfreeze(process.Process);

            _clock.Start();
            IsPaused = false;
            _resumed.SetResult();
        }
    }
}
