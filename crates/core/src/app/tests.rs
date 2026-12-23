//! Whole situations: the app, the hardware thread's work and a fake PC together.

use super::*;
use crate::config::tests::game;
use crate::description::Description;
use crate::fake::{ASUS, Fake, LENOVO, asus, id, levels, model, window};
use crate::front::WindowId;
use crate::inbox::{Inbox, Work};
use crate::library;
use crate::protocol::{Order, Reason, State};
use crate::state::Icon;
use crate::worker::Worker;
use serde_json::{Value, json};
use std::time::Duration;

mod running;
mod trial;

const GAME: isize = 1;

struct Pc {
    fake: Fake,
    app: App,
    worker: Worker,
    targets: Targets,
    asks: Vec<Ask>,
}

fn find(model: &ModelId) -> Option<Description> {
    Some(asus()).filter(|description| description.model == *model)
}

fn nothing_known(_: &ModelId) -> Option<Description> {
    None
}

impl Pc {
    fn start(fake: Fake, config: Config, find: fn(&ModelId) -> Option<Description>) -> Pc {
        let app = App::new(config, None);
        let worker = Worker::new(fake.hardware(), find, app.before());
        let mut pc = Pc { fake, app, worker, targets: Targets::new(), asks: Vec::new() };
        pc.settle();
        pc
    }

    /// The first start, with Hunt added: mode FPS, gamma 1.8, brightness 90.
    fn with_hunt() -> Pc {
        let mut pc = Pc::start(Fake::two_monitors(), Config::default(), find);
        pc.command(json!({ "type": "add", "name": "Hunt", "program": "HuntGame.exe", "look": "Neutral" }));
        pc.command(json!({ "type": "mode", "profile": "Hunt", "model": "AUS1B5E", "level": 7 }));
        pc.set("Hunt", "gamma", json!(80));
        pc.set("Hunt", "brightness", json!(90));
        pc
    }

    fn set(&mut self, profile: &str, setting: &str, level: Value) {
        let set = json!({ "type": "set", "profile": profile, "model": "AUS1B5E", "setting": setting, "level": level });
        self.command(set);
    }

    /// The same config on the same PC, after the program was closed or has crashed.
    fn restart(self) -> Pc {
        Pc::start(self.fake, self.app.config, find)
    }

    /// Does what the tray program does after everything that happens.
    fn settle(&mut self) {
        loop {
            let mut work = Work::default();
            for ask in self.app.take_asks() {
                match ask {
                    Ask::Hardware(job) => work.jobs.push(job),
                    other => self.asks.push(other),
                }
            }
            let targets = self.app.targets();
            work.targets = Some(targets.clone()).filter(|targets| *targets != self.targets);
            self.targets = targets;
            if work == Work::default() {
                return;
            }
            self.work(work);
        }
    }

    fn work(&mut self, work: Work) {
        let mut news = Vec::new();
        self.worker.turn(work, &Inbox::default(), &mut |event| news.push(event));
        news.into_iter().for_each(|event| self.app.event(event));
    }

    /// The silent monitor's waiting time is over.
    fn try_again(&mut self) {
        self.work(Work::default());
        self.settle();
    }

    fn seconds(&mut self, seconds: u32) {
        for _ in 0..2 * seconds {
            self.app.tick(&mut self.fake.clone());
            self.settle();
        }
    }

    /// Commands arrive as JSON, so this also tests their names.
    fn command(&mut self, command: Value) {
        self.app.command(serde_json::from_value(command).unwrap(), &mut self.fake.clone());
        self.settle();
    }

    fn play(&mut self) {
        self.fake.to_front(window(GAME, ASUS, "HuntGame.exe"));
        self.seconds(1);
    }

    fn mode(&self) -> u16 {
        self.fake.monitor(ASUS, |monitor| monitor.mode)
    }

    fn active(&self) -> (String, Reason) {
        let state = self.app.state();
        (state.active.as_str().to_owned(), state.reason)
    }
}

const TO_HUNT: [&str; 3] = ["1 DC=7", "1 72=80", "1 10=90"];
const TO_DESKTOP: [&str; 1] = ["1 DC=10"];

