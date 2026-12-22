using FFmpegUI.Models;
using FFmpegUI.Mvvm;
using FFmpegUI.WinUI.Media;
using System.Collections.ObjectModel;

namespace FFmpegUI.WinUI.ViewModels
{
    /// <summary>
    /// The list of files and what is selected in it.
    /// </summary>
    public sealed class WorkQueueViewModel : BindableBase
    {
        private WorkItem? _selected;
        private IReadOnlyList<WorkItem> _selectedItems = [];
        private bool _isFiltering;

        public ObservableCollection<WorkItem> Items { get; } = [];

        /// <summary>The focused file, whose settings are shown. Its media info is read on first use.</summary>
        public WorkItem? Selected
        {
            get => _selected;
            set
            {
                if (value is not null)
                    MediaInfoReader.EnsureLoaded(value);

                SetProperty(ref _selected, value);
            }
        }

        public IReadOnlyList<WorkItem> SelectedItems
        {
            get => _selectedItems;
            set => SetProperty(ref _selectedItems, value);
        }

        public bool IsFiltering
        {
            get => _isFiltering;
            private set => SetProperty(ref _isFiltering, value);
        }

        public bool IsEmpty => Items.Count == 0;

        public string CountText => Items.Count switch
        {
            0 => "",
            1 => "1 file",
            var count => $"{count} files"
        };

        public WorkQueueViewModel()
        {
            Items.CollectionChanged += (_, _) =>
            {
                RaisePropertyChanged(nameof(IsEmpty));
                RaisePropertyChanged(nameof(CountText));
            };
        }

        public void Add(IEnumerable<string> files)
        {
            foreach (var file in files)
            {
                if (Items.All(item => item.Input != file))
                    Items.Add(new WorkItem { Input = file });
            }
        }

        public void Remove(IReadOnlyList<WorkItem> items)
        {
            if (items.Count == 0)
                return;

            var previous = Math.Max(0, items.Min(Items.IndexOf) - 1);

            foreach (var item in items)
                Items.Remove(item);

            Selected = Items.ElementAtOrDefault(previous);
        }

        public void Clear()
        {
            Items.Clear();
            Selected = null;
        }

        public async Task FilterAsync(WorkItemFilter filter)
        {
            IsFiltering = true;
            try
            {
                var items = Items.ToList();
                var matching = await Task.Run(() => WorkItemFilterMatcher.Match(items, filter));

                foreach (var item in items.Except(matching))
                    Items.Remove(item);

                if (Selected is null || !Items.Contains(Selected))
                    Selected = Items.FirstOrDefault();
            }
            finally
            {
                IsFiltering = false;
            }
        }

        public void SelectStartingWith(char character)
        {
            var match = Items.FirstOrDefault(item =>
                item.InputDisplay!.StartsWith(character.ToString(), StringComparison.CurrentCultureIgnoreCase));

            if (match is not null)
                Selected = match;
        }
    }
}
