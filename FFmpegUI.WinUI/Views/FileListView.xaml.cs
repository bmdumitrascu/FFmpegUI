using FFmpegUI.Models;
using FFmpegUI.WinUI.ViewModels;
using Microsoft.UI.Input;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Input;
using System.Diagnostics;
using Windows.System;
using Windows.UI.Core;

namespace FFmpegUI.WinUI.Views
{
    public sealed partial class FileListView : UserControl
    {
        public MainViewModel ViewModel { get; set; } = null!;

        public FileListView()
        {
            InitializeComponent();
        }

        private void OnSelectionChanged(object sender, SelectionChangedEventArgs e)
        {
            ViewModel.Queue.SelectedItems = FileList.SelectedItems.Cast<WorkItem>().ToList();

            if (FileList.SelectedItem is { } selected)
                FileList.ScrollIntoView(selected);
        }

        private void OnKeyUp(object sender, KeyRoutedEventArgs e)
        {
            if (e.Key == VirtualKey.Delete)
                ViewModel.Queue.Remove(ViewModel.Queue.SelectedItems);
        }

        private void OnCharacterReceived(UIElement sender, CharacterReceivedRoutedEventArgs e)
        {
            if (char.IsLetterOrDigit(e.Character))
                ViewModel.Queue.SelectStartingWith(e.Character);
        }

        private void OnDoubleTapped(object sender, DoubleTappedRoutedEventArgs e)
        {
            if (ViewModel.Queue.Selected?.Input is not { } file)
                return;

            var start = IsShiftDown()
                ? new ProcessStartInfo("explorer.exe", $"/select,\"{file}\"")
                : new ProcessStartInfo(file);
            start.UseShellExecute = true;
            Process.Start(start);
        }

        private static bool IsShiftDown()
        {
            return InputKeyboardSource.GetKeyStateForCurrentThread(VirtualKey.Shift).HasFlag(CoreVirtualKeyStates.Down);
        }
    }
}
