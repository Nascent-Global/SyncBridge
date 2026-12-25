//! Notices when this computer moved to another network, or woke up.

use std::net::IpAddr;
use std::time::{Duration, Instant, SystemTime};

use syncbridge_core::net::local_address;

const CHECK_EVERY: Duration = Duration::from_secs(2);
/// More than a busy computer would ever be late.
const ASLEEP: Duration = Duration::from_secs(10);

pub struct Surroundings {
    checked: Instant,
    /// The same moment on the clock. `Instant` stands still while the computer sleeps, and the
    /// clock doesn't, so the difference shows how long it slept.
    clock: SystemTime,
    address: Option<IpAddr>,
}

impl Surroundings {
    pub fn now() -> Self {
        Self {
            checked: Instant::now(),
            clock: SystemTime::now(),
            address: local_address().ok(),
        }
    }

    /// Returns whether something changed since last time. Cheap enough to call all the time.
    pub fn have_changed(&mut self) -> bool {
        let awake = self.checked.elapsed();
        if awake < CHECK_EVERY {
            return false;
        }
        let passed = self.clock.elapsed().unwrap_or_default();
        let before = std::mem::replace(self, Self::now());
        passed > awake + ASLEEP || before.address != self.address
    }
}
