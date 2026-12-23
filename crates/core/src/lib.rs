//! Rules, profiles, config and monitor descriptions. No Windows calls.

pub mod app;
pub mod apply;
pub mod before;
pub mod capabilities;
pub mod card;
pub mod code;
pub mod config;
pub mod description;
#[cfg(any(test, feature = "fake"))]
pub mod fake;
pub mod family;
pub mod front;
pub mod graphics;
pub mod hardware;
pub mod inbox;
pub mod library;
pub mod line;
pub mod look;
pub mod measured;
pub mod names;
pub mod protocol;
pub mod ramp;
pub mod report;
pub mod running;
pub mod screen;
pub mod selftest;
pub mod state;
pub mod store;
pub mod support;
pub mod switcher;
mod trial;
pub mod vendors;
pub mod worker;
