//! Dark context menus and system dialogs.

use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
use windows::core::{PCSTR, w};

/// Makes this app's menus and system dialogs dark. Windows has no documented call for this:
/// these are the two `uxtheme.dll` exports, known only by number, that Windows' own programs
/// use.
pub fn use_dark() {
    const SET_PREFERRED_APP_MODE: usize = 135;
    const FLUSH_MENU_THEMES: usize = 136;
    const FORCE_DARK: i32 = 2;

    unsafe {
        let Ok(library) = LoadLibraryW(w!("uxtheme.dll")) else {
            return;
        };
        let by_number = |number: usize| GetProcAddress(library, PCSTR(number as *const u8));
        if let (Some(set_mode), Some(flush)) =
            (by_number(SET_PREFERRED_APP_MODE), by_number(FLUSH_MENU_THEMES))
        {
            let set_mode: unsafe extern "system" fn(i32) -> i32 = std::mem::transmute(set_mode);
            let flush: unsafe extern "system" fn() = std::mem::transmute(flush);
            set_mode(FORCE_DARK);
            flush();
        }
    }
}
