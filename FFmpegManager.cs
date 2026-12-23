using System.Diagnostics;
using System.IO;
using System.IO.Compression;
using System.Net.Http;
using System.Security.Cryptography;

namespace FFmpegUI
{
    public readonly record struct FFmpegInstallProgress(string Status, double? Percent);

    public static class FFmpegManager
    {
        private const string DownloadUrl = "https://www.gyan.dev/ffmpeg/builds/ffmpeg-release-essentials.zip";
        private const string ChecksumUrl = "https://www.gyan.dev/ffmpeg/builds/ffmpeg-release-essentials.zip.sha256";
        private static readonly HttpClient HttpClient = new()
        {
            Timeout = TimeSpan.FromMinutes(30)
        };

        private static readonly string InstallDirectory = Path.Combine(
            Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),
            "FFmpegUI",
            "ffmpeg");

        // Not AppContext.BaseDirectory, which is a temporary folder when the app is a single exe.
        private static readonly string AppDirectory = Path.GetDirectoryName(Environment.ProcessPath)!;

        public static string FFmpegPath { get; private set; } = "ffmpeg";
        public static string FFprobePath { get; private set; } = "ffprobe";

        public static async Task<bool> IsAvailableAsync()
        {
            var ffmpeg = await ResolveExecutableAsync("ffmpeg.exe");
            if (ffmpeg is null)
                return false;

            var ffprobe = await ResolveExecutableAsync("ffprobe.exe");

            FFmpegPath = ffmpeg;
            FFprobePath = ffprobe ?? "ffprobe";
            return true;
        }

        public static async Task DownloadAndInstallAsync(IProgress<FFmpegInstallProgress>? progress = null)
        {
            Directory.CreateDirectory(InstallDirectory);

            var tempRoot = Path.Combine(Path.GetTempPath(), "FFmpegUI", Guid.NewGuid().ToString("N"));
            var zipPath = Path.Combine(tempRoot, "ffmpeg.zip");
            var extractPath = Path.Combine(tempRoot, "extract");
            Directory.CreateDirectory(tempRoot);

            try
            {
                progress?.Report(new FFmpegInstallProgress("Downloading FFmpeg...", 0));

                var checksumText = await HttpClient.GetStringAsync(ChecksumUrl);
                var expectedChecksum = checksumText.Split([' ', '\r', '\n', '\t'], StringSplitOptions.RemoveEmptyEntries)[0];

                using (var response = await HttpClient.GetAsync(DownloadUrl, HttpCompletionOption.ResponseHeadersRead))
                {
                    response.EnsureSuccessStatusCode();
                    var totalBytes = response.Content.Headers.ContentLength;

                    await using var input = await response.Content.ReadAsStreamAsync();
                    await using var output = new FileStream(zipPath, FileMode.Create, FileAccess.Write, FileShare.None, 1024 * 128, useAsync: true);

                    var buffer = new byte[1024 * 128];
                    long totalRead = 0;
                    int read;
                    while ((read = await input.ReadAsync(buffer)) > 0)
                    {
                        await output.WriteAsync(buffer.AsMemory(0, read));
                        totalRead += read;

                        double? percent = totalBytes is > 0
                            ? totalRead * 100d / totalBytes.Value
                            : null;
                        progress?.Report(new FFmpegInstallProgress("Downloading FFmpeg...", percent));
                    }
                }

                progress?.Report(new FFmpegInstallProgress("Verifying download...", null));
                await using (var stream = File.OpenRead(zipPath))
                {
                    var actualHash = Convert.ToHexString(await SHA256.HashDataAsync(stream)).ToLowerInvariant();
                    if (!actualHash.Equals(expectedChecksum, StringComparison.OrdinalIgnoreCase))
                        throw new InvalidDataException("The downloaded FFmpeg archive failed checksum verification.");
                }

                progress?.Report(new FFmpegInstallProgress("Installing FFmpeg...", null));
                await Task.Run(() => ZipFile.ExtractToDirectory(zipPath, extractPath, overwriteFiles: true));

                var ffmpegExe = Directory.EnumerateFiles(extractPath, "ffmpeg.exe", SearchOption.AllDirectories).FirstOrDefault();
                var ffprobeExe = Directory.EnumerateFiles(extractPath, "ffprobe.exe", SearchOption.AllDirectories).FirstOrDefault();
                if (ffmpegExe is null || ffprobeExe is null)
                    throw new InvalidDataException("The FFmpeg archive did not contain ffmpeg.exe and ffprobe.exe.");

                var sourceBin = Path.GetDirectoryName(ffmpegExe)!;
                await Task.Run(() => CopyDirectoryContents(sourceBin, InstallDirectory));

                FFmpegPath = Path.Combine(InstallDirectory, "ffmpeg.exe");
                FFprobePath = Path.Combine(InstallDirectory, "ffprobe.exe");

                if (!await CanRunAsync(FFmpegPath) || !await CanRunAsync(FFprobePath))
                    throw new InvalidOperationException("FFmpeg was downloaded, but the installed executables could not be started.");

                progress?.Report(new FFmpegInstallProgress("FFmpeg installed.", 100));
            }
            finally
            {
                try
                {
                    if (Directory.Exists(tempRoot))
                        Directory.Delete(tempRoot, recursive: true);
                }
                catch
                {
                    // Temporary files are safe to leave behind if another process has them open.
                }
            }
        }