#[test]
fn the_first_start_saves_what_the_monitors_show() {
    let pc = Pc::start(Fake::two_monitors(), Config::default(), find);
    let config = pc.app.unsaved().unwrap();
    let asus = &config.desktop[&model(ASUS)];
    assert_eq!((asus.mode, &asus.settings), (Some(Level(10)), &levels(&[("brightness", 65), ("overdrive", 10)])));
    let allowed: Vec<bool> = config.monitors.values().map(|known| known.allowed).collect();
    assert_eq!(allowed, [true, false], "a model without a description starts switched off");
    assert_eq!(pc.fake.writes(), [""; 0]);
}

#[test]
fn a_game_has_its_picture_while_it_is_visible() {
    type Act = fn(&Pc);
    let ways_to_leave: [(&str, Act); 4] = [
        ("hidden or minimised", |pc| pc.fake.hide(WindowId(GAME))),
        ("closed", |pc| pc.fake.close(WindowId(GAME))),
        ("covered", |pc| pc.fake.to_front(window(2, ASUS, "chrome.exe"))),
        ("moved to the other monitor", |pc| pc.fake.to_front(window(GAME, LENOVO, "HuntGame.exe"))),
    ];
    let mut pc = Pc::with_hunt();
    assert_eq!(pc.fake.take_writes(), [""; 0], "tuning a profile that is not on changes nothing");
    for (way, leave) in ways_to_leave {
        pc.play();
        assert_eq!(pc.fake.take_writes().first().map(String::as_str), Some(TO_HUNT[0]), "{way}");
        assert_eq!(pc.active(), ("Hunt".to_owned(), Reason::Game));
        leave(&pc);
        pc.seconds(1);
        assert_eq!(pc.fake.take_writes(), TO_DESKTOP, "{way}");
        assert_eq!(pc.active(), ("Desktop".to_owned(), Reason::NoGame));
    }
}

#[test]
fn nothing_is_sent_while_you_play() {
    let mut pc = Pc::with_hunt();
    pc.play();
    assert_eq!(pc.fake.take_writes(), TO_HUNT);
    let calls = pc.fake.world().card_calls;
    pc.fake.to_front(window(2, LENOVO, "Discord.exe"));
    pc.seconds(300);
    pc.app.displays_changed();
    pc.settle();
    assert_eq!(pc.fake.take_writes(), [""; 0]);
    assert_eq!(pc.fake.world().card_calls, calls);
}

#[test]
fn the_desktop_comes_back_when_the_program_ends_or_starts_again_after_a_crash() {
    let mut pc = Pc::with_hunt();
    pc.play();
    pc.app.leave();
    pc.settle();
    assert_eq!(pc.fake.take_writes()[3..], TO_DESKTOP);

    let mut pc = Pc::with_hunt();
    pc.play();
    pc.fake.close(WindowId(GAME));
    let mut pc = pc.restart();
    assert_eq!(pc.fake.take_writes()[3..], TO_DESKTOP);
    // The game's own mode keeps nothing of Toneflip once a profile leaves its settings alone.
    pc.set("Hunt", "gamma", Value::Null);
    pc.play();
    assert_eq!(pc.fake.take_writes(), ["1 DC=7", "1 72=120"]);
}

#[test]
fn after_sleep_or_a_new_cable_the_right_picture_comes_back() {
    let mut pc = Pc::with_hunt();
    pc.play();
    pc.fake.take_writes();
    pc.fake.monitor(ASUS, |monitor| monitor.mode = 4);
    pc.app.compare_monitors();
    pc.settle();
    assert_eq!(pc.fake.take_writes(), ["1 DC=7"]);

    let mut monitor = pc.fake.world().monitors.remove(0);
    pc.app.displays_changed();
    pc.settle();
    assert_eq!(pc.app.state().monitors.len(), 1);
    monitor.mode = 10;
    pc.fake.world().monitors.push(monitor);
    pc.app.displays_changed();
    pc.settle();
    assert_eq!(pc.fake.take_writes(), ["1 DC=7"]);
    assert_eq!(pc.app.state().monitors[0].number, 1, "sorted by number");
}

