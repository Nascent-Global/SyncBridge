//! What a Mac has to allow, one line for each: what it's for, how it stands, and the one button that
//! asks or opens the exact page of System Settings. It's a page of Settings, and it's shown once over
//! the window after the first pairing. Nothing on it asks by itself.
//!
//! Windows has two of them: its firewall, which asks once by itself, and notifications, which are
//! on until someone switches them off. It tells SyncBridge about neither, so each line says what
//! it's for and opens its page of Windows' Settings.
//!
//! Linux has nothing like it, so there's no such page there.

use gpui::{AnyElement, App, Entity, FocusHandle, Hsla, SharedString, Window, div, prelude::*, px};

use crate::alerts;
use crate::permissions::{Known, Permission, State};
use crate::theme::Theme;
use crate::ui::{
    bare_line, button, compact_line, fit, focus_of, line_with, on, primary_button, stands,
    switch_in,
};

/// What the system says when it says nothing.
const CANNOT_KNOW: &str = if cfg!(windows) {
    "Windows doesn’t tell SyncBridge. Open settings to see"
} else {
    "macOS doesn’t tell SyncBridge. Open settings to see"
};
/// The switch that starts SyncBridge with the computer. No window opens then, so it doesn't say
/// "open".
pub const AT_START: &str = if cfg!(target_os = "macos") {
    "Start with this Mac"
} else {
    "Start with this computer"
};
/// What that means, and where SyncBridge is then.
pub const AT_START_MEANS: &str = if cfg!(target_os = "macos") {
    "Without a window. It waits under its icon in the menu bar"
} else {
    "Without a window. It waits as an icon beside the clock"
};
/// Where the local network's switch is. This macOS has no address for the page itself, so its button
/// only gets as far as Privacy & Security.
const LOCAL_NETWORK_IS_IN: &str = "It’s in Privacy & Security, then Local Network";
/// The page that opens on Windows is the one about networks. What matters is one step further.
const NETWORK_HAS_TO_BE_PRIVATE: &str =
    "If your phone isn’t found: under the network’s properties, choose Private network";
/// What the local network is for, and what Windows does about it by itself.
const NETWORK_IS_FOR: &str = "SyncBridge finds your phone on this network and moves files, copied \
                              text and alerts between them.";
const FIREWALL_ASKS: &str = "Windows’ firewall asks about it once, when SyncBridge first looks \
                             for your phone.";
/// Why the remote needs macOS's trust.
pub const TRUST: &str = "To move the pointer, click and type for you, macOS has to trust SyncBridge. \
                         You switch it on in the list that opens.";

/// What there is to say about one of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Says {
    Allowed,
    NotYet,
    /// Notifications are allowed, and don't show on the screen.
    BannersOff,
    CannotKnow,
    /// Nobody was asked, so there's nothing to say yet, except that macOS will ask.
    Nothing,
}

/// The one thing to do about it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Does {
    /// Shows a notification, and macOS asks when it sees the first one.
    ShowMeOne,
    /// macOS shows its own question.
    Continue,
    OpenSettings(Permission),
}

pub fn about_network(state: State) -> (Says, Option<Does>) {
    let settings = Some(Does::OpenSettings(Permission::LocalNetwork));
    match state {
        State::Granted => (Says::Allowed, None),
        State::Refused | State::NotGranted => (Says::NotYet, settings),
        State::NotAsked | State::Unknown => (Says::CannotKnow, settings),
    }
}

/// macOS is only made to ask once in a run of the app (`alerts::has_asked`). If someone let that
/// question pass, "Show me one" would do nothing, so then it's macOS's page.
pub fn about_notifications(
    notifications: State,
    banners: State,
    has_asked: bool,
) -> (Says, Option<Does>) {
    let settings = Some(Does::OpenSettings(Permission::Notifications));
    match (notifications, banners) {
        (State::NotAsked, _) if !has_asked => (Says::Nothing, Some(Does::ShowMeOne)),
        (State::NotAsked | State::Refused | State::NotGranted, _) => (Says::NotYet, settings),
        (State::Granted, State::Refused) => (Says::BannersOff, settings),
        (State::Granted, _) => (Says::Allowed, None),
        (State::Unknown, _) => (Says::CannotKnow, settings),
    }
}

