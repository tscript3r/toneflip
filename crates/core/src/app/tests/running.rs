//! A profile that is on for as long as its program runs.

use super::*;

/// Hunt's program is in front, and its profile is on until the program ends.
fn kept_on() -> Pc {
    let mut pc = Pc::with_hunt();
    pc.command(json!({ "type": "trigger", "profile": "Hunt", "trigger": "running" }));
    pc.play();
    assert_eq!(
        (pc.fake.take_writes(), pc.active()),
        (TO_HUNT.map(String::from).into(), ("Hunt".into(), Reason::Running))
    );
    pc
}

#[test]
fn the_profile_stays_until_the_program_ends() {
    let mut pc = kept_on();
    pc.fake.to_front(window(2, ASUS, "chrome.exe"));
    pc.fake.hide(WindowId(GAME));
    pc.seconds(60);
    assert_eq!((pc.fake.take_writes(), pc.active().0), (vec![], "Hunt".into()), "minimised, with a browser in front");
    pc.fake.close(WindowId(GAME));
    pc.seconds(1);
    assert_eq!(
        (pc.fake.take_writes(), pc.active()),
        (TO_DESKTOP.map(String::from).into(), ("Desktop".into(), Reason::NoGame))
    );
}

#[test]
fn a_visible_program_comes_before_one_that_only_runs() {
    let mut pc = kept_on();
    pc.command(json!({ "type": "add", "name": "Doom", "program": "doom.exe", "look": "Neutral" }));
    pc.fake.to_front(window(2, ASUS, "doom.exe"));
    pc.seconds(1);
    assert_eq!(pc.active(), ("Doom".into(), Reason::Game));
    pc.fake.close(WindowId(2));
    pc.seconds(1);
    assert_eq!(pc.active(), ("Hunt".into(), Reason::Running), "it still runs");
    pc.command(json!({ "type": "trigger", "profile": "Hunt", "trigger": "visible" }));
    pc.fake.hide(WindowId(GAME));
    pc.seconds(1);
    assert_eq!(pc.active().0, "Desktop");
}

#[test]
fn a_program_without_a_window_changes_every_monitor() {
    let mut pc = Pc::with_hunt();
    pc.command(json!({ "type": "trigger", "profile": "Hunt", "trigger": "running" }));
    pc.fake.world().programs.push(ProgramName::new("HuntGame.exe").unwrap());
    let profiles = |pc: &Pc| [ASUS, LENOVO].map(|screen| pc.app.wanted(&ScreenId::new(screen)).as_str().to_owned());
    pc.seconds(5);
    assert_eq!(profiles(&pc), ["Desktop", "Desktop"], "a window may still come");
    pc.seconds(1);
    assert_eq!(profiles(&pc), ["Hunt", "Hunt"]);
    pc.fake.to_front(window(GAME, ASUS, "HuntGame.exe"));
    pc.seconds(1);
    assert_eq!(profiles(&pc), ["Hunt", "Desktop"], "now it is clear where it belongs");
    pc.fake.close(WindowId(GAME));
    pc.fake.world().programs.clear();
    pc.seconds(1);
    assert_eq!(profiles(&pc), ["Desktop", "Desktop"]);
}

#[test]
fn a_hidden_program_that_gets_the_trigger_belongs_to_the_monitor_that_showed_it() {
    let mut pc = Pc::with_hunt();
    pc.play();
    pc.fake.hide(WindowId(GAME));
    pc.seconds(1);
    assert_eq!(pc.active().0, "Desktop");
    pc.command(json!({ "type": "trigger", "profile": "Hunt", "trigger": "running" }));
    for seconds in [1, 10] {
        pc.seconds(seconds);
        let profiles = [ASUS, LENOVO].map(|screen| pc.app.wanted(&ScreenId::new(screen)).as_str().to_owned());
        assert_eq!(profiles, ["Hunt", "Desktop"]);
    }
}
