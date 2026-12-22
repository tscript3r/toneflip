//! Where this Toneflip keeps its things. A fake PC has places of its own, so that it never meets the real program.

use crate::autostart::Autostart;
use crate::instance::Instance;
use std::env;
use std::path::PathBuf;
use std::time::Duration;

pub struct Place {
    /// For the profiles and the reports.
    pub folder: PathBuf,
    pub instance: Instance,
    pub autostart: Autostart,
    pub window_program: PathBuf,
    /// The time between two looks at the windows.
    pub between_looks: Duration,
}

/// Toneflip's folder in the user's own data.
pub fn folder() -> PathBuf {
    PathBuf::from(env::var_os("APPDATA").expect("Windows gives every user this folder")).join("Toneflip")
}

/// The window program is next to this one.
pub fn window_program() -> PathBuf {
    env::current_exe().unwrap_or_default().with_file_name("toneflip-window.exe")
}
