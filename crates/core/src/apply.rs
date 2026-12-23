//! Brings one monitor to a look. Only what differs is sent, and every write is read back.

use crate::before::Before;
use crate::code::Level;
use crate::description::{Description, Setting};
use crate::line::{Line, Written};
use crate::look::{Levels, Look};
use crate::names::SettingId;

/// How sending a look ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ended {
    Done,
    /// The monitor stopped answering.
    Silent,
    /// A newer look is waiting, so the rest of this one was not sent.
    Replaced,
}

/// What is known about a monitor: its picture mode and that mode's levels, as far as they were read.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Known {
    pub mode: Option<Level>,
    pub levels: Levels,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Applied {
    pub ended: Ended,
    /// Whether anything was sent. If so, the monitor no longer shows the look it had before.
    pub wrote: bool,
    pub known: Known,
    /// The names of the settings that did not take their level.
    pub refused: Vec<String>,
}

impl Applied {
    pub fn new(ended: Ended) -> Applied {
        Applied { ended, wrote: false, known: Known::default(), refused: Vec::new() }
    }
}

/// How to send a look.
pub struct Sending<'a> {
    pub description: &'a Description,
    pub before: &'a mut Before,
    /// What is already known. It is not read again.
    pub known: Option<Known>,
    /// Also read the settings that the look leaves alone, to show them in the window.
    pub read_all: bool,
    pub replaced: &'a dyn Fn() -> bool,
}

impl Sending<'_> {
    pub fn apply(mut self, line: &mut Line, look: &Look) -> Applied {
        let mut applied = Applied::new(Ended::Done);
        if let Err(ended) = self.send_mode(line, look, &mut applied) {
            applied.ended = ended;
        }
        applied
    }

    fn send_mode(&mut self, line: &mut Line, look: &Look, applied: &mut Applied) -> Result<(), Ended> {
        let known = self.known.take();
        if let Some(picture) = &self.description.picture_mode {
            let now = match known.as_ref().and_then(|known| known.mode) {
                Some(mode) => mode,
                None => line.read(picture.code).ok_or(Ended::Silent)?.level,
            };
            applied.known.mode = Some(now);
            if let Some(wanted) = look.mode.filter(|mode| *mode != now) {
                self.before_write(applied)?;
                if now.means_off() || line.write(picture.code, wanted).ok_or(Ended::Silent)? == Written::Refused {
                    // The other settings are meant for a mode that is not on, so they must not be sent.
                    applied.refused.push("Picture mode".into());
                    return Ok(());
                }
                applied.known.mode = Some(wanted);
            }
        }
        applied.known.levels = known.map(|known| known.levels).unwrap_or_default();
        let settings = &self.description.settings;
        // A setting that a later one may have changed gets a second turn. If nothing changed it, that costs nothing.
        let again = settings.iter().flat_map(Setting::affects).filter_map(|id| self.description.setting(id));
        settings.iter().chain(again).try_for_each(|setting| self.send_setting(line, look, setting, applied))
    }

    fn send_setting(
        &mut self,
        line: &mut Line,
        look: &Look,
        setting: &Setting,
        applied: &mut Applied,
    ) -> Result<(), Ended> {
        let (id, mode) = (&setting.id, applied.known.mode);
        let own = look.settings.get(id).copied();
        // A setting that this look leaves alone goes back to what it was before an earlier look changed it.
        let earlier = self.before.get(mode, id);
        if own.or(earlier).is_none() && !self.read_all || applied.refused.contains(&setting.name) {
            return Ok(());
        }
        if let Some(need) = &setting.needs {
            self.level(line, &need.setting, applied)?;
        }
        if !self.description.usable(id, mode, &applied.known.levels) {
            return Ok(());
        }
        let now = self.level(line, id, applied)?;
        // A level from the config file is sent only if the monitor is known to have it.
        let known = |level: &Level| setting.accepts(*level) || earlier == Some(*level);
        let Some(wanted) = own.or(earlier).filter(known) else { return Ok(()) };
        if setting.is_off(now) {
            // It may be back the next time, so this answer must not count as its level.
            applied.known.levels.remove(id);
            applied.refused.push(setting.name.clone());
            return Ok(());
        }
        if wanted != now {
            self.before_write(applied)?;
            if own.is_some() {
                self.before.keep(mode, id, now);
            }
            // What the monitor changes by itself counts as changed by this look, so its second turn puts it back.
            for other in setting.affects() {
                let level = self.level(line, other, applied)?;
                if self.description.usable(other, mode, &applied.known.levels) {
                    self.before.keep(mode, other, level);
                }
            }
            let written = line.write(setting.code, wanted).ok_or(Ended::Silent)?;
            applied.known.levels.retain(|other, _| !setting.affects().any(|affected| affected == other));
            if written == Written::Refused {
                applied.refused.push(setting.name.clone());
                return Ok(());
            }
            applied.known.levels.insert(id.clone(), wanted);
        }
        if own.is_none() {
            self.before.forget(mode, id);
        }
        Ok(())
    }

    /// The present level. The monitor is asked only once.
    fn level(&self, line: &mut Line, id: &SettingId, applied: &mut Applied) -> Result<Level, Ended> {
        if let Some(level) = applied.known.levels.get(id) {
            return Ok(*level);
        }
        let setting = self.description.setting(id).expect("a description names only its own settings");
        let level = line.read(setting.code).ok_or(Ended::Silent)?.level;
        applied.known.levels.insert(id.clone(), level);
        Ok(level)
    }

    fn before_write(&self, applied: &mut Applied) -> Result<(), Ended> {
        if (self.replaced)() {
            return Err(Ended::Replaced);
        }
        applied.wrote = true;
        Ok(())
    }
}

