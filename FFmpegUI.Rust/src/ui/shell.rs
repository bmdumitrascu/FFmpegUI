//! Handing files to Windows, and taking dropped ones from it.

use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use std::path::{Path, PathBuf};

use windows::Win32::UI::Shell::{DragFinish, DragQueryFileW, HDROP, ShellExecuteW};
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows::core::{HSTRING, PCWSTR, w};

/// Opens a file with the program Windows has for it.
pub fn open(file: &Path) {
    execute(&HSTRING::from(file), None);
}

/// Shows a file selected in its folder.
pub fn reveal(file: &Path) {
    let mut select = OsString::from("/select,\"");
    select.push(file);
    select.push("\"");
    let parameters = HSTRING::from(select.as_os_str());
    execute(&HSTRING::from("explorer.exe"), Some(&parameters));
}

fn execute(file: &HSTRING, parameters: Option<&HSTRING>) {
    let parameters = parameters.map_or(PCWSTR::null(), |text| PCWSTR(text.as_ptr()));
    // Windows says itself when it cannot open something.
    unsafe { ShellExecuteW(None, w!("open"), file, parameters, None, SW_SHOWNORMAL) };
}

/// The paths a `WM_DROPFILES` message carries.
pub fn dropped_files(drop: HDROP) -> Vec<PathBuf> {
    let count = unsafe { DragQueryFileW(drop, u32::MAX, None) };
    let files = (0..count)
        .map(|index| {
            let length = unsafe { DragQueryFileW(drop, index, None) } as usize;
            let mut name = vec![0; length + 1];
            unsafe { DragQueryFileW(drop, index, Some(&mut name)) };
            PathBuf::from(OsString::from_wide(&name[..length]))
        })
        .collect();
    unsafe { DragFinish(drop) };
    files
}
