//! Turns window messages into commands, and answers the ones about drawing.

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{ClientToScreen, HDC};
use windows::Win32::UI::Controls::DRAWITEMSTRUCT;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetFocus, GetKeyState, SetFocus, VK_DELETE, VK_SHIFT,
};
use windows::Win32::UI::Shell::HDROP;
use windows::Win32::UI::WindowsAndMessaging::{
    BM_CLICK, EN_CHANGE, EN_KILLFOCUS, EN_SETFOCUS, GetClassNameW, IDOK, LBN_DBLCLK,
    LBN_SELCHANGE, MINMAXINFO, WM_CLOSE, WM_COMMAND, WM_CTLCOLOREDIT, WM_CTLCOLORLISTBOX,
    WM_CTLCOLORSTATIC, WM_DPICHANGED, WM_DRAWITEM, WM_DROPFILES, WM_ERASEBKGND, WM_GETMINMAXINFO,
    WM_LBUTTONDOWN, WM_NOTIFY, WM_PAINT, WM_SETCURSOR, WM_SIZE, WM_TIMER,
};

use super::field_hover::HOVER_TIMER;
use super::file_list::{WM_FILES_CHAR, WM_FILES_KEY};
use super::paint::Picture;
use super::show::SPINNER_TIMER;
use super::stream_list::WM_STREAM_TOGGLE;
use super::{MainWindow, NARROWEST, widgets};
use crate::model::audio::{AudioCodec, BITRATES as AUDIO_BITRATES, StreamSetting};
use crate::model::video::{BITRATES, CONTAINERS, VideoCodec};
use crate::ui::screen::Command;
use crate::ui::{controls, dropdown, shell, theme};

/// What became of a window message.
pub enum Input {
    Pass,
    Handled(LRESULT),
    Command(Command),
}

const DONE: Input = Input::Handled(LRESULT(0));

impl MainWindow {
    pub fn translate(&self, message: u32, wparam: WPARAM, lparam: LPARAM) -> Input {
        match message {
            WM_COMMAND => self.on_command(wparam, HWND(lparam.0 as *mut _)),
            WM_FILES_KEY => Input::Command(if wparam.0 as u16 == VK_DELETE.0 {
                Command::RemoveSelected
            } else {
                Command::SelectAll
            }),
            WM_FILES_CHAR => char::from_u32(wparam.0 as u32)
                .map_or(DONE, |character| Input::Command(Command::TypeSelect(character))),
            WM_STREAM_TOGGLE => Input::Command(Command::ToggleStream(wparam.0)),
            WM_DROPFILES => {
                let files = shell::dropped_files(HDROP(wparam.0 as *mut _));
                Input::Command(Command::Dropped(files))
            }
            WM_CLOSE => Input::Command(Command::Close),
            // Clicking beside the fields takes the keyboard from them.
            WM_LBUTTONDOWN => {
                let _ = unsafe { SetFocus(Some(self.window)) };
                DONE
            }
            _ => self.on_drawing(message, wparam, lparam),
        }
    }

    fn on_command(&self, wparam: WPARAM, control: HWND) -> Input {
        let id = (wparam.0 & 0xFFFF) as i32;
        let notice = ((wparam.0 >> 16) & 0xFFFF) as u32;
        if self.updating.get() {
            return DONE;
        }
        match id {
            widgets::FILES => self.on_file_list(notice),
            widgets::STREAMS if notice == LBN_SELCHANGE => {
                let selected = self.widgets.streams.selected();
                selected.map_or(DONE, |index| Input::Command(Command::SelectStream(index)))
            }
            widgets::INPUT | widgets::OUTPUT | widgets::BITRATE => self.on_field(id, notice),
            widgets::STREAMS | widgets::CONSOLE => DONE,
            _ if id == IDOK.0 => self.on_enter(),
            // A click, or the button's default action.
            _ if notice == 0 && !control.is_invalid() => self.on_button(id, control),
            _ => DONE,
        }
    }

    fn on_file_list(&self, notice: u32) -> Input {
        match notice {
            LBN_SELCHANGE => Input::Command(Command::Select(self.widgets.files.selection())),
            LBN_DBLCLK => {
                let reveal = unsafe { GetKeyState(i32::from(VK_SHIFT.0)) } < 0;
                Input::Command(Command::Open { reveal })
            }
            _ => DONE,
        }
    }

    fn on_field(&self, id: i32, notice: u32) -> Input {
        match notice {
            EN_CHANGE if id == widgets::OUTPUT => {
                Input::Command(Command::OutputName(controls::text(self.widgets.output)))
            }
            EN_SETFOCUS => {
                controls::redraw(self.window);
                DONE
            }
            EN_KILLFOCUS => {
                controls::redraw(self.window);
                if id == widgets::BITRATE { self.commit_bitrate() } else { DONE }
            }
            _ => DONE,
        }
    }

