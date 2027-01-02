//! Where FFmpeg is.

use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::{Duration, Instant};

use crate::process::hidden;

const VERSION_TIMEOUT: Duration = Duration::from_secs(5);

/// Where a downloaded copy is kept.
pub fn install_folder() -> PathBuf {
    let local = std::env::var_os("LOCALAPPDATA").unwrap_or_default();
    PathBuf::from(local).join("FFmpegUI").join("ffmpeg")
}

/// A working ffmpeg.exe: the downloaded copy, one beside the app, or one on PATH.
pub fn ffmpeg() -> Option<PathBuf> {
    let app = std::env::current_exe().ok()?.parent()?.to_path_buf();
    let mut folders =
        vec![install_folder(), app.clone(), app.join("ffmpeg"), app.join("ffmpeg").join("bin")];
    let path = std::env::var_os("PATH").unwrap_or_default();
    folders.extend(std::env::split_paths(&path));
    folders
        .into_iter()
        .map(|folder| folder.join("ffmpeg.exe"))
        .find(|candidate| candidate.is_file() && can_run(candidate))
}

/// Whether the program starts and answers for its version.
pub fn can_run(executable: &Path) -> bool {
    let child = hidden(executable)
        .arg("-version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
    let Ok(mut child) = child else { return false };
    let started = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return status.success(),
            Ok(None) if started.elapsed() < VERSION_TIMEOUT => {
                std::thread::sleep(Duration::from_millis(10));
            }
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return false;
            }
        }
    }
}
