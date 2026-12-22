using FFmpegUI.WinUI.ViewModels;
using Microsoft.UI.Xaml.Controls;

namespace FFmpegUI.WinUI.Views
{
    public sealed partial class OptionsView : UserControl
    {
        public MainViewModel ViewModel { get; set; } = null!;

        public OptionsView()
        {
            InitializeComponent();
        }

        private bool Not(bool value)
        {
            return !value;
        }
    }
}
