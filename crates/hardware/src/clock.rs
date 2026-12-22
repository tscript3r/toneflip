//! The real time.

use std::time::{Duration, Instant};
use toneflip_core::hardware::Clock;

pub struct SystemClock(Instant);

impl Default for SystemClock {
    fn default() -> SystemClock {
        SystemClock(Instant::now())
    }
}

impl Clock for SystemClock {
    fn now(&self) -> Duration {
        self.0.elapsed()
    }

    fn pause(&mut self, time: Duration) {
        std::thread::sleep(time);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pause_takes_its_time() {
        let mut clock = SystemClock::default();
        let start = clock.now();
        clock.pause(Duration::from_millis(5));
        assert!(clock.now() - start >= Duration::from_millis(5));
    }
}
