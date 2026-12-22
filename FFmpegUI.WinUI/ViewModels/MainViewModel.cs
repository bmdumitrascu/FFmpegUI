using FFmpegUI.WinUI.BulkEdit;
using FFmpegUI.WinUI.Media;
using FFmpegUI.WinUI.Mvvm;
using FFmpegUI.WinUI.Services;
using FFmpegUI.WinUI.Views;
using Microsoft.UI.Xaml.Controls;
using System.ComponentModel;

namespace FFmpegUI.WinUI.ViewModels
{
    /// <summary>
    /// Connects the parts of the main window and holds the commands on the file list.
    /// </summary>
    public sealed class MainViewModel
    {
        private readonly IDialogService _dialogs;
        private readonly VideoFilePicker _filePicker;

        public WorkQueueViewModel Queue { get; } = new();

        public ConsoleViewModel Console { get; } = new();

        public ItemSettingsViewModel Settings { get; }

        public ConversionViewModel Conversion { get; }

        public RelayCommand BrowseCommand { get; }

        public RelayCommand FilterCommand { get; }

        public RelayCommand ClearCommand { get; }

        public MainViewModel(IDialogService dialogs, VideoFilePicker filePicker)
        {
            _dialogs = dialogs;
            _filePicker = filePicker;
            Settings = new ItemSettingsViewModel(new BulkSettingsEditor(Queue));
            Conversion = new ConversionViewModel(Queue, Console, dialogs);
            BrowseCommand = new RelayCommand(BrowseAsync, () => !Conversion.IsRunning);
            FilterCommand = new RelayCommand(FilterAsync, () => !Queue.IsEmpty);
            ClearCommand = new RelayCommand(Queue.Clear, () => !Queue.IsEmpty);

            Queue.PropertyChanged += OnQueueChanged;
            Settings.PropertyChanged += OnSettingsChanged;
            Conversion.PropertyChanged += OnConversionChanged;
        }

        public void AddDropped(IEnumerable<string> paths)
        {
            Queue.Add(VideoFileFinder.Find(paths));
            Queue.Selected = Queue.Items.LastOrDefault();
        }

        private async Task BrowseAsync()
        {
            var files = await _filePicker.PickAsync();
            if (files.Count == 0)
                return;

            Queue.Add(files);
            Queue.Selected = Queue.Items[0];
        }

        private async Task FilterAsync()
        {
            var dialog = new FilterDialog();
            if (await _dialogs.ShowAsync(dialog) == ContentDialogResult.Primary)
                await Queue.FilterAsync(dialog.CreateFilter());
        }

        private void OnQueueChanged(object? sender, PropertyChangedEventArgs e)
        {
            switch (e.PropertyName)
            {
                case nameof(WorkQueueViewModel.Selected):
                    Settings.Show(Queue.Selected);
                    Console.Show(Queue.Selected?.MediaInfo);
                    break;
                case nameof(WorkQueueViewModel.IsEmpty):
                    FilterCommand.RaiseCanExecuteChanged();
                    ClearCommand.RaiseCanExecuteChanged();
                    break;
            }
        }

        private void OnSettingsChanged(object? sender, PropertyChangedEventArgs e)
        {
            if (e.PropertyName == nameof(ItemSettingsViewModel.OutputName))
                Conversion.ConvertCommand.RaiseCanExecuteChanged();
        }

        private void OnConversionChanged(object? sender, PropertyChangedEventArgs e)
        {
            if (e.PropertyName != nameof(ConversionViewModel.IsRunning))
                return;

            Settings.Video.SetRunning(Conversion.IsRunning);
            BrowseCommand.RaiseCanExecuteChanged();
        }
    }
}
