using FFmpegUI.Models;
using Microsoft.UI.Xaml.Controls;

namespace FFmpegUI.WinUI.Views
{
    public sealed partial class FilterDialog : ContentDialog
    {
        public FilterDialog()
        {
            InitializeComponent();
        }

        public WorkItemFilter CreateFilter()
        {
            return new WorkItemFilter
            {
                SizeGreaterThan = NumberIn(SizeBox),
                VideoBitrateGreaterThan = NumberIn(VideoBitrateBox),
                HasMultipleAudio = MultipleAudioBox.IsChecked == true,
                HasMultichannelAudio = MultichannelAudioBox.IsChecked == true
            };
        }

        // An empty NumberBox holds NaN.
        private static double? NumberIn(NumberBox box)
        {
            return double.IsNaN(box.Value) ? null : box.Value;
        }
    }
}
