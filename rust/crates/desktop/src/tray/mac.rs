use std::cell::{Cell, OnceCell, RefCell};

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{
    AnyThread, DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, sel,
};
use objc2_app_kit::{
    NSImage, NSMenu, NSMenuItem, NSStatusBar, NSStatusItem, NSVariableStatusItemLength,
};
use objc2_foundation::{NSData, NSObject, NSRect, NSSize, NSString, ns_string};

use syncbridge_core::net::WebAddress;

use super::{Choice, Choices, IconPlace, RingLine, TrayPlace, link_line};
use crate::screens::{copy_is_secret, host_of};

/// The icon disappears when this is dropped.
pub struct Tray {
    item: Retained<NSStatusItem>,
    status: Retained<NSMenuItem>,
    /// Only there while the phone controls this computer.
    stop_remote: Retained<NSMenuItem>,
    /// Only there with a phone.
    send_files: Retained<NSMenuItem>,
    /// "Ring my phone", and "Stop ringing" while it does.
    ring: Retained<NSMenuItem>,
    stop_ring: Retained<NSMenuItem>,
    /// The menu doesn't keep this alive by itself. It also has the line about a copied web
    /// address, which it fills in when the menu opens.
    target: Retained<Target>,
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
        let stop_ring = add(ns_string!("Stop ringing"), Some(sel!(stopRing:)));
        stop_ring.setHidden(true);
        let send_files = add(ns_string!("Send files…"), Some(sel!(sendFiles:)));
        send_files.setHidden(true);
        let link = add(
            &NSString::from_str(&link_line(None)),
            Some(sel!(openOnPhone:)),
        );
        link.setHidden(true);
        link.setEnabled(false);
        let _ = target.ivars().link.set(link);
        let ring = add(ns_string!("Ring my phone"), Some(sel!(ring:)));
        ring.setHidden(true);
        menu.addItem(&NSMenuItem::separatorItem(main));
        add(ns_string!("Open SyncBridge"), Some(sel!(open:)));
        add(ns_string!("Settings…"), Some(sel!(settings:)));
        menu.addItem(&NSMenuItem::separatorItem(main));
        add(ns_string!("Quit SyncBridge"), Some(sel!(quit:)));

        // The target hears when the menu is about to open, and looks at the clipboard then.
        // SAFETY: `setDelegate:` takes an object or nothing. The menu doesn't keep it, and the
        // target lives as long as the tray does.
        let _: () = unsafe { msg_send![&*menu, setDelegate: &*target] };

