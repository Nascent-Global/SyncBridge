//! Tells macOS to move the pointer, click, scroll and press keys, through CoreGraphics. Its
//! functions are declared here as they are in C (`CGEvent.h`, `CGEventTypes.h`,
//! `CGDirectDisplay.h`), so no library is added for them.
//!
//! The keys for what's playing aren't ordinary keys: macOS has no key code for them. The
//! keyboard's own send an event of another kind, and so does this, made by AppKit (`NSEvent`).

use std::ffi::c_void;
use std::ptr::{NonNull, null_mut};
use std::time::{Duration, Instant};

use objc2::encode::{Encoding, RefEncode};
use objc2::rc::{Retained, autoreleasepool};
use objc2::runtime::AnyObject;
use objc2_foundation::{NSPoint, NSString};
use syncbridge_core::net::MediaKey;

use super::{Button, Event, Key, Point, Screen, Sound, System, TypingKey, sound};
use crate::permissions::accessibility;

#[repr(C)]
#[derive(Clone, Copy)]
struct CGPoint {
    x: f64,
    y: f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct CGRect {
    origin: CGPoint,
    width: f64,
    height: f64,
}

type Ref = *mut c_void;

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    fn CGEventSourceCreate(state: i32) -> Ref;
    fn CGEventCreate(source: Ref) -> Ref;
    fn CGEventGetLocation(event: Ref) -> CGPoint;
    fn CGEventCreateMouseEvent(source: Ref, kind: u32, at: CGPoint, button: u32) -> Ref;
    fn CGEventCreateScrollWheelEvent2(
        source: Ref,
        unit: u32,
        wheels: u32,
        up: i32,
        left: i32,
        third: i32,
    ) -> Ref;
    fn CGEventCreateKeyboardEvent(source: Ref, key: u16, is_down: bool) -> Ref;
    fn CGEventSetIntegerValueField(event: Ref, field: u32, value: i64);
    fn CGEventKeyboardSetUnicodeString(event: Ref, length: usize, text: *const u16);
    fn CGEventSetFlags(event: Ref, flags: u64);
    fn CGEventPost(tap: u32, event: Ref);
    fn CGGetActiveDisplayList(most: u32, displays: *mut u32, count: *mut u32) -> i32;
    fn CGDisplayBounds(display: u32) -> CGRect;
    fn CGMainDisplayID() -> u32;
    fn CGDisplayIsAsleep(display: u32) -> u32;
    fn CGEventSourceKeyState(state: i32, key: u16) -> bool;
    fn CGSessionCopyCurrentDictionary() -> Ref;
}

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    fn CFRelease(object: Ref);
    fn CFRetain(object: Ref) -> Ref;
}

/// A `CGEvent` as Objective-C names it, for what `NSEvent` hands over.
#[repr(C)]
struct CGEvent {
    _nothing: [u8; 0],
}

// SAFETY: that's what `-[NSEvent CGEvent]` says it returns a pointer to.
unsafe impl RefEncode for CGEvent {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Encoding::Struct("__CGEvent", &[]));
}

/// `NSEventTypeSystemDefined`, and the subtype that the keyboard's special keys have
/// (`NX_SUBTYPE_AUX_CONTROL_BUTTONS`).
const SYSTEM_DEFINED: usize = 14;
const SPECIAL_KEY: i16 = 8;
/// What such an event says about its key: down or up (`NX_KEYDOWN`, `NX_KEYUP`).
const WENT_DOWN: isize = 0xa;
const CAME_UP: isize = 0xb;

/// `kCGHIDEventTap`: where a real mouse's events come in.
const LIKE_A_MOUSE: u32 = 0;
/// `kCGEventSourceStatePrivate`: a key someone holds on the real keyboard doesn't mix with ours.
const PRIVATE: i32 = -1;
/// `kCGEventSourceStateHIDSystemState`: the real keyboards.
const REAL_KEYS: i32 = 1;
/// `kVK_Escape`.
const ESCAPE: u16 = 0x35;
/// `kCGScrollEventUnitPixel`.
const PIXELS: u32 = 0;
/// `kCGMouseEventClickState`, `kCGMouseEventDeltaX` and `kCGMouseEventDeltaY`.
const CLICKS: u32 = 1;
const BY_X: u32 = 4;
const BY_Y: u32 = 5;
/// How long the answer about the permission is good for. Asking for every step would be a lot.
const ASK_AGAIN: Duration = Duration::from_secs(1);
/// The same about the lock. That's cheaper to ask, and matters more.
const LOOK_AGAIN: Duration = Duration::from_millis(100);

