//! The hardware test: this PC's real monitors and graphics card. Run it with `npm run check:hardware`.
//!
//! It is not part of the usual check, because it changes the picture for half a minute and needs a monitor that has a
//! description file. It refuses to run while a game with BattlEye is running, and puts everything back.

use std::num::NonZeroU16;
use std::time::Duration;
use toneflip_core::apply::{Applied, Ended, Sending, capture};
use toneflip_core::before::Before;
use toneflip_core::code::{Code, Level};
use toneflip_core::description::{Description, Scale};
use toneflip_core::front::Windows;
use toneflip_core::graphics::{Gamma, Graphics, Hue, Vibrance};
use toneflip_core::hardware::{Connected, Hardware};
use toneflip_core::library;
use toneflip_core::line::{Line, TRIES, Written, retry};
use toneflip_core::look::{Levels, Look};
use toneflip_core::names::{ScreenId, SettingId};
use toneflip_core::ramp::Ramp;
use toneflip_hardware::{OpenWindows, hardware, is_running, sliders};

const HANDS_OFF: [&str; 3] = ["EscapeFromTarkov.exe", "EscapeFromTarkovArena.exe", "BEService.exe"];

/// The first connected monitor that has a description file.
fn described(hardware: &mut Hardware) -> (ScreenId, Description) {
    assert!(!is_running(&HANDS_OFF), "a game with an anti-cheat is running: try again later");
    let connected = hardware.displays.connected();
    let described = |found: &Connected| Some((found.screen.clone(), library::find(&found.model)?));
    connected.iter().find_map(described).expect("no connected monitor has a description file")
}

#[test]
#[ignore = "needs the real monitors"]
fn everything_can_be_read() {
    let mut hardware = hardware();
    let (screen, description) = described(&mut hardware);
    for found in hardware.displays.connected() {
        let id = &found.screen;
        println!("{found:?}");
        // As in Toneflip: after a change of the picture mode, the ASUS refuses this for another 0.4 s.
        let (clock, monitors) = (&mut *hardware.clock, &mut hardware.monitors);
        let answer = retry(clock, TRIES, || monitors.capabilities(id)).expect("no capabilities");
        assert!(answer.contains("vcp("), "{answer}");
        let time = Line::new(&mut hardware, id).time(Code::BRIGHTNESS).expect("no answer");
        let (colours, ramp) = (&mut hardware.colours, hardware.ramps.ramp(id).expect("no gamma ramp"));
        println!("  answers in {time:?}, {:?}, {:?}", colours.vibrance(id), colours.hue(id));
        println!("  neutral ramp: {}", ramp.is_like(&Ramp::linear()));
        assert!(time < Duration::from_millis(500));
    }
    let look = capture(&mut Line::new(&mut hardware, &screen), &description).expect("no answer");
    println!("{} shows {look:?}", description.name);
    println!("NVIDIA's own sliders: {:?}", sliders());
    let gone = ScreenId::new("gone");
    assert_eq!(hardware.monitors.read(&gone, Code::BRIGHTNESS), None);
    assert_eq!((hardware.colours.vibrance(&gone), hardware.ramps.ramp(&gone)), (None, None));

    let mut windows = OpenWindows::default();
    let front = windows.front().expect("no front window");
    println!("In front: {front:?}");
    assert_eq!(windows.shown_on(front.id), Some(front.screen.clone()));
    let open = windows.open();
    assert!(open.iter().any(|window| window.id == front.id && window.program == front.program));
    assert!(
        open.iter().all(|window| window.class != "Progman"),
        "the desktop is not a program that the user has opened"
    );
}

/// Puts the monitor back, also when a check fails halfway.
struct Monitor {
    hardware: Hardware,
    screen: ScreenId,
    description: Description,
    before: Before,
    start: Look,
    /// The picture mode that is used for trying things, with its levels.
    trial: Look,
}