/// macOS only shows its question once, so after that there's its page.
pub fn about_control(state: State, has_asked: bool) -> (Says, Option<Does>) {
    match state {
        State::Granted => (Says::Allowed, None),
        _ if has_asked => {
            let settings = Does::OpenSettings(Permission::Accessibility);
            (Says::NotYet, Some(settings))
        }
        _ => (Says::NotYet, Some(Does::Continue)),
    }
}

pub fn about_share_menu(state: State) -> (Says, Option<Does>) {
    let settings = Some(Does::OpenSettings(Permission::ShareMenu));
    match state {
        State::Granted => (Says::Allowed, None),
        State::Refused | State::NotGranted => (Says::NotYet, settings),
        State::NotAsked | State::Unknown => (Says::CannotKnow, settings),
    }
}

/// The ones this system has, in the order they're listed. Opening at the start is a switch of its
/// own. Windows asks nobody about the remote, and has no Share menu for a program like this one.
fn there_are(is_windows: bool) -> &'static [Permission] {
    if is_windows {
        &[Permission::LocalNetwork, Permission::Notifications]
    } else {
        &[
            Permission::LocalNetwork,
            Permission::Notifications,
            Permission::Accessibility,
            Permission::ShareMenu,
        ]
    }
}

/// Whether this system has such a page at all.
pub fn has_page() -> bool {
    cfg!(any(target_os = "macos", windows))
}

fn about(permission: Permission, known: &Known) -> (Says, Option<Does>) {
    match permission {
        Permission::LocalNetwork => about_network(known.state(Permission::LocalNetwork)),
        Permission::Accessibility => about_control(
            known.state(Permission::Accessibility),
            known.has_asked_for_control(),
        ),
        Permission::ShareMenu => about_share_menu(known.state(Permission::ShareMenu)),
        // Banners are a part of notifications, and opening at the start has its switch.
        Permission::Notifications | Permission::Banners | Permission::OpenAtLogin => {
            about_notifications(
                known.state(Permission::Notifications),
                known.state(Permission::Banners),
                alerts::has_asked(),
            )
        }
    }
}

/// The ones that are allowed or not, with how each stands.
fn all(known: &Known) -> Vec<(Permission, Says, Option<Does>)> {
    let all = there_are(cfg!(windows)).iter();
    all.map(|permission| {
        let (says, does) = about(*permission, known);
        (*permission, says, does)
    })
    .collect()
}

/// "3 of 4 allowed", for the line that leads here. Nothing on Windows, which tells too little to
/// count: the line would say that something is missing when nothing is.
pub fn how_many(known: &Known) -> Option<String> {
    let all = all(known);
    let allowed = all.iter().filter(|(_, says, _)| *says == Says::Allowed);
    (!cfg!(windows)).then(|| format!("{} of {} allowed", allowed.count(), all.len()))
}

/// What a line is called, and the sentence about what it's for.
fn words_for(
    permission: Permission,
    phone: &str,
    says: Says,
    is_windows: bool,
) -> (&'static str, String) {
    match permission {
        Permission::LocalNetwork if is_windows => {
            ("Local network", format!("{NETWORK_IS_FOR} {FIREWALL_ASKS}"))
        }
        Permission::LocalNetwork => ("Local network", NETWORK_IS_FOR.into()),
        Permission::Accessibility => ("Accessibility, for the remote", TRUST.into()),
        Permission::ShareMenu => (
            "“SyncBridge” in the Share menu",
            "Send from the Share menu in the Finder and other apps.".into(),
        ),
        Permission::Notifications | Permission::Banners | Permission::OpenAtLogin => {
            let name = if is_windows {
                "Notifications"
            } else {
                "Notifications and banners"
            };
            (name, like_its_own_on(phone, says, is_windows))
        }
    }
}

/// How it stands, as an icon and in words.
pub fn standing(theme: &Theme, says: Says) -> Option<gpui::Div> {
    let (icon, words) = match says {
        Says::Allowed => (Some("check"), "Allowed"),
        Says::NotYet => (Some("close"), "Not allowed yet"),
        Says::BannersOff => (Some("close"), "Banners are off"),
        Says::CannotKnow => (None, CANNOT_KNOW),
        Says::Nothing => return None,
    };
    Some(stands(theme, icon, words))
}

/// The button for it. `about` is what it's about, for a screen reader, because several of these say
/// the same. `behind` is the colour around it.
pub fn does_button(
    theme: &Theme,
    does: Does,
    about: &str,
    behind: Hsla,
    known: &Entity<Known>,
    phone: &str,
) -> impl IntoElement + use<> {
    does_button_as(theme, does, about, behind, known, phone, false)
}

