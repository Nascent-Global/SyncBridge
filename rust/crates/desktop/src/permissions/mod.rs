//! What SyncBridge needs to be allowed on a Mac: whether it is, as far as macOS lets an app know,
//! and the exact page of System Settings for each. Nobody has to go and find a setting.
//!
//! Windows asks about less: its firewall asks once when SyncBridge first listens, notifications
//! are on until someone switches them off, and it lets a program move the pointer without asking.
//! What it tells an app without a library of its own is less still, so there this mostly knows the
//! page of Windows' Settings for each.
//!
//! Linux has no such permissions. What can keep the phone out there is a firewall, which asks
//! nobody: `firewall` looks whether one is on and asks it to let SyncBridge through.

// Elsewhere nothing has to be allowed, so nobody asks.
#![cfg_attr(not(target_os = "macos"), allow(dead_code))]

#[cfg(target_os = "macos")]
pub mod accessibility;
pub mod firewall;
mod known;
#[cfg(target_os = "macos")]
mod mac;
#[cfg(target_os = "macos")]
mod share_menu;

use gpui::App;

pub use known::{Known, TryPorts, share_menu_works};
#[cfg(target_os = "macos")]
pub use mac::is_in_bundle;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Permission {
    /// Finding the phone and talking to it.
    LocalNetwork,
    /// The phone's notifications in the notification centre.
    Notifications,
    /// The same as banners on the screen, which someone can switch off by themselves.
    Banners,
    /// Moving the pointer and pressing keys, for the remote.
    Accessibility,
    /// "SyncBridge" in the Share menu.
    ShareMenu,
    /// Being started by macOS when someone logs in.
    OpenAtLogin,
}

/// What can be known about one of them. macOS doesn't tell everything, and then this says so.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Granted,
    Refused,
    /// Nobody was asked yet, or nobody switched it on in SyncBridge.
    NotAsked,
    /// It doesn't work right now. macOS doesn't say whether that was refused or never answered.
    NotGranted,
    /// Nobody can tell.
    Unknown,
}

impl Permission {
    /// What macOS says about it. This can take a moment, so ask away from the main thread. It never
    /// makes macOS ask anyone anything.
    ///
    /// Only the local network can't be asked about: macOS has nothing for that. `local_network`
    /// works it out from what the search saw.
    #[cfg(target_os = "macos")]
    pub fn state(self) -> State {
        match self {
            Permission::LocalNetwork => State::Unknown,
            Permission::ShareMenu => share_menu::state(),
            Permission::Notifications => notifications(mac::notifications()),
            Permission::Banners => banners(mac::notifications()),
            Permission::Accessibility if accessibility::is_allowed() => State::Granted,
            Permission::Accessibility => State::NotGranted,
            Permission::OpenAtLogin => mac::login(),
        }
    }

    /// Where someone can change it. Each of these was looked up in macOS 27.3 itself: the page
    /// says in its `Info.plist` that it goes by that name, and macOS uses the same address. Only
    /// the part after "?" for the local network isn't in there any more. Then it's the page above
    /// it, Privacy & Security.
    pub fn settings(self) -> &'static str {
        match self {
            Permission::LocalNetwork => {
                "x-apple.systempreferences:com.apple.preference.security?Privacy_LocalNetwork"
            }
            // Both switches are on SyncBridge's own page.
            Permission::Notifications | Permission::Banners => {
                "x-apple.systempreferences:com.apple.preference.notifications?id=com.nascent.syncbridge"
            }
            Permission::Accessibility => {
                "x-apple.systempreferences:com.apple.settings.PrivacySecurity.extension?Privacy_Accessibility"
            }
            Permission::ShareMenu => {
                "x-apple.systempreferences:com.apple.ExtensionsPreferences?extensionPointIdentifier=com.apple.share-services"
            }
            Permission::OpenAtLogin => {
                "x-apple.systempreferences:com.apple.LoginItems-Settings.extension?BackgroundItems"
            }
        }
    }

    /// The same on Windows, from Microsoft's list of the addresses of its Settings. `None` for
    /// what Windows has no switch for.
    pub fn windows_settings(self) -> Option<&'static str> {
        match self {
            // Where the network is marked as private or public. The firewall lets nothing in
            // from a public one.
            Permission::LocalNetwork => Some("ms-settings:network-status"),
            Permission::Notifications | Permission::Banners => Some("ms-settings:notifications"),
            Permission::OpenAtLogin => Some("ms-settings:startupapps"),
            Permission::Accessibility | Permission::ShareMenu => None,
        }
    }

    /// The system's page for it, on a Mac and on Windows. Linux has no such page: what stands
    /// in the way there is a firewall, and SyncBridge's own page of permissions asks it.
    pub fn open_settings(self, cx: &mut App) {
        if firewall::is_here() {
            // After whatever was pressed is done with, because this opens a window.
            cx.defer(crate::background::show_permissions);
            return;
        }
        let page = if cfg!(target_os = "macos") {
            Some(self.settings())
        } else if cfg!(windows) {
            self.windows_settings()
        } else {
            None
        };
        if let Some(page) = page {
            cx.open_url(page);
        }
    }
}

