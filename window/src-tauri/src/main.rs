//! Toneflip's window program. It shows the pages and passes messages between them and the tray program.
#![windows_subsystem = "windows"]

mod crash;
mod open;
mod orders;
mod windows;

use std::io::Write;
use toneflip_core::protocol::Command;

/// Passes a page's message on to the tray program.
#[tauri::command]
fn send(message: String) {
    let _ = writeln!(std::io::stdout(), "{message}");
}

/// Tells the tray program something that no page knows.
fn tell(command: &Command) {
    send(serde_json::to_string(command).expect("a command has nothing that JSON can't hold"));
}

fn main() {
    let app = tauri::Builder::default()
        .manage(windows::Panel::default())
        .invoke_handler(tauri::generate_handler![send, open::open, windows::appear])
        .on_window_event(windows::event)
        .setup(|app| {
            orders::follow(app.handle().clone());
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("the window could not start");
    app.run_return(windows::after_the_last);
}
