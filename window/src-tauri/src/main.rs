#![windows_subsystem = "windows"]

use std::io::Write;

/// Passes a page's message on to the tray program.
#[tauri::command]
fn send(message: String) {
    let _ = writeln!(std::io::stdout(), "{message}");
}

fn main() {
    let app = tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![send])
        .setup(|app| {
            tauri::WebviewWindowBuilder::new(app, "main", tauri::WebviewUrl::default())
                .title("Toneflip")
                .inner_size(1280.0, 880.0)
                .decorations(false)
                .build()?;
            let handle = app.handle().clone();
            std::thread::spawn(move || {
                // The input ends when the tray program does, and the window ends with it.
                for _ in std::io::stdin().lines() {}
                handle.exit(0);
            });
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("the window could not start");
    app.run_return(|_, _| {});
}
