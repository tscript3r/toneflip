//! Which profile should be on, monitor by monitor.

use crate::names::{ProfileId, ProfileName, ScreenId};
use std::collections::BTreeMap;

/// The game on each monitor that has one.
pub type Games = BTreeMap<ScreenId, ProfileName>;

/// A change counts when this many checks in a row see it, so a quick Alt-Tab does nothing.
const CHECKS: u8 = 2;

pub struct Switcher {
    games: Games,
    /// What the last check saw, if it was something new, and how often in a row.
    next: Option<(Games, u8)>,
    choice: Choice,
}

/// What decides.
#[derive(Clone, Debug, PartialEq)]
enum Choice {
    Games,
    /// Picked by hand, until a game appears or disappears.
    Picked(ProfileId),
    /// Switching is off: each monitor keeps what it had, or what was picked for all of them.
    Paused(BTreeMap<ScreenId, ProfileId>, ProfileId),
}

impl Switcher {
    pub fn new(automatic: bool) -> Switcher {
        let choice = if automatic { Choice::Games } else { Choice::Paused(BTreeMap::new(), ProfileId::Desktop) };
        Switcher { games: Games::new(), next: None, choice }
    }

    /// Takes the result of one check.
    pub fn observe(&mut self, games: Games) {
        if games == self.games {
            self.next = None;
            return;
        }
        let seen = self.next.take().filter(|(before, _)| *before == games).map_or(1, |(_, times)| times + 1);
        if seen < CHECKS {
            self.next = Some((games, seen));
            return;
        }
        self.games = games;
        if matches!(self.choice, Choice::Picked(_)) {
            self.choice = Choice::Games;
        }
    }

    pub fn wanted(&self, screen: &ScreenId) -> ProfileId {
        match &self.choice {
            Choice::Games => self.games.get(screen).cloned().map_or(ProfileId::Desktop, ProfileId::Game),
            Choice::Picked(profile) => profile.clone(),
            Choice::Paused(held, otherwise) => held.get(screen).unwrap_or(otherwise).clone(),
        }
    }

    pub fn pick(&mut self, profile: ProfileId) {
        self.choice = match self.choice {
            Choice::Paused(..) => Choice::Paused(BTreeMap::new(), profile),
            _ => Choice::Picked(profile),
        };
    }

    pub fn set_automatic(&mut self, on: bool) {
        self.choice = match &self.choice {
            _ if on => Choice::Games,
            Choice::Picked(profile) => Choice::Paused(BTreeMap::new(), profile.clone()),
            Choice::Games => {
                let held = self.games.iter().map(|(screen, game)| (screen.clone(), ProfileId::Game(game.clone())));
                Choice::Paused(held.collect(), ProfileId::Desktop)
            }
            paused => paused.clone(),
        };
    }

    pub fn is_automatic(&self) -> bool {
        !matches!(self.choice, Choice::Paused(..))
    }

    pub fn is_picked(&self) -> bool {
        matches!(self.choice, Choice::Picked(_))
    }