/// What the search for phones saw, which is all there is to go by for the local network.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Seen {
    /// This computer has an address on a network.
    pub has_network: bool,
    /// The socket said no when it sent the question (`Search::is_blocked`).
    pub is_blocked: bool,
    /// Another device was heard since it last said no, or is connected.
    pub has_heard: bool,
}

impl Seen {
    pub fn nothing() -> Self {
        Self {
            has_network: true,
            is_blocked: false,
            has_heard: false,
        }
    }

    /// How the search is doing. A no takes back what was heard before: someone switched it off.
    pub fn searched(self, has_network: bool, is_blocked: bool, has_found: bool) -> Self {
        Self {
            has_network,
            is_blocked,
            has_heard: !is_blocked && (self.has_heard || has_found),
        }
    }

    /// The phone is connected. Nothing is searched for then, so an old no doesn't count any more.
    pub fn connected() -> Self {
        Self {
            has_heard: true,
            ..Self::nothing()
        }
    }
}

/// Whether the local network can be used, from what was seen. Silence means nothing: there may be
/// no phone, and macOS can hold back a new program's questions for a while without an error.
///
/// Connect and Permissions both go by this, so they never say two things (`Known::is_blocked`).
pub fn local_network(seen: Seen) -> State {
    if seen.has_network && seen.is_blocked {
        State::NotGranted
    } else if seen.has_heard {
        State::Granted
    } else {
        State::Unknown
    }
}

/// What macOS has about SyncBridge's notifications, as the numbers in `UNNotificationSettings.h`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Notifying {
    authorization: isize,
    alert: isize,
    style: isize,
}

fn notifications(notifying: Option<Notifying>) -> State {
    match notifying.map(|notifying| notifying.authorization) {
        Some(0) => State::NotAsked,
        Some(1) => State::Refused,
        // Also "provisional": they arrive in the notification centre without a sound.
        Some(2 | 3) => State::Granted,
        _ => State::Unknown,
    }
}

fn banners(notifying: Option<Notifying>) -> State {
    match (notifications(notifying), notifying) {
        (State::Granted, Some(Notifying { alert, style, .. })) => {
            // "Enabled", and any style but "none".
            if alert == 2 && style != 0 {
                State::Granted
            } else {
                State::Refused
            }
        }
        (state, _) => state,
    }
}

/// The same on Windows. `is_switched_off` is what Windows noted when someone used the switch in
/// its Settings, under Apps, Startup, and nothing until someone did.
#[cfg(any(windows, test))]
fn login_on_windows(is_on: bool, is_switched_off: Option<bool>) -> State {
    match (is_on, is_switched_off) {
        (false, _) => State::NotAsked,
        (true, Some(true)) => State::Refused,
        (true, Some(false)) => State::Granted,
        (true, None) => State::Unknown,
    }
}

