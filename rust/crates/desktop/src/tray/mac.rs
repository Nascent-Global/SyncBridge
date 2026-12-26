use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{
    AnyThread, DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, sel,
};
use objc2_app_kit::{
    NSImage, NSMenu, NSMenuItem, NSStatusBar, NSStatusItem, NSVariableStatusItemLength,
};
use objc2_foundation::{NSData, NSObject, NSRect, NSSize, NSString, ns_string};

use super::{Choice, Choices, IconPlace};

/// The icon disappears when this is dropped.
pub struct Tray {
    item: Retained<NSStatusItem>,
    status: Retained<NSMenuItem>,
    /// Only there while the phone controls this computer.
    stop_remote: Retained<NSMenuItem>,
    /// Only there with a phone.
    send_files: Retained<NSMenuItem>,
    /// The menu doesn't keep this alive by itself.
    _target: Retained<Target>,
}

impl Tray {
    /// `None` if called from another thread than the main one, which macOS doesn't allow.
    pub fn new(choices: Choices) -> Option<Self> {
        let main = MainThreadMarker::new()?;
        let target = Target::new(main, choices);

        let menu = NSMenu::new(main);
        // Otherwise macOS decides what's enabled.
        menu.setAutoenablesItems(false);
        let add = |title: &NSString, action| {
            // SAFETY: `target` has all of these actions, and it lives as long as the menu.
            unsafe {
                let item =
                    menu.addItemWithTitle_action_keyEquivalent(title, action, ns_string!(""));
                item.setTarget(Some(&target));
                item
            }
        };
        let status = add(ns_string!(""), None);
        status.setEnabled(false);
        let stop_remote = add(ns_string!("Stop the remote"), Some(sel!(stopRemote:)));
        stop_remote.setHidden(true);
        let send_files = add(ns_string!("Send files…"), Some(sel!(sendFiles:)));
        send_files.setHidden(true);
        menu.addItem(&NSMenuItem::separatorItem(main));
        add(ns_string!("Open SyncBridge"), Some(sel!(open:)));
        menu.addItem(&NSMenuItem::separatorItem(main));
        add(ns_string!("Quit SyncBridge"), Some(sel!(quit:)));

        let item = NSStatusBar::systemStatusBar().statusItemWithLength(NSVariableStatusItemLength);
        item.setMenu(Some(&menu));
        if let Some(button) = item.button(main) {
            let data = NSData::with_bytes(include_bytes!("../../assets/tray.png"));
            let image = NSImage::initWithData(NSImage::alloc(), &data)?;
            image.setSize(NSSize::new(18., 18.));
            // Only its shape counts, so it fits both light and dark menu bars.
            image.setTemplate(true);
            button.setImage(Some(&image));
        }
        Some(Self {
            item,
            status,
            stop_remote,
            send_files,
            _target: target,
        })
    }

    /// The first line of the menu.
    pub fn set_status(&self, status: &str) {
        self.status.setTitle(&NSString::from_str(status));
    }

    /// Whether the menu has a way to stop the phone.
    pub fn set_controlled(&self, is_controlled: bool) {
        self.stop_remote.setHidden(!is_controlled);
    }

    /// Whether there's a phone to send files to.
    pub fn set_can_send(&self, can_send: bool) {
        self.send_files.setHidden(!can_send);
    }

    /// Where the icon is right now. `None` if macOS isn't showing it, as when the menu bar is too
    /// full for it.
    pub fn icon_place(&self) -> Option<IconPlace> {
        let button = self.item.button(MainThreadMarker::new()?)?;
        // SAFETY: A view's `window` and a window's `screen` take nothing and return an object or
        // nothing, and both are checked. A window's `frame` takes nothing and returns a
        // rectangle.
        unsafe {
            let window: *mut AnyObject = msg_send![&*button, window];
            let window = window.as_ref()?;
            let screen: *mut AnyObject = msg_send![window, screen];
            let (screen, number) = about_screen(screen.as_ref()?)?;
            place(msg_send![window, frame], screen, number)
        }
    }
}

