using FFmpegUI.WinUI.Services;
using FFmpegUI.WinUI.ViewModels;
using Microsoft.UI.Xaml;
using Windows.ApplicationModel.DataTransfer;

namespace FFmpegUI.WinUI.Views
{
    public sealed partial class MainWindow : Window
    {
        public MainViewModel ViewModel { get; }

        public MainWindow()
        {
            ViewModel = new MainViewModel(new DialogService(this), new VideoFilePicker(AppWindow.Id));
            InitializeComponent();

            FileList.ViewModel = ViewModel;
            ItemSettings.ViewModel = ViewModel;
            Options.ViewModel = ViewModel;
            ConsolePanel.ViewModel = ViewModel;
            ProgressPanel.ViewModel = ViewModel;

            ExtendsContentIntoTitleBar = true;
            SetTitleBar(AppTitleBar);
            WindowPlacement.Apply(this);
            Closed += OnClosed;
        }

        private void OnClosed(object sender, WindowEventArgs e)
        {
            ViewModel.Conversion.Cancel();

            // The cancelled run would go on to report to a window that is gone, which crashes.
            Environment.Exit(0);
        }

        private void OnDragOver(object sender, DragEventArgs e)
        {
            e.AcceptedOperation = e.DataView.Contains(StandardDataFormats.StorageItems)
                ? DataPackageOperation.Copy
                : DataPackageOperation.None;
        }

        private async void OnDrop(object sender, DragEventArgs e)
        {
            if (!e.DataView.Contains(StandardDataFormats.StorageItems))
                return;

            var items = await e.DataView.GetStorageItemsAsync();
            ViewModel.AddDropped(items.Select(item => item.Path));
        }
    }
}
