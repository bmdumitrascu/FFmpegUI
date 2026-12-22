using System.Runtime.InteropServices;

namespace MediaInfoLib
{
    /// <summary>
    /// The functions of MediaInfo.dll. It works in UTF-16 on Windows.
    /// </summary>
    internal static class NativeMethods
    {
        public const int InfoName = 0;
        public const int InfoText = 1;
        public const nint AllStreams = -1;

        private const string Library = "MediaInfo.dll";

        [DllImport(Library)]
        public static extern MediaInfoHandle MediaInfo_New();

        [DllImport(Library)]
        public static extern void MediaInfo_Delete(nint handle);

        [DllImport(Library, CharSet = CharSet.Unicode)]
        public static extern nint MediaInfo_Open(MediaInfoHandle handle, string fileName);

        [DllImport(Library)]
        public static extern void MediaInfo_Close(MediaInfoHandle handle);

        [DllImport(Library)]
        public static extern nint MediaInfo_Inform(MediaInfoHandle handle, nint reserved);

        [DllImport(Library, CharSet = CharSet.Unicode)]
        public static extern nint MediaInfo_Get(
            MediaInfoHandle handle, StreamKind kind, nint streamNumber, string parameter, int infoKind, int searchKind);

        [DllImport(Library, CharSet = CharSet.Unicode)]
        public static extern nint MediaInfo_Option(MediaInfoHandle handle, string option, string value);

        [DllImport(Library)]
        public static extern nint MediaInfo_Count_Get(MediaInfoHandle handle, StreamKind kind, nint streamNumber);
    }
}
