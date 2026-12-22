using FFmpegUI.WinUI.ViewModels;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;

namespace FFmpegUI.WinUI.Views
{
    public sealed partial class ConsoleView : UserControl
    {
        public MainViewModel ViewModel { get; set; } = null!;

        public ConsoleView()
        {
            InitializeComponent();
        }

        // Follows the output during a run; media info is read from the top.
        private void OnTextSizeChanged(object sender, SizeChangedEventArgs e)
        {
            Scroller.ChangeView(null, ViewModel.Conversion.IsRunning ? e.NewSize.Height : 0, null, disableAnimation: true);
        }
    }
}