/// Something CoreGraphics made and handed over. It gives it back.
struct Owned(NonNull<c_void>);

impl Owned {
    /// `None` if it couldn't be made.
    fn new(made: Ref) -> Option<Self> {
        NonNull::new(made).map(Self)
    }

    fn get(&self) -> Ref {
        self.0.as_ptr()
    }
}

impl Drop for Owned {
    fn drop(&mut self) {
        // SAFETY: it came from a function with "Create" in its name, so it's ours to release, and
        // nobody else has it.
        unsafe { CFRelease(self.get()) }
    }
}

// SAFETY: CoreGraphics' objects can be used on any thread, one at a time, and `Remote` has a lock
// around the only one that's kept.
unsafe impl Send for Owned {}

/// One thread at a time has it.
pub(super) struct Mac {
    source: Option<Owned>,
    allowed: Option<(bool, Instant)>,
    locked: Option<(bool, Instant)>,
}

impl Mac {
    pub fn new() -> Self {
        Self {
            // SAFETY: takes one of its own numbers. Without a source, events have none.
            source: Owned::new(unsafe { CGEventSourceCreate(PRIVATE) }),
            allowed: None,
            locked: None,
        }
    }

    fn source(&self) -> Ref {
        self.source.as_ref().map_or(null_mut(), Owned::get)
    }

    /// `None` if macOS couldn't make it. Making one needs no permission, only posting it does.
    fn event(&self, event: Event) -> Option<Owned> {
        // SAFETY: the source is ours or null, which these allow. The numbers are the ones in
        // Apple's headers. What comes back is checked before its fields are set.
        unsafe {
            match event {
                Event::Move { to, by, held } => {
                    let made = mouse(self.source(), move_kind(held), to, held);
                    let event = Owned::new(made)?;
                    // Games and drawing apps look at these and not at the place.
                    CGEventSetIntegerValueField(event.get(), BY_X, by.x.round() as i64);
                    CGEventSetIntegerValueField(event.get(), BY_Y, by.y.round() as i64);
                    Some(event)
                }
                Event::Button {
                    button,
                    is_down,
                    at,
                    clicks,
                } => {
                    let kind = button_kind(button, is_down);
                    let event = Owned::new(mouse(self.source(), kind, at, Some(button)))?;
                    CGEventSetIntegerValueField(event.get(), CLICKS, clicks);
                    Some(event)
                }
                // More is up and left, which is where a paper goes that's pulled down and right.
                Event::Scroll { x, y } => Owned::new(CGEventCreateScrollWheelEvent2(
                    self.source(),
                    PIXELS,
                    2,
                    y,
                    x,
                    0,
                )),
                Event::Key { key, is_down } => Owned::new(CGEventCreateKeyboardEvent(
                    self.source(),
                    key_code(key),
                    is_down,
                )),
                Event::Media { key, is_down } => media_event(key, is_down),
            }
        }
    }
}

/// What the keyboard's own key for this sends. `None` if AppKit couldn't make it.
fn media_event(key: MediaKey, is_down: bool) -> Option<Owned> {
    let state = if is_down { WENT_DOWN } else { CAME_UP };
    let about_key = (media_code(key) << 16) | (state << 8);
    // This runs on a thread of its own, which has nowhere to put what AppKit hands out.
    autoreleasepool(|_| {
        // SAFETY: a class method that takes these and returns an event or nothing. The numbers
        // are the ones a keyboard sends (`IOLLEvent.h`). The event's `CGEvent` belongs to the
        // event, so it's kept before the event goes.
        unsafe {
            let event: Option<Retained<AnyObject>> = objc2::msg_send![
                objc2::class!(NSEvent),
                otherEventWithType: SYSTEM_DEFINED,
                location: NSPoint::new(0., 0.),
                modifierFlags: (state as usize) << 8,
                timestamp: 0f64,
                windowNumber: 0isize,
                context: None::<&AnyObject>,
                subtype: SPECIAL_KEY,
                data1: about_key,
                data2: -1isize,
            ];
            let made: *mut CGEvent = objc2::msg_send![&*event?, CGEvent];
            // AppKit may have none for it, and keeping nothing would end the program.
            let made = NonNull::new(made)?;
            Owned::new(CFRetain(made.as_ptr().cast()))
        }
    })
}

