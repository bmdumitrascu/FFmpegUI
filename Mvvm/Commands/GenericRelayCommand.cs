using System.ComponentModel;
using System.Linq.Expressions;
using System.Reflection;
using System.Windows.Input;

namespace FFmpegUI.Mvvm.Commands
{
    public class RelayCommand<T> : ICommand
    {
        private readonly Func<T?, bool>? _canExecute;
        private readonly Action<T?>? _execute;
        private readonly Func<T?, CancellationToken, Task>? _executeAsync;
        private CancellationTokenSource? _cts;
        private bool _isExecuting;

        public RelayCommand(Action<T?> execute, Func<T?, bool>? canExecute = null)
        {
            _execute = execute ?? throw new ArgumentNullException(nameof(execute));
            _canExecute = canExecute;
        }

        public RelayCommand(Func<T?, CancellationToken, Task> executeAsync, Func<T?, bool>? canExecute = null)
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

            return _canExecute?.Invoke((T?)parameter) ?? true;
        }

        public async void Execute(object? parameter)
        {
            if (!CanExecute(parameter))
                return;

            _cts = new CancellationTokenSource();

            try
            {
                _isExecuting = true;
                RaiseCanExecuteChanged();

                if (_execute != null)
                {
                    _execute((T?)parameter);
                }
                else if (_executeAsync != null)
                {
                    await _executeAsync((T?)parameter, _cts.Token);
                }
            }
            finally
            {
                _isExecuting = false;
                RaiseCanExecuteChanged();
            }
        }

        public void Cancel()
            => _cts?.Cancel();

        public void RaiseCanExecuteChanged()
            => _canExecuteChangedInternal?.Invoke(this, EventArgs.Empty);

        // ------------------------------------------------------------
        // ObservesProperty
        // ------------------------------------------------------------
        public RelayCommand<T> ObservesProperty<TProperty>(Expression<Func<TProperty>> propertyExpression)
        {
            var (source, propertyName) = GetSourceAndPropertyName(propertyExpression);
            source.PropertyChanged += (s, e) =>
            {
                if (e.PropertyName == propertyName)
                    RaiseCanExecuteChanged();
            };
            return this;
        }

        // ------------------------------------------------------------
        // ObservesCanExecute
        // ------------------------------------------------------------
        public RelayCommand<T> ObservesCanExecute(Expression<Func<bool>> canExecuteExpression)
        {
            var (source, propertyName) = GetSourceAndPropertyName(canExecuteExpression);
            source.PropertyChanged += (s, e) =>
            {
                if (e.PropertyName == propertyName)
                    RaiseCanExecuteChanged();
            };
            return this;
        }

        // ------------------------------------------------------------
        // Expression → (INPC instance, property name)
        // ------------------------------------------------------------
        private static (INotifyPropertyChanged Source, string PropertyName) GetSourceAndPropertyName(LambdaExpression expression)
        {
            if (expression.Body is not MemberExpression memberExpr)
                throw new ArgumentException("Expression must reference a property.", nameof(expression));

            if (memberExpr.Member is not PropertyInfo propInfo)
                throw new ArgumentException("Expression must reference a property.", nameof(expression));

            string propertyName = propInfo.Name;

            // Evaluate the instance part (handles closures, display classes, etc.)
            var instanceLambda = Expression.Lambda(memberExpr.Expression!);
            var instance = instanceLambda.Compile().DynamicInvoke();

            if (instance is not INotifyPropertyChanged inpc)
                throw new ArgumentException("Target object must implement INotifyPropertyChanged.", nameof(expression));

            return (inpc, propertyName);
        }
    }

}