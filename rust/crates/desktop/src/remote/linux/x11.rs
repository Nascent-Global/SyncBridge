//! The way in on an X11 desktop: its XTEST extension, which lets any program do what a mouse and a
//! keyboard do, and asks nobody. X11 also says where the pointer and the screens are, so here the
//! pointer is put in a place, as on a Mac. None of this ran on Linux.
//!
//! X11 has no way to type a letter, only to press a key, and what a key means depends on the
//! layout and on which of its languages is on. So no key of the layout is used for letters: each
//! letter is given a key that the layout leaves empty, with the letter as its only meaning, and
//! that key is pressed. The keys are emptied again at the end.

use std::time::Duration;

use x11rb::connection::Connection as _;
use x11rb::protocol::randr::ConnectionExt as _;
use x11rb::protocol::xproto::{self, AtomEnum, ConnectionExt as _, Window};
use x11rb::protocol::xtest::ConnectionExt as _;
use x11rb::rust_connection::RustConnection;
use x11rb::wrapper::ConnectionExt as _;

use super::super::{Event, Point, Screen};
use super::{Named, Wheel, known_sym, x11_button, x11_scale};

/// X11's number for Esc, by what it means (`XK_Escape`), and the key it is on every keyboard
/// that Linux knows, for a layout that doesn't say.
const ESCAPE: u32 = 0xff1b;
const ESCAPE_KEY: u8 = 9;
/// How many letters can have a key at once. A layout leaves more keys empty than this, and a
/// letter that hasn't been typed for this long can lose its key.
const MOST_SPARES: usize = 32;
/// How long programs get to read the keys so far before one of them changes its letter.
const CATCH_UP: Duration = Duration::from_millis(30);
/// How much of the desktop's settings is read at most, in units of four bytes.
const MOST_SETTINGS: u32 = 1 << 16;
/// XTEST's word for a place counted from the corner of the screens, not from where the pointer
/// is.
const FROM_THE_CORNER: u8 = 0;

/// What the layout says each key means, as X11 hands it over: so many meanings for each key,
/// from the first key on.
struct Layout {
    first: u8,
    per_key: usize,
    syms: Vec<u32>,
}

impl Layout {
    fn keys(&self) -> impl Iterator<Item = (u8, &[u32])> {
        let keys = self.syms.chunks(self.per_key.max(1));
        keys.enumerate().filter_map(|(place, means)| {
            Some((self.first.checked_add(u8::try_from(place).ok()?)?, means))
        })
    }

    /// The key that means this without Shift.
    fn key_for(&self, sym: u32) -> Option<u8> {
        let mut keys = self.keys();
        keys.find_map(|(key, means)| (means.first() == Some(&sym)).then_some(key))
    }

    /// The keys that mean nothing, from the last one down: the first few of them are the ones
    /// that some programs take for real keys.
    fn spares(&self) -> Vec<u8> {
        let empty = self
            .keys()
            .filter(|(_, means)| means.iter().all(|sym| *sym == 0));
        let mut spares: Vec<u8> = empty.map(|(key, _)| key).collect();
        spares.reverse();
        spares.truncate(MOST_SPARES);
        spares
    }
}

/// When a key got its letter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Given {
    Before,
    Now,
    /// It had another letter until now, which may still be on its way to a program.
    InPlaceOfAnother,
}

/// The empty keys, and the letter each one was given.
struct Spares {
    keys: Vec<(u8, Option<char>)>,
    /// The one that's given away next.
    next: usize,
}

impl Spares {
    fn new(keys: Vec<u8>) -> Self {
        Self {
            keys: keys.into_iter().map(|key| (key, None)).collect(),
            next: 0,
        }
    }

    /// The key for this letter, and whether it only now became that. Then X11 has to be told.
    /// The key that goes is the one that has had its letter the longest. `None` without an
    /// empty key.
    fn key_for(&mut self, letter: char) -> Option<(u8, Given)> {
        let has_it = |(_, has): &&(u8, Option<char>)| *has == Some(letter);
        if let Some((key, _)) = self.keys.iter().find(has_it) {
            return Some((*key, Given::Before));
        }
        let place = self.next;
        let (key, has) = self.keys.get_mut(place)?;
        let given = match has.replace(letter) {
            Some(_) => Given::InPlaceOfAnother,
            None => Given::Now,
        };
        let key = *key;
        self.next = (place + 1) % self.keys.len();
        Some((key, given))
    }

