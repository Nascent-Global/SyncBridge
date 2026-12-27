//! The spot around the pointer, for people who watch slides: a ring that the phone switches on
//! while it has the remote, so that a room can follow where the pointer is.
//!
//! It's a window of its own, a little bigger than the ring, that stays around the pointer. It
//! never takes a click or the keyboard: whatever is under it works as before. GPUI opens it, and
//! AppKit is told what GPUI has no word for: let clicks through, never be the window that has
//! the keyboard, stay above a slide show, and where to be.
//!
//! GPUI's windows all tell AppKit that they may have the keyboard. So when SyncBridge's own
//! window closes while it's in front, AppKit would hand the keyboard to the spot. The spot's
//! window is therefore made one of a kind that says no to that, and it's asked afterwards.
//!
//! What can't be checked here is that a click really lands on what's under the ring: AppKit
//! only says that the window took the setting, which is what its own notes promise is enough.
//! If the window can't be found, doesn't take the setting, or still says yes to the keyboard,
//! it's closed at once and the phone hears that this computer draws no spot: a ring that
//! swallows clicks or keys is worse than none.
//!
//! Only a Mac draws it. Nothing here runs anywhere else.

// What decides is the same everywhere, but only a Mac has a window for it.
#![cfg_attr(not(target_os = "macos"), allow(dead_code))]

use std::time::Duration;

use gpui::{AnyWindowHandle, Context, Entity, Task, Window, WindowId, div, prelude::*, px};

use crate::screens::FilesScreen;
use crate::theme;
use crate::ui::Motion;

/// The ring is 72 across and 4 thick, with a white edge of 1.5 on each side of it.
const RING: f32 = 72.;
const THICK: f32 = 4.;
const EDGE: f32 = 1.5;
/// The window has a little room around the ring. No other window of the app is this size, which
/// is how its own is found among AppKit's.
const SIZE: f32 = 82.;
// The window has room for the ring with its edges, and the ring's middle stays open.
const _: () = assert!(RING + 2. * EDGE < SIZE && RING - 2. * THICK - 2. * EDGE > 48.);
/// How long it takes to come and go. It only fades, so it does that under "Reduce motion" too.
const FADE: Duration = Duration::from_millis(150);
/// How often to look whether the phone wants it, while the phone is in control.
const LOOK_EVERY: Duration = Duration::from_millis(33);
/// How often it catches up with the pointer: once for every picture a screen shows.
#[cfg(target_os = "macos")]
const FOLLOW_EVERY: Duration = Duration::from_millis(8);

pub struct Spot {
    files: Entity<FilesScreen>,
    /// The phone has it on.
    shown: Motion,
    window: Option<AnyWindowHandle>,
    /// From when it was asked to open, also while the window isn't there yet.
    is_open: bool,
    /// Looks whether the phone wants it. Only while the phone is in control.
    looking: Option<Task<()>>,
    /// Keeps it around the pointer, and closes it once it has faded. Only while it's open.
    following: Option<Task<()>>,
    #[cfg(target_os = "macos")]
    native: Option<mac::Native>,
}

/// What to do about the window, from whether the phone wants the spot and whether it's open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Next {
    Nothing,
    Open,
    /// It's on its way out, and comes back in from wherever it is.
    FadeIn,
    FadeOut,
}

fn next(is_wanted: bool, is_open: bool, is_shown: bool) -> Next {
    match (is_wanted, is_open) {
        (true, false) => Next::Open,
        (true, true) if !is_shown => Next::FadeIn,
        (false, true) if is_shown => Next::FadeOut,
        _ => Next::Nothing,
    }
}

impl Spot {
    pub fn new(files: Entity<FilesScreen>) -> Self {
        Self {
            files,
            shown: Motion::new(false, FADE),
            window: None,
            is_open: false,
            looking: None,
            following: None,
            #[cfg(target_os = "macos")]
            native: None,
        }
    }

    /// The phone took control, or let go. Only while it has control can it want the spot.
    pub fn remote_changed(&mut self, cx: &mut Context<Self>) {
        if !self.files.read(cx).is_controlled() {
            self.looking = None;
            return self.set(false, cx);
        }
        if self.looking.is_some() {
            return;
        }
        self.looking = Some(cx.spawn(async move |this, cx| {
            loop {
                let looked = this.update(cx, |this, cx| {
                    let is_wanted = this.files.read(cx).shows_spot();
                    this.set(is_wanted, cx);
                });
                if looked.is_err() {
                    return;
                }
                cx.background_executor().timer(LOOK_EVERY).await;
            }
        }));
    }

