//! The open windows. Only Windows is asked, never the programs that the windows belong to.

use crate::displays;
use crate::programs::running;
use crate::text::from_wide;
use std::ffi::c_void;
use std::ptr;
use toneflip_core::front::{Window, WindowId, Windows};
use toneflip_core::names::{ProgramName, ScreenId};
use windows_sys::Win32::Foundation::{HWND, LPARAM};
use windows_sys::Win32::Graphics::Dwm::{DWMWA_CLOAKED, DwmGetWindowAttribute};
use windows_sys::Win32::Graphics::Gdi::{MONITOR_DEFAULTTONULL, MonitorFromWindow};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    EnumWindows, FindWindowExW, GWL_EXSTYLE, GetClassNameW, GetForegroundWindow, GetWindowLongW, GetWindowTextW,
    GetWindowThreadProcessId, IsIconic, IsWindowVisible, WS_EX_TOOLWINDOW,
};
use windows_sys::core::{BOOL, w};

/// Remembers the program of the last front window, so that Windows' list is read only when another one comes.
#[derive(Default)]
pub struct OpenWindows {
    last: Option<(u32, ProgramName)>,
}

impl OpenWindows {
    fn program(&mut self, process: u32) -> Option<ProgramName> {
        if let Some((_, name)) = self.last.as_ref().filter(|(known, _)| *known == process) {
            return Some(name.clone());
        }
        let name = ProgramName::new(running().get(&process)?).ok()?;
        self.last = Some((process, name.clone()));
        Some(name)
    }
}

impl Windows for OpenWindows {
    fn front(&mut self) -> Option<Window> {
        // SAFETY: no arguments.
        let window = unsafe { GetForegroundWindow() };
        let screen = screen(window)?;
        let program = self.program(process(window))?;
        Some(Window { id: WindowId(window as isize), screen, class: class(window), title: String::new(), program })
    }

    fn shown_on(&mut self, window: WindowId) -> Option<ScreenId> {
        let window = window.0 as HWND;
        screen(window).filter(|_| !is_under_desktop(window))
    }

    fn open(&mut self) -> Vec<Window> {
        let programs = running();
        let describe = |window: HWND| {
            let program = ProgramName::new(programs.get(&process(window))?).ok()?;
            let (screen, id) = (screen(window)?, WindowId(window as isize));
            Some(Window { id, screen, class: class(window), title: title(window), program })
        };
        front_to_back().into_iter().filter(|&window| !is_helper(window)).filter_map(describe).collect()
    }

    fn running(&mut self) -> Vec<ProgramName> {
        running().values().filter_map(|name| ProgramName::new(name).ok()).collect()
    }
}

/// All windows, also those that nobody can see.
fn front_to_back() -> Vec<HWND> {
    let mut windows: Vec<HWND> = Vec::new();
    // SAFETY: Windows calls `collect` only during this call, with the address of `windows`.
    unsafe { EnumWindows(Some(collect), &raw mut windows as LPARAM) };
    windows
}

unsafe extern "system" fn collect(window: HWND, windows: LPARAM) -> BOOL {
    // SAFETY: `front_to_back` passes the address of its own list, which nobody else uses during the call.
    unsafe { (*(windows as *mut Vec<HWND>)).push(window) };
    1
}

/// The monitor that shows most of a window. None if the user can't see it: closed, hidden, minimised, or on another
/// virtual desktop.
fn screen(window: HWND) -> Option<ScreenId> {
    let mut cloaked = 0u32;
    // SAFETY: a number that is no window makes all of these calls fail. `cloaked` has the size that is passed with it.
    let monitor = unsafe {
        let out = (&raw mut cloaked).cast::<c_void>();
        DwmGetWindowAttribute(window, DWMWA_CLOAKED as u32, out, size_of::<u32>() as u32);
        if IsWindowVisible(window) == 0 || IsIconic(window) != 0 || cloaked != 0 {
            return None;
        }
        MonitorFromWindow(window, MONITOR_DEFAULTTONULL)
    };
    // shortcut: with a duplicated picture only the first monitor counts, until someone needs profiles for both.
    displays::at(monitor).into_iter().next().map(|place| place.screen)
}

/// Win+D can't minimise most borderless games, so the desktop only covers them.
fn is_under_desktop(window: HWND) -> bool {
    let is_desktop = |&above: &HWND| {
        // SAFETY: a number that is no window makes this call fail.
        matches!(class(above).as_str(), "Progman" | "WorkerW") && unsafe { IsWindowVisible(above) } != 0
    };
    front_to_back().iter().take_while(|&&above| above != window).any(is_desktop)
}

/// Overlays and hidden helpers have such a window. The Alt-Tab view leaves them out too.
fn is_helper(window: HWND) -> bool {
    // SAFETY: a number that is no window makes this call fail.
    unsafe { GetWindowLongW(window, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW != 0 }
}

/// The process that a window belongs to. A Store app's window belongs to Windows, and the app's own one is inside it.
fn process(window: HWND) -> u32 {
    let mut process = 0;
    // SAFETY: a number that is no window makes both calls fail. Windows writes the process number.
    unsafe {
        let inside = FindWindowExW(window, ptr::null_mut(), w!("Windows.UI.Core.CoreWindow"), ptr::null());
        GetWindowThreadProcessId(if inside.is_null() { window } else { inside }, &mut process);
    }
    process
}

fn class(window: HWND) -> String {
    let mut buffer = [0u16; 256];
    // SAFETY: the buffer has the length that is passed with it.
    unsafe { GetClassNameW(window, buffer.as_mut_ptr(), buffer.len() as i32) };
    from_wide(&buffer)
}

/// For another program's window, Windows answers this itself and does not ask the program.
fn title(window: HWND) -> String {
    let mut buffer = [0u16; 256];
    // SAFETY: the buffer has the length that is passed with it.
    unsafe { GetWindowTextW(window, buffer.as_mut_ptr(), buffer.len() as i32) };
    from_wide(&buffer)
}