    /// The keys that have a letter.
    fn taken(&self) -> impl Iterator<Item = u8> {
        let taken = self.keys.iter().filter(|(_, has)| has.is_some());
        taken.map(|(key, _)| *key)
    }
}

/// One thread at a time has it.
pub(in crate::remote) struct X11 {
    desktop: RustConnection,
    /// The window behind everything, which places are counted on.
    root: Window,
    /// How big everything together is, in pixels, for when X11 doesn't name the screens.
    whole: (u16, u16),
    /// How many pixels a point is.
    scale: f64,
    layout: Layout,
    spares: Spares,
    wheel: Wheel,
    is_broken: bool,
}

impl X11 {
    /// `None` without an X11 desktop that has XTEST.
    pub fn open() -> Option<Self> {
        let (desktop, screen) = x11rb::connect(None).ok()?;
        let (root, whole) = {
            let screen = desktop.setup().roots.get(screen)?;
            (
                screen.root,
                (screen.width_in_pixels, screen.height_in_pixels),
            )
        };
        desktop.xtest_get_version(2, 2).ok()?.reply().ok()?;
        let layout = layout_of(&desktop)?;
        let settings = desktop
            .get_property(
                false,
                root,
                AtomEnum::RESOURCE_MANAGER,
                AtomEnum::STRING,
                0,
                MOST_SETTINGS,
            )
            .ok()
            .and_then(|asked| asked.reply().ok());
        let settings =
            settings.map(|settings| String::from_utf8_lossy(&settings.value).into_owned());
        Some(Self {
            root,
            whole,
            scale: x11_scale(&settings.unwrap_or_default()),
            spares: Spares::new(layout.spares()),
            layout,
            wheel: Wheel::default(),
            is_broken: false,
            desktop,
        })
    }

    /// The desktop is gone, or stopped listening.
    pub fn is_broken(&self) -> bool {
        self.is_broken
    }

    fn pixels(&self, points: f64) -> i16 {
        let pixels = (points * self.scale).round();
        pixels.clamp(f64::from(i16::MIN), f64::from(i16::MAX)) as i16
    }

    fn points(&self, pixels: f64) -> f64 {
        pixels / self.scale
    }

    pub fn pointer(&mut self) -> Option<Point> {
        let at = self.desktop.query_pointer(self.root).ok()?.reply().ok()?;
        Some(Point {
            x: self.points(f64::from(at.root_x)),
            y: self.points(f64::from(at.root_y)),
        })
    }

    pub fn screens(&mut self) -> Vec<Screen> {
        let named = self.desktop.randr_get_monitors(self.root, true);
        let named = named.ok().and_then(|asked| asked.reply().ok());
        let places: Vec<(i16, i16, u16, u16)> = match named {
            Some(named) if !named.monitors.is_empty() => {
                let places = named.monitors.iter();
                places
                    .map(|screen| (screen.x, screen.y, screen.width, screen.height))
                    .collect()
            }
            _ => vec![(0, 0, self.whole.0, self.whole.1)],
        };
        let screens = places.into_iter().map(|(x, y, width, height)| Screen {
            from: Point {
                x: self.points(f64::from(x)),
                y: self.points(f64::from(y)),
            },
            width: self.points(f64::from(width)),
            height: self.points(f64::from(height)),
        });
        screens
            .filter(|screen| screen.width >= 1. && screen.height >= 1.)
            .collect()
    }

