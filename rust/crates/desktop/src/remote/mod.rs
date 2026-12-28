//! The phone as this computer's trackpad, slide clicker and keyboard: moving the pointer, its two
//! buttons, scrolling, the two keys that turn slides, and typing text with Enter and Backspace.
//! Also the keys for what's playing, how loud this computer is, and the spot around its pointer.
//! There's no Cmd, Ctrl or shortcut: the engine has no way to say one.
//!
//! What to do is decided here, and `mac.rs` tells macOS. That happens on a thread of its own
//! (`control.rs`), so nobody waits for it. What the phone says is checked here too: a number can be
//! anything.
//!
//! macOS only lets SyncBridge do this with the Accessibility permission (`permissions/`). Without
//! it nothing happens, and what's held is still let go. Windows asks nobody, and `windows.rs`
//! tells it. Linux has three ways in, one for each kind of desktop (`linux.rs`). Two of them ask
//! nobody, and with the third the desktop asks the person itself.

// What decides is the same everywhere, but only these three have something to tell.
#![cfg_attr(
    not(any(target_os = "macos", windows, target_os = "linux")),
    allow(dead_code)
)]

mod control;
// What's there of it can be tried anywhere, so it's built for the tests elsewhere too.
#[cfg(any(target_os = "linux", test))]
mod linux;
#[cfg(target_os = "macos")]
mod mac;
#[cfg(target_os = "macos")]
pub mod sound;
// Built for the tests elsewhere too: see `crate::windows`.
#[cfg(any(windows, test))]
mod windows;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use syncbridge_core::net::{
    MediaKey, RemoteButton as Button, RemoteInput, RemoteKey as Key, TypingKey,
};

pub use control::{Control, is_locked};

/// Whether a phone can control this kind of computer at all.
pub const WORKS_HERE: bool = cfg!(any(target_os = "macos", windows, target_os = "linux"));

/// What to say where there's no remote. It's not shown as something that does nothing.
pub const NOT_HERE: &str = "The remote doesn’t work on this kind of computer yet";

/// Who has to allow the remote, besides the person who switches it on here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Asks {
    /// macOS, with its Accessibility permission.
    System,
    /// Windows, and Linux on X11 and on the desktops built on wlroots.
    Nobody,
    /// GNOME and KDE under Wayland: the desktop asks the person itself, the first time.
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    Desktop,
}

/// Who asks on this computer. On Linux the desktop is asked what it offers, once.
pub fn asks() -> Asks {
    #[cfg(target_os = "linux")]
    if linux::way_here() == Some(linux::Way::Portal) {
        return Asks::Desktop;
    }
    if cfg!(target_os = "macos") {
        Asks::System
    } else {
        Asks::Nobody
    }
}

/// Whether pressing Esc twice ends the remote here. No Wayland desktop lets a program see a key
/// that's meant for another one, so there it doesn't.
pub fn esc_stops() -> bool {
    #[cfg(target_os = "linux")]
    return linux::way_here() == Some(linux::Way::X11);
    #[cfg(not(target_os = "linux"))]
    true
}

/// How far the pointer goes for each point that the finger does. A finger has about 250 points of a
/// phone's glass to move on comfortably, and a laptop's screen is about 1,500 wide: like this, three
/// swipes cross it, and a click on something small is still easy. Everyone gets the same for now.
const SPEED: f32 = 2.;

/// A place, or a way to go, in points. Down is more.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Point {
    x: f64,
    y: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Screen {
    from: Point,
    width: f64,
    height: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Act {
    Move(Point),
    Button(Button, bool),
    Scroll(Point),
    Key(Key, bool),
    /// A key for what's playing or for how loud it is. It can be held, like the keyboard's own.
    Media(MediaKey, bool),
    LetGo,
}

/// How loud the computer plays. Nothing of it is ever held down, so it isn't an `Act`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Sound {
    /// From 0 to 100.
    Level(u8),
    Muted(bool),
}

/// What the phone typed. Nothing of it is ever held down, so it isn't an `Act`.
#[derive(Clone, Copy)]
enum Typed<'a> {
    Text(&'a str),
    /// Pressed and let go this many times.
    Key(TypingKey, u16),
}

/// The pointer's and the slides' part of what the phone says. `None` for typing.
fn act_for(input: &RemoteInput) -> Option<Act> {
    Some(match *input {
        RemoteInput::Move { dx, dy } => Act::Move(sane(dx * SPEED, dy * SPEED)),
        // As if what's on the screen were a paper under the fingers: it goes the way they go.
        RemoteInput::Scroll { dx, dy } => Act::Scroll(sane(dx, dy)),
        RemoteInput::Button { button, is_down } => Act::Button(button, is_down),
        RemoteInput::Key { key, is_down } => Act::Key(key, is_down),
        RemoteInput::Media { key, is_down } => Act::Media(key, is_down),
        RemoteInput::Text(_) | RemoteInput::Typing { .. } => return None,
        // `Remote::take` does these itself: nothing of them is held, and the spot isn't the
        // system's business.
        RemoteInput::Spot { .. } | RemoteInput::Volume { .. } | RemoteInput::Mute { .. } => {
            return None;
        }
    })
}

/// What the phone says about how loud it should be. A level can be any number.
fn sound_for(input: &RemoteInput) -> Option<Sound> {
    match *input {
        RemoteInput::Volume { level } => Some(Sound::Level(level.min(100))),
        RemoteInput::Mute { is_muted } => Some(Sound::Muted(is_muted)),
        _ => None,
    }
}

