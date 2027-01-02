//! FFmpegUI on plain Win32.

#![windows_subsystem = "windows"]

mod app;
mod bulk;
mod convert;
mod events;
mod ffmpeg;
mod media;
mod model;
mod process;
mod ui;

use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};

fn main() -> windows::core::Result<()> {
    // The file dialog is a COM object.
    unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()? };
    app::start()
}