/// `is_on` is SyncBridge's own switch, and `status` the number in `SMAppService.h`. Someone can
/// switch it off in System Settings while SyncBridge's own entry is still there.
fn login(is_on: bool, status: Option<isize>) -> State {
    match (is_on, status) {
        (false, _) => State::NotAsked,
        (true, Some(1)) => State::Granted,
        (true, Some(2)) => State::Refused,
        _ => State::Unknown,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Permission; 6] = [
        Permission::LocalNetwork,
        Permission::Notifications,
        Permission::Banners,
        Permission::Accessibility,
        Permission::ShareMenu,
        Permission::OpenAtLogin,
    ];

    #[test]
    fn every_permission_has_a_page_of_system_settings() {
        for permission in ALL {
            let page = permission.settings();
            assert!(
                page.starts_with("x-apple.systempreferences:com.apple."),
                "{page}"
            );
            assert!(page.contains('?'), "{page} is only a front page");
        }
    }

    #[test]
    fn windows_has_a_page_for_what_it_has_a_switch_for() {
        for permission in ALL {
            let page = permission.windows_settings();
            let has_switch = !matches!(
                permission,
                Permission::Accessibility | Permission::ShareMenu
            );
            assert_eq!(page.is_some(), has_switch, "{permission:?}");
            // Only ever a page of Windows' own Settings.
            assert!(page.is_none_or(|page| page.starts_with("ms-settings:") && page.len() > 12));
        }
    }

    #[test]
    fn opening_with_windows_can_be_switched_off_in_its_settings() {
        assert_eq!(login_on_windows(false, Some(true)), State::NotAsked);
        assert_eq!(login_on_windows(true, Some(true)), State::Refused);
        assert_eq!(login_on_windows(true, Some(false)), State::Granted);
        // Nobody touched the switch there, so Windows noted nothing.
        assert_eq!(login_on_windows(true, None), State::Unknown);
    }

    #[test]
    fn silence_on_the_network_proves_nothing() {
        let state = |has_network, is_blocked, has_heard| {
            local_network(Seen {
                has_network,
                is_blocked,
                has_heard,
            })
        };
        assert_eq!(state(true, false, false), State::Unknown);
        assert_eq!(state(true, true, false), State::NotGranted);
        assert_eq!(state(true, false, true), State::Granted);
        // Without a network the socket says no as well.
        assert_eq!(state(false, true, false), State::Unknown);
    }

    #[test]
    fn a_no_from_the_network_counts_until_something_is_heard() {
        let searched = |seen: Seen, is_blocked, has_found| {
            let seen = seen.searched(true, is_blocked, has_found);
            (seen, local_network(seen))
        };
        let (seen, state) = searched(Seen::nothing(), true, false);
        assert_eq!(state, State::NotGranted);
        // Someone allowed it, and a phone answers.
        let (seen, state) = searched(seen, false, true);
        assert_eq!(state, State::Granted);
        // It has worked once, which stays true while nobody answers.
        let (seen, state) = searched(seen, false, false);
        assert_eq!(state, State::Granted);
        // Someone switched it off again.
        let (seen, state) = searched(seen, true, false);
        assert_eq!(state, State::NotGranted);
        assert_eq!(searched(seen, false, false).1, State::Unknown);
        assert_eq!(local_network(Seen::connected()), State::Granted);
    }

    #[test]
    fn banners_can_be_off_while_notifications_are_on() {
        let states = |authorization, alert, style| {
            let notifying = Some(Notifying {
                authorization,
                alert,
                style,
            });
            (notifications(notifying), banners(notifying))
        };
        assert_eq!(states(0, 0, 0), (State::NotAsked, State::NotAsked));
        assert_eq!(states(1, 1, 0), (State::Refused, State::Refused));
        assert_eq!(states(2, 2, 1), (State::Granted, State::Granted));
        assert_eq!(states(2, 2, 0), (State::Granted, State::Refused));
        assert_eq!(states(2, 1, 1), (State::Granted, State::Refused));
        // Outside an app bundle there's no answer.
        assert_eq!(
            (notifications(None), banners(None)),
            (State::Unknown, State::Unknown)
        );
    }

    #[test]
    fn opening_at_login_can_be_switched_off_by_the_system() {
        assert_eq!(login(false, Some(1)), State::NotAsked);
        assert_eq!(login(true, Some(1)), State::Granted);
        assert_eq!(login(true, Some(2)), State::Refused);
        // Written a moment ago, so macOS doesn't know it yet.
        assert_eq!(login(true, Some(3)), State::Unknown);
        assert_eq!(login(true, None), State::Unknown);
    }
}
