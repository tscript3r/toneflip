//! Reading the registry. Nothing in this crate writes to it.

use crate::text::to_wide;
use std::ptr;
use windows_sys::Win32::Foundation::ERROR_SUCCESS;
use windows_sys::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, REG_VALUE_TYPE, RRF_RT_REG_BINARY, RRF_RT_REG_DWORD,
    RegCloseKey, RegEnumKeyExW, RegGetValueW, RegOpenKeyExW,
};

/// The two halves of the registry.
#[derive(Clone, Copy)]
pub enum Root {
    User,
    Machine,
}

impl Root {
    fn handle(self) -> HKEY {
        match self {
            Root::User => HKEY_CURRENT_USER,
            Root::Machine => HKEY_LOCAL_MACHINE,
        }
    }
}

fn value(root: Root, key: &str, name: &str, kind: REG_VALUE_TYPE, buffer: &mut [u8]) -> Option<usize> {
    let (key, name, mut size) = (to_wide(key), to_wide(name), buffer.len() as u32);
    // SAFETY: both names end with a zero, and `size` is the buffer's length.
    let result = unsafe {
        let buffer = buffer.as_mut_ptr().cast();
        RegGetValueW(root.handle(), key.as_ptr(), name.as_ptr(), kind, ptr::null_mut(), buffer, &mut size)
    };
    (result == ERROR_SUCCESS).then_some(size as usize)
}

pub fn number(root: Root, key: &str, name: &str) -> Option<u32> {
    let mut bytes = [0; 4];
    value(root, key, name, RRF_RT_REG_DWORD, &mut bytes)?;
    Some(u32::from_le_bytes(bytes))
}

pub fn bytes(root: Root, key: &str, name: &str) -> Option<Vec<u8>> {
    let mut bytes = vec![0; 4096];
    let size = value(root, key, name, RRF_RT_REG_BINARY, &mut bytes)?;
    bytes.truncate(size);
    Some(bytes)
}

/// The names of the keys inside a key.
pub fn keys(root: Root, key: &str) -> Vec<String> {
    let (key, mut open) = (to_wide(key), ptr::null_mut());
    // SAFETY: the name ends with a zero, and Windows writes the opened key into `open`.
    if unsafe { RegOpenKeyExW(root.handle(), key.as_ptr(), 0, KEY_READ, &mut open) } != ERROR_SUCCESS {
        return Vec::new();
    }
    let name = |index| {
        let mut buffer = [0u16; 256];
        let mut length = buffer.len() as u32;
        // SAFETY: `length` is the buffer's length. The other pieces of information are not asked for.
        let result = unsafe {
            let (none, no_time) = (ptr::null_mut(), ptr::null_mut());
            RegEnumKeyExW(open, index, buffer.as_mut_ptr(), &mut length, ptr::null(), none, ptr::null_mut(), no_time)
        };
        (result == ERROR_SUCCESS).then(|| String::from_utf16_lossy(&buffer[..length as usize]))
    };
    let names = (0..).map_while(name).collect();
    // SAFETY: the key was opened above and is not used after this.
    unsafe { RegCloseKey(open) };
    names
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_every_windows_has() {
        let version = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion";
        assert_eq!(number(Root::Machine, version, "CurrentMajorVersionNumber"), Some(10));
        assert!(bytes(Root::Machine, version, "DigitalProductId").is_some_and(|bytes| !bytes.is_empty()));
        assert!(keys(Root::User, "Control Panel").contains(&"Desktop".to_owned()));
        assert_eq!(number(Root::Machine, version, "Toneflip"), None);
        assert_eq!(bytes(Root::Machine, "Toneflip", "Toneflip"), None);
        assert_eq!(keys(Root::User, "Toneflip"), [""; 0]);
    }
}
