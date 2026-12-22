using FFmpegUI.Models;

namespace FFmpegUI.WinUI.Media
{
    /// <summary>
    /// Finds the files that meet every condition of a filter.
    /// </summary>
    public static class WorkItemFilterMatcher
    {
        public static List<WorkItem> Match(IEnumerable<WorkItem> items, WorkItemFilter filter)
        {
            return items.Where(item => Matches(item, filter)).ToList();
        }

        private static bool Matches(WorkItem item, WorkItemFilter filter)
        {
            var traits = MediaTraits.Of(item);

            return (filter.SizeGreaterThan is null || item.FileSize >= filter.SizeGreaterThan)
                && (filter.VideoBitrateGreaterThan is null || traits.VideoBitrate / 1000 >= filter.VideoBitrateGreaterThan)
                && (!filter.HasMultipleAudio || traits.AudioCount > 1)
                && (!filter.HasMultichannelAudio || traits.HasMultichannelAudio);
        }
    }
}