/// The most that goes to the system in one piece of text, in the units it counts in. Some apps
/// drop what's longer.
const PIECE: usize = 20;

/// Text as the system takes it, in pieces that never cut a letter in two.
fn in_pieces(text: &str) -> Vec<Vec<u16>> {
    let mut pieces: Vec<Vec<u16>> = Vec::new();
    let mut units = [0; 2];
    for letter in text.chars() {
        let letter = letter.encode_utf16(&mut units);
        match pieces.last_mut() {
            Some(piece) if piece.len() + letter.len() <= PIECE => piece.extend_from_slice(letter),
            _ => pieces.push(letter.to_vec()),
        }
    }
    pieces
}

/// Does what the phone says, until it's stopped. Several threads have it: what's said is done by the
/// one that hears it, and any of them can stop it. There's no queue in here: what waits, waits in
/// the engine, which adds up movements and never keeps many.
struct Remote<S> {
    hand: Mutex<(Hand, S)>,
    is_stopped: AtomicBool,
    /// Someone at this computer said stop.
    is_refused: AtomicBool,
    has_let_go: AtomicBool,
    /// Where the pointer is on its screen, for the drawing of it. It has a lock of its own, so that
    /// drawing never holds up the pointer.
    place: Mutex<Option<(f32, f32)>>,
    /// The phone wants the spot around the pointer. Whoever draws it looks here.
    wants_spot: AtomicBool,
}

impl<S: System> Remote<S> {
    fn new(hand: Hand, system: S) -> Self {
        Self {
            hand: Mutex::new((hand, system)),
            is_stopped: AtomicBool::new(false),
            is_refused: AtomicBool::new(false),
            has_let_go: AtomicBool::new(false),
            place: Mutex::new(None),
            wants_spot: AtomicBool::new(false),
        }
    }

    /// False once it's stopped, and then nothing happens.
    fn act(&self, act: Act) -> bool {
        // After a panic, what's held is still known.
        let mut locked = self.hand.lock().unwrap_or_else(PoisonError::into_inner);
        // Only now: it may have been stopped while this waited for the lock.
        if self.is_stopped() {
            return false;
        }
        let (hand, system) = &mut *locked;
        hand.act(act, Instant::now(), system);
        if matches!(act, Act::Move(_)) {
            *self.place.lock().unwrap_or_else(PoisonError::into_inner) = hand.place;
        }
        self.goes_on(locked)
    }

    /// No if the system can't go on. If someone at the computer ended it there, that counts like
    /// Esc twice: the phone can't just start again. If the way in is gone, it's only over.
    fn goes_on(&self, mut locked: MutexGuard<'_, (Hand, S)>) -> bool {
        let ended = locked.1.ended();
        drop(locked);
        match ended {
            Some(Ended::ByPerson) => self.refuse(),
            Some(Ended::NoWayIn) => self.stop(),
            None => return true,
        }
        false
    }

    /// Does what the phone said, whatever it was. False once it's stopped.
    fn take(&self, input: &RemoteInput) -> bool {
        match input {
            RemoteInput::Text(text) => self.type_out(Typed::Text(text.as_str())),
            RemoteInput::Typing { key, times } => self.type_out(Typed::Key(*key, *times)),
            RemoteInput::Spot { is_on } => self.want_spot(*is_on),
            other => match sound_for(other) {
                Some(sound) => self.set_sound(sound),
                None => act_for(other).is_none_or(|act| self.act(act)),
            },
        }
    }

    /// The spot goes on or off. False once it's stopped, and then it stays off.
    fn want_spot(&self, is_on: bool) -> bool {
        // Behind the same lock as everything else, so it can't go on after the end.
        let _locked = self.hand.lock().unwrap_or_else(PoisonError::into_inner);
        if self.is_stopped() {
            return false;
        }
        self.wants_spot.store(is_on, Ordering::SeqCst);
        true
    }

    /// Whether to draw the spot right now. Never once it's stopped.
    fn shows_spot(&self) -> bool {
        self.wants_spot.load(Ordering::SeqCst) && !self.is_stopped()
    }

    /// Makes the computer louder, quieter or silent. False once it's stopped. Like everything
    /// that starts something, it needs the permission, though the system would do it without.
    fn set_sound(&self, sound: Sound) -> bool {
        let mut locked = self.hand.lock().unwrap_or_else(PoisonError::into_inner);
        if self.is_stopped() {
            return false;
        }
        let (_, system) = &mut *locked;
        if system.is_allowed() {
            system.set_sound(sound);
        }
        self.goes_on(locked)
    }

    /// Types it where the computer is typing. False once it's stopped, and then nothing is typed.
    /// Like everything that starts something, it needs the permission.
    fn type_out(&self, typed: Typed<'_>) -> bool {
        let mut locked = self.hand.lock().unwrap_or_else(PoisonError::into_inner);
        if self.is_stopped() {
            return false;
        }
        let (_, system) = &mut *locked;
        if system.is_allowed() {
            match typed {
                Typed::Text(text) => {
                    for piece in in_pieces(text) {
                        system.type_text(&piece);
                    }
                }
                Typed::Key(key, times) => {
                    for _ in 0..times {
                        system.tap(key);
                    }
                }
            }
        }
        self.goes_on(locked)
    }

