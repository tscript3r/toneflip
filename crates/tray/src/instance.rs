//! Only one Toneflip runs for a user.

use crate::text::to_wide;
use std::ptr;
use windows_sys::Win32::Foundation::{ERROR_SUCCESS, GetLastError};
use windows_sys::Win32::System::Threading::CreateMutexW;

/// The name that the running Toneflip holds. Its hidden window has the same one, so that a second start finds it.
pub struct Instance(String);

impl Instance {
    pub fn new(name: &str) -> Instance {
        Instance(name.to_owned())
    }

    /// Takes the name until this program ends. False: another program has it.
    pub fn take(&self) -> bool {
        let name = to_wide(&format!(r"Local\{}", self.0));
        // SAFETY: the name ends with a zero. Nobody closes the handle, so Windows does it when the program ends.
        unsafe { !CreateMutexW(ptr::null(), 0, name.as_ptr()).is_null() && GetLastError() == ERROR_SUCCESS }
    }

    /// The class of the hidden window.
    pub fn class(&self) -> Vec<u16> {
        to_wide(&self.0)
    }
}
