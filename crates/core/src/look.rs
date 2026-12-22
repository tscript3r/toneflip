//! A look: everything a profile wants on one monitor.

use crate::code::Level;
use crate::graphics::Graphics;
use crate::names::SettingId;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Levels of monitor settings.
pub type Levels = BTreeMap<SettingId, Level>;

/// Settings that are not in here are left alone.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default)]
pub struct Look {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<Level>,
    pub settings: Levels,
    pub graphics: Graphics,
}