    /// From now on nothing is done any more. It never waits. Letting go of what's held follows in
    /// a moment, on another thread: see `Ending`.
    fn stop(&self) {
        self.is_stopped.store(true, Ordering::SeqCst);
        self.wants_spot.store(false, Ordering::SeqCst);
    }

    /// The same, because someone at this computer wants it to stay that way.
    fn refuse(&self) {
        self.is_refused.store(true, Ordering::SeqCst);
        self.stop();
    }

    fn is_stopped(&self) -> bool {
        self.is_stopped.load(Ordering::SeqCst)
    }

    /// Stops it and lets go of every button and key. It does no harm at any time, also twice.
    fn let_go(&self) {
        self.stop();
        let mut locked = self.hand.lock().unwrap_or_else(PoisonError::into_inner);
        let (hand, system) = &mut *locked;
        hand.act(Act::LetGo, Instant::now(), system);
        self.has_let_go.store(true, Ordering::SeqCst);
    }
}

/// Each thread that has to do with a remote has one of these. Whichever way the thread ends, also
/// with a panic, everything is let go of, and the others stop too.
struct Ending<'a, S: System>(&'a Remote<S>);

impl<S: System> Drop for Ending<'_, S> {
    fn drop(&mut self) {
        self.0.let_go();
    }
}

/// The phone can say anything. Nobody moves further than this at once, on any screen.
fn sane(dx: f32, dy: f32) -> Point {
    const FARTHEST: f64 = 10_000.;
    let sane = |by: f32| match f64::from(by) {
        by if by.is_finite() => by.clamp(-FARTHEST, FARTHEST),
        _ => 0.,
    };
    Point {
        x: sane(dx),
        y: sane(dy),
    }
}

/// Why a system can't go on. Only Linux ever says so.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ended {
    /// Someone at the computer ended it through the desktop itself, or said no when it asked.
    ByPerson,
    /// The desktop has no way in for this, or the one it had is gone.
    NoWayIn,
}

/// What the system is told.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Event {
    /// `held` makes it a drag. A system that doesn't say where its pointer is goes by `by`, and
    /// `to` means nothing there.
    Move {
        to: Point,
        by: Point,
        held: Option<Button>,
    },
    /// `clicks` is 2 for the second one of a double click. A system that doesn't say where its
    /// pointer is clicks where that is, and counts double clicks by itself.
    Button {
        button: Button,
        is_down: bool,
        at: Point,
        clicks: i64,
    },
    /// Whole pixels, because that's what there is.
    Scroll {
        x: i32,
        y: i32,
    },
    Key {
        key: Key,
        is_down: bool,
    },
    Media {
        key: MediaKey,
        is_down: bool,
    },
}

/// The computer, or something like it in a test.
trait System {
    /// Whether it lets this app do anything.
    fn is_allowed(&mut self) -> bool;
    /// Whether it says where its pointer and its screens are. A Wayland desktop tells no program
    /// that. Then the pointer is only told how far to go, the desktop keeps it on its screens, and
    /// nothing here knows or draws where it is.
    fn knows_the_place(&mut self) -> bool {
        true
    }
    /// Whether it can't go on, and why. Then the phone hears that it's over, and nothing looks
    /// as if the phone were in control while nothing happens.
    fn ended(&mut self) -> Option<Ended> {
        None
    }
    fn pointer(&mut self) -> Option<Point>;
    fn screens(&mut self) -> Vec<Screen>;
    fn post(&mut self, event: Event);
    /// Text for wherever the computer is typing, in the units the system counts in. No key is held
    /// with it, also not one that someone holds on the real keyboard.
    fn type_text(&mut self, text: &[u16]);
    /// Presses the key and lets it go.
    fn tap(&mut self, key: TypingKey);
    /// How loud it plays from now on, or whether at all.
    fn set_sound(&mut self, sound: Sound);
}

/// How long the place this put the pointer at counts for more than what the system says. A moment
/// after moving it, the system can still name the place before, and that step would be lost.
const FRESH: Duration = Duration::from_millis(100);
/// How far apart the two clicks of a double click can be.
const SAME_PLACE: f64 = 5.;

/// What's held, and where the pointer is.
struct Hand {
    /// How soon a click has to come after another one to count as a double click.
    again: Duration,
    /// The buttons that are down, with their number of clicks.
    buttons: Vec<(Button, i64)>,
    keys: Vec<Key>,
    media: Vec<MediaKey>,
    /// Where this last put the pointer.
    moved: Option<(Point, Instant)>,
    /// The last time a button went down.
    clicked: Option<Click>,
    /// The same place as a share of its screen, from 0 to 1 each way.
    place: Option<(f32, f32)>,
    /// Less than a pixel that's left from scrolling.
    rest: Point,
}

#[derive(Clone, Copy)]
struct Click {
    button: Button,
    at: Point,
    when: Instant,
    count: i64,
}

impl Hand {
    fn new(again: Duration) -> Self {
        Self {
            again,
            buttons: Vec::new(),
            keys: Vec::new(),
            media: Vec::new(),
            moved: None,
            clicked: None,
            place: None,
            rest: Point::default(),
        }
    }

