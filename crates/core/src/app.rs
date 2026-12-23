//! The tray program's decisions. It makes no Windows calls: it is told what happened, and says what should happen.

use crate::apply::{Ended, Known};
use crate::before::Before;
use crate::code::Level;
use crate::config::Config;
use crate::description::Description;
use crate::front::{Front, Window, Windows};
use crate::inbox::Job;
use crate::look::{Levels, Look};
use crate::names::{ModelId, ProfileId, ProgramName, ScreenId};
use crate::protocol::{Command, Problem, Program};
use crate::running::{Place, Running};
use crate::screen::Screen;
use crate::switcher::{Games, Switcher};
use crate::trial::Trial;
use crate::worker::{Event, Target, Targets};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// What only the program around `App` can do.
#[derive(Clone, Debug, PartialEq)]
pub enum Ask {
    Hardware(Job),
    Autostart(bool),
    /// Save a monitor report and then call [`App::report_saved`].
    SaveReport(ScreenId, ModelId, String),
    /// Save a model that the user has tested and then call [`App::description_saved`].
    SaveDescription(Box<Description>),
    OpenWindow,
    Quit,
}

/// What a monitor shows, as far as Toneflip knows.
#[derive(Clone, Debug, Default)]
pub(crate) struct Shown {
    pub profile: ProfileId,
    pub silent: bool,
    pub refused: Vec<String>,
}

pub struct App {
    pub(crate) config: Config,
    unsaved: bool,
    front: Front,
    running: Running,
    pub(crate) switcher: Switcher,
    /// The profile that "Show it now" keeps on.
    pub(crate) showing: Option<ProfileId>,
    leaving: bool,
    pub(crate) screens: Vec<Screen>,
    pub(crate) shown: BTreeMap<ScreenId, Shown>,
    /// Levels that were read, by monitor and picture mode.
    pub(crate) seen: BTreeMap<(ScreenId, Option<Level>), Levels>,
    pub(crate) reports: BTreeMap<ScreenId, String>,
    pub(crate) trial: Option<Trial>,
    pub(crate) programs: Vec<Program>,
    pub(crate) error: Option<String>,
    pub(crate) autostart: bool,
    /// Problems that don't come from a monitor.
    pub(crate) broken_config: Option<Problem>,
    pub(crate) not_saved: Option<Problem>,
    pub(crate) nvidia: Vec<Problem>,
    pub(crate) asks: Vec<Ask>,
}

impl App {
    /// `broken` is where a config file that could not be read is kept.
    pub fn new(config: Config, broken: Option<&Path>) -> App {
        let mut app = App {
            switcher: Switcher::new(config.automatic),
            config,
            unsaved: false,
            front: Front::default(),
            running: Running::default(),
            showing: None,
            leaving: false,
            screens: Vec::new(),
            shown: BTreeMap::new(),
            seen: BTreeMap::new(),
            reports: BTreeMap::new(),
            trial: None,
            programs: Vec::new(),
            error: None,
            autostart: false,
            broken_config: broken.map(|path| Problem::BrokenConfig { kept: path.display().to_string() }),
            not_saved: None,
            nvidia: Vec::new(),
            asks: Vec::new(),
        };
        app.compare_monitors();
        app
    }

    /// What the program around this has to do now.
    pub fn take_asks(&mut self) -> Vec<Ask> {
        std::mem::take(&mut self.asks)
    }

    /// The levels to go back to, for the hardware thread's start.
    pub fn before(&self) -> BTreeMap<ModelId, Before> {
        self.config.monitors.iter().map(|(model, known)| (model.clone(), known.before.clone())).collect()
    }

    // What happens on the PC.

    /// Looks at the windows. Called twice a second.
    pub fn tick(&mut self, windows: &mut dyn Windows) {
        let mut front = self.front.look(windows);
        front.retain(|_, program| self.config.game_of(program).is_some());
        let running = self.running.look(&self.config.kept_on(), &front, windows);
        let game = |program: &ProgramName| Some(self.config.game_of(program)?.name.clone());
        let mut games: Games =
            front.into_iter().filter_map(|(screen, program)| Some((screen, game(&program)?))).collect();
        // What a monitor shows comes before what only runs.
        for (program, place) in running {
            let belongs =
                |screen: &&ScreenId| matches!(&place, Place::Everywhere) || place == Place::On((*screen).clone());
            for screen in self.screens.iter().map(|screen| &screen.connected.screen).filter(belongs) {
                games
                    .entry(screen.clone())
                    .or_insert_with(|| game(&program).expect("only programs of games are watched"));
            }
        }
        self.switcher.observe(games);
        self.stop_test_for_a_game();
    }

    /// After a start, after sleep, and when the user asks for it: every monitor may show something else.
    pub fn compare_monitors(&mut self) {
        self.detect(true);
    }

    pub fn displays_changed(&mut self) {
        self.detect(false);
    }

    fn detect(&mut self, check: bool) {
        let known: BTreeSet<ModelId> = self.config.desktop.keys().cloned().collect();
        self.asks.push(Ask::Hardware(Job::Detect { known, check }));
    }