        // A click on the icon opens the panel, and the menu is for a right-click. So the icon
        // doesn't have the menu: it tells the target that it was clicked, and the target shows
        // the menu itself when that's what the click asked for.
        let item = NSStatusBar::systemStatusBar().statusItemWithLength(NSVariableStatusItemLength);
        let _ = target.ivars().menu.set(menu);
        let _ = target.ivars().item.set(item.clone());
        if let Some(button) = item.button(main) {
            // SAFETY: the target has `clicked:` and lives as long as the tray. `sendActionOn:`
            // takes the kinds of event to tell about, here either button let go, and returns
            // what it was before.
            unsafe {
                let _: () = msg_send![&*button, setTarget: &*target];
                let _: () = msg_send![&*button, setAction: sel!(clicked:)];
                let _: isize = msg_send![&*button, sendActionOn: EITHER_BUTTON_UP];
            }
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
            ring,
            stop_ring,
            target,
        })
    }

    /// The first line of the menu, which is also what a screen reader says about the icon.
    pub fn set_status(&self, status: &str) {
        self.status.setTitle(&NSString::from_str(status));
        let name = NSString::from_str(&format!("SyncBridge, {status}"));
        if let Some(button) = MainThreadMarker::new().and_then(|main| self.item.button(main)) {
            // SAFETY: every view takes a string for what it's called.
            let _: () = unsafe { msg_send![&*button, setAccessibilityLabel: &*name] };
        }
    }

    /// The newest files from the phone, and how the two switches stand. Only a panel's plain
    /// menu on Linux has lines for those: here they're in the panel under the icon.
    pub fn set_latest(&self, _: &[(u64, String)]) {}

    pub fn set_switches(&self, _: bool, _: bool) {}

    /// Whether the menu has a way to stop the phone.
    pub fn set_controlled(&self, is_controlled: bool) {
        self.stop_remote.setHidden(!is_controlled);
    }

    /// Whether there's a phone to send files to.
    pub fn set_can_send(&self, can_send: bool) {
        self.send_files.setHidden(!can_send);
    }

    /// How the line about ringing the phone stands.
    pub fn set_ring(&self, ring: RingLine) {
        self.ring
            .setHidden(matches!(ring, RingLine::Hidden | RingLine::Ringing));
        self.ring.setEnabled(ring == RingLine::CanRing);
        self.stop_ring.setHidden(ring != RingLine::Ringing);
    }

    /// Whether a web address can be offered to the phone right now: it's here, it opens them, and
    /// the clipboard is synced. `None` without a phone, and then the line isn't there. Only while
    /// one can be offered is the clipboard looked at when the menu opens, for what the line says.
    pub fn set_can_offer_link(&self, can_offer: Option<bool>) {
        let target = self.target.ivars();
        target.can_offer.set(can_offer == Some(true));
        if let Some(link) = target.link.get() {
            link.setHidden(can_offer.is_none());
        }
    }

    /// Only Windows has a panel that opens upwards from its icon.
    pub fn above_place(&self) -> Option<TrayPlace> {
        None
    }

    /// On a Mac the bubble under the icon says where SyncBridge is, and not the icon itself.
    pub fn say(&self, _: &str, _: &str) -> bool {
        false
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

/// `NSEventMaskLeftMouseUp` and `NSEventMaskRightMouseUp`.
const EITHER_BUTTON_UP: usize = (1 << 2) | (1 << 4);
/// `NSEventTypeRightMouseDown` and `NSEventTypeRightMouseUp`.
const RIGHT_BUTTON: [usize; 2] = [3, 4];
/// `NSEventModifierFlagControl`.
const CONTROL: usize = 1 << 18;

/// Whether a click on the icon asks for the plain menu: a right-click, or a click with Control
/// held, which is the same thing on a Mac. Anything else opens the panel, also Space or Return
/// when the keyboard is on the icon. `kind` is what kind of event the click was, if there's one.
fn wants_menu(kind: Option<usize>, held: usize) -> bool {
    kind.is_some_and(|kind| RIGHT_BUTTON.contains(&kind) || held & CONTROL != 0)
}

/// What the menu's target keeps.
struct Kept {
    choices: Choices,
    /// The plain menu, and the icon that it's shown from on a right-click.
    menu: OnceCell<Retained<NSMenu>>,
    item: OnceCell<Retained<NSStatusItem>>,
    /// The line about a copied web address.
    link: OnceCell<Retained<NSMenuItem>>,
    /// The phone is here and opens web addresses.
    can_offer: Cell<bool>,
    /// The address that was on the clipboard when the menu last opened.
    address: RefCell<Option<WebAddress>>,
}

define_class!(
    // SAFETY: NSObject has no rules for subclasses, and this has no `Drop`.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[ivars = Kept]
    struct Target;

    impl Target {
        #[unsafe(method(open:))]
        fn open(&self, _: Option<&AnyObject>) {
            self.choose(Choice::Open);
        }

        #[unsafe(method(sendFiles:))]
        fn send_files(&self, _: Option<&AnyObject>) {
            self.choose(Choice::SendFiles);
        }

        #[unsafe(method(stopRemote:))]
        fn stop_remote(&self, _: Option<&AnyObject>) {
            self.choose(Choice::StopRemote);
        }

        #[unsafe(method(ring:))]
        fn ring(&self, _: Option<&AnyObject>) {
            self.choose(Choice::Ring);
        }

        #[unsafe(method(stopRing:))]
        fn stop_ring(&self, _: Option<&AnyObject>) {
            self.choose(Choice::StopRing);
        }

        /// The address that the line named when the menu opened, and no other.
        #[unsafe(method(openOnPhone:))]
        fn open_on_phone(&self, _: Option<&AnyObject>) {
            if let Some(address) = self.ivars().address.borrow_mut().take() {
                self.choose(Choice::OpenOnPhone(address));
            }
        }

        #[unsafe(method(settings:))]
        fn settings(&self, _: Option<&AnyObject>) {
            self.choose(Choice::Settings);
        }

        #[unsafe(method(quit:))]
        fn quit(&self, _: Option<&AnyObject>) {
            self.choose(Choice::Quit);
        }

        /// The icon was clicked, or pressed with the keyboard.
        #[unsafe(method(clicked:))]
        fn clicked(&self, _: Option<&AnyObject>) {
            let (kind, held) = current_click();
            if wants_menu(kind, held) {
                self.show_menu();
            } else {
                self.choose(Choice::Panel);
            }
        }

        /// macOS calls this right before it shows the menu. Only now is the clipboard looked at,
        /// because someone opened the menu, and only for text that is one web address. Not at
        /// all while the clipboard isn't synced or nothing could be offered, and not what a
        /// password manager copied: the same rule as for what's sent by itself.
        #[unsafe(method(menuNeedsUpdate:))]
        fn menu_needs_update(&self, _: Option<&AnyObject>) {
            self.choose(Choice::MenuOpened);
            let kept = self.ivars();
            let looks = may_look(kept.can_offer.get(), copy_is_secret);
            let text = if looks { copied_text() } else { None };
            let address = text.and_then(|text| WebAddress::new(&text));
            if let Some(link) = kept.link.get() {
                let host = address.as_ref().map(host_of);
                link.setTitle(&NSString::from_str(&link_line(host.as_deref())));
                link.setEnabled(address.is_some() && kept.can_offer.get());
            }
            *kept.address.borrow_mut() = address;
        }
    }
);

impl Target {
    fn new(main: MainThreadMarker, choices: Choices) -> Retained<Self> {
        let this = Self::alloc(main).set_ivars(Kept {
            choices,
            menu: OnceCell::new(),
            item: OnceCell::new(),
            link: OnceCell::new(),
            can_offer: Cell::new(false),
            address: RefCell::new(None),
        });
        // SAFETY: `init` is how every NSObject starts.
        unsafe { msg_send![super(this), init] }
    }

    fn choose(&self, choice: Choice) {
        let _ = self.ivars().choices.unbounded_send(choice);
    }

    /// Shows the plain menu from the icon, the way macOS shows an icon's own: for as long as
    /// this takes the icon has the menu, and a click on it opens that.
    fn show_menu(&self) {
        let kept = self.ivars();
        let (Some(menu), Some(item)) = (kept.menu.get(), kept.item.get()) else {
            return;
        };
        let Some(button) = MainThreadMarker::new().and_then(|main| item.button(main)) else {
            return;
        };
        item.setMenu(Some(menu));
        // SAFETY: `performClick:` takes whoever asks, or nothing. It returns when the menu is
        // closed again.
        let _: () = unsafe { msg_send![&*button, performClick: None::<&AnyObject>] };
        item.setMenu(None);
    }
}

/// What kind of event is being handled right now, and which of Shift, Control and the others
/// were held with it.
fn current_click() -> (Option<usize>, usize) {
    // SAFETY: `sharedApplication` always returns the app. `currentEvent` returns an event or
    // nothing, and `type` and `modifierFlags` take nothing and return numbers.
    unsafe {
        let app: Retained<AnyObject> = msg_send![objc2::class!(NSApplication), sharedApplication];
        let event: Option<Retained<AnyObject>> = msg_send![&*app, currentEvent];
        match event {
            Some(event) => (
                Some(msg_send![&*event, type]),
                msg_send![&*event, modifierFlags],
            ),
            None => (None, 0),
        }
    }
}

/// Whether the menu looks at what's copied. `is_secret` is only asked when it would: it says
/// whether a password manager marked what's there, without reading it.
fn may_look(can_offer: bool, is_secret: impl FnOnce() -> bool) -> bool {
    can_offer && !is_secret()
}

/// The text on the clipboard, if there's any.
fn copied_text() -> Option<String> {
    // SAFETY: `generalPasteboard` is a class method that takes nothing and returns an object.
    // `stringForType:` takes the name of a kind and returns a string or nothing.
    unsafe {
        let pasteboard: Option<Retained<AnyObject>> =
            msg_send![objc2::class!(NSPasteboard), generalPasteboard];
        let text: Option<Retained<NSString>> = msg_send![
            &*pasteboard?,
            stringForType: ns_string!("public.utf8-plain-text"),
        ];
        text.map(|text| text.to_string())
    }
}

#[cfg(test)]
mod tests {
    use objc2::class;
    use objc2_foundation::NSPoint;

    use super::*;

    #[test]
    fn a_click_opens_the_panel_and_a_right_click_the_menu() {
        // `NSEventTypeLeftMouseUp` is 2, and a key going down is 10.
        assert!(!wants_menu(Some(2), 0));
        assert!(wants_menu(Some(4), 0) && wants_menu(Some(3), 0));
        // Control with a click is a right-click on a Mac.
        assert!(wants_menu(Some(2), CONTROL));
        assert!(!wants_menu(Some(2), 1 << 17));
        // Space or Return with the keyboard on the icon, and whatever has no event at all.
        assert!(!wants_menu(Some(10), 0) && !wants_menu(None, 0));
    }

    #[test]
    fn the_menu_only_looks_at_what_is_copied_while_it_could_be_offered() {
        assert!(may_look(true, || false));
        // A password manager's copy is left alone.
        assert!(!may_look(true, || true));
        // Sync is off, there's no phone, or it doesn't open addresses: nothing is looked at,
        // also not whether it's a secret.
        assert!(!may_look(false, || panic!("nothing is asked")));
    }

    /// Whether these exist in this macOS, and take and return what's written above. Nothing is
    /// called, so nobody's clipboard is read.
    #[test]
    fn macos_has_what_the_menu_asks() {
        use objc2::runtime::AnyClass;

        let pasteboard = AnyClass::get(c"NSPasteboard").unwrap();
        let text = sel!(stringForType:);
        pasteboard
            .verify_sel::<(&NSString,), *mut NSString>(text)
            .unwrap();
        let menu = AnyClass::get(c"NSMenu").unwrap();
        menu.verify_sel::<(&AnyObject,), ()>(sel!(setDelegate:))
            .unwrap();
        // What the icon is told, and what a click is asked.
        let button = AnyClass::get(c"NSStatusBarButton").unwrap();
        button
            .verify_sel::<(&AnyObject,), ()>(sel!(setTarget:))
            .unwrap();
        button
            .verify_sel::<(objc2::runtime::Sel,), ()>(sel!(setAction:))
            .unwrap();
        button
            .verify_sel::<(usize,), isize>(sel!(sendActionOn:))
            .unwrap();
        button
            .verify_sel::<(Option<&AnyObject>,), ()>(sel!(performClick:))
            .unwrap();
        button
            .verify_sel::<(&NSString,), ()>(sel!(setAccessibilityLabel:))
            .unwrap();
        let event = AnyClass::get(c"NSEvent").unwrap();
        event.verify_sel::<(), usize>(sel!(type)).unwrap();
        event.verify_sel::<(), usize>(sel!(modifierFlags)).unwrap();
    }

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
