//! The fonts of the WPF version at one screen scaling.

use windows::Win32::Graphics::Gdi::{
    CLEARTYPE_QUALITY, CreateFontW, DEFAULT_CHARSET, DeleteObject, FW_BOLD, FW_NORMAL,
    FW_SEMIBOLD, HFONT,
};
use windows::core::{PCWSTR, w};

const TEXT_FACE: PCWSTR = w!("Segoe UI");
const ICON_FACE: PCWSTR = w!("Segoe Fluent Icons");
const MONO_FACE: PCWSTR = w!("Cascadia Mono");

pub struct Fonts {
    /// In fields, dropdowns and lists.
    pub text: HFONT,
    /// On the window itself: labels, buttons and checkboxes.
    pub label: HFONT,
    pub bold: HFONT,
    pub italic: HFONT,
    /// Dialog titles.
    pub title: HFONT,
    pub icons: HFONT,
    pub small_icons: HFONT,
    pub large_icons: HFONT,
    pub mono: HFONT,
}

impl Fonts {
    pub fn new(dpi: u32) -> Self {
        let pixels = |size: i32| size * dpi as i32 / 96;
        let normal = |face, size| font(face, pixels(size), FW_NORMAL.0, false);
        Self {
            text: normal(TEXT_FACE, 13),
            label: normal(TEXT_FACE, 12),
            bold: font(TEXT_FACE, pixels(12), FW_BOLD.0, false),
            italic: font(TEXT_FACE, pixels(13), FW_NORMAL.0, true),
            title: font(TEXT_FACE, pixels(20), FW_SEMIBOLD.0, false),
            icons: normal(ICON_FACE, 16),
            small_icons: normal(ICON_FACE, 12),
            large_icons: normal(ICON_FACE, 32),
            mono: normal(MONO_FACE, 13),
        }
    }
}

impl Drop for Fonts {
    fn drop(&mut self) {
        let fonts = [
            self.text,
            self.label,
            self.bold,
            self.italic,
            self.title,
            self.icons,
            self.small_icons,
            self.large_icons,
            self.mono,
        ];
        for font in fonts {
            let _ = unsafe { DeleteObject(font.into()) };
        }
    }
}

fn font(face: PCWSTR, height: i32, weight: u32, italic: bool) -> HFONT {
    unsafe {
        CreateFontW(
            // Negative asks for the character height rather than the cell height.
            -height,
            0,
            0,
            0,
            weight as i32,
            u32::from(italic),
            0,
            0,
            DEFAULT_CHARSET,
            Default::default(),
            Default::default(),
            CLEARTYPE_QUALITY,
            0,
            face,
        )
    }
}
