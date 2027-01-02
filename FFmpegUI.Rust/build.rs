//! Puts the manifest and the icon into the exe, and MediaInfo.dll next to it.

use std::path::{Path, PathBuf};

fn main() -> std::io::Result<()> {
    embed_manifest();
    copy_media_info()?;
    embed_icon()
}

fn embed_manifest() {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR")).join("app.manifest");
    println!("cargo:rerun-if-changed=app.manifest");
    println!("cargo:rustc-link-arg-bins=/MANIFEST:EMBED");
    println!("cargo:rustc-link-arg-bins=/MANIFESTINPUT:{}", manifest.display());
}

fn copy_media_info() -> std::io::Result<()> {
    println!("cargo:rerun-if-changed=../MediaInfo.dll");
    let output = PathBuf::from(std::env::var_os("OUT_DIR").expect("Cargo sets OUT_DIR"));
    // OUT_DIR is <profile>/build/<package>/out.
    let profile = output.ancestors().nth(3).expect("OUT_DIR lies inside the profile folder");
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../MediaInfo.dll");
    std::fs::copy(source, profile.join("MediaInfo.dll"))?;
    Ok(())
}

fn embed_icon() -> std::io::Result<()> {
    println!("cargo:rerun-if-changed=../Resources/aac.ico");
    winresource::WindowsResource::new().set_icon("../Resources/aac.ico").compile()
}