    /// Takes a typed bitrate; anything else gives way to the one in use.
    fn commit_bitrate(&self) -> Input {
        let shown = self.shown.borrow().item.bitrate;
        let typed = controls::text(self.widgets.bitrate).parse::<u32>().ok();
        match typed.filter(|&bitrate| bitrate > 0) {
            Some(bitrate) if Some(bitrate) != shown => {
                Input::Command(Command::VideoBitrate(bitrate))
            }
            Some(_) => DONE,
            None => {
                let text = shown.map(|bitrate| bitrate.to_string()).unwrap_or_default();
                controls::set_text(self.widgets.bitrate, &text);
                DONE
            }
        }
    }

    /// Enter commits the bitrate, or presses the button that has the keyboard.
    fn on_enter(&self) -> Input {
        let focused = unsafe { GetFocus() };
        if focused == self.widgets.bitrate {
            return self.commit_bitrate();
        }
        let mut class = [0u16; 16];
        let length = unsafe { GetClassNameW(focused, &mut class) } as usize;
        if String::from_utf16_lossy(&class[..length]).eq_ignore_ascii_case("Button") {
            controls::send(focused, BM_CLICK, 0, 0);
        }
        DONE
    }

    fn on_button(&self, id: i32, control: HWND) -> Input {
        let checked = || controls::is_checked(control);
        let stream = |setting| Input::Command(Command::Stream(setting));
        match id {
            widgets::BROWSE => Input::Command(Command::Browse),
            widgets::FILTER => Input::Command(Command::Filter),
            widgets::CLEAR => Input::Command(Command::Clear),
            widgets::PRIMARY => Input::Command(Command::Primary),
            widgets::CANCEL => Input::Command(Command::Cancel),
            widgets::SUBTITLES => Input::Command(Command::Subtitles(checked())),
            widgets::PARALLEL => Input::Command(Command::Parallel(checked())),
            widgets::DELETE_ORIGINAL => Input::Command(Command::DeleteOriginal(checked())),
            widgets::SHOW_OUTPUT => Input::Command(Command::ShowOutput(checked())),
            widgets::STEREO => stream(StreamSetting::Stereo(checked())),
            widgets::NORMALIZE => stream(StreamSetting::Normalized(checked())),
            widgets::CODEC => self.pick_codec(control),
            widgets::BITRATE_DROP => self.pick_bitrate(),
            widgets::CONTAINER => self.pick_container(control),
            widgets::AUDIO_BITRATE => self.pick_audio_bitrate(control),
            widgets::AUDIO_CODEC => self.pick_audio_codec(control),
            _ => DONE,
        }
    }

    /// Shows a dropdown's list under a box on the screen; nothing changes unless another item
    /// is picked.
    fn pick<T: Copy + PartialEq>(
        &self,
        frame: RECT,
        items: &[T],
        current: Option<T>,
        name: impl Fn(T) -> String,
        command: impl FnOnce(T) -> Command,
    ) -> Input {
        let names: Vec<String> = items.iter().map(|&item| name(item)).collect();
        let ticked = items.iter().position(|&item| Some(item) == current);
        match dropdown::pick_below(self.window, frame, &names, ticked) {
            Some(picked) if Some(picked) != ticked => Input::Command(command(items[picked])),
            _ => DONE,
        }
    }

    fn pick_codec(&self, control: HWND) -> Input {
        let current = self.shown.borrow().item.codec;
        let name = |codec: VideoCodec| codec.label().to_string();
        let frame = controls::screen_area(control);
        self.pick(frame, &VideoCodec::ALL, current, name, Command::VideoCodec)
    }

    fn pick_bitrate(&self) -> Input {
        let current = self.shown.borrow().item.bitrate;
        // A typed bitrate is listed among the others.
        let mut bitrates = BITRATES.to_vec();
        if let Some(bitrate) = current.filter(|bitrate| !bitrates.contains(bitrate)) {
            let place = bitrates.iter().take_while(|&&listed| listed > bitrate).count();
            bitrates.insert(place, bitrate);
        }
        let name = |bitrate: u32| bitrate.to_string();
        // The list drops from the whole box, which the window draws around field and chevron.
        let mut corner = POINT::default();
        let _ = unsafe { ClientToScreen(self.window, &mut corner) };
        let mut frame = self.layout.get().bitrate_field;
        frame.left += corner.x;
        frame.right += corner.x;
        frame.top += corner.y;
        frame.bottom += corner.y;
        self.pick(frame, &bitrates, current, name, Command::VideoBitrate)
    }

    fn pick_container(&self, control: HWND) -> Input {
        let shown = self.shown.borrow().item.container.clone();
        let current = CONTAINERS.into_iter().find(|container| *container == shown);
        let name = str::to_string;
        let frame = controls::screen_area(control);
        self.pick(frame, &CONTAINERS, current, name, Command::Container)
    }

    fn pick_audio_bitrate(&self, control: HWND) -> Input {
        let current = self.shown.borrow().item.audio_bitrate;
        let name = |bitrate: u32| match bitrate {
            0 => "Copy".to_string(),
            bitrate => bitrate.to_string(),
        };
        let command = |bitrate| Command::Stream(StreamSetting::Bitrate(bitrate));
        let frame = controls::screen_area(control);
        self.pick(frame, &AUDIO_BITRATES, current, name, command)
    }

