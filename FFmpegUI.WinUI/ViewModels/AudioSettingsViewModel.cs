using FFmpegUI.Models;
using FFmpegUI.Mvvm;
using FFmpegUI.WinUI.BulkEdit;
using System.ComponentModel;

namespace FFmpegUI.WinUI.ViewModels
{
    /// <summary>
    /// The focused file's audio streams, and how the highlighted one is encoded.
    /// </summary>
    public sealed class AudioSettingsViewModel : BindableBase
    {
        private readonly BulkSettingsEditor _bulkEditor;
        private WorkItem? _item;

        public IReadOnlyList<Bitrate> Bitrates { get; } =
            new[] { 0, 192, 256, 320, 384, 448, 512, 640 }.Select(value => new Bitrate(value)).ToList();

        public IReadOnlyList<GenericKeyValue> Codecs => AudioStream.Codecs;

        public IList<AudioStream>? Streams => _item?.AudioSettings.Streams;

        public bool HasOneStream => Streams?.Count == 1;

        public int SelectedIndex
        {
            get => Stream is null ? -1 : _item!.AudioSettings.SelectedIndex;
            set
            {
                if (_item is not null)
                    _item.AudioSettings.SelectedIndex = value;
            }
        }

        // The combo boxes report "nothing selected" while their items change; that isn't a choice.
        public Bitrate? SelectedBitrate
        {
            get => Bitrates.FirstOrDefault(bitrate => bitrate.Value == Stream?.Bitrate);
            set
            {
                if (Stream is not null && value is not null)
                    Stream.Bitrate = value.Value;
            }
        }

        public GenericKeyValue? SelectedCodec
        {
            get => Stream?.Codec;
            set
            {
                if (Stream is not null && value is not null)
                    Stream.Codec = value;
            }
        }

        public bool IsStereo
        {
            get => Stream?.IsStereo ?? false;
            set
            {
                if (Stream is not null)
                    Stream.IsStereo = value;
            }
        }

        public bool IsNormalized
        {
            get => Stream?.IsNormalized ?? false;
            set
            {
                if (Stream is not null)
                    Stream.IsNormalized = value;
            }
        }

        public bool CanChooseStreams => IsEditable && _bulkEditor.CanChooseAudioStreams;

        public bool CanChooseEncoding => IsEditable && Stream is { IsKept: true };

        public bool CanProcess => IsEditable && Stream is { IsEncoded: true };

        private AudioStream? Stream => _item?.AudioSettings.Selected;

        private bool IsEditable => _item is not null && _item.Status != WorkItemStatusEnum.Processing;

        public AudioSettingsViewModel(BulkSettingsEditor bulkEditor)
        {
            _bulkEditor = bulkEditor;
            _bulkEditor.PropertyChanged += (_, _) => RaisePropertyChanged(nameof(CanChooseStreams));
        }

        public void Show(WorkItem? item)
        {
            if (_item is not null)
            {
                _item.PropertyChanged -= OnChanged;
                _item.AudioSettings.PropertyChanged -= OnChanged;
                _item.AudioSettings.StreamChanged -= OnStreamChanged;
            }

            _item = item;

            if (_item is not null)
            {
                _item.PropertyChanged += OnChanged;
                _item.AudioSettings.PropertyChanged += OnChanged;
                _item.AudioSettings.StreamChanged += OnStreamChanged;
            }

            Refresh();
        }

        private void OnChanged(object? sender, PropertyChangedEventArgs e)
        {
            Refresh();
        }

        private void OnStreamChanged(object? sender, AudioStreamChange e)
        {
            Refresh();
        }

        // The list comes before its selection: changing the list clears what is selected in it.
        private void Refresh()
        {
            RaisePropertyChanged(nameof(HasOneStream));
            RaisePropertyChanged(nameof(Streams));
            RaisePropertyChanged(nameof(SelectedIndex));
            RaisePropertyChanged(nameof(SelectedBitrate));
            RaisePropertyChanged(nameof(SelectedCodec));
            RaisePropertyChanged(nameof(IsStereo));
            RaisePropertyChanged(nameof(IsNormalized));
            RaisePropertyChanged(nameof(CanChooseStreams));
            RaisePropertyChanged(nameof(CanChooseEncoding));
            RaisePropertyChanged(nameof(CanProcess));
        }
    }
}
