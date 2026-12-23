//! Finds out on the user's own monitor what its model can do: it tries every setting in every picture mode.
//!
//! A maker's table says what to try, and nothing else is ever sent. Whatever is changed is put back, also when the test
//! ends early.

use crate::before::Before;
use crate::code::{Code, Level};
use crate::description::{Description, Mode, PictureMode, Scale, Setting};
use crate::line::{Line, Written};
use crate::look::Levels;
use crate::names::SettingId;
use std::collections::BTreeSet;

/// Why a test has no result.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stopped {
    /// Something else had to be done.
    Interrupted,
    /// The monitor stopped answering, or it refuses every picture mode.
    Failed,
}

/// What a test has found.
#[derive(Clone, Debug, PartialEq)]
pub struct Measured {
    /// Its locks, levels and choices are what this monitor really has.
    pub description: Description,
    /// The picture mode in which the monitor was, and is again.
    pub mode: Level,
}

/// How far a test is, counted in settings of every picture mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Progress {
    pub done: usize,
    pub total: usize,
}

pub struct SelfTest<'a> {
    pub line: Line<'a>,
    pub description: &'a Description,
    /// If the monitor goes silent, the levels that it should have again stay in here.
    pub before: &'a mut Before,
    pub interrupted: &'a dyn Fn() -> bool,
    pub progress: &'a mut dyn FnMut(Progress),
}

