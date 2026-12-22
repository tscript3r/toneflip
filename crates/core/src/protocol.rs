//! What the two programs tell each other, as one line of JSON per message.
//!
//! `window/src/protocol.ts` has the same types. A test compares both through `window/src/test/state.json`.

use crate::code::Level;
use crate::config::Theme;
use crate::description::{Mode, Setting, StartingLook};
use crate::graphics::Graphics;
use crate::look::{Levels, Look};
use crate::names::{ModelId, ProfileId, ProfileName, ProgramName, ScreenId, SettingId};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The window asks the tray program for something.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum Command {
    /// The only one that no page sends: the window program has no window any more, after so many orders for one.
    Closed {
        orders: u32,
    },
    /// A page has loaded.
    Ready,
    /// The user picked a profile by hand.
    Pick {
        profile: ProfileId,
    },
    Automatic {
        on: bool,
    },
    /// "Show it now", or the end of it.
    Show {
        profile: Option<ProfileId>,
    },
    Mode {
        profile: ProfileId,
        model: ModelId,
        level: Level,
    },
    /// Without a level, the profile leaves the setting alone.
    Set {
        profile: ProfileId,
        model: ModelId,
        setting: SettingId,
        level: Option<Level>,
    },
    Graphics {
        profile: ProfileId,
        model: ModelId,
        graphics: Graphics,
    },
    /// List the open programs.
    Programs,
    Add {
        name: String,
        program: String,
        look: String,
    },
    Remove {
        profile: ProfileName,
    },
    Allow {
        model: ModelId,
        on: bool,
    },
    LookAgain,
    Time {
        screen: ScreenId,
    },
    Report {
        screen: ScreenId,
    },
    Autostart {
        on: bool,
    },
    News {
        on: bool,
    },
    Theme {
        theme: Theme,
    },
    Welcomed,
    OpenWindow,
    Quit,
}

/// The tray program tells the window program what to do. `S` is [`State`], or unread JSON for the window program.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum Order<S> {
    /// Open the main window, or bring it to the front.
    Open,
    /// Open the panel of the tray icon, which is at this point of the screen.
    Panel { x: i32, y: i32 },
    /// Pass this on to the pages.
    State { state: S },
}

/// Everything the window shows.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct State {
    pub version: &'static str,
    pub welcomed: bool,
    pub automatic: bool,
    pub autostart: bool,
    pub news: bool,
    pub theme: Theme,
    /// The profile that is on, and why.
    pub active: ProfileId,
    pub reason: Reason,
    /// The Desktop profile comes first.
    pub profiles: Vec<Profile>,
    pub monitors: Vec<Monitor>,
    pub programs: Vec<Program>,
    pub problems: Vec<Problem>,
    /// Why the last game was not added.
    pub error: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Reason {
    NoGame,
    Game,
    Picked,
    Showing,
    Paused,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Profile {
    pub name: ProfileId,
    pub programs: Vec<ProgramName>,
    /// One look for every connected model.
    pub looks: BTreeMap<ModelId, Look>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Monitor {
    pub screen: ScreenId,
    pub model: ModelId,
    pub number: u32,
    pub name: String,
    pub short_name: String,
    pub note: String,
    /// It has a description file.
    pub full: bool,
    pub answers: bool,
    /// Milliseconds.
    pub time: Option<u128>,
    pub allowed: bool,
    /// The profile that this monitor should show now.
    pub profile: ProfileId,
    /// Each mode with the levels that it has now, as far as they are known.
    pub modes: Vec<Mode>,
    /// The same for a monitor without modes.
    pub levels: Levels,
    pub settings: Vec<Setting>,
    pub looks: Vec<StartingLook>,
    pub vibrance: bool,
    pub hue: bool,
    /// The file with the report, once there is one.
    pub report: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Program {
    pub title: String,
    pub program: ProgramName,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum Problem {
    /// The monitor does not answer, so a profile waits.
    Silent {
        monitor: String,
    },
    /// The same, but it still shows a game's profile.
    NotBack {
        monitor: String,
        profile: ProfileId,
    },
    /// The monitor kept its own levels.
    Refused {
        monitor: String,
        settings: Vec<String>,
    },
    Hdr {
        monitor: String,
    },
    /// NVIDIA's own sliders come on top of every profile. In percent.
    Nvidia {
        setting: String,
        level: u16,
    },
    BrokenConfig {
        kept: String,
    },
    NotSaved {
        why: String,
    },
}

impl Problem {
    /// Whether the tray icon shows it. The others are advice about settings that Toneflip can't change.
    pub fn needs_attention(&self) -> bool {
        !matches!(self, Problem::Hdr { .. } | Problem::Nvidia { .. })
    }
}
