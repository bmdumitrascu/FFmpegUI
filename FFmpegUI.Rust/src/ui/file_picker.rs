//! Asks the user for video files.

use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use std::path::PathBuf;

use windows::Win32::Foundation::HWND;
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance, CoTaskMemFree};
use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
use windows::Win32::UI::Shell::{
    FOLDERID_Videos, FOS_ALLOWMULTISELECT, FOS_FORCEFILESYSTEM, FileOpenDialog, IFileOpenDialog,
    IShellItem, KF_FLAG_DEFAULT, SHGetKnownFolderItem, SIGDN_FILESYSPATH,
};
use windows::core::w;

/// Nothing when the user closes the dialog.
pub fn pick_videos(owner: HWND) -> Vec<PathBuf> {
    // A dialog that cannot be shown picks nothing.
    show(owner).unwrap_or_default()
}

fn show(owner: HWND) -> windows::core::Result<Vec<PathBuf>> {
    let types = [COMDLG_FILTERSPEC { pszName: w!("Video files"), pszSpec: w!("*.mkv;*.mp4") }];
    unsafe {
        let dialog: IFileOpenDialog =
            CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)?;
        let options = dialog.GetOptions()?;
        dialog.SetOptions(options | FOS_ALLOWMULTISELECT | FOS_FORCEFILESYSTEM)?;
        dialog.SetFileTypes(&types)?;
        let videos: windows::core::Result<IShellItem> =
            SHGetKnownFolderItem(&FOLDERID_Videos, KF_FLAG_DEFAULT, None);
        if let Ok(videos) = videos {
            dialog.SetDefaultFolder(&videos)?;
        }
        dialog.Show(Some(owner))?;
        let items = dialog.GetResults()?;
        (0..items.GetCount()?).map(|index| path(&items.GetItemAt(index)?)).collect()
    }
}

unsafe fn path(item: &IShellItem) -> windows::core::Result<PathBuf> {
    unsafe {
        let name = item.GetDisplayName(SIGDN_FILESYSPATH)?;
        let path = PathBuf::from(OsString::from_wide(name.as_wide()));
        CoTaskMemFree(Some(name.0.cast()));
        Ok(path)
    }
}
