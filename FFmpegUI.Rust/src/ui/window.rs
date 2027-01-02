//! The app's top-level windows: their class, who answers their messages, and the loop.

use std::rc::Rc;

use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, GA_ROOT, GWLP_USERDATA, GetAncestor,
    GetMessageW, GetWindowLongPtrW, IDC_ARROW, IsDialogMessageW, LoadCursorW, LoadIconW, MSG,
    PostQuitMessage, RegisterClassExW, SetWindowLongPtrW, TranslateMessage, WINDOW_EX_STYLE,
    WINDOW_STYLE, WM_NCDESTROY, WM_QUIT, WNDCLASSEXW,
};
use windows::core::{Error, HSTRING, PCWSTR, w};

const CLASS: PCWSTR = w!("FFmpegUI");

/// What answers a window's messages.
pub trait Handler {
    /// `None` leaves the message to Windows.
    fn handle(&self, window: HWND, message: u32, wparam: WPARAM, lparam: LPARAM)
    -> Option<LRESULT>;
}

type Held = Rc<dyn Handler>;

pub struct Style {
    pub style: WINDOW_STYLE,
    pub ex_style: WINDOW_EX_STYLE,
}

/// Must happen once, before the first window.
pub fn register() -> windows::core::Result<()> {
    // The first icon of the exe.
    let icon = unsafe { LoadIconW(Some(instance()?), PCWSTR(1 as *const u16)) };
    let definition = WNDCLASSEXW {
        cbSize: size_of::<WNDCLASSEXW>() as u32,
        lpfnWndProc: Some(procedure),
        hInstance: instance()?,
        hIcon: icon.unwrap_or_default(),
        hCursor: unsafe { LoadCursorW(None, IDC_ARROW)? },
        lpszClassName: CLASS,
        ..Default::default()
    };
    if unsafe { RegisterClassExW(&definition) } == 0 {
        return Err(Error::from_thread());
    }
    Ok(())
}

/// A hidden window with no size yet. Its handler is set once it can be built around it.
pub fn create(style: Style, title: &str, owner: Option<HWND>) -> windows::core::Result<HWND> {
    unsafe {
        CreateWindowExW(
            style.ex_style,
            CLASS,
            &HSTRING::from(title),
            style.style,
            0,
            0,
            0,
            0,
            owner,
            None,
            Some(instance()?),
            None,
        )
    }
}

/// The window holds the handler until it is destroyed.
pub fn set_handler(window: HWND, handler: Held) {
    let held = Box::into_raw(Box::new(handler));
    unsafe { SetWindowLongPtrW(window, GWLP_USERDATA, held as isize) };
}

/// Handles messages until `done` says so, or the app quits.
pub fn run_loop(done: impl Fn() -> bool) {
    pump(done, |message| unsafe {
        // Gives the windows Tab, arrows, Enter and Escape.
        let window = GetAncestor(message.hwnd, GA_ROOT);
        if window.is_invalid() || !IsDialogMessageW(window, message).as_bool() {
            let _ = TranslateMessage(message);
            DispatchMessageW(message);
        }
    });
}

/// Takes messages until `done` says so, or the app quits; `deliver` passes each one on.
pub fn pump(done: impl Fn() -> bool, deliver: impl Fn(&MSG)) {
    let mut message = MSG::default();
    while !done() {
        // Zero means quit and -1 means the loop cannot go on.
        if unsafe { GetMessageW(&mut message, None, 0, 0) }.0 <= 0 {
            // A nested loop hands the quit on to the one outside it.
            if message.message == WM_QUIT {
                unsafe { PostQuitMessage(message.wParam.0 as i32) };
            }
            return;
        }
        deliver(&message);
    }
}

pub fn instance() -> windows::core::Result<HINSTANCE> {
    Ok(HINSTANCE::from(unsafe { GetModuleHandleW(None)? }))
}

unsafe extern "system" fn procedure(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let held = unsafe { GetWindowLongPtrW(window, GWLP_USERDATA) } as *mut Held;
    if !held.is_null() {
        if message == WM_NCDESTROY {
            unsafe {
                SetWindowLongPtrW(window, GWLP_USERDATA, 0);
                drop(Box::from_raw(held));
            }
        } else {
            // A copy, so that the handler outlives a window destroyed while it answers.
            let handler = unsafe { (*held).clone() };
            if let Some(result) = handler.handle(window, message, wparam, lparam) {
                return result;
            }
        }
    }
    unsafe { DefWindowProcW(window, message, wparam, lparam) }
}
