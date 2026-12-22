using FFmpegUI.Models;

namespace FFmpegUI.WinUI.Conversion
{
    /// <summary>
    /// Decides the order in which files are converted, and which run at the same time.
    /// </summary>
    public sealed class ConversionRunner
    {
        private readonly IReadOnlyCollection<WorkItem> _items;
        private readonly ConversionOptions _options;
        private readonly ItemConverter _converter;
        private readonly List<ItemResult> _results = [];

        public ConversionRunner(IReadOnlyCollection<WorkItem> items, ConversionOptions options, ItemConverter converter)
        {
            _items = items;
            _options = options;
            _converter = converter;
        }

        /// <returns>What was done, or null when the user stopped at an existing output file.</returns>
        public async Task<ConversionSummary?> RunAsync(CancellationToken cancellation)
        {
            _results.Clear();

            var finished = _options.IsParallelAudio
                ? await RunParallelAsync(cancellation)
                : await RunInOrderAsync(_ => true, cancellation);

            return finished ? Summarize() : null;
        }

        // Audio-only conversions run side by side; the ones that encode video follow one by one.
        private async Task<bool> RunParallelAsync(CancellationToken cancellation)
        {
            using var slots = new SemaphoreSlim(Math.Max(1, Environment.ProcessorCount / 2));

            var audioOnly = _items.Where(item => item.KeepVideo && !item.KeepAudio).ToList();
            await Task.WhenAll(audioOnly.Select(item => ConvertInSlotAsync(item, slots, cancellation)));

            return await RunInOrderAsync(item => !item.KeepVideo, cancellation);
        }

        private async Task ConvertInSlotAsync(WorkItem item, SemaphoreSlim slots, CancellationToken cancellation)
        {
            await slots.WaitAsync(cancellation);
            try
            {
                await ConvertAsync(item, cancellation);
            }
            finally
            {
                slots.Release();
            }
        }

        // Looks the next file up each time, so files added or removed during the run count.
        private async Task<bool> RunInOrderAsync(Func<WorkItem, bool> isIncluded, CancellationToken cancellation)
        {
            var attempted = new HashSet<WorkItem>();

            while (_items.FirstOrDefault(item => isIncluded(item) && !attempted.Contains(item)) is { } next)
            {
                attempted.Add(next);
                if (!await ConvertAsync(next, cancellation))
                    return false;
            }

            return true;
        }

        private async Task<bool> ConvertAsync(WorkItem item, CancellationToken cancellation)
        {
            if (await _converter.ConvertAsync(item, cancellation) is not { } result)
                return false;

            _results.Add(result);
            return true;
        }

        private ConversionSummary Summarize()
        {
            return new ConversionSummary(
                _results.Count,
                _results.Aggregate(TimeSpan.Zero, (total, result) => total + result.Elapsed),
                _results.Sum(result => result.SavedMegabytes));
        }
    }
}
