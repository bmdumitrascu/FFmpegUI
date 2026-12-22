using System.Collections;
using System.Collections.ObjectModel;
using System.Windows;
using System.Windows.Controls;

namespace FFmpegUI.Behaviors
{
    public static class ListBoxSelectedItemsBehavior
    {
        public static IList GetSelectedItems(DependencyObject obj)
        {
            return (IList)obj.GetValue(SelectedItemsProperty);
        }

        public static void SetSelectedItems(DependencyObject obj, IList value)
        {
            obj.SetValue(SelectedItemsProperty, value);
        }

        public static readonly DependencyProperty SelectedItemsProperty =
            DependencyProperty.RegisterAttached(
                "SelectedItems",
                typeof(IList),
                typeof(ListBoxSelectedItemsBehavior),
                new PropertyMetadata(null, OnSelectedItemsChanged));

        private static void OnSelectedItemsChanged(DependencyObject d, DependencyPropertyChangedEventArgs e)
        {
            if (d is ListBox listBox)
            {
                listBox.SelectionChanged -= ListBox_SelectionChanged;
                listBox.SelectionChanged += ListBox_SelectionChanged;

                // Initial sync
                if (e.NewValue != null)
                {
                    SyncSelectedItems(listBox, (IList)e.NewValue);
                }
            }
        }

        private static void ListBox_SelectionChanged(object sender, SelectionChangedEventArgs e)
        {
            var listBox = (ListBox)sender;
            var selectedItemsProperty = GetSelectedItems(listBox);

            if (selectedItemsProperty != null)
            {
                SyncSelectedItems(listBox, selectedItemsProperty);
            }
        }

        private static void SyncSelectedItems(ListBox listBox, IList targetCollection)
        {
            // Clear the target collection
            targetCollection.Clear();

            // Copy all selected items from ListBox to the target collection
            foreach (var item in listBox.SelectedItems)
            {
                targetCollection.Add(item);
            }
        }
    }
}
