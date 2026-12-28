//! What a Linux desktop is told so that the phone can move its pointer, click, scroll and press
//! keys. Linux has no one way for that. It has three, and the desktop decides which:
//!
//! - An X11 desktop has the XTEST extension, and asks nobody.
//! - Sway, Hyprland and the other Wayland desktops built on wlroots let a program make up a
//!   pointer and a keyboard (`wlr-virtual-pointer` and `virtual-keyboard`), and ask nobody.
//! - GNOME and KDE on Wayland have a door of their own for this, the "RemoteDesktop" portal, and
//!   ask the person themselves before they open it.
//!
//! This file has what the three have in common and what can be tried on any computer: which way
//! a desktop gets, the numbers Linux has for buttons and keys, the keyboard that's made up for
//! typing, and how far scrolling goes. The ways themselves are in `linux/`, one file each, and
//! `linux/computer.rs` is what the rest of the remote talks to.
//!
//! None of this ran on Linux. The ways are built for the tests on a Mac too, where their
//! libraries are there for that, so at least what they say to those libraries is checked.

// Only Linux uses what's in here. The tests elsewhere don't reach all of it.
#![cfg_attr(not(target_os = "linux"), allow(dead_code))]

#[cfg(any(target_os = "linux", all(test, target_os = "macos")))]
mod computer;
#[cfg(any(target_os = "linux", all(test, target_os = "macos")))]
mod lock;
#[cfg(any(target_os = "linux", all(test, target_os = "macos")))]
mod portal;
#[cfg(any(target_os = "linux", all(test, target_os = "macos")))]
mod wlroots;
#[cfg(any(target_os = "linux", all(test, target_os = "macos")))]
mod x11;

use syncbridge_core::net::MediaKey;

#[cfg(target_os = "linux")]
pub(super) use computer::{
    Linux, double_click_time, escape_is_down, is_asleep, is_locked, way_here,
};

use super::{Button, Key, TypingKey};

/// How a desktop lets a program do what a mouse and a keyboard do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Way {
    X11,
    /// A pointer and a keyboard that the program makes up, on a desktop built on wlroots.
    Wlroots,
    /// The desktop's own door, where it asks the person first.
    Portal,
}

/// What a session says about itself when a program starts in it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Session {
    /// `WAYLAND_DISPLAY` names a desktop to talk to.
    pub has_wayland: bool,
    /// `DISPLAY` does. A Wayland desktop sets it too, for older programs, and what's done
    /// through it then only reaches those.
    pub has_x11: bool,
    /// The Wayland desktop offers both the made-up pointer and the made-up keyboard.
    pub makes_up_devices: bool,
}

impl Session {
    /// As the environment has it. What the desktop offers is only known once it was asked.
    pub fn here() -> Self {
        let names = |name: &str| std::env::var_os(name).is_some_and(|value| !value.is_empty());
        Self {
            has_wayland: names("WAYLAND_DISPLAY"),
            has_x11: names("DISPLAY"),
            makes_up_devices: false,
        }
    }

    /// It goes by what the desktop offers and not by its name, so one that nobody thought of
    /// gets a way too. Made-up devices come before the portal: they ask nobody, and they can type
    /// any letter. `None` without a desktop.
    pub fn way(self) -> Option<Way> {
        match self {
            Session {
                has_wayland: true,
                makes_up_devices: true,
                ..
            } => Some(Way::Wlroots),
            Session {
                has_wayland: true, ..
            } => Some(Way::Portal),
            Session { has_x11: true, .. } => Some(Way::X11),
            _ => None,
        }
    }
}

/// A key that the remote presses and that isn't a letter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Named {
    /// The two that turn slides.
    Arrow(Key),
    Typing(TypingKey),
    Media(MediaKey),
}

impl Named {
    pub const ALL: [Self; 10] = [
        Self::Arrow(Key::Next),
        Self::Arrow(Key::Back),
        Self::Typing(TypingKey::Enter),
        Self::Typing(TypingKey::Backspace),
        Self::Media(MediaKey::PlayPause),
        Self::Media(MediaKey::Next),
        Self::Media(MediaKey::Previous),
        Self::Media(MediaKey::VolumeUp),
        Self::Media(MediaKey::VolumeDown),
        Self::Media(MediaKey::Mute),
    ];

