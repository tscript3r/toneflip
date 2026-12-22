//! The monitors' own settings, through the display cable (DDC/CI).

use crate::displays;
use std::collections::HashMap;
use std::ptr;
use toneflip_core::code::{Code, Level};
use toneflip_core::hardware::{Monitors, Reading};
use toneflip_core::names::ScreenId;
use windows_sys::Win32::Devices::Display::*;
use windows_sys::Win32::Foundation::HANDLE;

/// Keeps a handle for each monitor that answers.
#[derive(Default)]
pub struct Ddc(HashMap<ScreenId, Handle>);

struct Handle(HANDLE);

impl Drop for Handle {
    fn drop(&mut self) {
        // SAFETY: this is the handle's only owner.
        unsafe { DestroyPhysicalMonitor(self.0) };
    }
}

impl Ddc {
    /// Runs one command. A failed one drops the handle, because Windows gives a monitor a new one when it comes back.
    fn call<T>(&mut self, screen: &ScreenId, command: impl FnOnce(HANDLE) -> Option<T>) -> Option<T> {
        if !self.0.contains_key(screen) {
            self.0.insert(screen.clone(), open(screen)?);
        }
        let result = command(self.0[screen].0);
        if result.is_none() {
            self.0.remove(screen);
        }
        result
    }
}

fn open(screen: &ScreenId) -> Option<Handle> {
    let place = displays::place(screen)?;
    let mut count = 0;
    // SAFETY: Windows only writes the number.
    if unsafe { GetNumberOfPhysicalMonitorsFromHMONITOR(place.handle, &mut count) } == 0 {
        return None;
    }
    let empty = PHYSICAL_MONITOR { hPhysicalMonitor: ptr::null_mut(), szPhysicalMonitorDescription: [0; 128] };
    let mut found = vec![empty; count as usize];
    // SAFETY: the list has the length that is passed with it.
    if unsafe { GetPhysicalMonitorsFromHMONITOR(place.handle, count, found.as_mut_ptr()) } == 0 {
        return None;
    }
    // The structure is packed, so its handle is copied out. Every handle gets an owner, also the ones not needed.
    let mut handles: Vec<Handle> = found.iter().map(|monitor| Handle({ monitor.hPhysicalMonitor })).collect();
    (place.index < handles.len()).then(|| handles.swap_remove(place.index))
}

impl Monitors for Ddc {
    fn capabilities(&mut self, screen: &ScreenId) -> Option<String> {
        self.call(screen, |handle| {
            let mut length = 0;
            // SAFETY: Windows only writes the number.
            if unsafe { GetCapabilitiesStringLength(handle, &mut length) } == 0 {
                return None;
            }
            let mut text = vec![0u8; length as usize];
            // SAFETY: the buffer has the length that is passed with it.
            let done = unsafe { CapabilitiesRequestAndCapabilitiesReply(handle, text.as_mut_ptr(), length) };
            let end = text.iter().position(|&byte| byte == 0).unwrap_or(text.len());
            (done != 0).then(|| String::from_utf8_lossy(&text[..end]).into_owned())
        })
    }

    fn read(&mut self, screen: &ScreenId, code: Code) -> Option<Reading> {
        self.call(screen, |handle| {
            let (mut kind, mut level, mut highest) = (0, 0, 0);
            // SAFETY: Windows only writes the three numbers.
            let done =
                unsafe { GetVCPFeatureAndVCPFeatureReply(handle, code.get(), &mut kind, &mut level, &mut highest) };
            (done != 0).then_some(Reading { level: Level(level as u16), highest: Level(highest as u16) })
        })
    }

    fn write(&mut self, screen: &ScreenId, code: Code, level: Level) {
        self.call(screen, |handle| {
            // SAFETY: the handle belongs to a connected monitor. A blocked code can't become a `Code`.
            (unsafe { SetVCPFeature(handle, code.get(), level.0.into()) } != 0).then_some(())
        });
    }
}