#[test]
fn a_monitor_keeps_its_profiles_when_windows_renumbers_it() {
    let mut pc = Pc::with_hunt();
    pc.fake.monitor(ASUS, |monitor| monitor.connected.number = 2);
    pc.fake.monitor(LENOVO, |monitor| monitor.connected.number = 1);
    pc.app.displays_changed();
    pc.settle();
    pc.play();
    assert_eq!(pc.fake.take_writes(), ["2 DC=7", "2 72=80", "2 10=90"]);
    let names: Vec<String> = pc.app.state().monitors.into_iter().map(|monitor| monitor.short_name).collect();
    assert_eq!(names, ["T24h-20", "XG27ACMG"]);
}

#[test]
fn a_profile_can_be_shown_live() {
    let mut pc = Pc::with_hunt();
    pc.command(json!({ "type": "automatic", "on": false }));
    pc.command(json!({ "type": "show", "profile": "Hunt" }));
    assert_eq!(pc.active(), ("Hunt".to_owned(), Reason::Showing));
    assert_eq!(pc.fake.take_writes(), TO_HUNT);
    pc.set("Hunt", "brightness", json!(91));
    assert_eq!(pc.fake.take_writes(), ["1 10=91"]);
    pc.command(json!({ "type": "show", "profile": null }));
    assert_eq!((pc.mode(), pc.active().1), (10, Reason::Paused));
    pc.command(json!({ "type": "show", "profile": "Hunt" }));
    pc.app.window_closed();
    pc.settle();
    assert_eq!(pc.mode(), 10);
    pc.command(json!({ "type": "show", "profile": "Hunt" }));
    pc.command(json!({ "type": "remove", "profile": "Hunt" }));
    assert_eq!((pc.mode(), pc.app.state().profiles.len()), (10, 1));
}

#[test]
fn showing_a_profile_finds_out_what_its_mode_has() {
    let mut pc = Pc::with_hunt();
    pc.fake.monitor(ASUS, |monitor| {
        monitor.levels.get_mut(&7).unwrap().insert(0x8A, 33);
    });
    let saturation = |pc: &Pc| pc.app.state().monitors[0].modes[2].levels[&id("saturation")];
    let gamma = |pc: &Pc| pc.app.state().monitors[0].modes[2].levels[&id("gamma")];
    assert_eq!((saturation(&pc), gamma(&pc)), (Level(50), Level(120)));
    pc.command(json!({ "type": "show", "profile": "Hunt" }));
    assert_eq!((saturation(&pc), gamma(&pc)), (Level(33), Level(120)), "gamma 80 is Hunt's, not the mode's");
}

#[test]
fn a_profile_can_be_picked_and_switching_can_be_paused() {
    let mut pc = Pc::with_hunt();
    pc.command(json!({ "type": "pick", "profile": "Hunt" }));
    pc.seconds(5);
    assert_eq!((pc.mode(), pc.active()), (7, ("Hunt".to_owned(), Reason::Picked)));
    assert_eq!(pc.app.icon(), (Icon::Game, "Toneflip: Hunt".to_owned()));
    pc.command(json!({ "type": "pick", "profile": "Desktop" }));
    assert_eq!(pc.mode(), 10);
    assert_eq!(pc.app.icon(), (Icon::Desktop, "Toneflip: Desktop".to_owned()));
    pc.command(json!({ "type": "automatic", "on": false }));
    pc.play();
    assert_eq!((pc.mode(), pc.active().1), (10, Reason::Paused));
    assert_eq!(pc.app.icon(), (Icon::Paused, "Toneflip: paused".to_owned()));
    assert!(!pc.app.config.automatic);
    pc.command(json!({ "type": "automatic", "on": true }));
    assert_eq!(pc.mode(), 7);
}

#[test]
fn a_monitor_that_is_switched_off_is_left_alone() {
    let mut pc = Pc::with_hunt();
    pc.play();
    pc.fake.take_writes();
    pc.command(json!({ "type": "allow", "model": "AUS1B5E", "on": false }));
    assert_eq!(pc.fake.take_writes(), TO_DESKTOP, "Toneflip leaves it as it found it");
    assert_eq!(pc.app.targets().len(), 0);
    pc.fake.monitor(ASUS, |monitor| monitor.mode = 4);
    pc.app.compare_monitors();
    pc.settle();
    pc.command(json!({ "type": "show", "profile": "Hunt" }));
    assert_eq!(pc.fake.take_writes(), [""; 0]);
    pc.command(json!({ "type": "show", "profile": null }));
    pc.command(json!({ "type": "allow", "model": "AUS1B5E", "on": true }));
    assert_eq!(pc.fake.take_writes(), TO_HUNT[..1], "its Desktop look is still the first one");
}

