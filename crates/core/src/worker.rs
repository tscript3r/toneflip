//! The hardware thread. It finds the monitors, brings each one to its target and answers the window's questions.

use crate::apply::{Applied, Ended, Known, Sending, capture};
use crate::before::Before;
use crate::capabilities::Capabilities;
use crate::card::colour;
use crate::description::Description;
use crate::graphics::Graphics;
use crate::hardware::{Connected, Hardware};
use crate::inbox::{Inbox, Job, Work};
use crate::line::{Line, TRIES, retry};
use crate::look::Look;
use crate::names::{ModelId, ProfileId, ScreenId};
use crate::ramp::Ramp;
use crate::screen::{Found, Screen};
use crate::selftest::{Measured, Progress, SelfTest, Stopped};
use crate::support::Support;
use crate::{family, report, vendors};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::time::Duration;

/// What one monitor should show.
#[derive(Clone, Debug, PartialEq)]
pub struct Target {
    pub profile: ProfileId,
    pub look: Look,
    /// The neutral gamma ramp, if a display calibration had bent it.
    pub calibration: Option<Ramp>,
    /// Also read the settings that the look leaves alone, because the window shows them.
    pub read_all: bool,
}

pub type Targets = BTreeMap<ScreenId, Target>;

/// News from the hardware thread.
#[derive(Clone, Debug)]
pub enum Event {
    Screens(Vec<Screen>),
    Sent(ScreenId, ProfileId, Applied),
    /// The levels to go back to in the picture modes of a model.
    Before(ModelId, Before),
    /// How long an answer takes. None: the monitor does not answer.
    Timed(ScreenId, Option<Duration>),
    /// The text of a report. None: the monitor does not answer.
    Report(ScreenId, Option<String>),
    /// How far the test of a monitor is, and how it ended.
    Testing(Progress),
    Tested(Result<Box<Measured>, Stopped>),
}

/// How long to wait before a monitor that did not answer gets another try.
const TRY_AGAIN: Duration = Duration::from_secs(5);

type FindModel = dyn Fn(&ModelId) -> Option<Description>;

pub struct Worker {
    hardware: Hardware,
    find: fn(&ModelId) -> Option<Description>,
    /// Finds a model that the user has tested on this PC.
    measured: Box<FindModel>,
    before: BTreeMap<ModelId, Before>,
    /// Models that were met since the start.
    descriptions: BTreeMap<ModelId, (Arc<Description>, Support)>,
    /// Models whose Desktop look is saved.
    saved: BTreeSet<ModelId>,
    screens: BTreeMap<ScreenId, Screen>,
    targets: Targets,
    /// Targets that were reached, so that nothing is sent twice.
    done: Targets,
    /// The graphics card's colours that are on.
    card: BTreeMap<ScreenId, (Graphics, Option<Ramp>)>,
    /// Levels that were read or sent for the profile that is on.
    levels: BTreeMap<ScreenId, (ProfileId, Known)>,
    silent: bool,
}

impl Worker {
    pub fn new(
        hardware: Hardware,
        find: fn(&ModelId) -> Option<Description>,
        before: BTreeMap<ModelId, Before>,
    ) -> Worker {
        Worker {
            hardware,
            find,
            measured: Box::new(|_| None),
            before,
            descriptions: BTreeMap::new(),
            saved: BTreeSet::new(),
            screens: BTreeMap::new(),
            targets: Targets::new(),
            done: Targets::new(),
            card: BTreeMap::new(),
            levels: BTreeMap::new(),
            silent: false,
        }
    }

    pub fn with_measured(self, measured: impl Fn(&ModelId) -> Option<Description> + 'static) -> Worker {
        Worker { measured: Box::new(measured), ..self }
    }

    /// Works until the inbox says stop.
    pub fn run(mut self, inbox: &Inbox, mut post: impl FnMut(Event)) {
        loop {
            let work = inbox.wait(self.silent.then_some(TRY_AGAIN));
            let stop = work.stop;
            self.turn(work, inbox, &mut post);
            if stop {
                return;
            }
        }
    }

