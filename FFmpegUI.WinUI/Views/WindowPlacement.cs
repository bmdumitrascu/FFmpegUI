using Microsoft.UI.Windowing;
using Microsoft.UI.Xaml;
using System.Runtime.InteropServices;
using Windows.Graphics;

namespace FFmpegUI.WinUI.Views
{
    /// <summary>
    /// Gives a window its icon, starting size and minimum size, in the middle of the screen.
    /// </summary>
    public static class WindowPlacement
    {
        private const int Width = 970;
        private const int Height = 860;
        private const double DefaultDpi = 96;

        public static void Apply(Window window)
        {
            var appWindow = window.AppWindow;
            appWindow.SetIcon(Path.Combine(AppContext.BaseDirectory, "Resources", "aac.ico"));

            // AppWindow works in physical pixels.
            var scale = GetDpiForWindow(WinRT.Interop.WindowNative.GetWindowHandle(window)) / DefaultDpi;
            var workArea = DisplayArea.GetFromWindowId(appWindow.Id, DisplayAreaFallback.Nearest).WorkArea;
            var width = Math.Min((int)(Width * scale), workArea.Width);
            var height = Math.Min((int)(Height * scale), workArea.Height);

            appWindow.MoveAndResize(new RectInt32(
                workArea.X + (workArea.Width - width) / 2,
                workArea.Y + (workArea.Height - height) / 2,
                width,
                height));

            if (appWindow.Presenter is OverlappedPresenter presenter)
                presenter.PreferredMinimumWidth = width;
        }

        [DllImport("user32.dll")]
        private static extern uint GetDpiForWindow(nint window);
    }
}