    pub fn post(&mut self, event: Event) {
        match event {
            // A button that's held makes it a drag by itself.
            Event::Move { to, .. } => {
                let (x, y) = (self.pixels(to.x), self.pixels(to.y));
                self.fake(xproto::MOTION_NOTIFY_EVENT, FROM_THE_CORNER, x, y);
            }
            // Where the pointer is. Programs count a second click as a double click themselves.
            Event::Button {
                button, is_down, ..
            } => self.button(x11_button(button), is_down),
            Event::Scroll { x, y } => {
                for (button, times) in self.wheel.turn(x, y) {
                    for _ in 0..times {
                        self.button(button, true);
                        self.button(button, false);
                    }
                }
            }
            Event::Key { key, is_down } => self.key(Named::Arrow(key), is_down),
            Event::Media { key, is_down } => self.key(Named::Media(key), is_down),
        }
        self.send();
    }

    /// A key that the layout doesn't have isn't pressed. Every layout has the arrows, Enter and
    /// Backspace, and Linux's own have the keys for what's playing.
    pub fn key(&mut self, key: Named, is_down: bool) {
        if let Some(key) = self.layout.key_for(key.sym()) {
            self.press(key, is_down);
        }
        self.send();
    }

    /// Each letter with a key of its own, so neither the layout nor Shift has a say in it. A
    /// letter that gets no key is left out.
    pub fn type_text(&mut self, text: &[char]) {
        for letter in text {
            let Some(sym) = known_sym(*letter) else {
                continue;
            };
            let Some((key, given)) = self.spares.key_for(*letter) else {
                continue;
            };
            if given == Given::InPlaceOfAnother {
                self.let_programs_catch_up();
            }
            if given != Given::Before {
                self.give(key, sym);
            }
            self.press(key, true);
            self.press(key, false);
        }
        self.send();
    }

    fn button(&mut self, button: u8, is_down: bool) {
        let kind = if is_down {
            xproto::BUTTON_PRESS_EVENT
        } else {
            xproto::BUTTON_RELEASE_EVENT
        };
        self.fake(kind, button, 0, 0);
    }

    fn press(&mut self, key: u8, is_down: bool) {
        let kind = if is_down {
            xproto::KEY_PRESS_EVENT
        } else {
            xproto::KEY_RELEASE_EVENT
        };
        self.fake(kind, key, 0, 0);
    }

    /// As if a mouse or a keyboard had done it, right now.
    fn fake(&mut self, kind: u8, which: u8, x: i16, y: i16) {
        let now = x11rb::CURRENT_TIME;
        match self
            .desktop
            .xtest_fake_input(kind, which, now, self.root, x, y, 0)
        {
            Ok(sent) => sent.ignore_error(),
            Err(_) => self.is_broken = true,
        }
    }

    /// From now on this key means `sym`, whatever language is on and whether Shift is held.
    /// Zero empties it. Every program hears that a key changed before it hears the key.
    fn give(&mut self, key: u8, sym: u32) {
        let per_key = self.layout.per_key.clamp(1, usize::from(u8::MAX));
        let means = vec![sym; per_key];
        match self
            .desktop
            .change_keyboard_mapping(1, key, per_key as u8, &means)
        {
            Ok(sent) => sent.ignore_error(),
            Err(_) => self.is_broken = true,
        }
    }

    fn send(&mut self) {
        if self.desktop.flush().is_err() {
            self.is_broken = true;
        }
    }

    /// A program looks up what a key means when it gets round to the press, not when the press
    /// was made. So before a key that was just pressed is given another letter, X11 gets
    /// everything so far, and the programs get a moment to read it. It only comes to this in a
    /// text with more different letters than there are keys for them.
    fn let_programs_catch_up(&mut self) {
        if self.desktop.sync().is_err() {
            self.is_broken = true;
        }
        std::thread::sleep(CATCH_UP);
    }
}

impl Drop for X11 {
    /// The keys that were given letters mean nothing again, as before.
    fn drop(&mut self) {
        for key in self.spares.taken().collect::<Vec<_>>() {
            self.give(key, 0);
        }
        self.send();
    }
}

fn layout_of(desktop: &RustConnection) -> Option<Layout> {
    let (first, last) = {
        let setup = desktop.setup();
        (setup.min_keycode, setup.max_keycode)
    };
    let count = last.checked_sub(first)?.checked_add(1)?;
    let says = desktop
        .get_keyboard_mapping(first, count)
        .ok()?
        .reply()
        .ok()?;
    let per_key = usize::from(says.keysyms_per_keycode);
    (per_key > 0).then_some(Layout {
        first,
        per_key,
        syms: says.keysyms,
    })
}

