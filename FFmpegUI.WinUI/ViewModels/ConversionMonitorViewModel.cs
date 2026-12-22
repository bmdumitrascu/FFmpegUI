using FFmpegUI.Models;
using FFmpegUI.Mvvm;
using FFmpegUI.WinUI.Conversion;

namespace FFmpegUI.WinUI.ViewModels
{
    /// <summary>
    /// Shows how a run is going: percentage, window title, status line and console text.
    /// </summary>
    public sealed class ConversionMonitorViewModel : BindableBase, IConversionObserver
    {
        private const string IdleTitle = "FFmpeg UI";

        private readonly WorkQueueViewModel _queue;
        private readonly ConversionOptions _options;
        private readonly ConsoleViewModel _console;
        private readonly SynchronizationContext _uiThread = SynchronizationContext.Current!;
        private readonly Dictionary<WorkItem, double> _parallelPercents = [];
        private string _title = IdleTitle;
        private string _status = "";
        private double _percent;
        private int _startedCount;
        private bool _isParallel;

        public string Title
        {
            get => _title;
            private set => SetProperty(ref _title, value);
        }

        public string Status
        {
            get => _status;
            private set => SetProperty(ref _status, value);
        }

        public double Percent
        {
            get => _percent;
            private set
            {
                if (SetProperty(ref _percent, value))
                    RaisePropertyChanged(nameof(PercentText));
            }
        }

        public string PercentText => $"{Percent:0}%";

        private string Position => $"{_startedCount}/{_queue.Items.Count}";

        public ConversionMonitorViewModel(WorkQueueViewModel queue, ConversionOptions options, ConsoleViewModel console)
        {
            _queue = queue;
            _options = options;
            _console = console;
        }

        public void Start()
        {
            _isParallel = _options.IsParallelAudio;
            _parallelPercents.Clear();
            _startedCount = 0;
            Percent = 0;
            Status = "";
        }

        public void Finish()
        {
            Title = IdleTitle;
        }

        public void ItemStarted(WorkItem item)
        {
            _startedCount++;
            _queue.Selected = item;
            _console.Show($"Converting {item.InputDisplay}{Environment.NewLine}---------------------------{Environment.NewLine}{Environment.NewLine}");

            if (!_isParallel)
                Percent = 0;
        }

        public void AnalysisProgressed(double percent)
        {
            OnUIThread(() =>
            {
                Percent = percent;
                Title = $"{percent:F1}% Analyzing audio {Position}";
                Status = $"Analyzing audio {Position}";
            });
        }

        public void ConversionProgressed(WorkItem item, double percent, TimeSpan elapsed)
        {
            OnUIThread(() =>
            {
                if (_isParallel)
                    ShowParallelProgress(item, percent);
                else
                    ShowSingleProgress(percent);

                Status = $"Processing {Position}:  {elapsed:hh\\:mm\\:ss}";
            });
        }

        public void LogReceived(string line)
        {
            if (_options.ShowConsoleOutput)
                OnUIThread(() => _console.AppendLine(line));
        }

        private void ShowSingleProgress(double percent)
        {
            Percent = percent;
            Title = $"{percent:F1}% Converting {Position}";
        }

        private void ShowParallelProgress(WorkItem item, double percent)
        {
            _parallelPercents[item] = percent;

            Percent = _parallelPercents.Values.Average();
            Title = $"{Percent:F1}% Converting ({_parallelPercents.Values.Count(value => value < 100)} active)";
            _console.Show(string.Join(Environment.NewLine, _parallelPercents.Select(DescribeProgress)));
        }

        private static string DescribeProgress(KeyValuePair<WorkItem, double> progress)
        {
            var state = progress.Value >= 100 ? "COMPLETE" : $"{progress.Value:F1}%";
            return $"Converting {progress.Key.OutputDisplay}... {state}";
        }

        private void OnUIThread(Action action)
        {
            _uiThread.Post(_ => action(), null);
        }
    }
}
