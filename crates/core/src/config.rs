//! Everything that Toneflip remembers: the profiles, the known monitors and the user's choices.

use crate::before::Before;
use crate::look::Look;
use crate::names::{ModelId, ProfileId, ProfileName, ProgramName};
use crate::ramp::Ramp;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct Config {
    /// The first-start screen has been seen.
    pub welcomed: bool,
    pub automatic: bool,
    /// Ask GitHub for new versions when the window opens.
    pub news: bool,
    pub theme: Theme,
    pub desktop: BTreeMap<ModelId, Look>,
    pub monitors: BTreeMap<ModelId, Known>,
    pub games: Vec<Game>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    #[default]
    System,
    Dark,
    Light,
}

/// When a game's profile is on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Trigger {
    /// While a monitor shows one of its programs.
    #[default]
    Visible,
    /// From the start of one of its programs to its end.
    Running,
}

impl Trigger {
    fn is_default(&self) -> bool {
        *self == Trigger::default()
    }
}

/// A game's profile.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct Game {
    pub name: ProfileName,
    pub programs: Vec<ProgramName>,
    #[serde(default, skip_serializing_if = "Trigger::is_default")]
    pub trigger: Trigger,
    #[serde(default)]
    pub monitors: BTreeMap<ModelId, Look>,
}

/// What Toneflip knows about a monitor model.
#[derive(Clone, Debug, Default, PartialEq, Deserialize, Serialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct Known {
    /// Profiles may change this monitor.
    pub allowed: bool,
    /// Toneflip has been allowed to change it at least once. Until then, its Desktop look is only a first guess,
    /// because the user may have turned the monitor's knobs since.
    pub used: bool,
    /// The graphics card's ramp from before Toneflip, if a calibration had bent it.
    // shortcut: two monitors of the same model share one, until someone has two that are calibrated differently.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub calibration: Option<Ramp>,
    #[serde(skip_serializing_if = "Before::is_empty")]
    pub before: Before,
}

impl Default for Config {
    fn default() -> Config {
        Config {
            welcomed: false,
            automatic: true,
            news: true,
            theme: Theme::System,
            desktop: BTreeMap::new(),
            monitors: BTreeMap::new(),
            games: Vec::new(),
        }
    }
}

impl Config {
    pub fn game(&self, name: &ProfileName) -> Option<&Game> {
        self.games.iter().find(|game| game.name == *name)
    }

    /// The game that a program belongs to.
    pub fn game_of(&self, program: &ProgramName) -> Option<&Game> {
        self.games.iter().find(|game| game.programs.contains(program))
    }

    /// The programs whose profile is on for as long as they run.
    pub fn kept_on(&self) -> Vec<&ProgramName> {
        self.games.iter().filter(|game| game.trigger == Trigger::Running).flat_map(|game| &game.programs).collect()
    }

    /// What a profile wants on a monitor. A game that says nothing about this monitor leaves the Desktop look on it.
    pub fn look(&self, profile: &ProfileId, model: &ModelId) -> Option<&Look> {
        let own = match profile {
            ProfileId::Desktop => None,
            ProfileId::Game(name) => self.game(name).and_then(|game| game.monitors.get(model)),
        };
        own.or_else(|| self.desktop.get(model))
    }

    /// The same, for changing it. A game's look on a new monitor starts in the Desktop's picture mode.
    pub fn look_mut(&mut self, profile: &ProfileId, model: &ModelId) -> Option<&mut Look> {
        let desktop = self.desktop.get_mut(model)?;
        match profile {
            ProfileId::Desktop => Some(desktop),
            ProfileId::Game(name) => {
                let start = Look { mode: desktop.mode, ..Look::default() };
                let game = self.games.iter_mut().find(|game| game.name == *name)?;
                Some(game.monitors.entry(model.clone()).or_insert(start))
            }
        }
    }

