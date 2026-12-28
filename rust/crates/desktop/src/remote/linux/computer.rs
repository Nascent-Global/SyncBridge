//! A Linux computer, as the rest of the remote sees it. Which of the three ways in it has is found
//! out on a thread of its own, because one of them waits for the person to answer the desktop's
//! question. Until a way is open the phone isn't heard, as on a Mac without its permission. None
//! of this ran on Linux.

use std::sync::OnceLock;
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::thread::Builder;
use std::time::{Duration, Instant};

use super::super::{Ended, Event, Point, Screen, Sound, System, TypingKey};
use super::portal::{Ask, Portal, Shut};
use super::wlroots::Wlroots;
use super::x11::{Eyes, X11};
use super::{Named, Session, Way, lock};

/// How long the answer about the lock is good for.
const LOOK_AGAIN: Duration = Duration::from_millis(100);
/// How long after the desktop shut its door it's still open whether the lock did that. A desktop
/// that shuts the door because the screen is locked may say so a moment before the lock shows.
const LOCK_SHOWS_WITHIN: Duration = Duration::from_millis(500);

/// A way in that's open.
enum Open {
    X11(X11),
    Wlroots(Wlroots),
    Portal(Portal),
}

enum Door {
    /// Still being opened, and this hears how that went.
    Opening(Receiver<Result<Open, Shut>>),
    Open(Open),
    Shut(Shut),
}

/// One thread at a time has it.
pub(in crate::remote) struct Linux {
    door: Door,
    /// Takes the desktop's question back if nobody waits for the answer any more.
    ask: Ask,
    locked: Option<(bool, Instant)>,
}

impl Linux {
    /// It never waits: the way in is opened elsewhere.
    pub fn new() -> Self {
        let ask = Ask::default();
        let (opened, hears) = channel();
        let asking = ask.clone();
        let opening = Builder::new().name("remote door".into()).spawn(move || {
            // Nobody may be listening any more. Then what was opened is shut again right here.
            let _ = opened.send(open(&asking));
        });
        let door = match opening {
            Ok(_) => Door::Opening(hears),
            Err(_) => Door::Shut(Shut::NoDoor),
        };
        Self {
            door,
            ask,
            locked: None,
        }
    }

    /// The way in, once it's open and for as long as it works.
    fn way(&mut self) -> Option<&mut Open> {
        let opened = match &self.door {
            Door::Opening(hears) => match hears.try_recv() {
                Ok(Ok(open)) => Some(Door::Open(open)),
                Ok(Err(shut)) => Some(Door::Shut(shut)),
                Err(TryRecvError::Disconnected) => Some(Door::Shut(Shut::NoDoor)),
                Err(TryRecvError::Empty) => None,
            },
            _ => None,
        };
        if let Some(door) = opened {
            self.door = door;
        }
        match &mut self.door {
            Door::Open(open) => (!open.is_broken()).then_some(open),
            _ => None,
        }
    }
}

impl Drop for Linux {
    fn drop(&mut self) {
        self.ask.withdraw();
    }
}

impl Open {
    fn is_broken(&mut self) -> bool {
        match self {
            Open::X11(desktop) => desktop.is_broken(),
            Open::Wlroots(devices) => devices.is_broken(),
            Open::Portal(portal) => portal.is_broken() || portal.shut_there_since().is_some(),
        }
    }

    /// Why it can't go on, if it can't. `None` also while that isn't clear yet.
    fn ended(&mut self) -> Option<Ended> {
        if let Open::Portal(portal) = self
            && let Some(since) = portal.shut_there_since()
        {
            // The desktop shut the door. If the screen is locked, the lock did that, and it's
            // nobody's no. Otherwise someone at the computer ended it there.
            return if lock::is_locked() {
                Some(Ended::NoWayIn)
            } else if since.elapsed() >= LOCK_SHOWS_WITHIN {
                Some(Ended::ByPerson)
            } else {
                None
            };
        }
        self.is_broken().then_some(Ended::NoWayIn)
    }

    fn post(&mut self, event: Event) {
        match self {
            Open::X11(desktop) => desktop.post(event),
            Open::Wlroots(devices) => devices.post(event),
            Open::Portal(portal) => portal.post(event),
        }
    }

    fn key(&mut self, key: Named, is_down: bool) {
        match self {
            Open::X11(desktop) => desktop.key(key, is_down),
            Open::Wlroots(devices) => devices.key(key, is_down),
            Open::Portal(portal) => portal.key(key, is_down),
        }
    }

    fn type_text(&mut self, text: &[char]) {
        match self {
            Open::X11(desktop) => desktop.type_text(text),
            Open::Wlroots(devices) => devices.type_text(text),
            Open::Portal(portal) => portal.type_text(text),
        }
    }
}

