//! The permission to move the pointer and press keys. macOS calls it Accessibility.
//!
//! The functions are declared here as they are in C (`AXUIElement.h`), so no library is added.

use std::ffi::{CStr, c_char, c_void};
use std::time::Duration;

use gpui::{App, Task};
use objc2::rc::{Retained, autoreleasepool};
use objc2::runtime::{AnyObject, Bool};

type Ref = *const c_void;

#[link(name = "ApplicationServices", kind = "framework")]
unsafe extern "C" {
    static kAXTrustedCheckOptionPrompt: Ref;
    fn AXIsProcessTrustedWithOptions(options: Ref) -> u8;
}

unsafe extern "C" {
    fn dlsym(library: *mut c_void, name: *const c_char) -> *mut c_void;
}

/// How often to see whether someone changed it. macOS tells nobody.
const LOOK_EVERY: Duration = Duration::from_secs(1);

/// Whether SyncBridge may move the pointer and press keys right now. It never asks anyone.
pub fn is_allowed() -> bool {
    is_trusted(false)
}

/// Makes macOS show its own question, with a button to System Settings. It does so once; after a
/// no only System Settings helps (`Permission::open_settings`). There's no answer to wait for:
/// `watch` notices it.
pub fn ask() {
    is_trusted(true);
}

/// Calls `changed` with whether it's allowed, now and each time that changes, for as long as the
/// task is kept. When it's gone, whoever listens has to let go of what's held.
pub fn watch(cx: &App, mut changed: impl FnMut(bool, &mut App) + 'static) -> Task<()> {
    cx.spawn(async move |cx| {
        let mut before = None;
        loop {
            // The system can take a moment to answer.
            let look = cx.background_executor().spawn(async { is_allowed() });
            let now = look.await;
            if news(&mut before, now) {
                cx.update(|cx| changed(now, cx));
            }
            cx.background_executor().timer(LOOK_EVERY).await;
        }
    })
}

/// Whether that's something else than before. The first time it always is.
fn news(before: &mut Option<bool>, now: bool) -> bool {
    before.replace(now) != Some(now)
}

fn is_trusted(asks: bool) -> bool {
    // It's also asked on threads that nobody else cleans up after.
    autoreleasepool(|_| {
        let options = options(asks);
        // SAFETY: a dictionary with the keys and values that the header names.
        unsafe { AXIsProcessTrustedWithOptions(Retained::as_ptr(&options).cast()) != 0 }
    })
}

/// Since macOS 27.3 an app can be allowed to control only some others, and a plain question is
/// then answered with yes. The remote is for all of them, so that's what this asks about. An older
/// macOS doesn't know the difference, or the names.
fn options(asks: bool) -> Retained<AnyObject> {
    // SAFETY: `dictionary`, `setObject:forKey:` and `numberWithBool:` are what they've always been.
    // The keys are constants of the system, which live forever, and a CFString is an NSString.
    unsafe {
        let options: Retained<AnyObject> =
            objc2::msg_send![objc2::class!(NSMutableDictionary), dictionary];
        let set = |key: Ref, value: *const AnyObject| {
            if let (Some(key), false) = (key.cast::<AnyObject>().as_ref(), value.is_null()) {
                let _: () = objc2::msg_send![&*options, setObject: value, forKey: key];
            }
        };
        let yes_or_no: Retained<AnyObject> =
            objc2::msg_send![objc2::class!(NSNumber), numberWithBool: Bool::new(asks)];
        set(kAXTrustedCheckOptionPrompt, Retained::as_ptr(&yes_or_no));
        let which = constant(c"kAXTrustedCheckOptionTargetBundleIdentifier");
        let everything = constant(c"kAXTrustedCheckTargetAllApplications");
        if let (Some(which), Some(everything)) = (which, everything) {
            set(which, everything.cast());
        }
        options
    }
}

/// A constant that only a newer macOS has. Naming it like the others would keep the app from
/// starting on an older one.
fn constant(name: &CStr) -> Option<Ref> {
    /// `RTLD_DEFAULT`: anywhere in what's loaded.
    const ANYWHERE: *mut c_void = -2isize as *mut c_void;
    // SAFETY: the name ends in a zero. What's found is a variable with a CFString in it, and it's
    // only read if it's there.
    let constant = unsafe { dlsym(ANYWHERE, name.as_ptr()).cast::<Ref>().as_ref() };
    constant.copied().filter(|string| !string.is_null())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Only asks the system, without its question. The answer depends on who runs the tests.
    #[test]
    fn the_system_can_be_asked() {
        let _ = is_allowed();
    }

    #[test]
    fn the_question_says_whether_to_ask_someone() {
        for asks in [false, true] {
            let options = options(asks);
            // SAFETY: the key is a constant, and what's under it is a number.
            let is_set: Bool = unsafe {
                let key = kAXTrustedCheckOptionPrompt.cast::<AnyObject>();
                let value: Retained<AnyObject> = objc2::msg_send![&*options, objectForKey: &*key];
                objc2::msg_send![&*value, boolValue]
            };
            assert_eq!(is_set.as_bool(), asks);
        }
        assert_eq!(constant(c"kAXNothingIsCalledThis"), None);
    }

    #[test]
    fn only_a_change_is_news() {
        let mut before = None;
        let said = [false, false, true, true, false].map(|now| news(&mut before, now));
        assert_eq!(said, [true, false, true, false, true]);
    }
}
