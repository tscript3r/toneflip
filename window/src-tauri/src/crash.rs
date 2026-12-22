//! What happens to a window whose page has crashed. It would stay empty for good, so it closes, and the main window can
//! open again. Other programs cause this: RivaTuner Statistics Server puts itself into the browser and can crash it.

use crate::windows::{MAIN, is_in_front};
use std::sync::atomic::{AtomicU32, Ordering};
use tauri::{WebviewWindow, WindowEvent};
use toneflip_core::protocol::Command;
use webview2_com::Microsoft::Web::WebView2::Win32::{
    COREWEBVIEW2_PROCESS_FAILED_KIND, COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED,
    COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED,
};
use webview2_com::ProcessFailedEventHandler;

/// Without a limit, a window whose page crashes every time would blink for ever.
const MOST_RETURNS: u32 = 5;
static RETURNS: AtomicU32 = AtomicU32::new(0);

/// Closes this window when its page crashes.
pub fn watch(window: &WebviewWindow) {
    let watched = window.clone();
    let _ = window.with_webview(move |webview| {
        let handler = ProcessFailedEventHandler::create(Box::new(move |_, event| {
            let Some(event) = event else { return Ok(()) };
            let mut kind = COREWEBVIEW2_PROCESS_FAILED_KIND::default();
            // SAFETY: `kind` is there until the call returns.
            unsafe { event.ProcessFailedKind(&mut kind)? };
            // The browser starts its other parts again by itself.
            if let COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED
            | COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED = kind
            {
                close(&watched);
            }
            Ok(())
        }));
        // SAFETY: this is the thread of the window, and the page keeps the handler.
        let _ =
            unsafe { webview.controller().CoreWebView2().and_then(|page| page.add_ProcessFailed(&handler, &mut 0)) };
    });
}

fn close(window: &WebviewWindow) {
    // If another program is in front, it can be a game, which a new window could disturb.
    let comes_back = window.label() == MAIN && is_in_front(&window.as_ref().window());
    if comes_back && RETURNS.fetch_add(1, Ordering::SeqCst) < MOST_RETURNS {
        window.on_window_event(|event| {
            matches!(event, WindowEvent::Destroyed).then(|| crate::tell(&Command::OpenWindow));
        });
    }
    let _ = window.destroy();
}