impl SelfTest<'_> {
    pub fn run(mut self) -> Result<Measured, Stopped> {
        // Without picture modes, there is nothing to find out.
        let picture = self.description.picture_mode.as_ref().ok_or(Stopped::Failed)?;
        let mode = self.read(picture.code)?;
        let result = self.try_modes(picture);
        self.write(picture.code, mode)?;
        result.map(|description| Measured { description, mode })
    }

    fn try_modes(&mut self, picture: &PictureMode) -> Result<Description, Stopped> {
        let mut settings = self.description.settings.clone();
        let (mut modes, mut known) = (Vec::new(), BTreeSet::new());
        for (at, mode) in picture.modes.iter().enumerate() {
            self.next(picture, at, 0)?;
            // Some monitors list a mode that they refuse.
            if self.write(picture.code, mode.level)? == Written::Refused {
                continue;
            }
            let earlier = self.before.clone();
            let own = self.levels(picture.code, &settings)?;
            for (id, &level) in &own {
                self.before.keep(Some(mode.level), id, level);
            }
            let locks = self.try_settings(picture, at, &own, &mut settings, &mut known);
            let lost = self.put_back(&settings, &own)?;
            let mut levels = own;
            for (id, level) in &mut levels {
                *level = self.before.get(Some(mode.level), id).unwrap_or(*level);
            }
            *self.before = earlier;
            for id in lost {
                self.before.keep(Some(mode.level), &id, levels[&id]);
            }
            modes.push(Mode { level: mode.level, name: mode.name.clone(), locks: locks?, levels });
        }
        if modes.is_empty() {
            return Err(Stopped::Failed);
        }
        for mode in &mut modes {
            mode.levels.retain(|id, level| settings.iter().any(|setting| setting.id == *id && setting.accepts(*level)));
        }
        let note = "Tested on this PC. Each picture mode remembers its own settings.".into();
        let picture_mode = Some(PictureMode { code: picture.code, modes });
        Ok(Description { note, picture_mode, settings, ..self.description.clone() }.with_usable_looks())
    }

    /// Tries every setting in the picture mode that is on, and gives those that it locks.
    fn try_settings(
        &mut self,
        picture: &PictureMode,
        at: usize,
        own: &Levels,
        settings: &mut [Setting],
        known: &mut BTreeSet<SettingId>,
    ) -> Result<Vec<SettingId>, Stopped> {
        let (mode, mut locks) = (picture.modes[at].level, Vec::new());
        for index in 0..settings.len() {
            self.next(picture, at, index)?;
            let setting = settings[index].clone();
            if !self.is_ready(settings, &setting, &locks)? {
                continue;
            }
            // Read before the first change, because that can already change other settings too.
            let is_new = !known.contains(&setting.id);
            let before = if is_new { Some(self.levels(picture.code, settings)?) } else { None };
            if !own.contains_key(&setting.id) || !self.can_change(picture.code, mode, &setting)? {
                locks.push(setting.id);
            } else if let Some(before) = before {
                self.look_closer(picture.code, settings, index, &before)?;
                known.insert(setting.id);
            }
        }
        Ok(locks)
    }

    /// Sets what a setting needs, such as the custom temperature for red, green and blue.
    fn is_ready(&mut self, settings: &[Setting], setting: &Setting, locks: &[SettingId]) -> Result<bool, Stopped> {
        let need = setting.needs.as_ref();
        let Some((need, other)) = need.and_then(|need| Some((need, settings.iter().find(|s| s.id == need.setting)?)))
        else {
            return Ok(true);
        };
        let is_met = self.read(other.code)? == need.level;
        Ok(is_met || !locks.contains(&other.id) && self.write(other.code, need.level)? == Written::Taken)
    }

    fn can_change(&mut self, picture: Code, mode: Level, setting: &Setting) -> Result<bool, Stopped> {
        let now = self.read(setting.code)?;
        if setting.is_off(now) {
            return Ok(false);
        }
        let taken = self.write(setting.code, other_level(setting, now))? == Written::Taken;
        // Some settings belong to one picture mode, and a change of them switches the monitor to it.
        let stays = self.read(picture)? == mode;
        self.write(setting.code, now)?;
        if !stays {
            self.write(picture, mode)?;
        }
        Ok(taken && stays)
    }

    /// Done once for every setting: tries all of its choices, and finds the settings that change with it.
    fn look_closer(
        &mut self,
        picture: Code,
        settings: &mut [Setting],
        index: usize,
        before: &Levels,
    ) -> Result<(), Stopped> {
        let setting = &settings[index];
        let now = before[&setting.id];
        let mut refused = Vec::new();
        for choice in setting.choices().iter().filter(|choice| choice.level != now) {
            if self.write(setting.code, choice.level)? == Written::Refused {
                refused.push(choice.level);
            }
        }
        if setting.choices().is_empty() {
            self.write(setting.code, other_level(setting, now))?;
        }
        let after = self.levels(picture, settings)?;
        self.write(setting.code, now)?;
        let has_changed = |id: &SettingId, level: &Level| after.get(id).is_some_and(|now| now != level);
        let disturbs = before.iter().filter(|(id, level)| **id != setting.id && has_changed(id, level));
        let disturbs: Vec<SettingId> = disturbs.map(|(id, _)| id.clone()).collect();
        for other in settings.iter().filter(|other| disturbs.contains(&other.id)) {
            self.write(other.code, before[&other.id])?;
        }
        let setting = &mut settings[index];
        setting.disturbs = disturbs;
        if let Scale::Choices(choices) = &mut setting.scale {
            choices.retain(|choice| !refused.contains(&choice.level));
        }
        Ok(())
    }

    /// Gives the settings that did not go back.
    fn put_back(&mut self, settings: &[Setting], own: &Levels) -> Result<Vec<SettingId>, Stopped> {
        let mut lost = Vec::new();
        for setting in settings {
            if let Some(&level) = own.get(&setting.id)
                && self.read(setting.code)? != level
                && self.write(setting.code, level)? == Written::Refused
            {
                lost.push(setting.id.clone());
            }
        }
        Ok(lost)
    }

    /// What the settings have now. One that does not answer in this picture mode is missing.
    fn levels(&mut self, picture: Code, settings: &[Setting]) -> Result<Levels, Stopped> {
        let mut levels = Levels::new();
        for setting in settings {
            match self.line.read(setting.code) {
                Some(reading) => drop(levels.insert(setting.id.clone(), reading.level)),
                // Is it only this setting, or the whole monitor?
                None => drop(self.read(picture)?),
            }
        }
        Ok(levels)
    }

    fn read(&mut self, code: Code) -> Result<Level, Stopped> {
        self.line.read(code).map(|reading| reading.level).ok_or(Stopped::Failed)
    }

    fn write(&mut self, code: Code, level: Level) -> Result<Written, Stopped> {
        self.line.write(code, level).ok_or(Stopped::Failed)
    }

    fn next(&mut self, picture: &PictureMode, mode: usize, setting: usize) -> Result<(), Stopped> {
        let each = self.description.settings.len();
        (self.progress)(Progress { done: mode * each + setting, total: picture.modes.len() * each });
        if (self.interrupted)() { Err(Stopped::Interrupted) } else { Ok(()) }
    }
}