/// Sees whether Esc is down, for the guard. It has a connection of its own, so that looking
/// never waits for the pointer.
pub(in crate::remote) struct Eyes {
    desktop: RustConnection,
    escape: u8,
}

impl Eyes {
    pub fn open() -> Option<Self> {
        let (desktop, _) = x11rb::connect(None).ok()?;
        let layout = layout_of(&desktop);
        let escape = layout.and_then(|layout| layout.key_for(ESCAPE));
        Some(Self {
            desktop,
            escape: escape.unwrap_or(ESCAPE_KEY),
        })
    }

    /// X11 says for every key whether it's down, a bit for each.
    pub fn escape_is_down(&self) -> bool {
        let keys = self
            .desktop
            .query_keymap()
            .ok()
            .and_then(|asked| asked.reply().ok());
        keys.is_some_and(|keys| is_down(&keys.keys, self.escape))
    }
}

fn is_down(keys: &[u8], key: u8) -> bool {
    let byte = keys.get(usize::from(key / 8)).copied().unwrap_or(0);
    byte & (1 << (key % 8)) != 0
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Three keys from key 8 on, with two meanings each: Esc, a and A, and nothing.
    fn layout() -> Layout {
        Layout {
            first: 8,
            per_key: 2,
            syms: vec![ESCAPE, 0, 0x61, 0x41, 0, 0],
        }
    }

    #[test]
    fn a_key_is_found_by_what_it_means_without_shift() {
        let layout = layout();
        assert_eq!(layout.key_for(ESCAPE), Some(8));
        assert_eq!(layout.key_for(0x61), Some(9));
        // Only with Shift, so it isn't that key.
        assert_eq!(layout.key_for(0x41), None);
        assert_eq!(layout.key_for(0xff0d), None);
        assert_eq!(layout.spares(), [10]);
    }

    #[test]
    fn the_empty_keys_are_taken_from_the_end_and_never_past_the_last_key() {
        // From key 250 on, ten empty keys would go past 255, the last there can be.
        let layout = Layout {
            first: 250,
            per_key: 1,
            syms: vec![0; 10],
        };
        assert_eq!(layout.spares(), [255, 254, 253, 252, 251, 250]);
        let many = Layout {
            first: 8,
            per_key: 1,
            syms: vec![0; 200],
        };
        assert_eq!(many.spares().len(), MOST_SPARES);
        assert_eq!(many.spares()[0], 207);
    }

    #[test]
    fn a_letter_keeps_its_key_until_the_keys_run_out() {
        let mut spares = Spares::new(vec![200, 201]);
        assert_eq!(spares.key_for('a'), Some((200, Given::Now)));
        assert_eq!(spares.key_for('b'), Some((201, Given::Now)));
        assert_eq!(spares.key_for('a'), Some((200, Given::Before)));
        // The one that has had its letter the longest goes, and that's said, because its old
        // letter may still be on its way.
        assert_eq!(spares.key_for('c'), Some((200, Given::InPlaceOfAnother)));
        assert_eq!(spares.key_for('b'), Some((201, Given::Before)));
        assert_eq!(spares.key_for('a'), Some((201, Given::InPlaceOfAnother)));
        assert_eq!(spares.taken().collect::<Vec<_>>(), [200, 201]);

        let mut none = Spares::new(Vec::new());
        assert_eq!(none.key_for('a'), None);
        assert_eq!(none.taken().count(), 0);
    }

    #[test]
    fn a_key_that_is_down_has_its_bit() {
        let mut keys = [0u8; 32];
        keys[1] = 0b0000_0010;
        assert!(is_down(&keys, 9));
        assert!(!is_down(&keys, 8));
        assert!(!is_down(&keys, 10));
        assert!(!is_down(&keys[..1], 9));
        keys[31] = 0b1000_0000;
        assert!(is_down(&keys, 255));
    }
}
