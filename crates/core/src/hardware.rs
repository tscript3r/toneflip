//! What Toneflip needs from the hardware. `crates/hardware` has the real calls, tests bring a fake.

use crate::code::{Code, Level};
use crate::graphics::{Hue, Vibrance};
use crate::names::{ModelId, ScreenId};
use crate::ramp::Ramp;
use serde::{Deserialize, Serialize};
use std::time::Duration;

/// A connected monitor, as Windows knows it.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct Connected {
    pub screen: ScreenId,
    pub model: ModelId,
    /// The number that Windows gives this display.
    pub number: u32,
    /// The name that the monitor gives itself. It can be empty.
    pub name: String,
    pub hdr: bool,
}

/// A monitor's answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reading {
    pub level: Level,
    pub highest: Level,
}

pub trait Displays {
    /// Looks again for monitors.
    fn connected(&mut self) -> Vec<Connected>;
}

/// The monitors' own settings (DDC/CI). None means that the monitor did not answer.
pub trait Monitors {
    fn capabilities(&mut self, screen: &ScreenId) -> Option<String>;
    fn read(&mut self, screen: &ScreenId, code: Code) -> Option<Reading>;
    fn write(&mut self, screen: &ScreenId, code: Code, level: Level);
}

/// Vibrance and hue. Every maker of graphics cards has its own functions for them. None means that the card can't do it.
pub trait Colours {
    fn vibrance(&mut self, screen: &ScreenId) -> Option<Vibrance>;
    fn set_vibrance(&mut self, screen: &ScreenId, value: Vibrance);
    fn hue(&mut self, screen: &ScreenId) -> Option<Hue>;
    fn set_hue(&mut self, screen: &ScreenId, value: Hue);
}

/// The gamma ramp, which works the same for every graphics card.
pub trait Ramps {
    fn ramp(&mut self, screen: &ScreenId) -> Option<Ramp>;
    fn set_ramp(&mut self, screen: &ScreenId, ramp: &Ramp);
}

pub trait Clock {
    fn now(&self) -> Duration;
    fn pause(&mut self, time: Duration);
}

pub struct Hardware {
    pub displays: Box<dyn Displays>,
    pub monitors: Box<dyn Monitors>,
    pub colours: Box<dyn Colours>,
    pub ramps: Box<dyn Ramps>,
    pub clock: Box<dyn Clock>,
}
