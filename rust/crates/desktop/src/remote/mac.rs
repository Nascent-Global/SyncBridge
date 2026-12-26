//! Tells macOS to move the pointer, click, scroll and press keys, through CoreGraphics. Its
//! functions are declared here as they are in C (`CGEvent.h`, `CGEventTypes.h`,
//! `CGDirectDisplay.h`), so no library is added for them.

use std::ffi::c_void;
use std::ptr::{NonNull, null_mut};
use std::time::{Duration, Instant};

use super::{Button, Event, Key, Point, Screen, System};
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
    fn CGEventPost(tap: u32, event: Ref);
    fn CGGetActiveDisplayList(most: u32, displays: *mut u32, count: *mut u32) -> i32;
    fn CGDisplayBounds(display: u32) -> CGRect;
}

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    fn CFRelease(object: Ref);
}

/// `kCGHIDEventTap`: where a real mouse's events come in.
const LIKE_A_MOUSE: u32 = 0;
/// `kCGEventSourceStatePrivate`: a key someone holds on the real keyboard doesn't mix with ours.
const PRIVATE: i32 = -1;
/// `kCGScrollEventUnitPixel`.
const PIXELS: u32 = 0;
/// `kCGMouseEventClickState`, `kCGMouseEventDeltaX` and `kCGMouseEventDeltaY`.
const CLICKS: u32 = 1;
const BY_X: u32 = 4;
const BY_Y: u32 = 5;
/// How long the answer about the permission is good for. Asking for every step would be a lot.
const ASK_AGAIN: Duration = Duration::from_secs(1);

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

/// Lives on the remote's own thread.
pub(super) struct Mac {
    source: Option<Owned>,
    allowed: Option<(bool, Instant)>,
}

impl Mac {
    pub fn new() -> Self {
        Self {
            // SAFETY: takes one of its own numbers. Without a source, events have none.
            source: Owned::new(unsafe { CGEventSourceCreate(PRIVATE) }),
            allowed: None,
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
            }
        }
    }
}

impl System for Mac {
    fn is_allowed(&mut self) -> bool {
        match self.allowed {
            Some((is_allowed, when)) if when.elapsed() < ASK_AGAIN => is_allowed,
            _ => {
                let is_allowed = accessibility::is_allowed();
                self.allowed = Some((is_allowed, Instant::now()));
                is_allowed
            }
        }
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

    #[test]
    fn macos_says_how_long_a_double_click_takes() {
        let time = double_click_time();
        assert!(time >= Duration::from_millis(100) && time <= Duration::from_secs(5));
    }
}
