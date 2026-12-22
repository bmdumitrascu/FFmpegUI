using System.Runtime.InteropServices;

namespace FFmpegUI.WinUI.Services
{
    /// <summary>
    /// Plays the standard Windows notification sound.
    /// </summary>
    public static class CompletionSound
    {
        private const uint Exclamation = 0x30;

        public static void Play()
        {
            MessageBeep(Exclamation);
        }

        [DllImport("user32.dll")]
        [return: MarshalAs(UnmanagedType.Bool)]
        private static extern bool MessageBeep(uint type);
    }
}