    /// Linux's own number for the key, from `linux/input-event-codes.h`: `KEY_RIGHT` and the
    /// others. The Wayland desktops count in these.
    pub fn code(self) -> u32 {
        match self {
            Self::Arrow(Key::Next) => 106,
            Self::Arrow(Key::Back) => 105,
            Self::Typing(TypingKey::Enter) => 28,
            Self::Typing(TypingKey::Backspace) => 14,
            Self::Media(MediaKey::PlayPause) => 164,
            Self::Media(MediaKey::Next) => 163,
            Self::Media(MediaKey::Previous) => 165,
            Self::Media(MediaKey::VolumeUp) => 115,
            Self::Media(MediaKey::VolumeDown) => 114,
            Self::Media(MediaKey::Mute) => 113,
        }
    }

    /// X11's number for what the key means, from `keysymdef.h` and `XF86keysym.h`: `XK_Right`
    /// and the others. A keyboard layout says which key that is.
    pub fn sym(self) -> u32 {
        match self {
            Self::Arrow(Key::Next) => 0xff53,
            Self::Arrow(Key::Back) => 0xff51,
            Self::Typing(TypingKey::Enter) => 0xff0d,
            Self::Typing(TypingKey::Backspace) => 0xff08,
            Self::Media(MediaKey::PlayPause) => 0x1008_ff14,
            Self::Media(MediaKey::Next) => 0x1008_ff17,
            Self::Media(MediaKey::Previous) => 0x1008_ff16,
            Self::Media(MediaKey::VolumeUp) => 0x1008_ff13,
            Self::Media(MediaKey::VolumeDown) => 0x1008_ff11,
            Self::Media(MediaKey::Mute) => 0x1008_ff12,
        }
    }

    /// The same meaning by the name that a keyboard layout calls it.
    fn name(self) -> &'static str {
        match self {
            Self::Arrow(Key::Next) => "Right",
            Self::Arrow(Key::Back) => "Left",
            Self::Typing(TypingKey::Enter) => "Return",
            Self::Typing(TypingKey::Backspace) => "BackSpace",
            Self::Media(MediaKey::PlayPause) => "XF86AudioPlay",
            Self::Media(MediaKey::Next) => "XF86AudioNext",
            Self::Media(MediaKey::Previous) => "XF86AudioPrev",
            Self::Media(MediaKey::VolumeUp) => "XF86AudioRaiseVolume",
            Self::Media(MediaKey::VolumeDown) => "XF86AudioLowerVolume",
            Self::Media(MediaKey::Mute) => "XF86AudioMute",
        }
    }
}

/// Linux's number for a mouse button: `BTN_LEFT` and `BTN_RIGHT`.
pub(super) fn button_code(button: Button) -> u32 {
    match button {
        Button::Left => 0x110,
        Button::Right => 0x111,
    }
}

/// X11 counts the buttons from one, with the wheel's button between the two.
pub(super) fn x11_button(button: Button) -> u8 {
    match button {
        Button::Left => 1,
        Button::Right => 3,
    }
}

/// X11's number for what a letter means: the letter's own number in Unicode for the oldest
/// ones, and the same with a mark in front for the rest. `None` for what isn't a letter.
///
/// Many layouts name their letters by older numbers that only a table knows ("aogonek" for ą).
/// Where a key has to be found in someone's layout, that table has to be asked first.
pub(super) fn letter_sym(letter: char) -> Option<u32> {
    match u32::from(letter) {
        plain @ (0x20..=0x7e | 0xa0..=0xff) => Some(plain),
        other if other >= 0x100 => Some(0x0100_0000 | other),
        _ => None,
    }
}

/// How long a desktop gets to answer over D-Bus. It answers within a moment, or something is
/// wrong with it, and then nothing here waits for it any longer than this.
pub(super) const PATIENCE: std::time::Duration = std::time::Duration::from_secs(2);

/// The number for a letter that a keyboard's layout calls it by. Linux has the table of the older
/// numbers, and elsewhere there's none to ask, which only the tests notice.
pub(super) fn known_sym(letter: char) -> Option<u32> {
    let own = letter_sym(letter)?;
    #[cfg(target_os = "linux")]
    let own = match xkbcommon::xkb::utf32_to_keysym(u32::from(letter)).raw() {
        0 => own,
        known => known,
    };
    Some(own)
}