/// Finds the way in that this desktop has, and opens it. With the portal this waits for the
/// person.
fn open(ask: &Ask) -> Result<Open, Shut> {
    let mut session = Session::here();
    // What a Wayland desktop offers is only known once it was asked.
    let devices = session.has_wayland.then(Wlroots::open).flatten();
    session.makes_up_devices = devices.is_some();
    match (session.way(), devices) {
        (Some(Way::Wlroots), Some(devices)) => Ok(Open::Wlroots(devices)),
        (Some(Way::Portal), _) => Portal::open(ask).map(Open::Portal),
        (Some(Way::X11), _) => X11::open().map(Open::X11).ok_or(Shut::NoDoor),
        _ => Err(Shut::NoDoor),
    }
}

impl System for Linux {
    /// Not before a way in is open, and never while the screen is locked.
    fn is_allowed(&mut self) -> bool {
        self.way().is_some() && !remembered(&mut self.locked, LOOK_AGAIN, lock::is_locked)
    }

    /// Only X11 says where the pointer is.
    fn knows_the_place(&mut self) -> bool {
        matches!(self.way(), Some(Open::X11(_)))
    }

    /// A no to the desktop's question, and shutting the door at the desktop, are someone's no.
    /// A desktop without a way in, and a way in that's gone, are only the end. While the way in
    /// is still being opened, which is while the desktop's question is on the screen, nothing
    /// is over.
    fn ended(&mut self) -> Option<Ended> {
        self.way();
        match &mut self.door {
            Door::Opening(_) => None,
            Door::Shut(Shut::PersonSaidNo) => Some(Ended::ByPerson),
            Door::Shut(Shut::NoDoor) => Some(Ended::NoWayIn),
            Door::Open(open) => open.ended(),
        }
    }

    fn pointer(&mut self) -> Option<Point> {
        match self.way()? {
            Open::X11(desktop) => desktop.pointer(),
            _ => None,
        }
    }

    fn screens(&mut self) -> Vec<Screen> {
        match self.way() {
            Some(Open::X11(desktop)) => desktop.screens(),
            _ => Vec::new(),
        }
    }

    fn post(&mut self, event: Event) {
        if let Some(way) = self.way() {
            way.post(event);
        }
    }

    /// Each way has its own idea of a letter, and none of them holds a key with it.
    fn type_text(&mut self, text: &[u16]) {
        let letters: Vec<char> = char::decode_utf16(text.iter().copied())
            .filter_map(Result::ok)
            .collect();
        if let Some(way) = self.way() {
            way.type_text(&letters);
        }
    }

    fn tap(&mut self, key: TypingKey) {
        if let Some(way) = self.way() {
            for is_down in [true, false] {
                way.key(Named::Typing(key), is_down);
            }
        }
    }

    /// Linux's volume isn't set from here yet. The phone is never told how loud this computer
    /// is, so it has no slider and doesn't ask. The keys for louder, softer and mute are media
    /// keys, and those work.
    fn set_sound(&mut self, _: Sound) {}
}

/// The last answer if it's still good, and otherwise a new one.
fn remembered(
    last: &mut Option<(bool, Instant)>,
    good_for: Duration,
    ask: impl FnOnce() -> bool,
) -> bool {
    match *last {
        Some((answer, when)) if when.elapsed() < good_for => answer,
        _ => {
            let answer = ask();
            *last = Some((answer, Instant::now()));
            answer
        }
    }
}

/// The way in that this desktop has, without opening it. The desktop is asked once what it
/// offers, which takes a moment the first time.
pub(in crate::remote) fn way_here() -> Option<Way> {
    static WAY: OnceLock<Option<Way>> = OnceLock::new();
    *WAY.get_or_init(|| {
        let mut session = Session::here();
        session.makes_up_devices = session.has_wayland && Wlroots::offers();
        session.way()
    })
}

/// Linux desktops count a second click as a double click themselves, so nothing here depends on
/// this. It's what most of them count by.
pub(in crate::remote) fn double_click_time() -> Duration {
    Duration::from_millis(400)
}

/// Only an X11 desktop lets a program see a key that's meant for another one. On Wayland nobody
/// can, so there Esc doesn't end the remote: the desktop's own way to shut the door does, where
/// it has one, and SyncBridge's switch.
pub(in crate::remote) fn escape_is_down() -> bool {
    static EYES: OnceLock<Option<Eyes>> = OnceLock::new();
    let eyes = EYES.get_or_init(|| {
        let is_x11 = way_here() == Some(Way::X11);
        is_x11.then(Eyes::open).flatten()
    });
    eyes.as_ref().is_some_and(Eyes::escape_is_down)
}

/// The guard notices by the clock that the computer slept. Nothing else is asked.
pub(in crate::remote) fn is_asleep() -> bool {
    false
}