impl Monitor {
    fn line(&mut self) -> Line<'_> {
        Line::new(&mut self.hardware, &self.screen)
    }

    fn level(&mut self, id: &SettingId) -> Level {
        let code = self.description.setting(id).expect("a setting of this monitor").code;
        self.line().read(code).expect("no answer").level
    }

    fn write(&mut self, id: &SettingId, level: Level) -> Option<Written> {
        let code = self.description.setting(id).expect("a setting of this monitor").code;
        self.line().write(code, level)
    }

    /// Every setting's level, also of those that can't be changed right now. The picture mode must still be the same.
    fn all(&mut self) -> Levels {
        let code = self.description.picture_mode.as_ref().expect("a monitor with picture modes").code;
        assert_eq!(self.line().read(code).map(|reading| reading.level), self.trial.mode, "the picture mode changed");
        let ids: Vec<_> = self.description.settings.iter().map(|setting| setting.id.clone()).collect();
        ids.into_iter().map(|id| (id.clone(), self.level(&id))).collect()
    }

    /// The same way as in Toneflip.
    fn show(&mut self, look: &Look) -> Applied {
        let (description, before) = (&self.description, &mut self.before);
        let sending = Sending { description, before, known: None, read_all: false, replaced: &|| false };
        sending.apply(&mut Line::new(&mut self.hardware, &self.screen), look)
    }
}

impl Drop for Monitor {
    fn drop(&mut self) {
        self.show(&self.trial.clone());
        self.show(&self.start.clone());
    }
}

fn other_level(scale: &Scale, now: Level) -> Level {
    match scale {
        Scale::Choices(choices) => choices.iter().map(|choice| choice.level).find(|&level| level != now).unwrap(),
        Scale::Slider { highest, step, .. } => {
            now.0.checked_sub(step.map_or(1, NonZeroU16::get)).map_or(*highest, Level)
        }
    }
}

#[test]
#[ignore = "changes the real monitor for half a minute"]
fn every_monitor_setting_can_be_changed_and_put_back() {
    let mut hardware = hardware();
    let (screen, description) = described(&mut hardware);
    let start = capture(&mut Line::new(&mut hardware, &screen), &description).expect("no answer");
    // The mode with the fewest locks.
    let modes = &description.picture_mode.as_ref().expect("a monitor with picture modes").modes;
    let mode = modes.iter().min_by_key(|mode| mode.locks.len()).map(|mode| mode.level);
    let trial = Look { mode, ..Look::default() };
    let before = Before::default();
    let mut monitor =
        Monitor { hardware, screen, description: description.clone(), before, start: start.clone(), trial };

    let fine = |applied: Applied| assert_eq!((applied.ended, applied.refused), (Ended::Done, Vec::new()));
    fine(monitor.show(&monitor.trial.clone()));
    let all = monitor.all();
    monitor.trial.settings = all.clone();
    monitor.trial.settings.retain(|id, _| description.usable(id, mode, &all));
    let trial = monitor.trial.clone();

    // One after the other: each setting changes, and nothing else that its description doesn't tell.
    for setting in description.settings.iter().filter(|setting| trial.settings.contains_key(&setting.id)) {
        let (now, other) = (all[&setting.id], other_level(&setting.scale, all[&setting.id]));
        println!("{}: {} -> {}", setting.name, now.0, other.0);
        assert_eq!(monitor.write(&setting.id, other), Some(Written::Taken));
        for (id, level) in monitor.all() {
            let expected = id == setting.id || all[&id] == level || setting.affects().any(|affected| *affected == id);
            assert!(expected, "{} also changed {id:?} to {level:?}: its description must say so", setting.name);
        }
        let choices = if let Scale::Choices(choices) = &setting.scale { choices.as_slice() } else { &[] };
        for choice in choices.iter().filter(|choice| !choice.holds.is_empty()) {
            assert_eq!(monitor.write(&setting.id, choice.level), Some(Written::Taken));
            for (held, &level) in &choice.holds {
                assert_eq!(monitor.level(held), level, "{} {}", setting.name, choice.name);
                assert_eq!(monitor.write(held, Level(level.0 + 1)), Some(Written::Refused));
            }
        }
        assert_eq!(monitor.write(&setting.id, now), Some(Written::Taken));
        for affected in setting.affects().filter(|affected| trial.settings.contains_key(*affected)) {
            assert_eq!(monitor.write(affected, all[affected]), Some(Written::Taken));
        }
    }

    // All at once, as a profile. Afterwards the picture mode has its own levels again, also when it comes back later.
    let mut changed = trial.clone();
    for setting in description.settings.iter().filter(|setting| trial.settings.contains_key(&setting.id)) {
        changed.settings.insert(setting.id.clone(), other_level(&setting.scale, all[&setting.id]));
    }
    fine(monitor.show(&changed));
    fine(monitor.show(&start));
    fine(monitor.show(&Look { settings: Levels::new(), ..trial.clone() }));
    fine(monitor.show(&start));
    fine(monitor.show(&Look { settings: Levels::new(), ..trial.clone() }));
    assert_eq!(monitor.all(), all, "the picture mode did not keep its own levels");
    fine(monitor.show(&start));
    assert_eq!(capture(&mut monitor.line(), &description), Some(start));
}

