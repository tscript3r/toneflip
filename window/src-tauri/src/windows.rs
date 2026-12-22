//! The main window and the tray icon's panel. Both stay hidden until their page is painted.

use crate::crash;
use crate::open::browse;
use crate::orders;
use std::mem;
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};
use tauri::webview::NewWindowResponse;
use tauri::{
    AppHandle, LogicalSize, Manager, PhysicalPosition, RunEvent, WebviewUrl, WebviewWindow, WebviewWindowBuilder,
    Window, WindowEvent, Wry,
};
use toneflip_core::protocol::Command;
use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, SetForegroundWindow};

pub const MAIN: &str = "main";
const PANEL: &str = "panel";
/// The card is 348 wide. The rest is room for its shadow.
const PANEL_WIDTH: f64 = 348.0 + 2.0 * 24.0;
/// A click on the tray icon first takes the focus from an open panel, which closes it, and then asks for the panel.
const SAME_CLICK: Duration = Duration::from_millis(300);

/// What has to be remembered about the panel.
#[derive(Default)]
pub struct Panel(Mutex<PanelMemory>);

#[derive(Default)]
struct PanelMemory {
    /// Where the tray icon is.
    icon: (i32, i32),
    was_in_front: bool,
    closed: Option<Instant>,
}

impl Panel {
    fn memory(&self) -> MutexGuard<'_, PanelMemory> {
        self.0.lock().expect("nothing panics while it holds this")
    }
}

pub fn open_main(app: &AppHandle) {
    // Usually it closes because it loses the front, but Windows may not have let it come there.
    if let Some(panel) = app.get_webview_window(PANEL) {
        let _ = panel.close();
    }
    if let Some(window) = app.get_webview_window(MAIN) {
        let _ = window.unminimize();
        come_to_front(&window);
        return;
    }
    let (width, height) = main_size(app);
    build(
        new_window(app, MAIN)
            .inner_size(width, height)
            .min_inner_size(880.0_f64.min(width), 600.0_f64.min(height))
            .center(),
    );
}

/// 1280 x 880, or less on a small screen.
fn main_size(app: &AppHandle) -> (f64, f64) {
    let monitor = app.primary_monitor().ok().flatten();
    let free = monitor.map(|monitor| monitor.work_area().size.to_logical::<f64>(monitor.scale_factor()));
    free.map_or((1280.0, 880.0), |free| (free.width.min(1280.0), free.height.min(880.0)))
}

pub fn open_panel(app: &AppHandle, x: i32, y: i32) {
    let state = app.state::<Panel>();
    if let Some(panel) = app.get_webview_window(PANEL) {
        let _ = panel.close();
        return;
    }
    let mut memory = state.memory();
    memory.icon = (x, y);
    if memory.closed.is_none_or(|closed| closed.elapsed() > SAME_CLICK) {
        memory.was_in_front = false;
        drop(memory);
        build(
            new_window(app, PANEL)
                .inner_size(PANEL_WIDTH, 440.0)
                .transparent(true)
                .shadow(false)
                .resizable(false)
                .skip_taskbar(true)
                .always_on_top(true),
        );
    }
}

fn new_window<'a>(app: &'a AppHandle, label: &str) -> WebviewWindowBuilder<'a, Wry, AppHandle> {
    WebviewWindowBuilder::new(app, label, WebviewUrl::default())
        .title("Toneflip")
        .decorations(false)
        .visible(false)
        .browser_accelerator_keys(false)
        .on_navigation(|address| address.host_str() == Some("tauri.localhost"))
        .on_new_window(|address, _| {
            browse(&address);
            NewWindowResponse::Deny
        })
}

fn build(window: WebviewWindowBuilder<Wry, AppHandle>) {
    crash::watch(&window.build().expect("the window could not open"));
}

/// A page is painted, so its window can be shown. The panel says it again whenever its height changes.
#[tauri::command]
pub fn appear(window: WebviewWindow, height: f64) {
    if window.label() == PANEL {
        place(&window, height);
    }
    let _ = window.show();
    come_to_front(&window);
}

/// Puts the panel into the corner next to the tray icon.
fn place(panel: &WebviewWindow, height: f64) {
    let (x, y) = panel.state::<Panel>().memory().icon;
    let Ok(Some(monitor)) = panel.monitor_from_point(x.into(), y.into()) else { return };
    let (free, scale) = (monitor.work_area(), monitor.scale_factor());
    let size = LogicalSize::new(PANEL_WIDTH, height).to_physical::<i32>(scale);
    let left = corner(x, free.position.x, free.size.width as i32, size.width);
    let top = corner(y, free.position.y, free.size.height as i32, size.height);
    // The first move takes the panel to the right screen, whose scaling can change its size.
    for _ in 0..2 {
        let _ = panel.set_position(PhysicalPosition::new(left, top));
        let _ = panel.set_size(size);
    }
}

/// Where something of a length starts, at the end of the free space that is nearer to the icon.
fn corner(icon: i32, start: i32, free: i32, length: i32) -> i32 {
    if icon < start + free / 2 { start } else { start + free - length }
}

/// Tauri's own function for this can press a fake key, which a game might take for a macro.
fn come_to_front(window: &WebviewWindow) {
    let Ok(handle) = window.hwnd() else { return };
    // SAFETY: a number that is no window any more makes this call fail.
    unsafe { SetForegroundWindow(handle.0) };
}

/// The panel closes as soon as the user does something else.
pub fn event(window: &Window, event: &WindowEvent) {
    if window.label() != PANEL {
        return;
    }
    let panel = window.state::<Panel>();
    match event {
        // The focus also moves between the window and its page, and it moves before the window is shown. Windows may not
        // let the panel come to the front at all: it then stays open until the next click on the icon.
        WindowEvent::Focused(_) => {
            let now = is_in_front(window);
            if mem::replace(&mut panel.memory().was_in_front, now) && !now {
                let _ = window.close();
            }
        }
        WindowEvent::Destroyed => panel.memory().closed = Some(Instant::now()),
        _ => {}
    }
}

pub fn is_in_front(window: &Window) -> bool {
    // SAFETY: no arguments.
    window.hwnd().is_ok_and(|handle| handle.0 == unsafe { GetForegroundWindow() })
}

/// Without a window, this program is not needed any more. The tray program ends it, because only that one knows whether
/// it has just asked for another window.
pub fn after_the_last(app: &AppHandle, event: RunEvent) {
    if let RunEvent::ExitRequested { code: None, api, .. } = event {
        api.prevent_exit();
        let app = app.clone();
        std::thread::spawn(move || {
            std::thread::sleep(SAME_CLICK);
            let closed = Command::Closed { orders: orders::followed() };
            app.webview_windows().is_empty().then(|| crate::tell(&closed));
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_panel_is_in_the_corner_next_to_the_icon() {
        assert_eq!(corner(2300, 0, 2560, 396), 2164, "the icon is on the right");
        assert_eq!(corner(100, 0, 2560, 396), 0, "or on the left");
        assert_eq!(corner(-200, -1920, 1920, 396), -396, "on a second screen");
    }
}
