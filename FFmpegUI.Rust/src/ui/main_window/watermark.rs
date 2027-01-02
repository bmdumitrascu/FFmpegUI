//! The faint app picture behind the console: a see-through layer over it, which the mouse
//! goes through.

use std::cell::Cell;

use windows::Win32::Foundation::{COLORREF, HWND, POINT, RECT, SIZE};
use windows::Win32::Graphics::Gdi::{
    AC_SRC_ALPHA, AC_SRC_OVER, BITMAPINFO, BITMAPINFOHEADER, BLENDFUNCTION, CreateCompatibleDC,
    CreateDIBSection, DIB_RGB_COLORS, DeleteDC, DeleteObject, SelectObject,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, HWND_TOP, SWP_NOACTIVATE, SetWindowPos, ULW_ALPHA, UpdateLayeredWindow,
    WS_CHILD, WS_EX_LAYERED, WS_VISIBLE,
};
use windows::core::w;

use crate::ui::picture;

/// At 100 % scaling; smaller in a console lower than this.
const LARGEST: i32 = 256;
/// A tenth of opaque.
const STRENGTH: u8 = 26;

pub struct Watermark {
    window: HWND,
    /// The size the layer holds the picture at.
    drawn: Cell<i32>,
}

impl Watermark {
    pub fn new(parent: HWND) -> windows::core::Result<Self> {
        let window = unsafe {
            CreateWindowExW(
                WS_EX_LAYERED,
                // A static control lets the mouse through to what is under it.
                w!("STATIC"),
                None,
                WS_CHILD | WS_VISIBLE,
                0,
                0,
                0,
                0,
                Some(parent),
                None,
                None,
                None,
            )?
        };
        Ok(Self { window, drawn: Cell::new(0) })
    }

    /// Centres the picture in the console's area.
    pub fn place(&self, area: RECT, scale: impl Fn(i32) -> i32) {
        let (width, height) = (area.right - area.left, area.bottom - area.top);
        let size = scale(LARGEST).min(width).min(height).max(0);
        let left = area.left + (width - size) / 2;
        let top = area.top + (height - size) / 2;
        // Failing leaves the console without its picture, which it can do without.
        let _ = unsafe {
            SetWindowPos(self.window, Some(HWND_TOP), left, top, size, size, SWP_NOACTIVATE)
        };
        if size > 0 && self.drawn.replace(size) != size {
            let _ = self.draw(size);
        }
    }

    fn draw(&self, size: i32) -> windows::core::Result<()> {
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: size,
                // Negative for rows from the top down.
                biHeight: -size,
                biPlanes: 1,
                biBitCount: 32,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut pixels = std::ptr::null_mut();
        unsafe {
            let bitmap = CreateDIBSection(None, &info, DIB_RGB_COLORS, &mut pixels, None, 0)?;
            picture::draw(pixels.cast(), size);
            let memory = CreateCompatibleDC(None);
            let previous = SelectObject(memory, bitmap.into());
            let blend = BLENDFUNCTION {
                BlendOp: AC_SRC_OVER as u8,
                BlendFlags: 0,
                SourceConstantAlpha: STRENGTH,
                AlphaFormat: AC_SRC_ALPHA as u8,
            };
            let shown = UpdateLayeredWindow(
                self.window,
                None,
                None,
                Some(&SIZE { cx: size, cy: size }),
                Some(memory),
                Some(&POINT::default()),
                COLORREF(0),
                Some(&blend),
                ULW_ALPHA,
            );
            SelectObject(memory, previous);
            let _ = DeleteDC(memory);
            let _ = DeleteObject(bitmap.into());
            shown
        }
    }
}
