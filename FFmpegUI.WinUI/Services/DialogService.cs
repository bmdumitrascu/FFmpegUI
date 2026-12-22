using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;

namespace FFmpegUI.WinUI.Services
{
    /// <summary>
    /// Shows dialogs over a window. WinUI allows one at a time, so the others wait their turn:
    /// parallel conversions can each have a question.
    /// </summary>
    public sealed class DialogService : IDialogService
    {
        private readonly Window _window;
        private readonly SemaphoreSlim _turn = new(1);

        public DialogService(Window window)
        {
            _window = window;
        }

        public Task ShowMessageAsync(string title, string message)
        {
            return ShowAsync(CreateDialog(title, message, closeText: "OK"));
        }

        public async Task<bool> ConfirmAsync(string title, string message)
        {
            var dialog = CreateDialog(title, message, closeText: "No");
            dialog.PrimaryButtonText = "Yes";
            dialog.DefaultButton = ContentDialogButton.Primary;

            return await ShowAsync(dialog) == ContentDialogResult.Primary;
        }

        public async Task<ContentDialogResult> ShowAsync(ContentDialog dialog)
        {
            await _turn.WaitAsync();
            try
            {
                dialog.XamlRoot = _window.Content.XamlRoot;
                dialog.Style = (Style)Application.Current.Resources["DefaultContentDialogStyle"];
                return await dialog.ShowAsync();
            }
            finally
            {
                _turn.Release();
            }
        }

        private static ContentDialog CreateDialog(string title, string message, string closeText)
        {
            var text = new TextBlock
            {
                Text = message,
                TextWrapping = TextWrapping.Wrap,
                IsTextSelectionEnabled = true
            };

            return new ContentDialog
            {
                Title = title,
                Content = new ScrollViewer { Content = text },
                CloseButtonText = closeText
            };
        }
    }
}
