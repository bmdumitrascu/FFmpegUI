using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;

namespace FFmpegUI
{
    /// <summary>
    /// Interaction logic for Window1.xaml
    /// </summary>
    public partial class MessageDialog : Window
    {
        public MessageDialog()
        {
            InitializeComponent();
        }

        private void Window_MouseLeftButtonDown(object sender, MouseButtonEventArgs e)
        {
            DragMove();
        }

        private TaskCompletionSource<MessageBoxResult>? _tcs;

        // Synchronous result storage for the new blocking variant
        private MessageBoxResult _syncResult = MessageBoxResult.None;

        public Task<MessageBoxResult> ShowDialogAsync(
            Window owner,
            string message,
            string title,
            MessageBoxButton buttons)
        {
            Owner = owner;
            TitleText.Text = title;
            MessageText.Text = message;

            _tcs = new TaskCompletionSource<MessageBoxResult>();

            ConfigureButtons(buttons);

            Show();

            return _tcs.Task;
        }

        public MessageBoxResult ShowDialog(
            Window owner,
            string message,
            string title,
            MessageBoxButton buttons)
        {
            Owner = owner;
            TitleText.Text = title;
            MessageText.Text = message;

            // Reset sync result to default (None) in case dialog instance is reused.
            _syncResult = MessageBoxResult.None;

            ConfigureButtonsSync(buttons);

            // ShowDialog blocks until Close() is called.
            ShowDialog();

            return _syncResult;
        }

        private void ConfigureButtons(MessageBoxButton buttons)
        {
            void Set(Button btn, string text, MessageBoxResult result)
            {
                btn.Content = text;
                btn.Visibility = Visibility.Visible;
                btn.Click += (_, __) => CloseWith(result);
            }

            switch (buttons)
            {
                case MessageBoxButton.OK:
                    Set(Button1, "OK", MessageBoxResult.OK);
                    break;

                case MessageBoxButton.OKCancel:
                    Set(Button1, "OK", MessageBoxResult.OK);
                    Set(Button2, "Cancel", MessageBoxResult.Cancel);
                    break;

                case MessageBoxButton.YesNo:
                    Set(Button1, "Yes", MessageBoxResult.Yes);
                    Set(Button2, "No", MessageBoxResult.No);
                    break;

                case MessageBoxButton.YesNoCancel:
                    Set(Button1, "Yes", MessageBoxResult.Yes);
                    Set(Button2, "No", MessageBoxResult.No);
                    Set(Button3, "Cancel", MessageBoxResult.Cancel);
                    break;
            }
        }

        // New helper to configure buttons for the synchronous path.
        private void ConfigureButtonsSync(MessageBoxButton buttons)
        {
            void Set(Button btn, string text, MessageBoxResult result)
            {
                btn.Content = text;
                btn.Visibility = Visibility.Visible;
                btn.Click += (_, __) => CloseWithSync(result);
            }

            switch (buttons)
            {
                case MessageBoxButton.OK:
                    Set(Button1, "OK", MessageBoxResult.OK);
                    break;

                case MessageBoxButton.OKCancel:
                    Set(Button1, "OK", MessageBoxResult.OK);
                    Set(Button2, "Cancel", MessageBoxResult.Cancel);
                    break;

                case MessageBoxButton.YesNo:
                    Set(Button1, "Yes", MessageBoxResult.Yes);
                    Set(Button2, "No", MessageBoxResult.No);
                    break;

                case MessageBoxButton.YesNoCancel:
                    Set(Button1, "Yes", MessageBoxResult.Yes);
                    Set(Button2, "No", MessageBoxResult.No);
                    Set(Button3, "Cancel", MessageBoxResult.Cancel);
                    break;
            }
        }

        private void CloseWith(MessageBoxResult result)
        {
            _tcs?.TrySetResult(result);
            Close();
        }

        // Close helper for the synchronous variant.
        private void CloseWithSync(MessageBoxResult result)
        {
            _syncResult = result;
            Close();
        }

    }
}
