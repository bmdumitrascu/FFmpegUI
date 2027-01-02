//! Downloading FFmpeg from gyan.dev, with the programs Windows ships.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

use sha2::{Digest, Sha256};

use super::locate;
use crate::process::{hidden, lines, system_program};

const DOWNLOAD_URL: &str = "https://www.gyan.dev/ffmpeg/builds/ffmpeg-release-essentials.zip";
const CHECKSUM_URL: &str =
    "https://www.gyan.dev/ffmpeg/builds/ffmpeg-release-essentials.zip.sha256";

/// Told what is being done and, while downloading, how far it is.
pub type Report<'a> = dyn FnMut(&'static str, Option<f64>) + 'a;

pub fn download_and_install(report: &mut Report) -> Result<(), String> {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
    let work = std::env::temp_dir().join("FFmpegUI").join(nanos.to_string());
    let result = install_through(&work, report);
    // Temporary files are safe to leave behind if another program has them open.
    let _ = std::fs::remove_dir_all(&work);
    result
}

fn install_through(work: &Path, report: &mut Report) -> Result<(), String> {
    std::fs::create_dir_all(work).map_err(describe)?;
    let archive = work.join("ffmpeg.zip");
    report("Downloading FFmpeg...", Some(0.0));
    let checksum = work.join("ffmpeg.zip.sha256");
    fetch(CHECKSUM_URL, &checksum, &mut |_| {})?;
    fetch(DOWNLOAD_URL, &archive, &mut |percent| {
        report("Downloading FFmpeg...", Some(percent));
    })?;
    report("Verifying download...", None);
    verify(&archive, &std::fs::read_to_string(checksum).map_err(describe)?)?;
    report("Installing FFmpeg...", None);
    install(&unpack(&archive, &work.join("extract"))?)?;
    report("FFmpeg installed.", Some(100.0));
    Ok(())
}

fn fetch(url: &str, into: &Path, progress: &mut dyn FnMut(f64)) -> Result<(), String> {
    let mut curl = hidden(system_program("curl.exe"));
    curl.args(["--fail", "--show-error", "--location", "--progress-bar", "--output"]);
    curl.arg(into).arg(url);
    run(curl, &mut |line| {
        if let Some(percent) = percent(line) {
            progress(percent);
        }
    })
}

/// The number in a progress bar such as `#####    42.5%`.
fn percent(line: &str) -> Option<f64> {
    line.trim_end().strip_suffix('%')?.rsplit([' ', '#']).next()?.parse().ok()
}

fn unpack(archive: &Path, into: &Path) -> Result<PathBuf, String> {
    std::fs::create_dir_all(into).map_err(describe)?;
    let mut tar = hidden(system_program("tar.exe"));
    tar.arg("-xf").arg(archive).arg("-C").arg(into);
    run(tar, &mut |_| {})?;
    Ok(into.to_path_buf())
}

/// Runs a program to its end; what it last said explains a failure.
fn run(mut command: Command, each_line: &mut dyn FnMut(&str)) -> Result<(), String> {
    let mut child = command.stdout(Stdio::null()).stderr(Stdio::piped()).spawn().map_err(describe)?;
    let mut last = String::new();
    lines::read(child.stderr.take().expect("stderr is piped"), |line| {
        last = line.trim().to_string();
        each_line(line);
    });
    if child.wait().map_err(describe)?.success() { Ok(()) } else { Err(last) }
}

fn verify(archive: &Path, published: &str) -> Result<(), String> {
    let mut file = std::fs::File::open(archive).map_err(describe)?;
    let mut hash = Sha256::new();
    let mut buffer = vec![0; 128 * 1024];
    loop {
        let read = std::io::Read::read(&mut file, &mut buffer).map_err(describe)?;
        if read == 0 {
            break;
        }
        hash.update(&buffer[..read]);
    }
    let actual: String = hash.finalize().iter().map(|byte| format!("{byte:02x}")).collect();
    let expected = published.split_whitespace().next().unwrap_or_default();
    if actual.eq_ignore_ascii_case(expected) {
        Ok(())
    } else {
        Err("The downloaded FFmpeg archive failed checksum verification.".to_string())
    }
}

/// Copies the folder that holds the programs, and checks that they start.
fn install(unpacked: &Path) -> Result<(), String> {
    let found = folder_of(unpacked, "ffmpeg.exe")
        .filter(|folder| folder.join("ffprobe.exe").is_file())
        .ok_or("The FFmpeg archive did not contain ffmpeg.exe and ffprobe.exe.")?;
    let target = locate::install_folder();
    copy_folder(&found, &target).map_err(describe)?;
    let runs = |name: &str| locate::can_run(&target.join(name));
    if runs("ffmpeg.exe") && runs("ffprobe.exe") {
        Ok(())
    } else {
        Err("FFmpeg was downloaded, but the installed executables could not be started.".into())
    }
}

fn folder_of(folder: &Path, name: &str) -> Option<PathBuf> {
    if folder.join(name).is_file() {
        return Some(folder.to_path_buf());
    }
    std::fs::read_dir(folder)
        .ok()?
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .find_map(|path| folder_of(&path, name))
}

fn copy_folder(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_folder(&entry.path(), &target)?;
        } else {
            std::fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

fn describe(error: std::io::Error) -> String {
    error.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_progress_bar_gives_a_percentage() {
        assert_eq!(percent("######      42.5%"), Some(42.5));
        assert_eq!(percent("curl: (22) failed"), None);
    }
}