    fn act(&mut self, act: Act, now: Instant, system: &mut impl System) {
        // Whatever starts something needs the permission. Letting go never does.
        let starts = !matches!(
            act,
            Act::Button(_, false) | Act::Key(_, false) | Act::Media(_, false) | Act::LetGo
        );
        if starts && !system.is_allowed() {
            return;
        }
        match act {
            Act::Move(by) => self.go(by, now, system),
            Act::Button(button, true) => self.press(button, now, system),
            Act::Button(button, false) => self.release(button, now, system),
            Act::Scroll(by) => self.scroll(by, system),
            Act::Key(key, true) => {
                if !self.keys.contains(&key) {
                    self.keys.push(key);
                    system.post(Event::Key { key, is_down: true });
                }
            }
            Act::Key(key, false) => self.release_key(key, system),
            Act::Media(key, true) => {
                if !self.media.contains(&key) {
                    self.media.push(key);
                    system.post(Event::Media { key, is_down: true });
                }
            }
            Act::Media(key, false) => self.release_media(key, system),
            Act::LetGo => {
                for (button, _) in self.buttons.clone() {
                    self.release(button, now, system);
                }
                for key in self.keys.clone() {
                    self.release_key(key, system);
                }
                for key in self.media.clone() {
                    self.release_media(key, system);
                }
            }
        }
    }

    fn release_media(&mut self, key: MediaKey, system: &mut impl System) {
        if self.media.contains(&key) {
            self.media.retain(|held| *held != key);
            let is_down = false;
            system.post(Event::Media { key, is_down });
        }
    }

    fn go(&mut self, by: Point, now: Instant, system: &mut impl System) {
        if !system.knows_the_place() {
            (self.place, self.moved) = (None, None);
            let (to, held) = (Point::default(), self.held());
            system.post(Event::Move { to, by, held });
            return;
        }
        let Some(from) = self.pointer(now, system) else {
            return;
        };
        let wanted = Point {
            x: from.x + by.x,
            y: from.y + by.y,
        };
        let screens = system.screens();
        let Some(to) = onto_screen(wanted, &screens) else {
            return;
        };
        self.place = share_of_screen(to, &screens);
        self.moved = Some((to, now));
        let held = self.held();
        system.post(Event::Move { to, by, held });
    }

    /// The button that makes a move a drag.
    fn held(&self) -> Option<Button> {
        self.buttons.first().map(|(button, _)| *button)
    }

    fn press(&mut self, button: Button, now: Instant, system: &mut impl System) {
        if self.buttons.iter().any(|(held, _)| *held == button) {
            return;
        }
        let Some(at) = self.pointer(now, system) else {
            return;
        };
        let clicks = clicks(self.clicked, button, at, now, self.again);
        self.clicked = Some(Click {
            button,
            at,
            when: now,
            count: clicks,
        });
        self.buttons.push((button, clicks));
        system.post(Event::Button {
            button,
            is_down: true,
            at,
            clicks,
        });
    }

    fn release(&mut self, button: Button, now: Instant, system: &mut impl System) {
        let Some(index) = self.buttons.iter().position(|(held, _)| *held == button) else {
            return;
        };
        let (_, clicks) = self.buttons.remove(index);
        // Better let go in the wrong place than not at all.
        let pressed = self.clicked.map(|click| click.at);
        let at = self.pointer(now, system).or(pressed).unwrap_or_default();
        system.post(Event::Button {
            button,
            is_down: false,
            at,
            clicks,
        });
    }

    fn release_key(&mut self, key: Key, system: &mut impl System) {
        if self.keys.contains(&key) {
            self.keys.retain(|held| *held != key);
            system.post(Event::Key {
                key,
                is_down: false,
            });
        }
    }

    fn scroll(&mut self, by: Point, system: &mut impl System) {
        let all = Point {
            x: self.rest.x + by.x,
            y: self.rest.y + by.y,
        };
        let (x, y) = (all.x.trunc(), all.y.trunc());
        self.rest = Point {
            x: all.x - x,
            y: all.y - y,
        };
        if x != 0. || y != 0. {
            system.post(Event::Scroll {
                x: x as i32,
                y: y as i32,
            });
        }
    }

    fn pointer(&self, now: Instant, system: &mut impl System) -> Option<Point> {
        if !system.knows_the_place() {
            // Nobody knows, and nobody there wants to be told.
            return Some(Point::default());
        }
        let is_fresh = |(_, when): &(Point, Instant)| now.duration_since(*when) < FRESH;
        let own = self.moved.filter(is_fresh).map(|(place, _)| place);
        own.or_else(|| system.pointer())
    }
}

/// How many clicks this is: one more than the last if it's the same button, soon after and in the
/// same place.
fn clicks(last: Option<Click>, button: Button, at: Point, now: Instant, again: Duration) -> i64 {
    let is_again = |last: &Click| {
        last.button == button
            && now.duration_since(last.when) <= again
            && (last.at.x - at.x).hypot(last.at.y - at.y) <= SAME_PLACE
    };
    last.filter(is_again).map_or(1, |last| last.count + 1)
}

/// The place itself if it's on a screen, and otherwise the nearest one that is. `None` without a
/// screen.
fn onto_screen(wanted: Point, screens: &[Screen]) -> Option<Point> {
    let on = |screen: &Screen| {
        // The far edges belong to the screen beside it.
        let within = |at: f64, from: f64, size: f64| at.min(from + size - 1.).max(from);
        Point {
            x: within(wanted.x, screen.from.x, screen.width),
            y: within(wanted.y, screen.from.y, screen.height),
        }
    };
    let far = |place: &Point| (place.x - wanted.x).hypot(place.y - wanted.y);
    let places = screens.iter().map(on);
    places.min_by(|one, other| far(one).total_cmp(&far(other)))
}

