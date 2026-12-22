using FFmpegUI.WinUI.ViewModels;
using Microsoft.UI.Xaml.Controls;

namespace FFmpegUI.WinUI.Views
{
    public sealed partial class ConversionProgressView : UserControl
    {
        public MainViewModel ViewModel { get; set; } = null!;

        public ConversionProgressView()
        {
            InitializeComponent();
        }
    }
}
