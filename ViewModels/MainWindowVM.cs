using FFmpegUI.BulkEdit;
using FFmpegUI.Conversion;
using FFmpegUI.Media;
using FFmpegUI.Models;
using FFmpegUI.Mvvm;
using FFmpegUI.Mvvm.Commands;
using MediaInfoLib;
using System.Collections.ObjectModel;
using System.IO;
using System.Reflection;
using System.Text;
using System.Globalization;
using System.Text.RegularExpressions;
using System.Windows;
using System.Windows.Input;

namespace FFmpegUI.ViewModels
{
    public class MainWindowVM : BindableBase
    {
        #region Fields
        private string _title = "FFmpeg UI";
        private string _timeElapsed = "";
        private string? _consoleOutput = "";
        private bool _isRunning;
        private double _progress;
        private readonly IMessageDialogService _dialogService = new MessageDialogService();
        private Cursor _mouseCursor;
        private ObservableCollection<WorkItem> _workItems = [];
        private WorkItem _selectedWorkItem;
        private System.Collections.IList _selectedWorkItems;
        private bool _isParallelAudio = false;
        private bool _deleteOriginal = false;
        private bool _showConsoleOutput = false;
        private int _currentWorkIndex = 0;
        private string _estimatedFileSize;
        private List<int> _aBitrates = [192, 256, 320, 384, 448, 512, 640];
        private List<Bitrate> _audioBitrates = [new Bitrate(0)];
        private List<int> _videoBitrates = [15000, 12000, 10000, 8000, 6000, 5000, 4000, 3000, 2500, 2000, 1500];
        private List<string> _videoCodecs = ["Copy", "HEVC (x265)", "Nvidia NVENC"];
        private short _itemCount;
        private TimeSpan _totalTimeElapsed = TimeSpan.FromSeconds(0);
        private int _cores = Environment.ProcessorCount;
        private readonly System.Collections.Concurrent.ConcurrentDictionary<WorkItem, double> _itemProgress = new();
        private readonly System.Collections.Concurrent.ConcurrentDictionary<WorkItem, bool> _itemCompleted = new();
        private bool _isRecalculatingEstimatedSize = false;
        private bool _isApplyingBulkSettings = false;
        private bool _hasMatchingAudioStreams = false;
        private readonly ConversionPauser _pauser = new();
        private readonly FFmpegRunner _ffmpeg;
        private CancellationTokenSource _cancellation = new();
        private double _sizeReduction;
        #endregion

        #region Properties
        public string Title
        {
            get => _title;
            set => SetProperty(ref _title, value);
        }

        public string TimeElapsed
        {
            get => _timeElapsed;
            set => SetProperty(ref _timeElapsed, value);
        }

        public string EstimatedFileSize
        {
            get => _estimatedFileSize;
            set => SetProperty(ref _estimatedFileSize, value);
        }

        public ObservableCollection<WorkItem> WorkItems
        {
            get => _workItems;
            set => SetProperty(ref _workItems, value);
        }

        public WorkItem SelectedWorkItem
        {
            get => _selectedWorkItem;
            set
            {
                if (_selectedWorkItem != null)
                {
                    _selectedWorkItem.AudioSettings.StreamChanged -= OnAudioStreamChanged;
                    _selectedWorkItem.VideoSettings.PropertyChanged -= OnVideoSettingsPropertyChanged;
                }

                SetProperty(ref _selectedWorkItem, value);

                if (value != null)
                {
                    value.AudioSettings.StreamChanged += OnAudioStreamChanged;
                    value.VideoSettings.PropertyChanged += OnVideoSettingsPropertyChanged;
                }

                if (value?.Status == WorkItemStatusEnum.Initializing)
                    GetMediaInfo(_selectedWorkItem);

                ConsoleOutput = value?.MediaInfo;
            }
        }

        public System.Collections.IList SelectedWorkItems
        {
            get => _selectedWorkItems;
            set
            {
                if (_selectedWorkItems != null && _selectedWorkItems is System.Collections.Specialized.INotifyCollectionChanged oldCollection)
                {
                    oldCollection.CollectionChanged -= SelectedWorkItems_CollectionChanged;
                }

                SetProperty(ref _selectedWorkItems, value);

                if (value != null && value is System.Collections.Specialized.INotifyCollectionChanged newCollection)
                {
                    newCollection.CollectionChanged += SelectedWorkItems_CollectionChanged;
                }

                SelectedWorkItems_CollectionChanged(value, null);
            }
        }

        public bool HasMultipleSelection => SelectedWorkItems?.Count > 1;

        // A stream choice can be shared only by files whose audio streams match.
        public bool CanChooseAudioStreams => !HasMultipleSelection || _hasMatchingAudioStreams;

        public string? ConsoleOutput
        {
            get => _consoleOutput;
            set => SetProperty(ref _consoleOutput, value);
        }

