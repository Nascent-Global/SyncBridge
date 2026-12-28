//! What a Mac has to allow, one line for each: what it's for, how it stands, and the one button that
//! asks or opens the exact page of System Settings. It's a page of Settings. Nothing on it asks
//! by itself.
//!
//! The same lines are the first start (`first_rows`): the page that comes once before the code
//! to scan, in the window and in the panel under the icon, as round 17 drew it. There a line
//! that's allowed folds to its name and "Allowed", one that was refused is in the colour for
//! what needs someone, and the first that was never asked has the one filled button.
//!
//! Windows has two of them: its firewall, which asks once by itself, and notifications, which are
//! on until someone switches them off. It tells SyncBridge about neither, so each line says what
//! it's for and opens its page of Windows' Settings.
//!
//! Linux has nothing like it, so there's no such page there.

use std::rc::Rc;

use gpui::{
    AnyElement, App, Div, Entity, FocusHandle, FontWeight, Hsla, Role, SharedString, Window, div,
    prelude::*, px,
};

use crate::alerts;
use crate::material::Roles;
use crate::permissions::{Known, Permission, State};
use crate::theme::{Theme, role};
use crate::ui::{
    Type, artwork, bare_line, button, compact_line, fit, focus_of, icon, line_with, on,
    primary_button, stands, switch_in,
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
const NETWORK_IS_FOR: &str = "SyncBridge uses this Wi-Fi to reach your phone.";
const NOTHING_LEAVES: &str = "Nothing leaves this network.";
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
        Permission::LocalNetwork => (
            "Local network",
            format!("{NETWORK_IS_FOR} {NOTHING_LEAVES}"),
        ),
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

/// How a line of the first start stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stood {
    /// Nobody was asked yet, so there's nothing to say about it.
    NotAsked,
    Allowed,
    /// Not allowed, in these words. It isn't asked again: its button opens the settings.
    Refused(&'static str),
    /// The system doesn't tell.
    Unknown,
}

/// The one thing to do on a line of the first start.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    /// "Continue" on the local network: SyncBridge uses the network for the first time, and
    /// the system asks about it.
    UseNetwork,
    Does(Does),
}

impl Act {
    fn label(self) -> &'static str {
        match self {
            Act::UseNetwork | Act::Does(Does::Continue) => "Continue",
            Act::Does(Does::ShowMeOne) => "Show me one",
            Act::Does(Does::OpenSettings(_)) => "Open settings",
        }
    }
}

/// How a line of the first start stands and what its button does, from what the Permissions
/// page says about it. `uses_network` is false until someone said "Continue" on the local
/// network or "Done": before that SyncBridge hasn't touched the network, so nothing is known
/// and nothing was asked.
fn first_line(
    permission: Permission,
    says: Says,
    does: Option<Does>,
    uses_network: bool,
    is_windows: bool,
) -> (Stood, Option<Act>) {
    if permission == Permission::LocalNetwork && !uses_network {
        return (Stood::NotAsked, Some(Act::UseNetwork));
    }
    let act = does.map(Act::Does);
    match (says, does) {
        (Says::Allowed, _) => (Stood::Allowed, None),
        // The system's own question is still to come.
        (Says::Nothing, _) | (_, Some(Does::Continue | Does::ShowMeOne)) => (Stood::NotAsked, act),
        (Says::BannersOff, _) => (Stood::Refused("Banners are off"), act),
        (Says::NotYet, _) => (Stood::Refused("Not allowed yet"), act),
        // Nobody is ever asked about the Share menu: it's switched on in its list. And
        // Windows asks nobody about notifications: they're on until someone switches them
        // off. So there's nothing to say about either, and the button opens its page.
        (Says::CannotKnow, _) if never_asks(permission, is_windows) => (Stood::NotAsked, act),
        (Says::CannotKnow, _) => (Stood::Unknown, act),
    }
}

/// Whether the system never asks anyone about this, and never says how it stands.
fn never_asks(permission: Permission, is_windows: bool) -> bool {
    permission == Permission::ShareMenu || is_windows && permission == Permission::Notifications
}

/// One line of the first start.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FirstLine {
    pub permission: Permission,
    pub name: &'static str,
    pub why: String,
    pub stood: Stood,
    pub act: Option<Act>,
}

/// The lines of the first start on this system, in their order. Linux has none of its own:
/// the line for its remote belongs to the Remote screen.
pub fn first_lines(known: &Known, phone: &str, uses_network: bool) -> Vec<FirstLine> {
    if !has_page() {
        return Vec::new();
    }
    let is_windows = cfg!(windows);
    let lines = all(known).into_iter().map(|(permission, says, does)| {
        let (name, why) = words_for(permission, phone, says, is_windows);
        let (stood, act) = first_line(permission, says, does, uses_network, is_windows);
        FirstLine {
            permission,
            name,
            why,
            stood,
            act,
        }
    });
    lines.collect()
}

