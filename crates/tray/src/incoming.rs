//! Everything that can happen to the program. The other threads only tell it, and `program.rs` decides what to do.

use toneflip_core::protocol::Command;
use toneflip_core::worker::Event;

pub enum Incoming {
    /// The user selected the tray icon, which is at this point of the screen.
    Icon {
        x: i32,
        y: i32,
    },
    /// It comes after the `Icon` of the first click.
    IconDoubleClicked,
    /// The user started Toneflip again.
    StartedAgain,
    DisplaysChanged,
    /// The PC has slept.
    WokeUp,
    /// The taskbar may have another colour or size.
    TaskbarChanged,
    /// There is a new taskbar, which knows nothing about the tray icon.
    TaskbarCreated,
    Quit,
    Hardware(Event),
    HardwareEnded,
    /// From the window program with this process number.
    Window(u32, Command),
    WindowEnded(u32),
}
