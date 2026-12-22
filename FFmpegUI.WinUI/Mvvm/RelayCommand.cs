using System.Windows.Input;

namespace FFmpegUI.WinUI.Mvvm
{
    /// <summary>
    /// A command that is disabled while it runs. WinUI has no CommandManager, so the owner calls
    /// <see cref="RaiseCanExecuteChanged"/> when something its condition depends on changes.
    /// </summary>
    public sealed class RelayCommand : ICommand
    {
        private readonly Func<Task> _execute;
        private readonly Func<bool>? _canExecute;
        private bool _isExecuting;

        public event EventHandler? CanExecuteChanged;

        public RelayCommand(Func<Task> execute, Func<bool>? canExecute = null)
        {
            _execute = execute;
            _canExecute = canExecute;
        }

        public RelayCommand(Action execute, Func<bool>? canExecute = null)
            : this(() => { execute(); return Task.CompletedTask; }, canExecute)
        {
        }

        public bool CanExecute(object? parameter)
        {
            return !_isExecuting && (_canExecute?.Invoke() ?? true);
        }

        public async void Execute(object? parameter)
        {
            if (!CanExecute(parameter))
                return;

            SetExecuting(true);
            try
            {
                await _execute();
            }
            finally
            {
                SetExecuting(false);
            }
        }

        public void RaiseCanExecuteChanged()
        {
            CanExecuteChanged?.Invoke(this, EventArgs.Empty);
        }

        private void SetExecuting(bool isExecuting)
        {
            _isExecuting = isExecuting;
            RaiseCanExecuteChanged();
        }
    }
}
