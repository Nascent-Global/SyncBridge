use ksni::blocking::{Handle, TrayMethods};
use ksni::menu::{CheckmarkItem, StandardItem, SubMenu};
use ksni::{Category, Icon, MenuItem, OfflineReason, ToolTip};

use super::{Choice, Choices, IconPlace, RingLine, TrayPlace};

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
            latest: Vec::new(),
            syncs: false,
            shows_alerts: false,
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

    /// The newest files from the phone, for "Latest files": each one's number and name.
    pub fn set_latest(&self, latest: &[(u64, String)]) {
        let latest = latest.to_vec();
        self.0.update(|item| item.latest = latest);
    }

    /// How "Sync the clipboard" and "Show alerts on this computer" stand, for their ticks.
    pub fn set_switches(&self, syncs: bool, shows_alerts: bool) {
        self.0
            .update(|item| (item.syncs, item.shows_alerts) = (syncs, shows_alerts));
    }

    /// A panel's menu can't look at the clipboard when it opens, so it has no line for a copied
    /// web address. On Linux that's offered from its card on the Clipboard screen.
    pub fn set_can_offer_link(&self, _: Option<bool>) {}

    /// Panels don't say where they put the icon, so there's no bubble under it on Linux.
    pub fn icon_place(&self) -> Option<IconPlace> {
        None
    }

    /// Nor a panel above it.
    pub fn above_place(&self) -> Option<TrayPlace> {
        None
    }

    /// A panel's icon has no way to say something by itself.
    pub fn say(&self, _: &str, _: &str) -> bool {
        false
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
    /// The newest files from the phone: each one's number and name.
    latest: Vec<(u64, String)>,
    syncs: bool,
    shows_alerts: bool,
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

    /// A line with a tick, which stands for a switch. Picking it flips the switch.
    fn tick(label: &str, is_on: bool, flip: fn(bool) -> Choice) -> MenuItem<Self> {
        CheckmarkItem {
            label: label.into(),
            checked: is_on,
            activate: Box::new(move |item: &mut Self| item.choose(flip(!is_on))),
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

    /// A click on the icon itself, where the desktop passes that on: the panel, as a small
    /// window of its own.
    fn activate(&mut self, _x: i32, _y: i32) {
        self.choose(Choice::Panel);
    }

    fn menu(&self) -> Vec<MenuItem<Self>> {
        let status = StandardItem {
            label: self.status.clone(),
            enabled: false,
            ..Default::default()
        };
        // An underscore would mark a shortcut, and two are shown as one.
        let plain = |name: &str| name.replace('_', "__");
        let mut menu = vec![status.into()];
        match self.ring {
            RingLine::Ringing => menu.push(Self::entry("Stop ringing", Choice::StopRing)),
            RingLine::CanRing => menu.push(Self::entry("Ring my phone", Choice::Ring)),
            RingLine::Dimmed => menu.push(Self::dimmed("Ring my phone")),
            RingLine::Hidden => {}
        }
        if self.can_send {
            menu.push(Self::entry("Send files…", Choice::SendFiles));
            // Choosing one shows it in its folder.
            if !self.latest.is_empty() {
                let files = self.latest.iter();
                let files =
                    files.map(|(id, name)| Self::entry(&plain(name), Choice::ShowFile(*id)));
                let latest = SubMenu {
                    label: "Latest files".into(),
                    submenu: files.collect(),
                    ..Default::default()
                };
                menu.push(latest.into());
            }
            menu.extend([
                MenuItem::Separator,
                Self::tick("Sync the clipboard", self.syncs, Choice::SyncClipboard),
                Self::tick(
                    "Show alerts on this computer",
                    self.shows_alerts,
                    Choice::ShowAlerts,
                ),
            ]);
        }
        menu.extend([
            MenuItem::Separator,
            Self::entry("Open the panel", Choice::Panel),
            Self::entry("Open SyncBridge", Choice::Open),
            Self::entry("Settings", Choice::Settings),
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
