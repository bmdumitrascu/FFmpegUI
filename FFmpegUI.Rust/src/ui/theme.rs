//! The colours of the WPF version: dark teal, with blue for what the mouse or keyboard is on.

use windows::Win32::Foundation::COLORREF;

/// An opaque colour as `0xRRGGBB`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rgb(pub u32);

impl Rgb {
    /// For GDI+.
    pub fn argb(self) -> u32 {
        0xFF00_0000 | self.0
    }

    /// For GDI, which stores blue first.
    pub fn colorref(self) -> COLORREF {
        COLORREF(self.0.swap_bytes() >> 8)
    }
}

pub const BACKGROUND: Rgb = Rgb(0x142228);
/// Behind the file list and the console, and in a control that is switched off.
pub const SUNKEN: Rgb = Rgb(0x0D171C);
pub const FIELD: Rgb = Rgb(0x1B2D36);
pub const FIELD_BORDER: Rgb = Rgb(0x0F1A1F);
/// Also behind the selected rows of a list.
pub const BUTTON: Rgb = Rgb(0x2B4756);
pub const BUTTON_BORDER: Rgb = Rgb(0x325264);
pub const HOVER: Rgb = Rgb(0x1A6DC0);
/// The edge of the highlighted line of a dropdown list.
pub const HOVER_EDGE: Rgb = Rgb(0xB3CB37);
pub const TEXT: Rgb = Rgb(0xEEEEEE);
pub const CONTROL_TEXT: Rgb = Rgb(0xDDDDDD);
pub const SECONDARY_TEXT: Rgb = Rgb(0xAAAAAA);
pub const FAINT_TEXT: Rgb = Rgb(0x6D6D6D);
pub const CHECK: Rgb = Rgb(0x90EE90);
/// Also the estimated size.
pub const CHECK_DISABLED: Rgb = Rgb(0x457357);
pub const PROGRESS: Rgb = Rgb(0x024C25);
pub const CLEAR_SYMBOL: Rgb = Rgb(0xD9AFAF);
pub const CRITICAL: Rgb = Rgb(0xFF6B6B);
pub const CAUTION: Rgb = Rgb(0xB2B200);