    pub(crate) fn turn(&mut self, work: Work, inbox: &Inbox, post: &mut dyn FnMut(Event)) {
        if work == Work::default() {
            // The wait is over: a silent monitor may be back, and Windows may have a new handle for it.
            self.detect(false, post);
        }
        for job in work.jobs {
            match job {
                Job::Detect { known, check } => {
                    self.saved = known;
                    if check {
                        self.forget_all_but(&BTreeSet::new());
                    }
                    self.detect(check, post);
                }
                Job::Time(id) => {
                    let code = self.screens.get(&id).and_then(first_code);
                    let time = code.and_then(|code| Line::new(&mut self.hardware, &id).time(code));
                    post(Event::Timed(id, time));
                }
                Job::Report(id) => {
                    let text = self.report(&id);
                    post(Event::Report(id, text));
                }
                Job::Test(id) => {
                    let result = self.test(&id, inbox, post);
                    post(Event::Tested(result.map(Box::new)));
                }
                Job::Mode(id, level) => {
                    self.levels.remove(&id);
                    let description = self.screens.get(&id).and_then(|screen| screen.description.as_ref());
                    if let Some(code) = description.and_then(|d| d.picture_mode.as_ref()).map(|picture| picture.code) {
                        // The user sees whether it worked.
                        let _ = Line::new(&mut self.hardware, &id).write(code, level);
                    }
                }
                Job::Forget(model) => drop(self.descriptions.remove(&model)),
            }
        }
        if let Some(targets) = work.targets {
            self.forget_all_but(&targets.keys().cloned().collect());
            self.targets = targets;
        }
        self.reach_targets(&|| inbox.has_newer(), post);
    }

    /// Looks for monitors. One that is known and answers is not asked again, unless `check` is set.
    fn detect(&mut self, check: bool, post: &mut dyn FnMut(Event)) {
        let mut old = std::mem::take(&mut self.screens);
        for connected in self.hardware.displays.connected() {
            let is_known = |old: &Screen| !check && old.time.is_some() && self.saved.contains(&connected.model);
            let screen = match old.remove(&connected.screen).filter(is_known) {
                Some(old) => Screen { connected, found: None, ..old },
                None => self.meet(connected),
            };
            self.screens.insert(screen.connected.screen.clone(), screen);
        }
        // A monitor that was away may show something else when it comes back.
        let connected = self.screens.keys().cloned().collect();
        self.forget_all_but(&connected);
        post(Event::Screens(self.screens.values().cloned().collect()));
    }

    /// Forgets what the other monitors show, because Toneflip no longer looks after them.
    fn forget_all_but(&mut self, screens: &BTreeSet<ScreenId>) {
        self.done.retain(|id, _| screens.contains(id));
        self.card.retain(|id, _| screens.contains(id));
        self.levels.retain(|id, _| screens.contains(id));
    }

    fn meet(&mut self, connected: Connected) -> Screen {
        let id = connected.screen.clone();
        let (description, support) = self.describe(&connected).unzip();
        let (vibrance, hue) = (self.hardware.colours.vibrance(&id), self.hardware.colours.hue(&id));
        let support = support.unwrap_or_default();
        let (vibrance, hue) = (vibrance.is_some(), hue.is_some());
        let mut screen = Screen { connected, description, support, time: None, found: None, vibrance, hue };
        if let Some(code) = first_code(&screen) {
            screen.time = Line::new(&mut self.hardware, &id).first_time(code);
        }
        if screen.time.is_some() && !self.saved.contains(&screen.connected.model) {
            screen.found = screen.description.as_ref().and_then(|description| self.find_out(&id, description));
        }
        if screen.found.is_some() {
            self.saved.insert(screen.connected.model.clone());
        }
        screen
    }

    /// The description from a file, or one from the monitor's own answer and its maker's table.
    fn describe(&mut self, connected: &Connected) -> Option<(Arc<Description>, Support)> {
        let model = &connected.model;
        if let Some(known) = self.descriptions.get(model) {
            return Some(known.clone());
        }
        let measured = || Some(((self.measured)(model)?, Support::Measured));
        let (description, support) = match (self.find)(model).map(|found| (found, Support::Full)).or_else(measured) {
            Some(found) => found,
            None => {
                let capabilities = Capabilities::parse(&self.capabilities(&connected.screen)?);
                let (name, short) = vendors::names(model, &connected.name, capabilities.model.as_deref());
                let mut line = Line::new(&mut self.hardware, &connected.screen);
                let highest = |code| Some(line.read(code)?.highest).filter(|highest| highest.0 > 0);
                let description = Description::standard(model.clone(), name, short, &capabilities, highest);
                match family::find(&description, &capabilities, &mut |code| line.read(code)) {
                    Some(description) => (description, Support::Untested),
                    None => (description, Support::Standard),
                }
            }
        };
        let found = (Arc::new(description), support);
        self.descriptions.insert(model.clone(), found.clone());
        Some(found)
    }

