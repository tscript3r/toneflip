//! The test of a monitor model, as the user goes through it: it runs, then the user checks the names of the picture
//! modes, and then the model is saved. Only one runs at a time.

use crate::app::{App, Ask};
use crate::code::Level;
use crate::inbox::Job;
use crate::names::{ProfileId, ScreenId};
use crate::protocol::{ModeName, Test, Why};
use crate::selftest::{Measured, Progress, Stopped};
use crate::support::Support;

#[derive(Clone, Debug)]
pub(crate) struct Trial {
    pub screen: ScreenId,
    step: Step,
}

#[derive(Clone, Debug)]
enum Step {
    Running(Progress),
    /// The monitor gets its own levels back.
    Stopping {
        by_user: bool,
    },
    Naming(Box<Measured>),
    Failed(Why),
}

impl Trial {
    pub fn shown(&self) -> Test {
        match &self.step {
            Step::Running(Progress { done, total }) => Test::Running { done: *done, total: *total },
            Step::Stopping { .. } => Test::Stopping,
            Step::Naming(measured) => {
                let modes = measured.description.picture_mode.iter().flat_map(|picture| &picture.modes);
                Test::Naming {
                    modes: modes.map(|mode| ModeName { level: mode.level, name: mode.name.clone() }).collect(),
                }
            }
            Step::Failed(why) => Test::Failed { why: *why },
        }
    }
}

impl App {
    /// Whether any monitor should show a game's profile.
    fn is_playing(&self) -> bool {
        self.screens.iter().any(|screen| self.wanted(&screen.connected.screen) != ProfileId::Desktop)
    }

    pub(crate) fn start_test(&mut self, id: ScreenId) {
        let is_free = self.trial.as_ref().is_none_or(|trial| matches!(trial.step, Step::Failed(_)));
        let Some(screen) = self.screens.iter().find(|screen| screen.connected.screen == id).filter(|_| is_free) else {
            return;
        };
        if screen.support != Support::Untested {
            return;
        }
        let step = if screen.connected.hdr || self.is_playing() {
            Step::Failed(Why::Busy)
        } else {
            self.asks.push(Ask::Hardware(Job::Test(id.clone())));
            Step::Running(Progress { done: 0, total: 1 })
        };
        self.trial = Some(Trial { screen: id, step });
    }

    /// The user does not want the test or its result.
    pub(crate) fn stop_test(&mut self) {
        match self.trial.as_ref().map(|trial| &trial.step) {
            Some(Step::Running(_)) => self.interrupt_test(true),
            Some(Step::Stopping { .. }) | None => {}
            Some(Step::Naming(_) | Step::Failed(_)) => {
                self.leave_shown_mode();
                self.trial = None;
            }
        }
    }

    /// Nothing is sent to a monitor while a game is visible.
    pub(crate) fn stop_test_for_a_game(&mut self) {
        if self.is_playing() {
            self.interrupt_test(false);
        }
    }

    fn interrupt_test(&mut self, by_user: bool) {
        if let Some(Trial { step: step @ Step::Running(_), .. }) = &mut self.trial {
            *step = Step::Stopping { by_user };
            // Any new job ends a running test, and this one does no harm.
            self.displays_changed();
        }
    }

    /// Without a window, nobody can stop a test, and nobody looks at the picture modes.
    pub(crate) fn leave_test(&mut self) {
        self.interrupt_test(true);
        self.leave_shown_mode();
    }

    pub(crate) fn test_goes_on(&mut self, now: Progress) {
        if let Some(Trial { step: Step::Running(progress), .. }) = &mut self.trial {
            *progress = now;
        }
    }

    pub(crate) fn tested(&mut self, result: Result<Box<Measured>, Stopped>) {
        let Some(trial) = &mut self.trial else { return };
        if let Step::Stopping { by_user: true } = trial.step {
            self.trial = None;
            return;
        }
        trial.step = match result {
            Ok(measured) => Step::Naming(measured),
            Err(Stopped::Interrupted) => Step::Failed(Why::Interrupted),
            Err(Stopped::Failed) => Step::Failed(Why::NoAnswer),
        };
    }

    /// Shows a picture mode, so that the user can compare its name with the monitor's own menu.
    pub(crate) fn show_mode(&mut self, level: Level) {
        if let Some(Trial { screen, step: Step::Naming(measured) }) = &self.trial
            && measured.description.mode(level).is_some()
            && !self.is_playing()
        {
            self.asks.push(Ask::Hardware(Job::Mode(screen.clone(), level)));
        }
    }

    fn leave_shown_mode(&mut self) {
        if let Some(Trial { screen, step: Step::Naming(measured) }) = &self.trial
            && !self.is_playing()
        {
            self.asks.push(Ask::Hardware(Job::Mode(screen.clone(), measured.mode)));
        }
    }

    /// The names that the user has checked, in the order of the modes.
    pub(crate) fn name_modes(&mut self, names: Vec<String>) {
        let Some(Trial { step: Step::Naming(measured), .. }) = &mut self.trial else { return };
        let Some(picture) = &mut measured.description.picture_mode else { return };
        if names.len() == picture.modes.len() && names.iter().all(|name| !name.trim().is_empty()) {
            for (mode, name) in picture.modes.iter_mut().zip(names) {
                mode.name = name.trim().to_owned();
            }
            self.asks.push(Ask::SaveDescription(Box::new(measured.description.clone())));
        }
    }

    /// The tested model has its file. From now on, its description comes from there.
    pub fn description_saved(&mut self) {
        self.leave_shown_mode();
        if let Some(Trial { step: Step::Naming(measured), .. }) = self.trial.take() {
            self.asks.push(Ask::Hardware(Job::Forget(measured.description.model)));
            self.compare_monitors();
        }
    }
}
