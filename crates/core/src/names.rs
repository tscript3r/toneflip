//! Names that identify things: a monitor model, one connected monitor, a program, a profile and a setting.

use serde::{Deserialize, Serialize};
use std::fmt;

/// Why a text can't be used as a name. The interface shows it as it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BadName(&'static str);

impl fmt::Display for BadName {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(self.0)
    }
}

/// Gives a name type its text access and its conversion for the config file.
macro_rules! text_type {
    ($name:ident) => {
        impl $name {
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }
        impl TryFrom<String> for $name {
            type Error = BadName;
            fn try_from(text: String) -> Result<Self, BadName> {
                Self::new(&text)
            }
        }
        impl From<$name> for String {
            fn from(name: $name) -> String {
                name.0
            }
        }
    };
}

/// Windows' hardware code of a monitor model, such as `AUS1B5E`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize, Serialize)]
#[serde(try_from = "String", into = "String")]
pub struct ModelId(String);
text_type!(ModelId);

impl ModelId {
    pub fn new(text: &str) -> Result<ModelId, BadName> {
        let known = text.len() == 7
            && text.bytes().take(3).all(|b| b.is_ascii_uppercase())
            && text.bytes().skip(3).all(|b| b.is_ascii_hexdigit());
        if known { Ok(ModelId(text.to_owned())) } else { Err(BadName("A monitor code looks like AUS1B5E.")) }
    }

    /// The three letters that stand for its maker.
    pub fn maker(&self) -> &str {
        &self.0[..3]
    }
}

/// One connected monitor: Windows' device path. It stays the same when Windows renumbers its displays.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize, Serialize)]
#[serde(transparent)]
pub struct ScreenId(String);

impl ScreenId {
    pub fn new(path: &str) -> ScreenId {
        ScreenId(path.to_owned())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The model is the second part of a path such as `\\?\DISPLAY#AUS1B5E#5&1a2b&0&UID4355#{...}`.
    pub fn model(&self) -> Option<ModelId> {
        ModelId::new(self.0.split('#').nth(1)?).ok()
    }
}

/// A program's file name, such as `cs2.exe`. Upper and lower case count as the same.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(try_from = "String", into = "String")]
pub struct ProgramName(String);
text_type!(ProgramName);

impl ProgramName {
    pub fn new(text: &str) -> Result<ProgramName, BadName> {
        let text = text.trim();
        if text.is_empty() {
            return Err(BadName("Enter the program's file name."));
        }
        if text.contains(['\\', '/', ':', '*', '?', '"', '<', '>', '|']) || text.chars().any(char::is_control) {
            return Err(BadName("Enter only the file name, without a folder."));
        }
        let has_ending = text.to_ascii_lowercase().ends_with(".exe");
        Ok(ProgramName(if has_ending { text.to_owned() } else { format!("{text}.exe") }))
    }
}

impl PartialEq for ProgramName {
    fn eq(&self, other: &ProgramName) -> bool {
        self.0.to_lowercase() == other.0.to_lowercase()
    }
}

/// The name of a game's profile. `Desktop` is taken by the profile that is on when no game is visible.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(try_from = "String", into = "String")]
pub struct ProfileName(String);
text_type!(ProfileName);

impl ProfileName {
    const LONGEST: usize = 60;

    pub fn new(text: &str) -> Result<ProfileName, BadName> {
        let text = text.trim();
        if text.is_empty() {
            return Err(BadName("Enter a name."));
        }
        if text.eq_ignore_ascii_case(ProfileId::DESKTOP) {
            return Err(BadName("Desktop is the profile for when no added program is visible. Choose another name."));
        }
        if text.chars().count() > Self::LONGEST || text.chars().any(char::is_control) {
            return Err(BadName("Use at most 60 characters."));
        }
        Ok(ProfileName(text.to_owned()))
    }
}

/// Any profile: the Desktop or a game.
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(try_from = "String", into = "String")]
pub enum ProfileId {
    #[default]
    Desktop,
    Game(ProfileName),
}

impl ProfileId {
    const DESKTOP: &str = "Desktop";

