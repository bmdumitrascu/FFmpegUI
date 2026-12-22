using Microsoft.Win32.SafeHandles;

namespace MediaInfoLib
{
    /// <summary>
    /// Owns a native MediaInfo object and frees it, even when nobody disposes of it.
    /// </summary>
    internal sealed class MediaInfoHandle : SafeHandleZeroOrMinusOneIsInvalid
    {
        public MediaInfoHandle()
            : base(ownsHandle: true)
        {
        }

        protected override bool ReleaseHandle()
        {
            NativeMethods.MediaInfo_Delete(handle);
            return true;
        }
    }
}
