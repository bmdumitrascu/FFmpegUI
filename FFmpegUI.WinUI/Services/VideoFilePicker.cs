using Microsoft.UI;
using Microsoft.Windows.Storage.Pickers;

namespace FFmpegUI.WinUI.Services
{
    /// <summary>
    /// Asks the user for video files.
    /// </summary>
    public sealed class VideoFilePicker
    {
        private readonly WindowId _windowId;

        public VideoFilePicker(WindowId windowId)
        {
            _windowId = windowId;
        }

        public async Task<IReadOnlyList<string>> PickAsync()
        {
            var picker = new FileOpenPicker(_windowId)
            {
                SuggestedStartLocation = PickerLocationId.VideosLibrary
            };
            picker.FileTypeFilter.Add(".mkv");
            picker.FileTypeFilter.Add(".mp4");

            var files = await picker.PickMultipleFilesAsync();
            return files.Select(file => file.Path).ToList();
        }
    }
}
