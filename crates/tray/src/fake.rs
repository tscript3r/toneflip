//! A fake PC for tests. The folder in `TONEFLIP_FAKE` says what it has, and gets what was sent to it:
//!
//! - `world.json` holds the `monitors` and the `windows` of a `World`. A part that is missing stays as it is.
//! - `writes.log` gets everything that was sent to a monitor or to the graphics card.
//! - The standard output gets a line for each look at the windows: the `turn` in the `world.json` that this look saw.
//!   So a test knows how far the program is, and never has to wait for a fixed time.
//!
//! `TONEFLIP_FAKE_WINDOW` can name another program to start as the window program.

use crate::autostart::{Autostart, Key};
use crate::incoming::Incoming;
use crate::instance::Instance;
use crate::message_window;
use crate::place::{self, Place};
use serde_json::Value;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::PathBuf;
use std::sync::LazyLock;
use std::time::Duration;
use std::{env, thread};
use toneflip_core::fake::Fake;
use toneflip_core::front::{Window, WindowId, Windows};
use toneflip_core::hardware::{Clock, Hardware};
use toneflip_core::names::{ProgramName, ScreenId};

static PC: LazyLock<Fake> = LazyLock::new(Fake::default);

fn folder() -> PathBuf {
    env::var_os("TONEFLIP_FAKE").expect("a test build needs the folder of a fake PC").into()
}

/// Every fake PC has its own places, so tests can run side by side and never meet the real program.
pub fn place() -> Place {
    let name = format!("Toneflip-test-{}", folder().file_name().unwrap_or_default().display());
    Place {
        folder: place::folder(),
        autostart: Autostart {
            run: Key::new(&format!(r"Software\{name}\Run")),
            approved: Key::new(&format!(r"Software\{name}\StartupApproved\Run")),
        },
        instance: Instance::new(&name),
        window_program: env::var_os("TONEFLIP_FAKE_WINDOW").map_or_else(place::window_program, PathBuf::from),
        between_looks: Duration::from_millis(20),
    }
}

pub fn hardware() -> Hardware {
    Hardware { clock: Box::new(RealPauses), ..PC.hardware() }
}

pub fn sliders() -> Vec<(String, u16)> {
    Vec::new()
}

pub fn windows() -> Desk {
    let mut desk = Desk { folder: folder(), world: String::new(), turn: Value::Null };
    desk.follow();
    desk
}

/// A pause takes its time here. So a monitor that misses a command is slow, as it would be on a desk.
struct RealPauses;

impl Clock for RealPauses {
    fn now(&self) -> Duration {
        PC.now()
    }

    fn pause(&mut self, time: Duration) {
        thread::sleep(time);
        PC.clone().pause(time);
    }
}

/// The windows of the fake PC. With every look at them, it also follows its folder.
pub struct Desk {
    folder: PathBuf,
    /// The `world.json` that is in use.
    world: String,
    turn: Value,
}

impl Desk {
    fn follow(&mut self) {
        let text = fs::read_to_string(self.folder.join("world.json")).unwrap_or_default();
        // A file that is only half written is no JSON yet. The next look reads it again.
        if text != self.world
            && let Ok(mut new) = serde_json::from_str::<Value>(&text)
        {
            let (monitors, windows) = (new["monitors"].take(), new["windows"].take());
            if !monitors.is_null() {
                PC.world().monitors = serde_json::from_value(monitors).expect("the monitors in world.json");
            }
            if !windows.is_null() {
                PC.world().windows = serde_json::from_value(windows).expect("the windows in world.json");
            }
            (self.world, self.turn) = (text, new["turn"].take());
        }
        let writes: String = PC.take_writes().into_iter().map(|write| write + "\n").collect();
        if !writes.is_empty() {
            let log = File::options().append(true).create(true).open(self.folder.join("writes.log"));
            log.and_then(|mut log| log.write_all(writes.as_bytes())).expect("the log of the fake PC");
        }
    }
}

impl Windows for Desk {
    fn front(&mut self) -> Option<Window> {
        self.follow();
        // When nobody listens any more, the test is gone, and nobody else would end this program.
        writeln!(io::stdout(), "{}", self.turn).unwrap_or_else(|_| message_window::tell(Incoming::Quit));
        PC.clone().front()
    }

    fn shown_on(&mut self, window: WindowId) -> Option<ScreenId> {
        PC.clone().shown_on(window)
    }

    fn open(&mut self) -> Vec<Window> {
        PC.clone().open()
    }

    fn running(&mut self) -> Vec<ProgramName> {
        PC.clone().running()
    }
}

impl Drop for Desk {
    /// Everything that was sent since the last look is in the log too.
    fn drop(&mut self) {
        self.follow();
    }
}