    pub fn as_str(&self) -> &str {
        match self {
            ProfileId::Desktop => Self::DESKTOP,
            ProfileId::Game(name) => name.as_str(),
        }
    }
}

impl TryFrom<String> for ProfileId {
    type Error = BadName;

    fn try_from(text: String) -> Result<ProfileId, BadName> {
        if text == Self::DESKTOP { Ok(ProfileId::Desktop) } else { ProfileName::new(&text).map(ProfileId::Game) }
    }
}

impl From<ProfileId> for String {
    fn from(id: ProfileId) -> String {
        id.as_str().to_owned()
    }
}

/// The short name of a monitor setting in description files and in the config, such as `shadow-boost`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize, Serialize)]
#[serde(try_from = "String", into = "String")]
pub struct SettingId(String);
text_type!(SettingId);

impl SettingId {
    pub fn new(text: &str) -> Result<SettingId, BadName> {
        let fits = !text.is_empty() && text.bytes().all(|b| b.is_ascii_lowercase() || b == b'-');
        if fits {
            Ok(SettingId(text.to_owned()))
        } else {
            Err(BadName("A setting's id has small letters and hyphens."))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_model_is_three_letters_and_four_hex_digits() {
        assert_eq!(ModelId::new("AUS1B5E").unwrap().as_str(), "AUS1B5E");
        for bad in ["", "AUS1B5", "aus1b5e", "AUS1B5G", "AUS1B5E0"] {
            assert!(ModelId::new(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn a_screen_knows_its_model() {
        let screen = ScreenId::new(r"\\?\DISPLAY#AUS1B5E#5&ecbb4c3&0&UID4355#{e6f07b5f-ee97-4a90-b076-33f57bf4eaa7}");
        assert_eq!(screen.model(), ModelId::new("AUS1B5E").ok());
        assert!(screen.as_str().starts_with(r"\\?\DISPLAY#"));
        assert_eq!(ScreenId::new("nothing").model(), None);
        assert_eq!(ScreenId::new("a#b").model(), None);
    }

    #[test]
    fn a_program_is_a_file_name_in_any_case() {
        assert_eq!(ProgramName::new("CS2.EXE"), ProgramName::new(" cs2.exe "));
        assert_eq!(ProgramName::new("eldenring").unwrap().as_str(), "eldenring.exe");
        assert_eq!(ProgramName::new("  ").unwrap_err().to_string(), "Enter the program's file name.");
        for bad in [r"C:\games\cs2.exe", "a/b.exe", "a\nb"] {
            assert_eq!(ProgramName::new(bad).unwrap_err().to_string(), "Enter only the file name, without a folder.");
        }
    }

    #[test]
    fn a_profile_name_is_short_and_not_desktop() {
        assert_eq!(ProfileName::new(" Elden Ring ").unwrap().as_str(), "Elden Ring");
        assert_eq!(ProfileName::new("").unwrap_err().to_string(), "Enter a name.");
        assert!(ProfileName::new("desktop").unwrap_err().to_string().starts_with("Desktop is the profile"));
        assert!(ProfileName::new(&"é".repeat(60)).is_ok());
        assert_eq!(ProfileName::new(&"é".repeat(61)).unwrap_err().to_string(), "Use at most 60 characters.");
    }

    #[test]
    fn a_profile_id_travels_as_its_name() {
        for id in [ProfileId::Desktop, ProfileId::Game(ProfileName::new("Hunt: Showdown").unwrap())] {
            assert_eq!(ProfileId::try_from(String::from(id.clone())), Ok(id));
        }
        assert!(ProfileId::try_from("DESKTOP".to_owned()).is_err());
    }

    #[test]
    fn a_setting_id_has_small_letters_and_hyphens() {
        let id = SettingId::try_from("shadow-boost".to_owned()).unwrap();
        assert_eq!(String::from(id), "shadow-boost");
        for bad in ["", "Shadow Boost", "boost1"] {
            assert!(SettingId::new(bad).is_err(), "{bad}");
        }
    }
}
