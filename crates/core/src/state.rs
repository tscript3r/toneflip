//! What the window and the tray icon show.

use crate::app::App;
use crate::code::Level;
use crate::config::Trigger;
use crate::hardware::Connected;
use crate::look::{Levels, Look};
use crate::names::{ModelId, ProfileId};
use crate::protocol::{Monitor, Problem, Profile, Reason, State};
use crate::screen::Screen;
use crate::trial::Trial;
use crate::vendors;

/// The four tray icons.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Desktop,
    Game,
    Paused,
    Attention,
}

impl App {
    pub fn state(&self) -> State {
        let (active, reason) = self.active();
        State {
            version: env!("CARGO_PKG_VERSION"),
            welcomed: self.config.welcomed,
            automatic: self.switcher.is_automatic(),
            autostart: self.autostart,
            news: self.config.news,
            theme: self.config.theme,
            active,
            reason,
            profiles: self.profiles(),
            monitors: self.screens.iter().map(|screen| self.monitor(screen)).collect(),
            programs: self.programs.clone(),
            problems: self.problems(),
            error: self.error.clone(),
        }
    }

    /// The tray icon and the text that appears when the mouse rests on it.
    pub fn icon(&self) -> (Icon, String) {
        let (active, reason) = self.active();
        if self.problems().iter().any(Problem::needs_attention) {
            (Icon::Attention, "Toneflip needs your attention".to_owned())
        } else if reason == Reason::Paused {
            (Icon::Paused, "Toneflip: paused".to_owned())
        } else {
            let icon = if active == ProfileId::Desktop { Icon::Desktop } else { Icon::Game };
            (icon, format!("Toneflip: {}", active.as_str()))
        }
    }

    fn is_allowed(&self, screen: &Screen) -> bool {
        self.config.monitors.get(&screen.connected.model).is_some_and(|known| known.allowed)
    }

    /// The profile that is on: a game's, if any monitor shows one.
    fn active(&self) -> (ProfileId, Reason) {
        let wanted = self.screens.iter().filter(|screen| self.is_allowed(screen));
        let mut wanted = wanted.map(|screen| self.wanted(&screen.connected.screen));
        let active = wanted.find(|profile| *profile != ProfileId::Desktop).unwrap_or_default();
        let reason = match () {
            _ if self.showing.is_some() => Reason::Showing,
            _ if !self.switcher.is_automatic() => Reason::Paused,
            _ if self.switcher.is_picked() => Reason::Picked,
            _ => match &active {
                ProfileId::Desktop => Reason::NoGame,
                ProfileId::Game(name) => match self.config.game(name).map(|game| game.trigger) {
                    Some(Trigger::Running) => Reason::Running,
                    _ => Reason::Game,
                },
            },
        };
        (self.showing.clone().unwrap_or(active), reason)
    }

    fn profiles(&self) -> Vec<Profile> {
        let desktop = |model: &ModelId| self.config.desktop.get(model);
        let connected = || self.screens.iter().map(|screen| &screen.connected.model);
        let first = Profile {
            name: ProfileId::Desktop,
            programs: Vec::new(),
            trigger: None,
            looks: connected().filter_map(|model| Some((model.clone(), desktop(model)?.clone()))).collect(),
        };
        let games = self.config.games.iter().map(|game| {
            // A game that says nothing about a monitor starts there like the Desktop.
            let look = |model: &ModelId| {
                let start = || Some(Look { mode: desktop(model)?.mode, ..Look::default() });
                Some((model.clone(), game.monitors.get(model).cloned().or_else(start)?))
            };
            Profile {
                name: ProfileId::Game(game.name.clone()),
                programs: game.programs.clone(),
                trigger: Some(game.trigger),
                looks: connected().filter_map(look).collect(),
            }
        });
        std::iter::once(first).chain(games).collect()
    }

    fn monitor(&self, screen: &Screen) -> Monitor {
        let (connected, description) = (&screen.connected, screen.description.as_deref());
        let model = &connected.model;
        let silent = self.shown.get(&connected.screen).is_some_and(|shown| shown.silent);
        let allowed = self.is_allowed(screen);
        let (name, short_name) = match description {
            Some(description) => (description.name.clone(), description.short_name.clone()),
            None => vendors::names(model, &connected.name, None),
        };
        let mut modes =
            description.and_then(|d| d.picture_mode.as_ref()).map_or(Vec::new(), |picture| picture.modes.clone());
        for mode in &mut modes {
            mode.levels = self.levels(connected, Some(mode.level), &mode.levels);
        }
        let desktop = self.config.desktop.get(model).map(|look| look.settings.clone()).unwrap_or_default();
        Monitor {
            screen: connected.screen.clone(),
            model: model.clone(),
            number: connected.number,
            name,
            short_name,
            note: description.map_or(String::new(), |description| description.note.clone()),
            support: screen.support,
            answers: screen.time.is_some() && !silent,
            time: screen.time.map(|time| time.as_millis()),
            allowed,
            profile: if allowed { self.wanted(&connected.screen) } else { ProfileId::Desktop },
            levels: if modes.is_empty() { self.levels(connected, None, &desktop) } else { Levels::new() },
            modes,
            settings: description.map_or(Vec::new(), |description| description.settings.clone()),
            looks: description.map_or(Vec::new(), |description| description.looks.clone()),
            vibrance: screen.vibrance,
            hue: screen.hue,
            report: self.reports.get(&connected.screen).cloned(),
            test: self.trial.as_ref().filter(|trial| trial.screen == connected.screen).map(Trial::shown),
        }
    }

    /// The levels that a picture mode has when a profile leaves them alone: as described, as last read, or as they will
    /// be once Toneflip has put them back.
    fn levels(&self, connected: &Connected, mode: Option<Level>, described: &Levels) -> Levels {
        let mut levels = described.clone();
        levels.extend(self.seen.get(&(connected.screen.clone(), mode)).cloned().unwrap_or_default());
        let before = self.config.monitors.get(&connected.model).into_iter().flat_map(|known| known.before.entries());
        levels.extend(before.filter(|(at, _)| *at == mode).flat_map(|(_, before)| before.clone()));
        levels
    }

    fn problems(&self) -> Vec<Problem> {
        let mut problems: Vec<Problem> =
            [&self.broken_config, &self.not_saved].into_iter().flatten().cloned().collect();
        let targets = self.targets();
        for screen in &self.screens {
            let id = &screen.connected.screen;
            let known = self.config.monitors.get(&screen.connected.model);
            let monitor = self.monitor(screen).short_name;
            let shown = self.shown.get(id).filter(|_| targets.contains_key(id)).cloned().unwrap_or_default();
            // A tested model can take commands, so it is worth saying when it doesn't. Others may not be able to.
            let never_answered =
                screen.support.is_tested() && screen.time.is_none() && known.is_none_or(|known| known.allowed);
            if shown.silent && shown.profile != ProfileId::Desktop && self.wanted(id) == ProfileId::Desktop {
                problems.push(Problem::NotBack { monitor: monitor.clone(), profile: shown.profile });
            } else if shown.silent || never_answered {
                problems.push(Problem::Silent { monitor: monitor.clone() });
            } else if !shown.refused.is_empty() {
                problems.push(Problem::Refused { monitor: monitor.clone(), settings: shown.refused });
            }
            if screen.connected.hdr && known.is_some_and(|known| known.allowed) {
                problems.push(Problem::Hdr { monitor });
            }
        }
        problems.extend(self.nvidia.iter().cloned());
        problems
    }
}
