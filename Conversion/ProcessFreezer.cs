using System.Diagnostics;
using System.Runtime.InteropServices;

namespace FFmpegUI.Conversion
{
    /// <summary>
    /// Stops all threads of a process where they are, and lets them go on. A process that has
    /// just ended is left alone.
    /// </summary>
    public static class ProcessFreezer
    {
        public static void Freeze(Process process)
        {
            _ = NtSuspendProcess(process.SafeHandle);
        }

        public static void Unfreeze(Process process)
        {
            _ = NtResumeProcess(process.SafeHandle);
        }

        [DllImport("ntdll.dll")]
        private static extern int NtSuspendProcess(SafeHandle process);

        [DllImport("ntdll.dll")]
        private static extern int NtResumeProcess(SafeHandle process);
    }
}
