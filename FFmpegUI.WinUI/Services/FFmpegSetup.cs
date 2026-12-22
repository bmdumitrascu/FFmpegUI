using FFmpegUI.WinUI.Views;

namespace FFmpegUI.WinUI.Services
{
    /// <summary>
    /// Makes sure FFmpeg is there before a run, offering to download it.
    /// </summary>
    public sealed class FFmpegSetup
    {
        private readonly IDialogService _dialogs;

        public FFmpegSetup(IDialogService dialogs)
        {
            _dialogs = dialogs;
        }

        public async Task<bool> EnsureAvailableAsync()
        {
            if (await FFmpegManager.IsAvailableAsync())
                return true;

            if (!await _dialogs.ConfirmAsync("FFmpeg required", "FFmpeg was not found. Download and install a local copy now?"))
                return false;

            try
            {
                await DownloadAsync();
                return await FFmpegManager.IsAvailableAsync();
            }
            catch (Exception ex)
            {
                await _dialogs.ShowMessageAsync("FFmpeg setup failed", $"FFmpeg could not be installed: {ex.Message}");
                return false;
            }
        }

        private async Task DownloadAsync()
        {
            var dialog = new FFmpegDownloadDialog();
            var shown = _dialogs.ShowAsync(dialog);
            try
            {
                await FFmpegManager.DownloadAndInstallAsync(new Progress<FFmpegInstallProgress>(dialog.UpdateProgress));
            }
            finally
            {
                await dialog.FinishAsync();
                await shown;
            }
        }
    }
}
