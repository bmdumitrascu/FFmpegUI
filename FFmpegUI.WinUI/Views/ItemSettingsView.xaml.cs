using FFmpegUI.WinUI.ViewModels;
using Microsoft.UI.Xaml.Controls;

namespace FFmpegUI.WinUI.Views
{
    public sealed partial class ItemSettingsView : UserControl
    {
        public MainViewModel ViewModel { get; set; } = null!;

        public ItemSettingsView()
        {
            InitializeComponent();
        }

        private bool Not(bool value) => !value;
    }
}