/// Where a screen is among the others, and the system's number for it.
fn about_screen(screen: &AnyObject) -> Option<(NSRect, u32)> {
    // SAFETY: `screen` is an `NSScreen`. Its `frame` takes nothing and returns a rectangle. Its
    // `deviceDescription` is a dictionary, where "NSScreenNumber" is a number or missing, and
    // `unsignedIntValue` reads such a number.
    unsafe {
        let about: *mut AnyObject = msg_send![screen, deviceDescription];
        let number: *mut AnyObject =
            msg_send![about.as_ref()?, objectForKey: ns_string!("NSScreenNumber")];
        let number: u32 = msg_send![number.as_ref()?, unsignedIntValue];
        Some((msg_send![screen, frame], number))
    }
}

/// macOS measures both from the bottom left corner of the main screen, and upwards. `None` if
/// the icon isn't on that screen after all.
fn place(icon: NSRect, screen: NSRect, number: u32) -> Option<IconPlace> {
    let middle = icon.origin.x + icon.size.width / 2. - screen.origin.x;
    let bottom = screen.origin.y + screen.size.height - icon.origin.y;
    let is_on_screen =
        (0. ..=screen.size.width).contains(&middle) && (0. ..=screen.size.height).contains(&bottom);
    is_on_screen.then_some(IconPlace {
        screen: number,
        middle: middle as f32,
        bottom: bottom as f32,
    })
}

impl Drop for Tray {
    fn drop(&mut self) {
        NSStatusBar::systemStatusBar().removeStatusItem(&self.item);
    }
}

define_class!(
    // SAFETY: NSObject has no rules for subclasses, and this has no `Drop`.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[ivars = Choices]
    struct Target;

    impl Target {
        #[unsafe(method(open:))]
        fn open(&self, _: Option<&AnyObject>) {
            let _ = self.ivars().unbounded_send(Choice::Open);
        }

        #[unsafe(method(sendFiles:))]
        fn send_files(&self, _: Option<&AnyObject>) {
            let _ = self.ivars().unbounded_send(Choice::SendFiles);
        }

        #[unsafe(method(stopRemote:))]
        fn stop_remote(&self, _: Option<&AnyObject>) {
            let _ = self.ivars().unbounded_send(Choice::StopRemote);
        }

        #[unsafe(method(quit:))]
        fn quit(&self, _: Option<&AnyObject>) {
            let _ = self.ivars().unbounded_send(Choice::Quit);
        }
    }
);

impl Target {
    fn new(main: MainThreadMarker, choices: Choices) -> Retained<Self> {
        let this = Self::alloc(main).set_ivars(choices);
        // SAFETY: `init` is how every NSObject starts.
        unsafe { msg_send![super(this), init] }
    }
}

#[cfg(test)]
mod tests {
    use objc2::class;
    use objc2_foundation::NSPoint;

    use super::*;

    /// Only asks, and only if this computer has a screen right now.
    #[test]
    fn a_screen_says_where_it_is() {
        // SAFETY: `mainScreen` is a class method that takes nothing and returns a screen or
        // nothing.
        let screen: *mut AnyObject = unsafe { msg_send![class!(NSScreen), mainScreen] };
        // SAFETY: It's a screen that stays for as long as this takes, or it's nothing.
        if let Some(screen) = unsafe { screen.as_ref() } {
            let (frame, _) = about_screen(screen).expect("a screen has a number");
            assert!(frame.size.width > 0. && frame.size.height > 0., "{frame:?}");
        }
    }

    #[test]
    fn finds_the_icon_from_the_top_left_of_its_screen() {
        let rect =
            |x, y, width, height| NSRect::new(NSPoint::new(x, y), NSSize::new(width, height));

        // On the main screen, whose bottom left corner is where macOS starts counting.
        let found = place(rect(1200., 949., 34., 33.), rect(0., 0., 1512., 982.), 1);
        let expected = IconPlace {
            screen: 1,
            middle: 1217.,
            bottom: 33.,
        };
        assert_eq!(found, Some(expected));

        // On a second screen, to the left of the main one and a little higher.
        let found = place(
            rect(-500., 1256., 30., 24.),
            rect(-1920., 200., 1920., 1080.),
            2,
        );
        let expected = IconPlace {
            screen: 2,
            middle: 1435.,
            bottom: 24.,
        };
        assert_eq!(found, Some(expected));

        // Pushed off the screen.
        assert_eq!(
            place(rect(-80., 949., 34., 33.), rect(0., 0., 1512., 982.), 1),
            None
        );
    }
}
