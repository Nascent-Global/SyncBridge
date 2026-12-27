//! Tells Windows to move the pointer, click, scroll and press keys, through `SendInput`. Its
//! functions and structures are declared here as they are in `winuser.h`, so no library is added
//! for them. None of this was ever run on Windows.
//!
//! Windows asks nobody before a program does this, so there's nothing to allow. What it doesn't
//! let through is said on the Remote screen: a window that runs as administrator, and the
//! sign-in screen.
//!
//! Places are counted here as on a Mac, in points: pixels divided by how much Windows enlarges
//! everything on its main screen. That way a finger moves the pointer as far across a sharp
//! screen as across an ordinary one.

// Only Windows uses what's in here. The tests elsewhere don't reach all of it.
#![cfg_attr(not(windows), allow(dead_code))]

use std::cell::Cell;
use std::mem::size_of;
use std::ptr::{null, null_mut};
use std::time::{Duration, Instant};

use syncbridge_core::net::MediaKey;

use super::{Button, Event, Key, Point, Screen, Sound, System, TypingKey};
use crate::windows::{Bool, Handle, from_wide};

/// `MOUSEINPUT` from `winuser.h`.
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct MouseInput {
    x: i32,
    y: i32,
    /// How far the wheel turned.
    data: u32,
    flags: u32,
    time: u32,
    extra: usize,
}

/// `KEYBDINPUT` from `winuser.h`.
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct KeyInput {
    /// Which key, by Windows' number for it. Zero when `scan` is a letter.
    key: u16,
    scan: u16,
    flags: u32,
    time: u32,
    extra: usize,
}

/// The mouse's part is the biggest of the three that Windows knows, so the third isn't needed
/// to make this the right size.
#[repr(C)]
#[derive(Clone, Copy)]
union What {
    mouse: MouseInput,
    key: KeyInput,
}

/// `INPUT` from `winuser.h`: one thing that a mouse or a keyboard does.
#[repr(C)]
#[derive(Clone, Copy)]
struct Input {
    kind: u32,
    what: What,
}

