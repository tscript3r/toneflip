//! The switching test: the real `toneflip.exe` and this PC's monitors, while a small program of our own stands in for
//! a game. Run it with `npm run check:hardware`.
//!
//! It refuses to run while Toneflip or a game with BattlEye is running, and puts everything back.

use std::fs;
use std::io::{BufRead, BufReader, Lines, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdout, Command, Stdio};
use std::time::{Duration, Instant};
use toneflip_core::apply::{Sending, capture};
use toneflip_core::before::Before;
use toneflip_core::config::{Config, Known};
use toneflip_core::description::Description;
use toneflip_core::graphics::{Graphics, Vibrance};
use toneflip_core::hardware::Hardware;
use toneflip_core::library;
use toneflip_core::line::Line;
use toneflip_core::look::Look;
use toneflip_core::names::ScreenId;
use toneflip_core::store::Store;
use toneflip_hardware::{hardware, is_running};

const HANDS_OFF: [&str; 4] = ["EscapeFromTarkov.exe", "EscapeFromTarkovArena.exe", "BEService.exe", "toneflip.exe"];
/// `npm run check` builds it from `e2e/stand-in-game.cs`.
const STAND_IN: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../target/stand-in/stand-in-game.exe");
const RUN: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";

struct StandIn {
    program: Child,
    answers: Lines<BufReader<ChildStdout>>,
}

impl StandIn {
    fn start() -> StandIn {
        let mut program = Command::new(STAND_IN)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .expect("run `npm run check` first: it builds the stand-in game");
        let answers = BufReader::new(program.stdout.take().unwrap()).lines();
        StandIn { program, answers }
    }

    fn does(&mut self, order: &str) {
        writeln!(self.program.stdin.as_mut().unwrap(), "{order}").unwrap();
        self.answers.next().expect("the stand-in game ended").unwrap();
    }
}

/// Everything that has to be put back, also when a check fails halfway.
struct Desk {
    hardware: Hardware,
    screen: ScreenId,
    description: Description,
    desktop: Look,
    vibrance: Option<Vibrance>,
    autostart: Option<String>,
    folder: PathBuf,
    tray: Child,
    game: StandIn,
}

impl Desk {
    /// Starts Toneflip with a profile for the stand-in game.
    fn new(look: impl FnOnce(&Description, &Look) -> Look) -> (Desk, Look) {
        assert!(!is_running(&HANDS_OFF), "Toneflip or a game with an anti-cheat is running");
        let mut hardware = hardware();
        let connected = hardware.displays.connected();
        let described = connected.iter().find_map(|found| Some((found.screen.clone(), library::find(&found.model)?)));
        let (screen, description) = described.expect("no connected monitor has a description file");
        let desktop = capture(&mut Line::new(&mut hardware, &screen), &description).expect("no answer");
        let look = look(&description, &desktop);

        let model = &description.model;
        let known = Known { allowed: true, used: true, ..Known::default() };
        let mut config = Config {
            welcomed: true,
            desktop: [(model.clone(), desktop.clone())].into(),
            monitors: [(model.clone(), known)].into(),
            ..Config::default()
        };
        config.add_game("Stand-in", "stand-in-game.exe", [(model.clone(), look.clone())].into()).unwrap();
        let folder = std::env::temp_dir().join(format!("toneflip-switching-{}", std::process::id()));
        Store::new(&folder.join("Toneflip")).save(&config).unwrap();

        let autostart = autostart();
        let vibrance = hardware.colours.vibrance(&screen);
        let mut tray = Command::new(env!("CARGO_BIN_EXE_toneflip"));
        let tray = tray.arg("--background").env("APPDATA", &folder).spawn().unwrap();
        let game = StandIn::start();
        (Desk { hardware, screen, description, desktop, vibrance, autostart, folder, tray, game }, look)
    }

