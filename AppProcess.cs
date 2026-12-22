using System.Diagnostics;

namespace FFmpegUI
{
    public sealed class AppProcess
    {
        //private static readonly Lazy<AppProcess> _instance = new Lazy<AppProcess>(() => new AppProcess());

        //public static AppProcess Instance => _instance.Value;

        private Process? _process;
        private bool _initialized;
        private CancellationTokenSource? _cts;

        public AppProcess() { }

        public AppProcess Initialize(
            string fileName,
            string arguments,
            DataReceivedEventHandler? outputHandler,
            DataReceivedEventHandler? errorHandler)
        {
            if (_initialized)
                return this;

            lock (this)
            {
                if (_initialized)
                    return this;

                _cts = new CancellationTokenSource();

                _process = new Process
                {
                    StartInfo = new ProcessStartInfo
                    {
                        FileName = fileName,
                        Arguments = arguments,
                        UseShellExecute = false,
                        RedirectStandardOutput = true,
                        RedirectStandardError = true,
                        CreateNoWindow = true
                    },
                    EnableRaisingEvents = true
                };

                if (outputHandler != null)
                    _process.OutputDataReceived += outputHandler;

                if (errorHandler != null)
                    _process.ErrorDataReceived += errorHandler;

                _initialized = true;
            }

            return this;
        }

        public async Task<int> StartAsync()
        {
            try
            {
                if (!_initialized)
                    throw new InvalidOperationException("AppProcess not initialized.");

                if (!_process!.Start())
                    return -1;

                _process.BeginOutputReadLine();
                _process.BeginErrorReadLine();

                await _process.WaitForExitAsync(_cts.Token);
                // Ensure redirected stdout/stderr async handlers have drained before the
                // Process is disposed, so the failure dialog gets FFmpeg's final messages.
                _process.WaitForExit();

                // FFmpeg uses a non-zero process exit code to report conversion failures.
                // Return it to the caller instead of treating every completed process as success.
                return _process.ExitCode;
            }
            catch (OperationCanceledException)
            {
                throw;
            }
            catch (Exception ex)
            {
                throw new InvalidOperationException("Failed to start the process.", ex);
            }
            finally
            {
                DisposeInternal();
            }
        }

        public AppProcess Cancel()
        {
            _cts?.Cancel();
            return this;
        }

        public void Kill()
        {
            if (_initialized && !_process!.HasExited)
                _process.Kill(true);
        }

        public Process Process
        {
            get
            {
                if (!_initialized)
                    throw new InvalidOperationException("AppProcess not initialized.");
                return _process!;
            }
        }
        private void DisposeInternal()
        {
            try
            {
                _process?.Dispose();
            }
            catch { /* swallow */ }

            try
            {
                _cts?.Dispose();
            }
            catch { /* swallow */ }

            _process = null;
            _cts = null;
            _initialized = false;
        }

    }
}