/// The last number that a key in a layout can have, counted Linux's way.
const LAST_KEY: u32 = 247;
/// A layout counts keys eight higher than Linux does, for an old reason.
const LAYOUT_COUNTS_FROM: u32 = 8;
/// Linux's numbers for Esc, the keys that are held with others (Ctrl, Shift, Alt and the one
/// with the logo, on both sides) and the three locks. No letter gets one of these: a program
/// that goes by a key's number, not by what it means, would take the letter for that key.
const NOT_FOR_LETTERS: [u32; 12] = [1, 29, 42, 54, 56, 58, 69, 70, 97, 100, 125, 126];
/// The letters that the made-up keyboard always has: everything on an English keyboard, from
/// the space to the tilde.
const ALWAYS: std::ops::RangeInclusive<char> = ' '..='~';
const ALWAYS_COUNT: usize = 95;

/// Linux's number for the key in this place among the letters' keys. They're the numbers from
/// 2 on that aren't a named key's and aren't kept free.
fn letter_code(place: usize) -> Option<u32> {
    let is_free = |code: &u32| {
        !NOT_FOR_LETTERS.contains(code) && Named::ALL.iter().all(|key| key.code() != *code)
    };
    (2..=LAST_KEY).filter(is_free).nth(place)
}

/// How many letters can have a key besides the ones that always do.
fn room() -> usize {
    (0..).map_while(letter_code).count() - ALWAYS_COUNT
}

/// The letters that the made-up keyboard has keys for. A made-up keyboard brings its own
/// layout, so every letter of every language can get a key of its own, whatever layout the real
/// keyboard has.
///
/// A desktop hands the layout to every program that listens to a keyboard, not only to the one
/// that's typed into. So the layout mustn't tell what was typed: the English letters, digits
/// and signs are always all there, in a fixed order, and the others are kept sorted, not in the
/// order they came. Which other letters were typed lately can still be read from it.
#[derive(Default)]
pub(super) struct Letters {
    /// The ones that aren't always there, sorted.
    more: Vec<char>,
}

impl Letters {
    /// Gives every letter of `text` a key, and says yes if the desktop has to be told the
    /// layout again. When the keys run out it starts over with only these letters. More
    /// different letters at once than there are keys can't all get one.
    pub fn make_room(&mut self, text: &[char]) -> bool {
        let needs_key = |letter: &char| letter_sym(*letter).is_some() && !ALWAYS.contains(letter);
        let mut new: Vec<char> = Vec::new();
        for letter in text.iter().filter(|letter| needs_key(*letter)) {
            if !self.more.contains(letter) && !new.contains(letter) {
                new.push(*letter);
            }
        }
        if new.is_empty() {
            return false;
        }
        let room = room();
        if self.more.len() + new.len() > room {
            self.more.clear();
            for letter in text.iter().filter(|letter| needs_key(*letter)) {
                if !self.more.contains(letter) && self.more.len() < room {
                    self.more.push(*letter);
                }
            }
        } else {
            self.more.append(&mut new);
        }
        self.more.sort_unstable();
        true
    }

    /// Linux's number for the key that types this letter.
    pub fn code(&self, letter: char) -> Option<u32> {
        if ALWAYS.contains(&letter) {
            return letter_code((u32::from(letter) - u32::from(*ALWAYS.start())) as usize);
        }
        let place = self.more.binary_search(&letter).ok()?;
        letter_code(ALWAYS_COUNT + place)
    }