/// `NX_KEYTYPE_PLAY` and the others, from `ev_keymap.h`.
fn media_code(key: MediaKey) -> isize {
    match key {
        MediaKey::VolumeUp => 0,
        MediaKey::VolumeDown => 1,
        MediaKey::Mute => 7,
        MediaKey::PlayPause => 16,
        MediaKey::Next => 17,
        MediaKey::Previous => 18,
    }
}

impl System for Mac {
    /// Never on the lock or the login window, whatever the permission says.
    fn is_allowed(&mut self) -> bool {
        !remembered(&mut self.locked, LOOK_AGAIN, is_locked)
            && remembered(&mut self.allowed, ASK_AGAIN, accessibility::is_allowed)
    }

    fn pointer(&mut self) -> Option<Point> {
        // SAFETY: a new event has the pointer's place. It's checked before it's read.
        let CGPoint { x, y } = unsafe {
            let now = Owned::new(CGEventCreate(null_mut()))?;
            CGEventGetLocation(now.get())
        };
        Some(Point { x, y })
    }

    fn screens(&mut self) -> Vec<Screen> {
        const MOST: usize = 32;
        let mut displays = [0; MOST];
        let mut count = 0;
        // SAFETY: there's room for as many as it's told, and it writes how many there are.
        let error =
            unsafe { CGGetActiveDisplayList(MOST as u32, displays.as_mut_ptr(), &mut count) };
        if error != 0 {
            return Vec::new();
        }
        let count = MOST.min(count as usize);
        let bounds = displays[..count].iter().map(|display| {
            // SAFETY: takes a number. For a screen that was just unplugged it's an empty place.
            unsafe { CGDisplayBounds(*display) }
        });
        bounds
            .filter(|place| place.width >= 1. && place.height >= 1.)
            .map(|place| Screen {
                from: Point {
                    x: place.origin.x,
                    y: place.origin.y,
                },
                width: place.width,
                height: place.height,
            })
            .collect()
    }

    fn post(&mut self, event: Event) {
        if let Some(event) = self.event(event) {
            // SAFETY: the event is ours and there. Without the permission macOS ignores it.
            unsafe { CGEventPost(LIKE_A_MOUSE, event.get()) }
        }
    }

    /// A key press that carries the text instead of a key, which is how macOS takes letters from
    /// any language: whatever keyboard layout is chosen has no say in it.
    fn type_text(&mut self, text: &[u16]) {
        for is_down in [true, false] {
            self.press(NO_KEY, is_down, Some(text));
        }
    }

    fn tap(&mut self, key: TypingKey) {
        let key = match key {
            TypingKey::Enter => RETURN,
            TypingKey::Backspace => DELETE,
        };
        for is_down in [true, false] {
            self.press(key, is_down, None);
        }
    }

    fn set_sound(&mut self, to: Sound) {
        sound::set(to);
    }
}

/// A key press without a key of its own: `kVK_ANSI_A`, which the text then takes the place of.
const NO_KEY: u16 = 0;
/// `kVK_Return`.
const RETURN: u16 = 0x24;
/// `kVK_Delete`, which is Backspace.
const DELETE: u16 = 0x33;

