//! Opens things outside of Toneflip. The pages can only name one of these, so nothing else can ever be started.

use serde::Deserialize;
use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use tauri::Url;
use windows_sys::Win32::UI::Shell::{SEE_MASK_FLAG_NO_UI, SHELLEXECUTEINFOW, ShellExecuteExW};
use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Target {
    NvidiaPanel,
    DisplaySettings,
    /// Where the profiles are.
    Folder,
    /// The licences of the libraries, next to the program.
    Licences,
    /// A monitor report.
    Report,
}

#[tauri::command]
pub fn open(target: Target, file: Option<String>) {
    let folder = PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()).join("Toneflip");
    let program = std::env::current_exe().unwrap_or_default();
    start(path(target, &folder, &program, &file.unwrap_or_default()).as_os_str());
}

fn path(target: Target, folder: &Path, program: &Path, file: &str) -> PathBuf {
    match target {
        Target::NvidiaPanel => {
            r"shell:AppsFolder\NVIDIACorp.NVIDIAControlPanel_56jybvy8sckqj!NVIDIACorp.NVIDIAControlPanel".into()
        }
        Target::DisplaySettings => "ms-settings:display".into(),
        Target::Folder => folder.into(),
        Target::Licences => program.with_file_name("licences.html"),
        // Only a name counts, so a page can't lead out of this folder.
        Target::Report => folder.join("reports").join(Path::new(file).file_name().unwrap_or_default()),
    }
}

/// Opens a link in the user's browser.
pub fn browse(address: &Url) {
    web_page(address).into_iter().for_each(start);
}

/// Only web pages: other addresses could start a program.
fn web_page(address: &Url) -> Option<&OsStr> {
    (address.scheme() == "https").then(|| address.as_str().as_ref())
}

fn start(what: &OsStr) {
    let what: Vec<u16> = what.encode_wide().chain([0]).collect();
    let mut info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_FLAG_NO_UI,
        lpFile: what.as_ptr(),
        nShow: SW_SHOWNORMAL,
        ..Default::default()
    };
    // SAFETY: the text ends with a zero and lives until the call is over. The structure says its own size.
    unsafe { ShellExecuteExW(&mut info) };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_can_only_open_what_is_on_the_list() {
        let (folder, program) = (Path::new(r"C:\data\Toneflip"), Path::new(r"C:\programs\toneflip-window.exe"));
        let path = |target: &str, file: &str| {
            let target = serde_json::from_str(&format!("{target:?}")).ok()?;
            Some(path(target, folder, program, file).display().to_string())
        };
        assert_eq!(path("folder", "").unwrap(), r"C:\data\Toneflip");
        assert_eq!(path("licences", "").unwrap(), r"C:\programs\licences.html");
        assert_eq!(path("report", "AUS1B5E.txt").unwrap(), r"C:\data\Toneflip\reports\AUS1B5E.txt");
        assert_eq!(path("report", r"..\..\evil.exe").unwrap(), r"C:\data\Toneflip\reports\evil.exe");
        assert_eq!(path("display-settings", "").unwrap(), "ms-settings:display");
        assert!(path("nvidia-panel", "").unwrap().starts_with("shell:AppsFolder"));
        assert_eq!(path("calc.exe", ""), None);
    }

    #[test]
    fn links_lead_only_to_web_pages() {
        let page = |address: &str| web_page(&address.parse().unwrap()).map(OsStr::to_os_string);
        assert_eq!(page("https://example.com/a?b=c"), Some("https://example.com/a?b=c".into()));
        assert_eq!(page("http://example.com/"), None);
        assert_eq!(page("file:///C:/Windows/System32/calc.exe"), None);
    }
}