        public bool IsParallelAudio
        {
            get => _isParallelAudio;
            set
            {
                if (SetProperty(ref _isParallelAudio, value))
                {
                    foreach (var item in WorkItems)
                    {
                        item.RefreshUnobservedProperties();
                    }

                    // When enabling parallel audio, disable console output (can't show output for multiple parallel processes)
                    if (value && _showConsoleOutput)
                    {
                        ShowConsoleOutput = false;
                    }
                }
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

        public bool IsRunning
        {
            get => _isRunning;
            set
            {
                if (!SetProperty(ref _isRunning, value))
                    return;

                RaisePropertyChanged(nameof(MainCommand));
                RaisePropertyChanged(nameof(MainText));
            }
        }

        public string MainText => (IsRunning, _pauser.IsPaused) switch
        {
            (false, _) => "Convert",
            (true, false) => "Pause",
            (true, true) => "Resume"
        };

        public List<Bitrate> AudioBitrates
        {
            get => _audioBitrates;
            set => SetProperty(ref _audioBitrates, value);
        }

        public List<int> VideoBitrates
        {
            get => _videoBitrates;
            set => SetProperty(ref _videoBitrates, value);
        }

        public List<string> VideoCodecs
        {
            get => _videoCodecs;
            set => SetProperty(ref _videoCodecs, value);
        }

        public short ItemCount
        {
            get => _itemCount;
            set => SetProperty(ref _itemCount, value);
        }

        public double Progress
        {
            get => _progress;
            set => SetProperty(ref _progress, value);
        }

        public Cursor MouseCursor
        {
            get => _mouseCursor;
            set => SetProperty(ref _mouseCursor, value);
        }
        #endregion

        #region Commands
        private RelayCommand? _browseInputCommand;
        private RelayCommand? _convertCommand;
        private RelayCommand? _pauseCommand;
        private RelayCommand? _cancelCommand;
        private RelayCommand? _clearCommand;
        private RelayCommand? _filterCommand;

        public ICommand BrowseInputCommand => _browseInputCommand ??= new RelayCommand(() =>
        {
            var dialog = new Microsoft.Win32.OpenFileDialog
            {
                Filter = "Video Files|*.mkv;*.mp4",
                Multiselect = true
            };

            if (dialog.ShowDialog() == true)
            {
                foreach (var file in dialog.FileNames)
                {
                    AddWorkItem(file);
                }

                SelectedWorkItem = WorkItems[0];
            }
        }, () => !IsRunning && SelectedWorkItem?.Status != WorkItemStatusEnum.Processing);

        public ICommand ConvertCommand => _convertCommand ??= new RelayCommand(async () => await Convert(), CanConvert)
                                                                                .ObservesProperty(() => IsRunning);

        public ICommand PauseCommand => _pauseCommand ??= new RelayCommand(_pauser.Toggle, () => IsRunning)
                                                                                .ObservesProperty(() => IsRunning);

        // What the main button does: it starts a run, then pauses and resumes it.
        public ICommand MainCommand => IsRunning ? PauseCommand : ConvertCommand;

        public ICommand CancelCommand => _cancelCommand ??= new RelayCommand(CancelConversion, () => IsRunning)
                                                                                .ObservesProperty(() => IsRunning);

        public ICommand ClearCommand => _clearCommand ??= new RelayCommand(ClearWorkItems, () => !string.IsNullOrWhiteSpace(SelectedWorkItem?.Input));

        public ICommand FilterCommand => _filterCommand ??= new RelayCommand(() =>
        {
            var filterContext = new FilterVM();
            filterContext.ApplyFilter += FilterWorkItems;

            var filterWindow = new Filter
            {
                DataContext = filterContext
            };
            filterWindow.ShowDialog();
        }, () => !string.IsNullOrWhiteSpace(SelectedWorkItem?.Input));
        #endregion

        public MainWindowVM()
        {
            Worker.ConsoleOutputChanged += UpdateConsole();
            _ffmpeg = new FFmpegRunner(_pauser);
            _pauser.PropertyChanged += (_, _) => RaisePropertyChanged(nameof(MainText));
            foreach (var bitrate in _aBitrates)
            {
                _audioBitrates.Add(new Bitrate(bitrate));
            }

            // Initialize SelectedWorkItems to an empty collection so the attached behavior binding can work.
            // Assigned through the property so selection changes reach SelectedWorkItems_CollectionChanged;
            // the binding fills this collection in place and never calls the setter itself.
            SelectedWorkItems = new ObservableCollection<WorkItem>();

            SelectedWorkItem = AddEmptyWorkItem();
        }

        public WorkItem AddEmptyWorkItem()
        {
            var newItem = new WorkItem();
            newItem.InputChanged += LoadWorkItem();
            WorkItems.Add(newItem);
            return newItem;
        }

        public void AddWorkItem(string inputFile)
        {
            try
            {
                MouseCursor = Cursors.Wait;

                if (WorkItems.Any(wi => wi.Input == inputFile))
                    return;

                if (WorkItems.Count == 1 && string.IsNullOrWhiteSpace(SelectedWorkItem.Input))
                {
                    SelectedWorkItem.Input = inputFile;
                    ItemCount++;
                    return;
                }

                SelectedWorkItem = AddEmptyWorkItem();
                SelectedWorkItem.Input = inputFile;
                ItemCount++;
            }
            finally
            {
                MouseCursor = Cursors.Arrow;
            }
        }

        public void RemoveWorkItem(WorkItem item)
        {
            if (WorkItems.Contains(item))
            {
                var index = WorkItems.IndexOf(item);
                item.ClearSubscriptions();
                WorkItems.Remove(item);
                SelectedWorkItem = WorkItems.Count == 0 ? AddEmptyWorkItem() : WorkItems[index > 0 ? --index : 0];
            }
            ItemCount--;
        }

        public void ClearWorkItems()
        {
            WorkItems.Clear();
            SelectedWorkItem = AddEmptyWorkItem();
            ItemCount = 0;
        }

        public void CancelConversion()
        {
            _cancellation.Cancel();
            Progress = 0;
        }

        private EventHandler<string> UpdateConsole()
        {
            return (s, e) =>
            {
                ConsoleOutput += e;
            };
        }

        private EventHandler<WorkItem> LoadWorkItem()
        {
            return (s, e) =>
            {
                if (e.Status != WorkItemStatusEnum.Initializing && SelectedWorkItem.Input!.Equals(e.Input, StringComparison.OrdinalIgnoreCase))
                    GetMediaInfo(e);
            };
        }

        private bool CanConvert()
        {
            return !IsRunning && !string.IsNullOrWhiteSpace(SelectedWorkItem?.InputDisplay) && !string.IsNullOrWhiteSpace(SelectedWorkItem?.OutputDisplay);
        }

        private async Task<bool> EnsureFFmpegAvailableAsync()
        {
            if (await FFmpegManager.IsAvailableAsync())
                return true;

            var confirm = await _dialogService.ShowAsync(
                "FFmpeg was not found. Download and install a local copy now?",
                "FFmpeg required",
                MessageBoxButton.YesNo,
                MessageBoxImage.Question);

            if (confirm != MessageBoxResult.Yes)
                return false;

            var progressDialog = new FFmpegDownloadDialog();
            var owner = Application.Current.Windows.OfType<Window>().FirstOrDefault(w => w.IsActive)
                        ?? Application.Current.MainWindow;
            if (owner != null && owner != progressDialog)
                progressDialog.Owner = owner;

            var progress = new Progress<FFmpegInstallProgress>(progressDialog.UpdateProgress);

            try
            {
                progressDialog.Show();
                await FFmpegManager.DownloadAndInstallAsync(progress);
                return await FFmpegManager.IsAvailableAsync();
            }
            catch (Exception ex)
            {
                if (progressDialog.IsVisible)
                    progressDialog.Close();

                await _dialogService.ShowAsync(
                    $"FFmpeg could not be installed: {ex.Message}",
                    "FFmpeg setup failed",
                    MessageBoxButton.OK,
                    MessageBoxImage.Error);
                return false;
            }
            finally
            {
                if (progressDialog.IsVisible)
                    progressDialog.Close();
            }
        }

        private async Task Convert()
        {
            _cancellation = new CancellationTokenSource();
            _pauser.Reset();
            IsRunning = true;
            Progress = 0;

            try
            {
                if (!await EnsureFFmpegAvailableAsync())
                    return;

                _totalTimeElapsed = TimeSpan.FromSeconds(0);
                _sizeReduction = 0;
                _currentWorkIndex = 0;
                _itemProgress.Clear();
                _itemCompleted.Clear();

                if (IsParallelAudio)
                {
                    var audioItems = WorkItems.Where(wi => wi.KeepVideo && !wi.KeepAudio).ToList();
                    var mixedItems = WorkItems.Where(wi => !wi.KeepVideo).ToList();

                    // Run audio-only items in parallel with concurrency limit
                    var maxConcurrency = Math.Max(1, _cores / 2);
                    using (var semaphore = new SemaphoreSlim(maxConcurrency))
                    {
                        var audioTasks = new List<Task<bool>>();
                        foreach (var item in audioItems)
                        {
                            SelectedWorkItem = item;
                            audioTasks.Add(RunConvertWithSemaphore(item, semaphore));
                        }

                        // Wait for all audio-only items to complete
                        await Task.WhenAll(audioTasks);
                    }

                    // Process mixed items sequentially
                    foreach (var item in mixedItems)
                    {
                        SelectedWorkItem = item;
                        var flowControl = await RunConvert(item);
                        if (!flowControl)
                        {
                            return;
                        }
                    }
                }
                else
                {
                    for (var i = 0; i < WorkItems.Count; i++)
                    {
                        var item = WorkItems[i];
                        SelectedWorkItem = item;

                        var flowControl = await RunConvert(item);
                        if (!flowControl)
                        {
                            return;
                        }
                    }
                }

                var sizeDiff = Math.Round(_sizeReduction, 2);
                var unit = "MB";
                if (sizeDiff > 1024)
                {
                    sizeDiff = Math.Round(sizeDiff / 1024, 2);
                    unit = "GB";
                }

                // Play the standard Windows notification sound only after all items finish successfully.
                System.Media.SystemSounds.Exclamation.Play();

                await _dialogService.ShowAsync($"Done. Processed {WorkItems.Count} {(WorkItems.Count > 1 ? $"files" : "file")} in {_totalTimeElapsed:hh\\:mm\\:ss}{Environment.NewLine}" +
                    $"Cumulated file size reduction: {sizeDiff} {unit}", "Info");
            }
            catch (OperationCanceledException)
            {
                ConsoleOutput += "Operation cancelled." + Environment.NewLine;
                await _dialogService.ShowAsync($"Operation cancelled", "Info");
            }
            catch (Exception ex)
            {
                await _dialogService.ShowAsync(ex.Message, "Conversion failed", MessageBoxButton.OK, MessageBoxImage.Error);
            }
            finally
            {
                _pauser.Reset();
                IsRunning = false;
                Title = "FFmpeg UI";
            }
        }

        private async Task<bool> RunConvertWithSemaphore(WorkItem item, System.Threading.SemaphoreSlim semaphore)
        {
            await semaphore.WaitAsync(_cancellation.Token);
            try
            {
                return await RunConvert(item);
            }
            finally
            {
                semaphore.Release();
            }
        }

        private async Task<bool> RunConvert(WorkItem item)
        {
            var outputFile = $@"{Path.GetDirectoryName(item.Output)}\{item.OutputDisplay}";

            // Overwriting would delete the input before it is read.
            if (string.Equals(outputFile, item.Input, StringComparison.OrdinalIgnoreCase))
                throw new InvalidOperationException($"{item.OutputDisplay} is the input file. Choose another output name.");

            var startedAt = _pauser.ActiveTime;

            try
            {
                _currentWorkIndex++;
                item.Status = WorkItemStatusEnum.Loaded;

                ConsoleOutput = $"Converting {item.InputDisplay}{Environment.NewLine}---------------------------{Environment.NewLine}{Environment.NewLine}";

                if (string.IsNullOrWhiteSpace(item.Input) || string.IsNullOrWhiteSpace(item.Output))
                    return false;

                if (File.Exists(outputFile))
                {
                    var confirm = await _dialogService.ShowAsync(
                        $"{item.OutputDisplay} already exists. Do you wish to overwrite?",
                        "File exists",
                        MessageBoxButton.YesNo);

                    if (confirm == MessageBoxResult.Yes)
                        File.Delete(outputFile);
                    else
                        return false;
                }

                item.Status = WorkItemStatusEnum.Processing;
                Progress = 0;
                startedAt = _pauser.ActiveTime;

                // =====================
                // VIDEO
                // =====================

                var hardwareAccel = item.VideoSettings.Codec == 2
                    ? "-hwaccel cuda -hwaccel_output_format cuda"
                    : "";

                var videoCodecArgs = item.VideoSettings.Codec switch
                {
                    1 => $"-c:v libx265 -b:v {item.VideoSettings.Bitrate}k -preset medium",
                    2 => $"-c:v hevc_nvenc " +
                         $"-b:v {item.VideoSettings.Bitrate}k " +
                         $"-preset p4 " +
                         $"-rc vbr " +
                         $"-bf 0 " +
                         $"-spatial-aq 1 " +
                         $"-temporal-aq 1 " +
                         $"-rc-lookahead 0",
                    _ => "-c:v copy"
                };


                // =====================
                // AUDIO
                // =====================

                // Fast normalization, for each stream that asks for it:
                //   1) Run an audio-only EBU R128 scan of the exact signal we will encode.
                //   2) Apply a cheap constant gain during the real encode.
                //
                // The gain targets -23 LUFS, but is capped so the measured sample peak
                // will not exceed -1.5 dBFS. This preserves dynamics and completely avoids
                // loudnorm's expensive dynamic / 192 kHz processing path.
                const double targetIntegratedLoudness = -23.0;
                const double targetSamplePeak = -1.5;

                var gainsDb = new Dictionary<AudioStream, double>();
                foreach (var stream in item.AudioSettings.Streams.Where(s => s.NeedsNormalization))
                {
                    var measurements = await AnalyzeLoudnessFastAsync(item, stream.Index, stream.IsStereo);

                    gainsDb[stream] = Math.Min(
                        targetIntegratedLoudness - measurements.IntegratedLoudness,
                        targetSamplePeak - measurements.SamplePeak);
                }

                var audioArgs = AudioArgumentsBuilder.Build(item.AudioSettings, gainsDb);

                // =====================
                // SUBTITLES
                // =====================
                
                var isMkv =
                    (item.OutputExtension ?? ".mkv")
                        .Equals(".mkv", StringComparison.OrdinalIgnoreCase);

                var interleaveArgs =
                    isMkv && item.PreserveSubtitles
                        ? "-max_interleave_delta 0"
                        : "";

                var subtitleArgs = item.PreserveSubtitles
                    ? $"-map 0:s? -c:s {((item.OutputExtension ?? ".mkv").Equals(".mkv", StringComparison.Ordinal) ? "copy" : "mov_text")} {interleaveArgs}"
                    : "";

                // =====================
                // FINAL ARGS
                // =====================

                // pipe:2 deliberately uses stderr so the existing Worker stderr callback can handle it.
                var logLevelArgs = ShowConsoleOutput ? "-loglevel info" : "-loglevel warning";

                var convertArgs =
                    $"-nostdin -hide_banner " +
                    $"-nostats -progress pipe:2 {logLevelArgs} " +
                    $"{hardwareAccel} -i \"{item.Input}\" " +
                    $"{subtitleArgs} -map 0:v:0 {videoCodecArgs} {audioArgs} " +
                    $"\"{outputFile}\"";

                var ffmpegLog = new Queue<string>();

                // Normalization analysis may have just completed at 100%; reset the conversion
                // progress before starting the actual output pass.
                Progress = 0;

                var exitCode = await _ffmpeg.RunAsync(
                    item,
                    convertArgs,
                    FFmpegProgressReceivedForItem(item, ffmpegLog, startedAt),
                    ConsoleDataReceived(),
                    _cancellation.Token);

                if (exitCode != 0)
                {
                    item.Status = WorkItemStatusEnum.Failed;
                    TryDeleteFile(outputFile);
                    throw new InvalidOperationException(BuildFFmpegFailureMessage(item, exitCode, ffmpegLog));
                }

                if (!File.Exists(outputFile) || new FileInfo(outputFile).Length == 0)
                {
                    item.Status = WorkItemStatusEnum.Failed;
                    TryDeleteFile(outputFile);
                    throw new InvalidOperationException(
                        $"FFmpeg did not produce a valid output file for {item.InputDisplay}.");
                }

                item.Status = WorkItemStatusEnum.Processed;
            }
            catch (OperationCanceledException)
            {
                item.Status = WorkItemStatusEnum.Loaded;
                TryDeleteFile(outputFile);
                throw;
            }
            catch
            {
                item.Status = WorkItemStatusEnum.Failed;
                TryDeleteFile(outputFile);
                throw;
            }

            _totalTimeElapsed += _pauser.ActiveTime - startedAt;
            item.OutputFileSize = Math.Round((double)new FileInfo(outputFile).Length / (1024 * 1024), 2);

            _sizeReduction += item.FileSize - item.OutputFileSize;

            if (DeleteOriginal)
            {
                item.Input = OriginalReplacer.Replace(item.Input, outputFile);
                item.FileSize = item.OutputFileSize;

                // The new file can have other streams, so it is read again, but the item stays a finished one.
                GetMediaInfo(item);
                item.Status = WorkItemStatusEnum.Processed;
            }

            return true;
        }

        private sealed class LoudnessMeasurements
        {
            public double IntegratedLoudness { get; init; }
            public double SamplePeak { get; init; }
        }

        private async Task<LoudnessMeasurements> AnalyzeLoudnessFastAsync(
            WorkItem item,
            int audioStreamIndex,
            bool downmixToStereo)
        {
            var stderr = new StringBuilder();

            // Analyze the exact channel layout that will be encoded. ebur128's sample-peak
            // mode avoids the oversampling cost of true-peak analysis and is much faster
            // than running loudnorm dynamically.
            var preFilter = downmixToStereo
                ? "aformat=channel_layouts=stereo,"
                : string.Empty;

            var filter = $"{preFilter}ebur128=peak=sample:framelog=quiet";

            // Progress goes to stdout while stderr is captured for the final EBU R128
            // summary. The null muxer makes this an audio-only analysis pass with no
            // video decoding, subtitle work, muxing or output-file I/O.
            var args =
                "-nostdin " +
                "-hide_banner " +
                "-nostats " +
                "-stats_period 2 " +
                "-progress pipe:1 " +
                "-loglevel info " +
                $"-i \"{item.Input}\" " +
                $"-map 0:a:{audioStreamIndex} " +
                $"-af \"{filter}\" " +
                "-vn -sn -dn " +
                "-f null NUL";

            Action<string> errorHandler = line =>
            {
                lock (stderr)
                {
                    stderr.AppendLine(line);
                }
            };

            var exitCode = await _ffmpeg.RunAsync(
                item,
                args,
                errorHandler,
                LoudnessAnalysisProgressReceivedForItem(item),
                _cancellation.Token);

            if (exitCode != 0)
            {
                throw new InvalidOperationException(
                    $"Loudness analysis failed for {item.InputDisplay}." +
                    Environment.NewLine +
                    GetLastNonEmptyLines(stderr.ToString(), 10));
            }

            string output;
            lock (stderr)
            {
                output = stderr.ToString();
            }

            // With framelog=quiet these values come from ebur128's final summary.
            // Take the last match defensively in case a build prefixes or repeats logs.
            var integratedMatches = Regex.Matches(
                output,
                @"\bI:\s*(?<value>-?(?:\d+(?:\.\d+)?|inf))\s*LUFS",
                RegexOptions.IgnoreCase);

            var peakMatches = Regex.Matches(
                output,
                @"\bPeak:\s*(?<value>-?(?:\d+(?:\.\d+)?|inf))\s*dBFS",
                RegexOptions.IgnoreCase);

            if (integratedMatches.Count == 0 || peakMatches.Count == 0)
            {
                throw new InvalidOperationException(
                    $"FFmpeg did not return complete EBU R128 measurements for {item.InputDisplay}." +
                    Environment.NewLine +
                    GetLastNonEmptyLines(output, 20));
            }

            var integratedText = integratedMatches[^1].Groups["value"].Value;
            var peakText = peakMatches[^1].Groups["value"].Value;

            if (!double.TryParse(integratedText, NumberStyles.Float, CultureInfo.InvariantCulture, out var integratedLoudness) ||
                !double.TryParse(peakText, NumberStyles.Float, CultureInfo.InvariantCulture, out var samplePeak) ||
                !double.IsFinite(integratedLoudness) ||
                !double.IsFinite(samplePeak))
            {
                throw new InvalidOperationException(
                    $"FFmpeg returned invalid EBU R128 measurements for {item.InputDisplay}." +
                    Environment.NewLine +
                    GetLastNonEmptyLines(output, 20));
            }

            return new LoudnessMeasurements
            {
                IntegratedLoudness = integratedLoudness,
                SamplePeak = samplePeak
            };
        }

        private Action<string> LoudnessAnalysisProgressReceivedForItem(WorkItem item)
        {
            long outTimeUs = 0;

            return line =>
            {
                var separator = line.IndexOf('=');
                if (separator <= 0)
                    return;

                var key = line.AsSpan(0, separator);
                var value = line.AsSpan(separator + 1).Trim();

                if (key.SequenceEqual("out_time_us"))
                {
                    long.TryParse(value, out outTimeUs);
                    return;
                }

                if (key.SequenceEqual("out_time_ms") && outTimeUs == 0)
                {
                    long.TryParse(value, out outTimeUs);
                    return;
                }

                if (!key.SequenceEqual("progress"))
                    return;

                var durationSeconds = item.Duration;
                var mediaSeconds = outTimeUs > 0 ? outTimeUs / 1_000_000.0 : 0.0;
                var pct = durationSeconds > 0
                    ? Math.Clamp(mediaSeconds / durationSeconds * 100.0, 0.0, 100.0)
                    : 0.0;

                Application.Current.Dispatcher.BeginInvoke(() =>
                {
                    // This is pass 1 only. Do not update _itemCompleted here; the actual
                    // conversion still has to run after analysis finishes.
                    Progress = pct;
                    Title = $"{pct:F1}% Analyzing audio {_currentWorkIndex}/{WorkItems.Count}";
                    TimeElapsed = $"Analyzing audio {_currentWorkIndex}/{WorkItems.Count}";
                });
            };
        }

        private static string GetLastNonEmptyLines(string text, int count)
        {
            return string.Join(
                Environment.NewLine,
                text.Split(new[] { '\r', '\n' }, StringSplitOptions.RemoveEmptyEntries)
                    .TakeLast(count));
        }

        private Action<string> FFmpegProgressReceivedForItem(
            WorkItem item,
            Queue<string>? ffmpegLog,
            TimeSpan startedAt)
        {
            long outTimeUs = 0;
            long totalSizeBytes = 0;

            return line =>
            {
                // -progress writes simple key=value records. Consume those without Regex.
                var separator = line.IndexOf('=');
                if (separator > 0)
                {
                    var key = line.AsSpan(0, separator);
                    var value = line.AsSpan(separator + 1).Trim();

                    if (key.SequenceEqual("out_time_us"))
                    {
                        long.TryParse(value, out outTimeUs);
                        return;
                    }

                    // FFmpeg historically emits out_time_ms with the same microsecond value.
                    if (key.SequenceEqual("out_time_ms") && outTimeUs == 0)
                    {
                        long.TryParse(value, out outTimeUs);
                        return;
                    }

                    if (key.SequenceEqual("total_size"))
                    {
                        long.TryParse(value, out totalSizeBytes);
                        return;
                    }

                    if (key.SequenceEqual("progress"))
                    {
                        var isEnd = value.SequenceEqual("end");
                        PublishProgressUpdate(
                            item,
                            outTimeUs,
                            totalSizeBytes,
                            _pauser.ActiveTime - startedAt,
                            isEnd);
                        return;
                    }

                    // Other -progress fields (bitrate, speed, fps, dup_frames, etc.)
                    // are intentionally ignored. No UI work is done per field.
                    if (key.SequenceEqual("bitrate") ||
                        key.SequenceEqual("speed") ||
                        key.SequenceEqual("fps") ||
                        key.SequenceEqual("frame") ||
                        key.SequenceEqual("stream_0_0_q") ||
                        key.SequenceEqual("dup_frames") ||
                        key.SequenceEqual("drop_frames") ||
                        key.SequenceEqual("out_time") ||
                        key.SequenceEqual("continue"))
                    {
                        return;
                    }
                }

                // Non-progress stderr is retained for failures and, optionally, the console UI.
                if (ffmpegLog != null)
                {
                    lock (ffmpegLog)
                    {
                        ffmpegLog.Enqueue(line);
                        while (ffmpegLog.Count > 80)
                            ffmpegLog.Dequeue();
                    }
                }

                if (ShowConsoleOutput)
                {
                    Application.Current.Dispatcher.BeginInvoke(() =>
                        ConsoleOutput += line + Environment.NewLine);
                }
            };
        }

        private void PublishProgressUpdate(
            WorkItem item,
            long outTimeUs,
            long totalSizeBytes,
            TimeSpan elapsed,
            bool isEnd)
        {
            var durationSeconds = item.Duration;
            var mediaSeconds = outTimeUs > 0 ? outTimeUs / 1_000_000.0 : 0.0;

            var pct = durationSeconds > 0
                ? Math.Clamp(mediaSeconds / durationSeconds * 100.0, 0.0, 100.0)
                : 0.0;

            if (isEnd)
                pct = 100.0;

            double estimatedSizeMb = 0;
            if (totalSizeBytes > 0 && pct > 0.01)
            {
                var currentSizeMb = totalSizeBytes / (1024.0 * 1024.0);
                estimatedSizeMb = currentSizeMb * 100.0 / pct;
            }

            if (IsParallelAudio)
            {
                _itemProgress[item] = pct;
                if (isEnd || pct >= 100.0)
                    _itemCompleted[item] = true;
            }

            Application.Current.Dispatcher.BeginInvoke(() =>
            {
                if (IsParallelAudio)
                {
                    double sum = 0;
                    var count = 0;
                    var active = 0;
                    var progressLines = new List<string>();

                    foreach (var workItem in WorkItems)
                    {
                        if (!_itemProgress.TryGetValue(workItem, out var itemPct))
                            continue;

                        sum += itemPct;
                        count++;

                        var completed = _itemCompleted.ContainsKey(workItem);
                        if (!completed)
                            active++;

                        var statusText = completed ? "COMPLETE" : $"{itemPct:F1}%";
                        progressLines.Add($"Converting {workItem.OutputDisplay}... {statusText}");
                    }

                    Progress = count > 0 ? Math.Min(100.0, sum / count) : 0.0;
                    Title = $"{Progress:F1}% Converting ({active} active)";

                    // Only replace console text with aggregate progress when raw FFmpeg
                    // console output isn't being displayed.
                    if (!ShowConsoleOutput)
                        ConsoleOutput = string.Join(Environment.NewLine, progressLines);
                }
                else
                {
                    Progress = Math.Min(100.0, pct);
                    Title = $"{Progress:F1}% Converting {_currentWorkIndex}/{WorkItems.Count}";
                }

                TimeElapsed = $"Processing {_currentWorkIndex}/{WorkItems.Count}:  {elapsed:hh\\:mm\\:ss}";
                EstimatedFileSize = estimatedSizeMb > 0
                    ? $"{estimatedSizeMb:F1} MB"
                    : string.Empty;
            });
        }

        private static string BuildFFmpegFailureMessage(WorkItem item, int exitCode, Queue<string> ffmpegLog)
        {
            string[] logLines;
            lock (ffmpegLog)
            {
                logLines = ffmpegLog.ToArray();
            }

            var errorTerms = new[]
            {
                "error",
                "failed",
                "could not",
                "does not support",
                "minimum required",
                "nothing was written",
                "invalid argument",
                "not implemented"
            };

            var relevantLines = logLines
                .Where(line => errorTerms.Any(term => line.Contains(term, StringComparison.OrdinalIgnoreCase)))
                .Distinct()
                .TakeLast(10)
                .ToList();

            if (relevantLines.Count == 0)
                relevantLines = logLines.TakeLast(10).ToList();

            var details = relevantLines.Count > 0
                ? Environment.NewLine + Environment.NewLine + string.Join(Environment.NewLine, relevantLines)
                : string.Empty;

            return $"FFmpeg failed while converting {item.InputDisplay}. Exit code: {exitCode}.{details}";
        }

        private static void TryDeleteFile(string path)
        {
            try
            {
                if (File.Exists(path))
                    File.Delete(path);
            }
            catch
            {
                // Preserve the original conversion error if a partial file cannot be removed.
            }
        }

        private Action<string> ConsoleDataReceived()
        {
            return line => Application.Current.Dispatcher.BeginInvoke(() =>
                ConsoleOutput += line + Environment.NewLine);
        }

        private void ScheduleEstimatedSizeRecalculation()
        {
            if (_isRecalculatingEstimatedSize)
                return;

            _isRecalculatingEstimatedSize = true;
            Application.Current?.Dispatcher?.BeginInvoke(() =>
            {
                ComputeEstimatedOutputSize();
                _isRecalculatingEstimatedSize = false;
            }, System.Windows.Threading.DispatcherPriority.Background);
        }

        private void OnAudioStreamChanged(object? sender, AudioStreamChange e)
        {
            if (_isApplyingBulkSettings)
                return;

            if (SelectedWorkItem?.AudioSettings == sender && HasMultipleSelection)
                CopyAudioSettingToSelection(e);

            SelectedWorkItem?.RefreshUnobservedProperties();
            ScheduleEstimatedSizeRecalculation();
        }

        private void CopyAudioSettingToSelection(AudioStreamChange change)
        {
            _isApplyingBulkSettings = true;
            try
            {
                foreach (WorkItem item in SelectedWorkItems)
                {
                    if (item == SelectedWorkItem)
                        continue;

                    AudioSettingsCopier.Copy(change, item.AudioSettings);
                    item.RefreshUnobservedProperties();
                }
            }
            finally
            {
                _isApplyingBulkSettings = false;
            }
        }

        private void OnVideoSettingsPropertyChanged(object? sender, System.ComponentModel.PropertyChangedEventArgs e)
        {
            if (_isApplyingBulkSettings)
                return;

            if (SelectedWorkItem?.VideoSettings == sender && HasMultipleSelection)
            {
                var settings = sender as WorkItemVideoSettings;
                if (settings is null) return;

                _isApplyingBulkSettings = true;
                try
                {
                    foreach (WorkItem item in SelectedWorkItems)
                    {
                        if (item == SelectedWorkItem)
                            continue;

                        switch (e.PropertyName)
                        {
                            case nameof(WorkItemVideoSettings.Codec):
                                item.VideoSettings.Codec = settings.Codec;
                                break;
                            case nameof(WorkItemVideoSettings.Bitrate):
                                item.VideoSettings.Bitrate = settings.Bitrate;
                                break;
                        }

                        item.RefreshUnobservedProperties();
                    }
                }
                finally
                {
                    _isApplyingBulkSettings = false;
                }
            }

            SelectedWorkItem?.RefreshUnobservedProperties();
            ScheduleEstimatedSizeRecalculation();
        }

        private void SelectedWorkItems_CollectionChanged(object? sender, System.Collections.Specialized.NotifyCollectionChangedEventArgs? e)
        {
            RaisePropertyChanged(nameof(HasMultipleSelection));

            if (HasMultipleSelection)
                MatchSelectedAudioStreams();

            RaisePropertyChanged(nameof(CanChooseAudioStreams));
        }

        private void MatchSelectedAudioStreams()
        {
            var selection = SelectedWorkItems.Cast<WorkItem>().ToList();

            // Matching needs the streams of every selected file, not only the focused one.
            foreach (var item in selection.Where(wi => wi.Status == WorkItemStatusEnum.Initializing))
                GetMediaInfo(item);

            _hasMatchingAudioStreams = AudioStreamMatcher.AllMatch(selection);

            if (!_hasMatchingAudioStreams)
                SelectFirstAudioStream(selection);

            ScheduleEstimatedSizeRecalculation();
        }

        private void SelectFirstAudioStream(IEnumerable<WorkItem> items)
        {
            // A bulk audio operation must be deterministic across files that may have
            // different audio streams. Always use the first audio stream.
            _isApplyingBulkSettings = true;
            try
            {
                foreach (var item in items)
                {
                    item.AudioSettings.KeepOnlyFirst();
                    item.RefreshUnobservedProperties();
                }
            }
            finally
            {
                _isApplyingBulkSettings = false;
            }
        }

        private void GetMediaInfo(WorkItem item)
        {
            if (item.Input is null)
                return;

            try
            {
                MouseCursor = Cursors.Wait;

                var mi = new MediaInfo();
                mi.Open(item.Input);
                mi.Option("Complete", "0");

                var streams = new List<AudioStream>();
                var audioCount = mi.Count_Get(StreamKind.Audio);
                for (short i = 0; i < audioCount; i++)
                {
                    //var format = mi.Get(StreamKind.Audio, i, "Format");
                    _ = int.TryParse(mi.Get(StreamKind.Audio, i, "BitRate"), out int bitrate);
                    _ = short.TryParse(mi.Get(StreamKind.Audio, i, "Channels"), out var channels);
                    _ = int.TryParse(mi.Get(StreamKind.Audio, i, "StreamSize"), out int size);

                    var bitrateInfo = bitrate == 0 ? "N/A" : $"{bitrate / 1000} kb/s";
                    var channelInfo = channels == 2 ? "stereo" : $"{channels} channels";
                    var language = mi.Get(StreamKind.Audio, i, "Language");
                    double sizeInMB = size / 1024 / 1024;
                    streams.Add(new AudioStream(i, Math.Round(sizeInMB, 2), bitrate, $"{language} | {bitrateInfo}, {channelInfo}", channels, language));
                }
                item.AudioSettings.SetStreams(streams);

                _ = int.TryParse(mi.Get(0, 0, "Duration"), out int duration);
                double durationInSeconds = duration / 1000;

                _ = double.TryParse(mi.Get(StreamKind.Video, 0, "StreamSize"), out double videoSize);
                _ = int.TryParse(mi.Get(StreamKind.Video, 0, "BitRate"), out int sourceVideoBitrate);
                double videoSizeInMB = videoSize / 1024 / 1024;

                item.VideoSettings.Size = Math.Round(videoSizeInMB, 2);
                item.VideoSettings.SourceBitrate = sourceVideoBitrate;
                item.Duration = (int)Math.Floor(durationInSeconds);
                item.EstimatedOutputFileSize = item.FileSize;
                item.MediaInfo = mi.Inform();
                item.Status = WorkItemStatusEnum.Loaded;
            }
            finally
            {
                MouseCursor = Cursors.Arrow;
            }
        }

        private async void FilterWorkItems(object? sender, WorkItemFilter e)
        {
            MouseCursor = Cursors.Wait;

            try
            {
                // Snapshot the collection before leaving the UI thread.
                var workItems = WorkItems.ToList();

                var filteredItems = await Task.Run(() =>
                {
                    return workItems.Where(wi =>
                    {
                        if (wi.Input is null)
                            return false;

                        int audioCount;
                        bool hasMultichannelAudio;
                        double videoBitrate;

                        if (wi.Status != WorkItemStatusEnum.Loaded)
                        {
                            var mi = new MediaInfo();
                            mi.Open(wi.Input);

                            audioCount = mi.Count_Get(StreamKind.Audio);

                            hasMultichannelAudio = Enumerable
                                .Range(0, audioCount)
                                .Any(i => int.TryParse(mi.Get(StreamKind.Audio, i, "Channels"), out var channels) && channels > 2);

                            double.TryParse(mi.Get(StreamKind.Video, 0, "BitRate"), out videoBitrate);
                        }
                        else
                        {
                            audioCount = wi.AudioSettings.Streams.Count;

                            hasMultichannelAudio = wi.AudioSettings.Streams
                                .Any(stream => stream.Channels > 2);

                            videoBitrate = wi.VideoSettings.SourceBitrate;
                        }

                        bool sizeMatch = e.SizeGreaterThan is null || wi.FileSize >= e.SizeGreaterThan;

                        bool vidBitrateMatch = e.VideoBitrateGreaterThan is null || videoBitrate / 1000 >= e.VideoBitrateGreaterThan;

                        bool audioMatch = !e.HasMultipleAudio || audioCount > 1;

                        bool multichannelMatch = !e.HasMultichannelAudio || hasMultichannelAudio;

                        return sizeMatch
                            && audioMatch
                            && multichannelMatch
                            && vidBitrateMatch;
                    }).ToList();
                });

                // We're back on the UI synchronization context here.
                WorkItems = new ObservableCollection<WorkItem>(filteredItems);
                ItemCount = (short)WorkItems.Count;
            }
            finally
            {
                MouseCursor = Cursors.Arrow;
            }
        }

        public void ComputeEstimatedOutputSize()
        {
            // Use SelectedWorkItems if available; otherwise fall back to SelectedWorkItem
            var itemsToProcess = (SelectedWorkItems?.Count ?? 0) > 0 ? SelectedWorkItems : (SelectedWorkItem != null ? new[] { SelectedWorkItem } : null);

            if (itemsToProcess == null)
                return;

            foreach (WorkItem item in itemsToProcess)
            {
                if (string.IsNullOrWhiteSpace(item?.Input))
                    continue;

                OutputSizeEstimator.Update(item);
            }
        }
    }
}
