//! MediaInfo.dll, loaded when the first file is read.

use std::ffi::c_void;
use std::path::Path;
use std::sync::OnceLock;

use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
use windows::core::{HSTRING, PCSTR, s};

pub const GENERAL: i32 = 0;
pub const VIDEO: i32 = 1;
pub const AUDIO: i32 = 2;

const INFO_NAME: i32 = 0;
const INFO_TEXT: i32 = 1;
const ALL_STREAMS: isize = -1;

type Handle = *mut c_void;

/// The functions of the library, which works in UTF-16 on Windows.
struct Library {
    new: unsafe extern "system" fn() -> Handle,
    delete: unsafe extern "system" fn(Handle),
    open: unsafe extern "system" fn(Handle, *const u16) -> usize,
    close: unsafe extern "system" fn(Handle),
    inform: unsafe extern "system" fn(Handle, usize) -> *const u16,
    get: unsafe extern "system" fn(Handle, i32, usize, *const u16, i32, i32) -> *const u16,
    option: unsafe extern "system" fn(Handle, *const u16, *const u16) -> *const u16,
    count: unsafe extern "system" fn(Handle, i32, isize) -> usize,
}

impl Library {
    fn shared() -> Result<&'static Self, String> {
        static LIBRARY: OnceLock<Option<Library>> = OnceLock::new();
        LIBRARY
            .get_or_init(Self::load)
            .as_ref()
            .ok_or_else(|| "MediaInfo.dll could not be loaded from the app's folder.".to_string())
    }

    fn load() -> Option<Self> {
        // By full path, so that only the copy shipped with the app is taken.
        let path = std::env::current_exe().ok()?.with_file_name("MediaInfo.dll");
        unsafe {
            let module = LoadLibraryW(&HSTRING::from(path.as_path())).ok()?;
            let find = |name: PCSTR| GetProcAddress(module, name);
            Some(Self {
                new: std::mem::transmute(find(s!("MediaInfo_New"))?),
                delete: std::mem::transmute(find(s!("MediaInfo_Delete"))?),
                open: std::mem::transmute(find(s!("MediaInfo_Open"))?),
                close: std::mem::transmute(find(s!("MediaInfo_Close"))?),
                inform: std::mem::transmute(find(s!("MediaInfo_Inform"))?),
                get: std::mem::transmute(find(s!("MediaInfo_Get"))?),
                option: std::mem::transmute(find(s!("MediaInfo_Option"))?),
                count: std::mem::transmute(find(s!("MediaInfo_Count_Get"))?),
            })
        }
    }
}

/// One opened media file.
pub struct MediaFile {
    library: &'static Library,
    handle: Handle,
}

impl MediaFile {
    pub fn open(path: &Path) -> Result<Self, String> {
        let library = Library::shared()?;
        let file = Self { library, handle: unsafe { (library.new)() } };
        let path = wide(path.as_os_str());
        // A file it cannot read simply reports nothing.
        unsafe { (library.open)(file.handle, path.as_ptr()) };
        file.set_option("Complete", "0");
        Ok(file)
    }

    /// The value, or an empty string when the stream doesn't have it.
    pub fn get(&self, kind: i32, stream: usize, parameter: &str) -> String {
        let parameter = wide(parameter.as_ref());
        unsafe {
            let value = (self.library.get)(
                self.handle,
                kind,
                stream,
                parameter.as_ptr(),
                INFO_TEXT,
                INFO_NAME,
            );
            text(value)
        }
    }

    /// The value as a number, or zero.
    pub fn number<T: std::str::FromStr + Default>(
        &self,
        kind: i32,
        stream: usize,
        parameter: &str,
    ) -> T {
        self.get(kind, stream, parameter).parse().unwrap_or_default()
    }

    /// How many streams of a kind the file has.
    pub fn count(&self, kind: i32) -> usize {
        unsafe { (self.library.count)(self.handle, kind, ALL_STREAMS) }
    }

    /// The full report.
    pub fn report(&self) -> String {
        unsafe { text((self.library.inform)(self.handle, 0)) }
    }

    fn set_option(&self, option: &str, value: &str) {
        let (option, value) = (wide(option.as_ref()), wide(value.as_ref()));
        unsafe { (self.library.option)(self.handle, option.as_ptr(), value.as_ptr()) };
    }
}

impl Drop for MediaFile {
    fn drop(&mut self) {
        unsafe {
            (self.library.close)(self.handle);
            (self.library.delete)(self.handle);
        }
    }
}

fn wide(text: &std::ffi::OsStr) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    text.encode_wide().chain([0]).collect()
}

/// The library keeps the text it returns, so it is copied and not freed.
unsafe fn text(pointer: *const u16) -> String {
    if pointer.is_null() {
        return String::new();
    }
    unsafe { String::from_utf16_lossy(windows::core::PCWSTR(pointer).as_wide()) }
}
