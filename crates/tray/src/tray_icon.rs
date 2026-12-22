//! The tray icon.

use crate::message_window;
use crate::pictures::{self, Taskbar};
use std::ptr;
use std::time::{Duration, Instant};
use toneflip_core::front::WindowId;
use toneflip_core::state::Icon;
use toneflip_hardware::registry::{self, Root};
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::UI::HiDpi::{GetDpiForWindow, GetSystemMetricsForDpi};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetDoubleClickTime;
use windows_sys::Win32::UI::Shell::{
    NIF_ICON, NIF_MESSAGE, NIF_SHOWTIP, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY, NIM_SETVERSION, NOTIFYICON_VERSION_4,
    NOTIFYICONDATAW, NOTIFYICONDATAW_0, Shell_NotifyIconW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateIconFromResourceEx, DestroyIcon, FindWindowW, HICON, LR_DEFAULTCOLOR, SM_CXSMICON,
};
use windows_sys::core::w;

pub struct TrayIcon {
    /// The window that hears about clicks.
    window: WindowId,
    /// The picture and the text on the taskbar. None: they have to be sent again.
    shown: Option<(&'static [u8], String)>,
    clicked: Option<Instant>,
}

impl TrayIcon {
    pub fn new(window: WindowId) -> TrayIcon {
        TrayIcon { window, shown: None, clicked: None }
    }

    /// Shows this if the taskbar shows something else. When the user signs in, there may be no taskbar yet, so an icon
    /// that could not be added is tried again with the next call.
    pub fn show(&mut self, icon: Icon, text: String) {
        let wanted = (pictures::png(icon, taskbar(), pixels()), text);
        if self.shown.as_ref() == Some(&wanted) {
            return;
        }
        let mut data = NOTIFYICONDATAW {
            uFlags: NIF_ICON | NIF_MESSAGE | NIF_SHOWTIP | NIF_TIP,
            uCallbackMessage: message_window::ICON,
            hIcon: load(wanted.0),
            Anonymous: NOTIFYICONDATAW_0 { uVersion: NOTIFYICON_VERSION_4 },
            ..self.data()
        };
        let room = data.szTip.len() - 1;
        data.szTip.iter_mut().zip(wanted.1.encode_utf16().take(room)).for_each(|(to, unit)| *to = unit);
        // Windows also announces a new taskbar when the old one is still there with the icon, so changing it comes first.
        let done = [NIM_MODIFY, NIM_ADD].into_iter().any(|way| send(way, &data)) && send(NIM_SETVERSION, &data);
        // SAFETY: the icon was made above. The taskbar has its own copy by now.
        unsafe { DestroyIcon(data.hIcon) };
        self.shown = done.then_some(wanted);
    }

    /// There is a new taskbar, so everything has to be sent again.
    pub fn forget(&mut self) {
        self.shown = None;
    }

    /// Whether a click is the first one. The second half of a double click doesn't count, and Explorer reports the Enter
    /// key twice.
    pub fn is_first_click(&mut self) -> bool {
        // SAFETY: no arguments.
        let double = Duration::from_millis(unsafe { GetDoubleClickTime() }.into());
        let first = self.clicked.is_none_or(|last| last.elapsed() > double);
        if first {
            self.clicked = Some(Instant::now());
        }
        first
    }

    /// Windows still reports the second click when its button goes up, so the time starts again.
    pub fn double_clicked(&mut self) {
        self.clicked = Some(Instant::now());
    }

    /// What says which icon is meant.
    fn data(&self) -> NOTIFYICONDATAW {
        NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: self.window.0 as HWND,
            uID: 1,
            ..Default::default()
        }
    }
}

impl Drop for TrayIcon {
    fn drop(&mut self) {
        send(NIM_DELETE, &self.data());
    }
}

fn send(what: u32, data: &NOTIFYICONDATAW) -> bool {
    // SAFETY: the structure says its own size, and its texts end with a zero.
    unsafe { Shell_NotifyIconW(what, data) != 0 }
}

fn load(png: &[u8]) -> HICON {
    const VERSION: u32 = 0x0003_0000;
    // SAFETY: the bytes are a whole PNG file, which Windows only reads. Without a size, the icon gets the file's own one.
    unsafe { CreateIconFromResourceEx(png.as_ptr(), png.len() as u32, 1, VERSION, 0, 0, LR_DEFAULTCOLOR) }
}

fn taskbar() -> Taskbar {
    const THEME: &str = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
    Taskbar::new(registry::number(Root::User, THEME, "SystemUsesLightTheme"))
}

/// How wide an icon on the taskbar is. The taskbar has the scaling of the screen that it is on.
fn pixels() -> i32 {
    // SAFETY: without a taskbar, each call gives the next one a zero, and then the result is zero too.
    unsafe {
        let taskbar = FindWindowW(w!("Shell_TrayWnd"), ptr::null());
        GetSystemMetricsForDpi(SM_CXSMICON, GetDpiForWindow(taskbar))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_can_read_every_picture() {
        for png in pictures::tests::every_png() {
            let icon = load(png);
            assert!(!icon.is_null());
            // SAFETY: the icon was made above and nobody else has it.
            unsafe { DestroyIcon(icon) };
        }
    }
}