    /// A deleted profile can't stay on.
    pub fn remove(&mut self, name: &ProfileName) {
        let gone = ProfileId::Game(name.clone());
        self.games.retain(|_, game| game != name);
        match &mut self.choice {
            Choice::Picked(profile) if *profile == gone => self.choice = Choice::Games,
            Choice::Paused(held, otherwise) => {
                held.retain(|_, profile| *profile != gone);
                if *otherwise == gone {
                    *otherwise = ProfileId::Desktop;
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::tests::game;

    fn games(list: &[(&str, &str)]) -> Games {
        list.iter().map(|(screen, name)| (ScreenId::new(screen), ProfileName::new(name).unwrap())).collect()
    }

    fn wanted(switcher: &Switcher) -> [ProfileId; 2] {
        ["a", "b"].map(|screen| switcher.wanted(&ScreenId::new(screen)))
    }

    fn settle(switcher: &mut Switcher, list: &[(&str, &str)]) {
        switcher.observe(games(list));
        switcher.observe(games(list));
    }

    const NONE: [(&str, &str); 0] = [];

    #[test]
    fn a_change_must_hold_for_two_checks() {
        let mut switcher = Switcher::new(true);
        switcher.observe(games(&[("a", "Hunt")]));
        assert_eq!(wanted(&switcher), [ProfileId::Desktop, ProfileId::Desktop]);
        switcher.observe(games(&[("a", "Hunt")]));
        assert_eq!(wanted(&switcher), [game("Hunt"), ProfileId::Desktop]);
        // A quick Alt-Tab, and one that shows something else at every check.
        switcher.observe(games(&NONE));
        switcher.observe(games(&[("a", "Hunt")]));
        switcher.observe(games(&NONE));
        switcher.observe(games(&[("a", "Doom")]));
        assert_eq!(wanted(&switcher), [game("Hunt"), ProfileId::Desktop]);
        switcher.observe(games(&[("a", "Doom")]));
        assert_eq!(wanted(&switcher), [game("Doom"), ProfileId::Desktop]);
        settle(&mut switcher, &NONE);
        assert_eq!(wanted(&switcher), [ProfileId::Desktop, ProfileId::Desktop]);
    }

    #[test]
    fn each_monitor_has_its_own_game() {
        let mut switcher = Switcher::new(true);
        settle(&mut switcher, &[("a", "Hunt"), ("b", "Doom")]);
        assert_eq!(wanted(&switcher), [game("Hunt"), game("Doom")]);
    }

    #[test]
    fn a_picked_profile_stays_until_a_game_appears_or_disappears() {
        let mut switcher = Switcher::new(true);
        switcher.pick(game("Hunt"));
        settle(&mut switcher, &NONE);
        assert!(switcher.is_picked());
        assert_eq!(wanted(&switcher), [game("Hunt"), game("Hunt")]);
        settle(&mut switcher, &[("a", "Doom")]);
        assert!(!switcher.is_picked());
        assert_eq!(wanted(&switcher), [game("Doom"), ProfileId::Desktop]);
        switcher.pick(ProfileId::Desktop);
        assert_eq!(wanted(&switcher), [ProfileId::Desktop, ProfileId::Desktop]);
        settle(&mut switcher, &NONE);
        assert!(!switcher.is_picked());
    }

    #[test]
    fn a_pause_keeps_what_is_on() {
        let mut switcher = Switcher::new(true);
        settle(&mut switcher, &[("a", "Hunt")]);
        switcher.set_automatic(false);
        settle(&mut switcher, &[("b", "Doom")]);
        assert_eq!(wanted(&switcher), [game("Hunt"), ProfileId::Desktop]);
        switcher.pick(game("Doom"));
        settle(&mut switcher, &NONE);
        switcher.set_automatic(false);
        assert_eq!(wanted(&switcher), [game("Doom"), game("Doom")]);
        assert!(!switcher.is_automatic());
        switcher.set_automatic(true);
        assert_eq!(wanted(&switcher), [ProfileId::Desktop, ProfileId::Desktop]);

        switcher.pick(game("Hunt"));
        switcher.set_automatic(false);
        assert_eq!(wanted(&switcher), [game("Hunt"), game("Hunt")]);
        assert_eq!(wanted(&Switcher::new(false)), [ProfileId::Desktop, ProfileId::Desktop]);
    }

    #[test]
    fn a_deleted_profile_goes_off() {
        let hunt = ProfileName::new("Hunt").unwrap();
        let mut switcher = Switcher::new(true);
        settle(&mut switcher, &[("a", "Hunt"), ("b", "Doom")]);
        switcher.remove(&hunt);
        assert_eq!(wanted(&switcher), [ProfileId::Desktop, game("Doom")]);
        let mut switcher = Switcher::new(true);
        settle(&mut switcher, &[("a", "Hunt"), ("b", "Doom")]);
        switcher.set_automatic(false);
        switcher.remove(&hunt);
        assert_eq!(wanted(&switcher), [ProfileId::Desktop, game("Doom")]);
        for automatic in [true, false] {
            let mut switcher = Switcher::new(automatic);
            settle(&mut switcher, &[("b", "Hunt")]);
            switcher.set_automatic(automatic);
            switcher.pick(game("Hunt"));
            switcher.remove(&hunt);
            assert_eq!(wanted(&switcher), [ProfileId::Desktop, ProfileId::Desktop]);
        }
    }
}
