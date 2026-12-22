using FFmpegUI.Models;
using FFmpegUI.ViewModels;
using System.Diagnostics;
using System.IO;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Controls.Primitives;
using System.Windows.Input;

namespace FFmpegUI
{
    /// <summary>
    /// Interaction logic for MainWindow.xaml
    /// </summary>
    public partial class MainWindow : Window
    {
        private double _currentFullHeight = 800;
        private static string[] _videoExtensions = new string[]
        {
            ".mp4", ".mkv", ".avi", ".mov", ".wmv", ".flv", ".webm", ".mpeg", ".mpg", ".3gp"
        };
        private MainWindowVM? _ctx => DataContext as MainWindowVM;

        public MainWindow()
        {
            InitializeComponent();
        }

        protected override void OnClosed(EventArgs e)
        {
            // However the window is closed, no FFmpeg may stay behind, least of all a paused one.
            _ctx!.CancelConversion();
            base.OnClosed(e);
        }

        private static IEnumerable<string> ExpandDroppedPaths(IEnumerable<string> paths)
        {
            foreach (var path in paths)
            {
                if (File.Exists(path))
                {
                    if (!_videoExtensions.Contains(Path.GetExtension(path)))
                        continue;
                    yield return path;
                }
                else if (Directory.Exists(path))
                {
                    foreach (var file in Directory.EnumerateFiles(path, "*.*", SearchOption.AllDirectories))
                    {
                        if (!_videoExtensions.Contains(Path.GetExtension(file)))
                            continue;
                        yield return file;
                    }
                }
            }
        }

        private void Input_Drop(object sender, DragEventArgs e)
        {
            if (!e.Data.GetDataPresent(DataFormats.FileDrop))
                return;

            var dropped = (string[])e.Data.GetData(DataFormats.FileDrop);

            // Expand folders → files
            var allFiles = ExpandDroppedPaths(dropped).ToList();

            foreach (var file in allFiles)
                _ctx!.AddWorkItem(file);

            if (_ctx!.WorkItems.Count > 0)
                _ctx.SelectedWorkItem = _ctx.WorkItems[^1];
        }

        private void ConsoleBox_TextChanged(object sender, TextChangedEventArgs e)
        {
            var tb = (TextBox)sender;
            if (_ctx!.IsRunning)
                tb.ScrollToEnd();
        }

        private void ListBox_SelectionChanged(object sender, SelectionChangedEventArgs e)
        {
            if (sender is ListBox listBox && listBox.SelectedItem != null)
            {
                listBox.ScrollIntoView(listBox.SelectedItem);
            }
        }

        private void MinButton_PreviewMouseDown(object sender, MouseButtonEventArgs e)
        {
            if (e.LeftButton == MouseButtonState.Pressed)
                WindowState = WindowState.Minimized;
        }

        private void MaxButton_PreviewMouseDown(object sender, MouseButtonEventArgs e)
        {
            if (e.LeftButton != MouseButtonState.Pressed)
                return;
            ToggleMaximized();
            var btn = (sender as ToggleButton);
            if (btn!.IsChecked is null)
                btn.IsEnabled = false;
            btn.IsChecked = !btn.IsChecked;
        }

        private void CloseButton_PreviewMouseDown(object sender, MouseButtonEventArgs e)
        {
            if (e.LeftButton == MouseButtonState.Pressed)
                Application.Current.Shutdown();
        }

        private void Window_MouseLeftButtonDown(object sender, MouseButtonEventArgs e)
        {
            DragMove();
        }

        private void ContentControl_PreviewMouseDoubleClick(object sender, MouseButtonEventArgs e)
        {
            ToggleMaximized();
        }

        private void ToggleMaximized()
        {
            if (WindowState == WindowState.Maximized)
            {
                WindowState = WindowState.Normal;
                return;
            }
            WindowStyle = WindowStyle.SingleBorderWindow;
            WindowState = WindowState.Maximized;
            WindowStyle = WindowStyle.None;
        }

        private void TextBox_PreviewDragOver(object sender, DragEventArgs e)
        {
            // Allow file drops (show the copy cursor). If not a file drop, show no-drop.
            if (e.Data.GetDataPresent(DataFormats.FileDrop))
                e.Effects = DragDropEffects.Copy;
            else
                e.Effects = DragDropEffects.None;

            e.Handled = true;
        }

        private void AppIcon_PreviewMouseDoubleClick(object sender, MouseButtonEventArgs e)
        {
            Application.Current.Shutdown();
        }

        private void ListBox_PreviewKeyUp(object sender, KeyEventArgs e)
        {
            var list = sender as ListBox;

            if (e.Key == Key.Delete)
            {
                var items = list!.SelectedItems.Cast<WorkItem>().ToList();
                foreach (var item in items)
                {
                    _ctx!.RemoveWorkItem(item);
                }
            }
            else
            {
                bool isLetter = (e.Key >= Key.A && e.Key <= Key.Z);

                bool isDigit =
                    (e.Key >= Key.D0 && e.Key <= Key.D9);

                bool isNumpadDigit =
                    (e.Key >= Key.NumPad0 && e.Key <= Key.NumPad9);

                if (isLetter || isDigit || isNumpadDigit)
                {
                    var it = _ctx!.WorkItems.FirstOrDefault(item => item.InputDisplay.StartsWith(e.Key.ToString()));
                    if (it is not null)
                        _ctx.SelectedWorkItem = it;
                }
            }
        }

        private void ShowConsoleCheckbox_Checked(object sender, RoutedEventArgs e)
        {
            var chk = (CheckBox)sender;

            if (chk.IsChecked == false)
            {
                _currentFullHeight = this.Height;
                this.Height = 376;
            }
            else
                this.Height = _currentFullHeight;
        }

        private void ListBox_PreviewMouseDoubleClick(object sender, MouseButtonEventArgs e)
        {
            if (string.IsNullOrWhiteSpace(_ctx!.SelectedWorkItem?.Input))
                return;

            if (e.ChangedButton == MouseButton.Right)
                return;

            if (Keyboard.Modifiers.HasFlag(ModifierKeys.Shift))
            {
                Process.Start(new ProcessStartInfo
                {
                    FileName = "explorer.exe",
                    Arguments = $"/select,\"{_ctx!.SelectedWorkItem?.Input}\"",
                    UseShellExecute = true
                });
                return;
            }

            Process.Start(new ProcessStartInfo
            {
                FileName = _ctx!.SelectedWorkItem.Input,
                UseShellExecute = true
            });
        }
    }
}