//! The coordinator: passes what the user asks to the parts that do it, and shows the outcome.

mod filtering;
mod library;
mod presenter;
mod prompts;
mod reports;
mod run;
mod worker;

use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::mpsc::{Receiver, channel};

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{DestroyWindow, PostQuitMessage, WM_DESTROY};

use crate::events::{Event, Reporter, WM_EVENTS};
use crate::media::finder;
use crate::model::video::VideoSetting;
use crate::ui::main_window::{Input, MainWindow};
use crate::ui::screen::Command;
use crate::ui::window::{self, Handler};
use crate::ui::{canvas, file_picker, menu, shell};
use library::Library;
use prompts::Prompts;
use run::Run;

// No state may stay borrowed while Windows is called: messages, and with them the next use
// of the state, can arrive before the call returns.
struct App {
    window: MainWindow,
    prompts: Prompts,
    library: RefCell<Library>,
    run: RefCell<Run>,
    filtering: Cell<bool>,
    inbox: Receiver<Event>,
    reporter: Reporter,
}

pub fn start() -> windows::core::Result<()> {
    window::register()?;
    canvas::start();
    menu::use_dark();
    let app = Rc::new(App::new()?);
    window::set_handler(app.window.window(), app.clone());
    app.refresh();
    app.window.open();
    window::run_loop(|| false);
    Ok(())
}

impl App {
    fn new() -> windows::core::Result<Self> {
        let window = MainWindow::new()?;
        let (events, inbox) = channel();
        Ok(Self {
            prompts: Prompts::new(window.window()),
            reporter: Reporter::new(events, window.window()),
            window,
            library: RefCell::default(),
            run: RefCell::new(Run::new()),
            filtering: Cell::new(false),
            inbox,
        })
    }

    fn refresh(&self) {
        let screen =
            presenter::screen(&self.library.borrow(), &self.run.borrow(), self.filtering.get());
        self.window.show(screen);
    }

    /// Changes the files or their settings, then brings everything else up to date.
    fn change(&self, change: impl FnOnce(&mut Library)) {
        change(&mut self.library.borrow_mut());
        let followed = self.library.borrow_mut().follow_selection();
        match followed {
            Ok(Some(text)) => self.window.show_text(&text),
            Ok(None) => {}
            Err(message) => {
                self.refresh();
                self.prompts.tell("Error", &message);
            }
        }
        self.refresh();
    }

    fn obey(&self, command: Command) {
        match command {
            Command::Browse => self.browse(),
            Command::Filter => self.filter(),
            Command::Clear => self.change(|library| library.queue.clear()),
            Command::Dropped(paths) => self.find(paths),
            Command::RemoveSelected => self.change(|library| library.queue.remove_selected()),
            Command::SelectAll => self.change(|library| library.queue.select_all()),
            Command::Select(rows) => self.change(|library| library.queue.select(&rows)),
            Command::TypeSelect(character) => {
                self.change(|library| library.queue.select_starting_with(character));
            }
            Command::Open { reveal } => self.open(reveal),
            Command::OutputName(name) => self.change(|library| library.set_output_name(name)),
            Command::VideoCodec(codec) => {
                self.change(|library| library.set_video(VideoSetting::Codec(codec)));
            }
            Command::VideoBitrate(bitrate) => {
                self.change(|library| library.set_video(VideoSetting::Bitrate(bitrate)));
            }
            Command::Container(container) => {
                self.change(|library| library.set_container(container));
            }
            Command::SelectStream(index) => self.change(|library| library.select_stream(index)),
            Command::ToggleStream(index) => self.change(|library| library.toggle_stream(index)),
            Command::Stream(setting) => self.change(|library| library.set_stream(setting)),
            Command::Subtitles(keep) => self.change(|library| library.set_subtitles(keep)),
            Command::Parallel(on) => self.set_option(|run| run.options.set_parallel_audio(on)),
            Command::DeleteOriginal(on) => {
                self.set_option(|run| run.options.set_delete_original(on));
            }
            Command::ShowOutput(on) => self.set_option(|run| run.options.set_show_output(on)),
            Command::Primary => self.primary(),
            Command::Cancel => self.set_option(|run| run.control.cancel()),
            Command::Close => self.close(),
        }
    }

    fn browse(&self) {
        let files = file_picker::pick_videos(self.window.window());
        if !files.is_empty() {
            self.change(|library| library.add_picked(files));
        }
    }

    // A dropped folder can take a while to go through.
    fn find(&self, paths: Vec<PathBuf>) {
        let reporter = self.reporter.clone();
        std::thread::spawn(move || reporter.send(Event::Files(finder::find(paths))));
    }

    fn filter(&self) {
        let Some(filter) = self.prompts.filter() else { return };
        self.filtering.set(true);
        filtering::start(&self.library.borrow().queue, filter, self.reporter.clone());
        self.refresh();
    }

    fn open(&self, reveal: bool) {
        let file = self.library.borrow().queue.focused().map(|item| item.input().to_path_buf());
        match file {
            Some(file) if reveal => shell::reveal(&file),
            Some(file) => shell::open(&file),
            None => {}
        }
    }

    fn set_option(&self, set: impl FnOnce(&Run)) {
        set(&self.run.borrow());
        self.refresh();
    }

    fn primary(&self) {
        if self.run.borrow().running {
            self.set_option(|run| run.control.toggle_pause());
            return;
        }
        let files = self.library.borrow().queue.items().len();
        self.run.borrow_mut().start(files, self.reporter.clone());
        self.refresh();
    }

    fn close(&self) {
        self.run.borrow().control.cancel();
        // The window exists, so this cannot fail.
        let _ = unsafe { DestroyWindow(self.window.window()) };
    }
}

impl Handler for App {
    fn handle(
        &self,
        _window: HWND,
        message: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> Option<LRESULT> {
        match message {
            WM_EVENTS => self.take_events(),
            WM_DESTROY => unsafe { PostQuitMessage(0) },
            _ => match self.window.translate(message, wparam, lparam) {
                Input::Pass => return None,
                Input::Handled(result) => return Some(result),
                Input::Command(command) => self.obey(command),
            },
        }
        Some(LRESULT(0))
    }
}