    /// Adds a game. A name that is already there gets the program added, so a game with two programs needs one profile.
    /// The error is a sentence for the user.
    pub fn add_game(&mut self, name: &str, program: &str, looks: BTreeMap<ModelId, Look>) -> Result<(), String> {
        let program = ProgramName::new(program).map_err(|bad| bad.to_string())?;
        let name = ProfileName::new(name).map_err(|bad| bad.to_string())?;
        self.check_free(&program)?;
        match self.games.iter_mut().find(|game| game.name == name) {
            Some(game) => game.programs.push(program),
            None => {
                let trigger = Trigger::default();
                self.games.push(Game { name, programs: vec![program], trigger, monitors: looks });
            }
        }
        Ok(())
    }

    fn check_free(&self, program: &ProgramName) -> Result<(), String> {
        let taken = |game: &Game| Err(format!("{} already belongs to {}.", program.as_str(), game.name.as_str()));
        self.game_of(program).map_or(Ok(()), taken)
    }

    /// Gives a program of a profile another file name. Without one, the program leaves its profile. The last one stays,
    /// because the profile would never be on again. The error is a sentence for the user.
    pub fn change_program(&mut self, program: &ProgramName, to: Option<&str>) -> Result<(), String> {
        let to = to.map(ProgramName::new).transpose().map_err(|bad| bad.to_string())?;
        // Its own name in other letters is no second program.
        if let Some(to) = to.as_ref().filter(|to| *to != program) {
            self.check_free(to)?;
        }
        for game in self.games.iter_mut().filter(|game| game.programs.contains(program)) {
            match &to {
                Some(to) => game.programs.iter_mut().filter(|one| *one == program).for_each(|one| *one = to.clone()),
                None if game.programs.len() > 1 => game.programs.retain(|one| one != program),
                None => return Err("A profile needs at least one program.".to_owned()),
            }
        }
        Ok(())
    }

