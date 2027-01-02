//! MediaForge: file converter (56 formats), photo editor, background remover and video editor.
//! Run with no arguments to open the window; with arguments it behaves as a console tool.
#![windows_subsystem = "windows"]
#![allow(unsafe_op_in_unsafe_fn)]

mod atomic;
mod bg;
mod cli;
mod cli_ops;
mod cli_video;
mod codec;
mod compat;
mod detect;
mod detect_magic;
mod engine;
mod ffmpeg;
mod font;
mod formats;
mod gui;
mod ico;
mod imageconv;
mod jobs;
mod json;
mod markup;
#[macro_use]
mod messages;
mod photo;
mod table;
mod textconv;
mod video;

/// A GUI-subsystem program started from a shell has no console of its own; borrow the parent's so `println!` works.
fn attach_console() {
    use std::os::windows::io::IntoRawHandle;
    use windows_sys::Win32::Foundation::INVALID_HANDLE_VALUE;
    use windows_sys::Win32::System::Console::{ATTACH_PARENT_PROCESS, AttachConsole, GetStdHandle, STD_ERROR_HANDLE, STD_OUTPUT_HANDLE, SetStdHandle};
    unsafe {
        // When the caller redirected output (pipe or file) the inherited handle already works; keep it
        // instead of replacing it with the parent console, which would swallow the output.
        let out = GetStdHandle(STD_OUTPUT_HANDLE);
        if !out.is_null() && out != INVALID_HANDLE_VALUE {
            return;
        }
        if AttachConsole(ATTACH_PARENT_PROCESS) == 0 {
            return;
        }
        if let Ok(f) = std::fs::OpenOptions::new().write(true).open("CONOUT$") {
            let h = f.into_raw_handle() as _;
            SetStdHandle(STD_OUTPUT_HANDLE, h);
            SetStdHandle(STD_ERROR_HANDLE, h);
        }
    }
}

fn main() {
    let args: Vec<String> = winforge_common::launch::args().collect();
    if args.len() <= 1 {
        std::process::exit(gui::run());
    }
    attach_console();
    winforge_common::utf8_console();
    std::process::exit(cli::run(args));
}