#[test]
fn a_monitor_is_read_again_when_it_is_switched_on_for_the_first_time() {
    let mut pc = Pc::with_hunt();
    pc.fake.monitor(LENOVO, |monitor| monitor.set(0x10, 40));
    pc.command(json!({ "type": "allow", "model": "LEN61F0", "on": true }));
    assert_eq!(pc.fake.take_writes(), [""; 0]);
    let brightness = |pc: &Pc| pc.app.config.desktop[&model(LENOVO)].settings[&id("brightness")];
    assert_eq!(brightness(&pc), Level(40));
    pc.command(json!({ "type": "allow", "model": "LEN61F0", "on": false }));
    pc.fake.monitor(LENOVO, |monitor| monitor.set(0x10, 10));
    pc.command(json!({ "type": "allow", "model": "LEN61F0", "on": true }));
    assert_eq!(brightness(&pc), Level(40), "never again");
    assert_eq!(pc.fake.take_writes(), ["2 10=40"]);
}

#[test]
fn problems_are_shown_and_go_away() {
    let mut pc = Pc::with_hunt();
    pc.fake.monitor(ASUS, |monitor| monitor.answers = Some(0));
    pc.play();
    let problems = |pc: &Pc| serde_json::to_value(pc.app.state().problems).unwrap();
    assert_eq!(problems(&pc), json!([{ "type": "silent", "monitor": "XG27ACMG" }]));
    assert_eq!(pc.app.icon(), (Icon::Attention, "Toneflip needs your attention".to_owned()));
    assert!(!pc.app.state().monitors[0].answers);
    pc.fake.monitor(ASUS, |monitor| monitor.answers = None);
    pc.try_again();
    assert_eq!((problems(&pc), pc.mode()), (json!([]), 7));

    pc.fake.monitor(ASUS, |monitor| monitor.answers = Some(0));
    pc.fake.close(WindowId(GAME));
    pc.seconds(1);
    assert_eq!(problems(&pc), json!([{ "type": "not-back", "monitor": "XG27ACMG", "profile": "Hunt" }]));
    pc.fake.monitor(ASUS, |monitor| {
        monitor.levels.get_mut(&7).unwrap().insert(0x72, 120);
        (monitor.answers, monitor.refuses) = (None, vec![0x72]);
    });
    pc.command(json!({ "type": "look-again" }));
    assert_eq!((problems(&pc), pc.mode()), (json!([]), 10));

    pc.play();
    assert_eq!(problems(&pc), json!([{ "type": "refused", "monitor": "XG27ACMG", "settings": ["Gamma"] }]));
    pc.fake.close(WindowId(GAME));
    pc.seconds(1);
    assert_eq!(problems(&pc), json!([]));

    pc.app.set_nvidia(vec![("gamma".into(), 156)]);
    pc.fake.monitor(ASUS, |monitor| monitor.connected.hdr = true);
    pc.fake.monitor(LENOVO, |monitor| monitor.connected.hdr = true);
    pc.app.displays_changed();
    pc.settle();
    let advice =
        json!([{ "type": "hdr", "monitor": "XG27ACMG" }, { "type": "nvidia", "setting": "gamma", "level": 156 }]);
    assert_eq!(problems(&pc), advice);
    assert_eq!(pc.app.icon().0, Icon::Desktop, "advice is not an alarm");
}

