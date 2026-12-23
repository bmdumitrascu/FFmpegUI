using FFmpegUI.BulkEdit;
using FFmpegUI.Media;
using FFmpegUI.Models;
using FFmpegUI.Mvvm;
using FFmpegUI.WinUI.Media;
using FFmpegUI.WinUI.ViewModels;
using System.ComponentModel;

namespace FFmpegUI.WinUI.BulkEdit
{
    /// <summary>
    /// Applies each settings change made to the focused file to all the selected files.
    /// </summary>
    public sealed class BulkSettingsEditor : BindableBase
    {
        private readonly WorkQueueViewModel _queue;
        private WorkItem? _source;
        private bool _isApplying;
        private bool _streamsMatch;

        // A stream choice can be shared only by files whose audio streams match.
        public bool CanChooseAudioStreams => !HasMultipleSelection || _streamsMatch;

        private bool HasMultipleSelection => _queue.SelectedItems.Count > 1;

        public BulkSettingsEditor(WorkQueueViewModel queue)
        {
            _queue = queue;
            _queue.PropertyChanged += OnQueueChanged;
        }

        private void OnQueueChanged(object? sender, PropertyChangedEventArgs e)
        {
            switch (e.PropertyName)
            {
                case nameof(WorkQueueViewModel.Selected):
                    ListenTo(_queue.Selected);
                    break;
                case nameof(WorkQueueViewModel.SelectedItems):
                    MatchAudioStreams();
                    break;
            }
        }

        private void ListenTo(WorkItem? source)
        {
            if (_source is not null)
            {
                _source.AudioSettings.StreamChanged -= OnAudioChanged;
                _source.VideoSettings.PropertyChanged -= OnVideoChanged;
            }

            _source = source;

            if (_source is not null)
            {
                _source.AudioSettings.StreamChanged += OnAudioChanged;
                _source.VideoSettings.PropertyChanged += OnVideoChanged;
            }
        }

        private void OnAudioChanged(object? sender, AudioStreamChange e)
        {
            var streamsMatch = CanChooseAudioStreams;
            Apply(item => AudioSettingsCopier.Copy(e, item.AudioSettings, streamsMatch));
        }

        private void OnVideoChanged(object? sender, PropertyChangedEventArgs e)
        {
            Apply(item => VideoSettingsCopier.Copy(_source!.VideoSettings, item.VideoSettings, e.PropertyName));
        }

        private void Apply(Action<WorkItem> copy)
        {
            if (_isApplying || _source is null)
                return;

            ChangeAll(_queue.SelectedItems, copy);
            Refresh(_source);
        }

        private void MatchAudioStreams()
        {
            if (HasMultipleSelection)
            {
                // Matching needs the streams of every selected file, not only the focused one.
                foreach (var item in _queue.SelectedItems)
                    MediaInfoReader.EnsureLoaded(item);

                _streamsMatch = AudioStreamMatcher.AllMatch(_queue.SelectedItems);

                // Files with different streams can only share how their kept streams are encoded.
                if (!_streamsMatch)
                {
                    foreach (var item in _queue.SelectedItems)
                        item.AudioSettings.SelectKept();
                }
            }

            RaisePropertyChanged(nameof(CanChooseAudioStreams));
        }

        private void ChangeAll(IReadOnlyList<WorkItem> items, Action<WorkItem> change)
        {
            _isApplying = true;
            try
            {
                foreach (var item in items)
                {
                    change(item);
                    Refresh(item);
                }
            }
            finally
            {
                _isApplying = false;
            }
        }

        private static void Refresh(WorkItem item)
        {
            item.RefreshUnobservedProperties();
            OutputSizeEstimator.Update(item);
        }
    }
}