    /// The window is closed, so nobody tunes a profile any more.
    pub fn window_closed(&mut self) {
        self.showing = None;
        self.leave_test();
        self.programs.clear();
        self.error = None;
    }

    /// From now on, every monitor should show the Desktop profile.
    pub fn leave(&mut self) {
        self.leaving = true;
        self.leave_test();
    }

    pub fn set_autostart(&mut self, on: bool) {
        self.autostart = on;
    }

    /// The levels of NVIDIA's own sliders that are not neutral.
    pub fn set_nvidia(&mut self, sliders: Vec<(String, u16)>) {
        self.nvidia = sliders.into_iter().map(|(setting, level)| Problem::Nvidia { setting, level }).collect();
    }

    pub fn report_saved(&mut self, screen: ScreenId, file: String) {
        self.reports.insert(screen, file);
    }

    /// The config, if it has to be saved. Call [`App::saved`] afterwards.
    pub fn unsaved(&self) -> Option<&Config> {
        self.unsaved.then_some(&self.config)
    }

    pub fn saved(&mut self, result: Result<(), String>) {
        self.unsaved = result.is_err();
        self.not_saved = result.err().map(|why| Problem::NotSaved { why });
    }

    // What the hardware thread says.

    pub fn event(&mut self, event: Event) {
        match event {
            Event::Screens(screens) => self.met(screens),
            Event::Sent(screen, profile, applied) => {
                let shown = self.shown.entry(screen.clone()).or_default();
                if applied.ended == Ended::Done || applied.wrote {
                    shown.profile = profile;
                }
                shown.silent = applied.ended == Ended::Silent;
                shown.refused = applied.refused;
                self.learn(&screen, applied.known);
            }
            Event::Before(model, before) => {
                self.config.monitors.entry(model).or_default().before = before;
                self.unsaved = true;
            }
            Event::Timed(screen, time) => {
                self.screens
                    .iter_mut()
                    .filter(|known| known.connected.screen == screen)
                    .for_each(|known| known.time = time);
            }
            Event::Report(screen, text) => {
                if let (Some(text), Some(model)) = (text, screen.model()) {
                    self.asks.push(Ask::SaveReport(screen, model, text));
                }
            }
            Event::Testing(progress) => self.test_goes_on(progress),
            Event::Tested(result) => self.tested(result),
        }
    }

    fn met(&mut self, mut screens: Vec<Screen>) {
        screens.sort_by_key(|screen| screen.connected.number);
        let is_there = |id: &ScreenId| screens.iter().any(|screen| screen.connected.screen == *id);
        self.shown.retain(|id, _| is_there(id));
        self.trial = self.trial.take().filter(|trial| is_there(&trial.screen));
        self.screens = screens;
        for screen in self.screens.clone() {
            let model = &screen.connected.model;
            // An update can bring a description for a model whose saved look has no picture mode yet.
            let has_modes = screen.description.as_ref().is_some_and(|description| description.picture_mode.is_some());
            if has_modes && self.config.desktop.get(model).is_some_and(|look| look.mode.is_none()) {
                self.config.desktop.remove(model);
                self.detect(false);
            } else if let Some(found) = screen.found.filter(|_| !self.config.desktop.contains_key(model)) {
                self.learn(
                    &screen.connected.screen,
                    Known { mode: found.look.mode, levels: found.look.settings.clone() },
                );
                self.config.desktop.insert(model.clone(), found.look);
                let known = self.config.monitors.entry(model.clone()).or_default();
                known.calibration = found.calibration;
                if !known.used {
                    let is_tested = screen.support.is_tested();
                    (known.allowed, known.used) = (is_tested, is_tested);
                }
                self.unsaved = true;
            }
        }
    }

    fn learn(&mut self, screen: &ScreenId, known: Known) {
        self.seen.entry((screen.clone(), known.mode)).or_default().extend(known.levels);
    }

    // What the user wants.