pub(in crate::remote) fn is_locked() -> bool {
    lock::is_locked()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Without a desktop, as in the tests on a Mac, no way opens, and the phone isn't heard.
    #[test]
    fn nothing_happens_without_a_way_in() {
        let mut computer = Linux {
            door: Door::Shut(Shut::NoDoor),
            ask: Ask::default(),
            locked: Some((false, Instant::now())),
        };
        assert!(!computer.is_allowed());
        assert!(!computer.knows_the_place());
        // The phone hears that it's over, and nobody said no.
        assert_eq!(computer.ended(), Some(Ended::NoWayIn));
        assert_eq!(computer.pointer(), None);
        assert!(computer.screens().is_empty());
        // None of these has anywhere to go, and none of them minds.
        computer.post(Event::Scroll { x: 0, y: 3 });
        computer.type_text(&[0x61]);
        computer.tap(TypingKey::Enter);
    }

    #[test]
    fn a_no_to_the_desktops_question_ends_it() {
        let (says, hears) = channel();
        let mut computer = Linux {
            door: Door::Opening(hears),
            ask: Ask::default(),
            locked: Some((false, Instant::now())),
        };
        // Still asking: the phone isn't heard, and nothing is over.
        assert!(!computer.is_allowed());
        assert_eq!(computer.ended(), None);
        says.send(Err(Shut::PersonSaidNo)).unwrap();
        assert_eq!(computer.ended(), Some(Ended::ByPerson));
        assert!(!computer.is_allowed());

        // Whoever opens it gave up without a word. That's nobody's no.
        let (says, hears) = channel::<Result<Open, Shut>>();
        let mut computer = Linux {
            door: Door::Opening(hears),
            ask: Ask::default(),
            locked: None,
        };
        drop(says);
        assert_eq!(computer.ended(), Some(Ended::NoWayIn));
        assert!(matches!(computer.door, Door::Shut(Shut::NoDoor)));
    }

    /// Waits for the way in, as long as a person may take to answer the desktop's question.
    fn opened() -> Linux {
        let mut computer = Linux::new();
        let until = Instant::now() + Duration::from_secs(120);
        while !computer.is_allowed() && computer.ended().is_none() && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(50));
        }
        println!("the way in here: {:?}", way_here());
        assert!(computer.is_allowed(), "no way in: {:?}", computer.ended());
        computer
    }

    /// The three below are for a real Linux desktop, one at a time and with someone looking:
    /// `cargo test -p syncbridge-desktop on_a_real_desktop -- --ignored --nocapture --test-threads 1`.
    /// This one moves the pointer in a square, 200 points a side, and ends where it began.
    #[test]
    #[ignore = "moves the real pointer"]
    fn on_a_real_desktop_the_pointer_goes_round_a_square() {
        use crate::remote::{Act, Hand};
        let mut computer = opened();
        let mut hand = Hand::new(double_click_time());
        println!("starts at {:?}", computer.pointer());
        for (x, y) in [(10., 0.), (0., 10.), (-10., 0.), (0., -10.)] {
            for _ in 0..20 {
                hand.act(Act::Move(Point { x, y }), Instant::now(), &mut computer);
                std::thread::sleep(Duration::from_millis(10));
            }
            println!("a side later at {:?}", computer.pointer());
        }
        assert_eq!(computer.ended(), None);
    }

    /// Scrolls down and back up, turns the sound off and on again, and presses the arrow to the
    /// right and the one to the left.
    #[test]
    #[ignore = "scrolls and presses keys on the real desktop"]
    fn on_a_real_desktop_the_wheel_and_the_keys_work() {
        use crate::remote::{Key, MediaKey};
        let mut computer = opened();
        for y in [-120, 120] {
            computer.post(Event::Scroll { x: 0, y });
            std::thread::sleep(Duration::from_millis(300));
        }
        for _ in 0..2 {
            for is_down in [true, false] {
                let key = MediaKey::Mute;
                computer.post(Event::Media { key, is_down });
            }
            std::thread::sleep(Duration::from_millis(500));
        }
        for key in [Key::Next, Key::Back] {
            for is_down in [true, false] {
                computer.post(Event::Key { key, is_down });
            }
        }
        std::thread::sleep(Duration::from_millis(200));
        assert_eq!(computer.ended(), None);
    }

    /// Types a line into whatever has the keyboard, three seconds after it's ready, and rubs
    /// out its last letter. It doesn't press Enter.
    #[test]
    #[ignore = "types into whatever has the keyboard"]
    fn on_a_real_desktop_text_is_typed() {
        let mut computer = opened();
        std::thread::sleep(Duration::from_secs(3));
        let text: Vec<u16> = "SyncBridge: Zoë’s 📷, grüß dich, žluťoučký, привет!?"
            .encode_utf16()
            .collect();
        for piece in crate::remote::in_pieces(&String::from_utf16(&text).unwrap()) {
            computer.type_text(&piece);
        }
        computer.tap(TypingKey::Backspace);
        std::thread::sleep(Duration::from_millis(500));
        assert_eq!(computer.ended(), None);
    }

    #[test]
    fn what_the_guard_asks_is_there() {
        let _: fn() -> Duration = double_click_time;
        let _: fn() -> bool = escape_is_down;
        let _: fn() -> bool = is_asleep;
        let _: fn() -> bool = is_locked;
        let _: fn() -> Option<Way> = way_here;
    }
}
