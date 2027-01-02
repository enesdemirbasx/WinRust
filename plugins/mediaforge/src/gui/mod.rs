//! GUI shell: page trait, shared thread-local state and message helpers for worker threads.
mod bg;
mod bg_job;
mod bg_ops;
mod controls;
mod convert;
mod convert_job;
mod convert_targets;
mod dialogs;
mod image_state;
mod jobs;
mod photo;
mod photo_job;
mod photo_ops;
mod render;
mod shell;
mod video;
mod video_job;
mod video_ops;

use controls::*;
pub(crate) use image_state::Loaded;
use std::cell::{Cell, RefCell};
use std::path::PathBuf;

pub use shell::run;

pub const WM_PREVIEW_EVENT: u32 = WM_APP + 0x10;
pub const WM_JOB_PROGRESS: u32 = WM_APP + 0x11;
pub const WM_JOB_DONE: u32 = WM_APP + 0x12;
pub const EV_DOWN: usize = 0;
pub const EV_MOVE: usize = 1;
pub const EV_UP: usize = 2;

/// One tab page: a child window that owns its controls and reacts to messages from the shell.
pub trait Page {
    fn create(&mut self, hwnd: HWND);
    fn command(&mut self, _id: usize, _code: u16) {}
    fn hscroll(&mut self, _id: i32, _code: u32, _pos: i32) {}
    fn drop_files(&mut self, _files: Vec<PathBuf>) {}
    fn thread_msg(&mut self, _msg: u32, _wp: usize, _lp: isize) {}
    fn preview_event(&mut self, _ev: usize, _x: i32, _y: i32) {}
    fn layout(&mut self, _w: i32, _h: i32) {}
    fn activate(&mut self) {}
}

thread_local! {
    pub(crate) static PAGES: RefCell<Vec<Option<Box<dyn Page>>>> = const { RefCell::new(Vec::new()) };
    pub(crate) static PAGE_HWNDS: RefCell<Vec<isize>> = const { RefCell::new(Vec::new()) };
    pub(crate) static TABS: Cell<isize> = const { Cell::new(0) };
    pub(crate) static CUR: Cell<usize> = const { Cell::new(usize::MAX) };
}

/// Runs `f` on page `i` without holding the borrow, so modal dialogs that pump messages cannot re-enter it.
pub(crate) fn with_page(i: usize, f: impl FnOnce(&mut dyn Page)) {
    let mut page = PAGES.with(|p| p.borrow_mut().get_mut(i).and_then(|o| o.take()));
    if let Some(p) = page.as_mut() {
        f(p.as_mut());
    }
    if let Some(p) = page {
        PAGES.with(|ps| {
            if let Some(slot) = ps.borrow_mut().get_mut(i) {
                *slot = Some(p);
            }
        });
    }
}

pub fn post_progress(h: HWND, permille: usize) {
    post(h, WM_JOB_PROGRESS, permille.min(1000), 0);
}

pub fn post_done(h: HWND, r: Result<String, String>) {
    post(h, WM_JOB_DONE, 0, Box::into_raw(Box::new(r)) as isize);
}

pub fn take_done(lp: isize) -> Result<String, String> {
    if lp == 0 {
        return Err("the job ended without a result".into());
    }
    unsafe { *Box::from_raw(lp as *mut Result<String, String>) }
}