/// A level to try: another choice, or a small step on a slider.
fn other_level(setting: &Setting, now: Level) -> Level {
    match &setting.scale {
        Scale::Choices(choices) => choices.iter().map(|choice| choice.level).find(|&level| level != now).unwrap_or(now),
        Scale::Slider { highest, .. } => {
            // The menus of some monitors go in steps of five.
            let step = (highest.0 / 10).max(1);
            Level(now.0.checked_sub(step).unwrap_or(now.0 + step))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::capabilities::Capabilities;
    use crate::fake::{ASUS, Fake, id};
    use crate::family;
    use crate::hardware::{Clock, Hardware};
    use crate::library;
    use crate::names::{ModelId, ScreenId};
    use std::cell::Cell;

    /// A fake XG27ACMG that locks what the real one was found to lock.
    struct Desk {
        fake: Fake,
        hardware: Hardware,
        real: Description,
        /// What Toneflip would make of it without its description file.
        table: Description,
        before: Before,
        progress: Vec<Progress>,
    }

    impl Desk {
        fn new() -> Desk {
            let real = library::find(&ModelId::new("AUS1B5E").unwrap()).unwrap();
            let (fake, screen) = (Fake::real_asus(), ScreenId::new(ASUS));
            let mut hardware = fake.hardware();
            let answer = Capabilities::parse(include_str!("../../../monitors/captured/asus-xg27acmg.txt"));
            let mut line = Line::new(&mut hardware, &screen);
            let (model, name) = (real.model.clone(), real.name.clone());
            let standard = Description::standard(model, name, "XG27ACMG".into(), &answer, |_| Some(Level(100)));
            let table = family::find(&standard, &answer, &mut |code| line.read(code)).unwrap();
            Desk { fake, hardware, real, table, before: Before::default(), progress: Vec::new() }
        }

        fn test(&mut self, interrupted: &dyn Fn() -> bool) -> Result<Measured, Stopped> {
            let screen = ScreenId::new(ASUS);
            let test = SelfTest {
                line: Line::new(&mut self.hardware, &screen),
                description: &self.table,
                before: &mut self.before,
                interrupted,
                progress: &mut |progress| self.progress.push(progress),
            };
            test.run()
        }

        fn state(&self) -> (u16, impl PartialEq + std::fmt::Debug + use<>) {
            self.fake.monitor(ASUS, |monitor| (monitor.mode, monitor.levels.clone()))
        }
    }

    #[test]
    fn finds_what_was_found_by_hand() {
        let mut desk = Desk::new();
        let start = desk.state();
        desk.table.picture_mode.as_mut().unwrap().modes.insert(
            2,
            Mode { level: Level(3), name: "Listed but refused".into(), locks: Vec::new(), levels: Levels::new() },
        );
        let Measured { description, mode } = desk.test(&|| false).unwrap();
        assert_eq!((desk.state(), mode), (start, Level(10)), "everything is back");
        assert_eq!((description.check(), &desk.before), (Ok(()), &Before::default()));

        let found = description.picture_mode.unwrap().modes;
        let known = &desk.real.picture_mode.as_ref().unwrap().modes;
        assert_eq!(found.len(), known.len());
        for (found, known) in found.iter().zip(known) {
            let tried = |setting: &&SettingId| desk.table.setting(setting).is_some();
            let (mut locks, mut expected): (Vec<_>, Vec<_>) =
                (found.locks.iter().collect(), known.locks.iter().filter(tried).collect());
            locks.sort();
            expected.sort();
            assert_eq!((&found.level, locks), (&known.level, expected), "{}", known.name);
            let levels: Levels = known.levels.clone().into_iter().filter(|(id, _)| tried(&id)).collect();
            for (id, level) in levels {
                assert_eq!(found.levels[&id], level, "{} {}", known.name, id.as_str());
            }
        }
        let total = 10 * desk.table.settings.len();
        assert_eq!(desk.progress.first(), Some(&Progress { done: 0, total }));
        assert_eq!(desk.progress.last(), Some(&Progress { done: total - 1, total }));
        assert!(desk.progress.is_sorted_by_key(|progress| progress.done));
        let seconds = desk.fake.now().as_secs();
        assert!((30..180).contains(&seconds), "the window says about two minutes, and it takes {seconds} seconds");
    }

    #[test]
    fn learns_which_choices_and_side_effects_a_setting_has() {
        let mut desk = Desk::new();
        desk.fake.monitor(ASUS, |monitor| {
            monitor.disturbs = vec![(0x72, 0x10, 33)];
            monitor.refuses_levels = vec![(0x72, 140), (0x14, 9)];
        });
        let start = desk.state();
        let found = desk.test(&|| false).unwrap().description;
        assert_eq!(desk.state(), start);
        let gamma = found.setting(&id("gamma")).unwrap();
        assert_eq!(gamma.disturbs, [id("brightness")]);
        assert!(gamma.accepts(Level(160)) && !gamma.accepts(Level(140)));
        assert!(!found.setting(&id("temperature")).unwrap().accepts(Level(9)));
        assert_eq!(found.setting(&id("contrast")).unwrap().disturbs, []);
    }

    #[test]
    fn a_setting_that_switches_the_mode_counts_as_locked() {
        let mut desk = Desk::new();
        desk.fake.monitor(ASUS, |monitor| {
            monitor.belongs = vec![(0xE5, 5)];
            monitor.locks.clear();
            for levels in monitor.levels.values_mut() {
                levels.insert(0x8A, 0xFE);
            }
        });
        let start = desk.state();
        let found = desk.test(&|| false).unwrap().description;
        assert_eq!(desk.state(), start);
        let locks = |mode| found.mode(Level(mode)).unwrap().locks.clone();
        assert_eq!(locks(4), [id("shadow-boost"), id("saturation")]);
        assert_eq!(locks(5), [id("saturation")], "it says that it is off");
        assert_eq!(found.looks[1].note, "Gamma 1.8, Shadow Boost 2");
    }

    #[test]
    fn an_early_end_puts_everything_back() {
        for turns in [0, 1, 5, 12, 40] {
            let mut desk = Desk::new();
            let (start, left) = (desk.state(), Cell::new(turns));
            let interrupted = || left.replace(left.get() - 1) == 0;
            assert_eq!(desk.test(&interrupted), Err(Stopped::Interrupted));
            assert_eq!((desk.state(), &desk.before), (start, &Before::default()), "after {turns} settings");
        }
    }

    #[test]
    fn a_silent_monitor_leaves_the_levels_to_go_back_to() {
        let mut desk = Desk::new();
        desk.before.keep(Some(Level(1)), &id("gamma"), Level(160));
        let own = desk.fake.monitor(ASUS, |monitor| {
            monitor.answers = Some(30);
            monitor.levels[&1].clone()
        });
        assert_eq!(desk.test(&|| false), Err(Stopped::Failed));
        assert_eq!(desk.before.get(Some(Level(1)), &id("gamma")), Some(Level(160)), "that is a profile's");
        assert_eq!(desk.before.get(Some(Level(1)), &id("brightness")), Some(Level(own[&0x10])));

        desk.fake.monitor(ASUS, |monitor| {
            (monitor.answers, monitor.mode, monitor.modes) = (None, 42, vec![42]);
            monitor.levels.insert(42, monitor.levels[&1].clone());
        });
        assert_eq!(desk.test(&|| false), Err(Stopped::Failed), "it refuses every mode");
        desk.table.picture_mode = None;
        assert_eq!(desk.test(&|| false), Err(Stopped::Failed));
    }

    #[test]
    fn a_level_that_does_not_go_back_is_remembered() {
        let mut desk = Desk::new();
        // It takes every level but the one that it had.
        desk.fake.monitor(ASUS, |monitor| monitor.refuses_levels = vec![(0x10, 90)]);
        let found = desk.test(&|| false).unwrap().description;
        assert_eq!(desk.before.get(Some(Level(1)), &id("brightness")), Some(Level(90)));
        assert_eq!(desk.before.get(Some(Level(4)), &id("brightness")), None);
        assert_eq!(found.mode(Level(1)).unwrap().levels[&id("brightness")], Level(90));
    }

    #[test]
    fn a_step_on_a_slider_stays_inside() {
        let mut desk = Desk::new();
        let setting = desk.table.settings.iter_mut().find(|setting| setting.id == id("brightness")).unwrap();
        assert_eq!([0, 9, 10, 100].map(|now| other_level(setting, Level(now)).0), [10, 19, 0, 90]);
        setting.scale = Scale::Slider { highest: Level(5), neutral: None, step: None };
        assert_eq!([0, 5].map(|now| other_level(setting, Level(now)).0), [1, 4]);
        setting.scale = Scale::Choices(Vec::new());
        assert_eq!(other_level(setting, Level(5)), Level(5));
    }
}
