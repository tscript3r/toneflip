//! The line to one monitor. A monitor may miss a command or need a moment, so everything is tried a few times.

use crate::code::{Code, Level};
use crate::hardware::{Clock, Hardware, Reading};
use crate::names::ScreenId;
use std::time::Duration;

pub const TRIES: u32 = 5;
const BETWEEN_TRIES: Duration = Duration::from_millis(110);
/// A monitor can stay silent for a few seconds while it changes its picture mode.
const TRIES_AFTER_MODE: u32 = 25;

/// Runs `attempt` until it gives something, with a pause before every try but the first.
pub fn retry<T>(clock: &mut dyn Clock, tries: u32, mut attempt: impl FnMut() -> Option<T>) -> Option<T> {
    (0..tries).find_map(|turn| {
        if turn > 0 {
            clock.pause(BETWEEN_TRIES);
        }
        attempt()
    })
}

pub struct Line<'a> {
    hardware: &'a mut Hardware,
    screen: &'a ScreenId,
}

/// What a monitor did with a new level.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Written {
    Taken,
    /// It answers, but keeps its old level.
    Refused,
}

impl<'a> Line<'a> {
    pub fn new(hardware: &'a mut Hardware, screen: &'a ScreenId) -> Line<'a> {
        Line { hardware, screen }
    }

    /// None: the monitor does not answer.
    pub fn read(&mut self, code: Code) -> Option<Reading> {
        self.read_within(TRIES, code)
    }

    fn read_within(&mut self, tries: u32, code: Code) -> Option<Reading> {
        let Hardware { monitors, clock, .. } = &mut *self.hardware;
        retry(&mut **clock, tries, || monitors.read(self.screen, code))
    }

    /// Writes a level and reads it back. None: the monitor does not answer any more.
    pub fn write(&mut self, code: Code, level: Level) -> Option<Written> {
        self.write_within(TRIES, code, level)
    }

    /// The same for the picture mode, with more patience.
    pub fn write_mode(&mut self, code: Code, mode: Level) -> Option<Written> {
        self.write_within(TRIES_AFTER_MODE, code, mode)
    }

    fn write_within(&mut self, tries: u32, code: Code, level: Level) -> Option<Written> {
        for turn in 0..TRIES {
            if turn > 0 {
                self.hardware.clock.pause(BETWEEN_TRIES);
            }
            self.hardware.monitors.write(self.screen, code, level);
            if self.read_within(tries, code)?.level == level {
                return Some(Written::Taken);
            }
        }
        Some(Written::Refused)
    }

    /// How long an answer takes. None: the monitor does not answer.
    pub fn first_time(&mut self, code: Code) -> Option<Duration> {
        (0..TRIES).find_map(|turn| {
            if turn > 0 {
                self.hardware.clock.pause(BETWEEN_TRIES);
            }
            self.time_once(code)
        })
    }

    /// The same, more exact: the middle one of five answers.
    pub fn time(&mut self, code: Code) -> Option<Duration> {
        let mut times = [Duration::ZERO; 5];
        for time in &mut times {
            *time = self.time_once(code)?;
        }
        times.sort();
        Some(times[2])
    }

    fn time_once(&mut self, code: Code) -> Option<Duration> {
        let start = self.hardware.clock.now();
        self.hardware.monitors.read(self.screen, code)?;
        Some(self.hardware.clock.now() - start)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::{ASUS, Fake};

    #[test]
    fn a_busy_monitor_gets_five_tries() {
        let fake = Fake::two_monitors();
        let (mut hardware, screen) = (fake.hardware(), ScreenId::new(ASUS));
        let read = |busy: u32, hardware: &mut Hardware| {
            fake.monitor(ASUS, |monitor| monitor.busy = busy);
            Line::new(hardware, &screen).read(Code::BRIGHTNESS).map(|reading| reading.level)
        };
        assert_eq!(read(4, &mut hardware), Some(Level(65)));
        assert_eq!(read(5, &mut hardware), None);
        assert_eq!(fake.writes(), [""; 0]);
    }

    #[test]
    fn a_write_that_gets_lost_is_sent_again() {
        let fake = Fake::two_monitors();
        let (mut hardware, screen) = (fake.hardware(), ScreenId::new(ASUS));
        let mut write = |lost: u32| {
            fake.monitor(ASUS, |monitor| monitor.loses = lost);
            Line::new(&mut hardware, &screen).write(Code::BRIGHTNESS, Level(lost as u16))
        };
        assert_eq!(write(4), Some(Written::Taken));
        assert_eq!(fake.writes().len(), 5);
        let start = fake.now();
        assert_eq!(write(5), Some(Written::Refused));
        assert_eq!(fake.writes().len(), 10);
        // Five writes, five answers and four pauses, 100 to 120 ms apart as the plan says.
        assert_eq!(fake.now() - start, Duration::from_millis(10 * 60 + 4 * 110));
    }

    #[test]
    fn a_new_picture_mode_may_take_seconds() {
        let fake = Fake::two_monitors();
        let (mut hardware, screen) = (fake.hardware(), ScreenId::new(ASUS));
        let mode = Code::try_from(0xDC).unwrap();
        fake.monitor(ASUS, |monitor| monitor.busy_after_mode = 24);
        assert_eq!(Line::new(&mut hardware, &screen).write_mode(mode, Level(7)), Some(Written::Taken));
        assert_eq!(fake.writes().len(), 1, "waiting is not a reason to write again");
        fake.monitor(ASUS, |monitor| monitor.busy_after_mode = 25);
        assert_eq!(Line::new(&mut hardware, &screen).write_mode(mode, Level(10)), None);
    }

    #[test]
    fn measures_how_long_an_answer_takes() {
        let fake = Fake::two_monitors();
        let (mut hardware, screen) = (fake.hardware(), ScreenId::new(ASUS));
        assert_eq!(Line::new(&mut hardware, &screen).time(Code::BRIGHTNESS), Some(Duration::from_millis(60)));
        fake.monitor(ASUS, |monitor| monitor.busy = 1);
        assert_eq!(Line::new(&mut hardware, &screen).time(Code::BRIGHTNESS), None);
        fake.monitor(ASUS, |monitor| monitor.busy = 4);
        assert_eq!(Line::new(&mut hardware, &screen).first_time(Code::BRIGHTNESS), Some(Duration::from_millis(60)));
    }
}
