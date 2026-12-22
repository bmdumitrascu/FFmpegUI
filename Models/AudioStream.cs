using FFmpegUI.Mvvm;

namespace FFmpegUI.Models
{
    /// <summary>
    /// One audio stream of a file, and what to do with it.
    /// </summary>
    public class AudioStream : BindableBase
    {
        private bool _isKept = true;
        private int _bitrate;
        private GenericKeyValue _codec = Codecs[0];
        private bool _isStereo = true;
        private bool _isNormalized = true;

        public static IReadOnlyList<GenericKeyValue> Codecs { get; } =
        [
            new GenericKeyValue("eac3", "eac3"),
            new GenericKeyValue("ac3", "ac3"),
            new GenericKeyValue("aac", "aac -aac_coder fast")
        ];

        /// <summary>Its position among the audio streams of the file.</summary>
        public int Index { get; }

        public double Size { get; }

        public int SourceBitrate { get; }

        public string Description { get; }

        public short Channels { get; }

        public string Language { get; }

        public bool IsKept
        {
            get => _isKept;
            set => SetSetting(ref _isKept, value, nameof(IsKept));
        }

        /// <summary>The bitrate to encode with, or 0 to copy the stream as it is.</summary>
        public int Bitrate
        {
            get => _bitrate;
            set => SetSetting(ref _bitrate, value, nameof(Bitrate));
        }

        public GenericKeyValue Codec
        {
            get => _codec;
            set => SetSetting(ref _codec, value, nameof(Codec));
        }

        public bool IsStereo
        {
            get => _isStereo;
            set => SetSetting(ref _isStereo, value, nameof(IsStereo));
        }

        public bool IsNormalized
        {
            get => _isNormalized;
            set => SetSetting(ref _isNormalized, value, nameof(IsNormalized));
        }

        public bool IsCopied => IsKept && Bitrate == 0;

        public bool IsEncoded => IsKept && Bitrate > 0;

        public bool NeedsNormalization => IsEncoded && IsNormalized;

        public string Summary => IsEncoded ? $"{Codec.Key} {Bitrate}k" : IsCopied ? "Copy" : "";

        public AudioStream(int index, double size, int sourceBitrate, string description, short channels, string language)
        {
            Index = index;
            Size = size;
            SourceBitrate = sourceBitrate;
            Description = description;
            Channels = channels;
            Language = language;
        }

        private void SetSetting<T>(ref T storage, T value, string propertyName)
        {
            if (SetProperty(ref storage, value, propertyName))
                RaisePropertyChanged(nameof(Summary));
        }
    }
}
