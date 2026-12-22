using FFmpegUI.Models;
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Linq;
using System.Text;
using System.Text.RegularExpressions;
using System.Threading.Tasks;
using System.Windows;

namespace FFmpegUI
{
    public static class Worker
    {
        public static EventHandler<string>? ConsoleOutputChanged;
        public static async Task<int> RunFFmpeg(WorkItem item, string args, DataReceivedEventHandler errHandler, DataReceivedEventHandler? dataHandler, bool probe = false)
        {
            if (item is null)
                throw new ArgumentNullException(nameof(item));

            var command = probe ? FFmpegManager.FFprobePath : FFmpegManager.FFmpegPath;

            if (!probe)
                ConsoleOutputChanged?.Invoke(null, string.Empty);

            return await RunProcess(item, command, args, dataHandler, errHandler);
        }

        private static async Task<int> RunProcess(WorkItem item, string command, string args, DataReceivedEventHandler? dataHandler, DataReceivedEventHandler? errHandler)
        {
            try
            {
                return await item.Process.Initialize(command, args, dataHandler, errHandler).StartAsync();
            }
            catch (OperationCanceledException)
            {
                ConsoleOutputChanged?.Invoke(null, "Operation cancelled." + Environment.NewLine);
                throw;
            }
            catch (Exception)
            {
                // Let the conversion pipeline handle the failure. Swallowing this exception
                // would make the item appear to have converted successfully.
                throw;
            }
        }
    }
}