/// How far across its screen and how far down a place is.
fn share_of_screen(place: Point, screens: &[Screen]) -> Option<(f32, f32)> {
    let share = |screen: &Screen| {
        let x = (place.x - screen.from.x) / screen.width;
        let y = (place.y - screen.from.y) / screen.height;
        let is_on = (0. ..1.).contains(&x) && (0. ..1.).contains(&y);
        is_on.then_some((x as f32, y as f32))
    };
    screens.iter().find_map(share)
}

#[cfg(test)]
mod tests {
    use super::*;

    const AGAIN: Duration = Duration::from_millis(500);
    const LAPTOP: Screen = Screen {
        from: Point { x: 0., y: 0. },
        width: 1512.,
        height: 982.,
    };
    /// To the right, and a little lower.
    const BIG: Screen = Screen {
        from: Point { x: 1512., y: 100. },
        width: 2560.,
        height: 1440.,
    };

    struct Pretend {
        is_allowed: bool,
        knows_the_place: bool,
        ended: Option<Ended>,
        pointer: Option<Point>,
        screens: Vec<Screen>,
        told: Vec<Event>,
        /// Text as it came, and the names of keys.
        typed: Vec<String>,
        sounds: Vec<Sound>,
    }

    impl System for Pretend {
        fn is_allowed(&mut self) -> bool {
            self.is_allowed
        }

        fn knows_the_place(&mut self) -> bool {
            self.knows_the_place
        }

        fn ended(&mut self) -> Option<Ended> {
            self.ended
        }

        fn pointer(&mut self) -> Option<Point> {
            self.pointer
        }

        fn screens(&mut self) -> Vec<Screen> {
            self.screens.clone()
        }

        fn post(&mut self, event: Event) {
            self.told.push(event);
        }

        fn type_text(&mut self, text: &[u16]) {
            self.typed.push(String::from_utf16(text).unwrap());
        }

        fn tap(&mut self, key: TypingKey) {
            self.typed.push(format!("{key:?}"));
        }

        fn set_sound(&mut self, sound: Sound) {
            self.sounds.push(sound);
        }
    }

    fn at(x: f64, y: f64) -> Point {
        Point { x, y }
    }

    fn start() -> (Hand, Pretend, Instant) {
        let system = Pretend {
            is_allowed: true,
            knows_the_place: true,
            ended: None,
            pointer: Some(at(100., 100.)),
            screens: vec![LAPTOP, BIG],
            told: Vec::new(),
            typed: Vec::new(),
            sounds: Vec::new(),
        };
        (Hand::new(AGAIN), system, Instant::now())
    }

    fn button(button: Button, is_down: bool, place: Point, clicks: i64) -> Event {
        Event::Button {
            button,
            is_down,
            at: place,
            clicks,
        }
    }

    #[test]
    fn the_pointer_stays_on_the_screens() {
        let on = |x, y| onto_screen(at(x, y), &[LAPTOP, BIG]).unwrap();
        assert_eq!(on(700., 500.), at(700., 500.));
        assert_eq!(on(-50., -3.), at(0., 0.));
        // Over to the other screen, and to its far corner.
        assert_eq!(on(1600., 500.), at(1600., 500.));
        assert_eq!(on(9000., 9000.), at(4071., 1539.));
        // Under the laptop's screen there's nothing.
        assert_eq!(on(300., 1200.), at(300., 981.));
        // Above the other screen, so the nearest place is on one of them.
        assert_eq!(on(2000., 20.), at(2000., 100.));
        assert_eq!(onto_screen(at(5., 5.), &[]), None);
    }

    #[test]
    fn the_drawing_knows_where_the_pointer_is() {
        let share = |x, y| share_of_screen(at(x, y), &[LAPTOP, BIG]);
        assert_eq!(share(756., 491.), Some((0.5, 0.5)));
        assert_eq!(share(0., 0.), Some((0., 0.)));
        // On the other screen it's a share of that one.
        assert_eq!(share(1512. + 640., 100. + 1080.), Some((0.25, 0.75)));
        assert_eq!(share(300., 1200.), None);
    }

    #[test]
    fn small_steps_add_up_before_the_system_catches_up() {
        let (mut hand, mut system, now) = start();
        // The system still says 100, 100 all the time.
        for step in 0..3 {
            let now = now + Duration::from_millis(step * 8);
            hand.act(Act::Move(at(10.5, 0.)), now, &mut system);
        }
        let last = system.told.last().copied();
        let (to, by, held) = (at(131.5, 100.), at(10.5, 0.), None);
        assert_eq!(last, Some(Event::Move { to, by, held }));

        // A while later someone moved it with the real trackpad.
        system.pointer = Some(at(400., 400.));
        let later = now + Duration::from_secs(2);
        hand.act(Act::Move(at(10.5, 0.)), later, &mut system);
        let to = at(410.5, 400.);
        assert_eq!(system.told.last(), Some(&Event::Move { to, by, held }));
    }

