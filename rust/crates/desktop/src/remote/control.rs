//! While the phone controls this computer: two threads, so that nothing the app is busy with holds up
//! the pointer, or the way to stop it. One reads what the phone does and does it, and one watches
//! for a reason to stop.

use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::thread::{Builder, sleep};
use std::time::{Duration, Instant, SystemTime};

use futures_channel::oneshot;
use syncbridge_core::net;

#[cfg(target_os = "linux")]
use super::linux::{self as system, Linux as Computer};
#[cfg(target_os = "macos")]
use super::mac::{self as system, Mac as Computer};
#[cfg(windows)]
use super::windows::{self as system, Windows as Computer};
use super::{Ending, Hand, Remote};

/// How often to look whether Esc is down. Nobody taps a key shorter than this.
const LOOK_EVERY: Duration = Duration::from_millis(10);
/// The rest is only looked at each time it was looked for Esc this often.
const LOOKS: usize = 10;
/// How soon the second Esc has to come.
const TWICE_WITHIN: Duration = Duration::from_secs(1);
/// More than a busy computer would ever be late.
const ASLEEP: Duration = Duration::from_secs(2);

/// A phone in control. It ends when the phone ends it, when `stop` is called, when someone presses
/// Esc twice, and when the screen is locked or goes to sleep. Then everything is let go of.
pub struct Control {
    remote: Arc<Remote<Computer>>,
}

impl Control {
    /// Does what `phone` says from now on. What comes back hears when that's over, with yes if the
    /// guard ended it, and then the phone doesn't know it yet. `None` if it can't be done here, and
    /// then the phone hears that it's over.
    #[cfg(any(target_os = "macos", windows, target_os = "linux"))]
    pub fn start(phone: net::Remote) -> Option<(Self, oneshot::Receiver<bool>)> {
        // The system is asked here, because AppKit wants to be asked on the main thread.
        let hand = Hand::new(system::double_click_time());
        let remote = Arc::new(Remote::new(hand, Computer::new()));
        let (over, is_over) = oneshot::channel();
        // First, so that there's never a phone in control that can't be stopped.
        let watched = remote.clone();
        let watching = Builder::new().name("remote guard".into()).spawn(move || {
            let was_stopped_here = {
                let _ending = Ending(&watched);
                watch(&watched)
            };
            let _ = over.send(was_stopped_here);
        });
        watching.ok()?;
        let told = remote.clone();
        let reading = Builder::new().name("remote reader".into()).spawn(move || {
            let _ending = Ending(&told);
            // Its end always comes, and dropping it at the end of this tells the phone.
            while let Some(input) = phone.next() {
                if !told.take(&input) {
                    break;
                }
            }
        });
        if reading.is_err() {
            remote.stop();
            return None;
        }
        Some((Self { remote }, is_over))
    }

    /// Nothing to control yet.
    #[cfg(not(any(target_os = "macos", windows, target_os = "linux")))]
    pub fn start(_: net::Remote) -> Option<(Self, oneshot::Receiver<bool>)> {
        None
    }

    /// Right now: nothing the phone says counts any more, and everything is let go of a moment
    /// later. This never waits.
    pub fn stop(&self) {
        self.remote.stop();
    }

    /// Whether everything is let go of after `stop`. That takes about 10 milliseconds.
    pub fn has_let_go(&self) -> bool {
        self.remote.has_let_go.load(Ordering::SeqCst)
    }

    /// Where the phone moved the pointer, as a share of its screen from 0 to 1 each way.
    pub fn pointer(&self) -> Option<(f32, f32)> {
        let place = &self.remote.place;
        *place
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Whether the phone wants the spot around the pointer right now. Never after `stop`.
    pub fn shows_spot(&self) -> bool {
        self.remote.shows_spot()
    }

    /// Whether someone pressed Esc twice. Then the phone can't just start again.
    pub fn is_refused(&self) -> bool {
        self.remote.is_refused.load(Ordering::SeqCst)
    }
}

impl Drop for Control {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Stops the remote as soon as there's a reason, and says yes then. No once someone else did.
#[cfg(any(target_os = "macos", windows, target_os = "linux"))]
fn watch(remote: &Remote<Computer>) -> bool {
    let mut guard = Guard::new(system::escape_is_down());
    let mut is_shut = false;
    for look in 0.. {
        if remote.is_stopped() {
            return false;
        }
        if look % LOOKS == 0 {
            is_shut = is_locked() || system::is_asleep();
        }
        let is_down = system::escape_is_down();
        match guard.look(is_down, is_shut, Instant::now(), SystemTime::now()) {
            Some(Reason::Person) => remote.refuse(),
            Some(Reason::Screen) => remote.stop(),
            None => {
                sleep(LOOK_EVERY);
                continue;
            }
        }
        return true;
    }
    false
}

/// Why it stops by itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Reason {
    /// Someone pressed Esc twice, and means it.
    Person,
    /// Nobody can use the screen. That says nothing about later.
    Screen,
}

/// Knows when the phone has to let go.
struct Guard {
    is_down: bool,
    /// When Esc went down for the first time.
    pressed: Option<Instant>,
    /// When it last looked. `Instant` stands still while the computer sleeps, and the clock
    /// doesn't.
    looked: Option<(Instant, SystemTime)>,
}

impl Guard {
    /// Esc may be down from before.
    fn new(is_down: bool) -> Self {
        Self {
            is_down,
            pressed: None,
            looked: None,
        }
    }