/// Puts the graphics card back, also when a check fails halfway.
struct Card {
    hardware: Hardware,
    screen: ScreenId,
    start: (Option<Vibrance>, Option<Hue>, Ramp),
}

impl Card {
    fn now(&mut self) -> (Option<Vibrance>, Option<Hue>, Ramp) {
        let (colours, ramps) = (&mut self.hardware.colours, &mut self.hardware.ramps);
        (colours.vibrance(&self.screen), colours.hue(&self.screen), ramps.ramp(&self.screen).expect("no gamma ramp"))
    }

    fn put(&mut self, (vibrance, hue, ramp): (Option<Vibrance>, Option<Hue>, Ramp)) {
        vibrance.into_iter().for_each(|value| self.hardware.colours.set_vibrance(&self.screen, value));
        hue.into_iter().for_each(|value| self.hardware.colours.set_hue(&self.screen, value));
        self.hardware.ramps.set_ramp(&self.screen, &ramp);
    }
}

impl Drop for Card {
    fn drop(&mut self) {
        self.put(self.start.clone());
    }
}

#[test]
#[ignore = "changes the real graphics card's colours for a moment"]
fn the_graphics_card_can_be_changed_and_put_back() {
    let mut hardware = hardware();
    let (screen, _) = described(&mut hardware);
    let mut card = Card { hardware, screen, start: (None, None, Ramp::linear()) };
    card.start = card.now();
    let graphics = |gamma, balance: u16| Graphics {
        gamma: Gamma::from_hundredths(gamma).unwrap(),
        brightness: balance.try_into().unwrap(),
        contrast: balance.try_into().unwrap(),
        ..Graphics::default()
    };
    let vibrance = card.start.0.and(Vibrance::new(60));
    let hue = card.start.1.and(Hue::new(10));
    for (gamma, balance) in [(120, 50), (80, 50), (30, 50), (280, 50), (100, 0), (100, 100), (280, 100), (30, 0)] {
        let wanted = (vibrance, hue, Ramp::of(&graphics(gamma, balance), None));
        card.put(wanted.clone());
        let now = card.now();
        println!("gamma {gamma}, balance {balance}: taken {}", now.2.is_like(&wanted.2));
        assert_eq!((now.0, now.1), (vibrance, hue));
        assert!(now.2.is_like(&wanted.2), "gamma {gamma}, balance {balance}");
    }
    let start = card.start.clone();
    drop(card);
    let mut hardware = self::hardware();
    let (screen, _) = described(&mut hardware);
    assert_eq!(Card { hardware, screen, start: start.clone() }.now(), start);
}
