//! The phone as this computer's trackpad and slide clicker: moving the pointer, its two buttons,
//! scrolling, and the two keys that turn slides.
//!
//! What to do is decided here, and `mac.rs` tells macOS. That happens on a thread of its own, so
//! nobody waits for it. What the phone says is checked here too: a number can be anything.
//!
//! macOS only lets SyncBridge do this with the Accessibility permission (`permissions/`). Without
//! it nothing happens, and what's held is still let go. Linux can't do it yet.

// The engine's part and the screens come next, and they use all of this.
#![allow(dead_code)]

#[cfg(target_os = "macos")]
mod mac;

use std::sync::mpsc::{Receiver, Sender};
use std::time::{Duration, Instant};

/// What to say where there's no remote. It's not shown as something that does nothing.
pub const NOT_HERE: &str = "The remote doesn’t work on Linux yet";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    Left,
    Right,
}

/// The right and the left arrow key, which turn slides everywhere.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Next,
    Back,
}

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
    LetGo,
}

/// Does what it's told on a thread of its own. None of its calls waits, and none of them can fail:
/// what's impossible right now doesn't happen. Dropping it lets go of everything.
pub struct Remote {
    acts: Sender<Act>,
}

impl Remote {
    /// `None` where this can't be done: on Linux, and if there's no room for a thread.
    pub fn start() -> Option<Self> {
        #[cfg(target_os = "macos")]
        {
            // The system is asked here, because AppKit wants to be asked on the main thread.
            let again = mac::double_click_time();
            let (acts, told) = std::sync::mpsc::channel();
            std::thread::Builder::new()
                .name("remote".into())
                .spawn(move || run(&told, Hand::new(again), &mut mac::Mac::new()))
                .ok()?;
            Some(Self { acts })
        }
        #[cfg(not(target_os = "macos"))]
        None
    }

    /// Moves the pointer this many points. With a button held, that drags.
    pub fn move_by(&self, dx: f32, dy: f32) {
        self.tell(Act::Move(sane(dx, dy)));
    }

    pub fn button(&self, button: Button, is_down: bool) {
        self.tell(Act::Button(button, is_down));
    }

    /// Scrolls as if what's on the screen were a paper under the fingers: it goes the way they go.
    pub fn scroll_by(&self, dx: f32, dy: f32) {
        self.tell(Act::Scroll(sane(dx, dy)));
    }

    pub fn key(&self, key: Key, is_down: bool) {
        self.tell(Act::Key(key, is_down));
    }

    /// Lets go of every button and key. For when the phone leaves, the remote is closed, or the
    /// permission is gone. It does no harm at any time, also twice.
    pub fn let_go(&self) {
        self.tell(Act::LetGo);
    }

    fn tell(&self, act: Act) {
        // The thread only ends after this is dropped.
        let _ = self.acts.send(act);
    }
}

/// Goes on until the `Remote` is dropped.
fn run(told: &Receiver<Act>, mut hand: Hand, system: &mut impl System) {
    while let Ok(act) = told.recv() {
        hand.act(act, Instant::now(), system);
    }
    hand.act(Act::LetGo, Instant::now(), system);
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

/// What the system is told.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Event {
    /// `held` makes it a drag.
    Move {
        to: Point,
        by: Point,
        held: Option<Button>,
    },
    /// `clicks` is 2 for the second one of a double click.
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
}

/// The computer, or something like it in a test.
trait System {
    /// Whether it lets this app do anything.
    fn is_allowed(&mut self) -> bool;
    fn pointer(&mut self) -> Option<Point>;
    fn screens(&mut self) -> Vec<Screen>;
    fn post(&mut self, event: Event);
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
    /// Where this last put the pointer.
    moved: Option<(Point, Instant)>,
    /// The last time a button went down.
    clicked: Option<Click>,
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
            moved: None,
            clicked: None,
            rest: Point::default(),
        }
    }

    fn act(&mut self, act: Act, now: Instant, system: &mut impl System) {
        // Whatever starts something needs the permission. Letting go never does.
        let starts = !matches!(act, Act::Button(_, false) | Act::Key(_, false) | Act::LetGo);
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
            Act::LetGo => {
                for (button, _) in self.buttons.clone() {
                    self.release(button, now, system);
                }
                for key in self.keys.clone() {
                    self.release_key(key, system);
                }
            }
        }
    }

    fn go(&mut self, by: Point, now: Instant, system: &mut impl System) {
        let Some(from) = self.pointer(now, system) else {
            return;
        };
        let wanted = Point {
            x: from.x + by.x,
            y: from.y + by.y,
        };
        let Some(to) = onto_screen(wanted, &system.screens()) else {
            return;
        };
        self.moved = Some((to, now));
        system.post(Event::Move {
            to,
            by,
            held: self.buttons.first().map(|(button, _)| *button),
        });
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

#[cfg(test)]
mod tests {
    use std::sync::mpsc::channel;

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
        pointer: Option<Point>,
        screens: Vec<Screen>,
        told: Vec<Event>,
    }

    impl System for Pretend {
        fn is_allowed(&mut self) -> bool {
            self.is_allowed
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
    }

    fn at(x: f64, y: f64) -> Point {
        Point { x, y }
    }

    fn start() -> (Hand, Pretend, Instant) {
        let system = Pretend {
            is_allowed: true,
            pointer: Some(at(100., 100.)),
            screens: vec![LAPTOP, BIG],
            told: Vec::new(),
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

    #[test]
    fn everything_is_let_go_when_the_remote_ends() {
        let (acts, told) = channel();
        acts.send(Act::Button(Button::Left, true)).unwrap();
        drop(acts);
        let (hand, mut system, _) = start();
        run(&told, hand, &mut system);
        let last = button(Button::Left, false, at(100., 100.), 1);
        assert_eq!(system.told.last(), Some(&last));
    }
}