        private static async Task<string?> ResolveExecutableAsync(string executableName)
        {
            var candidates = new[]
            {
                Path.Combine(InstallDirectory, executableName),
                Path.Combine(AppDirectory, executableName),
                Path.Combine(AppDirectory, "ffmpeg", executableName),
                Path.Combine(AppDirectory, "ffmpeg", "bin", executableName)
            };

            foreach (var candidate in candidates)
            {
                if (!File.Exists(candidate))
                    continue;

                if (await CanRunAsync(candidate))
                    return Path.GetFullPath(candidate);
            }

            // Resolve PATH explicitly so FFmpegPath contains the actual executable.
            var path = Environment.GetEnvironmentVariable("PATH");

            if (!string.IsNullOrWhiteSpace(path))
            {
                foreach (var directory in path.Split(
                             Path.PathSeparator,
                             StringSplitOptions.RemoveEmptyEntries))
                {
                    try
                    {
                        var candidate = Path.Combine(
                            directory.Trim().Trim('"'),
                            executableName);

                        if (File.Exists(candidate) &&
                            await CanRunAsync(candidate))
                        {
                            return Path.GetFullPath(candidate);
                        }
                    }
                    catch
                    {
                        // Ignore invalid PATH entries.
                    }
                }
            }

            return null;
        }

        private static async Task<bool> CanRunAsync(string executable)
        {
            try
            {
                using var process = new Process
                {
                    StartInfo = new ProcessStartInfo
                    {
                        FileName = executable,
                        Arguments = "-version",
                        UseShellExecute = false,
                        RedirectStandardOutput = true,
                        RedirectStandardError = true,
                        CreateNoWindow = true
                    }
                };

                if (!process.Start())
                    return false;

                using var timeout = new CancellationTokenSource(TimeSpan.FromSeconds(5));
                await process.WaitForExitAsync(timeout.Token);
                return process.ExitCode == 0;
            }
            catch
            {
                return false;
            }
        }

        private static void CopyDirectoryContents(string sourceDirectory, string destinationDirectory)
        {
            Directory.CreateDirectory(destinationDirectory);

            foreach (var file in Directory.EnumerateFiles(sourceDirectory))
            {
                var destination = Path.Combine(destinationDirectory, Path.GetFileName(file));
                File.Copy(file, destination, overwrite: true);
            }

            foreach (var directory in Directory.EnumerateDirectories(sourceDirectory))
            {
                var destination = Path.Combine(destinationDirectory, Path.GetFileName(directory));
                CopyDirectoryContents(directory, destination);
            }
        }
    }
}
