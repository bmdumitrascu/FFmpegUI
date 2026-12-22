using FFmpegUI.Models;
using FFmpegUI.Mvvm;
using FFmpegUI.Mvvm.Commands;

namespace FFmpegUI.ViewModels
{
    public class FilterVM : BindableBase
    {
        private WorkItemFilter _currentFilter = new();
     
        public WorkItemFilter CurrentFilter
        {
            get => _currentFilter;
            set => SetProperty(ref _currentFilter, value);
        }

        public event EventHandler<WorkItemFilter>? ApplyFilter;

        private RelayCommand? _filterCommand;
        public RelayCommand FilterCommand => _filterCommand ??= new RelayCommand(OnFilter);

        private void OnFilter()
        {
            ApplyFilter?.Invoke(this, CurrentFilter);
        }
    }
}
