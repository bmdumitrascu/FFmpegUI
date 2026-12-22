using System.Windows;

namespace FFmpegUI
{
    public class MessageDialogService : IMessageDialogService
    {
        public async Task<MessageBoxResult> ShowAsync(
            string message,
            string title = "",
            MessageBoxButton buttons = MessageBoxButton.OK,
            MessageBoxImage icon = MessageBoxImage.None)
        {
            var dialog = new MessageDialog();

            var owner = Application.Current.Windows
                .OfType<Window>()
                .FirstOrDefault(w => w.IsActive);

            return await dialog.ShowDialogAsync(owner, message, title, buttons);
        }

        public MessageBoxResult Show(
            string message,
            string title = "",
            MessageBoxButton buttons = MessageBoxButton.OK,
            MessageBoxImage icon = MessageBoxImage.None)
        {
            var dialog = new MessageDialog();

            var owner = Application.Current.Windows
                .OfType<Window>()
                .FirstOrDefault(w => w.IsActive);

            return dialog.ShowDialog(owner, message, title, buttons);
        }
    }

}
