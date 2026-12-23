//! Programs whose profile is on for as long as they run, also while no monitor shows them.

use crate::front::Windows;
use crate::names::{ProgramName, ScreenId};
use std::collections::BTreeMap;

/// Most programs show a window soon after their start. Only one that still has none after so many looks gets every
/// monitor, so a game that starts on one monitor does not change the others first.
const LOOKS_WITHOUT_WINDOW: u8 = 10;

/// Where a running program's profile belongs.
#[derive(Clone, Debug, PartialEq)]
pub enum Place {
    /// The monitor that showed the program last.
    On(ScreenId),
    Everywhere,
}

struct Seen {
    program: ProgramName,
    screen: Option<ScreenId>,
    looks: u8,
}

/// Remembers where each program with a profile was in front last.
#[derive(Default)]
pub struct Running(Vec<Seen>);

impl Running {
    /// Those of the `watched` programs that run. `front` is the program with a profile in front on each monitor. It is
    /// remembered for all of them, because a hidden one may be watched later.
    pub fn look(
        &mut self,
        watched: &[&ProgramName],
        front: &BTreeMap<ScreenId, ProgramName>,
        windows: &mut dyn Windows,
    ) -> Vec<(ProgramName, Place)> {
        for (screen, program) in front {
            self.seen(program).screen = Some(screen.clone());
        }
        // Windows' list of programs is read only if somebody needs it.
        if !watched.is_empty() {
            let running = windows.running();
            self.0.retain(|seen| running.contains(&seen.program));
            for program in watched.iter().filter(|program| running.contains(program)) {
                self.seen(program);
            }
        }
        for seen in &mut self.0 {
            seen.looks = if watched.contains(&&seen.program) { seen.looks.saturating_add(1) } else { 0 };
        }
        let place = |program: &&ProgramName| {
            let seen = self.0.iter().find(|seen| seen.program == **program)?;
            let everywhere = || (seen.looks > LOOKS_WITHOUT_WINDOW).then_some(Place::Everywhere);
            Some(((*program).clone(), seen.screen.clone().map(Place::On).or_else(everywhere)?))
        };
        watched.iter().filter_map(place).collect()
    }

    fn seen(&mut self, program: &ProgramName) -> &mut Seen {
        let known = self.0.iter().position(|seen| seen.program == *program);
        let at = known.unwrap_or_else(|| {
            self.0.push(Seen { program: program.clone(), screen: None, looks: 0 });
            self.0.len() - 1
        });
        &mut self.0[at]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::{Fake, window};
    use crate::front::{Front, WindowId};

    fn look(running: &mut Running, front: &mut Front, windows: &mut Fake, watched: &[&str]) -> Vec<(String, Place)> {
        let watched: Vec<ProgramName> = watched.iter().map(|name| ProgramName::new(name).unwrap()).collect();
        let shown = front.look(windows);
        let found = running.look(&watched.iter().collect::<Vec<_>>(), &shown, windows);
        found.into_iter().map(|(program, place)| (program.as_str().to_owned(), place)).collect()
    }

    fn on(program: &str, screen: &str) -> (String, Place) {
        (program.to_owned(), Place::On(ScreenId::new(screen)))
    }

    #[test]
    fn a_program_stays_on_the_monitor_that_showed_it_last() {
        let (mut running, mut front, mut windows) = (Running::default(), Front::default(), Fake::default());
        let mut look = |windows: &mut Fake| look(&mut running, &mut front, windows, &["GAME.exe", "other.exe"]);
        assert_eq!(look(&mut windows), []);
        windows.to_front(window(1, "a", "game.exe"));
        assert_eq!(look(&mut windows), [on("GAME.exe", "a")]);
        windows.to_front(window(2, "a", "chrome.exe"));
        windows.hide(WindowId(1));
        assert_eq!(look(&mut windows), [on("GAME.exe", "a")], "minimised, with another program in front");
        windows.to_front(window(1, "b", "game.exe"));
        assert_eq!(look(&mut windows), [on("GAME.exe", "b")]);
        windows.close(WindowId(1));
        assert_eq!(look(&mut windows), [], "it has ended");
    }

    #[test]
    fn a_program_without_a_window_gets_every_monitor_after_a_while() {
        let (mut running, mut front, mut windows) = (Running::default(), Front::default(), Fake::default());
        windows.world().programs.push(ProgramName::new("server.exe").unwrap());
        for _ in 0..LOOKS_WITHOUT_WINDOW {
            assert_eq!(look(&mut running, &mut front, &mut windows, &["server.exe"]), []);
        }
        let everywhere = [("server.exe".to_owned(), Place::Everywhere)];
        assert_eq!(look(&mut running, &mut front, &mut windows, &["server.exe"]), everywhere);
        assert_eq!(look(&mut running, &mut front, &mut windows, &[]), []);
        assert_eq!(look(&mut running, &mut front, &mut windows, &["server.exe"]), [], "it counts from the start again");
    }

    #[test]
    fn the_programs_are_listed_only_if_a_profile_needs_them() {
        let (mut running, mut front, mut windows) = (Running::default(), Front::default(), Fake::default());
        look(&mut running, &mut front, &mut windows, &[]);
        assert_eq!(windows.world().listed, 0);
        look(&mut running, &mut front, &mut windows, &["game.exe"]);
        assert_eq!(windows.world().listed, 1);
    }
}
