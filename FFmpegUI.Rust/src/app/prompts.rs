//! The dialogs the app puts to the user.

use std::cell::RefCell;
use std::rc::Rc;

use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::IDOK;

use crate::model::filter::Filter;
use crate::ui::dialog::{
    APPLY, Body, Button, CANCEL, Dialog, DownloadBody, FilterBody, MessageBody, NO, OK, YES,
};

struct Download {
    dialog: Rc<Dialog>,
    body: Rc<DownloadBody>,
}

pub struct Prompts {
    owner: HWND,
    /// While FFmpeg is being fetched.
    download: RefCell<Option<Download>>,
}

impl Prompts {
    pub fn new(owner: HWND) -> Self {
        Self { owner, download: RefCell::default() }
    }

    pub fn tell(&self, title: &str, message: &str) {
        let body = Rc::new(MessageBody::new(message.to_string()));
        self.ask(title, body, &[OK]);
    }

    pub fn confirm(&self, title: &str, message: &str) -> bool {
        let body = Rc::new(MessageBody::new(message.to_string()));
        self.ask(title, body, &[YES, NO])
    }

    pub fn filter(&self) -> Option<Filter> {
        let body = Rc::new(FilterBody::default());
        self.ask("Filter", body.clone(), &[APPLY, CANCEL]).then(|| body.filter())
    }

    /// Shows the download's progress until `download_ended`, handling messages meanwhile.
    pub fn download_started(&self) {
        let body = Rc::new(DownloadBody::default());
        let Ok(dialog) = Dialog::new(self.owner, "FFmpeg setup", body.clone(), &[]) else {
            return;
        };
        self.download.replace(Some(Download { dialog: dialog.clone(), body }));
        dialog.run();
    }

    pub fn download_progress(&self, status: &'static str, percent: Option<f64>) {
        if let Some(download) = self.download.borrow().as_ref() {
            download.body.update(status, percent);
            download.dialog.refresh();
        }
    }

    pub fn download_ended(&self) {
        if let Some(download) = self.download.take() {
            download.dialog.close();
        }
    }

    /// Whether the main button was pressed. A dialog that cannot be shown counts as refused.
    fn ask(&self, title: &str, body: Rc<dyn Body>, buttons: &[Button]) -> bool {
        Dialog::new(self.owner, title, body, buttons).is_ok_and(|dialog| dialog.run() == IDOK.0)
    }
}