#[test]
fn a_monitor_that_never_answered_is_a_problem_only_if_it_should() {
    let fake = Fake::two_monitors();
    fake.world().monitors.iter_mut().for_each(|monitor| monitor.answers = Some(0));
    let mut pc = Pc::start(fake, Config::default(), find);
    let state = pc.app.state();
    assert_eq!(serde_json::to_value(&state.problems).unwrap(), json!([{ "type": "silent", "monitor": "XG27ACMG" }]));
    assert_eq!((state.monitors[1].name.as_str(), state.monitors[1].answers), ("Lenovo T24h-20", false));
    assert_eq!(pc.app.config.desktop.len(), 0, "nothing was read, so nothing is saved");
    pc.fake.world().monitors.iter_mut().for_each(|monitor| monitor.answers = None);
    pc.command(json!({ "type": "look-again" }));
    assert_eq!(pc.app.config.desktop.len(), 2);
    assert_eq!(pc.app.state().problems, []);
    pc.command(json!({ "type": "allow", "model": "AUS1B5E", "on": false }));
    pc.fake.monitor(ASUS, |monitor| monitor.answers = Some(0));
    pc.command(json!({ "type": "look-again" }));
    assert_eq!(pc.app.state().problems, [], "nobody waits for a monitor that is switched off");
}

#[test]
fn a_new_description_file_makes_toneflip_read_the_monitor_again() {
    let fake = Fake::two_monitors();
    fake.monitor(ASUS, |monitor| monitor.capabilities = "(vcp(10 12))".into());
    let mut pc = Pc::start(fake, Config::default(), nothing_known);
    pc.command(json!({ "type": "allow", "model": "AUS1B5E", "on": true }));
    let asus = model(ASUS);
    assert_eq!(pc.app.config.desktop[&asus].mode, None);
    let pc = pc.restart();
    assert_eq!(pc.app.config.desktop[&asus].mode, Some(Level(10)));
    assert!(pc.app.state().monitors[0].allowed);
    assert_eq!(pc.fake.writes(), [""; 0]);
}

#[test]
fn only_what_a_monitor_can_do_gets_into_a_profile() {
    let mut pc = Pc::with_hunt();
    let before = pc.app.config.clone();
    pc.set("Hunt", "gamma", json!(81));
    pc.set("Hunt", "sharpness", json!(1));
    pc.set("Gone", "gamma", json!(80));
    pc.command(json!({ "type": "mode", "profile": "Hunt", "model": "AUS1B5E", "level": 99 }));
    pc.command(json!({ "type": "mode", "profile": "Hunt", "model": "DEL0001", "level": 1 }));
    assert_eq!(pc.app.config, before);
    let graphics = json!({ "on": true, "vibrance": 75, "hue": 0, "brightness": 50, "contrast": 50, "gamma": 1.2 });
    pc.command(json!({ "type": "graphics", "profile": "Hunt", "model": "AUS1B5E", "graphics": graphics }));
    pc.play();
    assert_eq!(pc.fake.take_writes(), ["1 vibrance=75", "1 ramp=143", "1 DC=7", "1 72=80", "1 10=90"]);
}

#[test]
fn games_are_added_from_the_open_programs() {
    let mut pc = Pc::with_hunt();
    pc.fake.to_front(window(5, LENOVO, "chrome.exe"));
    pc.fake.to_front(window(6, LENOVO, "chrome.exe"));
    pc.fake.to_front(window(7, ASUS, "toneflip-window.exe"));
    pc.fake.to_front(Window { title: " ".into(), ..window(8, ASUS, "helper.exe") });
    pc.fake.to_front(window(9, ASUS, "eldenring.exe"));
    pc.command(json!({ "type": "programs" }));
    let programs = serde_json::to_value(pc.app.state().programs).unwrap();
    let expected =
        json!([{ "title": "eldenring", "program": "eldenring.exe" }, { "title": "chrome", "program": "chrome.exe" }]);
    assert_eq!(programs, expected);

    pc.command(json!({ "type": "add", "name": "Elden Ring", "program": "eldenring.exe", "look": "Brighter shadows" }));
    let state = pc.app.state();
    assert_eq!(state.error, None);
    assert_eq!(state.profiles[2].name, game("Elden Ring"));
    let looks: Vec<&Look> = state.profiles[2].looks.values().collect();
    assert_eq!((looks[0].mode, &looks[0].settings), (Some(Level(7)), &levels(&[("gamma", 80), ("shadow-boost", 2)])));
    assert!(looks[1].graphics.on, "the monitor without a gamma setting gets it from the graphics card");
    pc.seconds(1);
    assert_eq!(pc.active().0, "Elden Ring", "it is already running");
    pc.command(json!({ "type": "add", "name": "Again", "program": "eldenring.exe", "look": "Neutral" }));
    assert_eq!(pc.app.state().error.as_deref(), Some("eldenring.exe already belongs to Elden Ring."));
    pc.command(json!({ "type": "programs" }));
    assert!(pc.app.state().error.is_some(), "the list may be refreshed while the message is read");
    pc.app.window_closed();
    assert_eq!((pc.app.state().error, pc.app.state().programs), (None, vec![]));
}

