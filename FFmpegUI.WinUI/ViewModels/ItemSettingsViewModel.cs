using FFmpegUI.Models;
using FFmpegUI.Mvvm;
using FFmpegUI.WinUI.BulkEdit;
using System.ComponentModel;

namespace FFmpegUI.WinUI.ViewModels
{
    /// <summary>
    /// The settings of the focused file: names, subtitles and sizes here, video and audio in their own parts.
    /// </summary>
    public sealed class ItemSettingsViewModel : BindableBase
    {
        private WorkItem? _item;

        public VideoSettingsViewModel Video { get; } = new();

        public AudioSettingsViewModel Audio { get; }

        public string InputName => _item?.InputDisplay ?? "";

        public string OutputName
        {
            get => _item?.OutputDisplay ?? "";
            set
            {
                if (_item is not null)
                    _item.OutputDisplay = value;
            }
        }

        public bool PreserveSubtitles
        {
            get => _item?.PreserveSubtitles ?? false;
            set
            {
                if (_item is not null)
                    _item.PreserveSubtitles = value;
            }
        }

        public string EstimateText => _item is null ? "" : $"Estimated file size ~ {_item.EstimatedOutputFileSize} MB";

        public string SizesText => _item is null ? "" : $"~  {_item.EstimatedOutputFileSize} MB / {_item.FileSize} MB";

        public bool IsEditable => _item is not null && _item.Status != WorkItemStatusEnum.Processing;

        public ItemSettingsViewModel(BulkSettingsEditor bulkEditor)
        {
            Audio = new AudioSettingsViewModel(bulkEditor);
        }

        public void Show(WorkItem? item)
        {
            if (_item is not null)
                _item.PropertyChanged -= OnChanged;

            _item = item;

            if (_item is not null)
                _item.PropertyChanged += OnChanged;

            Refresh();
            Video.Show(item);
            Audio.Show(item);
        }

        private void OnChanged(object? sender, PropertyChangedEventArgs e)
        {
            Refresh();
        }

        private void Refresh()
        {
            RaisePropertyChanged(nameof(InputName));
            RaisePropertyChanged(nameof(OutputName));
            RaisePropertyChanged(nameof(PreserveSubtitles));
            RaisePropertyChanged(nameof(EstimateText));
            RaisePropertyChanged(nameof(SizesText));
            RaisePropertyChanged(nameof(IsEditable));
        }
    }
}