    pub fn remove_game(&mut self, name: &ProfileName) {
        self.games.retain(|game| game.name != *name);
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::code::Level;
    use crate::names::SettingId;

    pub fn game(name: &str) -> ProfileId {
        ProfileId::Game(ProfileName::new(name).unwrap())
    }

    fn model(text: &str) -> ModelId {
        ModelId::new(text).unwrap()
    }

    fn program(text: &str) -> ProgramName {
        ProgramName::new(text).unwrap()
    }

    fn mode(level: u16) -> Look {
        Look { mode: Some(Level(level)), ..Look::default() }
    }

    #[test]
    fn a_program_finds_its_game_in_any_case() {
        let mut config = Config::default();
        config.add_game("Tarkov", "EscapeFromTarkov.exe", BTreeMap::new()).unwrap();
        config.add_game("Tarkov", "EscapeFromTarkovArena.exe", BTreeMap::new()).unwrap();
        assert_eq!(config.games.len(), 1);
        assert_eq!(config.game_of(&program("escapefromtarkovarena.EXE")).unwrap().name.as_str(), "Tarkov");
        assert_eq!(config.game_of(&program("chrome.exe")), None);
        let taken = config.add_game("Other", "escapefromtarkov", BTreeMap::new());
        assert_eq!(taken, Err("escapefromtarkov.exe already belongs to Tarkov.".to_owned()));
        assert_eq!(config.add_game("", "a.exe", BTreeMap::new()), Err("Enter a name.".to_owned()));
        assert_eq!(config.add_game("A", "", BTreeMap::new()), Err("Enter the program's file name.".to_owned()));
        config.remove_game(&ProfileName::new("Tarkov").unwrap());
        assert_eq!(config.games, []);
    }

    #[test]
    fn the_programs_of_a_game_can_be_changed_but_one_stays() {
        let mut config = Config::default();
        config.add_game("Tarkov", "Tarkov.exe", BTreeMap::new()).unwrap();
        config.add_game("Tarkov", "Arena.exe", BTreeMap::new()).unwrap();
        config.add_game("Hunt", "hunt.exe", BTreeMap::new()).unwrap();
        let mut change = |from: &str, to: Option<&str>| {
            let result = config.change_program(&program(from), to);
            let names = config.games[0].programs.iter().map(|program| program.as_str().to_owned());
            (result.map_err(|error| error.to_string()), names.collect::<Vec<_>>().join(" "))
        };
        let error = |text: &str| Err(text.to_owned());
        let both = "Tarkov.exe Arena.exe".to_owned();
        assert_eq!(change("tarkov.exe", Some("HUNT")), (error("HUNT.exe already belongs to Hunt."), both.clone()));
        assert_eq!(change("tarkov.exe", Some("arena")), (error("arena.exe already belongs to Tarkov."), both.clone()));
        assert_eq!(change("tarkov.exe", Some(" ")), (error("Enter the program's file name."), both.clone()));
        assert_eq!(change("gone.exe", None), (Ok(()), both));
        assert_eq!(change("tarkov.exe", Some("TARKOV")), (Ok(()), "TARKOV.exe Arena.exe".to_owned()));
        assert_eq!(change("arena.exe", Some("Arena2")), (Ok(()), "TARKOV.exe Arena2.exe".to_owned()));
        assert_eq!(change("tarkov.exe", None), (Ok(()), "Arena2.exe".to_owned()));
        assert_eq!(
            change("arena2.exe", None),
            (error("A profile needs at least one program."), "Arena2.exe".to_owned())
        );
    }

    #[test]
    fn a_game_without_a_look_for_a_monitor_keeps_the_desktop_look() {
        let (asus, lenovo) = (model("AUS1B5E"), model("LEN61F0"));
        let mut config =
            Config { desktop: [(asus.clone(), mode(10)), (lenovo.clone(), mode(1))].into(), ..Config::default() };
        config.add_game("Hunt", "hunt.exe", [(asus.clone(), mode(6))].into()).unwrap();
        assert_eq!(config.look(&game("Hunt"), &asus), Some(&mode(6)));
        assert_eq!(config.look(&game("Hunt"), &lenovo), Some(&mode(1)));
        assert_eq!(config.look(&game("Gone"), &asus), Some(&mode(10)));
        assert_eq!(config.look(&ProfileId::Desktop, &model("DEL0001")), None);

        let gamma = (SettingId::new("gamma").unwrap(), Level(80));
        config.look_mut(&game("Hunt"), &lenovo).unwrap().settings.extend([gamma.clone()]);
        assert_eq!(config.look(&game("Hunt"), &lenovo), Some(&Look { settings: [gamma].into(), ..mode(1) }));
        config.look_mut(&ProfileId::Desktop, &asus).unwrap().mode = Some(Level(4));
        assert_eq!(config.look(&ProfileId::Desktop, &asus), Some(&mode(4)));
        assert_eq!(config.look_mut(&game("Gone"), &asus), None);
        assert_eq!(config.look_mut(&game("Hunt"), &model("DEL0001")), None);
    }

    #[test]
    fn the_file_can_be_read_by_a_person_and_comes_back_the_same() {
        let asus = model("AUS1B5E");
        let mut config = Config { desktop: [(asus.clone(), mode(10))].into(), theme: Theme::Dark, ..Config::default() };
        let look = Look { settings: [(SettingId::new("shadow-boost").unwrap(), Level(3))].into(), ..mode(7) };
        config.add_game("Escape from Tarkov", "EscapeFromTarkov.exe", [(asus.clone(), look)].into()).unwrap();
        let mut known =
            Known { allowed: true, used: true, calibration: Some(Ramp::linear()), before: Before::default() };
        known.before.keep(Some(Level(7)), &SettingId::new("gamma").unwrap(), Level(120));
        config.monitors.insert(asus, known);
        assert!(!toml::to_string_pretty(&config).unwrap().contains("trigger"));
        config.games[0].trigger = Trigger::Running;

        let text = toml::to_string_pretty(&config).unwrap();
        for line in [
            "theme = \"dark\"",
            "[desktop.AUS1B5E]",
            "name = \"Escape from Tarkov\"",
            "shadow-boost = 3",
            "mode = 7",
            "trigger = \"running\"",
        ] {
            assert!(text.contains(line), "{line} is missing in:\n{text}");
        }
        assert_eq!(toml::from_str::<Config>(&text).unwrap(), config);
        assert_eq!(toml::from_str::<Config>("future-setting = 1").unwrap(), Config::default());
        assert!(toml::from_str::<Config>("[[games]]\nname = \"Desktop\"\nprograms = []").is_err());
    }
}
