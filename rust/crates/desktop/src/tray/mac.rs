use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{
    AnyThread, DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, sel,
};
use objc2_app_kit::{
    NSImage, NSMenu, NSMenuItem, NSStatusBar, NSStatusItem, NSVariableStatusItemLength,
};
use objc2_foundation::{NSData, NSObject, NSSize, NSString, ns_string};

use super::{Choice, Choices};

/// The icon disappears when this is dropped.
pub struct Tray {
    item: Retained<NSStatusItem>,
    status: Retained<NSMenuItem>,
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
            // SAFETY: `target` has both actions, and it lives as long as the menu.
            unsafe {
                let item =
                    menu.addItemWithTitle_action_keyEquivalent(title, action, ns_string!(""));
                item.setTarget(Some(&target));
                item
            }
        };
        let status = add(ns_string!(""), None);
        status.setEnabled(false);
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
            _target: target,
        })
    }

    /// The first line of the menu.
    pub fn set_status(&self, status: &str) {
        self.status.setTitle(&NSString::from_str(status));
    }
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
