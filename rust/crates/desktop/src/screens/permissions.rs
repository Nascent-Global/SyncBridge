//! What a Mac has to allow, one line for each: what it's for, how it stands, and the one button that
//! asks or opens the exact page of System Settings. It's a page of Settings, and it's shown once over
//! the window after the first pairing. Nothing on it asks by itself.
//!
//! Linux has nothing like it, so there's no such page there.

use gpui::{AnyElement, App, Entity, FocusHandle, Hsla, SharedString, Window, div, prelude::*, px};

use crate::alerts;
use crate::permissions::{Known, Permission, State};
use crate::theme::Theme;
use crate::ui::{bare_line, button, fit, focus_of, line_with, on, stands, switch_in};

/// What macOS says when it says nothing.
const CANNOT_KNOW: &str = "macOS doesn’t tell SyncBridge. Open settings to see";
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

/// The four that are allowed or not. Opening at the start is a switch of its own.
fn all(known: &Known) -> [(Says, Option<Does>); 4] {
    [
        about_network(known.state(Permission::LocalNetwork)),
        about_notifications(
            known.state(Permission::Notifications),
            known.state(Permission::Banners),
            alerts::has_asked(),
        ),
        about_control(
            known.state(Permission::Accessibility),
            known.has_asked_for_control(),
        ),
        about_share_menu(known.state(Permission::ShareMenu)),
    ]
}

/// "3 of 4 allowed", for the line that leads here.
pub fn how_many(known: &Known) -> String {
    let all = all(known);
    let allowed = all.iter().filter(|(says, _)| *says == Says::Allowed);
    format!("{} of {} allowed", allowed.count(), all.len())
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
    let label = match does {
        Does::ShowMeOne => "Show me one",
        Does::Continue => "Continue",
        Does::OpenSettings(_) => "Open settings",
    };
    let (known, phone) = (known.clone(), phone.to_string());
    on(behind, theme, button(theme, label))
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
    let what = format!("Alerts from {phone} show like this Mac’s own.");
    if says == Says::Nothing {
        format!("{what} macOS will ask once.")
    } else {
        what
    }
}

/// Where to go from the page that opens, if that isn't the right one yet.
fn from_there(does: Option<Does>) -> Option<&'static str> {
    let is_network = does == Some(Does::OpenSettings(Permission::LocalNetwork));
    is_network.then_some(LOCAL_NETWORK_IS_IN)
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
    let about = all(known.read(cx));
    let names = [
        (
            "Local network",
            "SyncBridge finds your phone on this network and moves files, copied text and alerts \
             between them."
                .into(),
        ),
        ("Notifications and banners", like_its_own(phone, about[1].0)),
        ("Accessibility, for the remote", TRUST.into()),
        (
            "“SyncBridge” in the Share menu",
            "Send from the Share menu in the Finder and other apps.".into(),
        ),
    ];
    let mut rows: Vec<Row> = Vec::new();
    for ((name, sentence), (says, does)) in names.into_iter().zip(about) {
        let focus = focus_of(name, window, cx);
        let below = standing(theme, says).map(|stands| {
            let from_there = from_there(does).map(|where_to| div().mt(px(2.)).child(where_to));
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
        "SyncBridge starts with this Mac, without a window, so files can arrive.",
        behind,
        window,
        cx,
    ));
    rows
}

/// Opening with the computer: a switch, which shows what was chosen here. If someone took that away
/// in System Settings, a second line says so, with the button that goes there.
pub fn at_start(
    theme: &Theme,
    known: &Entity<Known>,
    sentence: &'static str,
    behind: Hsla,
    window: &mut Window,
    cx: &mut App,
) -> Vec<Row> {
    let focus = focus_of(AT_START, window, cx);
    let is_on = known.read(cx).opens_at_start();
    let row = fit(line_with(theme, AT_START, Some(sentence.into()), None));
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
            .child(stands(theme, Some("close"), "Not allowed on this Mac yet").flex_1())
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
    cfg!(target_os = "macos") && !has_seen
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
        let open = |permission| from_there(settings(permission));
        assert_eq!(open(Permission::LocalNetwork), Some(LOCAL_NETWORK_IS_IN));
        assert_eq!(open(Permission::Notifications), None);
        assert_eq!(open(Permission::Accessibility), None);
        assert_eq!(from_there(None), None);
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
        assert_eq!(comes_by_itself(false), cfg!(target_os = "macos"));
        assert!(!comes_by_itself(true));
    }
}