    /// Waits until the monitor and the graphics card show a look, and says how long that took.
    fn wait_for(&mut self, look: &Look) -> Duration {
        let code = self.description.picture_mode.as_ref().expect("a monitor with picture modes").code;
        let vibrance = if look.graphics.on { Some(look.graphics.vibrance) } else { self.vibrance };
        let start = Instant::now();
        loop {
            let mode = Line::new(&mut self.hardware, &self.screen).read(code).map(|reading| reading.level);
            if mode == look.mode && self.hardware.colours.vibrance(&self.screen) == vibrance {
                return start.elapsed();
            }
            assert!(
                start.elapsed() < Duration::from_secs(10),
                "the picture mode is {mode:?} instead of {:?}",
                look.mode
            );
        }
    }

    fn looks_as_before(&mut self) -> bool {
        capture(&mut Line::new(&mut self.hardware, &self.screen), &self.description).as_ref() == Some(&self.desktop)
    }
}

impl Drop for Desk {
    fn drop(&mut self) {
        let _ = self.tray.kill();
        let _ = self.game.program.kill();
        let (description, before) = (&self.description, &mut Before::default());
        let sending = Sending { description, before, known: None, read_all: true, replaced: &|| false };
        sending.apply(&mut Line::new(&mut self.hardware, &self.screen), &self.desktop);
        self.vibrance.into_iter().for_each(|value| self.hardware.colours.set_vibrance(&self.screen, value));
        if let Some(value) = &self.autostart {
            let _ = Command::new("reg").args(["add", RUN, "/v", "Toneflip", "/d", value, "/f"]).output();
        }
        let _ = fs::remove_dir_all(&self.folder);
    }
}

/// The autostart entry of an installed Toneflip. A start of any other copy moves it to that copy.
fn autostart() -> Option<String> {
    let found = Command::new("reg").args(["query", RUN, "/v", "Toneflip"]).output().unwrap();
    let text = String::from_utf8_lossy(&found.stdout).into_owned();
    text.split_once("REG_SZ").map(|(_, value)| value.trim().to_owned())
}

#[test]
#[ignore = "changes the real monitor for half a minute"]
fn a_game_gets_its_picture_and_the_desktop_profile_comes_back() {
    // Another picture mode as it is, so there is nothing to put back inside of it.
    let (mut desk, game) = Desk::new(|description, desktop| {
        let modes = &description.picture_mode.as_ref().expect("a monitor with picture modes").modes;
        let mode = modes.iter().map(|mode| mode.level).find(|&level| Some(level) != desktop.mode);
        let graphics = Graphics { on: true, vibrance: Vibrance::new(60).unwrap(), ..Graphics::default() };
        Look { mode, graphics, ..Look::default() }
    });
    let desktop = desk.desktop.clone();
    for (orders, look) in [
        (["show", "front"].as_slice(), &game),
        (&["hide"], &desktop),
        (&["show", "front"], &game),
        (&["minimise"], &desktop),
        (&["restore", "front"], &game),
        (&["move"], &desktop),
        (&["move"], &game),
        (&["cover"], &desktop),
        (&["uncover"], &game),
        (&["close"], &desktop),
        (&["show", "front"], &game),
    ] {
        orders.iter().for_each(|order| desk.game.does(order));
        let time = desk.wait_for(look);
        println!("{}: {:.1} s", orders[0], time.as_secs_f32());
        assert!(look == &game || desk.looks_as_before());
    }
    // Quitting while the game is visible brings the Desktop profile back first.
    desk.game.does("post Toneflip 16 0 0");
    let start = Instant::now();
    while desk.tray.try_wait().unwrap().is_none() {
        assert!(start.elapsed() < Duration::from_secs(10), "Toneflip did not end");
        std::thread::sleep(Duration::from_millis(20));
    }
    println!("quit: {:.1} s", start.elapsed().as_secs_f32());
    assert!(desk.looks_as_before());
    assert_eq!(desk.hardware.colours.vibrance(&desk.screen), desk.vibrance);
}
