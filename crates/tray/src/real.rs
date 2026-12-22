//! The real PC. No test may start this: it switches the user's own monitors and writes the real autostart entry.

use crate::autostart::{Autostart, Key};
use crate::instance::Instance;
use crate::place::{self, Place};
use std::time::Duration;
use toneflip_hardware::OpenWindows;

pub use toneflip_hardware::{hardware, sliders};

pub fn windows() -> OpenWindows {
    OpenWindows::default()
}

pub fn place() -> Place {
    Place {
        folder: place::folder(),
        instance: Instance::new("Toneflip"),
        autostart: Autostart {
            run: Key::new(r"Software\Microsoft\Windows\CurrentVersion\Run"),
            approved: Key::new(r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run"),
        },
        window_program: place::window_program(),
        between_looks: Duration::from_millis(500),
    }
}
