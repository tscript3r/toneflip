//! Vibrance and hue on NVIDIA cards. NVIDIA doesn't document these functions, so each one may be missing.

use crate::displays;
use std::ffi::{CString, c_char, c_void};
use std::{mem, ptr};
use toneflip_core::graphics::{Hue, Vibrance};
use toneflip_core::hardware::Colours;
use toneflip_core::names::ScreenId;
use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW};
use windows_sys::{s, w};

/// NVIDIA's handle for a display.
type Display = *mut c_void;
type Find = unsafe extern "C" fn(id: u32) -> *const c_void;
type Start = unsafe extern "C" fn() -> i32;
type FindDisplay = unsafe extern "C" fn(name: *const c_char, display: *mut Display) -> i32;
type Read = unsafe extern "C" fn(display: Display, output: u32, info: *mut u32) -> i32;
type Write = unsafe extern "C" fn(display: Display, output: u32, level: u32) -> i32;

const START: u32 = 0x0150_E828;
const FIND_DISPLAY: u32 = 0x35C2_9134;
const READ_VIBRANCE: u32 = 0x4085_DE45;
const SET_VIBRANCE: u32 = 0x1724_09B4;
const READ_HUE: u32 = 0x95B6_4341;
const SET_HUE: u32 = 0xF5A0_F22C;
const HIGHEST_VIBRANCE: f64 = 63.0;

/// None: this PC has no NVIDIA card, or its driver did not start.
pub struct Nvidia(Option<Find>);

impl Nvidia {
    pub fn new() -> Nvidia {
        Nvidia(start())
    }

    fn display(&self, screen: &ScreenId) -> Option<Display> {
        let find = self.function(FIND_DISPLAY)?;
        let name = CString::new(displays::place(screen)?.display).ok()?;
        let mut display = ptr::null_mut();
        // SAFETY: this id belongs to a function of this type. The name ends with a zero.
        let done = unsafe { mem::transmute::<*const c_void, FindDisplay>(find)(name.as_ptr(), &mut display) };
        (done == 0).then_some(display)
    }

    fn function(&self, id: u32) -> Option<*const c_void> {
        // SAFETY: the driver answers any number, with zero for one that it does not know.
        let found = unsafe { self.0?(id) };
        (!found.is_null()).then_some(found)
    }

    /// Asks for a structure of `N` numbers. The second one is the present level.
    fn read<const N: usize>(&self, screen: &ScreenId, id: u32) -> Option<u32> {
        let (read, display) = (self.function(id)?, self.display(screen)?);
        let mut info = [0u32; N];
        info[0] = size_of_val(&info) as u32 | 1 << 16;
        // SAFETY: both reading functions have this type. The first number tells the driver the structure's size.
        let done = unsafe { mem::transmute::<*const c_void, Read>(read)(display, 0, info.as_mut_ptr()) };
        (done == 0).then_some(info[1])
    }

    fn write(&self, screen: &ScreenId, id: u32, level: u32) {
        if let (Some(write), Some(display)) = (self.function(id), self.display(screen)) {
            // SAFETY: both writing functions have this type.
            unsafe { mem::transmute::<*const c_void, Write>(write)(display, 0, level) };
        }
    }
}

fn start() -> Option<Find> {
    // SAFETY: only the driver's own file in the Windows folder is loaded. It stays loaded while the program runs.
    let find = unsafe {
        let library = LoadLibraryExW(w!("nvapi64.dll"), ptr::null_mut(), LOAD_LIBRARY_SEARCH_SYSTEM32);
        if library.is_null() {
            return None;
        }
        // The one function that this file exports has this type.
        mem::transmute::<unsafe extern "system" fn() -> isize, Find>(GetProcAddress(
            library,
            s!("nvapi_QueryInterface"),
        )?)
    };
    let start = Nvidia(Some(find)).function(START)?;
    // SAFETY: this id belongs to a function of this type.
    (unsafe { mem::transmute::<*const c_void, Start>(start)() } == 0).then_some(find)
}

impl Colours for Nvidia {
    fn vibrance(&mut self, screen: &ScreenId) -> Option<Vibrance> {
        let level = self.read::<4>(screen, READ_VIBRANCE)?;
        Vibrance::new((50.0 + f64::from(level) / HIGHEST_VIBRANCE * 50.0).round() as u16)
    }

    fn set_vibrance(&mut self, screen: &ScreenId, value: Vibrance) {
        let level = (f64::from(value.get()) - 50.0) / 50.0 * HIGHEST_VIBRANCE;
        self.write(screen, SET_VIBRANCE, level.round() as u32);
    }

    fn hue(&mut self, screen: &ScreenId) -> Option<Hue> {
        Hue::new(self.read::<3>(screen, READ_HUE)? as u16)
    }

    fn set_hue(&mut self, screen: &ScreenId, value: Hue) {
        self.write(screen, SET_HUE, value.get().into());
    }
}
