using FFmpegUI.Mvvm;

namespace FFmpegUI.Models
{
    public class WorkItemFilter : BindableBase
    {
        private double? _sizeGreaterThan;
        private double? _videoBitrateGreaterThan;
        private bool _hasMultipleAudio;
        private bool _hasMultichannelAudio;

        public double? SizeGreaterThan
        {
            get => _sizeGreaterThan;
            set => SetProperty(ref _sizeGreaterThan, value);
        }

        public double? VideoBitrateGreaterThan
        {
            get => _videoBitrateGreaterThan;
            set => SetProperty(ref _videoBitrateGreaterThan, value);
        }

        public bool HasMultipleAudio
        {
            get => _hasMultipleAudio;
            set => SetProperty(ref _hasMultipleAudio, value);
        }

        public bool HasMultichannelAudio
        {
            get => _hasMultichannelAudio;
            set => SetProperty(ref _hasMultichannelAudio, value);
        }
    }
}