/// The same where it's the one thing to do: on Material's card about what this computer holds
/// back, where it's the filled button. In Classic it's the ordinary one.
pub fn does_main_button(
    theme: &Theme,
    does: Does,
    about: &str,
    behind: Hsla,
    known: &Entity<Known>,
    phone: &str,
) -> impl IntoElement + use<> {
    does_button_as(
        theme,
        does,
        about,
        behind,
        known,
        phone,
        theme.is_material(),
    )
}

fn does_button_as(
    theme: &Theme,
    does: Does,
    about: &str,
    behind: Hsla,
    known: &Entity<Known>,
    phone: &str,
    is_main: bool,
) -> impl IntoElement + use<> {
    let label = match does {
        Does::ShowMeOne => "Show me one",
        Does::Continue => "Continue",
        Does::OpenSettings(_) => "Open settings",
    };
    let (known, phone) = (known.clone(), phone.to_string());
    let button = if is_main {
        primary_button(theme, label)
    } else {
        button(theme, label)
    };
    on(behind, theme, button)
        .id(SharedString::from(format!("{label}: {about}")))
        .aria_label(format!("{label}: {about}"))
        .on_click(move |_, _, cx| match does {
            Does::ShowMeOne => {
                known.update(cx, |known, cx| known.show_example(phone.clone(), cx));
            }
            Does::Continue => known.update(cx, |known, cx| known.ask_for_control(cx)),
            Does::OpenSettings(permission) => permission.open_settings(cx),
        })
}

/// The sentence about notifications. It only promises a question that's still to come.
pub fn like_its_own(phone: &str, says: Says) -> String {
    like_its_own_on(phone, says, cfg!(windows))
}

fn like_its_own_on(phone: &str, says: Says, is_windows: bool) -> String {
    if is_windows {
        // Windows asks nobody, so nothing is promised about a question.
        return format!(
            "Alerts from {phone} show like this computer’s own, until someone switches them off \
             in Windows’ Settings."
        );
    }
    let what = format!("Alerts from {phone} show like this Mac’s own.");
    if says == Says::Nothing {
        format!("{what} macOS will ask once.")
    } else {
        what
    }
}

/// Where to go from the page that opens, if that isn't the right one yet.
fn from_there(does: Option<Does>, is_windows: bool) -> Option<&'static str> {
    let is_network = does == Some(Does::OpenSettings(Permission::LocalNetwork));
    is_network.then_some(if is_windows {
        NETWORK_HAS_TO_BE_PRIVATE
    } else {
        LOCAL_NETWORK_IS_IN
    })
}

/// What's said under the switch when the system doesn't go along with it.
fn switched_off_by_system(is_windows: bool) -> &'static str {
    if is_windows {
        "Switched off in Windows’ Settings"
    } else {
        "Not allowed on this Mac yet"
    }
}

/// What opening at the start is for, on the page of permissions.
fn starts_with(is_windows: bool) -> &'static str {
    if is_windows {
        "SyncBridge starts with Windows, without a window, so files can arrive."
    } else {
        "SyncBridge starts with this Mac, without a window, so files can arrive."
    }
}

/// A line, and the focus of what's in it, so that a list can scroll along with the keyboard.
pub type Row = (AnyElement, FocusHandle);

/// All of them. `behind` is the colour they're on.
pub fn lines(
    theme: &Theme,
    known: &Entity<Known>,
    phone: &str,
    behind: Hsla,
    window: &mut Window,
    cx: &mut App,
) -> Vec<Row> {
    let is_windows = cfg!(windows);
    let about = all(known.read(cx));
    let mut rows: Vec<Row> = Vec::new();
    for (permission, says, does) in about {
        let (name, sentence) = words_for(permission, phone, says, is_windows);
        let focus = focus_of(name, window, cx);
        let below = standing(theme, says).map(|stands| {
            let from_there = from_there(does, is_windows);
            let from_there = from_there.map(|where_to| div().mt(px(2.)).child(where_to));
            div().mt(px(6.)).child(stands).children(from_there)
        });
        let row = fit(line_with(theme, name, Some(sentence.into()), below))
            .track_focus(&focus)
            .children(does.map(|does| does_button(theme, does, name, behind, known, phone)));
        rows.push((row.into_any_element(), focus));
    }
    rows.extend(at_start(
        theme,
        known,
        Some(starts_with(is_windows)),
        behind,
        window,
        cx,
    ));
    rows
}

