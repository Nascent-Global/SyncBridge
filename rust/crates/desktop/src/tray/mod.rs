//! The icon in the menu bar or system tray, for when the window is closed.

#[cfg(target_os = "macos")]
mod mac;
#[cfg(target_os = "macos")]
pub use mac::Tray;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub use linux::Tray;

// Built for the tests elsewhere too: see `crate::windows`.
#[cfg(any(windows, test))]
mod windows;
#[cfg(windows)]
pub use self::windows::Tray;

use futures_channel::mpsc::UnboundedSender;
use syncbridge_core::net::WebAddress;

/// Where the icon reports what happened to it. Linux and Windows do that from another thread.
pub type Choices = UnboundedSender<Choice>;

/// Where the icon is on its screen, in points from that screen's top left corner. The bubble
/// about a file hangs under it. Only macOS says where it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IconPlace {
    /// Which screen it's on, by the system's number for it.
    pub screen: u32,
    /// The middle of the icon, from the left.
    pub middle: f32,
    /// Where the icon ends, from the top.
    pub bottom: f32,
}

/// Where the icon is beside the clock on Windows, for the panel that opens upwards from it. A
/// rectangle is its left, top, right and bottom, in pixels of the whole desktop, as Windows
/// counts them. Only Windows says this.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TrayPlace {
    /// Which screen it's on, by Windows' number for it, which is also how GPUI knows the screen.
    pub screen: u64,
    pub icon: [i32; 4],
    /// The screen it's on, and the part of that which the taskbar leaves free.
    pub whole: [i32; 4],
    pub free: [i32; 4],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Choice {
    /// The icon itself was clicked: the panel opens, or closes if it's open. On Linux that's
    /// also the menu's "Open the panel".
    Panel,
    Open,
    Settings,
    /// A file from the phone, by its number in the list, should be shown in its folder. Only a
    /// plain menu has lines for these three: on a Mac they're in the panel.
    #[cfg_attr(target_os = "macos", expect(dead_code))]
    ShowFile(u64),
    /// "Sync the clipboard" and "Show alerts on this computer" should be like this from now on.
    #[cfg_attr(target_os = "macos", expect(dead_code))]
    SyncClipboard(bool),
    #[cfg_attr(target_os = "macos", expect(dead_code))]
    ShowAlerts(bool),
    /// Someone wants to pick files for the phone.
    SendFiles,
    Quit,
    /// The phone controls this computer, and shouldn't any more. Linux can't be controlled.
    #[cfg_attr(all(target_os = "linux", not(test)), expect(dead_code))]
    StopRemote,
    /// "Ring my phone", and "Stop ringing".
    Ring,
    StopRing,
    /// The web address that's on this computer's clipboard should open on the phone. Only a Mac's
    /// menu can look at the clipboard when it opens.
    #[cfg_attr(not(target_os = "macos"), expect(dead_code))]
    OpenOnPhone(WebAddress),
    /// Someone opened the icon's menu. Linux doesn't say so.
    #[cfg_attr(all(target_os = "linux", not(test)), expect(dead_code))]
    MenuOpened,
    /// Linux panels can stop and start again, or start after SyncBridge, and so can the taskbar
    /// of Windows.
    #[cfg_attr(all(target_os = "macos", not(test)), expect(dead_code))]
    IconIsGone,
    #[cfg_attr(all(target_os = "macos", not(test)), expect(dead_code))]
    IconIsBack,
}

/// How the menu's line about ringing the phone stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RingLine {
    /// There's no phone.
    Hidden,
    /// "Ring my phone".
    CanRing,
    /// The same, dimmed in its place: the phone is away, or it can't ring.
    Dimmed,
    /// "Stop ringing".
    Ringing,
}

/// What the menu's line about a copied web address says. `host` is the site of the address on
/// the clipboard, if there's one.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn link_line(host: Option<&str>) -> String {
    match host {
        Some(host) => format!("Open {host} on my phone"),
        None => "Open a copied link on my phone".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_menu_names_the_site_that_would_go() {
        assert_eq!(
            link_line(Some("museu.example")),
            "Open museu.example on my phone"
        );
        assert_eq!(link_line(None), "Open a copied link on my phone");
    }
}
