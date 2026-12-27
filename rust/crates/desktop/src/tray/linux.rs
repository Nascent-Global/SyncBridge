use ksni::blocking::{Handle, TrayMethods};
use ksni::menu::StandardItem;
use ksni::{Category, Icon, MenuItem, OfflineReason, ToolTip};

use super::{Choice, Choices, IconPlace, RingLine};

/// The size of `tray-linux.argb`.
const SIZE: i32 = 48;

/// The icon disappears when this is dropped.
pub struct Tray(Handle<Item>);

impl Tray {
    /// Also when there's nowhere to show it yet, because SyncBridge can start before the panel
    /// does. Then `Choice::IconIsGone` is sent before this returns, and `Choice::IconIsBack` once
    /// there's a panel. On GNOME that takes an extension, and without one it never comes. `None`
    /// if the desktop can't be asked at all.
    pub fn new(choices: Choices) -> Option<Self> {
        let item = Item {
            status: String::new(),
            can_send: false,
            ring: RingLine::Hidden,
            choices,
        };
        item.assume_sni_available(true).spawn().ok().map(Self)
    }

    /// The first line of the menu.
    pub fn set_status(&self, status: &str) {
        // An underscore would mark a shortcut, and two are shown as one.
        let status = status.replace('_', "__");
        self.0.update(|item| item.status = status);
    }

    /// A phone can't control a computer with Linux yet.
    pub fn set_controlled(&self, _: bool) {}

    /// Whether there's a phone to send files to.
    pub fn set_can_send(&self, can_send: bool) {
        self.0.update(|item| item.can_send = can_send);
    }

    /// How the line about ringing the phone stands.
    pub fn set_ring(&self, ring: RingLine) {
        self.0.update(|item| item.ring = ring);
    }

    /// A panel's menu can't look at the clipboard when it opens, so it has no line for a copied
    /// web address. On Linux that's offered from its card on the Clipboard screen.
    pub fn set_can_offer_link(&self, _: Option<bool>) {}

    /// Panels don't say where they put the icon, so there's no bubble under it on Linux.
    pub fn icon_place(&self) -> Option<IconPlace> {
        None
    }
}

impl Drop for Tray {
    fn drop(&mut self) {
        self.0.shutdown();
    }
}

struct Item {
    status: String,
    /// There's a phone to send files to.
    can_send: bool,
    ring: RingLine,
    choices: Choices,
}

impl Item {
    fn choose(&self, choice: Choice) {
        let _ = self.choices.unbounded_send(choice);
    }

    fn entry(label: &str, choice: Choice) -> MenuItem<Self> {
        StandardItem {
            label: label.into(),
            activate: Box::new(move |item: &mut Self| item.choose(choice.clone())),
            ..Default::default()
        }
        .into()
    }

    /// A line that can't be picked right now, dimmed in its place.
    fn dimmed(label: &str) -> MenuItem<Self> {
        StandardItem {
            label: label.into(),
            enabled: false,
            ..Default::default()
        }
        .into()
    }
}

impl ksni::Tray for Item {
    fn id(&self) -> String {
        "com.nascent.syncbridge".into()
    }

    fn title(&self) -> String {
        "SyncBridge".into()
    }

    fn category(&self) -> Category {
        Category::Communications
    }

    fn icon_pixmap(&self) -> Vec<Icon> {
        vec![Icon {
            width: SIZE,
            height: SIZE,
            data: include_bytes!("../../assets/tray-linux.argb").to_vec(),
        }]
    }

    fn tool_tip(&self) -> ToolTip {
        ToolTip {
            title: "SyncBridge".into(),
            ..Default::default()
        }
    }

    /// A click on the icon itself.
    fn activate(&mut self, _x: i32, _y: i32) {
        self.choose(Choice::Open);
    }

    fn menu(&self) -> Vec<MenuItem<Self>> {
        let status = StandardItem {
            label: self.status.clone(),
            enabled: false,
            ..Default::default()
        };
        let mut menu = vec![status.into()];
        if self.ring == RingLine::Ringing {
            menu.push(Self::entry("Stop ringing", Choice::StopRing));
        }
        if self.can_send {
            menu.push(Self::entry("Send files…", Choice::SendFiles));
        }
        match self.ring {
            RingLine::CanRing => menu.push(Self::entry("Ring my phone", Choice::Ring)),
            RingLine::Dimmed => menu.push(Self::dimmed("Ring my phone")),
            RingLine::Hidden | RingLine::Ringing => {}
        }
        menu.extend([
            MenuItem::Separator,
            Self::entry("Open SyncBridge", Choice::Open),
            MenuItem::Separator,
            Self::entry("Quit SyncBridge", Choice::Quit),
        ]);
        menu
    }

    fn watcher_online(&self) {
        self.choose(Choice::IconIsBack);
    }

    /// The panel stopped or restarted, or it isn't there yet. Keep going, in case it comes back.
    fn watcher_offline(&self, _: OfflineReason) -> bool {
        self.choose(Choice::IconIsGone);
        true
    }
}