    fn pick_audio_codec(&self, control: HWND) -> Input {
        let current = self.shown.borrow().item.audio_codec;
        let name = |codec: AudioCodec| codec.name().to_string();
        let command = |codec| Command::Stream(StreamSetting::Codec(codec));
        let frame = controls::screen_area(control);
        self.pick(frame, &AudioCodec::ALL, current, name, command)
    }

    /// The messages about size and looks, which ask nothing of the app.
    fn on_drawing(&self, message: u32, wparam: WPARAM, lparam: LPARAM) -> Input {
        let context = HDC(wparam.0 as *mut _);
        match message {
            WM_PAINT => {
                self.paint();
                DONE
            }
            // Painting covers everything.
            WM_ERASEBKGND => Input::Handled(LRESULT(1)),
            WM_NOTIFY => self
                .skin
                .draw_button(lparam, widgets::look)
                .map_or(Input::Pass, Input::Handled),
            WM_DRAWITEM => {
                self.draw_row(lparam);
                Input::Handled(LRESULT(1))
            }
            WM_CTLCOLOREDIT | WM_CTLCOLORSTATIC => {
                Input::Handled(self.edit_colors(context, HWND(lparam.0 as *mut _)))
            }
            WM_CTLCOLORLISTBOX => {
                let streams = HWND(lparam.0 as *mut _) == self.widgets.streams.control();
                let behind = match (streams, self.shown.borrow().item.can_choose_streams) {
                    (false, _) => theme::SUNKEN,
                    (true, true) => theme::FIELD,
                    (true, false) => theme::SUNKEN,
                };
                Input::Handled(self.skin.colors(context, theme::CONTROL_TEXT, behind))
            }
            WM_SIZE => {
                self.lay_out();
                DONE
            }
            WM_GETMINMAXINFO => {
                // Windows passes the limits for the window to change.
                let limits = unsafe { &mut *(lparam.0 as *mut MINMAXINFO) };
                let work = self.work_area();
                let [narrowest, _] = self.outer_size([NARROWEST, 0]);
                limits.ptMinTrackSize.x = narrowest.min(work.right - work.left);
                DONE
            }
            WM_DPICHANGED => {
                self.skin.set_dpi(unsafe { GetDpiForWindow(self.window) });
                // Windows passes the rectangle it wants the window to take.
                controls::place(self.window, unsafe { *(lparam.0 as *const RECT) });
                self.apply_scale();
                DONE
            }
            // Sent for the controls too, as the mouse moves over them.
            WM_SETCURSOR => {
                self.look_for_hover();
                Input::Pass
            }
            WM_TIMER if wparam.0 == HOVER_TIMER => {
                self.look_for_hover();
                DONE
            }
            WM_TIMER if wparam.0 == SPINNER_TIMER => {
                self.turned.set((self.turned.get() + 12.0) % 360.0);
                controls::redraw(self.window);
                DONE
            }
            _ => Input::Pass,
        }
    }

    fn edit_colors(&self, context: HDC, control: HWND) -> LRESULT {
        let item = &self.shown.borrow().item;
        let (enabled, behind) = match controls::id(control) {
            widgets::CONSOLE => (true, theme::SUNKEN),
            widgets::OUTPUT => (item.editable, theme::FIELD),
            widgets::BITRATE => (item.can_encode, theme::FIELD),
            _ => (true, theme::FIELD),
        };
        let behind = if enabled { behind } else { theme::SUNKEN };
        let text = if enabled { theme::CONTROL_TEXT } else { theme::FAINT_TEXT };
        self.skin.colors(context, text, behind)
    }

    fn look_for_hover(&self) {
        if self.hover.look(self.window, self.layout.get().text_fields()) {
            controls::redraw(self.window);
        }
    }

    fn paint(&self) {
        let screen = self.shown.borrow();
        let layout = self.layout.get();
        let fields = [self.widgets.input, self.widgets.output, self.widgets.bitrate];
        self.skin.paint(self.window, theme::BACKGROUND, |painter| {
            let picture = Picture {
                painter,
                layout: &layout,
                screen: &screen,
                lit: std::array::from_fn(|index| {
                    controls::has_focus(fields[index]) || self.hover.over() == Some(index)
                }),
                turned: self.turned.get(),
            };
            picture.paint();
        });
    }

    fn draw_row(&self, lparam: LPARAM) {
        // WM_DRAWITEM always points at this.
        let item = unsafe { &*(lparam.0 as *const DRAWITEMSTRUCT) };
        let screen = self.shown.borrow();
        let index = item.itemID as usize;
        self.skin.draw_on(item.hDC, |painter| match item.CtlID as i32 {
            widgets::FILES => {
                if let Some(row) = screen.files.rows.get(index) {
                    self.widgets.files.draw(item, painter, row);
                }
            }
            _ => {
                if let Some(row) = screen.item.streams.get(index) {
                    self.widgets.streams.draw(item, painter, row);
                }
            }
        });
    }
}