    #[test]
    fn moving_with_a_button_held_drags() {
        let (mut hand, mut system, now) = start();
        hand.act(Act::Button(Button::Right, true), now, &mut system);
        hand.act(Act::Move(at(5., 5.)), now, &mut system);
        hand.act(Act::Button(Button::Right, false), now, &mut system);
        hand.act(Act::Move(at(5., 5.)), now, &mut system);
        let going = |to, held| Event::Move {
            to,
            by: at(5., 5.),
            held,
        };
        assert_eq!(
            system.told,
            [
                button(Button::Right, true, at(100., 100.), 1),
                going(at(105., 105.), Some(Button::Right)),
                button(Button::Right, false, at(105., 105.), 1),
                going(at(110., 110.), None),
            ]
        );
    }

    #[test]
    fn a_pointer_nobody_can_place_is_told_how_far_to_go() {
        let (hand, mut system, _) = start();
        // As on Wayland: no place, no screens.
        (system.knows_the_place, system.pointer) = (false, None);
        system.screens.clear();
        let remote = Remote::new(hand, system);
        let far = at(9000., 0.);
        assert!(remote.act(Act::Move(at(5., -3.))));
        assert!(remote.act(PRESS));
        // Further than any screen is wide. Keeping it on one is the desktop's business.
        assert!(remote.act(Act::Move(far)));
        assert!(remote.act(Act::Button(Button::Left, false)));
        let nowhere = Point::default();
        let going = |by, held| Event::Move {
            to: nowhere,
            by,
            held,
        };
        assert_eq!(
            told(&remote),
            [
                going(at(5., -3.), None),
                button(Button::Left, true, nowhere, 1),
                going(far, Some(Button::Left)),
                button(Button::Left, false, nowhere, 1),
            ]
        );
        // So nothing draws where the pointer is.
        let place = *remote.place.lock().unwrap();
        assert_eq!(place, None);
    }

    #[test]
    fn two_clicks_close_together_are_a_double_click() {
        let now = Instant::now();
        let last = |count| {
            Some(Click {
                button: Button::Left,
                at: at(100., 100.),
                when: now,
                count,
            })
        };
        let count = |last, button, place, after| clicks(last, button, place, now + after, AGAIN);
        let soon = Duration::from_millis(200);
        assert_eq!(count(None, Button::Left, at(100., 100.), soon), 1);
        assert_eq!(count(last(1), Button::Left, at(102., 101.), soon), 2);
        assert_eq!(count(last(2), Button::Left, at(100., 100.), soon), 3);
        // Too late, too far, or the other button.
        assert_eq!(count(last(1), Button::Left, at(100., 100.), AGAIN * 2), 1);
        assert_eq!(count(last(1), Button::Left, at(120., 100.), soon), 1);
        assert_eq!(count(last(1), Button::Right, at(100., 100.), soon), 1);
    }

    #[test]
    fn letting_go_works_at_any_time_and_twice() {
        let (mut hand, mut system, now) = start();
        hand.act(Act::LetGo, now, &mut system);
        assert_eq!(system.told, []);

        for button in [Button::Left, Button::Right] {
            hand.act(Act::Button(button, true), now, &mut system);
        }
        hand.act(Act::Key(Key::Next, true), now, &mut system);
        system.told.clear();
        // The permission is gone, and nobody knows where the pointer is.
        (system.is_allowed, system.pointer) = (false, None);
        hand.act(Act::LetGo, now, &mut system);
        let (key, is_down) = (Key::Next, false);
        assert_eq!(
            system.told,
            [
                button(Button::Left, false, at(100., 100.), 1),
                button(Button::Right, false, at(100., 100.), 1),
                Event::Key { key, is_down },
            ]
        );
        system.told.clear();
        hand.act(Act::LetGo, now, &mut system);
        assert_eq!(system.told, []);
    }

    #[test]
    fn only_what_is_held_is_released_and_only_once_pressed() {
        let (mut hand, mut system, now) = start();
        hand.act(Act::Button(Button::Left, false), now, &mut system);
        hand.act(Act::Key(Key::Back, false), now, &mut system);
        assert_eq!(system.told, []);
        for _ in 0..2 {
            hand.act(Act::Button(Button::Left, true), now, &mut system);
            hand.act(Act::Key(Key::Back, true), now, &mut system);
        }
        assert_eq!(system.told.len(), 2);
    }

    #[test]
    fn nothing_starts_without_the_permission() {
        let (mut hand, mut system, now) = start();
        system.is_allowed = false;
        for act in [
            Act::Move(at(5., 5.)),
            Act::Button(Button::Left, true),
            Act::Scroll(at(0., 50.)),
            Act::Key(Key::Next, true),
            Act::Button(Button::Left, false),
        ] {
            hand.act(act, now, &mut system);
        }
        assert_eq!(system.told, []);
    }

    #[test]
    fn slow_scrolling_is_not_lost() {
        let (mut hand, mut system, now) = start();
        for _ in 0..5 {
            hand.act(Act::Scroll(at(0., -0.5)), now, &mut system);
        }
        let step = Event::Scroll { x: 0, y: -1 };
        assert_eq!(system.told, [step, step]);
    }

    #[test]
    fn the_phone_can_say_anything() {
        assert_eq!(sane(f32::NAN, f32::INFINITY), at(0., 0.));
        assert_eq!(sane(1e30, -1e30), at(10_000., -10_000.));
        assert_eq!(sane(1.5, -2.), at(1.5, -2.));
    }

    fn told(remote: &Remote<Pretend>) -> Vec<Event> {
        let locked = remote.hand.lock().unwrap_or_else(PoisonError::into_inner);
        locked.1.told.clone()
    }

