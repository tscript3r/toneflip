//! Whether Windows starts Toneflip when the user signs in.

use crate::text::to_wide;
use std::{env, ptr};
use toneflip_hardware::registry::{self, Root};
use windows_sys::Win32::Foundation::ERROR_SUCCESS;
use windows_sys::Win32::System::Registry::{
    HKEY_CURRENT_USER, REG_SZ, RRF_RT_ANY, RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW,
};

/// Toneflip's value has this name in both keys.
const NAME: &str = "Toneflip";

pub struct Autostart {
    /// The programs that Windows starts.
    pub run: Key,
    /// What the user has chosen for them in Windows' own settings.
    pub approved: Key,
}

impl Autostart {
    pub fn is_on(&self) -> bool {
        self.run.has(NAME) && !self.is_refused()
    }

    /// Windows sets an odd first byte when the user turns a program off.
    fn is_refused(&self) -> bool {
        let choice = registry::bytes(Root::User, &self.approved.0, NAME).unwrap_or_default();
        choice.first().is_some_and(|first| first % 2 == 1)
    }

    /// Turns it on for this program file, or off. An older choice in Windows' settings no longer counts.
    pub fn set(&self, on: bool) {
        if on {
            let file = env::current_exe().unwrap_or_default();
            self.run.write(NAME, &format!(r#""{}" --background"#, file.display()));
        } else {
            self.run.delete(NAME);
        }
        self.approved.delete(NAME);
    }
}

/// A key in the user's half of the registry.
pub struct Key(String);

impl Key {
    pub fn new(path: &str) -> Key {
        Key(path.to_owned())
    }

    fn has(&self, name: &str) -> bool {
        let (key, name) = (to_wide(&self.0), to_wide(name));
        let (none, no_size) = (ptr::null_mut(), ptr::null_mut());
        // SAFETY: both names end with a zero. Nothing is asked for but whether the value is there.
        let result = unsafe {
            RegGetValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr(), RRF_RT_ANY, ptr::null_mut(), none, no_size)
        };
        result == ERROR_SUCCESS
    }

    fn write(&self, name: &str, text: &str) {
        let (key, name, text) = (to_wide(&self.0), to_wide(name), to_wide(text));
        // SAFETY: all three end with a zero, and the size is that of the whole text in bytes.
        unsafe {
            let size = size_of_val(&text[..]) as u32;
            RegSetKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr(), REG_SZ, text.as_ptr().cast(), size)
        };
    }

    fn delete(&self, name: &str) {
        let (key, name) = (to_wide(&self.0), to_wide(name));
        // SAFETY: both names end with a zero.
        unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr()) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows_sys::Win32::System::Registry::{REG_BINARY, RegDeleteTreeW};

    /// Keys of its own, which are deleted when the test ends.
    struct TestKeys(String);

    impl Drop for TestKeys {
        fn drop(&mut self) {
            let key = to_wide(&self.0);
            // SAFETY: the name ends with a zero.
            unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, key.as_ptr()) };
        }
    }

    #[test]
    fn both_the_entry_and_windows_own_switch_decide() {
        let keys = TestKeys(format!(r"Software\Toneflip-test-unit-{}", std::process::id()));
        let autostart = Autostart {
            run: Key::new(&format!(r"{}\Run", keys.0)),
            approved: Key::new(&format!(r"{}\Approved", keys.0)),
        };
        assert!(!autostart.is_on());
        autostart.set(false);
        assert!(!autostart.is_on(), "nothing to delete");
        autostart.set(true);
        assert!(autostart.is_on());

        let choose = |first: u8| {
            let (key, name, choice) = (to_wide(&autostart.approved.0), to_wide(NAME), [first, 0, 0, 0]);
            // SAFETY: both names end with a zero, and the choice is four bytes long.
            unsafe {
                RegSetKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr(), REG_BINARY, choice.as_ptr().cast(), 4)
            };
            autostart.is_on()
        };
        assert_eq!([2, 3, 6, 7].map(choose), [true, false, true, false]);
        autostart.set(true);
        assert!(autostart.is_on(), "Windows' switch is no longer off");
        assert!(!autostart.approved.has(NAME));
        autostart.set(false);
        assert!(!autostart.is_on());
    }
}
