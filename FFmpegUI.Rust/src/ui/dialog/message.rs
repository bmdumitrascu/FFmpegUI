//! A message, which can be selected and copied, and scrolls when long.

use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Gdi::{CreateCompatibleDC, DT_EDITCONTROL, DT_WORDBREAK, DeleteDC};
use windows::Win32::UI::Controls::EM_SETMARGINS;
use windows::Win32::UI::WindowsAndMessaging::{
    EC_LEFTMARGIN, EC_RIGHTMARGIN, ES_MULTILINE, ES_READONLY, WS_VSCROLL,
};
use windows::core::{HSTRING, PCWSTR, w};

use super::Body;
use crate::ui::canvas::Canvas;
use crate::ui::controls;
use crate::ui::skin::Skin;

const TEXT_ID: i32 = 100;
const MAX_HEIGHT: i32 = 300;

pub struct MessageBody {
    text: String,
}

impl MessageBody {
    pub fn new(text: String) -> Self {
        Self { text }
    }

    fn full_height(&self, skin: &Skin, width: i32) -> i32 {
        let context = unsafe { CreateCompatibleDC(None) };
        let format = DT_WORDBREAK | DT_EDITCONTROL;
        // Measured a little narrow, so that the control never wraps one line more.
        let width = width - skin.scale(4);
        let (_, height) =
            Canvas::new(context).measure(&self.text, skin.fonts().text, width, format);
        let _ = unsafe { DeleteDC(context) };
        height + skin.scale(4)
    }
}

impl Body for MessageBody {
    fn height(&self, skin: &Skin, width: i32) -> i32 {
        self.full_height(skin, width).min(skin.scale(MAX_HEIGHT))
    }

    fn create(&self, window: HWND, skin: &Skin, area: RECT) -> windows::core::Result<()> {
        let scrolls = self.full_height(skin, area.right - area.left) > skin.scale(MAX_HEIGHT);
        let mut style = (ES_MULTILINE | ES_READONLY) as u32;
        if scrolls {
            style |= WS_VSCROLL.0;
        }
        let text = HSTRING::from(self.text.as_str());
        let control =
            controls::create(window, w!("EDIT"), PCWSTR(text.as_ptr()), style, TEXT_ID)?;
        controls::set_font(control, skin.fonts().text);
        // Without margins the text starts where the title does. Setting the font resets them.
        controls::send(control, EM_SETMARGINS, (EC_LEFTMARGIN | EC_RIGHTMARGIN) as usize, 0);
        controls::set_dark(control);
        controls::place(control, area);
        Ok(())
    }
}