    /// The layout as a desktop reads it: the named keys under Linux's own numbers for them, and
    /// one key for each letter. Every key means one thing, so no Shift is ever needed. The rules
    /// that the text asks to "include" are on every computer that has a desktop.
    pub fn layout(&self) -> String {
        let named = Named::ALL.map(|key| (key.code(), key.name().to_owned()));
        let letters = ALWAYS.chain(self.more.iter().copied());
        let letters = letters.filter_map(|letter| {
            // A "U" and the letter's number in Unicode is a name that every layout knows.
            Some((self.code(letter)?, format!("U{:04X}", u32::from(letter))))
        });
        let keys: Vec<(u32, String)> = named.into_iter().chain(letters).collect();

        let mut text = String::from("xkb_keymap {\n");
        text.push_str("xkb_keycodes \"syncbridge\" {\nminimum = 8;\nmaximum = 255;\n");
        for (code, _) in &keys {
            let counted = code + LAYOUT_COUNTS_FROM;
            text.push_str(&format!("<K{code}> = {counted};\n"));
        }
        text.push_str("};\n");
        text.push_str("xkb_types \"syncbridge\" { include \"complete\" };\n");
        text.push_str("xkb_compatibility \"syncbridge\" { include \"complete\" };\n");
        text.push_str("xkb_symbols \"syncbridge\" {\n");
        for (code, name) in &keys {
            text.push_str(&format!("key <K{code}> {{ [ {name} ] }};\n"));
        }
        text.push_str("};\n};\n");
        text
    }
}

/// How far a Wayland desktop scrolls for so many points that the fingers moved. It counts the
/// way a wheel turns, and that's against the paper: pulling it down shows what's above.
pub(super) fn turned(points: i32) -> f64 {
    -f64::from(points)
}

/// How many points the fingers move for one notch of the wheel on X11, which only knows
/// notches. Browsers move a page about this far for one.
const POINTS_FOR_A_NOTCH: i32 = 50;
/// X11's buttons for the wheel: away from the hand, towards it, to the left and to the right.
const WHEEL_UP: u8 = 4;
const WHEEL_DOWN: u8 = 5;
const WHEEL_LEFT: u8 = 6;
const WHEEL_RIGHT: u8 = 7;

/// The wheel on X11, with what's left of scrolling that was less than a notch.
#[derive(Default)]
pub(super) struct Wheel {
    rest: (i32, i32),
}

impl Wheel {
    /// The wheel's buttons to click for so many points, and how often each.
    pub fn turn(&mut self, x: i32, y: i32) -> Vec<(u8, u32)> {
        let all = (self.rest.0.saturating_add(x), self.rest.1.saturating_add(y));
        self.rest = (all.0 % POINTS_FOR_A_NOTCH, all.1 % POINTS_FOR_A_NOTCH);
        let notches = (all.0 / POINTS_FOR_A_NOTCH, all.1 / POINTS_FOR_A_NOTCH);
        // A paper that's pulled down shows what's above, and pulled to the right what's on the
        // left.
        let down = (if notches.1 > 0 { WHEEL_UP } else { WHEEL_DOWN }, notches.1);
        let sideways = (
            if notches.0 > 0 {
                WHEEL_LEFT
            } else {
                WHEEL_RIGHT
            },
            notches.0,
        );
        let clicks = [down, sideways].into_iter();
        clicks
            .filter(|(_, times)| *times != 0)
            .map(|(button, times)| (button, times.unsigned_abs()))
            .collect()
    }
}

/// How many dots an inch has while X11 enlarges nothing.
const PLAIN_DPI: f64 = 96.;

