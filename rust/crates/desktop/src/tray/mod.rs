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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    Open,
    /// Someone wants to pick files for the phone.
    SendFiles,
    Quit,
    /// The phone controls this computer, and shouldn't any more. Linux can't be controlled.
    #[cfg_attr(all(target_os = "linux", not(test)), expect(dead_code))]
    StopRemote,
    /// Linux panels can stop and start again, or start after SyncBridge, and so can the taskbar
    /// of Windows.
    #[cfg_attr(all(target_os = "macos", not(test)), expect(dead_code))]
    IconIsGone,
    #[cfg_attr(all(target_os = "macos", not(test)), expect(dead_code))]
    IconIsBack,
}
