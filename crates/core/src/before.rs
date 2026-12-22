//! Levels that Toneflip has changed inside a picture mode, as they were before.
//!
//! A monitor remembers every change in its picture mode. Without this list, a setting that one profile changed would
//! stay changed in another profile that uses the same mode and leaves the setting alone.

use crate::code::Level;
use crate::look::Levels;
use crate::names::SettingId;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(transparent)]
pub struct Before(Vec<InMode>);

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
struct InMode {
    /// Empty for a monitor without picture modes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    mode: Option<Level>,
    settings: Levels,
}

impl Before {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn get(&self, mode: Option<Level>, id: &SettingId) -> Option<Level> {
        self.0.iter().find(|entry| entry.mode == mode)?.settings.get(id).copied()
    }

    /// Remembers a level. The first one stays: later ones are Toneflip's own.
    pub fn keep(&mut self, mode: Option<Level>, id: &SettingId, level: Level) {
        let at = self.0.iter().position(|entry| entry.mode == mode).unwrap_or_else(|| {
            self.0.push(InMode { mode, settings: Levels::new() });
            self.0.len() - 1
        });
        self.0[at].settings.entry(id.clone()).or_insert(level);
    }

    pub fn forget(&mut self, mode: Option<Level>, id: &SettingId) {
        self.0.retain_mut(|entry| {
            if entry.mode == mode {
                entry.settings.remove(id);
            }
            !entry.settings.is_empty()
        });
    }

    pub fn entries(&self) -> impl Iterator<Item = (Option<Level>, &Levels)> {
        self.0.iter().map(|entry| (entry.mode, &entry.settings))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_the_first_level_per_mode_until_it_is_back() {
        let gamma = SettingId::new("gamma").unwrap();
        let mut before = Before::default();
        before.keep(Some(Level(7)), &gamma, Level(120));
        before.keep(Some(Level(7)), &gamma, Level(80));
        before.keep(None, &gamma, Level(100));
        assert_eq!(before.get(Some(Level(7)), &gamma), Some(Level(120)));
        assert_eq!(before.get(Some(Level(4)), &gamma), None);
        assert_eq!(before.entries().count(), 2);
        before.forget(Some(Level(7)), &gamma);
        assert_eq!(before.get(Some(Level(7)), &gamma), None);
        assert_eq!(before.get(None, &gamma), Some(Level(100)));
        before.forget(None, &gamma);
        assert!(before.is_empty());
    }
}
