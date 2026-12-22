using System.Windows;

namespace FFmpegUI
{
    public interface IMessageDialogService
    {
        Task<MessageBoxResult> ShowAsync(
            string message,
            string title = "",
            MessageBoxButton buttons = MessageBoxButton.OK,
            MessageBoxImage icon = MessageBoxImage.None);

        MessageBoxResult Show(
            string message,
            string title = "",
            MessageBoxButton buttons = MessageBoxButton.OK,
            MessageBoxImage icon = MessageBoxImage.None);
    }
}
