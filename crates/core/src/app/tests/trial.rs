//! The test of a monitor model, from the first look at the monitor to its own file.

use super::*;
use crate::description::Description;
use crate::protocol::Test;
use crate::support::Support;
use std::cell::RefCell;
use std::rc::Rc;

/// An ASUS without a description file in Toneflip, and what the user has saved about it.
fn untested() -> (Pc, Rc<RefCell<Option<Description>>>) {
    let mut pc = Pc::start(Fake::real_asus(), Config::default(), nothing_known);
    let saved = Rc::new(RefCell::new(None));
    let file = saved.clone();
    let worker = Worker::new(pc.fake.hardware(), nothing_known, pc.app.before());
    pc.worker = worker.with_measured(move |model| file.borrow().clone().filter(|d: &Description| d.model == *model));
    pc.app.compare_monitors();
    pc.settle();
    (pc, saved)
}

impl Pc {
    fn monitor(&self) -> crate::protocol::Monitor {
        self.app.state().monitors[0].clone()
    }

    fn test(&self) -> Value {
        serde_json::to_value(self.monitor().test).unwrap()
    }

    /// Tells the app something without letting the hardware thread work yet.
    fn say(&mut self, command: Value) {
        self.app.command(serde_json::from_value(command).unwrap(), &mut self.fake.clone());
    }

    fn start_test(&mut self) {
        self.say(json!({ "type": "test", "screen": ASUS }));
        assert_eq!(self.test()["step"], "running");
    }

    /// Lets the hardware thread end the test, because there is other work. Only then does that work come.
    fn end_early(&mut self) {
        let mut jobs: Vec<Job> = Vec::new();
        for ask in self.app.take_asks() {
            let Ask::Hardware(job) = ask else { panic!("{ask:?}") };
            jobs.push(job);
        }
        let inbox = Inbox::default();
        inbox.stop();
        let mut news = Vec::new();
        let test = Work { jobs: vec![jobs.remove(0)], ..Work::default() };
        self.worker.turn(test, &inbox, &mut |event| news.push(event));
        news.into_iter().for_each(|event| self.app.event(event));
        self.work(Work { jobs, ..Work::default() });
        self.settle();
    }

    fn naming() -> (Pc, Rc<RefCell<Option<Description>>>) {
        let (mut pc, saved) = untested();
        pc.start_test();
        pc.settle();
        assert_eq!(pc.test()["step"], "naming");
        pc.fake.take_writes();
        (pc, saved)
    }
}

#[test]
fn a_tested_model_gets_full_support() {
    let (mut pc, saved) = Pc::naming();
    assert_eq!((pc.monitor().support, pc.monitor().allowed), (Support::Untested, false), "it starts off");
    assert_eq!(pc.mode(), 10, "the test puts everything back");
    let modes = pc.test()["modes"].as_array().unwrap().clone();
    assert_eq!((modes.len(), &modes[0]), (9, &json!({ "level": 1, "name": "Cinema" })));

    pc.command(json!({ "type": "show-mode", "level": 7 }));
    pc.command(json!({ "type": "show-mode", "level": 3 }));
    assert_eq!(pc.fake.take_writes(), ["1 DC=7"]);

    let mut names: Vec<&str> = modes.iter().map(|mode| mode["name"].as_str().unwrap()).collect();
    pc.command(json!({ "type": "name-modes", "names": names[1..] }));
    names[8] = "  ";
    pc.command(json!({ "type": "name-modes", "names": names }));
    assert_eq!(pc.asks, []);
    names[8] = " sRGB Cal ";
    pc.command(json!({ "type": "name-modes", "names": names }));
    let Some(Ask::SaveDescription(description)) = pc.asks.pop() else { panic!("{:?}", pc.asks) };
    assert_eq!(pc.test()["step"], "naming", "until it is saved");
    *saved.borrow_mut() = Some(*description);
    pc.app.description_saved();
    pc.settle();
    let monitor = pc.monitor();
    assert_eq!((monitor.support, monitor.test, pc.mode()), (Support::Measured, None, 10));
    assert_eq!(monitor.modes[8].name, "sRGB Cal");
    assert!(monitor.modes[8].locks.contains(&id("contrast")));
    pc.app.description_saved();
    assert_eq!(pc.app.take_asks(), [], "there is nothing to save any more");
}

#[test]
fn a_profile_of_a_tested_monitor_comes_back_after_the_test() {
    let (mut pc, _) = untested();
    pc.command(json!({ "type": "allow", "model": "AUS1B5E", "on": true }));
    pc.fake.take_writes();
    pc.start_test();
    pc.settle();
    assert_eq!(pc.mode(), 10);
    pc.command(json!({ "type": "stop-test" }));
    assert_eq!((pc.monitor().test, pc.monitor().support), (None, Support::Untested), "the user does not want it");
}

