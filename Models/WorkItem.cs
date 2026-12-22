using FFmpegUI.Mvvm;
using System.IO;

namespace FFmpegUI.Models
{
    public class WorkItem : BindableBase
    {
        #region fields
        private string? _input;
        private string? _inputDisplay;
        private string? _output;
        private string? _outputDisplay;
        private bool _preserveSubtitles = true;
        private string? _outputExtension;
        private double _fileSize;
        private double _estimatedOutputFileSize;
        private WorkItemAudioSettings _audioSettings = new();
        private WorkItemVideoSettings _videoSettings = new();
        private string? _mediaInfo;
        private WorkItemStatusEnum _status = WorkItemStatusEnum.Initializing;
        #endregion

        #region properties
        public event EventHandler<WorkItem>? InputChanged;

        public string? Input
        {
            get => _input;
            set
            {
                if (SetProperty(ref _input, value))
                {
                    if (string.IsNullOrWhiteSpace(value))
                        return;

                    Status = WorkItemStatusEnum.Initializing;
                    InputDisplay = Path.GetFileName(value);
                    Output = $@"{Path.GetDirectoryName(value)}\{Path.GetFileNameWithoutExtension(value)}_1{Path.GetExtension(value)}";
                    OutputExtension = Path.GetExtension(value);
                    var fileInfo = new FileInfo(value);
                    FileSize = Math.Round((double)fileInfo.Length / (1024 * 1024), 2);
                    InputChanged?.Invoke(this, this); //this needs to change Status to Loaded
                }
            }
        }

        public string? InputDisplay
        {
            get => _inputDisplay;
            set => SetProperty(ref _inputDisplay, value);
        }

        public string? Output
        {
            get => _output;
            set
            {
                if (SetProperty(ref _output, value))
                    OutputDisplay = $"{Path.GetFileNameWithoutExtension(value)}{Path.GetExtension(value)}";
            }
        }

        public string? OutputDisplay
        {
            get => _outputDisplay;
            set => SetProperty(ref _outputDisplay, value);
        }

        public bool PreserveSubtitles
        {
            get => _preserveSubtitles;
            set => SetProperty(ref _preserveSubtitles, value);
        }

        public string? OutputExtension
        {
            get => _outputExtension;
            set
            {
                if (SetProperty(ref _outputExtension, value))
                {
                    if (Status != WorkItemStatusEnum.Initializing)
                        Output = $@"{Path.GetDirectoryName(Output)}\{Path.GetFileNameWithoutExtension(Output)}{_outputExtension}";
                }
            }
        }

        public WorkItemAudioSettings AudioSettings
        {
            get => _audioSettings;
            set => SetProperty(ref _audioSettings, value);
        }

        public WorkItemVideoSettings VideoSettings
        {
            get => _videoSettings;
            set => SetProperty(ref _videoSettings, value);
        }

        public string? MediaInfo
        {
            get => _mediaInfo;
            set => SetProperty(ref _mediaInfo, value);
        }

        public WorkItemStatusEnum Status
        {
            get => _status;
            set => SetProperty(ref _status, value);
        }

        public double FileSize
        {
            get => _fileSize;
            set => SetProperty(ref _fileSize, value);
        }

        public double OutputFileSize { get; set; }

        public int Duration { get; set; }

        public double EstimatedOutputFileSize
        {
            get => _estimatedOutputFileSize;
            set => SetProperty(ref _estimatedOutputFileSize, value);
        }

        public bool KeepAudio => AudioSettings.IsUntouched;

        public bool KeepVideo => VideoSettings.Codec == 0;

        public AppProcess Process { get; } = new AppProcess();
        #endregion

        public void ClearSubscriptions()
        {
            InputChanged = null;
        }

        public void RefreshUnobservedProperties()
        {
            RaisePropertyChanged(nameof(KeepAudio));
            RaisePropertyChanged(nameof(KeepVideo));
            RaisePropertyChanged(nameof(OutputFileSize));
            RaisePropertyChanged(nameof(Duration));
        }
    }
}