    fn capabilities(&mut self, id: &ScreenId) -> Option<String> {
        let Hardware { monitors, clock, .. } = &mut self.hardware;
        retry(&mut **clock, TRIES, || monitors.capabilities(id))
    }

    /// Reads what a monitor and the graphics card show right now.
    fn find_out(&mut self, id: &ScreenId, description: &Description) -> Option<Found> {
        let look = capture(&mut Line::new(&mut self.hardware, id), description)?;
        let vibrance = self.hardware.colours.vibrance(id).unwrap_or_default();
        let hue = self.hardware.colours.hue(id).unwrap_or_default();
        let on = Graphics { vibrance, hue, ..Graphics::default() } != Graphics::default();
        let calibration = self.hardware.ramps.ramp(id).filter(|ramp| !ramp.is_like(&Ramp::linear()));
        let graphics = Graphics { on, vibrance, hue, ..Graphics::default() };
        Some(Found { look: Look { graphics, ..look }, calibration })
    }

    fn report(&mut self, id: &ScreenId) -> Option<String> {
        let answer = Capabilities::parse(&self.capabilities(id)?);
        let connected = &self.screens.get(id)?.connected;
        let mut line = Line::new(&mut self.hardware, id);
        Some(report::write(connected, &answer, &mut |code| line.read(code)))
    }

    fn test(&mut self, id: &ScreenId, inbox: &Inbox, post: &mut dyn FnMut(Event)) -> Result<Measured, Stopped> {
        let screen = self.screens.get(id).ok_or(Stopped::Failed)?;
        let description = screen.description.clone().ok_or(Stopped::Failed)?;
        // Its target is compared again afterwards.
        self.done.remove(id);
        self.levels.remove(id);
        let before = self.before.entry(description.model.clone()).or_default();
        let old = before.clone();
        let test = SelfTest {
            line: Line::new(&mut self.hardware, id),
            description: &description,
            before,
            interrupted: &|| inbox.has_work(),
            progress: &mut |progress| post(Event::Testing(progress)),
        };
        let result = test.run();
        if *before != old {
            post(Event::Before(description.model.clone(), before.clone()));
        }
        result
    }

    fn reach_targets(&mut self, replaced: &dyn Fn() -> bool, post: &mut dyn FnMut(Event)) {
        self.silent = false;
        for (id, target) in self.targets.clone() {
            let waiting = self.screens.get(&id).filter(|_| self.done.get(&id) != Some(&target));
            let Some((model, description)) = waiting.map(|s| (s.connected.model.clone(), s.description.clone())) else {
                continue;
            };
            self.done.remove(&id);
            let refused = self.colour(&id, &target);
            let mut applied = match description {
                Some(description) => self.send(&id, &model, &description, &target, replaced, post),
                None => Applied::new(Ended::Silent),
            };
            applied.refused.extend(refused);
            let ended = applied.ended;
            post(Event::Sent(id.clone(), target.profile.clone(), applied));
            match ended {
                Ended::Done => drop(self.done.insert(id, target)),
                Ended::Silent => {
                    self.silent = true;
                    self.screens.entry(id).and_modify(|screen| screen.time = None);
                }
                Ended::Replaced => return,
            }
        }
    }

    /// The graphics card's part. A profile that leaves it as it is causes no call at all.
    fn colour(&mut self, id: &ScreenId, target: &Target) -> Vec<String> {
        let wanted = (target.look.graphics.shown(), target.calibration.clone());
        if self.card.get(id) == Some(&wanted) {
            return Vec::new();
        }
        let refused = colour(&mut self.hardware, id, &wanted.0, wanted.1.as_ref());
        self.card.insert(id.clone(), wanted);
        refused
    }

    fn send(
        &mut self,
        id: &ScreenId,
        model: &ModelId,
        description: &Description,
        target: &Target,
        replaced: &dyn Fn() -> bool,
        post: &mut dyn FnMut(Event),
    ) -> Applied {
        let before = self.before.entry(model.clone()).or_default();
        let old = before.clone();
        // While one profile is tuned, only the setting that changes is sent, and nothing is read again.
        let same_mode = |known: &Known| target.look.mode.is_none_or(|mode| known.mode == Some(mode));
        let known = self.levels.remove(id).filter(|(profile, known)| *profile == target.profile && same_mode(known));
        let known = known.map(|(_, known)| known);
        let sending = Sending { description, before, known, read_all: target.read_all, replaced };
        let applied = sending.apply(&mut Line::new(&mut self.hardware, id), &target.look);
        if *before != old {
            post(Event::Before(model.clone(), before.clone()));
        }
        if applied.ended != Ended::Silent {
            self.levels.insert(id.clone(), (target.profile.clone(), applied.known.clone()));
        }
        applied
    }
}