/// `POINT` and `RECT` from `windef.h`.
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Pixel {
    x: i32,
    y: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Rect {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

/// What Windows calls for each screen: the screen, something to draw with, where it is, and what
/// was handed in. Yes goes on to the next one.
type EachScreen = unsafe extern "system" fn(Handle, Handle, *mut Rect, isize) -> Bool;

#[cfg_attr(windows, link(name = "user32"))]
unsafe extern "system" {
    fn SendInput(count: u32, inputs: *const Input, size_of_one: i32) -> u32;
    fn GetCursorPos(at: *mut Pixel) -> Bool;
    fn GetSystemMetrics(which: i32) -> i32;
    fn GetAsyncKeyState(key: i32) -> i16;
    fn GetDoubleClickTime() -> u32;
    fn GetDpiForSystem() -> u32;
    fn EnumDisplayMonitors(
        drawing: Handle,
        within: *const Rect,
        each: Option<EachScreen>,
        handed_in: isize,
    ) -> Bool;
    fn OpenInputDesktop(flags: u32, inherits: Bool, may: u32) -> Handle;
    fn CloseDesktop(desktop: Handle) -> Bool;
    fn GetUserObjectInformationW(
        object: Handle,
        which: i32,
        answer: *mut std::ffi::c_void,
        room_in_bytes: u32,
        needed: *mut u32,
    ) -> Bool;
}

// By the name of the file it's in, which needs no list of what's in it at build time: Microsoft
// names another list for this one than for the rest of `kernel32`.
#[cfg_attr(windows, link(name = "kernel32", kind = "raw-dylib"))]
unsafe extern "system" {
    /// How long Windows has been awake, in units of 100 nanoseconds. It stands still while the
    /// computer sleeps.
    fn QueryUnbiasedInterruptTime(awake: *mut u64) -> Bool;
}

/// `INPUT_MOUSE` and `INPUT_KEYBOARD`.
const MOUSE: u32 = 0;
const KEYBOARD: u32 = 1;
/// `MOUSEEVENTF_MOVE` and the others. `ABSOLUTE` with `WHOLE_DESKTOP` says that the place is
/// counted across all screens together, from 0 to 65535 each way.
const MOVE: u32 = 0x0001;
const LEFT_DOWN: u32 = 0x0002;
const LEFT_UP: u32 = 0x0004;
const RIGHT_DOWN: u32 = 0x0008;
const RIGHT_UP: u32 = 0x0010;
const WHEEL: u32 = 0x0800;
const WHEEL_SIDEWAYS: u32 = 0x1000;
const WHOLE_DESKTOP: u32 = 0x4000;
const ABSOLUTE: u32 = 0x8000;
/// `KEYEVENTF_EXTENDEDKEY`, `KEYEVENTF_KEYUP` and `KEYEVENTF_UNICODE`. The first tells the arrows
/// beside the letters from the ones on the number pad. The last says that the event carries a
/// letter instead of a key.
const NOT_NUMBER_PAD: u32 = 0x0001;
const KEY_UP: u32 = 0x0002;
const LETTER: u32 = 0x0004;
/// `VK_BACK`, `VK_RETURN`, `VK_ESCAPE`, `VK_LEFT` and `VK_RIGHT`.
const BACKSPACE: u16 = 0x08;
const ENTER: u16 = 0x0D;
const ESCAPE: u16 = 0x1B;
const LEFT: u16 = 0x25;
const RIGHT: u16 = 0x27;
/// `SM_XVIRTUALSCREEN` and the three after it: where all screens together start, and how big
/// they are, in pixels.
const DESKTOP_LEFT: i32 = 76;
const DESKTOP_TOP: i32 = 77;
const DESKTOP_WIDTH: i32 = 78;
const DESKTOP_HEIGHT: i32 = 79;
/// `DESKTOP_SWITCHDESKTOP`: what's asked for to find out whether the desktop can be reached.
const SWITCH: u32 = 0x0100;
/// `UOI_NAME`: what a desktop is called.
const NAME: i32 = 2;
/// What Windows calls the desktop that people work on. The lock and the sign-in screen are on
/// one called "Winlogon", and a screen saver has its own.
const EVERYDAY: &str = "Default";
/// How many dots an inch has while Windows enlarges nothing (`USER_DEFAULT_SCREEN_DPI`).
const PLAIN_DPI: f64 = 96.;
/// How far the wheel turns for one point that the fingers move, in fifths of the unit Windows
/// counts in. One notch is 120 of those units (`WHEEL_DELTA`), and browsers move a page 100
/// points for it, so six fifths move the page as far as the fingers went.
const FIFTHS_FOR_A_POINT: i32 = 6;
/// More screens than anyone has.
const MOST_SCREENS: usize = 32;
/// How long the answer about the lock is good for.
const LOOK_AGAIN: Duration = Duration::from_millis(100);
/// How far the two clocks have to come apart between two looks to count as sleep. They're read
/// a moment after each other and count in different steps, which is far less than this, and no
/// computer sleeps and wakes in less.
const SLEPT: Duration = Duration::from_secs(1);

/// One thread at a time has it.
pub(super) struct Windows {
    /// How many pixels a point is.
    scale: f64,
    locked: Option<(bool, Instant)>,
    /// Less than one step of the wheel that's left from scrolling, down and sideways, in fifths.
    rest: (i32, i32),
}

impl Windows {
    pub fn new() -> Self {
        // SAFETY: takes nothing and returns a number.
        let dpi = f64::from(unsafe { GetDpiForSystem() });
        Self {
            scale: scale_for(dpi),
            locked: None,
            rest: (0, 0),
        }
    }

    fn pixels(&self, points: f64) -> i32 {
        (points * self.scale).round() as i32
    }

    fn points(&self, pixels: i32) -> f64 {
        f64::from(pixels) / self.scale
    }

    /// The pointer goes to this place, counted across all screens together.
    fn go(&self, to: Point) {
        // SAFETY: each takes one of its own numbers and returns pixels.
        let (left, top, width, height) = unsafe {
            (
                GetSystemMetrics(DESKTOP_LEFT),
                GetSystemMetrics(DESKTOP_TOP),
                GetSystemMetrics(DESKTOP_WIDTH),
                GetSystemMetrics(DESKTOP_HEIGHT),
            )
        };
        let x = across(self.pixels(to.x), left, width);
        let y = across(self.pixels(to.y), top, height);
        if let Some((x, y)) = x.zip(y) {
            send(&[mouse(MOVE | ABSOLUTE | WHOLE_DESKTOP, x, y, 0)]);
        }
    }

    /// Turns the wheel for so many points. What's less than a step waits for the next time.
    fn turn(&mut self, x: i32, y: i32) {
        // A paper that's pulled down shows what's above, which is the wheel turned away from
        // the hand: more. Pulled to the right it shows what's on the left, and that's less.
        let down = self
            .rest
            .0
            .saturating_add(y.saturating_mul(FIFTHS_FOR_A_POINT));
        let sideways = self
            .rest
            .1
            .saturating_sub(x.saturating_mul(FIFTHS_FOR_A_POINT));
        self.rest = (down % 5, sideways % 5);
        let mut inputs = Vec::new();
        if down / 5 != 0 {
            inputs.push(mouse(WHEEL, 0, 0, down / 5));
        }
        if sideways / 5 != 0 {
            inputs.push(mouse(WHEEL_SIDEWAYS, 0, 0, sideways / 5));
        }
        send(&inputs);
    }
}

impl System for Windows {
    /// Never while the lock or the sign-in screen is in front. Otherwise Windows asks nobody.
    fn is_allowed(&mut self) -> bool {
        !remembered(&mut self.locked, LOOK_AGAIN, is_locked)
    }

    fn pointer(&mut self) -> Option<Point> {
        let mut at = Pixel::default();
        // SAFETY: there's room for the one place that Windows writes.
        let is_known = unsafe { GetCursorPos(&mut at) } != 0;
        is_known.then(|| Point {
            x: self.points(at.x),
            y: self.points(at.y),
        })
    }

    fn screens(&mut self) -> Vec<Screen> {
        let mut places: Vec<Rect> = Vec::new();
        // SAFETY: `each_screen` is what Windows wants to call, and what's handed in is the list
        // above, which outlives the call and is only used by `each_screen` during it.
        unsafe {
            let list = &raw mut places as isize;
            EnumDisplayMonitors(null_mut(), null(), Some(each_screen), list);
        }
        let screens = places.iter().map(|place| Screen {
            from: Point {
                x: self.points(place.left),
                y: self.points(place.top),
            },
            width: self.points(place.right.saturating_sub(place.left)),
            height: self.points(place.bottom.saturating_sub(place.top)),
        });
        screens
            .filter(|screen| screen.width >= 1. && screen.height >= 1.)
            .collect()
    }

    fn post(&mut self, event: Event) {
        match event {
            // A button that's held makes it a drag by itself.
            Event::Move { to, .. } => self.go(to),
            // Where the pointer is. Windows counts a second click as a double click by itself.
            Event::Button {
                button, is_down, ..
            } => send(&[mouse(button_flag(button, is_down), 0, 0, 0)]),
            Event::Scroll { x, y } => self.turn(x, y),
            Event::Key { key, is_down } => send(&[arrow(key, is_down)]),
            Event::Media { key, is_down } => send(&[media(key, is_down)]),
        }
    }

    /// Each unit goes as a key press that carries a letter instead of a key, which is how
    /// Windows takes letters from any language: whatever keyboard layout is chosen has no say in
    /// it. Such a press is no key that a shortcut could be made of, also not while someone holds
    /// Ctrl on the real keyboard.
    fn type_text(&mut self, text: &[u16]) {
        let presses = text.iter().flat_map(|unit| {
            [
                keyboard(0, *unit, LETTER),
                keyboard(0, *unit, LETTER | KEY_UP),
            ]
        });
        send(&presses.collect::<Vec<_>>());
    }

    /// Unlike on a Mac, a key that someone holds on the real keyboard counts with it: Windows has
    /// no way to press Enter without it.
    fn tap(&mut self, key: TypingKey) {
        let key = match key {
            TypingKey::Enter => ENTER,
            TypingKey::Backspace => BACKSPACE,
        };
        send(&[keyboard(key, 0, 0), keyboard(key, 0, KEY_UP)]);
    }

    /// Windows' volume isn't set from here yet. The phone is never told how loud this computer
    /// is (`Link::set_volume`), so it has no slider and doesn't ask. The keys for louder, softer
    /// and mute are media keys, and those work.
    fn set_sound(&mut self, _: Sound) {}
}

/// Windows calls this for each screen while `screens` waits.
unsafe extern "system" fn each_screen(_: Handle, _: Handle, place: *mut Rect, list: isize) -> Bool {
    // SAFETY: `list` is the list that `screens` handed in, which nobody else touches meanwhile,
    // and Windows says where the screen is or hands in nothing.
    let (places, place) = unsafe { (&mut *(list as *mut Vec<Rect>), place.as_ref()) };
    if let Some(place) = place {
        places.push(*place);
    }
    Bool::from(places.len() < MOST_SCREENS)
}

/// How many pixels a point is, from how many dots Windows counts in an inch. Anything odd counts
/// as nothing enlarged.
fn scale_for(dpi: f64) -> f64 {
    let scale = dpi / PLAIN_DPI;
    if (0.5..=8.).contains(&scale) {
        scale
    } else {
        1.
    }
}

/// A pixel as a share of everything from `from` on, `size` pixels long: from 0 to 65535, the way
/// Windows wants an absolute place. Windows turns it back by multiplying with the size and
/// dropping the last 16 bits, so this names the middle of the pixel. `None` off that stretch.
fn across(pixel: i32, from: i32, size: i32) -> Option<i32> {
    let within = i64::from(pixel) - i64::from(from);
    if size <= 0 || !(0..i64::from(size)).contains(&within) {
        return None;
    }
    let share = (within * 65536 + 32768) / i64::from(size);
    Some(share.min(65535) as i32)
}

fn mouse(flags: u32, x: i32, y: i32, wheel: i32) -> Input {
    let mouse = MouseInput {
        x,
        y,
        // Windows reads it as a number that can be less than nothing.
        data: wheel as u32,
        flags,
        ..MouseInput::default()
    };
    Input {
        kind: MOUSE,
        what: What { mouse },
    }
}

fn keyboard(key: u16, scan: u16, flags: u32) -> Input {
    // The mouse's part first, so that every byte of it is set: the keyboard's is shorter.
    let mut what = What {
        mouse: MouseInput::default(),
    };
    what.key = KeyInput {
        key,
        scan,
        flags,
        ..KeyInput::default()
    };
    Input {
        kind: KEYBOARD,
        what,
    }
}

fn button_flag(button: Button, is_down: bool) -> u32 {
    match (button, is_down) {
        (Button::Left, true) => LEFT_DOWN,
        (Button::Left, false) => LEFT_UP,
        (Button::Right, true) => RIGHT_DOWN,
        (Button::Right, false) => RIGHT_UP,
    }
}

/// The arrows to the right and left, which turn slides.
fn arrow(key: Key, is_down: bool) -> Input {
    let key = match key {
        Key::Next => RIGHT,
        Key::Back => LEFT,
    };
    let up = if is_down { 0 } else { KEY_UP };
    keyboard(key, 0, NOT_NUMBER_PAD | up)
}

/// A key for what's playing or how loud, which Windows has as keys like any other.
fn media(key: MediaKey, is_down: bool) -> Input {
    let up = if is_down { 0 } else { KEY_UP };
    keyboard(media_code(key), 0, NOT_NUMBER_PAD | up)
}

/// Windows' number for each of them: `VK_MEDIA_PLAY_PAUSE` and the others.
fn media_code(key: MediaKey) -> u16 {
    match key {
        MediaKey::Mute => 0xAD,
        MediaKey::VolumeDown => 0xAE,
        MediaKey::VolumeUp => 0xAF,
        MediaKey::Next => 0xB0,
        MediaKey::Previous => 0xB1,
        MediaKey::PlayPause => 0xB3,
    }
}

/// Hands them to Windows in one go, so that nothing from the real mouse or keyboard gets in
/// between.
fn send(inputs: &[Input]) {
    let Ok(count) = u32::try_from(inputs.len()) else {
        return;
    };
    if count != 0 {
        // SAFETY: there are `count` of them, each as big as Windows is told, and it only reads
        // them. What it doesn't let through is dropped, and there's nobody to tell.
        unsafe { SendInput(count, inputs.as_ptr(), size_of::<Input>() as i32) };
    }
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

/// Only looks at this one key, and never sees what anyone types. While a window that runs as
/// administrator is in front, Windows says that no key is down.
pub(super) fn escape_is_down() -> bool {
    // SAFETY: takes the number of a key. The answer is less than nothing while it's down.
    unsafe { GetAsyncKeyState(i32::from(ESCAPE)) < 0 }
}

thread_local! {
    /// The two clocks when this thread last looked.
    static LOOKED: Cell<Option<(Instant, u64)>> = const { Cell::new(None) };
}

/// Whether the computer slept since this thread last asked. Windows doesn't say that it's
/// asleep without a window to tell, so this notices that it was, right after it woke.
///
/// `Guard` in `control.rs` can't see it on Windows: it compares the clock on the wall with
/// `Instant`, and on Windows `Instant` is `QueryPerformanceCounter`, which goes on counting while
/// the computer sleeps, like the clock does. So here `Instant` is the clock that goes on, and it's
/// compared with the one that stands still in sleep.
pub(super) fn is_asleep() -> bool {
    let mut awake = 0;
    // SAFETY: there's room for the one number that Windows writes.
    if unsafe { QueryUnbiasedInterruptTime(&mut awake) } == 0 {
        return false;
    }
    let now = (Instant::now(), awake);
    let before = LOOKED.replace(Some(now));
    before.is_some_and(|before| has_slept(before, now))
}

/// Whether more time went by than the computer was awake for. Each look has the clock that goes
/// on in sleep, and the one that doesn't, in units of 100 nanoseconds.
fn has_slept(before: (Instant, u64), now: (Instant, u64)) -> bool {
    let passed = now.0.saturating_duration_since(before.0);
    let awake = Duration::from_nanos(now.1.saturating_sub(before.1).saturating_mul(100));
    passed > awake.saturating_add(SLEPT)
}

/// Whether the lock, the sign-in screen or Windows' question about an administrator is in front.
/// They're on a desktop of their own, which an ordinary program can't open.
///
/// Nobody has tried on Windows whether that's how it shows, so this only says no when it's
/// certain twice over: the desktop that takes what's typed can be opened, and it's the one
/// people work on, by its name. Anything else counts as locked, also when Windows doesn't say.
/// If this is wrong, the phone can't start the remote, and never that it works behind the lock.
pub(super) fn is_locked() -> bool {
    let mut name = [0_u16; 64];
    // SAFETY: asks for the desktop that takes what's typed right now. What comes back is checked,
    // and given back if it's there. Its name is written into the room it's told about, in bytes,
    // or not at all if it's longer.
    let is_named = unsafe {
        let desktop = OpenInputDesktop(0, 0, SWITCH);
        if desktop.is_null() {
            return true;
        }
        let mut needed = 0;
        let is_named = GetUserObjectInformationW(
            desktop,
            NAME,
            name.as_mut_ptr().cast(),
            size_of_val(&name) as u32,
            &mut needed,
        ) != 0;
        CloseDesktop(desktop);
        is_named
    };
    // The last unit stays zero, whatever was written.
    !(is_named && is_everyday(&from_wide(&name[..name.len() - 1])))
}

fn is_everyday(desktop: &str) -> bool {
    desktop.eq_ignore_ascii_case(EVERYDAY)
}

/// How soon a second click has to come, as someone chose it in Windows' settings.
pub(super) fn double_click_time() -> Duration {
    // SAFETY: takes nothing and returns milliseconds.
    let again = Duration::from_millis(u64::from(unsafe { GetDoubleClickTime() }));
    if (Duration::from_millis(100)..=Duration::from_secs(5)).contains(&again) {
        again
    } else {
        Duration::from_millis(500)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_structures_are_as_big_as_windows_says() {
        // For 64 bits, from the sizes in Microsoft's own description of each.
        assert_eq!(size_of::<MouseInput>(), 32);
        assert_eq!(size_of::<KeyInput>(), 24);
        assert_eq!(size_of::<Input>(), 40);
        assert_eq!(std::mem::offset_of!(Input, what), 8);
        assert_eq!(std::mem::offset_of!(MouseInput, extra), 24);
        assert_eq!(std::mem::offset_of!(KeyInput, flags), 4);
        assert_eq!(std::mem::offset_of!(KeyInput, extra), 16);
        assert_eq!(size_of::<Rect>(), 16);
        assert_eq!(size_of::<Pixel>(), 8);
    }

    #[test]
    fn a_place_is_named_so_that_windows_finds_the_same_pixel() {
        // What Windows does with the share it's given.
        let back = |share: i32, size: i32| (i64::from(share) * i64::from(size)) >> 16;
        for (from, size) in [(0, 1920), (-1920, 5760), (0, 1), (-300, 7), (0, 16384)] {
            for pixel in from..from + size {
                let share = across(pixel, from, size).unwrap();
                assert!((0..=65535).contains(&share));
                assert_eq!(
                    back(share, size),
                    i64::from(pixel - from),
                    "{pixel} of {size}"
                );
            }
            // Not on any screen.
            assert_eq!(across(from - 1, from, size), None);
            assert_eq!(across(from + size, from, size), None);
        }
        assert_eq!(across(0, 0, 0), None);
    }

    #[test]
    fn counts_in_points_like_a_mac() {
        assert_eq!(scale_for(96.), 1.);
        assert_eq!(scale_for(144.), 1.5);
        assert_eq!(scale_for(192.), 2.);
        // Windows said something that can't be.
        assert_eq!(scale_for(0.), 1.);
        assert_eq!(scale_for(f64::NAN), 1.);
    }

    #[test]
    fn knows_windows_number_for_each_media_key() {
        // As they are in `winuser.h`.
        let expected = [
            (MediaKey::PlayPause, 0xB3),
            (MediaKey::Next, 0xB0),
            (MediaKey::Previous, 0xB1),
            (MediaKey::VolumeUp, 0xAF),
            (MediaKey::VolumeDown, 0xAE),
            (MediaKey::Mute, 0xAD),
        ];
        for (key, code) in expected {
            assert_eq!(media_code(key), code, "{key:?}");
        }
        assert_eq!(MediaKey::ALL.len(), expected.len());
    }

    #[test]
    fn sleep_shows_as_time_that_the_computer_was_not_awake_for() {
        let start = Instant::now();
        // What the clock that stands still in sleep says after so many milliseconds awake.
        let awake = |milliseconds: u64| milliseconds * 10_000;
        let after = |milliseconds: u64| start + Duration::from_millis(milliseconds);
        // A tenth of a second later, awake all the while, also when one clock is a step behind.
        assert!(!has_slept((start, awake(0)), (after(100), awake(100))));
        assert!(!has_slept((start, awake(0)), (after(100), awake(84))));
        // The computer was busy, and the look came late.
        assert!(!has_slept((start, awake(0)), (after(900), awake(900))));
        // An hour went by, of which it was awake for a tenth of a second.
        assert!(has_slept(
            (start, awake(500)),
            (after(3_600_000), awake(600))
        ));
        // The shortest nap there is.
        assert!(has_slept((start, awake(0)), (after(1_200), awake(100))));
        assert!(!has_slept((start, awake(0)), (after(1_000), awake(100))));
        // A clock that went backwards says nothing.
        assert!(!has_slept((after(100), awake(100)), (start, awake(0))));
    }

    /// With something in Windows' place whose clock goes on, since nothing here slept.
    #[cfg(not(windows))]
    #[test]
    fn a_computer_that_stayed_awake_is_not_taken_for_one_that_slept() {
        // The first look has nothing to compare with.
        assert!(!is_asleep());
        assert!(!is_asleep());
        assert!(!is_asleep());
    }

    #[test]
    fn only_the_desktop_people_work_on_counts_as_open() {
        assert!(is_everyday("Default") && is_everyday("default"));
        for other in ["Winlogon", "Screen-saver", "Disconnect", "", "Default2"] {
            assert!(!is_everyday(other), "{other}");
        }
    }

    /// With something in Windows' place that names the desktop it's told to.
    #[cfg(not(windows))]
    #[test]
    fn anything_but_the_everyday_desktop_counts_as_locked() {
        use crate::windows::pretend;

        // It can't be opened, as behind the lock.
        pretend::set_desktop(None);
        assert!(is_locked());
        // It can be opened, and isn't the one people work on.
        for other in ["Winlogon", "Screen-saver", ""] {
            pretend::set_desktop(Some(other));
            assert!(is_locked(), "{other}");
        }
        // Its name doesn't fit, so Windows writes nothing.
        pretend::set_desktop(Some(&"Default".repeat(20)));
        assert!(is_locked());
        pretend::set_desktop(Some("Default"));
        assert!(!is_locked());
    }

    #[test]
    fn has_what_control_needs() {
        // `control.rs` asks for these by name where it's built for Windows.
        let _: fn() -> Windows = Windows::new;
        let _: fn() -> Duration = double_click_time;
        let _: fn() -> bool = escape_is_down;
        let _: fn() -> bool = is_asleep;
        let _: fn() -> bool = is_locked;
    }

    /// What Windows was handed, with something else in its place that keeps it.
    #[cfg(not(windows))]
    mod with_pretend_windows {
        use syncbridge_core::net::RemoteInput;

        use super::super::super::{Hand, Remote};
        use super::*;
        use crate::windows::pretend::{self, Sent};

        fn sent(does: impl FnOnce(&mut Windows)) -> Vec<Sent> {
            pretend::forget_inputs();
            does(&mut Windows::new());
            pretend::inputs()
        }

        fn key(key: u16, scan: u16, flags: u32) -> Sent {
            Sent::Key { key, scan, flags }
        }

        #[test]
        fn types_letters_from_any_language() {
            // The phone takes two units, and each one goes down and up.
            let text: Vec<u16> = "é📱".encode_utf16().collect();
            let typed = sent(|windows| windows.type_text(&text));
            let expected = [
                key(0, 0x00E9, LETTER),
                key(0, 0x00E9, LETTER | KEY_UP),
                key(0, 0xD83D, LETTER),
                key(0, 0xD83D, LETTER | KEY_UP),
                key(0, 0xDCF1, LETTER),
                key(0, 0xDCF1, LETTER | KEY_UP),
            ];
            assert_eq!(typed, expected);
            assert_eq!(sent(|windows| windows.type_text(&[])), []);
        }

        #[test]
        fn presses_the_keys_it_knows() {
            let enter = sent(|windows| windows.tap(TypingKey::Enter));
            assert_eq!(enter, [key(0x0D, 0, 0), key(0x0D, 0, KEY_UP)]);
            let backspace = sent(|windows| windows.tap(TypingKey::Backspace));
            assert_eq!(backspace, [key(0x08, 0, 0), key(0x08, 0, KEY_UP)]);
            let next = sent(|windows| {
                windows.post(Event::Key {
                    key: Key::Next,
                    is_down: true,
                });
                windows.post(Event::Key {
                    key: Key::Back,
                    is_down: false,
                });
            });
            assert_eq!(next, [key(0x27, 0, 1), key(0x25, 0, 1 | KEY_UP)]);
        }

        #[test]
        fn presses_the_keys_for_what_is_playing() {
            let pressed = sent(|windows| {
                for key in [MediaKey::PlayPause, MediaKey::VolumeUp] {
                    windows.post(Event::Media { key, is_down: true });
                    windows.post(Event::Media {
                        key,
                        is_down: false,
                    });
                }
            });
            let expected = [
                key(0xB3, 0, 1),
                key(0xB3, 0, 1 | KEY_UP),
                key(0xAF, 0, 1),
                key(0xAF, 0, 1 | KEY_UP),
            ];
            assert_eq!(pressed, expected);
            // The phone is never told how loud this computer is, and nothing is done if it
            // says so anyway.
            let nothing = sent(|windows| {
                windows.set_sound(Sound::Level(40));
                windows.set_sound(Sound::Muted(true));
            });
            assert_eq!(nothing, []);
        }

        #[test]
        fn clicks_where_the_pointer_is() {
            let click = |button, is_down| {
                sent(|windows| {
                    windows.post(Event::Button {
                        button,
                        is_down,
                        at: Point { x: 5., y: 5. },
                        clicks: 1,
                    });
                })
            };
            let flags = |flags| {
                [Sent::Mouse {
                    flags,
                    x: 0,
                    y: 0,
                    wheel: 0,
                }]
            };
            assert_eq!(click(Button::Left, true), flags(LEFT_DOWN));
            assert_eq!(click(Button::Left, false), flags(LEFT_UP));
            assert_eq!(click(Button::Right, true), flags(RIGHT_DOWN));
            assert_eq!(click(Button::Right, false), flags(RIGHT_UP));
        }

        #[test]
        fn the_wheel_follows_the_fingers() {
            let wheel = |flags, wheel| Sent::Mouse {
                flags,
                x: 0,
                y: 0,
                wheel,
            };
            // Down by 100 points is one notch away from the hand, and a little more.
            let down = sent(|windows| windows.post(Event::Scroll { x: 0, y: 100 }));
            assert_eq!(down, [wheel(WHEEL, 120)]);
            let up = sent(|windows| windows.post(Event::Scroll { x: 0, y: -10 }));
            assert_eq!(up, [wheel(WHEEL, -12)]);
            // To the right is the wheel to the left.
            let right = sent(|windows| windows.post(Event::Scroll { x: 10, y: 0 }));
            assert_eq!(right, [wheel(WHEEL_SIDEWAYS, -12)]);
            // What's left over from a small step counts with the next one.
            let slow = sent(|windows| {
                for _ in 0..5 {
                    windows.post(Event::Scroll { x: 0, y: 1 });
                }
            });
            let steps = [1, 1, 1, 1, 2].map(|step| wheel(WHEEL, step));
            assert_eq!(slow, steps);
            // Nothing is sent for less than one step.
            let nothing = sent(|windows| {
                windows.rest = (4, -4);
                windows.post(Event::Scroll { x: 0, y: 0 });
            });
            assert_eq!(nothing, []);
        }

        #[test]
        fn knows_the_screens_and_the_pointer_in_points() {
            // Two screens side by side, 1920 by 1080 each, the second a little lower, and
            // everything enlarged by half.
            pretend::set_dpi(144);
            pretend::set_pointer(300, 150);
            let mut windows = Windows::new();
            assert_eq!(windows.pointer(), Some(Point { x: 200., y: 100. }));
            let screens = windows.screens();
            let first = Screen {
                from: Point { x: 0., y: 0. },
                width: 1280.,
                height: 720.,
            };
            let second = Screen {
                from: Point { x: 1280., y: 200. },
                width: 1280.,
                height: 720.,
            };
            assert_eq!(screens, [first, second]);
            pretend::set_dpi(96);
        }

        #[test]
        fn the_pointer_goes_where_the_hand_says() {
            pretend::set_dpi(96);
            pretend::set_pointer(100, 100);
            pretend::forget_inputs();
            let remote = Remote::new(Hand::new(Duration::from_millis(500)), Windows::new());
            assert!(remote.take(&RemoteInput::Move { dx: 10., dy: 5. }));
            // Twice as far as the finger, to pixel 120 and 110 of a desktop 3840 by 1380.
            let x = across(120, 0, 3840).unwrap();
            let y = across(110, 0, 1380).unwrap();
            let flags = MOVE | ABSOLUTE | WHOLE_DESKTOP;
            assert_eq!(
                pretend::inputs(),
                [Sent::Mouse {
                    flags,
                    x,
                    y,
                    wheel: 0
                }]
            );

            // Behind the lock nothing new is done.
            pretend::forget_inputs();
            pretend::set_desktop(None);
            let remote = Remote::new(Hand::new(Duration::from_millis(500)), Windows::new());
            assert!(remote.take(&RemoteInput::Move { dx: 10., dy: 5. }));
            assert_eq!(pretend::inputs(), []);
            assert!(is_locked());
            pretend::set_desktop(Some("Default"));
            assert!(!is_locked());
        }
    }
}