    /// `is_shut` says that nobody can use the screen: it's locked, or asleep.
    fn look(
        &mut self,
        is_down: bool,
        is_shut: bool,
        now: Instant,
        clock: SystemTime,
    ) -> Option<Reason> {
        let has_slept = self.looked.replace((now, clock)).is_some_and(|before| {
            let awake = now.duration_since(before.0);
            let passed = clock.duration_since(before.1).unwrap_or_default();
            passed > awake + ASLEEP
        });
        if self.is_second_press(is_down, now) {
            Some(Reason::Person)
        } else {
            (is_shut || has_slept).then_some(Reason::Screen)
        }
    }

    /// Holding it down is one press.
    fn is_second_press(&mut self, is_down: bool, now: Instant) -> bool {
        let is_press = is_down && !self.is_down;
        self.is_down = is_down;
        if !is_press {
            return false;
        }
        let first = self.pressed.replace(now);
        first.is_some_and(|first| now.duration_since(first) <= TWICE_WITHIN)
    }
}

/// Whether the login window or the lock is in front. Nobody controls anything then.
pub fn is_locked() -> bool {
    #[cfg(any(target_os = "macos", windows, target_os = "linux"))]
    return system::is_locked();
    #[cfg(not(any(target_os = "macos", windows, target_os = "linux")))]
    true
}

/// Stands in for a computer that can't be controlled.
#[cfg(not(any(target_os = "macos", windows, target_os = "linux")))]
struct Computer;

#[cfg(not(any(target_os = "macos", windows, target_os = "linux")))]
impl super::System for Computer {
    fn is_allowed(&mut self) -> bool {
        false
    }

    fn pointer(&mut self) -> Option<super::Point> {
        None
    }

    fn screens(&mut self) -> Vec<super::Screen> {
        Vec::new()
    }

    fn post(&mut self, _: super::Event) {}

    fn type_text(&mut self, _: &[u16]) {}

    fn tap(&mut self, _: syncbridge_core::net::TypingKey) {}

    fn set_sound(&mut self, _: super::Sound) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Goes through these looks at Esc, so many milliseconds after the start, and says at which
    /// one it stops.
    fn stops_at(was_down: bool, looks: &[(u64, bool)]) -> Option<u64> {
        let (start, clock) = (Instant::now(), SystemTime::now());
        let mut guard = Guard::new(was_down);
        let stopped = looks.iter().find(|(after, is_down)| {
            let after = Duration::from_millis(*after);
            let stopped = guard.look(*is_down, false, start + after, clock + after);
            stopped == Some(Reason::Person)
        });
        stopped.map(|(after, _)| *after)
    }

    #[test]
    fn esc_twice_within_a_second_stops_it() {
        let twice = [(0, true), (80, false), (500, true)];
        assert_eq!(stops_at(false, &twice), Some(500));
        // Once, or held down.
        assert_eq!(
            stops_at(false, &[(0, true), (80, false), (900, false)]),
            None
        );
        assert_eq!(
            stops_at(false, &[(0, true), (400, true), (800, true)]),
            None
        );
        // Too slow, and then quick enough.
        let slow = [
            (0, true),
            (80, false),
            (1200, true),
            (1300, false),
            (1900, true),
        ];
        assert_eq!(stops_at(false, &slow), Some(1900));
        // It was down when the phone took over, so that press isn't about this.
        let before = [(0, true), (80, false), (300, true)];
        assert_eq!(stops_at(true, &before), None);
    }

    #[test]
    fn a_screen_nobody_can_use_stops_it() {
        let (now, clock) = (Instant::now(), SystemTime::now());
        let mut guard = Guard::new(false);
        assert_eq!(guard.look(false, false, now, clock), None);
        // Nobody chose that, so it isn't a no.
        assert_eq!(guard.look(false, true, now, clock), Some(Reason::Screen));
    }

    #[test]
    fn waking_up_stops_it() {
        let (now, clock) = (Instant::now(), SystemTime::now());
        let moment = Duration::from_millis(10);
        let mut guard = Guard::new(false);
        let mut look = |now, clock| guard.look(false, false, now, clock);
        assert_eq!(look(now, clock), None);
        assert_eq!(look(now + moment, clock + moment), None);
        // The clock went on for a minute, and nothing here did. A clock set back means nothing.
        let later = clock + Duration::from_secs(60);
        assert_eq!(look(now + moment * 2, later), Some(Reason::Screen));
        assert_eq!(look(now + moment * 3, clock), None);
    }
}
