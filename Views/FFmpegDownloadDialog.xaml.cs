using System.Windows;

namespace FFmpegUI
{
    public partial class FFmpegDownloadDialog : Window
    {
        public FFmpegDownloadDialog()
        {
            InitializeComponent();
        }

        public void UpdateProgress(FFmpegInstallProgress progress)
        {
            StatusText.Text = progress.Status;

            if (progress.Percent.HasValue)
            {
                DownloadProgress.IsIndeterminate = false;
                DownloadProgress.Value = Math.Clamp(progress.Percent.Value, 0, 100);
            }
            else
            {
                DownloadProgress.IsIndeterminate = true;
            }
        }
    }
}