    pub fn command(&mut self, command: Command, windows: &mut dyn Windows) {
        match command {
            Command::Closed { .. } | Command::Ready => {}
            Command::Pick { profile } => {
                self.showing = None;
                self.switcher.pick(profile);
            }
            Command::Automatic { on } => {
                self.switcher.set_automatic(on);
                self.config.automatic = on;
                self.unsaved = true;
            }
            Command::Show { profile } => self.showing = profile,
            Command::Mode { profile, model, level } => {
                let known = self.description(&model).is_some_and(|description| description.mode(level).is_some());
                self.change(known, &profile, &model, |look| look.mode = Some(level));
            }
            Command::Set { profile, model, setting, level: None } => {
                self.change(true, &profile, &model, |look| look.settings.retain(|id, _| *id != setting));
            }
            Command::Set { profile, model, setting, level: Some(level) } => {
                let found = self.description(&model).and_then(|description| description.setting(&setting));
                let known = found.is_some_and(|setting| setting.accepts(level));
                self.change(known, &profile, &model, |look| look.settings.extend([(setting, level)]));
            }
            Command::Graphics { profile, model, graphics } => {
                self.change(true, &profile, &model, |look| look.graphics = graphics);
            }
            Command::Programs => self.programs = programs(windows.open()),
            Command::Add { name, program, look } => self.add(&name, &program, &look),
            Command::Remove { profile } => {
                self.config.remove_game(&profile);
                self.switcher.remove(&profile);
                self.showing = self.showing.take().filter(|shown| *shown != ProfileId::Game(profile));
                self.unsaved = true;
            }
            Command::ChangeProgram { program, to } => {
                self.error = self.config.change_program(&program, to.as_deref()).err();
                self.unsaved |= self.error.is_none();
            }
            Command::Trigger { profile, trigger } => {
                self.config
                    .games
                    .iter_mut()
                    .filter(|game| game.name == profile)
                    .for_each(|game| game.trigger = trigger);
                self.unsaved = true;
            }
            Command::Allow { model, on } => self.allow(model, on),
            Command::LookAgain => self.compare_monitors(),
            Command::Time { screen } => self.asks.push(Ask::Hardware(Job::Time(screen))),
            Command::Report { screen } => {
                self.reports.remove(&screen);
                self.asks.push(Ask::Hardware(Job::Report(screen)));
            }
            Command::Test { screen } => self.start_test(screen),
            Command::StopTest => self.stop_test(),
            Command::ShowMode { level } => self.show_mode(level),
            Command::NameModes { names } => self.name_modes(names),
            Command::Autostart { on } => self.asks.push(Ask::Autostart(on)),
            Command::News { on } => {
                self.config.news = on;
                self.unsaved = true;
            }
            Command::Theme { theme } => {
                self.config.theme = theme;
                self.unsaved = true;
            }
            Command::Welcomed => {
                self.config.welcomed = true;
                self.unsaved = true;
            }
            Command::OpenWindow => self.asks.push(Ask::OpenWindow),
            Command::Quit => self.asks.push(Ask::Quit),
        }
    }

    fn description(&self, model: &ModelId) -> Option<&Description> {
        self.screens.iter().find(|screen| screen.connected.model == *model)?.description.as_deref()
    }

    fn change(&mut self, valid: bool, profile: &ProfileId, model: &ModelId, change: impl FnOnce(&mut Look)) {
        if let Some(look) = self.config.look_mut(profile, model).filter(|_| valid) {
            change(look);
            self.unsaved = true;
        }
    }

    fn add(&mut self, name: &str, program: &str, look: &str) {
        let start = |screen: &Screen| {
            let start = screen.description.as_ref()?.looks.iter().find(|start| start.name == look)?;
            Some((screen.connected.model.clone(), start.look.clone()))
        };
        let looks = self.screens.iter().filter_map(start).collect();
        self.error = self.config.add_game(name, program, looks).err();
        self.unsaved |= self.error.is_none();
    }

    fn allow(&mut self, model: ModelId, on: bool) {
        let known = self.config.monitors.entry(model.clone()).or_default();
        known.allowed = on;
        self.unsaved = true;
        if on && !known.used {
            // The user may have turned the monitor's own knobs since the first start, so its Desktop look is read again.
            known.used = true;
            self.config.desktop.remove(&model);
            self.detect(false);
        }
    }

    // What should happen.

    /// The profile that a monitor should show.
    pub(crate) fn wanted(&self, screen: &ScreenId) -> ProfileId {
        match &self.showing {
            _ if self.leaving => ProfileId::Desktop,
            Some(showing) => showing.clone(),
            None => self.switcher.wanted(screen),
        }
    }

    /// What every monitor should show. A monitor that is not in here must not be touched.
    pub fn targets(&self) -> Targets {
        let target = |screen: &Screen| {
            let (id, model) = (&screen.connected.screen, &screen.connected.model);
            let known = self.config.monitors.get(model)?;
            let desktop = self.config.desktop.get(model)?;
            let changed = || self.shown.get(id).is_some_and(|shown| shown.profile != ProfileId::Desktop);
            let profile = match known.allowed {
                true => self.wanted(id),
                false if changed() => ProfileId::Desktop,
                false => return None,
            };
            let look = self.config.look(&profile, model)?;
            let look = Look { mode: look.mode.or(desktop.mode), ..look.clone() };
            let calibration = known.calibration.clone();
            Some((id.clone(), Target { profile, look, calibration, read_all: self.showing.is_some() }))
        };
        self.screens.iter().filter_map(target).collect()
    }
}

/// The programs that a user can choose from: one line for each, the one in front first.
fn programs(windows: Vec<Window>) -> Vec<Program> {
    let mut list: Vec<Program> = Vec::new();
    for window in windows.into_iter().filter(|window| window.counts() && !window.title.trim().is_empty()) {
        if !list.iter().any(|known| known.program == window.program) {
            list.push(Program { title: window.title, program: window.program });
        }
    }
    list
}

#[cfg(test)]
mod tests;
