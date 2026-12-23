//! What a monitor model can do: its picture modes, its settings and which of them each mode locks.

use crate::capabilities::Capabilities;
use crate::code::{Code, Level};
use crate::graphics::{Gamma, Graphics};
use crate::look::{Levels, Look};
use crate::names::{ModelId, SettingId};
use serde::{Deserialize, Serialize};
use std::num::NonZeroU16;

/// Read from a file in `monitors/`, or put together from the monitor's own answer by [`Description::standard`].
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(rename_all(deserialize = "kebab-case", serialize = "camelCase"))]
pub struct Description {
    pub model: ModelId,
    pub name: String,
    pub short_name: String,
    /// Said about the monitor on the Monitors screen.
    pub note: String,
    pub picture_mode: Option<PictureMode>,
    /// In the order in which they are shown and sent.
    pub settings: Vec<Setting>,
    pub looks: Vec<StartingLook>,
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct PictureMode {
    #[serde(skip_serializing)]
    pub code: Code,
    pub modes: Vec<Mode>,
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct Mode {
    pub level: Level,
    pub name: String,
    /// Settings that can't be changed in this mode.
    pub locks: Vec<SettingId>,
    /// The levels that the mode has when nobody has changed them.
    pub levels: Levels,
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct Setting {
    pub id: SettingId,
    pub name: String,
    #[serde(skip_serializing)]
    pub code: Code,
    #[serde(flatten)]
    pub scale: Scale,
    /// Another setting that must have a certain level first, such as the custom temperature for red, green and blue.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub needs: Option<Need>,
    /// Other settings that the monitor changes by itself when this one changes.
    #[serde(default, skip_serializing)]
    pub disturbs: Vec<SettingId>,
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Scale {
    Choices(Vec<Choice>),
    Slider {
        highest: Level,
        /// Where the tone curve is straight. Only contrast has this.
        #[serde(skip_serializing_if = "Option::is_none")]
        neutral: Option<Level>,
        /// The monitor has only every so many levels. None: it has all of them.
        #[serde(skip_serializing_if = "Option::is_none")]
        step: Option<NonZeroU16>,
    },
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct Choice {
    pub level: Level,
    pub name: String,
    /// For the tone curve: the gamma that this choice gives.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gamma: Option<f64>,
    /// For the tone curve: how far this choice lifts the shadows, 0 to 3.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lift: Option<u8>,
    /// Other settings that can't be changed while this choice is on, with the level that they then have.
    #[serde(default, skip_serializing_if = "Levels::is_empty")]
    pub holds: Levels,
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct Need {
    pub setting: SettingId,
    pub level: Level,
}

/// A look to start from when a game is added.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct StartingLook {
    pub name: String,
    /// What it sets, in words.
    pub note: String,
    #[serde(flatten)]
    pub look: Look,
}

impl Setting {
    pub fn accepts(&self, level: Level) -> bool {
        match &self.scale {
            Scale::Choices(choices) => choices.iter().any(|choice| choice.level == level),
            Scale::Slider { highest, step, .. } => level <= *highest && step.is_none_or(|step| level.0 % step == 0),
        }
    }

    /// Whether the monitor says with this answer that the setting can't be changed right now.
    pub fn is_off(&self, now: Level) -> bool {
        now.means_off() && !self.accepts(now)
    }

    pub(crate) fn choices(&self) -> &[Choice] {
        match &self.scale {
            Scale::Choices(choices) => choices,
            Scale::Slider { .. } => &[],
        }
    }

    /// The settings that may have another level after this one was written.
    pub fn affects(&self) -> impl Iterator<Item = &SettingId> {
        self.disturbs.iter().chain(self.choices().iter().flat_map(|choice| choice.holds.keys()))
    }
}

impl Description {
    /// Reads a description file. The error says what is wrong with it.
    pub fn parse(text: &str) -> Result<Description, String> {
        let description: Description = toml::from_str(text).map_err(|error| error.to_string())?;
        description.check().map_err(|problem| format!("{}: {problem}", description.model.as_str()))?;
        Ok(description)
    }

    pub(crate) fn check(&self) -> Result<(), String> {
        for (at, setting) in self.settings.iter().enumerate() {
            if self.settings[..at].iter().any(|other| other.id == setting.id || other.code == setting.code) {
                return Err(format!("{} is there twice", setting.id.as_str()));
            }
            let is_earlier = |id: &SettingId| self.settings[..at].iter().any(|other| other.id == *id);
            let order = |later: &SettingId, first: &SettingId| {
                Err(format!("{} must come after {}", later.as_str(), first.as_str()))
            };
            if let Some(need) = &setting.needs {
                self.check_level(&need.setting, need.level)?;
                if !is_earlier(&need.setting) {
                    return order(&setting.id, &need.setting);
                }
            }
            setting.disturbs.iter().try_for_each(|id| self.check_setting(id))?;
            for (held, &level) in setting.choices().iter().flat_map(|choice| &choice.holds) {
                self.check_level(held, level)?;
                if is_earlier(held) {
                    return order(held, &setting.id);
                }
            }
        }
        let modes = self.picture_mode.iter().flat_map(|picture| &picture.modes);
        for mode in modes {
            mode.locks.iter().try_for_each(|id| self.check_setting(id))?;
            mode.levels.iter().try_for_each(|(id, &level)| self.check_level(id, level))?;
        }
        self.looks.iter().try_for_each(|look| self.check_look(look))
    }

    fn check_look(&self, StartingLook { name, look, .. }: &StartingLook) -> Result<(), String> {
        let mode = look.mode.and_then(|mode| self.mode(mode));
        if look.mode.is_some() && mode.is_none() {
            return Err(format!("the look {name} has no picture mode of this monitor"));
        }
        let mut levels = mode.map(|mode| mode.levels.clone()).unwrap_or_default();
        levels.extend(look.settings.clone());
        for (id, &level) in &look.settings {
            self.check_level(id, level)?;
            if !self.usable(id, look.mode, &levels) {
                return Err(format!("the look {name} can't change {} in its picture mode", id.as_str()));
            }
        }
        Ok(())
    }

    /// Takes the first of the own looks with each name that this monitor can show, or else the graphics card's look.
    pub(crate) fn with_usable_looks(mut self) -> Description {
        let own = std::mem::take(&mut self.looks);
        let usable = |name: &str| own.iter().find(|look| look.name == name && self.check_look(look).is_ok()).cloned();
        let looks = standard_looks().into_iter().map(|standard| usable(&standard.name).unwrap_or(standard)).collect();
        Description { looks, ..self }
    }

    fn check_setting(&self, id: &SettingId) -> Result<(), String> {
        self.setting(id).map(drop).ok_or_else(|| format!("no setting {}", id.as_str()))
    }

    fn check_level(&self, id: &SettingId, level: Level) -> Result<(), String> {
        self.check_setting(id)?;
        let accepts = self.setting(id).is_some_and(|setting| setting.accepts(level));
        if accepts { Ok(()) } else { Err(format!("{} has no level {}", id.as_str(), level.0)) }
    }

    pub fn setting(&self, id: &SettingId) -> Option<&Setting> {
        self.settings.iter().find(|setting| setting.id == *id)
    }

    pub fn mode(&self, level: Level) -> Option<&Mode> {
        self.picture_mode.as_ref()?.modes.iter().find(|mode| mode.level == level)
    }

    /// Whether a setting can be changed while a monitor is in `mode` and has these levels: neither the mode nor another
    /// setting may fix it, and what it needs must be on.
    pub fn usable(&self, id: &SettingId, mode: Option<Level>, levels: &Levels) -> bool {
        let locked = mode.and_then(|mode| self.mode(mode)).is_some_and(|mode| mode.locks.contains(id));
        let on = |setting: &SettingId, level| levels.get(setting) == Some(&level);
        let holds = |setting: &Setting| {
            setting.choices().iter().any(|choice| choice.holds.contains_key(id) && on(&setting.id, choice.level))
        };
        let ready = |need: &Need| on(&need.setting, need.level);
        !locked
            && !self.settings.iter().any(holds)
            && self.setting(id).is_some_and(|setting| setting.needs.as_ref().is_none_or(ready))
    }

    /// The settings that most monitors share, as far as this one says it supports them. `highest` asks the monitor for
    /// the top end of a slider.
    pub fn standard(
        model: ModelId,
        name: String,
        short_name: String,
        capabilities: &Capabilities,
        mut highest: impl FnMut(Code) -> Option<Level>,
    ) -> Description {
        let mut settings = Vec::new();
        let supports = |code: Code| capabilities.supports(code.get());
        let id = |text| SettingId::new(text).expect("a valid id");
        let temperature = supports(Code::TEMPERATURE).map(|supported| {
            let known = |level: &u16| TEMPERATURES.iter().find(|(known, _)| known == level);
            let choice = |&(level, name): &(u16, &str)| Choice {
                level: Level(level),
                name: name.to_owned(),
                gamma: None,
                lift: None,
                holds: Levels::new(),
            };
            supported.values.iter().filter_map(known).map(choice).collect::<Vec<_>>()
        });
        let custom = Need { setting: id("temperature"), level: CUSTOM };
        let has_custom = temperature.iter().flatten().any(|choice| choice.level == CUSTOM);
        if let Some(choices) = temperature.filter(|choices| choices.len() > 1) {
            let scale = Scale::Choices(choices);
            settings.push(Setting {
                id: id("temperature"),
                name: "Temperature".into(),
                code: Code::TEMPERATURE,
                scale,
                needs: None,
                disturbs: Vec::new(),
            });
        }
        for (key, name, code, coloured) in [
            ("red", "Red", Code::RED, true),
            ("green", "Green", Code::GREEN, true),
            ("blue", "Blue", Code::BLUE, true),
            ("brightness", "Brightness", Code::BRIGHTNESS, false),
            ("contrast", "Contrast", Code::CONTRAST, false),
        ] {
            let Some(highest) = supports(code).and_then(|_| highest(code)) else { continue };
            let needs = (coloured && has_custom).then(|| custom.clone());
            settings.push(Setting {
                id: id(key),
                name: name.into(),
                code,
                scale: Scale::Slider { highest, neutral: None, step: None },
                needs,
                disturbs: Vec::new(),
            });
        }
        Description {
            model,
            name,
            short_name,
            note: "Toneflip has no description of this model yet, so it offers only the settings that most monitors share."
                .into(),
            picture_mode: None,
            settings,
            looks: standard_looks(),
        }
    }
}

/// The colour temperatures of the MCCS standard. A monitor's own extra numbers have no known meaning, so they are left out.
const TEMPERATURES: [(u16, &str); 11] = [
    (1, "sRGB"),
    (2, "Native"),
    (3, "4000K"),
    (4, "5000K"),
    (5, "6500K"),
    (6, "7500K"),
    (7, "8200K"),
    (8, "9300K"),
    (9, "10000K"),
    (10, "11500K"),
    (11, "Custom"),
];
const CUSTOM: Level = Level(11);

/// A monitor without a gamma setting gets its starting looks from the graphics card.
fn standard_looks() -> Vec<StartingLook> {
    let gamma = |hundredths| Graphics {
        on: true,
        gamma: Gamma::from_hundredths(hundredths).expect("in range"),
        ..Graphics::default()
    };
    let look = |name: &str, note: &str, graphics| StartingLook {
        name: name.into(),
        note: note.into(),
        look: Look { graphics, ..Look::default() },
    };
    let contrast = Graphics { on: true, contrast: 75.try_into().expect("in range"), ..Graphics::default() };
    vec![
        look("Neutral", "Same as Desktop", Graphics::default()),
        look("Brighter shadows", "Graphics card gamma 1.20", gamma(120)),
        look("Deeper blacks", "Graphics card gamma 0.85", gamma(85)),
        look("More contrast", "Graphics card contrast 75%", contrast),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = r#"
        model = "AUS0001"
        name = "Example"
        short-name = "EX"
        note = "Two picture modes."

        [picture-mode]
        code = 0xDC
        modes = [
            { level = 1, name = "Free", locks = [], levels = { gamma = 120, brightness = 80 } },
            { level = 2, name = "Fixed", locks = ["gamma", "temperature"], levels = {} },
        ]

        [[settings]]
        id = "gamma"
        name = "Gamma"
        code = 0x72
        choices = [{ level = 80, name = "1.8", gamma = 1.8 }, { level = 120, name = "2.2", gamma = 2.2 }]

        [[settings]]
        id = "temperature"
        name = "Temperature"
        code = 0x14
        choices = [{ level = 5, name = "6500K" }, { level = 11, name = "Custom" }]

        [[settings]]
        id = "red"
        name = "Red"
        code = 0x16
        slider = { highest = 100 }
        needs = { setting = "temperature", level = 11 }

        [[settings]]
        id = "filter"
        name = "Filter"
        code = 0xE6
        disturbs = ["temperature"]
        choices = [{ level = 0, name = "Off" }, { level = 4, name = "4", holds = { brightness = 20 } }]

        [[settings]]
        id = "brightness"
        name = "Brightness"
        code = 0x10
        slider = { highest = 100 }

        [[looks]]
        name = "Bright"
        note = "Gamma 1.8"
        mode = 1
        settings = { gamma = 80 }
    "#;

    fn id(text: &str) -> SettingId {
        SettingId::new(text).unwrap()
    }

    fn problem(from: &str, to: &str) -> String {
        assert!(EXAMPLE.contains(from), "{from}");
        Description::parse(&EXAMPLE.replace(from, to)).unwrap_err()
    }

    #[test]
    fn a_blocked_code_fails_the_file() {
        for blocked in crate::code::BLOCKED {
            assert!(problem("code = 0x10", &format!("code = {blocked}")).contains("is blocked for every monitor"));
            assert!(problem("code = 0xDC", &format!("code = {blocked}")).contains("is blocked for every monitor"));
        }
    }

    #[test]
    fn mistakes_in_a_file_are_named() {
        assert!(Description::parse(EXAMPLE).is_ok());
        assert_eq!(problem(r#"id = "red""#, r#"id = "gamma""#), "AUS0001: gamma is there twice");
        assert_eq!(problem("code = 0x10", "code = 0x16"), "AUS0001: brightness is there twice");
        assert_eq!(problem(r#"locks = ["gamma","#, r#"locks = ["sharpness","#), "AUS0001: no setting sharpness");
        assert_eq!(problem("levels = {}", "levels = { tint = 1 }"), "AUS0001: no setting tint");
        assert_eq!(problem("brightness = 80", "brightness = 101"), "AUS0001: brightness has no level 101");
        assert_eq!(problem("level = 11 }\n", "level = 12 }\n"), "AUS0001: temperature has no level 12");
        let first = problem(
            r#"needs = { setting = "temperature", level = 11 }"#,
            r#"needs = { setting = "brightness", level = 1 }"#,
        );
        assert_eq!(first, "AUS0001: red must come after brightness");
        assert_eq!(problem(r#"disturbs = ["temperature"]"#, r#"disturbs = ["tint"]"#), "AUS0001: no setting tint");
        assert_eq!(problem("brightness = 20", "brightness = 101"), "AUS0001: brightness has no level 101");
        assert_eq!(
            problem("holds = { brightness = 20", "holds = { gamma = 80"),
            "AUS0001: gamma must come after filter"
        );
        assert_eq!(problem("{ gamma = 80 }", "{ gamma = 90 }"), "AUS0001: gamma has no level 90");
        let locked = problem("mode = 1\n", "mode = 2\n");
        assert_eq!(locked, "AUS0001: the look Bright can't change gamma in its picture mode");
        assert_eq!(problem("mode = 1\n", "mode = 3\n"), "AUS0001: the look Bright has no picture mode of this monitor");
    }

    #[test]
    fn a_setting_is_usable_unless_the_mode_locks_it_or_it_waits_for_another() {
        let description = Description::parse(EXAMPLE).unwrap();
        let usable = |id: &str, mode, temperature| {
            let levels = [(self::id("temperature"), Level(temperature))].into();
            description.usable(&self::id(id), Some(Level(mode)), &levels)
        };
        assert!(usable("gamma", 1, 5));
        assert!(!usable("gamma", 2, 5));
        assert!(!usable("red", 1, 5));
        assert!(usable("red", 1, 11));
        assert!(!usable("tint", 1, 5));
        assert!(description.usable(&id("gamma"), None, &Levels::new()));
        assert_eq!(description.mode(Level(2)).unwrap().name, "Fixed");
    }

    #[test]
    fn a_choice_can_hold_another_setting() {
        let description = Description::parse(EXAMPLE).unwrap();
        let affected: Vec<&str> = description.settings[3].affects().map(SettingId::as_str).collect();
        assert_eq!(affected, ["temperature", "brightness"]);
        let usable = |filter| description.usable(&id("brightness"), Some(Level(1)), &[(id("filter"), filter)].into());
        assert!(usable(Level(0)));
        assert!(!usable(Level(4)));
    }

    #[test]
    fn an_unknown_model_gets_what_it_says_it_supports() {
        let captured = Capabilities::parse(include_str!("../../../monitors/captured/lenovo-t24h-20.txt"));
        let model = ModelId::new("LEN61F0").unwrap();
        let highest = |code: Code| Some(Level(if code == Code::RED { 255 } else { 100 }));
        let lenovo = Description::standard(model.clone(), "Lenovo".into(), "T24h-20".into(), &captured, highest);
        let names: Vec<&str> = lenovo.settings.iter().map(|setting| setting.name.as_str()).collect();
        assert_eq!(names, ["Temperature", "Red", "Green", "Blue", "Brightness", "Contrast"]);
        assert!(lenovo.settings[1].accepts(Level(255)) && !lenovo.settings[2].accepts(Level(101)));
        assert_eq!(lenovo.settings[1].needs, Some(Need { setting: id("temperature"), level: Level(11) }));
        assert!(lenovo.settings[0].accepts(Level(8)));
        assert!(!lenovo.settings[0].accepts(Level(18)), "18 is the monitor's own number");
        assert_eq!(lenovo.check(), Ok(()));
        assert_eq!(lenovo.looks.len(), 4);

        let little = Capabilities::parse("(vcp(10 12 14(05) 16))");
        let little = Description::standard(model, "X".into(), "X".into(), &little, |code| {
            (code != Code::CONTRAST).then_some(Level(100))
        });
        let names: Vec<&str> = little.settings.iter().map(|setting| setting.name.as_str()).collect();
        assert_eq!(names, ["Red", "Brightness"], "one temperature is no choice, and contrast does not answer");
        assert_eq!(little.settings[0].needs, None);
    }

    #[test]
    fn the_window_gets_names_but_no_codes() {
        let json = serde_json::to_value(Description::parse(EXAMPLE).unwrap()).unwrap();
        assert_eq!(json["shortName"], "EX");
        assert_eq!(json["pictureMode"]["modes"][1]["locks"][0], "gamma");
        assert_eq!(json["settings"][0]["choices"][0], serde_json::json!({ "level": 80, "name": "1.8", "gamma": 1.8 }));
        assert_eq!(json["settings"][2]["slider"]["highest"], 100);
        assert_eq!((json["settings"][0].get("code"), json["settings"][3].get("disturbs")), (None, None));
        assert_eq!(json["settings"][3]["choices"][1]["holds"]["brightness"], 20);
        assert_eq!(json["looks"][0]["settings"]["gamma"], 80);
    }
}
