//! What the hardware thread has to do. A newer set of targets replaces one that still waits.

use crate::code::Level;
use crate::names::{ModelId, ScreenId};
use crate::worker::Targets;
use std::collections::BTreeSet;
use std::sync::{Condvar, Mutex, MutexGuard};
use std::time::Duration;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Job {
    /// Look again for monitors. A model that is not in `known` gets its present look read.
    Detect {
        known: BTreeSet<ModelId>,
        /// Compare every monitor with its profile again, because it may have changed: after a start or after sleep.
        check: bool,
    },
    Time(ScreenId),
    Report(ScreenId),
    /// Find out what this monitor can do. Any other work ends it early.
    Test(ScreenId),
    /// Show a picture mode, whatever the target is.
    Mode(ScreenId, Level),
    /// There is a new description of this model.
    Forget(ModelId),
}

#[derive(Debug, Default, PartialEq)]
pub struct Work {
    pub jobs: Vec<Job>,
    pub targets: Option<Targets>,
    /// Finish this and then end.
    pub stop: bool,
}

#[derive(Default)]
pub struct Inbox {
    work: Mutex<Work>,
    filled: Condvar,
}

impl Inbox {
    fn change(&self, change: impl FnOnce(&mut Work)) {
        change(&mut self.lock());
        self.filled.notify_one();
    }

    fn lock(&self) -> MutexGuard<'_, Work> {
        self.work.lock().expect("no thread panics while it holds the inbox")
    }

    pub fn send(&self, job: Job) {
        self.change(|work| work.jobs.push(job));
    }

    pub fn aim(&self, targets: Targets) {
        self.change(|work| work.targets = Some(targets));
    }

    pub fn stop(&self) {
        self.change(|work| work.stop = true);
    }

    /// Whether the targets that are being worked on are out of date.
    pub fn has_newer(&self) -> bool {
        self.lock().targets.is_some()
    }

    /// Whether anything at all waits.
    pub fn has_work(&self) -> bool {
        *self.lock() != Work::default()
    }

    /// Waits for work and takes it. After `at_most`, it returns with nothing.
    pub fn wait(&self, at_most: Option<Duration>) -> Work {
        let empty = |work: &mut Work| *work == Work::default();
        let work = match at_most {
            None => self.filled.wait_while(self.lock(), empty).ok(),
            Some(time) => self.filled.wait_timeout_while(self.lock(), time, empty).ok().map(|(work, _)| work),
        };
        std::mem::take(&mut *work.expect("no thread panics while it holds the inbox"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_newer_target_replaces_a_waiting_one() {
        let inbox = Inbox::default();
        let targets = |profile: &str| Targets::from([(ScreenId::new("a"), crate::worker::tests::target(profile))]);
        assert!(!inbox.has_newer() && !inbox.has_work());
        inbox.stop();
        assert!(!inbox.has_newer() && inbox.has_work());
        inbox.wait(None);
        inbox.aim(targets("Hunt"));
        inbox.aim(targets("Doom"));
        inbox.send(Job::Time(ScreenId::new("a")));
        assert!(inbox.has_newer());
        let work = inbox.wait(None);
        assert_eq!(
            work,
            Work { jobs: vec![Job::Time(ScreenId::new("a"))], targets: Some(targets("Doom")), stop: false }
        );
        assert!(!inbox.has_newer());
    }

    #[test]
    fn waiting_ends_with_work_or_after_a_time() {
        let inbox = Inbox::default();
        assert_eq!(inbox.wait(Some(Duration::from_millis(1))), Work::default());
        std::thread::scope(|scope| {
            let waiting = scope.spawn(|| inbox.wait(None));
            inbox.stop();
            assert!(waiting.join().unwrap().stop);
        });
    }
}