/// Opening with the computer: a switch, which shows what was chosen here. If someone took that away
/// in System Settings, a second line says so, with the button that goes there. Without a
/// `sentence` it's the short line that Material's panel under the icon has.
pub fn at_start(
    theme: &Theme,
    known: &Entity<Known>,
    sentence: Option<&'static str>,
    behind: Hsla,
    window: &mut Window,
    cx: &mut App,
) -> Vec<Row> {
    let focus = focus_of(AT_START, window, cx);
    let is_on = known.read(cx).opens_at_start();
    let row = match sentence {
        Some(sentence) => fit(line_with(theme, AT_START, Some(sentence.into()), None)),
        None => fit(compact_line(AT_START)),
    };
    let flipped = known.clone();
    let set = move |on: &bool, _: &mut Window, cx: &mut App| {
        flipped.update(cx, |known, cx| known.open_at_start(*on, cx));
    };
    let row = switch_in(theme, row, AT_START, is_on, &focus, window, set);
    let mut rows = vec![(row.into_any_element(), focus)];
    // The switch stayed as it was, so why is said right under it.
    if let Some(problem) = known.read(cx).problem() {
        let row = fit(bare_line(theme))
            .text_color(theme.danger)
            .line_height(px(16.))
            .child(div().min_w_0().child(problem.to_string()));
        rows.push((
            row.into_any_element(),
            focus_of("why not at the start", window, cx),
        ));
    }

    let state = known.read(cx).state(Permission::OpenAtLogin);
    if let Some(does) = missing_at_start(is_on, state) {
        let focus = focus_of("macos and the start", window, cx);
        let row = fit(bare_line(theme))
            .track_focus(&focus)
            .child(
                stands(theme, Some("close"), switched_off_by_system(cfg!(windows)))
                    .flex_1()
                    .min_w_0(),
            )
            .child(does_button(theme, does, AT_START, behind, known, ""));
        rows.push((row.into_any_element(), focus));
    }
    rows
}

/// What has to be done in System Settings before it opens by itself. Nothing while it's off here.
fn missing_at_start(is_on: bool, state: State) -> Option<Does> {
    let is_missing = is_on && state == State::Refused;
    is_missing.then_some(Does::OpenSettings(Permission::OpenAtLogin))
}