/// The line to do next: the first that nobody has answered. It has the one filled button,
/// and the drawing shows what it's for. `pressed` are the lines whose button was pressed on
/// this page: they count as answered, also where the system never says how they stand, as
/// with the local network after "Continue" and the Share menu after "Open settings". So
/// nothing waits on a line that can't change, and once none is left, "Done" is the filled
/// button.
pub fn next_line(lines: &[FirstLine], pressed: &[Permission]) -> Option<Permission> {
    let is_open =
        |line: &&FirstLine| line.stood == Stood::NotAsked && !pressed.contains(&line.permission);
    lines.iter().find(is_open).map(|line| line.permission)
}

/// What's known not to be allowed, for someone who had SyncBridge before the first start.
/// What the system doesn't tell isn't among them: that it can't be known is no reason to
/// ask someone for whom everything works.
pub fn known_missing(known: &Known) -> Vec<Permission> {
    let all = all(known).into_iter();
    all.filter(|(_, says, _)| is_known_missing(*says))
        .map(|(permission, ..)| permission)
        .collect()
}

/// Whether what a line says means that the system is known not to allow it.
fn is_known_missing(says: Says) -> bool {
    matches!(says, Says::NotYet | Says::BannersOff | Says::Nothing)
}

/// How many of them are allowed, and how many there are.
pub fn allowed_of(lines: &[FirstLine]) -> (usize, usize) {
    let allowed = lines.iter().filter(|line| line.stood == Stood::Allowed);
    (allowed.count(), lines.len())
}

/// The icon in front of a line.
fn icon_of(permission: Permission) -> &'static str {
    match permission {
        Permission::LocalNetwork => "wifi",
        Permission::Accessibility => "trackpad",
        Permission::ShareMenu => "up",
        Permission::Notifications | Permission::Banners | Permission::OpenAtLogin => {
            "notifications"
        }
    }
}

/// How the lines of the first start are drawn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FirstLook {
    /// In the panel under the icon: one line is open at a time, and everything is smaller.
    pub is_compact: bool,
    /// Only these lines: what wasn't allowed when the page came up, for someone who had
    /// SyncBridge before the first start. One that's allowed since stays, with its tick.
    pub only: Option<Vec<Permission>>,
    /// The lines whose button was pressed on this page: see `next_line`.
    pub pressed: Vec<Permission>,
    pub uses_network: bool,
    /// The line that someone opened in the panel, besides the next one.
    pub opened: Option<Permission>,
    /// The switch that starts SyncBridge with the computer, as it stands on the page. It's
    /// only applied with "Done". `None` leaves the line out.
    pub starts: Option<bool>,
}

/// What someone did on a line of the first start, for whoever shows the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pressed {
    /// "Continue" on the local network.
    UseNetwork,
    /// A folded line in the panel, to open it.
    Open(Permission),
    /// The switch that starts SyncBridge with the computer.
    Starts(bool),
    /// The pointer came to the line that's next, so its drawing plays once more.
    Pointed,
    /// The button of this line was pressed, whatever it does.
    Asked(Permission),
}

/// What a page does about that.
pub type OnPressed = Rc<dyn Fn(Pressed, &mut Window, &mut App)>;

/// The corners of a line in its group: big outside, small between two lines.
fn corners(place: usize, of: usize) -> (f32, f32) {
    let round = |is_end: bool| if is_end { 20. } else { 4. };
    (round(place == 0), round(place + 1 == of))
}

