//! The hidden window. Windows tells it what happens on this PC, and it only passes that on.

use crate::incoming::Incoming;
use crate::instance::Instance;
use std::sync::OnceLock;
use std::sync::mpsc::Sender;
use std::time::Duration;
use std::{ptr, thread};
use toneflip_core::front::WindowId;
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Shell::{NIN_SELECT, NINF_KEY};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AllowSetForegroundWindow, CreateWindowExW, DefWindowProcW, DispatchMessageW, FindWindowW, GetMessageW,
    GetWindowThreadProcessId, MSG, PBT_APMRESUMEAUTOMATIC, PostMessageW, PostQuitMessage, RegisterClassW,
    RegisterWindowMessageW, WM_APP, WM_CLOSE, WM_CONTEXTMENU, WM_DISPLAYCHANGE, WM_DPICHANGED, WM_ENDSESSION,
    WM_LBUTTONDBLCLK, WM_POWERBROADCAST, WM_SETTINGCHANGE, WNDCLASSW,
};
use windows_sys::core::w;

/// The taskbar reports with this message what the user does with the tray icon.
pub const ICON: u32 = WM_APP;
const STARTED_AGAIN: u32 = WM_APP + 1;
/// The program has done its last work.
const END: u32 = WM_APP + 2;

const NIN_KEYSELECT: u32 = NIN_SELECT | NINF_KEY;

/// Windows calls `procedure` with nothing but the message, so it finds the way to the program here.
static PROGRAM: OnceLock<Sender<Incoming>> = OnceLock::new();

/// A window that only gets messages would miss the ones that Windows sends to all, so this is a normal one, not shown.
pub fn create(instance: &Instance, program: Sender<Incoming>) -> WindowId {
    PROGRAM.set(program).expect("a program has only one hidden window");
    let class = instance.class();
    // SAFETY: the class name ends with a zero, and `procedure` is there for as long as the program.
    let window = unsafe {
        let module = GetModuleHandleW(ptr::null());
        let kind = WNDCLASSW {
            lpfnWndProc: Some(procedure),
            hInstance: module,
            lpszClassName: class.as_ptr(),
            ..Default::default()
        };
        RegisterClassW(&kind);
        let (no_window, no_menu) = (ptr::null_mut(), ptr::null_mut());
        CreateWindowExW(0, class.as_ptr(), ptr::null(), 0, 0, 0, 0, 0, no_window, no_menu, module, ptr::null())
    };
    assert!(!window.is_null(), "the hidden window could not be created");
    WindowId(window as isize)
}

/// Passes messages on until the program has done its last work.
pub fn run() {
    let mut message = MSG::default();
    // SAFETY: Windows writes each message into the structure, and it is handed on as it is.
    unsafe {
        while GetMessageW(&mut message, ptr::null_mut(), 0, 0) > 0 {
            DispatchMessageW(&message);
        }
    }
}

/// Lets `run` return.
pub fn end(window: WindowId) {
    // SAFETY: a number that is no window makes this call fail.
    unsafe { PostMessageW(window.0 as HWND, END, 0, 0) };
}

/// Tells the Toneflip that is running already that the user has started it again.
pub fn start_again(instance: &Instance) {
    let class = instance.class();
    // It may have started a moment ago, so its window gets five seconds to appear.
    let window = (0..500).find_map(|_| {
        thread::sleep(Duration::from_millis(10));
        // SAFETY: the class name ends with a zero.
        let window = unsafe { FindWindowW(class.as_ptr(), ptr::null()) };
        (!window.is_null()).then_some(window)
    });
    let Some(window) = window else { return };
    let mut process = 0;
    // SAFETY: if the window is gone by now, these calls only fail. Windows writes the process number.
    unsafe {
        GetWindowThreadProcessId(window, &mut process);
        // The user has just started this program, so it may come to the front, and it hands that right on.
        AllowSetForegroundWindow(process);
        PostMessageW(window, STARTED_AGAIN, 0, 0);
    }
}

unsafe extern "system" fn procedure(window: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let incoming = match message {
        ICON if matches!(low(lparam) as u32, NIN_SELECT | NIN_KEYSELECT | WM_CONTEXTMENU) => {
            Incoming::Icon { x: low(wparam as isize).into(), y: low(wparam as isize >> 16).into() }
        }
        ICON if low(lparam) as u32 == WM_LBUTTONDBLCLK => Incoming::IconDoubleClicked,
        STARTED_AGAIN => Incoming::StartedAgain,
        WM_DISPLAYCHANGE => Incoming::DisplaysChanged,
        WM_POWERBROADCAST if wparam == PBT_APMRESUMEAUTOMATIC as WPARAM => Incoming::WokeUp,
        WM_SETTINGCHANGE | WM_DPICHANGED => Incoming::TaskbarChanged,
        WM_CLOSE => Incoming::Quit,
        WM_ENDSESSION if wparam != 0 => {
            tell(Incoming::Quit);
            // Windows ends this process as soon as it has the answer, so the program does its last work before that.
            run();
            stop();
            return 0;
        }
        END => {
            stop();
            return 0;
        }
        _ if message == taskbar_created() => Incoming::TaskbarCreated,
        // WM_QUERYENDSESSION is one of these: Windows' own answer to it is yes.
        // SAFETY: these are the values that came from Windows.
        _ => return unsafe { DefWindowProcW(window, message, wparam, lparam) },
    };
    tell(incoming);
    0
}

/// The lower half of a value. A point on a screen to the left of the main one is negative.
fn low(value: isize) -> i16 {
    value as i16
}

pub fn tell(incoming: Incoming) {
    // Once the program has done its last work, nobody listens any more.
    let _ = PROGRAM.get().map(|program| program.send(incoming));
}

/// Makes the innermost `run` return.
fn stop() {
    // SAFETY: no pointers.
    unsafe { PostQuitMessage(0) };
}

/// The message for a new taskbar has no fixed number.
fn taskbar_created() -> u32 {
    // SAFETY: the name ends with a zero.
    unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) }
}
