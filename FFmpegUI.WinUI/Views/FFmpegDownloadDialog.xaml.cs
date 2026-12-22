using Microsoft.UI.Xaml.Controls;

namespace FFmpegUI.WinUI.Views
{
    /// <summary>
    /// Shows the FFmpeg download. It stays open until <see cref="FinishAsync"/> is called.
    /// </summary>
    public sealed partial class FFmpegDownloadDialog : ContentDialog
    {
        private readonly TaskCompletionSource _opened = new();
        private bool _isFinished;

        public FFmpegDownloadDialog()
        {
            InitializeComponent();
            Opened += (_, _) => _opened.TrySetResult();
            Closing += (_, e) => e.Cancel = !_isFinished;
        }

        public void UpdateProgress(FFmpegInstallProgress progress)
        {
            StatusText.Text = progress.Status;
            DownloadProgress.IsIndeterminate = progress.Percent is null;
            DownloadProgress.Value = progress.Percent ?? 0;
        }

        public async Task FinishAsync()
        {
            // A dialog that is still opening can't be hidden.
            await _opened.Task;
            _isFinished = true;
            Hide();
        }
    }
}
