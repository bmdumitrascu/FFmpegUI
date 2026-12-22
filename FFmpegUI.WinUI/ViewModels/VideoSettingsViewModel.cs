using FFmpegUI.Models;
using FFmpegUI.Mvvm;
using System.Collections.ObjectModel;
using System.ComponentModel;

namespace FFmpegUI.WinUI.ViewModels
{
    /// <summary>
    /// The focused file's video codec, bitrate and container.
    /// </summary>
    public sealed class VideoSettingsViewModel : BindableBase
    {
        private WorkItem? _item;
        private bool _isRunning;

        public IReadOnlyList<string> Codecs { get; } = ["Copy", "HEVC (x265)", "Nvidia NVENC"];

        public ObservableCollection<string> Bitrates { get; } =
            ["15000", "12000", "10000", "8000", "6000", "5000", "4000", "3000", "2500", "2000", "1500"];

        public IReadOnlyList<string> Containers { get; } = [".mp4", ".mkv"];

        // The combo boxes report "nothing selected" while their items change; that isn't a choice.
        public int CodecIndex
        {
            get => _item?.VideoSettings.Codec ?? -1;
            set
            {
                if (_item is not null && value >= 0)
                    _item.VideoSettings.Codec = (short)value;
            }
        }

        public string? Bitrate
        {
            get => _item?.VideoSettings.Bitrate.ToString();
            set
            {
                if (_item is null || value is null)
                    return;

                if (int.TryParse(value, out var bitrate) && bitrate > 0)
                    _item.VideoSettings.Bitrate = bitrate;
                else
                    RaisePropertyChanged();
            }
        }

        public string? Container
        {
            get => _item?.OutputExtension;
            set
            {
                if (_item is not null && value is not null)
                    _item.OutputExtension = value;
            }
        }

        public bool CanChooseCodec => _item is not null && _item.Status != WorkItemStatusEnum.Processing;

        public bool CanEncode => _item is not null && !_item.KeepVideo && !_isRunning;

        public void Show(WorkItem? item)
        {
            if (_item is not null)
            {
                _item.PropertyChanged -= OnChanged;
                _item.VideoSettings.PropertyChanged -= OnChanged;
            }

            _item = item;

            if (_item is not null)
            {
                _item.PropertyChanged += OnChanged;
                _item.VideoSettings.PropertyChanged += OnChanged;
            }

            Refresh();
        }

        public void SetRunning(bool isRunning)
        {
            _isRunning = isRunning;
            RaisePropertyChanged(nameof(CanEncode));
        }

        private void OnChanged(object? sender, PropertyChangedEventArgs e)
        {
            Refresh();
        }

        private void Refresh()
        {
            ListBitrate();
            RaisePropertyChanged(nameof(CodecIndex));
            RaisePropertyChanged(nameof(Bitrate));
            RaisePropertyChanged(nameof(Container));
            RaisePropertyChanged(nameof(CanChooseCodec));
            RaisePropertyChanged(nameof(CanEncode));
        }

        // A disabled combo box shows nothing for a typed value that isn't in its list.
        private void ListBitrate()
        {
            if (_item is null || Bitrates.Contains(Bitrate!))
                return;

            var smallerCount = Bitrates.Count(bitrate => int.Parse(bitrate) < _item.VideoSettings.Bitrate);
            Bitrates.Insert(Bitrates.Count - smallerCount, Bitrate!);
        }
    }
}