    fn set(&mut self, is_wanted: bool, cx: &mut Context<Self>) {
        match next(is_wanted, self.is_open, self.shown.is_on()) {
            Next::Nothing => {}
            Next::Open => self.open(cx),
            Next::FadeIn => {
                self.shown.set(true);
                cx.notify();
            }
            Next::FadeOut => {
                self.shown.set(false);
                cx.notify();
            }
        }
    }

    /// The window is gone, whoever closed it.
    pub fn window_closed(&mut self, closed: WindowId) {
        if self.window.map(|window| window.window_id()) == Some(closed) {
            self.forget();
        }
    }

    fn forget(&mut self) {
        self.window = None;
        self.is_open = false;
        self.following = None;
        self.shown.jump(false);
        #[cfg(target_os = "macos")]
        {
            self.native = None;
        }
    }

    fn close(&mut self, cx: &mut Context<Self>) {
        if let Some(window) = self.window {
            super::close(window, cx);
        }
    }

    /// It can't be drawn as it has to be. The phone hears that, and has no control for it any
    /// more.
    #[cfg(target_os = "macos")]
    fn give_up(&mut self, cx: &mut Context<Self>) {
        self.close(cx);
        self.files.update(cx, |files, _| files.spot_failed());
    }

    #[cfg(not(target_os = "macos"))]
    fn open(&mut self, _: &mut Context<Self>) {}
}

impl Render for Spot {
    fn render(&mut self, window: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let theme = theme::of(window);
        let ring = |across: f32, thick: f32, color| {
            div()
                .flex_none()
                .size(px(across))
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .border(px(thick))
                .border_color(color)
        };
        // Violet between two white edges: one of the two shows on whatever is under it.
        let inside = ring(RING - 2. * THICK, EDGE, theme.spot_edge);
        let violet = ring(RING, THICK, theme.spot).child(inside);
        let outside = ring(RING + 2. * EDGE, EDGE, theme.spot_edge).child(violet);
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .opacity(self.shown.fade(window))
            .child(outside)
    }
}

#[cfg(target_os = "macos")]
mod mac {
    use gpui::{
        Bounds, WindowBackgroundAppearance, WindowBounds, WindowKind, WindowOptions, point, size,
    };
    use std::ffi::CStr;

    use objc2::rc::Retained;
    use objc2::runtime::{AnyClass, AnyObject, Bool, ClassBuilder, Sel};
    use objc2::sel;
    use objc2_foundation::{NSPoint, NSRect};

    use super::*;
    use crate::small::with_native_windows;

    #[link(name = "CoreGraphics", kind = "framework")]
    unsafe extern "C" {
        /// The level of what covers everything while the screen is taken over, as a slide show
        /// does.
        fn CGShieldingWindowLevel() -> i32;
    }

    /// AppKit's own window for the spot. It's only used on the main thread, where the app lives.
    pub struct Native(Retained<AnyObject>);

    impl Native {
        /// Finds the spot's window among the app's, and makes it let every click through, never
        /// take the keyboard, and stay above everything else. `None` unless it was found, took
        /// the setting for clicks, and says no to the keyboard now.
        fn prepare() -> Option<Self> {
            let found = std::cell::RefCell::new(None);
            with_native_windows(is_the_spot, |window| {
                if !never_has_the_keyboard(window) {
                    return;
                }
                // SAFETY: each takes what's written, and the window is there. Whether it took
                // the setting for clicks is asked back, which shows that this is a window that
                // has one, and no more than that.
                unsafe {
                    let _: () = objc2::msg_send![window, setIgnoresMouseEvents: true];
                    let _: () = objc2::msg_send![window, setHasShadow: false];
                    // One above that, so that a slide show that's there too is under it.
                    let shield = isize::try_from(CGShieldingWindowLevel()).unwrap_or(isize::MAX);
                    let above = shield.saturating_add(1);
                    let _: () = objc2::msg_send![window, setLevel: above];
                    let lets_through: bool = objc2::msg_send![window, ignoresMouseEvents];
                    if lets_through {
                        let window: *const AnyObject = window;
                        *found.borrow_mut() = Retained::retain(window.cast_mut());
                    }
                }
            });
            found.into_inner().map(Self)
        }

