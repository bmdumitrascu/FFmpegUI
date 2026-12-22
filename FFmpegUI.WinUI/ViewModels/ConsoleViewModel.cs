using FFmpegUI.Mvvm;

namespace FFmpegUI.WinUI.ViewModels
{
    /// <summary>
    /// The text panel: media info of the focused file, or what FFmpeg says.
    /// </summary>
    public sealed class ConsoleViewModel : BindableBase
    {
        private string _text = "";

        public string Text
        {
            get => _text;
            private set => SetProperty(ref _text, value);
        }

        public void Show(string? text)
        {
            Text = text ?? "";
        }

        public void AppendLine(string line)
        {
            Text += line + Environment.NewLine;
        }
    }
}