/// How many pixels a point is on X11, from the settings that the desktop leaves there for every
/// program (`RESOURCE_MANAGER`), where `Xft.dpi` says how many dots an inch has. X11 counts in
/// pixels, and a finger should move the pointer as far across a sharp screen as across an
/// ordinary one. Nothing there, or anything odd, counts as nothing enlarged.
pub(super) fn x11_scale(settings: &str) -> f64 {
    let dpi = settings.lines().find_map(|line| {
        let (name, value) = line.split_once(':')?;
        (name.trim() == "Xft.dpi").then(|| value.trim().parse::<f64>().ok())?
    });
    match dpi.map(|dpi| dpi / PLAIN_DPI) {
        Some(scale) if (0.5..=8.).contains(&scale) => scale,
        _ => 1.,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_desktop_gets_the_way_it_offers() {
        let session = |has_wayland, has_x11, makes_up_devices| Session {
            has_wayland,
            has_x11,
            makes_up_devices,
        };
        // Sway and Hyprland. They have `DISPLAY` too, for older programs.
        assert_eq!(session(true, true, true).way(), Some(Way::Wlroots));
        // GNOME and KDE on Wayland.
        assert_eq!(session(true, true, false).way(), Some(Way::Portal));
        assert_eq!(session(true, false, false).way(), Some(Way::Portal));
        // Any desktop on X11, also GNOME and KDE there.
        assert_eq!(session(false, true, false).way(), Some(Way::X11));
        // Started without a desktop.
        assert_eq!(Session::default().way(), None);
    }

    #[test]
    fn no_two_keys_have_the_same_number() {
        for (place, key) in Named::ALL.iter().enumerate() {
            for other in &Named::ALL[place + 1..] {
                assert_ne!(key.code(), other.code(), "{key:?} and {other:?}");
                assert_ne!(key.sym(), other.sym(), "{key:?} and {other:?}");
                assert_ne!(key.name(), other.name(), "{key:?} and {other:?}");
            }
            assert!(key.code() + LAYOUT_COUNTS_FROM <= 255);
        }
        // The letters' keys are all different, none is a named key's or one that's kept free,
        // and a layout has room for all of them.
        let letters: Vec<u32> = (0..).map_while(letter_code).collect();
        assert_eq!(letters.len(), ALWAYS_COUNT + room());
        assert!(room() >= 100);
        assert_eq!(letter_code(letters.len()), None);
        for (place, code) in letters.iter().enumerate() {
            assert!(!letters[place + 1..].contains(code));
            assert!(Named::ALL.iter().all(|key| key.code() != *code));
            assert!(!NOT_FOR_LETTERS.contains(code));
            assert!((2..=LAST_KEY).contains(code));
        }
        assert_eq!(ALWAYS.count(), ALWAYS_COUNT);
        assert_ne!(button_code(Button::Left), button_code(Button::Right));
        assert_ne!(x11_button(Button::Left), x11_button(Button::Right));
    }

    #[test]
    fn a_letter_means_the_same_in_any_language() {
        assert_eq!(letter_sym('a'), Some(0x61));
        assert_eq!(letter_sym(' '), Some(0x20));
        assert_eq!(letter_sym('ë'), Some(0xeb));
        assert_eq!(letter_sym('’'), Some(0x0100_2019));
        assert_eq!(letter_sym('📷'), Some(0x0101_f4f7));
        // The engine lets none of these through, and here they'd be keys.
        assert_eq!(letter_sym('\n'), None);
        assert_eq!(letter_sym('\u{7f}'), None);
        assert_eq!(letter_sym('\u{85}'), None);
    }

    fn letters(text: &str) -> Vec<char> {
        text.chars().collect()
    }

    #[test]
    fn ordinary_typing_never_changes_the_layout() {
        let mut keyboard = Letters::default();
        let before = keyboard.layout();
        assert!(!keyboard.make_room(&letters("Hunter2 is ~not~ my {password}!")));
        assert_eq!(keyboard.layout(), before);
        // Every one of them has a key from the start, and always the same one.
        assert_eq!(keyboard.code(' '), letter_code(0));
        assert_eq!(keyboard.code('~'), letter_code(ALWAYS_COUNT - 1));
        assert!(ALWAYS.clone().all(|letter| keyboard.code(letter).is_some()));
    }

    #[test]
    fn other_letters_get_a_key_and_the_layout_does_not_say_in_which_order() {
        let mut keyboard = Letters::default();
        assert!(keyboard.make_room(&letters("Zoë’s 📷")));
        let one_way = keyboard.layout();
        assert!(keyboard.code('ë').is_some() && keyboard.code('📷').is_some());
        assert_eq!(keyboard.code('ü'), None);
        // The same letters again need no new layout.
        assert!(!keyboard.make_room(&letters("📷’ë")));
        // Typed the other way round, the layout is the same.
        let mut other = Letters::default();
        assert!(other.make_room(&letters("📷")));
        assert!(other.make_room(&letters("’ë")));
        assert_eq!(other.layout(), one_way);
        // What isn't a letter gets no key.
        assert!(!keyboard.make_room(&['\n']));
        assert_eq!(keyboard.code('\n'), None);
    }

    #[test]
    fn the_keyboard_starts_over_when_its_keys_run_out() {
        let mut keyboard = Letters::default();
        let room = room();
        let many: Vec<char> = ('\u{4e00}'..).take(room).collect();
        assert!(keyboard.make_room(&many));
        assert_eq!(
            keyboard.code(many[room - 1]),
            letter_code(ALWAYS_COUNT + room - 1)
        );
        assert!(keyboard.make_room(&letters("éü")));
        assert_eq!(keyboard.code('é'), letter_code(ALWAYS_COUNT));
        assert_eq!(keyboard.code('ü'), letter_code(ALWAYS_COUNT + 1));
        assert_eq!(keyboard.code(many[0]), None);
        // The English ones are still there.
        assert_eq!(
            keyboard.code('a'),
            letter_code(('a' as usize) - (' ' as usize))
        );
        // More than there's room for: what fits gets a key, and no number goes past the last.
        let too_many: Vec<char> = ('\u{4e00}'..).take(room + 5).collect();
        assert!(keyboard.make_room(&too_many));
        assert!(keyboard.code(too_many[room - 1]).is_some());
        assert_eq!(keyboard.code(too_many[room]), None);
        assert!(keyboard.layout().matches("key <").count() <= 247);
    }

    #[test]
    fn the_layout_names_every_key_once() {
        let mut keyboard = Letters::default();
        keyboard.make_room(&letters("é📷"));
        let layout = keyboard.layout();
        // Enter is 28 for Linux, and a layout counts eight higher.
        assert!(layout.contains("<K28> = 36;\n"));
        assert!(layout.contains("key <K28> { [ Return ] };\n"));
        assert!(layout.contains("key <K164> { [ XF86AudioPlay ] };\n"));
        // The space is the first letter, on the first key that's free.
        assert!(layout.contains("<K2> = 10;\n"));
        assert!(layout.contains("key <K2> { [ U0020 ] };\n"));
        let key = |letter| keyboard.code(letter).unwrap();
        assert!(layout.contains(&format!("key <K{}> {{ [ U0061 ] }};\n", key('a'))));
        assert!(layout.contains(&format!("key <K{}> {{ [ U00E9 ] }};\n", key('é'))));
        assert!(layout.contains(&format!("key <K{}> {{ [ U1F4F7 ] }};\n", key('📷'))));
        let keys = layout.matches("key <").count();
        assert_eq!(keys, Named::ALL.len() + ALWAYS_COUNT + 2);
        assert_eq!(layout.matches("> = ").count(), keys);
        // As many braces close as open, and the text ends where the layout does.
        assert_eq!(layout.matches('{').count(), layout.matches('}').count());
        assert!(layout.starts_with("xkb_keymap {\n") && layout.ends_with("};\n};\n"));
    }

    #[test]
    fn the_wheel_turns_against_the_paper() {
        assert_eq!(turned(12), -12.);
        assert_eq!(turned(-3), 3.);

        let mut wheel = Wheel::default();
        // Less than a notch waits.
        assert_eq!(wheel.turn(0, 30), []);
        assert_eq!(wheel.turn(0, 30), [(WHEEL_UP, 1)]);
        // Ten were left, and they count against going the other way.
        assert_eq!(wheel.turn(0, -110), [(WHEEL_DOWN, 2)]);
        assert_eq!(wheel.turn(0, 0), []);
        let mut wheel = Wheel::default();
        assert_eq!(wheel.turn(100, -50), [(WHEEL_DOWN, 1), (WHEEL_LEFT, 2)]);
        assert_eq!(wheel.turn(-60, 0), [(WHEEL_RIGHT, 1)]);
        // A number can be anything.
        assert_eq!(wheel.turn(i32::MAX, i32::MIN).len(), 2);
    }

    #[test]
    fn a_sharp_screen_on_x11_counts_more_pixels_for_a_point() {
        assert_eq!(x11_scale("Xft.dpi:\t192\nXft.hinting:\t1\n"), 2.);
        assert_eq!(x11_scale("*customization: -color\nXft.dpi: 120\n"), 1.25);
        assert_eq!(x11_scale("Xcursor.size:\t24\n"), 1.);
        assert_eq!(x11_scale(""), 1.);
        // Odd numbers, and something that only looks like it.
        assert_eq!(x11_scale("Xft.dpi: 0\n"), 1.);
        assert_eq!(x11_scale("Xft.dpi: lots\n"), 1.);
        assert_eq!(x11_scale("Xft.dpi: 96000\n"), 1.);
        assert_eq!(x11_scale("NotXft.dpi: 192\n"), 1.);
    }
}