        /// Puts the middle of the window where the pointer's tip is. AppKit counts both from the
        /// bottom left of the main screen, so nothing has to be worked out.
        fn follow_pointer(&self) {
            // SAFETY: a class property that takes nothing and returns a place, and a method that
            // takes one.
            unsafe {
                let tip: NSPoint = objc2::msg_send![objc2::class!(NSEvent), mouseLocation];
                let half = f64::from(SIZE) / 2.;
                let corner = NSPoint::new(tip.x - half, tip.y - half);
                let _: () = objc2::msg_send![&*self.0, setFrameOrigin: corner];
            }
        }
    }

    /// What the spot's window is, in place of GPUI's kind of window.
    const QUIET: &CStr = c"SyncBridgeSpotWindow";

    extern "C-unwind" fn no(_: &AnyObject, _: Sel) -> Bool {
        Bool::NO
    }

    /// Makes this one window say no when AppKit asks whether it may have the keyboard, or be the
    /// app's main window. It becomes one of a kind of its own, which is its old kind with those
    /// two answers changed and nothing added, so everything else about it stays as GPUI made
    /// it. False unless it says no to both afterwards.
    fn never_has_the_keyboard(window: &AnyObject) -> bool {
        let kind = window.class();
        let asks = [sel!(canBecomeKeyWindow), sel!(canBecomeMainWindow)];
        let is_for_this = |quiet: &&AnyClass| quiet.superclass() == Some(kind);
        let quiet = AnyClass::get(QUIET).filter(is_for_this).or_else(|| {
            let mut quiet = ClassBuilder::new(QUIET, kind)?;
            for asked in asks {
                // SAFETY: both take nothing and return yes or no, which is what `no` does.
                unsafe { quiet.add_method(asked, no as extern "C-unwind" fn(_, _) -> _) };
            }
            Some(quiet.register())
        });
        let Some(quiet) = quiet else {
            return false;
        };
        // SAFETY: the new kind adds nothing of its own to the old one, so the window is as big
        // as before, and whatever its old kind did it still does.
        unsafe { AnyObject::set_class(window, quiet) };
        // SAFETY: it answers both now, with yes or no.
        let (keyboard, main): (bool, bool) = unsafe {
            (
                objc2::msg_send![window, canBecomeKeyWindow],
                objc2::msg_send![window, canBecomeMainWindow],
            )
        };
        !keyboard && !main
    }

    fn is_the_spot(window: &AnyObject) -> bool {
        // SAFETY: a window's `frame` takes nothing and returns a rectangle.
        let frame: NSRect = unsafe { objc2::msg_send![window, frame] };
        let is = |length: f64| (length - f64::from(SIZE)).abs() < 0.5;
        is(frame.size.width) && is(frame.size.height)
    }

    impl Spot {
        pub(super) fn open(&mut self, cx: &mut Context<Self>) {
            self.is_open = true;
            // It fades in from nothing, wherever GPUI puts it first.
            self.shown.jump(false);
            self.shown.set(true);
            let bounds = Bounds::new(point(px(0.), px(0.)), size(px(SIZE), px(SIZE)));
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: None,
                // It never has the keyboard, and never comes in front of what someone is doing.
                focus: false,
                kind: WindowKind::PopUp,
                is_movable: false,
                is_resizable: false,
                is_minimizable: false,
                window_background: WindowBackgroundAppearance::Transparent,
                app_id: Some("com.nascent.syncbridge".into()),
                ..Default::default()
            };
            let spot = cx.entity();
            let opening = cx.open_window(options, move |window, cx| {
                let native = Native::prepare();
                spot.update(cx, |spot, cx| {
                    spot.window = Some(window.window_handle());
                    match native {
                        Some(native) => {
                            native.follow_pointer();
                            spot.native = Some(native);
                            spot.follow(cx);
                        }
                        // It would take the clicks that are meant for what's under it.
                        None => spot.give_up(cx),
                    }
                });
                spot
            });
            cx.spawn(async move |this, cx| {
                if opening.await.is_err() {
                    let _ = this.update(cx, |this, cx| {
                        this.forget();
                        this.files.update(cx, |files, _| files.spot_failed());
                    });
                }
            })
            .detach();
        }