fn first_code(screen: &Screen) -> Option<crate::code::Code> {
    screen.description.as_ref()?.settings.first().map(|setting| setting.code)
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::code::Level;
    use crate::fake::{ASUS, Fake, FakeMonitor, LENOVO, asus, levels};
    use crate::graphics::Vibrance;
    use crate::hardware::Clock;
    use crate::names::ProfileName;

    pub fn target(profile: &str) -> Target {
        let profile = ProfileId::try_from(profile.to_owned()).unwrap();
        Target { profile, look: Look::default(), calibration: None, read_all: false }
    }

    fn game(mode: u16, settings: &[(&str, u16)]) -> Target {
        Target {
            look: Look { mode: Some(Level(mode)), settings: levels(settings), ..Look::default() },
            ..target("Hunt")
        }
    }

    fn find(model: &ModelId) -> Option<Description> {
        Some(asus()).filter(|description| description.model == *model)
    }

    /// The hardware thread without its thread.
    struct Desk {
        fake: Fake,
        worker: Worker,
        news: Vec<Event>,
    }

    impl Desk {
        fn new() -> Desk {
            let fake = Fake::two_monitors();
            let worker = Worker::new(fake.hardware(), find, BTreeMap::new());
            Desk { fake, worker, news: Vec::new() }
        }

        /// A desk on which both models are known and nothing is to be done.
        fn started() -> Desk {
            let mut desk = Desk::new();
            desk.detect(true);
            desk
        }

        fn turn(&mut self, work: Work) -> &[Event] {
            self.news.clear();
            self.worker.turn(work, &Inbox::default(), &mut |event| self.news.push(event));
            &self.news
        }

        fn detect(&mut self, check: bool) -> Vec<Screen> {
            let known = [ASUS, LENOVO].map(|screen| ScreenId::new(screen).model().unwrap()).into();
            self.find_monitors(known, check)
        }

        fn find_monitors(&mut self, known: BTreeSet<ModelId>, check: bool) -> Vec<Screen> {
            let news = self.turn(Work { jobs: vec![Job::Detect { known, check }], ..Work::default() });
            let screens =
                news.iter().find_map(|event| if let Event::Screens(found) = event { Some(found) } else { None });
            screens.unwrap().clone()
        }

        fn aim(&mut self, targets: &[(&str, Target)]) -> Vec<(String, Applied)> {
            let targets = targets.iter().map(|(screen, target)| (ScreenId::new(screen), target.clone())).collect();
            self.turn(Work { targets: Some(targets), ..Work::default() });
            self.sent()
        }

        fn sent(&self) -> Vec<(String, Applied)> {
            let sent = |event: &Event| match event {
                Event::Sent(_, profile, applied) => Some((profile.as_str().to_owned(), applied.clone())),
                _ => None,
            };
            self.news.iter().filter_map(sent).collect()
        }

        fn ended(&mut self, targets: &[(&str, Target)]) -> Vec<Ended> {
            self.aim(targets).into_iter().map(|(_, applied)| applied.ended).collect()
        }
    }

    #[test]
    fn the_first_start_reads_every_monitor_and_changes_nothing() {
        let mut desk = Desk::new();
        let screens = desk.find_monitors(BTreeSet::new(), true);
        let [first, second] = &screens[..] else { panic!("two monitors") };
        assert_eq!(
            (first.support, first.time, first.vibrance, first.hue),
            (Support::Full, Some(Duration::from_millis(60)), true, true)
        );
        let look = Look {
            mode: Some(Level(10)),
            settings: levels(&[("brightness", 65), ("overdrive", 10)]),
            ..Look::default()
        };
        assert_eq!(first.found, Some(Found { look, calibration: None }));
        assert_eq!(second.support, Support::Standard);
        assert_eq!(second.description.as_ref().unwrap().name, "Lenovo ThinkVision T24h-20");
        let settings = levels(&[("temperature", 5), ("brightness", 75), ("contrast", 75)]);
        assert_eq!(second.found.as_ref().unwrap().look, Look { settings, ..Look::default() });
        assert_eq!(desk.fake.writes(), [""; 0]);
        assert!(desk.detect(false).iter().all(|screen| screen.found.is_none()), "never again by itself");
    }

    #[test]
    fn the_first_start_keeps_a_calibration_and_the_cards_colours() {
        let mut desk = Desk::new();
        let calibration = Ramp::new(Ramp::linear().steps().map(|colour| colour.map(|step| step / 2)));
        desk.fake.monitor(ASUS, |monitor| {
            monitor.ramp = calibration.clone();
            monitor.vibrance = Vibrance::new(60);
        });
        let found = desk.find_monitors(BTreeSet::new(), true)[0].found.clone().unwrap();
        assert_eq!(found.calibration, Some(calibration));
        assert_eq!((found.look.graphics.on, found.look.graphics.vibrance.get()), (true, 60));
    }

    #[test]
    fn a_target_is_sent_once() {
        let mut desk = Desk::started();
        let targets = [(ASUS, game(7, &[("gamma", 80)])), (LENOVO, target("Desktop"))];
        assert_eq!(desk.ended(&targets), [Ended::Done, Ended::Done]);
        assert_eq!(desk.fake.take_writes(), ["1 DC=7", "1 72=80"]);
        let start = desk.fake.now();
        assert_eq!(desk.ended(&targets), []);
        assert_eq!(desk.fake.now(), start, "not even a question");
        desk.detect(false);
        assert_eq!(desk.fake.now(), start, "a display change asks nothing either");
    }

    #[test]
    fn a_profile_with_monitor_settings_only_never_calls_the_graphics_card() {
        let mut desk = Desk::started();
        desk.aim(&[(ASUS, target("Desktop"))]);
        let calls = desk.fake.world().card_calls;
        desk.aim(&[(ASUS, game(7, &[("gamma", 80)]))]);
        desk.aim(&[(ASUS, target("Desktop"))]);
        assert_eq!(desk.fake.world().card_calls, calls);
    }

    #[test]
    fn tuning_sends_one_setting_and_reads_only_that_back() {
        let mut desk = Desk::started();
        desk.aim(&[(ASUS, game(7, &[("gamma", 80), ("brightness", 90)]))]);
        desk.fake.take_writes();
        let start = desk.fake.now();
        desk.aim(&[(ASUS, game(7, &[("gamma", 80), ("brightness", 91)]))]);
        assert_eq!(desk.fake.take_writes(), ["1 10=91"]);
        assert_eq!(desk.fake.now() - start, Duration::from_millis(120));
        // Another profile reads everything: the monitor's own buttons may have changed it.
        desk.fake.monitor(ASUS, |monitor| monitor.set(0x10, 20));
        let other =
            Target { profile: ProfileId::Game(ProfileName::new("Doom").unwrap()), ..game(7, &[("brightness", 91)]) };
        desk.aim(&[(ASUS, other)]);
        assert_eq!(desk.fake.take_writes(), ["1 72=120", "1 10=91"]);
    }

    #[test]
    fn a_silent_monitor_is_tried_again_until_it_answers() {
        let mut desk = Desk::started();
        desk.fake.monitor(ASUS, |monitor| monitor.answers = Some(0));
        let targets = [
            (ASUS, game(7, &[])),
            (
                LENOVO,
                Target { look: Look { settings: levels(&[("brightness", 50)]), ..Look::default() }, ..target("Hunt") },
            ),
        ];
        assert_eq!(desk.ended(&targets), [Ended::Silent, Ended::Done]);
        assert!(desk.worker.silent);
        assert_eq!(desk.fake.take_writes(), ["2 10=50"], "the other monitor does not wait");
        desk.turn(Work::default());
        assert_eq!(desk.sent()[0].1.ended, Ended::Silent);
        desk.fake.monitor(ASUS, |monitor| monitor.answers = None);
        desk.turn(Work::default());
        assert_eq!(desk.sent().len(), 1);
        assert_eq!(desk.sent()[0].1.ended, Ended::Done);
        assert_eq!(desk.fake.take_writes(), ["1 DC=7"]);
        assert!(!desk.worker.silent);
    }

    #[test]
    fn a_model_that_never_said_what_it_can_do_counts_as_silent() {
        let mut desk = Desk::new();
        desk.fake.monitor(LENOVO, |monitor| monitor.answers = Some(0));
        let screens = desk.detect(true);
        assert!(screens[1].description.is_none() && screens[1].time.is_none());
        assert_eq!(desk.ended(&[(LENOVO, target("Desktop"))]), [Ended::Silent]);
        desk.fake.monitor(LENOVO, |monitor| monitor.answers = None);
        desk.turn(Work::default());
        assert_eq!(desk.sent()[0].1.ended, Ended::Done);
    }

    #[test]
    fn after_sleep_every_monitor_is_compared_again() {
        let mut desk = Desk::started();
        desk.aim(&[(ASUS, game(7, &[("gamma", 80)]))]);
        desk.fake.take_writes();
        desk.fake.monitor(ASUS, |monitor| {
            monitor.mode = 10;
            monitor.vibrance = Vibrance::new(90);
        });
        desk.detect(true);
        assert_eq!(desk.fake.take_writes(), ["1 vibrance=50", "1 DC=7"]);
        assert_eq!(desk.sent()[0].0, "Hunt");
    }

    #[test]
    fn a_monitor_that_was_unplugged_is_compared_when_it_comes_back() {
        let mut desk = Desk::started();
        desk.aim(&[(ASUS, game(7, &[]))]);
        desk.fake.take_writes();
        let away = desk.fake.world().monitors.remove(0);
        assert_eq!(desk.detect(false).len(), 1);
        assert_eq!(desk.fake.take_writes(), [""; 0]);
        desk.fake.world().monitors.insert(0, FakeMonitor { mode: 10, ..away });
        desk.detect(false);
        assert_eq!(desk.fake.take_writes(), ["1 DC=7"]);
    }

    #[test]
    fn a_newer_target_stops_the_older_one() {
        let mut desk = Desk::started();
        let targets = Targets::from([(ScreenId::new(ASUS), game(7, &[])), (ScreenId::new(LENOVO), target("Desktop"))]);
        let work = Work { targets: Some(targets), ..Work::default() };
        desk.news.clear();
        let inbox = Inbox::default();
        inbox.aim(Targets::new());
        desk.worker.turn(work, &inbox, &mut |event| desk.news.push(event));
        assert_eq!(desk.sent().len(), 1);
        assert_eq!(desk.sent()[0].1.ended, Ended::Replaced);
        assert_eq!(desk.fake.writes(), [""; 0]);
    }

    #[test]
    fn levels_to_go_back_to_are_announced() {
        let mut desk = Desk::started();
        desk.aim(&[(ASUS, game(7, &[("gamma", 80)]))]);
        let [Event::Before(model, before), Event::Sent(..)] = &desk.news[..] else { panic!("{:?}", desk.news) };
        assert_eq!(model.as_str(), "AUS1B5E");
        assert_eq!(before.entries().next(), Some((Some(Level(7)), &levels(&[("gamma", 120)]))));
    }

    #[test]
    fn the_windows_questions_are_answered() {
        let mut desk = Desk::started();
        let mut ask = |screen: &str| {
            let jobs = vec![Job::Time(ScreenId::new(screen)), Job::Report(ScreenId::new(screen))];
            desk.turn(Work { jobs, ..Work::default() }).to_vec()
        };
        let answers = ask(LENOVO);
        assert!(matches!(answers[0], Event::Timed(_, Some(time)) if time == Duration::from_millis(60)));
        assert!(matches!(&answers[1], Event::Report(_, Some(text)) if text.contains("Model: ThinkVision T24h-20")));
        assert!(matches!(ask("gone")[..], [Event::Timed(_, None), Event::Report(_, None)]));
    }

    #[test]
    fn a_stop_brings_the_last_targets_back_first() {
        let (fake, inbox) = (Fake::two_monitors(), Inbox::default());
        fake.monitor(ASUS, |monitor| monitor.mode = 7);
        inbox.send(Job::Detect { known: BTreeSet::new(), check: true });
        let desktop = Target { look: game(10, &[]).look, ..target("Desktop") };
        let mut news = 0;
        Worker::new(fake.hardware(), find, BTreeMap::new()).run(&inbox, |event| {
            news += 1;
            if let Event::Screens(_) = event {
                inbox.aim([(ScreenId::new(ASUS), desktop.clone())].into());
                inbox.stop();
            }
        });
        assert_eq!(fake.take_writes(), ["1 DC=10"]);
        assert_eq!(news, 2);
    }
}