    const PRESS: Act = Act::Button(Button::Left, true);

    fn pressed_and_released() -> [Event; 2] {
        [true, false].map(|is_down| button(Button::Left, is_down, at(100., 100.), 1))
    }

    #[test]
    fn nothing_can_be_pressed_after_stopping() {
        let (hand, system, _) = start();
        let remote = Remote::new(hand, system);
        assert!(remote.act(PRESS));
        remote.stop();
        // It's still held, and nothing new comes in the meantime.
        assert!(!remote.act(Act::Button(Button::Right, true)));
        assert!(!remote.act(Act::Move(at(5., 5.))));
        remote.let_go();
        remote.let_go();
        assert!(!remote.act(Act::Key(Key::Next, true)));
        assert_eq!(told(&remote), pressed_and_released());
    }

    #[test]
    fn only_a_person_stops_it_for_good() {
        let remote = || {
            let (hand, system, _) = start();
            Remote::new(hand, system)
        };
        let is_refused = |remote: &Remote<Pretend>| {
            assert!(remote.is_stopped());
            remote.is_refused.load(Ordering::SeqCst)
        };
        // The screen was locked, or the phone left.
        let ended = remote();
        ended.stop();
        assert!(!is_refused(&ended));
        // Esc twice.
        let ended = remote();
        ended.refuse();
        ended.let_go();
        assert!(is_refused(&ended));
    }

    #[test]
    fn ending_it_through_the_system_counts_like_esc_twice() {
        let (hand, system, _) = start();
        let remote = Remote::new(hand, system);
        assert!(remote.act(PRESS));
        remote.hand.lock().unwrap().1.ended = Some(Ended::ByPerson);
        // Whatever the phone does next is the last thing, and it hears that it's over.
        assert!(!remote.take(&RemoteInput::Move { dx: 1., dy: 0. }));
        assert!(remote.is_stopped() && remote.is_refused.load(Ordering::SeqCst));
        assert!(!remote.take(&text("no")));
        remote.let_go();
        let last = told(&remote).last().copied();
        assert!(matches!(last, Some(Event::Button { is_down: false, .. })));

        // Typing and the volume notice it too.
        for input in [text("no"), RemoteInput::Volume { level: 40 }] {
            let (hand, mut system, _) = start();
            system.ended = Some(Ended::ByPerson);
            let remote = Remote::new(hand, system);
            assert!(!remote.take(&input));
            assert!(remote.is_refused.load(Ordering::SeqCst));
        }
    }

    #[test]
    fn a_way_in_that_is_gone_ends_it_and_is_nobodys_no() {
        let (hand, mut system, _) = start();
        system.ended = Some(Ended::NoWayIn);
        let remote = Remote::new(hand, system);
        // The phone hears that it's over, and may start again later.
        assert!(!remote.take(&RemoteInput::Move { dx: 1., dy: 0. }));
        assert!(remote.is_stopped());
        assert!(!remote.is_refused.load(Ordering::SeqCst));
    }

    #[test]
    fn a_thread_that_panics_lets_go() {
        let (hand, system, _) = start();
        let remote = Remote::new(hand, system);
        let ended = std::thread::scope(|scope| {
            let thread = scope.spawn(|| {
                let _ending = Ending(&remote);
                remote.act(PRESS);
                // While nobody else can get at it, which is the worst moment.
                let _locked = remote.hand.lock().unwrap();
                panic!("on purpose, for a test");
            });
            thread.join()
        });
        assert!(ended.is_err());
        assert!(remote.is_stopped() && remote.has_let_go.load(Ordering::SeqCst));
        assert_eq!(told(&remote), pressed_and_released());
    }

    #[test]
    fn the_pointer_goes_further_than_the_finger() {
        let (dx, dy) = (10., -4.);
        assert_eq!(
            act_for(&RemoteInput::Move { dx, dy }).unwrap(),
            Act::Move(at(20., -8.))
        );
        // A page stays under the fingers.
        assert_eq!(
            act_for(&RemoteInput::Scroll { dx, dy }).unwrap(),
            Act::Scroll(at(10., -4.))
        );
    }

    fn typed(remote: &Remote<Pretend>) -> Vec<String> {
        let locked = remote.hand.lock().unwrap_or_else(PoisonError::into_inner);
        locked.1.typed.clone()
    }

    fn text(text: &str) -> RemoteInput {
        RemoteInput::Text(syncbridge_core::net::RemoteText::new(text).unwrap())
    }

    #[test]
    fn what_the_phone_types_is_typed_here() {
        let (hand, system, _) = start();
        let remote = Remote::new(hand, system);
        let (key, times) = (TypingKey::Backspace, 2);
        assert!(remote.take(&text("Zoë’s 📷")));
        assert!(remote.take(&RemoteInput::Typing { key, times }));
        let (key, times) = (TypingKey::Enter, 1);
        assert!(remote.take(&RemoteInput::Typing { key, times }));
        // The pointer still goes through the same door.
        assert!(remote.take(&RemoteInput::Move { dx: 1., dy: 0. }));
        assert_eq!(
            typed(&remote),
            ["Zoë’s 📷", "Backspace", "Backspace", "Enter"]
        );
        assert_eq!(told(&remote).len(), 1);
        // Typing holds nothing down, so there's nothing to let go of.
        remote.let_go();
        assert_eq!(told(&remote).len(), 1);
    }