impl Mac {
    /// One half of a key press for typing. No Cmd, Ctrl, Option or Shift goes with it, also not
    /// one that someone holds on the real keyboard: a letter must never become a shortcut.
    fn press(&self, key: u16, is_down: bool, text: Option<&[u16]>) {
        // SAFETY: the source is ours or null. The event is checked before it's used, the text is
        // read for as long as it's said to be and copied by macOS before this returns.
        unsafe {
            let Some(event) = Owned::new(CGEventCreateKeyboardEvent(self.source(), key, is_down))
            else {
                return;
            };
            CGEventSetFlags(event.get(), 0);
            if let Some(text) = text {
                CGEventKeyboardSetUnicodeString(event.get(), text.len(), text.as_ptr());
            }
            CGEventPost(LIKE_A_MOUSE, event.get());
        }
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

/// Only looks at this one key, and never sees what anyone types.
pub(super) fn escape_is_down() -> bool {
    // SAFETY: takes two numbers of its own.
    unsafe { CGEventSourceKeyState(REAL_KEYS, ESCAPE) }
}

/// The screen goes to sleep shortly before the whole computer does.
pub(super) fn is_asleep() -> bool {
    // SAFETY: takes nothing, and then the number that came from it.
    unsafe { CGDisplayIsAsleep(CGMainDisplayID()) != 0 }
}

/// Whether the lock or the login window is in front, or someone else's session. If macOS doesn't
/// say, it counts as locked.
pub(super) fn is_locked() -> bool {
    autoreleasepool(|_| {
        // SAFETY: it's ours, and checked before it's asked.
        let Some(session) = Owned::new(unsafe { CGSessionCopyCurrentDictionary() }) else {
            return true;
        };
        let says = |name: &str| {
            let name = NSString::from_str(name);
            // SAFETY: a CFDictionary is an NSDictionary, and both of these are numbers or missing.
            unsafe {
                let session = &*session.get().cast::<AnyObject>();
                let value: Option<Retained<AnyObject>> =
                    objc2::msg_send![session, objectForKey: &*name];
                value.is_some_and(|value| objc2::msg_send![&*value, boolValue])
            }
        };
        // The first is `kCGSessionOnConsoleKey`. The second is in no header, but it's the only
        // place where macOS says it, and it's missing while nothing is locked.
        !says("kCGSSessionOnConsoleKey") || says("CGSSessionScreenIsLocked")
    })
}

/// # Safety
/// `source` is a `CGEventSource` or null.
unsafe fn mouse(source: Ref, kind: u32, at: Point, button: Option<Button>) -> Ref {
    let place = CGPoint { x: at.x, y: at.y };
    // It only counts for a third button.
    let button = u32::from(button == Some(Button::Right));
    // SAFETY: as promised above.
    unsafe { CGEventCreateMouseEvent(source, kind, place, button) }
}

/// `kCGEventMouseMoved`, `kCGEventLeftMouseDragged` or `kCGEventRightMouseDragged`.
fn move_kind(held: Option<Button>) -> u32 {
    match held {
        None => 5,
        Some(Button::Left) => 6,
        Some(Button::Right) => 7,
    }
}

/// `kCGEventLeftMouseDown` and the three after it.
fn button_kind(button: Button, is_down: bool) -> u32 {
    match (button, is_down) {
        (Button::Left, true) => 1,
        (Button::Left, false) => 2,
        (Button::Right, true) => 3,
        (Button::Right, false) => 4,
    }
}

/// `kVK_RightArrow` and `kVK_LeftArrow`.
fn key_code(key: Key) -> u16 {
    match key {
        Key::Next => 0x7C,
        Key::Back => 0x7B,
    }
}

/// How soon a second click has to come, as someone chose it in System Settings.
pub(super) fn double_click_time() -> Duration {
    // SAFETY: it's a class property that takes nothing and returns seconds.
    let seconds: f64 = unsafe { objc2::msg_send![objc2::class!(NSEvent), doubleClickInterval] };
    if (0.1..=5.).contains(&seconds) {
        Duration::from_secs_f64(seconds)
    } else {
        Duration::from_millis(500)
    }
}

/// These make events and read them back. None is posted, so nothing on the screen moves.
#[cfg(test)]
mod tests {
    use super::*;

    #[link(name = "CoreGraphics", kind = "framework")]
    unsafe extern "C" {
        fn CGEventGetIntegerValueField(event: Ref, field: u32) -> i64;
        fn CGEventGetType(event: Ref) -> u32;
    }

    const KEY_CODE: u32 = 9;
    const SCROLLED_UP: u32 = 96;
    const SCROLLED_LEFT: u32 = 97;

    fn made(event: Event) -> Owned {
        Mac::new().event(event).unwrap()
    }

    fn field(event: &Owned, field: u32) -> i64 {
        // SAFETY: the event is there, and the field is one of Apple's.
        unsafe { CGEventGetIntegerValueField(event.get(), field) }
    }

    fn kind(event: &Owned) -> u32 {
        // SAFETY: the event is there.
        unsafe { CGEventGetType(event.get()) }
    }

    #[test]
    fn macos_gets_what_was_meant() {
        let at = Point { x: 120., y: 80. };
        let click = made(Event::Button {
            button: Button::Left,
            is_down: true,
            at,
            clicks: 2,
        });
        assert_eq!((kind(&click), field(&click, CLICKS)), (1, 2));
        // SAFETY: the event is there.
        let place = unsafe { CGEventGetLocation(click.get()) };
        assert_eq!((place.x, place.y), (120., 80.));

        let by = Point { x: 7.4, y: -3. };
        let held = Some(Button::Right);
        let drag = made(Event::Move { to: at, by, held });
        assert_eq!(kind(&drag), 7);
        assert_eq!((field(&drag, BY_X), field(&drag, BY_Y)), (7, -3));

        let scroll = made(Event::Scroll { x: 4, y: -9 });
        let scrolled = (field(&scroll, SCROLLED_UP), field(&scroll, SCROLLED_LEFT));
        assert_eq!((kind(&scroll), scrolled), (22, (-9, 4)));

        for (key, is_down, code, expected) in
            [(Key::Next, true, 124, 10), (Key::Back, false, 123, 11)]
        {
            let press = made(Event::Key { key, is_down });
            assert_eq!((kind(&press), field(&press, KEY_CODE)), (expected, code));
        }
    }

    /// Only asks. The answers depend on what's going on while the tests run.
    #[test]
    fn macos_can_be_asked_about_the_screen_and_esc() {
        let _ = (is_locked(), is_asleep());
        assert!(!escape_is_down(), "nobody presses Esc during a test");
    }

    /// Makes the events and reads them back the way an app would. None is posted, so nothing
    /// plays and nothing gets louder.
    #[test]
    fn a_media_key_is_what_the_keyboard_sends() {
        for (key, code) in [
            (MediaKey::PlayPause, 16),
            (MediaKey::Next, 17),
            (MediaKey::Previous, 18),
            (MediaKey::VolumeUp, 0),
            (MediaKey::VolumeDown, 1),
            (MediaKey::Mute, 7),
        ] {
            for (is_down, state) in [(true, 0xa), (false, 0xb)] {
                let event = made(Event::Media { key, is_down });
                assert_eq!(kind(&event), 14, "{key:?}");
                // SAFETY: the event is there, and AppKit reads it back as its own kind.
                let (subtype, about_key): (i16, isize) = unsafe {
                    let made: *mut CGEvent = event.get().cast();
                    let read: Option<Retained<AnyObject>> =
                        objc2::msg_send![objc2::class!(NSEvent), eventWithCGEvent: made];
                    let read = read.expect("AppKit knows the event");
                    (
                        objc2::msg_send![&*read, subtype],
                        objc2::msg_send![&*read, data1],
                    )
                };
                assert_eq!(subtype, 8, "{key:?}");
                assert_eq!((about_key >> 16, (about_key >> 8) & 0xff), (code, state));
            }
        }
        // Every key the engine knows has one.
        assert_eq!(MediaKey::ALL.len(), 6);
    }

    #[test]
    fn an_answer_is_good_for_a_while() {
        let mut last = None;
        let hour = Duration::from_secs(3600);
        assert!(remembered(&mut last, hour, || true));
        assert!(remembered(&mut last, hour, || false));
        assert!(!remembered(&mut last, Duration::ZERO, || false));
    }

    #[test]
    fn macos_says_how_long_a_double_click_takes() {
        let time = double_click_time();
        assert!(time >= Duration::from_millis(100) && time <= Duration::from_secs(5));
    }
}