#[test]
fn a_profile_follows_its_programs() {
    let mut pc = Pc::with_hunt();
    pc.play();
    let mut change = |from: &str, to: Option<&str>| {
        pc.command(json!({ "type": "change-program", "program": from, "to": to }));
        pc.seconds(1);
        let result = (pc.active().0, pc.app.state().error, pc.app.unsaved().is_some());
        pc.app.saved(Ok(()));
        result
    };
    assert_eq!(change("HuntGame.exe", Some("other")), ("Desktop".into(), None, true));
    assert_eq!(change("other.exe", Some("huntgame.exe")), ("Hunt".into(), None, true));
    let error = "A profile needs at least one program.".to_owned();
    assert_eq!(change("huntgame.exe", None), ("Hunt".into(), Some(error), false));
}

#[test]
fn a_game_without_a_look_for_a_monitor_starts_like_the_desktop() {
    let mut pc = Pc::with_hunt();
    pc.app.config.games[0].monitors.clear();
    let look = pc.app.state().profiles[1].looks[&model(ASUS)].clone();
    assert_eq!(look, Look { mode: Some(Level(10)), ..Look::default() });
}

#[test]
fn the_window_can_ask_for_more() {
    let mut pc = Pc::with_hunt();
    pc.command(json!({ "type": "ready" }));
    pc.command(json!({ "type": "time", "screen": LENOVO }));
    assert_eq!(pc.app.state().monitors[1].time, Some(60));
    pc.command(json!({ "type": "report", "screen": LENOVO }));
    pc.command(json!({ "type": "report", "screen": "gone" }));
    pc.command(json!({ "type": "autostart", "on": true }));
    pc.command(json!({ "type": "open-window" }));
    pc.command(json!({ "type": "quit" }));
    let [Ask::SaveReport(screen, model, text), Ask::Autostart(true), Ask::OpenWindow, Ask::Quit] = &pc.asks[..] else {
        panic!("{:?}", pc.asks)
    };
    assert_eq!((screen, model.as_str(), text.contains("LEN61F0")), (&ScreenId::new(LENOVO), "LEN61F0", true));
    pc.app.report_saved(screen.clone(), r"C:\LEN61F0.txt".into());
    pc.app.set_autostart(true);
    pc.command(json!({ "type": "news", "on": false }));
    pc.command(json!({ "type": "theme", "theme": "light" }));
    pc.command(json!({ "type": "welcomed" }));
    let state = serde_json::to_value(pc.app.state()).unwrap();
    assert_eq!(state["monitors"][1]["report"], r"C:\LEN61F0.txt");
    // The next report has the same name. The window only notices it if the old one is gone first.
    pc.command(json!({ "type": "report", "screen": LENOVO }));
    assert_eq!(pc.app.state().monitors[1].report, None);
    let choices = ["autostart", "news", "theme", "welcomed"].map(|name| state[name].clone());
    assert_eq!(choices, [json!(true), json!(false), json!("light"), json!(true)]);
}

#[test]
fn a_config_that_cannot_be_saved_or_read_is_a_problem() {
    let mut app = App::new(Config::default(), Some(Path::new("kept.toml")));
    assert_eq!(app.unsaved(), None);
    app.command(serde_json::from_value(json!({ "type": "welcomed" })).unwrap(), &mut Fake::default());
    app.saved(Err("the disk is full".into()));
    assert!(app.unsaved().is_some(), "it tries again");
    let problems = serde_json::to_value(app.state().problems).unwrap();
    let expected =
        json!([{ "type": "broken-config", "kept": "kept.toml" }, { "type": "not-saved", "why": "the disk is full" }]);
    assert_eq!(problems, expected);
    app.saved(Ok(()));
    assert_eq!((app.unsaved(), app.state().problems.len()), (None, 1));
}