    #[test]
    fn nothing_is_typed_without_the_permission_or_after_stopping() {
        let (hand, mut system, _) = start();
        system.is_allowed = false;
        let remote = Remote::new(hand, system);
        let (key, times) = (TypingKey::Enter, 3);
        // It isn't over, the phone just isn't heard: as with a click.
        assert!(remote.take(&text("no")));
        assert!(remote.take(&RemoteInput::Typing { key, times }));
        assert!(typed(&remote).is_empty());

        let (hand, system, _) = start();
        let remote = Remote::new(hand, system);
        assert!(remote.take(&text("yes")));
        remote.stop();
        assert!(!remote.take(&text("too late")));
        assert!(!remote.take(&RemoteInput::Typing { key, times }));
        assert_eq!(typed(&remote), ["yes"]);
    }

    #[test]
    fn long_text_goes_in_pieces_that_keep_every_letter_whole() {
        assert!(in_pieces("").is_empty());
        assert_eq!(
            in_pieces("short"),
            ["short".encode_utf16().collect::<Vec<_>>()]
        );
        // A camera is two units, and the twentieth place would cut it in two.
        let long = format!("{}📷{}", "x".repeat(19), "y".repeat(30));
        let pieces = in_pieces(&long);
        assert!(pieces.iter().all(|piece| piece.len() <= PIECE));
        assert!(pieces.iter().all(|piece| String::from_utf16(piece).is_ok()));
        let whole: Vec<u16> = pieces.concat();
        assert_eq!(String::from_utf16(&whole).unwrap(), long);
        assert_eq!(pieces[0].len(), 19);
    }

    fn media(key: MediaKey, is_down: bool) -> RemoteInput {
        RemoteInput::Media { key, is_down }
    }

    #[test]
    fn media_keys_go_down_and_up_like_the_keyboards_own() {
        let (hand, system, _) = start();
        let remote = Remote::new(hand, system);
        let key = MediaKey::PlayPause;
        // The engine repeats what's held, and that's still one press.
        for is_down in [true, true, false, false] {
            assert!(remote.take(&media(key, is_down)));
        }
        let pressed = [true, false].map(|is_down| Event::Media { key, is_down });
        assert_eq!(told(&remote), pressed);
        // One that's still down when it ends is let go of, with everything else.
        assert!(remote.take(&media(MediaKey::VolumeUp, true)));
        remote.let_go();
        let (key, is_down) = (MediaKey::VolumeUp, false);
        assert_eq!(told(&remote).last(), Some(&Event::Media { key, is_down }));
        assert!(!remote.take(&media(MediaKey::Next, true)));
        assert_eq!(told(&remote).len(), 4);
    }

    #[test]
    fn a_media_key_needs_the_permission_to_go_down_and_none_to_come_up() {
        let (mut hand, mut system, now) = start();
        system.is_allowed = false;
        hand.act(Act::Media(MediaKey::Mute, true), now, &mut system);
        assert_eq!(system.told, []);
        system.is_allowed = true;
        hand.act(Act::Media(MediaKey::Mute, true), now, &mut system);
        system.is_allowed = false;
        hand.act(Act::Media(MediaKey::Mute, false), now, &mut system);
        assert_eq!(system.told.len(), 2);
    }

    fn sounds(remote: &Remote<Pretend>) -> Vec<Sound> {
        let locked = remote.hand.lock().unwrap_or_else(PoisonError::into_inner);
        locked.1.sounds.clone()
    }

    #[test]
    fn the_phone_sets_how_loud_it_is_only_while_it_may() {
        let (hand, system, _) = start();
        let remote = Remote::new(hand, system);
        assert!(remote.take(&RemoteInput::Volume { level: 40 }));
        // A number can be anything.
        assert!(remote.take(&RemoteInput::Volume { level: 250 }));
        assert!(remote.take(&RemoteInput::Mute { is_muted: true }));
        let heard = [Sound::Level(40), Sound::Level(100), Sound::Muted(true)];
        assert_eq!(sounds(&remote), heard);
        // Nothing is held, so nothing is put back at the end.
        remote.let_go();
        assert!(!remote.take(&RemoteInput::Volume { level: 0 }));
        assert_eq!(sounds(&remote), heard);

        // Without the permission the phone isn't heard, as with a click.
        let (hand, mut system, _) = start();
        system.is_allowed = false;
        let remote = Remote::new(hand, system);
        assert!(remote.take(&RemoteInput::Volume { level: 40 }));
        assert!(remote.take(&RemoteInput::Mute { is_muted: true }));
        assert_eq!(sounds(&remote), []);
    }

    #[test]
    fn the_spot_goes_off_with_the_remote() {
        let (hand, system, _) = start();
        let remote = Remote::new(hand, system);
        assert!(!remote.shows_spot());
        assert!(remote.take(&RemoteInput::Spot { is_on: true }));
        assert!(remote.shows_spot());
        assert!(remote.take(&RemoteInput::Spot { is_on: false }));
        assert!(!remote.shows_spot());
        assert!(remote.take(&RemoteInput::Spot { is_on: true }));
        // Nothing says "off" when it ends, and it can't come back on after that.
        remote.stop();
        assert!(!remote.shows_spot());
        assert!(!remote.take(&RemoteInput::Spot { is_on: true }));
        assert!(!remote.shows_spot());
        // It's nothing that the system is told.
        assert_eq!(told(&remote), []);
    }
}
