using System.Runtime.InteropServices;

namespace MediaInfoLib
{
    /// <summary>
    /// Reads what the native MediaInfo library reports about one media file.
    /// </summary>
    public sealed class MediaInfo : IDisposable
    {
        private readonly MediaInfoHandle _handle = NativeMethods.MediaInfo_New();

        /// <returns>Whether the file could be read.</returns>
        public bool Open(string fileName)
        {
            return NativeMethods.MediaInfo_Open(_handle, fileName) != 0;
        }

        public void Close()
        {
            NativeMethods.MediaInfo_Close(_handle);
        }

        /// <returns>The full report as text.</returns>
        public string Inform()
        {
            return Text(NativeMethods.MediaInfo_Inform(_handle, 0));
        }

        /// <returns>The value, or an empty string when the stream doesn't have it.</returns>
        public string Get(StreamKind kind, int streamNumber, string parameter)
        {
            return Text(NativeMethods.MediaInfo_Get(
                _handle, kind, streamNumber, parameter, NativeMethods.InfoText, NativeMethods.InfoName));
        }

        public string Option(string option, string value = "")
        {
            return Text(NativeMethods.MediaInfo_Option(_handle, option, value));
        }

        /// <returns>How many streams of a kind the file has.</returns>
        public int Count_Get(StreamKind kind)
        {
            return (int)NativeMethods.MediaInfo_Count_Get(_handle, kind, NativeMethods.AllStreams);
        }

        public void Dispose()
        {
            _handle.Dispose();
        }

        // The library keeps the text it returns, so it is copied and not freed.
        private static string Text(nint pointer)
        {
            return Marshal.PtrToStringUni(pointer) ?? "";
        }
    }
}
