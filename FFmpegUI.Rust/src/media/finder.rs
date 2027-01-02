//! Turns dropped files and folders into the video files they hold.

use std::path::{Path, PathBuf};

const VIDEO_EXTENSIONS: [&str; 10] =
    ["mp4", "mkv", "avi", "mov", "wmv", "flv", "webm", "mpeg", "mpg", "3gp"];

pub fn find(paths: Vec<PathBuf>) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for path in paths {
        collect(path, &mut found);
    }
    found
}

fn collect(path: PathBuf, found: &mut Vec<PathBuf>) {
    if !path.is_dir() {
        if is_video(&path) {
            found.push(path);
        }
        return;
    }
    // A folder that may not be listed adds nothing.
    let Ok(entries) = std::fs::read_dir(path) else { return };
    for entry in entries.flatten() {
        collect(entry.path(), found);
    }
}

fn is_video(path: &Path) -> bool {
    path.extension().and_then(|extension| extension.to_str()).is_some_and(|extension| {
        VIDEO_EXTENSIONS.iter().any(|video| extension.eq_ignore_ascii_case(video))
    })
}
