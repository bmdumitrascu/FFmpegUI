using System.ComponentModel;
using System.Linq.Expressions;
using System.Reflection;
using System.Windows.Input;

namespace FFmpegUI.Mvvm.Commands
{
    public class RelayCommand : ICommand
    {
        private readonly Func<bool>? _canExecute;
        private readonly Action? _execute;
        private readonly Func<Task>? _executeAsync;
        private bool _isExecuting;

        public RelayCommand(Action execute, Func<bool>? canExecute = null)
        {
            _execute = execute ?? throw new ArgumentNullException(nameof(execute));
            _canExecute = canExecute;
        }

        public RelayCommand(Func<Task> executeAsync, Func<bool>? canExecute = null)
        {
            _executeAsync = executeAsync ?? throw new ArgumentNullException(nameof(executeAsync));
            _canExecute = canExecute;
        }

        private event EventHandler? _canExecuteChangedInternal;

        public event EventHandler? CanExecuteChanged
        {
            add
            {
                _canExecuteChangedInternal += value;
                CommandManager.RequerySuggested += value;
            }
            remove
            {
                _canExecuteChangedInternal -= value;
                CommandManager.RequerySuggested -= value;
            }
        }

        public bool CanExecute(object? parameter)
        {
            if (_isExecuting)
                return false;

            return _canExecute?.Invoke() ?? true;
        }

        public async void Execute(object? parameter)
        {
            if (!CanExecute(parameter))
                return;

            try
            {
                _isExecuting = true;
                RaiseCanExecuteChanged();

                if (_execute != null)
                    _execute();
                else if (_executeAsync != null)
                    await _executeAsync();
            }
            finally
            {
                _isExecuting = false;
                RaiseCanExecuteChanged();
            }
        }

        public void RaiseCanExecuteChanged()
            => _canExecuteChangedInternal?.Invoke(this, EventArgs.Empty);

        // -------------------------
        // ObservesProperty
        // -------------------------
        public RelayCommand ObservesProperty<TProperty>(Expression<Func<TProperty>> propertyExpression)
        {
            var (source, propertyName) = GetSourceAndPropertyName(propertyExpression);
            source.PropertyChanged += (s, e) =>
            {
                if (e.PropertyName == propertyName)
                    RaiseCanExecuteChanged();
            };
            return this;
        }

        // -------------------------
        // ObservesCanExecute
        // -------------------------
        public RelayCommand ObservesCanExecute(Expression<Func<bool>> canExecuteExpression)
        {
            var (source, propertyName) = GetSourceAndPropertyName(canExecuteExpression);
            source.PropertyChanged += (s, e) =>
            {
                if (e.PropertyName == propertyName)
                    RaiseCanExecuteChanged();
            };
            return this;
        }

        private static (INotifyPropertyChanged Source, string PropertyName) GetSourceAndPropertyName(LambdaExpression expression)
        {
            if (expression.Body is not MemberExpression memberExpr)
                throw new ArgumentException("Expression must reference a property.", nameof(expression));

            if (memberExpr.Member is not PropertyInfo propInfo)
                throw new ArgumentException("Expression must reference a property.", nameof(expression));

            string propertyName = propInfo.Name;

            // Evaluate the instance part (handles closures, etc.)
            var instanceLambda = Expression.Lambda(memberExpr.Expression!);
            var instance = instanceLambda.Compile().DynamicInvoke();

            if (instance is not INotifyPropertyChanged inpc)
                throw new ArgumentException("Target object must implement INotifyPropertyChanged.", nameof(expression));

            return (inpc, propertyName);
        }
    }
}