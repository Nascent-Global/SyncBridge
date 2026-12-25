//! The icon in the menu bar or system tray, for when the window is closed.

#[cfg(target_os = "macos")]
mod mac;
#[cfg(target_os = "macos")]
pub use mac::Tray;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub use linux::Tray;

use futures_channel::mpsc::UnboundedSender;

/// Where the icon reports what happened to it. Linux does that from another thread.
pub type Choices = UnboundedSender<Choice>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    Open,
    Quit,
    /// Linux panels can stop and start again.
    #[cfg_attr(target_os = "macos", expect(dead_code))]
    IconIsGone,
    #[cfg_attr(target_os = "macos", expect(dead_code))]
    IconIsBack,
}
