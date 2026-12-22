//! Toneflip's tray program. It watches which game is visible and switches the monitors' pictures.
#![windows_subsystem = "windows"]

mod autostart;
mod incoming;
mod instance;
mod message_window;
#[cfg_attr(feature = "fake", path = "fake.rs")]
#[cfg_attr(not(feature = "fake"), path = "real.rs")]
mod pc;
mod pictures;
mod place;
mod program;
mod text;
mod tray_icon;
mod window_program;

use program::Program;
use std::sync::mpsc;
use std::{env, thread};

fn main() {
    // Windows starts Toneflip like this when the user signs in.
    let in_background = env::args_os().any(|argument| argument == "--background");
    let place = pc::place();
    if !place.instance.take() {
        if !in_background {
            message_window::start_again(&place.instance);
        }
        return;
    }
    let (sender, incoming) = mpsc::channel();
    let window = message_window::create(&place.instance, sender.clone());
    thread::spawn(move || {
        Program::start(place, window, sender, incoming, in_background).run();
        message_window::end(window);
    });
    message_window::run();
}
