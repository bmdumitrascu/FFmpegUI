using Microsoft.UI.Xaml.Controls;

namespace FFmpegUI.WinUI.Services
{
    public interface IDialogService
    {
        Task ShowMessageAsync(string title, string message);

        Task<bool> ConfirmAsync(string title, string message);

        Task<ContentDialogResult> ShowAsync(ContentDialog dialog);
    }
}