/// Whether the page comes up by itself: once, right after someone connected their first phone.
pub fn comes_by_itself(has_seen: bool) -> bool {
    has_page() && !has_seen
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings(permission: Permission) -> Option<Does> {
        Some(Does::OpenSettings(permission))
    }

    #[test]
    fn the_network_only_counts_as_allowed_once_it_worked() {
        let page = settings(Permission::LocalNetwork);
        assert_eq!(about_network(State::Granted), (Says::Allowed, None));
        assert_eq!(about_network(State::NotGranted), (Says::NotYet, page));
        assert_eq!(about_network(State::Unknown), (Says::CannotKnow, page));
    }

    #[test]
    fn notifications_say_what_is_the_case() {
        use State::{Granted, NotAsked, Refused, Unknown};
        let page = settings(Permission::Notifications);
        let shows = |notifications, banners| about_notifications(notifications, banners, false);
        assert_eq!(
            shows(NotAsked, NotAsked),
            (Says::Nothing, Some(Does::ShowMeOne))
        );
        assert_eq!(shows(Refused, Refused), (Says::NotYet, page));
        assert_eq!(shows(Granted, Refused), (Says::BannersOff, page));
        assert_eq!(shows(Granted, Granted), (Says::Allowed, None));
        assert_eq!(shows(Unknown, Unknown), (Says::CannotKnow, page));
    }

    #[test]
    fn show_me_one_is_only_there_while_macos_would_still_ask() {
        use State::{Granted, NotAsked};
        let page = settings(Permission::Notifications);
        let after = |notifications| about_notifications(notifications, notifications, true);
        // An alert came before, or someone let the question pass.
        assert_eq!(after(NotAsked), (Says::NotYet, page));
        assert_eq!(after(Granted), (Says::Allowed, None));
        // And nobody is promised a question that won't come.
        assert!(like_its_own("Zoë’s phone", Says::Nothing).ends_with("macOS will ask once."));
        for says in [Says::NotYet, Says::Allowed, Says::BannersOff] {
            assert_eq!(
                like_its_own("Zoë’s phone", says),
                "Alerts from Zoë’s phone show like this Mac’s own."
            );
        }
    }

    #[test]
    fn only_the_local_network_needs_directions() {
        let open = |permission| from_there(settings(permission), false);
        assert_eq!(open(Permission::LocalNetwork), Some(LOCAL_NETWORK_IS_IN));
        assert_eq!(open(Permission::Notifications), None);
        assert_eq!(open(Permission::Accessibility), None);
        assert_eq!(from_there(None, false), None);
        // On Windows the page that opens is one step away from the switch as well.
        let open = |permission| from_there(settings(permission), true);
        assert_eq!(
            open(Permission::LocalNetwork),
            Some(NETWORK_HAS_TO_BE_PRIVATE)
        );
        assert_eq!(open(Permission::Notifications), None);
        // Connect says it too.
        let place = LOCAL_NETWORK_IS_IN.trim_start_matches("It’s in ");
        assert!(!cfg!(target_os = "macos") || crate::screens::connect::BLOCKED.contains(place));
    }

    #[test]
    fn what_macos_took_away_is_said_beside_the_switch() {
        let page = settings(Permission::OpenAtLogin);
        assert_eq!(missing_at_start(true, State::Refused), page);
        // Switched off here, there's nothing to allow, and the switch can always be.
        assert_eq!(missing_at_start(false, State::Refused), None);
        assert_eq!(missing_at_start(true, State::Granted), None);
        assert_eq!(missing_at_start(true, State::Unknown), None);
    }

    #[test]
    fn macos_is_asked_once_and_then_its_page_opens() {
        let page = settings(Permission::Accessibility);
        assert_eq!(
            about_control(State::NotGranted, false),
            (Says::NotYet, Some(Does::Continue))
        );
        assert_eq!(about_control(State::NotGranted, true), (Says::NotYet, page));
        assert_eq!(about_control(State::Granted, true), (Says::Allowed, None));
    }

    #[test]
    fn the_share_menu_says_allowed_when_it_is() {
        let page = settings(Permission::ShareMenu);
        assert_eq!(about_share_menu(State::Unknown), (Says::CannotKnow, page));
        assert_eq!(about_share_menu(State::NotGranted), (Says::NotYet, page));
        assert_eq!(about_share_menu(State::Granted), (Says::Allowed, None));
    }

    #[test]
    fn the_page_comes_up_once() {
        assert_eq!(
            comes_by_itself(false),
            cfg!(any(target_os = "macos", windows))
        );
        assert!(!comes_by_itself(true));
    }

    #[test]
    fn windows_only_lists_what_it_has() {
        use Permission::{Accessibility, LocalNetwork, Notifications, ShareMenu};
        assert_eq!(there_are(true), [LocalNetwork, Notifications]);
        assert_eq!(
            there_are(false),
            [LocalNetwork, Notifications, Accessibility, ShareMenu]
        );
        // Each of those has a page of Windows' Settings to open.
        for permission in there_are(true) {
            assert!(permission.windows_settings().is_some(), "{permission:?}");
        }
    }

    #[test]
    fn nothing_about_macos_is_said_on_windows() {
        let phone = "Zoë’s phone";
        for permission in there_are(true) {
            for says in [Says::Allowed, Says::NotYet, Says::CannotKnow, Says::Nothing] {
                let (name, sentence) = words_for(*permission, phone, says, true);
                for words in [name, sentence.as_str()] {
                    let is_about_a_mac = ["macOS", "Mac", "Finder", "banner"]
                        .iter()
                        .any(|word| words.contains(word));
                    assert!(!is_about_a_mac, "{words}");
                }
            }
        }
        // Windows asks nobody about notifications, so no question is promised.
        let alerts = like_its_own_on(phone, Says::Nothing, true);
        assert!(!alerts.contains("will ask"), "{alerts}");
        assert!(
            words_for(Permission::LocalNetwork, phone, Says::Allowed, true)
                .1
                .contains("firewall asks about it once")
        );
        assert!(switched_off_by_system(true).contains("Windows"));
        assert!(starts_with(true).contains("Windows") && starts_with(false).contains("Mac"));
        // And a Mac's lines are as they were.
        let (name, sentence) = words_for(Permission::Notifications, phone, Says::Allowed, false);
        assert_eq!(name, "Notifications and banners");
        assert_eq!(
            sentence,
            "Alerts from Zoë’s phone show like this Mac’s own."
        );
    }
}
