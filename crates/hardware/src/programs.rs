//! The names of running programs. They come from Windows' own list, so no program is ever opened.

use crate::text::from_wide;
use std::collections::HashMap;
use std::mem;
use toneflip_core::names::ProgramName;
use windows_sys::Win32::Foundation::CloseHandle;
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};

/// Every running program by its process number.
pub fn running() -> HashMap<u32, String> {
    let mut programs = HashMap::new();
    // SAFETY: the structure is plain numbers and a text, which may be zero.
    let mut entry: PROCESSENTRY32W = unsafe { mem::zeroed() };
    entry.dwSize = size_of::<PROCESSENTRY32W>() as u32;
    // SAFETY: the list is used and closed only here, and `entry` says how large it is. Without a list, the calls only fail.
    unsafe {
        let list = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        let mut more = Process32FirstW(list, &mut entry);
        while more != 0 {
            programs.insert(entry.th32ProcessID, from_wide(&entry.szExeFile));
            more = Process32NextW(list, &mut entry);
        }
        CloseHandle(list);
    }
    programs
}

/// Whether one of these programs is running.
pub fn is_running(names: &[&str]) -> bool {
    let names: Vec<_> = names.iter().map(|name| ProgramName::new(name)).collect();
    running().values().any(|program| names.contains(&ProgramName::new(program)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_running_programs_by_name() {
        let own = std::env::current_exe().unwrap().file_name().unwrap().to_string_lossy().into_owned();
        assert_eq!(running().get(&std::process::id()), Some(&own));
        assert!(is_running(&["nothing.exe", &own.to_uppercase()]));
        assert!(!is_running(&["nothing.exe"]));
    }
}
