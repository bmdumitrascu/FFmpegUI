using FFmpegUI.Conversion;
using FFmpegUI.Mvvm;
using FFmpegUI.WinUI.Conversion;
using FFmpegUI.WinUI.Mvvm;
using FFmpegUI.WinUI.Services;

namespace FFmpegUI.WinUI.ViewModels
{
    /// <summary>
    /// Starts and cancels runs, and reports how they ended.
    /// </summary>
    public sealed class ConversionViewModel : BindableBase
    {
        private readonly WorkQueueViewModel _queue;
        private readonly IDialogService _dialogs;
        private readonly FFmpegSetup _ffmpegSetup;
        private readonly ConversionRunner _runner;
        private CancellationTokenSource? _cancellation;
        private bool _isRunning;

        public ConversionOptions Options { get; } = new();

        public ConversionMonitorViewModel Monitor { get; }

        public ConversionPauser Pauser { get; } = new();

        public RelayCommand ConvertCommand { get; }

        public RelayCommand PauseCommand { get; }

        public RelayCommand CancelCommand { get; }

        /// <summary>What the main button does: it starts a run, then pauses and resumes it.</summary>
        public RelayCommand MainCommand => IsRunning ? PauseCommand : ConvertCommand;

        public string MainText => (IsRunning, Pauser.IsPaused) switch
        {
            (false, _) => "Convert",
            (true, false) => "Pause",
            (true, true) => "Resume"
        };

        public bool IsRunning
        {
            get => _isRunning;
            private set
            {
                if (!SetProperty(ref _isRunning, value))
                    return;

                RaisePropertyChanged(nameof(MainCommand));
                RaisePropertyChanged(nameof(MainText));
                ConvertCommand.RaiseCanExecuteChanged();
                PauseCommand.RaiseCanExecuteChanged();
                CancelCommand.RaiseCanExecuteChanged();
            }
        }

        public ConversionViewModel(WorkQueueViewModel queue, ConsoleViewModel console, IDialogService dialogs)
        {
            _queue = queue;
            _dialogs = dialogs;
            _ffmpegSetup = new FFmpegSetup(dialogs);
            Monitor = new ConversionMonitorViewModel(queue, Options, console);
            _runner = new ConversionRunner(queue.Items, Options, new ItemConverter(Options, Monitor, dialogs, Pauser));
            ConvertCommand = new RelayCommand(ConvertAsync, CanConvert);
            PauseCommand = new RelayCommand(Pauser.Toggle, () => IsRunning);
            CancelCommand = new RelayCommand(Cancel, () => IsRunning);
            Pauser.PropertyChanged += (_, _) => RaisePropertyChanged(nameof(MainText));
        }

        public void Cancel()
        {
            _cancellation?.Cancel();
        }

        private bool CanConvert()
        {
            return !IsRunning && !string.IsNullOrWhiteSpace(_queue.Selected?.OutputDisplay);
        }

        private async Task ConvertAsync()
        {
            IsRunning = true;
            _cancellation = new CancellationTokenSource();
            Monitor.Start();
            Pauser.Reset();
            try
            {
                if (await _ffmpegSetup.EnsureAvailableAsync())
                    await RunAsync(_cancellation.Token);
            }
            catch (OperationCanceledException)
            {
                await _dialogs.ShowMessageAsync("Info", "Operation cancelled");
            }
            catch (Exception ex)
            {
                await _dialogs.ShowMessageAsync("Conversion failed", ex.Message);
            }
            finally
            {
                _cancellation.Dispose();
                _cancellation = null;
                Monitor.Finish();
                Pauser.Reset();
                IsRunning = false;
            }
        }

        private async Task RunAsync(CancellationToken cancellation)
        {
            if (await _runner.RunAsync(cancellation) is not { } summary)
                return;

            CompletionSound.Play();
            await _dialogs.ShowMessageAsync("Info", summary.ToString());
        }
    }
}
