//! "Send to phone" in the Finder's right-click menu.
//!
//! macOS calls this a Service. `Info.plist` names it (see `bundle-mac.sh`), and when someone
//! picks it, the system calls `sendToPhone:userData:error:` on the object registered here, with
//! the chosen files on a pasteboard.

use std::path::PathBuf;

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, class, define_class, msg_send};
use objc2_foundation::{NSObject, NSString, ns_string};

use super::{Handed, path_from_url};

/// How macOS writes "why the app was started" and "for a service" in the message that starts an
/// app: as four letters each, `prdt` and `svit`.
const WHY_STARTED: u32 = u32::from_be_bytes(*b"prdt");
const FOR_A_SERVICE: u32 = u32::from_be_bytes(*b"svit");

/// The menu entry does nothing once this is dropped.
pub struct Service {
    _provider: Retained<Provider>,
}

impl Service {
    /// `None` if called from another thread than the main one, which macOS doesn't allow.
    pub fn start(handed: Handed) -> Option<Self> {
        let provider = Provider::new(MainThreadMarker::new()?, handed);
        // SAFETY: `sharedApplication` takes nothing and returns the app. `setServicesProvider:`
        // takes an object that has the method the service names, which `provider` has, and it
        // lives as long as this does.
        unsafe {
            let app: *mut AnyObject = msg_send![class!(NSApplication), sharedApplication];
            let _: () = msg_send![app, setServicesProvider: &*provider];
        }
        Some(Self {
            _provider: provider,
        })
    }

    /// Whether macOS started the app just now to carry out the service, because it wasn't
    /// running. The files follow a moment later. Only right while the app is starting.
    pub fn started_the_app() -> bool {
        // SAFETY: `sharedAppleEventManager` takes nothing and returns an object.
        // `currentAppleEvent` takes nothing and returns the message that's being handled, or
        // nothing.
        let starting = unsafe {
            let messages: *mut AnyObject =
                msg_send![class!(NSAppleEventManager), sharedAppleEventManager];
            let Some(messages) = messages.as_ref() else {
                return false;
            };
            let starting: *mut AnyObject = msg_send![messages, currentAppleEvent];
            starting.as_ref()
        };
        starting.is_some_and(is_for_a_service)
    }
}

/// Whether the message that started the app says it was for a service.
fn is_for_a_service(starting: &AnyObject) -> bool {
    // SAFETY: `starting` is a message from the system, an `NSAppleEventDescriptor`.
    // `paramDescriptorForKeyword:` takes four letters as a number and returns that part of the
    // message, or nothing, and `enumCodeValue` reads such a part as four letters.
    unsafe {
        let why: *mut AnyObject = msg_send![starting, paramDescriptorForKeyword: WHY_STARTED];
        let Some(why) = why.as_ref() else {
            return false;
        };
        let why: u32 = msg_send![why, enumCodeValue];
        why == FOR_A_SERVICE
    }
}

define_class!(
    // SAFETY: NSObject has no rules for subclasses, and this has no `Drop`.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[ivars = Handed]
    struct Provider;

    impl Provider {
        /// The first part of the name is `NSMessage` in `Info.plist`. The last two say what the
        /// service was asked to do and where to write what went wrong. Neither is needed here.
        #[unsafe(method(sendToPhone:userData:error:))]
        fn send_to_phone(
            &self,
            pasteboard: Option<&AnyObject>,
            _: Option<&AnyObject>,
            _: *mut *mut AnyObject,
        ) {
            let files = pasteboard.map(files_on).unwrap_or_default();
            if !files.is_empty() {
                let _ = self.ivars().unbounded_send(files);
            }
        }
    }
);

impl Provider {
    fn new(main: MainThreadMarker, handed: Handed) -> Retained<Self> {
        let this = Self::alloc(main).set_ivars(handed);
        // SAFETY: `init` is how every NSObject starts.
        unsafe { msg_send![super(this), init] }
    }
}

/// The files and folders on a pasteboard. The Finder lists them all in one go, and other apps
/// may give each one as an address instead.
fn files_on(pasteboard: &AnyObject) -> Vec<PathBuf> {
    // SAFETY: `propertyListForType:` takes a string and returns an object or nothing.
    let names: *mut AnyObject =
        unsafe { msg_send![pasteboard, propertyListForType: ns_string!("NSFilenamesPboardType")] };
    let names: Vec<_> = entries(names)
        .filter_map(|name| name.downcast_ref::<NSString>())
        .map(|name| PathBuf::from(name.to_string()))
        .collect();
    if !names.is_empty() {
        return names;
    }

    // SAFETY: `pasteboardItems` takes nothing and returns a list or nothing.
    let items: *mut AnyObject = unsafe { msg_send![pasteboard, pasteboardItems] };
    let files = entries(items).filter_map(|item| {
        // SAFETY: Each entry of that list is a pasteboard item, where `stringForType:` takes a
        // string and returns one or nothing.
        let address: *mut AnyObject =
            unsafe { msg_send![item, stringForType: ns_string!("public.file-url")] };
        // SAFETY: It's a string that lives at least as long as the item, or it's nothing.
        let address = unsafe { address.as_ref() }?.downcast_ref::<NSString>()?;
        path_from_url(&address.to_string())
    });
    files.collect()
}

