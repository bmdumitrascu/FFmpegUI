using FFmpegUI.Mvvm;

namespace FFmpegUI.Models
{
    public class WorkItemVideoSettings : BindableBase
    {
        private int _bitrate = 6000;
        private short _codec = 0;

        public int Bitrate
        {
            get => _bitrate;
            set => SetProperty(ref _bitrate, value);
        }

        public short Codec
        {
            get => _codec;
            set => SetProperty(ref _codec, value);
        }

        public double Size { get; set; }

        public int SourceBitrate { get; set; }
    }
}
