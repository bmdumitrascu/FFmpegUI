using FFmpegUI.Conversion;
using FFmpegUI.Models;
using FFmpegUI.WinUI.Media;
using FFmpegUI.WinUI.Services;

namespace FFmpegUI.WinUI.Conversion
{
    /// <summary>
    /// Converts one file, from the overwrite question to replacing the original.
    /// </summary>
    public sealed class ItemConverter
    {
        private readonly ConversionOptions _options;
        private readonly IConversionObserver _observer;
        private readonly IDialogService _dialogs;
        private readonly ConversionPauser _pauser;
        private readonly FFmpegRunner _ffmpeg;
        private readonly LoudnessAnalyzer _loudnessAnalyzer;

        public ItemConverter(
            ConversionOptions options,
            IConversionObserver observer,
            IDialogService dialogs,
            ConversionPauser pauser)
        {
            _options = options;
            _observer = observer;
            _dialogs = dialogs;
            _pauser = pauser;
            _ffmpeg = new FFmpegRunner(pauser);
            _loudnessAnalyzer = new LoudnessAnalyzer(observer, _ffmpeg);
        }

        /// <returns>What it took and saved, or null when the user chose to keep the existing output file.</returns>
        public async Task<ItemResult?> ConvertAsync(WorkItem item, CancellationToken cancellation)
        {
            MediaInfoReader.EnsureLoaded(item);
            item.Status = WorkItemStatusEnum.Loaded;
            _observer.ItemStarted(item);

            var outputFile = Path.Combine(Path.GetDirectoryName(item.Output)!, item.OutputDisplay!);
            if (!await ClearOutputAsync(item, outputFile))
                return null;

            var startedAt = _pauser.ActiveTime;
            await EncodeOrCleanUpAsync(item, outputFile, startedAt, cancellation);
            var elapsed = _pauser.ActiveTime - startedAt;

            item.OutputFileSize = Math.Round(new FileInfo(outputFile).Length / (1024.0 * 1024.0), 2);

            var result = new ItemResult(elapsed, item.FileSize - item.OutputFileSize);

            if (_options.DeleteOriginal)
                ReplaceOriginal(item, outputFile);

            return result;
        }

        private static void ReplaceOriginal(WorkItem item, string outputFile)
        {
            item.Input = OriginalReplacer.Replace(item.Input!, outputFile);
            item.FileSize = item.OutputFileSize;

            // The new file can have other streams, so it is read again, but the item stays a finished one.
            item.Status = WorkItemStatusEnum.Initializing;
            MediaInfoReader.EnsureLoaded(item);
            item.Status = WorkItemStatusEnum.Processed;
        }

        private async Task<bool> ClearOutputAsync(WorkItem item, string outputFile)
        {
            // Overwriting would delete the input before it is read.
            if (string.Equals(outputFile, item.Input, StringComparison.OrdinalIgnoreCase))
                throw new InvalidOperationException($"{item.OutputDisplay} is the input file. Choose another output name.");

            if (!File.Exists(outputFile))
                return true;

            if (!await _dialogs.ConfirmAsync("File exists", $"{item.OutputDisplay} already exists. Do you wish to overwrite?"))
                return false;

            File.Delete(outputFile);
            return true;
        }

        private async Task EncodeOrCleanUpAsync(WorkItem item, string outputFile, TimeSpan startedAt, CancellationToken cancellation)
        {
            item.Status = WorkItemStatusEnum.Processing;
            try
            {
                await EncodeAsync(item, outputFile, startedAt, cancellation);
                item.Status = WorkItemStatusEnum.Processed;
            }
            catch (Exception ex)
            {
                item.Status = ex is OperationCanceledException ? WorkItemStatusEnum.Loaded : WorkItemStatusEnum.Failed;
                TryDelete(outputFile);
                throw;
            }
        }

        private async Task EncodeAsync(WorkItem item, string outputFile, TimeSpan startedAt, CancellationToken cancellation)
        {
            var gainsDb = await MeasureGainsAsync(item, cancellation);
            var arguments = EncodeArgumentsBuilder.Build(new EncodeRequest(item, outputFile, gainsDb, _options.ShowConsoleOutput));
            var log = new FFmpegLog();
            var exitCode = await _ffmpeg.RunAsync(
                item, arguments, OutputReader(item, log, startedAt), _observer.LogReceived, cancellation);

            if (exitCode != 0)
                throw new InvalidOperationException(
                    $"FFmpeg failed while converting {item.InputDisplay}. Exit code: {exitCode}." +
                    Environment.NewLine + Environment.NewLine + log.DescribeFailure());

            if (!File.Exists(outputFile) || new FileInfo(outputFile).Length == 0)
                throw new InvalidOperationException($"FFmpeg did not produce a valid output file for {item.InputDisplay}.");
        }

        private async Task<Dictionary<AudioStream, double>> MeasureGainsAsync(WorkItem item, CancellationToken cancellation)
        {
            var gainsDb = new Dictionary<AudioStream, double>();

            foreach (var stream in item.AudioSettings.Streams.Where(stream => stream.NeedsNormalization))
                gainsDb[stream] = (await _loudnessAnalyzer.AnalyzeAsync(item, stream, cancellation)).GainDb;

            return gainsDb;
        }

        private Action<string> OutputReader(WorkItem item, FFmpegLog log, TimeSpan startedAt)
        {
            var parser = new FFmpegProgressParser(item.Duration);

            return line =>
            {
                switch (parser.Read(line))
                {
                    case FFmpegLineKind.ProgressReport:
                        _observer.ConversionProgressed(item, parser.Percent, _pauser.ActiveTime - startedAt);
                        break;
                    case FFmpegLineKind.Log:
                        log.Add(line);
                        _observer.LogReceived(line);
                        break;
                }
            };
        }

        private static void TryDelete(string path)
        {
            try
            {
                File.Delete(path);
            }
            catch (Exception ex) when (ex is IOException or UnauthorizedAccessException)
            {
                // The conversion error matters more than a partial file that can't be removed.
            }
        }
    }
}
