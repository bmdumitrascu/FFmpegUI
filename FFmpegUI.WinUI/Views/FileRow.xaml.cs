using FFmpegUI.Models;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;

namespace FFmpegUI.WinUI.Views
{
    /// <summary>
    /// A file in the list: red when it failed, amber when it will be converted in parallel,
    /// with a check mark once it is done.
    /// </summary>
    public sealed partial class FileRow : UserControl
    {
        public static readonly DependencyProperty ItemProperty = DependencyProperty.Register(
            nameof(Item), typeof(WorkItem), typeof(FileRow), new PropertyMetadata(null));

        public static readonly DependencyProperty IsParallelAudioProperty = DependencyProperty.Register(
            nameof(IsParallelAudio), typeof(bool), typeof(FileRow), new PropertyMetadata(false));

        public WorkItem Item
        {
            get => (WorkItem)GetValue(ItemProperty);
            set => SetValue(ItemProperty, value);
        }

        public bool IsParallelAudio
        {
            get => (bool)GetValue(IsParallelAudioProperty);
            set => SetValue(IsParallelAudioProperty, value);
        }

        public FileRow()
        {
            InitializeComponent();
        }

        private bool IsFailed(WorkItemStatusEnum status)
        {
            return status == WorkItemStatusEnum.Failed;
        }

        private bool RunsInParallel(WorkItemStatusEnum status, bool keepVideo, bool keepAudio, bool isParallelAudio)
        {
            return isParallelAudio && keepVideo && !keepAudio && !IsFailed(status);
        }

        private Visibility IsProcessed(WorkItemStatusEnum status)
        {
            return status == WorkItemStatusEnum.Processed ? Visibility.Visible : Visibility.Collapsed;
        }
    }
}
