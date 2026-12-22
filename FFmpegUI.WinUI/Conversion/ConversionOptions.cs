using FFmpegUI.Mvvm;

namespace FFmpegUI.WinUI.Conversion
{
    /// <summary>
    /// The options that apply to the whole run rather than to one file.
    /// </summary>
    public sealed class ConversionOptions : BindableBase
    {
        private bool _isParallelAudio;
        private bool _deleteOriginal;
        private bool _showConsoleOutput;

        public bool IsParallelAudio
        {
            get => _isParallelAudio;
            set
            {
                if (!SetProperty(ref _isParallelAudio, value))
                    return;

                // The output of several processes at once can't be shown.
                if (value)
                    ShowConsoleOutput = false;

                RaisePropertyChanged(nameof(CanShowConsoleOutput));
            }
        }

        public bool DeleteOriginal
        {
            get => _deleteOriginal;
            set => SetProperty(ref _deleteOriginal, value);
        }

        public bool ShowConsoleOutput
        {
            get => _showConsoleOutput;
            set => SetProperty(ref _showConsoleOutput, value);
        }

        public bool CanShowConsoleOutput => !IsParallelAudio;
    }
}
