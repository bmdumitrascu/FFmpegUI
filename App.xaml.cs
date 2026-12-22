using System.Configuration;
using System.Data;
using System.Windows;

namespace FFmpegUI
{
    /// <summary>
    /// Interaction logic for App.xaml
    /// </summary>
    public partial class App : Application
    {
        private void Application_Exit(object sender, ExitEventArgs e)
        {
            //AppProcess.Instance.Kill();
        }
    }
}
