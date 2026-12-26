//! What macOS says when it's asked. Nothing here makes it ask anyone.

use std::ffi::{c_int, c_void};
use std::sync::{Condvar, Mutex, PoisonError};
use std::time::Duration;

use objc2::encode::{Encoding, RefEncode};
use objc2::rc::Retained;
use objc2::runtime::{AnyClass, AnyObject};
use objc2_foundation::NSString;

use super::{Notifying, State};
use crate::startup;

/// How long macOS gets to answer.
const PATIENCE: Duration = Duration::from_secs(2);

/// A C block, which is how the answer about notifications comes. This one has nothing of its own,
/// so it can be a constant, and no library is needed for it. The parts are what
/// "Block Implementation Specification" (clang) says.
#[repr(C)]
struct Block {
    kind: *const c_void,
    flags: c_int,
    reserved: c_int,
    call: extern "C" fn(*const Block, *const AnyObject),
    about: *const About,
}

#[repr(C)]
struct About {
    reserved: usize,
    size: usize,
}

// SAFETY: it never changes, and has nothing that belongs to a thread.
unsafe impl Sync for Block {}

// SAFETY: Objective-C calls a pointer to a block "@?".
unsafe impl RefEncode for Block {
    const ENCODING_REF: Encoding = Encoding::Block;
}

unsafe extern "C" {
    static _NSConcreteGlobalBlock: c_void;
}

/// `BLOCK_IS_GLOBAL`: it lives forever, so nobody has to copy it.
const LIVES_FOREVER: c_int = 1 << 28;

static ABOUT: About = About {
    reserved: 0,
    size: size_of::<Block>(),
};
static ANSWERED: Block = Block {
    kind: &raw const _NSConcreteGlobalBlock,
    flags: LIVES_FOREVER,
    reserved: 0,
    call: answered,
    about: &ABOUT,
};

/// What macOS last answered. One question at a time.
static ANSWER: Mutex<Option<Notifying>> = Mutex::new(None);
static HAS_ANSWER: Condvar = Condvar::new();
static ASKING: Mutex<()> = Mutex::new(());

/// macOS calls this on a thread of its own.
extern "C" fn answered(_: *const Block, settings: *const AnyObject) {
    // SAFETY: it's a `UNNotificationSettings` or nothing. These take nothing and return a number.
    let answer = unsafe {
        settings.as_ref().map(|settings| Notifying {
            authorization: objc2::msg_send![settings, authorizationStatus],
            alert: objc2::msg_send![settings, alertSetting],
            style: objc2::msg_send![settings, alertStyle],
        })
    };
    *ANSWER.lock().unwrap_or_else(PoisonError::into_inner) = answer;
    HAS_ANSWER.notify_all();
}

/// Whether this runs as `SyncBridge.app`, and not as a program by itself. Only then macOS shows its
/// notifications, and the Finder has its menu entries.
pub fn is_in_bundle() -> bool {
    // SAFETY: `mainBundle` always returns something, `bundleIdentifier` maybe not.
    unsafe {
        let bundle: Retained<AnyObject> = objc2::msg_send![objc2::class!(NSBundle), mainBundle];
        let name: Option<Retained<AnyObject>> = objc2::msg_send![&*bundle, bundleIdentifier];
        name.is_some()
    }
}

/// `None` if there's no answer, as outside an app bundle: macOS would end the program there.
pub fn notifications() -> Option<Notifying> {
    let center = AnyClass::get(c"UNUserNotificationCenter")?;
    if !is_in_bundle() {
        return None;
    }
    let _one_at_a_time = ASKING.lock().unwrap_or_else(PoisonError::into_inner);
    let mut answer = ANSWER.lock().unwrap_or_else(PoisonError::into_inner);
    *answer = None;
    // SAFETY: there is a bundle. The block lives forever, and takes what it's given.
    unsafe {
        let center: Retained<AnyObject> = objc2::msg_send![center, currentNotificationCenter];
        let _: () =
            objc2::msg_send![&*center, getNotificationSettingsWithCompletionHandler: &ANSWERED];
    }
    let waited = HAS_ANSWER.wait_timeout_while(answer, PATIENCE, |answer| answer.is_none());
    *waited.unwrap_or_else(PoisonError::into_inner).0
}

#[link(name = "ServiceManagement", kind = "framework")]
unsafe extern "C" {}

/// Whether macOS starts SyncBridge at login. System Settings has a switch of its own for that.
pub fn login() -> State {
    super::login(startup::is_on(), startup::place().and_then(status_of))
}

/// `None` before macOS 13, which has no such switch.
fn status_of(entry: std::path::PathBuf) -> Option<isize> {
    let service = AnyClass::get(c"SMAppService")?;
    let entry = NSString::from_str(entry.to_str()?);
    // SAFETY: a string becomes an address, and that becomes a number.
    unsafe {
        let entry: Retained<AnyObject> =
            objc2::msg_send![objc2::class!(NSURL), fileURLWithPath: &*entry];
        Some(objc2::msg_send![service, statusForLegacyURL: &*entry])
    }
}

#[cfg(test)]
mod tests {
    use objc2::sel;

    use super::*;

    unsafe extern "C" {
        fn _Block_copy(block: *const Block) -> *const Block;
    }

    /// The tests don't run in an app bundle, so nothing is asked.
    #[test]
    fn there_is_no_answer_outside_an_app() {
        assert_eq!(notifications(), None);
    }

    /// Whether these exist in this macOS, and take and return what's written above. Nothing is
    /// called.
    #[test]
    fn macos_has_everything_that_is_asked() {
        let class = |name| AnyClass::get(name).unwrap();
        let center = class(c"UNUserNotificationCenter");
        let ask = sel!(getNotificationSettingsWithCompletionHandler:);
        center.verify_sel::<(&Block,), ()>(ask).unwrap();
        let settings = class(c"UNNotificationSettings");
        for number in [
            sel!(authorizationStatus),
            sel!(alertSetting),
            sel!(alertStyle),
        ] {
            settings.verify_sel::<(), isize>(number).unwrap();
        }
        let status = sel!(statusForLegacyURL:);
        let service = class(c"SMAppService").metaclass();
        service.verify_sel::<(&AnyObject,), isize>(status).unwrap();
    }

    #[test]
    fn the_system_takes_the_block_for_one() {
        // SAFETY: a block that lives forever is its own copy.
        assert_eq!(unsafe { _Block_copy(&ANSWERED) }, &raw const ANSWERED);
        // An answer without settings is none.
        (ANSWERED.call)(&ANSWERED, std::ptr::null());
        assert_eq!(*ANSWER.lock().unwrap(), None);
    }
}