/// Reads the look that a monitor has right now. None: it does not answer.
pub fn capture(line: &mut Line, description: &Description) -> Option<Look> {
    let mode = match &description.picture_mode {
        Some(picture) => Some(line.read(picture.code)?.level),
        None => None,
    };
    let mut look = Look { mode, ..Look::default() };
    for setting in &description.settings {
        if description.usable(&setting.id, mode, &look.settings) {
            let level = line.read(setting.code)?.level;
            if !setting.is_off(level) {
                look.settings.insert(setting.id.clone(), level);
            }
        }
    }
    Some(look)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::code::Code;
    use crate::fake::{ASUS, Fake, LENOVO, asus, id, lenovo, levels};
    use crate::hardware::Hardware;
    use crate::names::ScreenId;
    use std::cell::Cell;

    /// Sends looks to one monitor of the fake PC.
    struct Desk {
        fake: Fake,
        hardware: Hardware,
        screen: ScreenId,
        description: Description,
        before: Before,
    }

    impl Desk {
        fn new(screen: &str, description: Description) -> Desk {
            let fake = Fake::two_monitors();
            let hardware = fake.hardware();
            Desk { fake, hardware, screen: ScreenId::new(screen), description, before: Before::default() }
        }

        fn send(&mut self, look: &Look, read_all: bool, replaced: &dyn Fn() -> bool) -> Applied {
            let (description, before) = (&self.description, &mut self.before);
            let sending = Sending { description, before, known: None, read_all, replaced };
            sending.apply(&mut Line::new(&mut self.hardware, &self.screen), look)
        }

        fn apply(&mut self, look: &Look) -> Applied {
            self.send(look, false, &|| false)
        }

        fn capture(&mut self) -> Option<Look> {
            capture(&mut Line::new(&mut self.hardware, &self.screen), &self.description)
        }
    }

    fn look(mode: u16, settings: &[(&str, u16)]) -> Look {
        Look { mode: Some(Level(mode)), settings: levels(settings), ..Look::default() }
    }

    #[test]
    fn sends_the_mode_first_and_then_only_what_differs() {
        let mut desk = Desk::new(ASUS, asus());
        let fps = look(7, &[("gamma", 80), ("shadow-boost", 3), ("brightness", 90), ("contrast", 80)]);
        let applied = desk.apply(&fps);
        assert_eq!((applied.ended, applied.wrote, applied.known.mode), (Ended::Done, true, Some(Level(7))));
        assert_eq!(applied.refused, [""; 0]);
        assert_eq!(
            applied.known.levels,
            levels(&[("gamma", 80), ("shadow-boost", 3), ("brightness", 90), ("contrast", 80)])
        );
        assert_eq!(desk.fake.take_writes(), ["1 DC=7", "1 72=80", "1 E5=3", "1 10=90"]);
        let again = desk.apply(&fps);
        assert_eq!((again.ended, again.wrote), (Ended::Done, false));
        assert_eq!(desk.fake.writes(), [""; 0], "nothing differs, so nothing is sent");
    }

    #[test]
    fn a_setting_left_alone_goes_back_to_what_it_was_in_that_mode() {
        let mut desk = Desk::new(ASUS, asus());
        desk.apply(&look(7, &[("gamma", 80)]));
        desk.apply(&look(7, &[("gamma", 160)]));
        desk.apply(&look(10, &[]));
        desk.fake.take_writes();
        desk.apply(&look(7, &[("brightness", 90)]));
        assert_eq!(desk.fake.take_writes(), ["1 DC=7", "1 72=120", "1 10=90"]);
        assert_eq!(desk.before.get(Some(Level(7)), &id("gamma")), None);
        // From now on, a change with the monitor's own buttons stays.
        desk.fake.monitor(ASUS, |monitor| monitor.set(0x72, 100));
        desk.apply(&look(7, &[("brightness", 90)]));
        assert_eq!(desk.fake.writes(), [""; 0]);
    }

    #[test]
    fn locked_settings_and_unknown_levels_are_never_sent() {
        let mut desk = Desk::new(ASUS, asus());
        let applied = desk.apply(&look(3, &[("gamma", 80), ("temperature", 7), ("brightness", 300)]));
        assert_eq!((applied.ended, applied.refused), (Ended::Done, vec![]));
        assert_eq!(desk.fake.writes(), ["1 DC=3"]);
    }

    #[test]
    fn nothing_is_sent_to_a_setting_that_is_off_right_now() {
        let mut desk = Desk::new(ASUS, asus());
        desk.fake.monitor(ASUS, |monitor| {
            monitor.mode = 7;
            monitor.set(0xE5, 0xFD);
        });
        assert!(!desk.capture().unwrap().settings.contains_key(&id("shadow-boost")));
        let applied = desk.apply(&look(7, &[("shadow-boost", 3), ("brightness", 90)]));
        assert_eq!((applied.ended, applied.refused), (Ended::Done, vec!["Shadow Boost".to_owned()]));
        assert_eq!(
            (applied.known.levels, desk.fake.take_writes()),
            (levels(&[("brightness", 90)]), vec!["1 10=90".into()])
        );

        desk.fake.monitor(ASUS, |monitor| monitor.mode = 0xFD);
        assert_eq!(desk.apply(&look(7, &[("brightness", 50)])).refused, ["Picture mode"]);
        assert_eq!(desk.fake.writes(), [""; 0]);
    }

    #[test]
    fn red_green_and_blue_wait_for_the_custom_temperature() {
        let mut desk = Desk::new(ASUS, asus());
        desk.apply(&look(7, &[("red", 90)]));
        assert_eq!(desk.fake.take_writes(), ["1 DC=7"], "this mode has 6500K");
        desk.apply(&look(7, &[("red", 90), ("temperature", 11)]));
        assert_eq!(desk.fake.take_writes(), ["1 14=11", "1 16=90"]);
        desk.apply(&look(4, &[("red", 90)]));
        assert_eq!(desk.fake.take_writes(), ["1 DC=4", "1 16=90"], "this mode has the custom temperature itself");
    }

    #[test]
    fn a_filter_that_switches_the_temperature_does_not_change_it_for_good() {
        let mut desk = Desk::new(ASUS, asus());
        desk.apply(&look(7, &[("blue-light-filter", 4)]));
        assert_eq!(desk.fake.take_writes(), ["1 DC=7", "1 E6=4", "1 14=5"], "this mode has 6500K");
        desk.apply(&look(7, &[("blue-light-filter", 0), ("temperature", 11)]));
        assert_eq!(desk.fake.take_writes(), ["1 14=11", "1 E6=0"]);
        desk.apply(&look(7, &[("blue-light-filter", 4), ("temperature", 5)]));
        assert_eq!(desk.fake.take_writes(), ["1 14=5", "1 E6=4", "1 14=5"]);
        desk.apply(&look(7, &[]));
        assert_eq!(desk.fake.take_writes(), ["1 E6=0", "1 14=5"]);
        assert!(desk.before.is_empty());
    }

    #[test]
    fn a_setting_that_another_one_holds_waits_until_it_is_free() {
        let mut desk = Desk::new(ASUS, asus());
        let applied = desk.apply(&look(7, &[("blue-light-filter", 4), ("brightness", 50)]));
        assert_eq!(applied.refused, [""; 0]);
        assert_eq!(desk.fake.take_writes(), ["1 DC=7", "1 E6=4", "1 14=5"]);
        desk.apply(&look(7, &[("brightness", 50)]));
        assert_eq!(desk.fake.take_writes(), ["1 E6=0", "1 10=50", "1 14=5"]);
        desk.apply(&look(7, &[("blue-light-filter", 4)]));
        assert_eq!(desk.fake.take_writes(), ["1 E6=4", "1 14=5"]);
        desk.apply(&look(7, &[]));
        assert_eq!(desk.fake.take_writes(), ["1 E6=0", "1 10=80", "1 14=5"], "80 is this mode's own brightness");
        assert!(desk.before.is_empty());
    }

    #[test]
    fn a_monitors_own_level_can_come_back_even_if_nobody_knows_it() {
        let mut desk = Desk::new(LENOVO, lenovo());
        desk.fake.monitor(LENOVO, |monitor| monitor.set(0x14, 18));
        let desktop = desk.capture().unwrap();
        assert_eq!(
            desktop,
            Look { mode: None, ..look(0, &[("temperature", 18), ("brightness", 75), ("contrast", 75)]) }
        );
        desk.apply(&Look { mode: None, ..look(0, &[("temperature", 11), ("red", 90)]) });
        desk.apply(&desktop);
        assert_eq!(desk.fake.writes(), ["2 14=11", "2 16=90", "2 14=18"]);
    }

    #[test]
    fn a_setting_that_the_monitor_refuses_does_not_stop_the_others() {
        let mut desk = Desk::new(ASUS, asus());
        desk.fake.monitor(ASUS, |monitor| monitor.refuses.push(0x72));
        let applied = desk.apply(&look(7, &[("gamma", 80), ("brightness", 90)]));
        assert_eq!((applied.ended, applied.refused), (Ended::Done, vec!["Gamma".to_owned()]));
        assert_eq!(applied.known.levels, levels(&[("gamma", 120), ("brightness", 90)]));
        desk.fake.monitor(ASUS, |monitor| monitor.refuses.push(0xDC));
        desk.fake.take_writes();
        let applied = desk.apply(&look(4, &[("brightness", 10)]));
        assert_eq!(applied.refused, ["Picture mode"]);
        assert_eq!(desk.fake.writes(), ["1 DC=4"; 5], "brightness 10 was meant for another mode");
    }

    #[test]
    fn a_newer_look_stops_an_older_one_between_two_writes() {
        let mut desk = Desk::new(ASUS, asus());
        let asked = Cell::new(0);
        let replaced = || asked.replace(asked.get() + 1) == 1;
        let applied = desk.send(&look(7, &[("gamma", 80), ("brightness", 90)]), false, &replaced);
        assert_eq!((applied.ended, applied.wrote), (Ended::Replaced, true));
        assert_eq!(desk.fake.writes(), ["1 DC=7"]);
        assert!(!desk.send(&look(4, &[]), false, &|| true).wrote);
    }

    #[test]
    fn a_silent_monitor_is_reported_wherever_it_stops() {
        for after in 0..12 {
            let mut desk = Desk::new(ASUS, asus());
            desk.fake.monitor(ASUS, |monitor| monitor.answers = Some(after));
            let applied = desk.apply(&look(7, &[("red", 90), ("gamma", 80)]));
            let enough = 5;
            assert_eq!(applied.ended, if after < enough { Ended::Silent } else { Ended::Done }, "{after} answers");
            desk.fake.monitor(ASUS, |monitor| monitor.answers = Some(after.min(8)));
            assert_eq!(desk.capture(), None);
        }
    }

    #[test]
    fn everything_can_be_read_for_the_window() {
        let mut desk = Desk::new(ASUS, asus());
        let applied = desk.send(&look(7, &[("gamma", 80)]), true, &|| false);
        assert_eq!(applied.known.levels.len(), 8, "all but red, green and blue");
        assert_eq!(applied.known.levels[&id("overdrive")], Level(10));
        assert_eq!(desk.fake.writes(), ["1 DC=7", "1 72=80"]);
    }

    #[test]
    fn captures_what_can_be_changed() {
        let mut desk = Desk::new(ASUS, asus());
        assert_eq!(desk.capture(), Some(look(10, &[("brightness", 65), ("overdrive", 10)])));
        assert_eq!(desk.fake.writes(), [""; 0]);
        assert_eq!(Code::try_from(0xDC).map(Code::get), Ok(0xDC));
    }
}