#[test]
fn a_game_ends_the_test() {
    let (mut pc, _) = untested();
    pc.command(json!({ "type": "add", "name": "Hunt", "program": "HuntGame.exe", "look": "Neutral" }));
    let start = pc.fake.monitor(ASUS, |monitor| (monitor.mode, monitor.levels.clone()));
    pc.start_test();
    pc.fake.to_front(window(GAME, ASUS, "HuntGame.exe"));
    pc.app.tick(&mut pc.fake.clone());
    pc.app.tick(&mut pc.fake.clone());
    pc.app.tick(&mut pc.fake.clone());
    assert_eq!(pc.test(), json!({ "step": "stopping" }));
    pc.end_early();
    assert_eq!(pc.test(), json!({ "step": "failed", "why": "interrupted" }));
    assert_eq!(pc.fake.monitor(ASUS, |monitor| (monitor.mode, monitor.levels.clone())), start);

    // It doesn't start while the game is visible or HDR is on.
    pc.command(json!({ "type": "test", "screen": ASUS }));
    assert_eq!(pc.test(), json!({ "step": "failed", "why": "busy" }));
    pc.fake.close(WindowId(GAME));
    pc.seconds(1);
    pc.command(json!({ "type": "stop-test" }));
    assert_eq!(pc.monitor().test, None);
    pc.fake.monitor(ASUS, |monitor| monitor.connected.hdr = true);
    pc.app.displays_changed();
    pc.settle();
    pc.command(json!({ "type": "test", "screen": ASUS }));
    assert_eq!(pc.test()["why"], "busy");
}

#[test]
fn the_user_can_end_the_test() {
    for command in [json!({ "type": "stop-test" }), json!(null)] {
        let (mut pc, _) = untested();
        pc.start_test();
        if command.is_null() {
            pc.app.window_closed()
        } else {
            pc.say(command)
        }
        pc.say(json!({ "type": "stop-test" }));
        assert_eq!(pc.monitor().test, Some(Test::Stopping));
        pc.say(json!({ "type": "test", "screen": ASUS }));
        pc.end_early();
        assert_eq!((pc.monitor().test, pc.mode()), (None, 10));
    }
}

#[test]
fn a_shown_picture_mode_does_not_stay() {
    let (mut pc, _) = Pc::naming();
    pc.command(json!({ "type": "show-mode", "level": 7 }));
    pc.app.window_closed();
    pc.settle();
    assert_eq!(
        (pc.mode(), &pc.test()["step"]),
        (10, &json!("naming")),
        "the result is still there for the next window"
    );
    pc.command(json!({ "type": "show-mode", "level": 7 }));
    pc.app.leave();
    pc.settle();
    assert_eq!(pc.mode(), 10);
}

#[test]
fn a_monitor_that_goes_silent_ends_the_test() {
    let (mut pc, _) = untested();
    pc.start_test();
    pc.fake.monitor(ASUS, |monitor| monitor.answers = Some(30));
    pc.settle();
    assert_eq!(pc.test(), json!({ "step": "failed", "why": "no-answer" }));
    assert!(!pc.app.config.monitors[&model(ASUS)].before.is_empty(), "the levels to go back to are saved");
    pc.fake.world().monitors.clear();
    pc.app.displays_changed();
    pc.settle();
    assert!(pc.app.trial.is_none());
}

#[test]
fn only_a_model_with_a_makers_table_can_be_tested() {
    let mut pc = Pc::start(Fake::two_monitors(), Config::default(), find);
    pc.fake.take_writes();
    for command in [
        json!({ "type": "test", "screen": ASUS }),
        json!({ "type": "test", "screen": LENOVO }),
        json!({ "type": "test", "screen": "gone" }),
        json!({ "type": "show-mode", "level": 7 }),
        json!({ "type": "name-modes", "names": [] }),
        json!({ "type": "stop-test" }),
    ] {
        pc.command(command);
    }
    assert!(pc.app.state().monitors.iter().all(|monitor| monitor.test.is_none()));
    assert_eq!((pc.fake.writes(), pc.asks), (vec![], vec![]));
    let gone = [Job::Test(ScreenId::new("gone")), Job::Mode(ScreenId::new("gone"), Level(1))];
    let mut news = 0;
    pc.worker.turn(Work { jobs: gone.into(), ..Work::default() }, &Inbox::default(), &mut |_| news += 1);
    assert_eq!(news, 1);
}