/// What's in a list. Nothing, if `list` is no list at all.
fn entries<'a>(list: *mut AnyObject) -> impl Iterator<Item = &'a AnyObject> {
    // SAFETY: It's an object or nothing, and any object can be asked what it is. An `NSArray`
    // has `count`, and `objectAtIndex:` returns an object for every index below that. The list
    // keeps them alive, and whoever handed it over keeps the list for as long as they use it.
    let list = unsafe { list.as_ref() }
        .filter(|list| unsafe { msg_send![*list, isKindOfClass: class!(NSArray)] });
    let count: usize = list.map_or(0, |list| unsafe { msg_send![list, count] });
    (0..count).filter_map(move |index| unsafe {
        let entry: *mut AnyObject = msg_send![list?, objectAtIndex: index];
        entry.as_ref()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tells_when_the_app_was_started_for_the_service() {
        // The tests weren't.
        assert!(!Service::started_the_app());

        // The message macOS sends to start an app, made by hand: "open the application", and
        // then the same with "for a service" added.
        let (core, open_app) = (u32::from_be_bytes(*b"aevt"), u32::from_be_bytes(*b"oapp"));
        // SAFETY: `appleEventWithEventClass:eventID:targetDescriptor:returnID:transactionID:`
        // takes two sets of four letters, an object or nothing, and two numbers, and returns a
        // message. `descriptorWithEnumCode:` takes four letters and returns a part for one.
        // `setParamDescriptor:forKeyword:` takes such a part and four letters.
        unsafe {
            let starting: *mut AnyObject = msg_send![
                class!(NSAppleEventDescriptor),
                appleEventWithEventClass: core,
                eventID: open_app,
                targetDescriptor: std::ptr::null_mut::<AnyObject>(),
                returnID: -1i16,
                transactionID: 0i32
            ];
            let starting = starting.as_ref().unwrap();
            assert!(!is_for_a_service(starting));

            let why: *mut AnyObject =
                msg_send![class!(NSAppleEventDescriptor), descriptorWithEnumCode: FOR_A_SERVICE];
            let _: () = msg_send![starting, setParamDescriptor: why, forKeyword: WHY_STARTED];
            assert!(is_for_a_service(starting));
        }
    }

    #[test]
    fn has_the_method_that_the_service_names() {
        use objc2::{ClassType, sel};

        let method = Provider::class().instance_method(sel!(sendToPhone:userData:error:));
        assert!(method.is_some());
    }

    /// On a pasteboard of its own, so what the person running the tests has copied stays.
    #[test]
    fn reads_the_files_the_finder_hands_over() {
        let notes = vec![PathBuf::from("/Users/zoe/My notes.txt")];
        // SAFETY: `pasteboardWithUniqueName` takes nothing and returns a pasteboard.
        // `clearContents` takes nothing and returns a number. `arrayWithObject:` takes an object
        // and returns a list. `setPropertyList:forType:` and `setString:forType:` take what
        // their names say and return yes or no. `releaseGlobally` takes and returns nothing.
        // The provider's own method takes a pasteboard, a string and a place for another one.
        unsafe {
            let pasteboard: *mut AnyObject =
                msg_send![class!(NSPasteboard), pasteboardWithUniqueName];
            let pasteboard = pasteboard.as_ref().unwrap();
            assert!(files_on(pasteboard).is_empty());

            // The way the Finder does it.
            let _: isize = msg_send![pasteboard, clearContents];
            let names: *mut AnyObject =
                msg_send![class!(NSArray), arrayWithObject: ns_string!("/Users/zoe/My notes.txt")];
            let kept: bool = msg_send![
                pasteboard,
                setPropertyList: names,
                forType: ns_string!("NSFilenamesPboardType")
            ];
            assert!(kept);
            assert_eq!(files_on(pasteboard), notes);

            // Called the way macOS does it, the files come out of the channel.
            let (handed, mut arrivals) = crate::outside::channel();
            // Nothing in the provider minds which thread it's on. Only registering it does.
            let provider = Provider::new(MainThreadMarker::new_unchecked(), handed);
            let _: () = msg_send![
                &*provider,
                sendToPhone: pasteboard,
                userData: ns_string!(""),
                error: std::ptr::null_mut::<*mut AnyObject>()
            ];
            assert_eq!(arrivals.try_recv().ok(), Some(notes.clone()));

            // Only as an address.
            let _: isize = msg_send![pasteboard, clearContents];
            let kept: bool = msg_send![
                pasteboard,
                setString: ns_string!("file:///Users/zoe/My%20notes.txt"),
                forType: ns_string!("public.file-url")
            ];
            assert!(kept);
            assert_eq!(files_on(pasteboard), notes);

            let _: () = msg_send![pasteboard, releaseGlobally];
        }
    }
}