        /// Stays around the pointer for as long as it's open, and closes once it has faded away.
        fn follow(&mut self, cx: &mut Context<Self>) {
            self.following = Some(cx.spawn(async move |this, cx| {
                let mut gone_since = None;
                loop {
                    cx.background_executor().timer(FOLLOW_EVERY).await;
                    let goes_on = this.update(cx, |this, cx| {
                        if let Some(native) = &this.native {
                            native.follow_pointer();
                        }
                        // Faded out for as long as that takes: it's not needed any more.
                        let is_gone = if this.shown.is_on() {
                            gone_since = None;
                            false
                        } else {
                            let since = gone_since.get_or_insert_with(std::time::Instant::now);
                            since.elapsed() >= FADE
                        };
                        if is_gone {
                            this.close(cx);
                        }
                        !is_gone
                    });
                    if !matches!(goes_on, Ok(true)) {
                        return;
                    }
                }
            }));
        }
    }

    /// Whether AppKit has these, and takes and returns what's written above. No window is made
    /// and nothing is moved.
    #[cfg(test)]
    mod tests {
        use objc2::runtime::{AnyClass, Bool};
        use objc2::sel;

        use super::*;

        /// With something that isn't a window, so that none has to be made: it's the same two
        /// questions and the same change of kind.
        #[test]
        fn a_thing_made_quiet_says_no_to_the_keyboard() {
            // SAFETY: `new` makes an object, which is checked.
            let thing: Option<Retained<AnyObject>> =
                unsafe { objc2::msg_send![objc2::class!(NSObject), new] };
            let thing = thing.unwrap();
            let before = thing.class();
            assert!(never_has_the_keyboard(&thing));
            // It's still what it was, and one of the quiet kind on top of that.
            assert_eq!(thing.class().superclass(), Some(before));
            assert_eq!(thing.class().name(), QUIET);
            // A second one becomes the same kind, without making it again.
            let other: Option<Retained<AnyObject>> =
                unsafe { objc2::msg_send![objc2::class!(NSObject), new] };
            let other = other.unwrap();
            assert!(never_has_the_keyboard(&other));
            assert_eq!(other.class(), thing.class());
            // GPUI's windows say yes to both, which is why this is there. A window says what
            // it's asked the same way.
            let window = AnyClass::get(c"NSWindow").unwrap();
            for asked in [sel!(canBecomeKeyWindow), sel!(canBecomeMainWindow)] {
                window.verify_sel::<(), Bool>(asked).unwrap();
            }
        }

        #[test]
        fn appkit_has_what_the_spot_asks() {
            let window = AnyClass::get(c"NSWindow").unwrap();
            let yes_or_no = [sel!(setIgnoresMouseEvents:), sel!(setHasShadow:)];
            for takes_yes_or_no in yes_or_no {
                window.verify_sel::<(Bool,), ()>(takes_yes_or_no).unwrap();
            }
            let lets_through = sel!(ignoresMouseEvents);
            window.verify_sel::<(), Bool>(lets_through).unwrap();
            window.verify_sel::<(isize,), ()>(sel!(setLevel:)).unwrap();
            let moves = sel!(setFrameOrigin:);
            window.verify_sel::<(NSPoint,), ()>(moves).unwrap();
            let events = AnyClass::get(c"NSEvent").unwrap().metaclass();
            let pointer = sel!(mouseLocation);
            events.verify_sel::<(), NSPoint>(pointer).unwrap();
            // What covers a taken-over screen is far above an ordinary window, and a menu.
            // SAFETY: it takes nothing and returns a number.
            assert!(unsafe { CGShieldingWindowLevel() } > 1000);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_spot_follows_what_the_phone_wants() {
        // Switched on: the window opens. It's there already: nothing to do.
        assert_eq!(next(true, false, false), Next::Open);
        assert_eq!(next(true, true, true), Next::Nothing);
        // Switched off, or the remote ended: it fades, and the window closes after that.
        assert_eq!(next(false, true, true), Next::FadeOut);
        assert_eq!(next(false, true, false), Next::Nothing);
        assert_eq!(next(false, false, false), Next::Nothing);
        // Switched on again while it was fading out: it turns around.
        assert_eq!(next(true, true, false), Next::FadeIn);
    }
}