/// The state behind the design's pictures. The interface's tests start from this file, so both sides mean the same.
#[test]
fn the_interface_tests_use_a_real_state() {
    let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../../window/src/test/state.json");
    let fake = Fake::desk(&library::find(&model(ASUS)).unwrap());
    let mut pc = Pc::start(fake, Config::default(), library::find);
    for (name, programs, mode, settings) in [
        (
            "Escape from Tarkov",
            &["EscapeFromTarkov.exe", "EscapeFromTarkovArena.exe"][..],
            7,
            &[("gamma", 80), ("shadow-boost", 3), ("brightness", 90)][..],
        ),
        ("Hunt: Showdown", &["HuntGame.exe"], 6, &[("gamma", 100), ("shadow-boost", 2)]),
        ("Counter-Strike 2", &["cs2.exe"], 5, &[("shadow-boost", 1), ("saturation", 65)]),
        ("Cyberpunk 2077", &["Cyberpunk2077.exe"], 1, &[("gamma", 160)]),
    ] {
        for program in programs {
            pc.command(json!({ "type": "add", "name": name, "program": program, "look": "Neutral" }));
        }
        pc.command(json!({ "type": "mode", "profile": name, "model": "AUS1B5E", "level": mode }));
        for (setting, level) in settings {
            pc.set(name, setting, json!(level));
        }
    }
    let graphics = json!({ "on": true, "vibrance": 75, "hue": 0, "brightness": 50, "contrast": 50, "gamma": 1.0 });
    pc.command(json!({ "type": "graphics", "profile": "Counter-Strike 2", "model": "AUS1B5E", "graphics": graphics }));
    for (id, title, program) in [
        (14, "Discord", "Discord.exe"),
        (13, "Google Chrome", "chrome.exe"),
        (12, "Deep Rock Galactic", "FSD-Win64-Shipping.exe"),
        (11, "Elden Ring", "eldenring.exe"),
    ] {
        pc.fake.to_front(Window { title: title.into(), ..window(id, LENOVO, program) });
    }
    pc.command(json!({ "type": "programs" }));
    pc.command(json!({ "type": "welcomed" }));
    pc.app.set_autostart(true);
    keep_up_to_date(file, &pc.app.state());
}

/// The same desk for the tests that click through both programs, with all of the real ASUS's picture modes.
#[test]
fn the_tests_of_both_programs_use_the_same_desk() {
    let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../../e2e/desk.json");
    keep_up_to_date(file, &*Fake::desk(&library::find(&model(ASUS)).unwrap()).world());
}

fn keep_up_to_date(file: &str, content: &impl serde::Serialize) {
    let content = serde_json::to_string_pretty(content).unwrap() + "\n";
    if std::env::var_os("WRITE_STATE").is_some() {
        std::fs::create_dir_all(Path::new(file).parent().unwrap()).unwrap();
        std::fs::write(file, &content).unwrap();
    }
    let known = std::fs::read_to_string(file).unwrap_or_default().replace("\r\n", "\n");
    assert!(known == content, "{file} is out of date. Run this test with WRITE_STATE=1 and look at the difference.");
}

#[test]
fn an_order_is_one_line_for_the_window_program() {
    let line = |order: &Order<State>| serde_json::to_string(order).unwrap();
    assert_eq!(line(&Order::Panel { x: 5, y: -3 }), r#"{"type":"panel","x":5,"y":-3}"#);
    let state = line(&Order::State { state: App::new(Config::default(), None).state() });
    let Order::State { state } = serde_json::from_str::<Order<serde_json::Value>>(&state).unwrap() else { panic!() };
    assert_eq!(state["reason"], "no-game");
}

#[test]
fn switching_takes_as_long_as_the_commands_need() {
    use crate::hardware::Clock;
    let mut pc = Pc::with_hunt();
    let start = pc.fake.now();
    pc.play();
    // Mode: read, write, check. Two settings: the same. One check of the graphics card is never needed.
    assert_eq!(pc.fake.now() - start, Duration::from_millis(9 * 60));
}
