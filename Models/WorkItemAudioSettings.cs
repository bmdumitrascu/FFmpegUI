using FFmpegUI.Mvvm;
using System.Collections.ObjectModel;
using System.ComponentModel;

namespace FFmpegUI.Models
{
    /// <summary>
    /// The audio streams of a file, and which of them is being edited.
    /// </summary>
    public class WorkItemAudioSettings : BindableBase
    {
        private int _selectedIndex;

        /// <summary>Raised when a setting of any stream changes.</summary>
        public event EventHandler<AudioStreamChange>? StreamChanged;

        public ObservableCollection<AudioStream> Streams { get; } = [];

        public int SelectedIndex
        {
            get => _selectedIndex;
            set
            {
                // Lists report "nothing selected" while their items change; that isn't a choice.
                if (value >= 0 && value < Streams.Count && SetProperty(ref _selectedIndex, value))
                    RaisePropertyChanged(nameof(Selected));
            }
        }

        public AudioStream? Selected => Streams.ElementAtOrDefault(SelectedIndex);

        /// <summary>Whether the output gets all the audio exactly as it is.</summary>
        public bool IsUntouched => Streams.All(stream => stream.IsCopied);

        public void SetStreams(IEnumerable<AudioStream> streams)
        {
            foreach (var stream in Streams)
                stream.PropertyChanged -= OnStreamChanged;

            Streams.Clear();

            foreach (var stream in streams)
            {
                stream.PropertyChanged += OnStreamChanged;
                Streams.Add(stream);
            }

            _selectedIndex = 0;
            RaisePropertyChanged(nameof(SelectedIndex));
            RaisePropertyChanged(nameof(Selected));
        }

        /// <summary>Makes sure the stream being edited is one that is kept, if there is any.</summary>
        public void SelectKept()
        {
            if (Selected is { IsKept: false })
                SelectedIndex = Streams.FirstOrDefault(stream => stream.IsKept)?.Index ?? SelectedIndex;
        }

        private void OnStreamChanged(object? sender, PropertyChangedEventArgs e)
        {
            var stream = (AudioStream)sender!;

            // Whoever keeps a stream goes on to choose its settings.
            if (e.PropertyName == nameof(AudioStream.IsKept) && stream.IsKept)
                SelectedIndex = stream.Index;

            StreamChanged?.Invoke(this, new AudioStreamChange(stream, e.PropertyName));
        }
    }
}