/// The lines of the first start, as round 17 drew them. Each is a row of one group.
pub fn first_rows(
    theme: &Theme,
    roles: &Roles,
    known: &Entity<Known>,
    phone: &str,
    look: FirstLook,
    pressed: OnPressed,
    window: &mut Window,
    cx: &mut App,
) -> Vec<Row> {
    let all = first_lines(known.read(cx), phone, look.uses_network);
    let next = next_line(&all, &look.pressed);
    let is_shown = |line: &FirstLine| {
        let only = look.only.as_ref();
        only.is_none_or(|only| only.contains(&line.permission))
    };
    let shown: Vec<FirstLine> = all.into_iter().filter(is_shown).collect();
    let count = shown.len() + usize::from(look.starts.is_some());
    let mut rows: Vec<Row> = Vec::new();
    for (place, line) in shown.into_iter().enumerate() {
        let focus = focus_of(
            SharedString::from(format!("first {}", line.name)),
            window,
            cx,
        );
        let is_next = next == Some(line.permission);
        let is_refused = matches!(line.stood, Stood::Refused(_));
        let (ink, soft, ground) = if is_refused {
            let ink = role(roles.on_tertiary_container);
            (ink, ink, role(roles.tertiary_container))
        } else {
            (theme.text, theme.muted, theme.frame)
        };
        let small = look.is_compact;
        let stand = match line.stood {
            Stood::NotAsked => None,
            Stood::Allowed => Some((Some(("check", theme.accent)), "Allowed")),
            Stood::Refused(words) => Some((Some(("close", ink)), words)),
            Stood::Unknown => Some((None, CANNOT_KNOW)),
        };
        let stand =
            stand.map(|(sign, words)| {
                let words = if small {
                    Type::LabelMedium.of(words)
                } else {
                    Type::LabelLarge.of(words)
                };
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .text_color(ink)
                    .children(sign.map(|(sign, color)| {
                        icon(sign, color).size(px(if small { 16. } else { 18. }))
                    }))
                    .child(words.min_w_0())
            });
        // The one button of the line. It's the filled one on the line that's next.
        let does = line
            .act
            .filter(|_| line.stood != Stood::Allowed)
            .map(|act| {
                let label = act.label();
                let button = if is_next {
                    primary_button(theme, label)
                } else {
                    button(theme, label)
                };
                let (known, about, on_press) = (known.clone(), phone.to_string(), pressed.clone());
                let permission = line.permission;
                on(ground, theme, button)
                    .id(SharedString::from(format!("{label}: first {}", line.name)))
                    .aria_label(format!("{label}: {}", line.name))
                    .when(small, |button| button.h(px(32.)).px(px(12.)))
                    .on_click(move |_, window, cx| {
                        // From now on this line counts as answered, and the next one is next.
                        on_press(Pressed::Asked(permission), window, cx);
                        match act {
                            Act::UseNetwork => on_press(Pressed::UseNetwork, window, cx),
                            Act::Does(Does::ShowMeOne) => {
                                known.update(cx, |known, cx| known.show_example(about.clone(), cx));
                            }
                            Act::Does(Does::Continue) => {
                                known.update(cx, |known, cx| known.ask_for_control(cx));
                            }
                            Act::Does(Does::OpenSettings(page)) => page.open_settings(cx),
                        }
                    })
            });
        let (top, bottom) = corners(place, count);
        let row = div()
            .id(SharedString::from(format!("first line {}", line.name)))
            .role(Role::Group)
            .aria_label(format!("{}. {}", line.name, line.why))
            .track_focus(&focus)
            .flex_none()
            .when(place > 0, |row| row.mt(px(2.)))
            .rounded_t(px(top))
            .rounded_b(px(bottom))
            .bg(ground)
            .when(is_next, |row| {
                let on_point = pressed.clone();
                row.on_hover(move |is_over, window, cx| {
                    if *is_over {
                        on_point(Pressed::Pointed, window, cx);
                    }
                })
            });
        let sign = icon(icon_of(line.permission), soft);
        let row = if small {
            // The next line is open, and one that was refused keeps how it stands and its
            // button in sight. Another one opens when it's clicked.
            let is_open = is_next || look.opened == Some(line.permission);
            let is_folded = line.stood != Stood::Allowed && !is_open && !is_refused;
            let asks = |stand: Option<Div>, does| {
                div()
                    .mt(px(6.))
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(div().flex_1().min_w_0().children(stand))
                    .children(does)
            };
            let why = Type::LabelMedium
                .of(line.why.clone())
                .font_weight(FontWeight::NORMAL)
                .text_color(soft);
            let inside = match line.stood {
                Stood::Allowed => div().children(stand),
                _ if is_refused && !is_open => asks(stand, does),
                _ if is_open => div().child(why).child(asks(stand, does)),
                _ => div(),
            };
            let on_open = pressed.clone();
            let permission = line.permission;
            let top = div()
                .id(SharedString::from(format!("open {}", line.name)))
                .min_h(px(20.))
                .flex()
                .items_center()
                .gap(px(8.))
                .child(sign.size(px(18.)))
                .child(
                    Type::LabelLarge
                        .of(line.name)
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .text_color(ink),
                )
                .when(is_folded || (is_refused && !is_open), |top| {
                    top.cursor_pointer().on_click(move |_, window, cx| {
                        on_open(Pressed::Open(permission), window, cx);
                    })
                })
                .when(is_folded, |top| {
                    top.child(icon("caret", soft).size(px(16.)))
                });
            row.px(px(10.))
                .py(px(7.))
                .child(top)
                .child(inside.ml(px(26.)))
        } else {
            let shows_why = line.stood != Stood::Allowed;
            let words = div()
                .flex_1()
                .min_w(px(160.))
                .child(Type::BodyLarge.of(line.name).text_color(ink))
                .children(shows_why.then(|| Type::BodyMedium.of(line.why.clone()).text_color(soft)))
                .children(stand.map(|stand| stand.mt(px(2.))));
            // In a window too narrow for both, the button goes under its sentence.
            row.min_h(px(56.))
                .px(px(16.))
                .py(px(10.))
                .flex()
                .flex_wrap()
                .items_center()
                .justify_end()
                .gap(px(12.))
                .child(sign.size(px(22.)))
                .child(words)
                .children(does)
        };
        rows.push((row.into_any_element(), focus));
    }
    if let Some(starts) = look.starts {
        let focus = focus_of("first start with the computer", window, cx);
        let (top, bottom) = corners(count - 1, count);
        let drawing = artwork(
            "laptop",
            if look.is_compact { 18. } else { 22. },
            theme.muted,
        );
        let on_flip = pressed.clone();
        let set = move |on: &bool, window: &mut Window, cx: &mut App| {
            on_flip(Pressed::Starts(*on), window, cx);
        };
        let row = div()
            .flex_none()
            .when(count > 1, |row| row.mt(px(2.)))
            .rounded_t(px(top))
            .rounded_b(px(bottom))
            .bg(theme.frame)
            .flex()
            .gap(px(if look.is_compact { 8. } else { 12. }))
            .child(drawing)
            .map(|row| {
                if look.is_compact {
                    let why = Type::LabelMedium
                        .of(AT_START_MEANS)
                        .font_weight(FontWeight::NORMAL)
                        .text_color(theme.muted);
                    row.px(px(10.)).py(px(7.)).items_start().child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(Type::LabelLarge.of(AT_START))
                            .child(why),
                    )
                } else {
                    row.min_h(px(56.))
                        .px(px(16.))
                        .py(px(10.))
                        .items_center()
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .child(Type::BodyLarge.of(AT_START))
                                .child(Type::BodyMedium.of(AT_START_MEANS).text_color(theme.muted)),
                        )
                }
            });
        let row = switch_in(theme, row, AT_START, starts, &focus, window, set);
        rows.push((row.into_any_element(), focus));
    }
    rows
}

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
    fn at_the_first_start_nothing_is_asked_before_its_line_is_pressed() {
        use Permission::{Accessibility, LocalNetwork, Notifications, ShareMenu};
        let page = |permission| Some(Does::OpenSettings(permission));
        // SyncBridge hasn't touched the network: nothing is known, and "Continue" is what
        // lets it. Whatever the search would say doesn't count yet.
        for (says, does) in [
            (Says::CannotKnow, page(LocalNetwork)),
            (Says::NotYet, page(LocalNetwork)),
            (Says::Allowed, None),
        ] {
            let line = first_line(LocalNetwork, says, does, false, false);
            assert_eq!(line, (Stood::NotAsked, Some(Act::UseNetwork)), "{says:?}");
        }
        // After that it stands as the system says: allowed, refused, or not telling.
        let network = |says, does| first_line(LocalNetwork, says, does, true, false);
        assert_eq!(network(Says::Allowed, None), (Stood::Allowed, None));
        assert_eq!(
            network(Says::NotYet, page(LocalNetwork)),
            (
                Stood::Refused("Not allowed yet"),
                page(LocalNetwork).map(Act::Does)
            )
        );
        assert_eq!(
            network(Says::CannotKnow, page(LocalNetwork)).0,
            Stood::Unknown
        );

        // The system's own question is still to come: the line was never asked.
        let ask = first_line(
            Notifications,
            Says::Nothing,
            Some(Does::ShowMeOne),
            true,
            false,
        );
        assert_eq!(ask, (Stood::NotAsked, Some(Act::Does(Does::ShowMeOne))));
        let trust = first_line(
            Accessibility,
            Says::NotYet,
            Some(Does::Continue),
            true,
            false,
        );
        assert_eq!(trust, (Stood::NotAsked, Some(Act::Does(Does::Continue))));
        // It was asked and refused: it isn't asked again, and its button opens the page.
        let refused = first_line(
            Accessibility,
            Says::NotYet,
            page(Accessibility),
            true,
            false,
        );
        assert_eq!(refused.0, Stood::Refused("Not allowed yet"));
        assert_eq!(refused.1.map(Act::label), Some("Open settings"));
        let banners = first_line(
            Notifications,
            Says::BannersOff,
            page(Notifications),
            true,
            false,
        );
        assert_eq!(banners.0, Stood::Refused("Banners are off"));
        // Nobody is ever asked about the Share menu: it's switched on in its list.
        let share = first_line(ShareMenu, Says::CannotKnow, page(ShareMenu), true, false);
        assert_eq!(share.0, Stood::NotAsked);
        assert_eq!(share.1.map(Act::label), Some("Open settings"));
        // Windows asks nobody about notifications, so there the line has nothing to say
        // either. On a Mac the same answer means that macOS doesn't tell.
        let quiet = |is_windows| {
            let page = page(Notifications);
            first_line(Notifications, Says::CannotKnow, page, true, is_windows).0
        };
        assert_eq!(
            (quiet(true), quiet(false)),
            (Stood::NotAsked, Stood::Unknown)
        );
        // The two buttons that make the system ask both say "Continue".
        assert_eq!(Act::UseNetwork.label(), "Continue");
        assert_eq!(Act::Does(Does::ShowMeOne).label(), "Show me one");
    }

    #[test]
    fn the_next_line_is_the_first_that_was_never_asked() {
        let line = |permission, stood| FirstLine {
            permission,
            name: "",
            why: String::new(),
            stood,
            act: None,
        };
        use Permission::{Accessibility, LocalNetwork, Notifications, ShareMenu};
        let refused = Stood::Refused("Not allowed yet");
        // Nothing allowed yet: the first line.
        let none = [LocalNetwork, Notifications, Accessibility, ShareMenu]
            .map(|permission| line(permission, Stood::NotAsked));
        assert_eq!(next_line(&none, &[]), Some(LocalNetwork));
        // "Continue" on the local network: macOS never says how that stands, so nothing
        // waits on it. The line counts as answered, and the next one is next.
        assert_eq!(next_line(&none, &[LocalNetwork]), Some(Notifications));
        assert_eq!(allowed_of(&none), (0, 4));
        // Some allowed, and one refused: the filled button passes those by.
        let some = [
            line(LocalNetwork, Stood::Allowed),
            line(Notifications, Stood::Allowed),
            line(Accessibility, refused),
            line(ShareMenu, Stood::NotAsked),
        ];
        assert_eq!(next_line(&some, &[]), Some(ShareMenu));
        // "Open settings" on the Share menu was pressed: nobody is left to answer, so "Done"
        // is the filled button, though not everything is allowed.
        assert_eq!(next_line(&some, &[ShareMenu]), None);
        assert_eq!(allowed_of(&some), (2, 4));
        // All allowed: no line is next, and "Done" is the filled button.
        let all = [LocalNetwork, Notifications].map(|permission| line(permission, Stood::Allowed));
        assert_eq!(next_line(&all, &[]), None);
        assert_eq!(allowed_of(&all), (2, 2));
    }

    #[test]
    fn someone_who_updates_is_only_asked_about_what_is_known_to_be_missing() {
        // Not allowed, banners off, or never asked though the system would say: missing.
        for says in [Says::NotYet, Says::BannersOff, Says::Nothing] {
            assert!(is_known_missing(says), "{says:?}");
        }
        // Allowed is allowed. And what the system doesn't tell is no reason to ask someone
        // for whom everything works: the local network on a Mac whose phone isn't here
        // right now, and the Share menu.
        assert!(!is_known_missing(Says::Allowed));
        assert!(!is_known_missing(Says::CannotKnow));
    }

    #[test]
    fn the_lines_of_the_first_start_are_one_group() {
        // Big corners outside, small ones between two lines.
        assert_eq!(corners(0, 5), (20., 4.));
        assert_eq!(corners(2, 5), (4., 4.));
        assert_eq!(corners(4, 5), (4., 20.));
        // The switch alone, where the system has nothing to allow.
        assert_eq!(corners(0, 1), (20., 20.));
    }

    #[test]
    fn the_local_network_says_what_it_is_for_in_the_phones_own_words() {
        let (name, why) = words_for(Permission::LocalNetwork, "your phone", Says::Nothing, false);
        assert_eq!(name, "Local network");
        assert_eq!(
            why,
            "SyncBridge uses this Wi-Fi to reach your phone. Nothing leaves this network."
        );
        // Windows' firewall asks by itself, and the line says so.
        let (_, why) = words_for(Permission::LocalNetwork, "your phone", Says::Nothing, true);
        assert!(why.starts_with("SyncBridge uses this Wi-Fi to reach your phone. Windows’"));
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
