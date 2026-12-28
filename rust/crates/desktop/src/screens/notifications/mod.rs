//! What arrived on the phone, newest first.
//!
//! Each notification the phone passes on is shown as one of this computer's own (`alerts.rs`)
//! and listed here until it's gone from the phone, or SyncBridge quits. The switch at the top turns
//! both off. The phone decides what it passes on at all, on its Alerts tab. This screen is called
//! Alerts too.
//!
//! When the phone says that it shows none, there's a button that asks it to: its person gets the
//! question, and nobody is sent to look for a switch. An older phone doesn't say how it stands, and
//! then nothing is claimed about it.
//!
//! The cross at the end of a row closes that notification here and on the phone, if the phone
//! does that. "Clear" only empties this list.

use std::collections::HashMap;
use std::time::{Duration, SystemTime};

use gpui::{
    AnyElement, App, Context, Div, Entity, EventEmitter, FocusHandle, Role, SharedString, Task,
    Window, deferred, div,
};
use gpui::{prelude::*, px};
use syncbridge_core::format;
use syncbridge_core::net::{Alert, Answer};

use super::permissions::{
    Does, Says, about_notifications, does_button, does_main_button, like_its_own,
};
use super::{ForPanel, Nothing, Screen, Whereabouts, nothing_here, pane_header};
use crate::alerts;
use crate::material::Roles;
use crate::permissions::{Known, Permission, State};
use crate::settings::Settings;
use crate::theme::{self, Theme, role};
use crate::ui::{
    RowKind, Type, artwork, button, focus_of, icon, icon_button, in_groups, laptop_drawing,
    phone_drawing, primary_button, row_button, switch, switch_in, two_devices,
};

/// What the switch is called, here and in Settings.
pub const SWITCH: &str = "Show alerts on this computer";
/// Older ones drop off the end.
const MOST: usize = 100;

/// Someone wants the phone to be asked whether its notifications may show here.
pub struct AskForAlerts;

/// Someone closed the notification with this key here, so the phone should close it too.
/// `NotificationsScreen::closed` hears whether the phone was told.
pub struct CloseAlert(pub String);

/// What the cross at the end of a row is called, which is also what it does.
fn closes_both(phone: &str) -> String {
    format!("Close here and on {phone}")
}

/// The line under the list. It says what a cross does before anyone presses one, because that
/// reaches another device and can't be taken back.
fn under_the_list(phone: &str, closes_there: bool) -> String {
    let listed = "What arrived on your phone since SyncBridge opened. Forgotten when you quit.";
    if closes_there {
        format!(
            "{listed} Closing one here closes it on {phone} too. “Clear” only empties this list."
        )
    } else {
        listed.into()
    }
}

/// Which row the keyboard goes to when the one it's at leaves: the one after it, or the one
/// before if it was the last. `rows` has them in the order they're drawn.
fn next_after(rows: &[u64], leaves: u64) -> Option<u64> {
    let place = rows.iter().position(|row| *row == leaves)?;
    rows.get(place + 1)
        .or_else(|| rows.get(place.checked_sub(1)?))
        .copied()
}

/// How it goes with asking the phone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Asking {
    Not,
    /// The question is on the phone.
    Waits,
    Answered {
        answer: Answer,
        /// Until then the phone says the same again without asking anyone.
        is_too_soon: bool,
    },
}

impl Asking {
    /// What to say about it, and whether the phone can be asked now. A yes says nothing, because
    /// then the alerts are here.
    fn says(self, phone: &str) -> (Option<String>, bool) {
        let (words, can_ask) = match self {
            Asking::Not => return (None, true),
            Asking::Waits => (format!("Asked. Look at {phone}"), false),
            Asking::Answered {
                answer,
                is_too_soon,
            } => match answer {
                Answer::Yes => return (None, true),
                Answer::No if is_too_soon => (
                    format!("{phone} said no. You can ask again in a little while"),
                    false,
                ),
                Answer::No => (format!("{phone} said no"), true),
                Answer::NoAnswer => (format!("Nobody answered on {phone}"), true),
                Answer::TooOld => (
                    format!("SyncBridge on {phone} is too old to be asked. Update it there"),
                    false,
                ),
                Answer::Away => (format!("{phone} is away"), true),
            },
        };
        (Some(words), can_ask)
    }
}

/// What the phone's own switch means for this screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PhoneShows {
    /// It said that none come.
    Nothing,
    Alerts,
    /// It's an older one, it hasn't said yet, or it's away.
    NobodyKnows,
}

fn phone_shows(alerts_on: Option<bool>, is_away: bool) -> PhoneShows {
    match alerts_on.filter(|_| !is_away) {
        Some(true) => PhoneShows::Alerts,
        Some(false) => PhoneShows::Nothing,
        None => PhoneShows::NobodyKnows,
    }
}

/// The line under "Nothing has come yet". It only promises what's known to be on.
fn what_comes(phone: &str, shows: PhoneShows) -> String {
    if shows == PhoneShows::Alerts {
        format!("What arrives on {phone} will show here and as a notification")
    } else {
        format!("What {phone} passes on shows here and as a notification")
    }
}

struct Arrived {
    id: u64,
    alert: Alert,
    at: SystemTime,
    /// Someone looked at the screen since it came.
    is_seen: bool,
}

/// What arrived, newest first.
#[derive(Default)]
struct Arrivals {
    all: Vec<Arrived>,
    next_id: u64,
}

impl Arrivals {
    /// A newer one about the same thing takes the older one's place, here as on the phone.
    fn add(&mut self, alert: Alert, is_seen: bool) {
        self.all.retain(|old| old.alert.key != alert.key);
        let arrived = Arrived {
            id: self.next_id,
            alert,
            at: SystemTime::now(),
            is_seen,
        };
        self.all.insert(0, arrived);
        self.next_id += 1;
        self.all.truncate(MOST);
    }

    /// The one with this key is gone from the phone. If it comes again, it's a new one.
    fn remove(&mut self, key: &str) {
        self.all.retain(|arrived| arrived.alert.key != key);
    }

    fn see_all(&mut self) {
        for arrived in &mut self.all {
            arrived.is_seen = true;
        }
    }

    fn unseen(&self) -> usize {
        self.all.iter().filter(|arrived| !arrived.is_seen).count()
    }
}

pub struct NotificationsScreen {
    arrived: Arrivals,
    /// On until someone switches it off. Off, nothing from the phone is shown or listed.
    shows: bool,
    /// What the phone is called.
    phone: Option<String>,
    is_away: bool,
    /// There's a connection to it at this moment. Only then can something be closed on it, so
    /// only then can a cross be pressed: also not in a gap that's too short to mention.
    is_reached: bool,
    /// Whether the phone shows its notifications here, as far as it said.
    phone_shows: Option<bool>,
    asking: Asking,
    /// Until the phone can be asked again after a no.
    waiting: Option<Task<()>>,
    known: Entity<Known>,
    /// Whether the phone closes a notification that was closed here. Without that there's no
    /// cross.
    phone_closes: bool,
    /// The row whose cross is under the pointer.
    hovered: Option<u64>,
    /// Where the keyboard is among the crosses, by row.
    crosses: HashMap<u64, FocusHandle>,
}

impl EventEmitter<AskForAlerts> for NotificationsScreen {}
impl EventEmitter<CloseAlert> for NotificationsScreen {}

impl NotificationsScreen {
    pub fn new(known: Entity<Known>, cx: &mut Context<Self>) -> Self {
        cx.observe(&known, |_, _, cx| cx.notify()).detach();
        Self {
            arrived: Arrivals::default(),
            shows: Settings::load().show_alerts,
            phone: None,
            is_away: false,
            is_reached: false,
            phone_shows: None,
            asking: Asking::Not,
            waiting: None,
            known,
            phone_closes: false,
            hovered: None,
            crosses: HashMap::new(),
        }
    }

    /// Another phone was connected, or none is left.
    pub fn phone_changed(&mut self, phone: Option<String>, cx: &mut Context<Self>) {
        if phone.is_some() {
            // They came from another one, and this one could take them away.
            self.arrived.all.clear();
        }
        self.phone = phone;
        self.phone_shows = None;
        self.phone_closes = false;
        self.not_asking();
        cx.notify();
    }

    /// There's a connection to the phone now, or there isn't any more.
    pub fn phone_is_reached(&mut self, is_reached: bool, cx: &mut Context<Self>) {
        if self.is_reached != is_reached {
            self.is_reached = is_reached;
            cx.notify();
        }
    }

    /// The phone said whether it closes a notification that was closed here. It's remembered
    /// while the phone is away, so the crosses stay in their place, dimmed.
    pub fn phone_closes(&mut self, closes: bool, cx: &mut Context<Self>) {
        if self.phone_closes != closes {
            self.phone_closes = closes;
            cx.notify();
        }
    }

    /// The cross of this row was pressed, here or in the panel under the icon. Only this tells
    /// the phone to close it.
    pub fn press_cross(&mut self, row: u64, cx: &mut Context<Self>) {
        let listed = self.arrived.all.iter().find(|arrived| arrived.id == row);
        if let Some(arrived) = listed.filter(|_| self.is_reached) {
            cx.emit(CloseAlert(arrived.alert.key.clone()));
        }
    }

    /// Someone pressed the cross of this row on this screen. If the keyboard did, it goes on to
    /// the next row.
    fn close(&mut self, row: u64, window: &mut Window, cx: &mut Context<Self>) {
        let rows: Vec<u64> = self.arrived.all.iter().map(|arrived| arrived.id).collect();
        if !rows.contains(&row) {
            return;
        }
        let next = next_after(&rows, row).and_then(|next| self.crosses.get(&next));
        if let Some(next) = next.filter(|_| window.last_input_was_keyboard()) {
            window.focus(next, cx);
        }
        self.press_cross(row, cx);
    }

    /// What became of a cross. Only if the phone was told does the row leave, here and in the
    /// system: closing means the same on both devices or it doesn't happen.
    pub fn closed(&mut self, key: &str, was_told: bool, cx: &mut Context<Self>) {
        if was_told {
            self.gone(key, cx);
        }
    }

    /// The phone arrived or left.
    pub fn phone_is(&mut self, whereabouts: Whereabouts, cx: &mut Context<Self>) {
        self.is_away = whereabouts == Whereabouts::Away;
        if whereabouts != Whereabouts::Here {
            // The question went with the connection.
            self.not_asking();
        }
        if self.is_away {
            // It says so again when it's back.
            self.phone_shows = None;
        }
        cx.notify();
    }

    /// The phone said how its own switch is. `None` comes from an older one.
    pub fn phone_says(&mut self, shows: Option<bool>, cx: &mut Context<Self>) {
        if self.phone_shows != shows {
            self.phone_shows = shows;
            if shows == Some(true) {
                self.not_asking();
            }
            cx.notify();
        }
    }

    fn ask(&mut self, cx: &mut Context<Self>) {
        self.waiting = None;
        self.asking = Asking::Waits;
        cx.emit(AskForAlerts);
        cx.notify();
    }

    fn not_asking(&mut self) {
        self.asking = Asking::Not;
        self.waiting = None;
    }

    /// What became of the question. Asking again only works after `wait`.
    pub fn answered(&mut self, answer: Answer, wait: Duration, cx: &mut Context<Self>) {
        if answer == Answer::Yes {
            // The phone only says yes once it works.
            self.phone_shows = Some(true);
            self.not_asking();
            return cx.notify();
        }
        let is_too_soon = !wait.is_zero();
        self.asking = Asking::Answered {
            answer,
            is_too_soon,
        };
        self.waiting = is_too_soon.then(|| {
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(wait).await;
                let _ = this.update(cx, |this, cx| {
                    this.asking = Asking::Answered {
                        answer,
                        is_too_soon: false,
                    };
                    cx.notify();
                });
            })
        });
        cx.notify();
    }

    pub fn shows(&self) -> bool {
        self.shows
    }

    /// The switch was clicked. It's remembered for the next time the app starts.
    pub fn show(&mut self, on: bool, cx: &mut Context<Self>) {
        self.shows = on;
        let mut settings = Settings::load();
        settings.show_alerts = on;
        // If it can't be saved it still changes for now.
        let _ = settings.save();
        cx.notify();
    }

    /// A notification showed up on the phone. `is_looking` says this screen is in front, so it
    /// doesn't count as one that nobody has seen.
    pub fn arrived(&mut self, alert: Alert, is_looking: bool, cx: &mut Context<Self>) {
        if !self.shows {
            return;
        }
        alerts::show(&alert, cx);
        self.arrived.add(alert, is_looking);
        cx.notify();
    }

    /// The notification with this key isn't on the phone any more, because someone read it there or
    /// swiped it away. It goes from the system too, also if the list was cleared since.
    pub fn gone(&mut self, key: &str, cx: &mut Context<Self>) {
        alerts::dismiss(key, cx);
        self.arrived.remove(key);
        let arrived = &self.arrived.all;
        let is_listed = |row: &u64| arrived.iter().any(|arrived| arrived.id == *row);
        self.crosses.retain(|row, _| is_listed(row));
        self.hovered.take_if(|row| !is_listed(row));
        cx.notify();
    }

    /// How many notifications are listed, for whoever has to know how tall the list is.
    pub fn listed(&self) -> usize {
        if self.shows {
            self.arrived.all.len()
        } else {
            0
        }
    }

    /// How many are listed that nobody has seen, for the number in the sidebar.
    pub fn unseen(&self) -> usize {
        self.arrived.unseen()
    }

    /// Someone is looking at this screen now.
    pub fn seen(&mut self, cx: &mut Context<Self>) {
        if self.arrived.unseen() != 0 {
            self.arrived.see_all();
            cx.notify();
        }
    }

    fn header(
        &self,
        theme: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let shows = self.shows;
        let set = cx.listener(|this, on: &bool, _, cx| this.show(*on, cx));
        pane_header(theme, Screen::Notifications.title())
            .child(switch(theme, SWITCH, shows, window, cx, set))
            .when(self.can_clear(), |header| {
                // In Material "Clear" is a word, as the pictures have it.
                let clear = if theme.is_material() {
                    button(theme, "Clear")
                } else {
                    icon_button(theme, "trash", "Clear")
                };
                header.child(clear.on_click(cx.listener(|this, _, _, cx| this.clear(cx))))
            })
    }

    /// Whether there's something for "Clear" to take away.
    fn can_clear(&self) -> bool {
        self.shows && !self.arrived.all.is_empty()
    }

    /// "Clear", here and in the panel under the icon: empties this list, and nothing on the
    /// phone.
    pub fn clear(&mut self, cx: &mut Context<Self>) {
        self.arrived.all.clear();
        self.crosses.clear();
        self.hovered = None;
        cx.notify();
    }

    /// The Alerts part of the panel under the icon: what this screen has under its header, for
    /// a narrower place. The lines about what this computer allows, that the phone is away, and
    /// that it shows none here, each with its one button, then every notification with its
    /// cross, and what the list is. With nothing to list, what the screen says then.
    pub fn for_panel(
        &mut self,
        theme: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> ForPanel {
        let mut rows: Vec<AnyElement> = Vec::new();
        let is_silent = self.phone_shows() == PhoneShows::Nothing;
        let has_any = !self.arrived.all.is_empty();
        // In Material's compact panel a drawing says that there's nothing, and no sentence.
        let is_compact = theme.is_material();
        let mut nothing = None;
        match in_panel(self.shows, is_silent, has_any) {
            InPanel::SwitchedOff if is_compact => nothing = Some(Nothing::SwitchedOff),
            InPanel::SwitchedOff => {
                let off = nothing_here(theme, SWITCHED_OFF.into(), String::new());
                rows.push(off.into_any_element());
            }
            // The button that asks the phone is all there is to do.
            InPanel::Silent => rows.push(self.silent_line(theme, 0., cx).into_any_element()),
            InPanel::Lines => {
                let about_macos = self.about_macos(theme, 0., cx);
                rows.extend(about_macos.map(IntoElement::into_any_element));
                let phone = self.phone.clone().unwrap_or("Your phone".into());
                if self.is_away {
                    let away = strip(theme, 0.).py(px(12.)).child(away_says(&phone));
                    rows.push(away.into_any_element());
                }
                if is_silent {
                    rows.push(self.silent_line(theme, 0., cx).into_any_element());
                }
                if !has_any && is_compact {
                    nothing = Some(Nothing::Yet);
                } else if !has_any {
                    let phone = self.phone.as_deref().unwrap_or("your phone");
                    let comes = what_comes(phone, self.phone_shows());
                    let nothing = nothing_here(theme, NOTHING_YET.into(), comes);
                    rows.push(nothing.into_any_element());
                }
            }
        }
        let above = rows.len();
        let mut focused = None;
        if self.shows && has_any {
            let ids: Vec<u64> = self.arrived.all.iter().map(|arrived| arrived.id).collect();
            self.crosses.retain(|row, _| ids.contains(row));
            let mut listed = Vec::new();
            for (place, id) in ids.into_iter().enumerate() {
                let cross = self.cross(theme, id, is_compact, window, cx);
                let has_keyboard = |focus: &FocusHandle| focus.is_focused(window);
                if self.crosses.get(&id).is_some_and(has_keyboard) {
                    focused = Some(above + place);
                }
                let arrived = &self.arrived.all[place];
                let row = match theme.material {
                    Some(roles) => compact_row(theme, roles, arrived, cross).into_any_element(),
                    None => row(theme, arrived, cross).into_any_element(),
                };
                listed.push((row, RowKind::Row));
            }
            if is_compact {
                // Each on its own line of the pane, with no group around them.
                rows.extend(listed.into_iter().map(|(row, _)| row));
            } else {
                rows.extend(in_groups(theme, listed));
            }
            let phone = self.phone.clone().unwrap_or("Your phone".into());
            let under = div()
                .flex_none()
                .pt(px(8.))
                .text_size(px(12.))
                .line_height(px(16.))
                .text_color(theme.muted)
                .child(under_the_list(&phone, self.phone_closes));
            rows.push(under.into_any_element());
        }
        ForPanel {
            rows,
            focused,
            can_clear: self.can_clear(),
            nothing,
        }
    }

    /// The switch once more, where the sentence about it is.
    fn switched_off(
        &self,
        theme: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        const SAYS: &str = SWITCHED_OFF;
        let focus = focus_of(SAYS, window, cx);
        // The sentence goes onto a second line in a narrow pane, beside the switch.
        let row = div()
            .max_w_full()
            .flex()
            .items_center()
            .gap(px(12.))
            .child(div().min_w_0().child(SAYS));
        let set = cx.listener(|this, on: &bool, _, cx| this.show(*on, cx));
        middle()
            .child(switch_in(theme, row, SAYS, self.shows, &focus, window, set).aria_label(SWITCH))
    }

    /// The phone shows none here. The button asks its person, and what comes of that takes its
    /// place or stands above it.
    fn phone_is_silent(&self, theme: &Theme, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let phone = self.phone.as_deref().unwrap_or("Your phone");
        let (words, button) = self.ask_or_wait(theme, phone, cx);
        let (drawing, title) = match theme.material {
            Some(roles) => (
                across_flat(theme, roles),
                Type::HeadlineSmall.of(silent(phone)).mt(px(16.)),
            ),
            None => (
                across(theme),
                div()
                    .mt(px(16.))
                    .text_size(px(17.))
                    .line_height(px(22.))
                    .child(silent(phone)),
            ),
        };
        middle().child(drawing).child(title).child(
            div()
                .mt(px(16.))
                .min_h(px(28.))
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(12.))
                .line_height(px(16.))
                .children(words.map(|words| div().text_color(theme.muted).child(words)))
                .children(button),
        )
    }

    /// The same as a line above what came before. `inset` is how far it stands in from the
    /// sides: see `strip`.
    fn silent_line(
        &self,
        theme: &Theme,
        inset: f32,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let phone = self.phone.as_deref().unwrap_or("Your phone");
        let (words, button) = self.ask_or_wait(theme, phone, cx);
        strip(theme, inset)
            .min_h(px(52.))
            .py(px(10.))
            .flex()
            .items_center()
            .gap(px(12.))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(silent(phone))
                    .children(words.map(|words| div().text_color(theme.muted).child(words))),
            )
            .children(button)
    }

    fn ask_or_wait(
        &self,
        theme: &Theme,
        phone: &str,
        cx: &mut Context<Self>,
    ) -> (Option<String>, Option<impl IntoElement + use<>>) {
        let (words, can_ask) = self.asking.says(phone);
        let label = SharedString::from(format!("Ask {phone}"));
        let button = can_ask.then(|| {
            primary_button(theme, label).on_click(cx.listener(|this, _, _, cx| this.ask(cx)))
        });
        (words, button)
    }

    fn nothing_yet(&self, theme: &Theme) -> impl IntoElement + use<> {
        let phone = self.phone.as_deref().unwrap_or("your phone");
        if let Some(roles) = theme.material {
            // Material's drawing of where they come from, and its sizes for the words.
            return middle()
                .child(across_flat(theme, roles))
                .child(Type::HeadlineSmall.of(NOTHING_YET).mt(px(16.)))
                .child(
                    Type::BodyMedium
                        .of(what_comes(phone, self.phone_shows()))
                        .mt(px(8.))
                        .max_w(px(440.))
                        .text_color(theme.muted),
                );
        }
        middle()
            .child(icon("notifications", theme.accent).size(px(34.)))
            .child(
                div()
                    .mt(px(12.))
                    .text_size(px(17.))
                    .line_height(px(22.))
                    .child(NOTHING_YET),
            )
            .child(
                div()
                    .mt(px(4.))
                    .max_w(px(440.))
                    .line_height(px(16.))
                    .text_color(theme.muted)
                    .child(what_comes(phone, self.phone_shows())),
            )
    }

    fn phone_shows(&self) -> PhoneShows {
        phone_shows(self.phone_shows, self.is_away)
    }

    /// The line above everything else about what macOS allows.
    fn about_macos(&self, theme: &Theme, inset: f32, cx: &App) -> Option<impl IntoElement + use<>> {
        let known = self.known.read(cx);
        let state = |permission| known.state(permission);
        let (says, does) = missing(
            state(Permission::Notifications),
            state(Permission::Banners),
            alerts::has_asked(),
        )?;
        let phone = self.phone.as_deref().unwrap_or("your phone");
        let (icon_name, words) = match says {
            Says::Nothing => ("notifications", like_its_own(phone, says)),
            Says::BannersOff => (
                "close",
                "Banners are off: alerts land in Notification Centre without showing".into(),
            ),
            _ => ("close", "Not allowed: alerts only show in this list".into()),
        };
        if let Some(roles) = theme.material {
            // A card in the colour Material has for what needs someone, with its one button.
            let ink = role(roles.on_tertiary_container);
            let ground = role(roles.tertiary_container);
            let does = does_main_button(theme, does, "notifications", ground, &self.known, phone);
            // In a narrow pane the button goes under the words, or they'd have no room.
            let card = div()
                .flex_none()
                .mx(px(inset))
                .mb(px(8.))
                .py(px(12.))
                .pl(px(16.))
                .pr(px(12.))
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(12.))
                .rounded(px(20.))
                .bg(ground)
                .text_color(ink)
                .child(icon(icon_name, ink))
                .child(Type::BodyMedium.of(words).flex_1().min_w(px(WORDS)))
                .child(does);
            return Some(card);
        }
        let does = does_button(theme, does, "notifications", theme.pane, &self.known, phone);
        Some(
            strip(theme, inset)
                .min_h(px(52.))
                .py(px(10.))
                .flex()
                .items_center()
                .gap(px(12.))
                .child(icon(icon_name, theme.muted))
                .child(div().flex_1().min_w_0().child(words))
                .child(does),
        )
    }
}

/// What to say above the list about notifications on this Mac. Nothing if they show, or if macOS
/// doesn't tell, because then there's nothing to state.
fn missing(notifications: State, banners: State, has_asked: bool) -> Option<(Says, Does)> {
    let (says, does) = about_notifications(notifications, banners, has_asked);
    match says {
        Says::Allowed | Says::CannotKnow => None,
        Says::Nothing | Says::NotYet | Says::BannersOff => does.map(|does| (says, does)),
    }
}

/// What this screen says while nothing is shown or listed here.
const SWITCHED_OFF: &str = "Alerts are switched off on this computer";
/// And while nothing has arrived.
const NOTHING_YET: &str = "Nothing has come yet";

/// The line above the list while the phone can't be reached.
fn away_says(phone: &str) -> String {
    format!("{phone} is away. Nothing new arrives")
}

/// What the panel under the icon has of this screen, above the notifications themselves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum InPanel {
    /// Nothing from the phone is shown or listed here, and the words say so.
    SwitchedOff,
    /// The phone shows none of its alerts here, and nothing was listed before: the line that
    /// asks it, alone, where the window has the same in the middle of the screen.
    Silent,
    /// The lines the window has above its list, and "Nothing has come yet" without a list.
    Lines,
}

fn in_panel(shows: bool, is_silent: bool, has_any: bool) -> InPanel {
    if !shows {
        InPanel::SwitchedOff
    } else if is_silent && !has_any {
        InPanel::Silent
    } else {
        InPanel::Lines
    }
}

fn silent(phone: &str) -> String {
    format!("{phone} isn’t showing its alerts here yet")
}

/// The same in Material: the phone, a notification on its way, and the computer, flat, on a
/// long round ground.
fn across_flat(theme: &Theme, roles: &Roles) -> Div {
    let ink = role(roles.on_tertiary_container);
    let note = div()
        .flex_none()
        .h(px(36.))
        .pl(px(10.))
        .pr(px(14.))
        .flex()
        .items_center()
        .gap(px(8.))
        .rounded_full()
        .bg(role(roles.tertiary_container))
        .child(icon("notifications", ink))
        .child(
            div()
                .w(px(34.))
                .h(px(6.))
                .rounded_full()
                .bg(ink.opacity(0.4)),
        );
    two_devices(theme, note, true, true)
}

/// The computer and the phone with a notification between them, like the empty Clipboard.
fn across(theme: &Theme) -> Div {
    div()
        .relative()
        .flex_none()
        .w(px(460.))
        .h(px(230.))
        .child(
            laptop_drawing(theme, 210., false)
                .absolute()
                .left(px(15.))
                .top(px(58.)),
        )
        .child(
            phone_drawing(theme, 86., false)
                .absolute()
                .left(px(337.))
                .top(px(26.)),
        )
        .child(
            div()
                .absolute()
                .left(px(198.))
                .top(px(83.))
                .size(px(64.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(15.))
                .bg(theme.pane)
                .border_1()
                .border_color(theme.accent)
                .shadow_md()
                .child(artwork("notifications", 34., theme.accent)),
        )
}

/// How much room words keep beside a button. With less, the button goes under them.
const WORDS: f32 = 160.;

/// The room below the header, with something in the middle of it.
fn middle() -> Div {
    div()
        .flex_1()
        .min_h_0()
        .px(px(24.))
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .text_center()
}

/// A line across the screen, above the list, `inset` from its sides: 24 in the window, and
/// nothing in the panel under the icon, which stands in from its own edge already.
fn strip(theme: &Theme, inset: f32) -> Div {
    if theme.is_material() {
        // The groups keep themselves apart, so there's no line under it.
        return Type::BodyMedium.on(div()).flex_none().px(px(inset));
    }
    div()
        .flex_none()
        .px(px(inset))
        .border_b_1()
        .border_color(theme.line)
        .line_height(px(16.))
}

impl NotificationsScreen {
    /// The cross at the end of a row, if the phone closes what's closed here. Without a
    /// connection at this moment it can't be pressed, because nothing could be closed there. Under the pointer, and
    /// with the keyboard on it, its name shows: it reaches another device.
    fn cross(
        &mut self,
        theme: &Theme,
        row: u64,
        is_compact: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if !self.phone_closes {
            return None;
        }
        let name = closes_both(self.phone.as_deref().unwrap_or("your phone"));
        if !self.is_reached {
            let cross = div()
                .id(("close", row))
                .role(Role::Button)
                .aria_label(name)
                .flex_none()
                .size(px(26.))
                .flex()
                .items_center()
                .justify_center()
                .child(icon("close", theme.disabled).size(px(14.)));
            return Some(cross.into_any_element());
        }
        let focus = self.crosses.entry(row).or_insert_with(|| cx.focus_handle());
        let has_keyboard = focus.is_focused(window) && window.last_input_was_keyboard();
        let shows_name = has_keyboard || self.hovered == Some(row);
        let tip = shows_name.then(|| {
            let tip = div()
                .absolute()
                .right_0()
                .top(px(32.))
                .px(px(8.))
                .py(px(4.))
                .rounded(px(6.))
                .bg(theme.text)
                .text_color(theme.pane)
                .text_size(px(12.))
                .line_height(px(15.))
                .whitespace_nowrap()
                .child(name.clone());
            // In front of the rows below it.
            deferred(tip).with_priority(1)
        });
        let cross = row_button(("close", row), "close", name, theme.text)
            // In Material's panel under the icon it's 28 across.
            .when(is_compact, |cross| cross.size(px(28.)))
            .track_focus(focus)
            .relative()
            .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
                if *hovered {
                    this.hovered = Some(row);
                } else {
                    this.hovered.take_if(|hovered| *hovered == row);
                }
                cx.notify();
            }))
            .on_click(cx.listener(move |this, _, window, cx| this.close(row, window, cx)))
            .children(tip);
        Some(cross.into_any_element())
    }
}

/// One notification in Material's panel under the icon, as round 17 has it: 44 high, the
/// app's letter in a circle of 32, its two lines on one line each, when, and the cross.
fn compact_row(
    theme: &Theme,
    roles: &Roles,
    arrived: &Arrived,
    cross: Option<AnyElement>,
) -> impl IntoElement + use<> {
    let (headline, text) = alerts::words(&arrived.alert);
    let letter: String = arrived.alert.app.chars().take(1).collect();
    let when = format::ago(arrived.at, SystemTime::now());
    let second = || {
        Type::LabelMedium
            .on(div())
            .font_weight(gpui::FontWeight::NORMAL)
            .text_color(theme.muted)
    };
    div()
        .id(("alert", arrived.id))
        .flex_none()
        .min_h(px(44.))
        .pl(px(2.))
        .flex()
        .items_center()
        .gap(px(8.))
        .child(
            Type::LabelLarge
                .on(div())
                .size(px(32.))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .bg(theme.control)
                .text_color(role(roles.on_secondary_container))
                .child(letter.to_uppercase()),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(Type::BodyMedium.of(headline).truncate())
                .child(second().truncate().child(text.replace('\n', " "))),
        )
        .child(second().flex_none().child(when.to_lowercase()))
        .children(cross)
}

fn row(theme: &Theme, arrived: &Arrived, cross: Option<AnyElement>) -> impl IntoElement + use<> {
    let (headline, text) = alerts::words(&arrived.alert);
    let letter: String = arrived.alert.app.chars().take(1).collect();
    let when = format::ago(arrived.at, SystemTime::now());

    if let Some(roles) = theme.material {
        // A row of the group: the app's letter in a circle, what it says, when, and the cross.
        return div()
            .id(("alert", arrived.id))
            .flex_none()
            .min_h(px(56.))
            .py(px(8.))
            .flex()
            .items_center()
            .gap(px(16.))
            .child(
                Type::TitleMedium
                    .on(div())
                    .size(px(40.))
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .bg(theme.control)
                    .text_color(role(roles.on_secondary_container))
                    .child(letter.to_uppercase()),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(Type::BodyLarge.of(headline).truncate())
                    .child(
                        Type::BodyMedium
                            .on(div())
                            .line_clamp(2)
                            .text_ellipsis()
                            .text_color(theme.muted)
                            .child(text.replace('\n', " ")),
                    ),
            )
            .child(
                Type::BodyMedium
                    .of(when.to_lowercase())
                    .flex_none()
                    .text_color(theme.muted),
            )
            .children(cross);
    }

    div()
        .id(("alert", arrived.id))
        .flex_none()
        .min_h(px(52.))
        .p(px(8.))
        .flex()
        .items_center()
        .gap(px(12.))
        .child(
            div()
                .size(px(30.))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .bg(theme.control)
                .text_color(theme.muted)
                .child(letter.to_uppercase()),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .line_height(px(16.))
                .child(div().truncate().child(headline))
                .child(
                    div()
                        .line_clamp(2)
                        .text_color(theme.muted)
                        .child(text.replace('\n', " ")),
                ),
        )
        .child(
            div()
                .flex_none()
                .text_size(px(12.))
                .text_color(theme.muted)
                .child(when.to_lowercase()),
        )
        .children(cross)
}

impl Render for NotificationsScreen {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = theme::of(window);
        let screen = div()
            .size_full()
            .flex()
            .flex_col()
            .child(self.header(theme, window, cx));
        if !self.shows {
            return screen.child(self.switched_off(theme, window, cx));
        }
        let is_silent = self.phone_shows() == PhoneShows::Nothing;
        if is_silent && self.arrived.all.is_empty() {
            return screen.child(self.phone_is_silent(theme, cx));
        }
        let phone = self.phone.clone().unwrap_or("Your phone".into());
        let away = away_says(&phone);
        let screen = screen
            .children(self.about_macos(theme, 24., cx))
            .when(self.is_away, |screen| {
                screen.child(strip(theme, 24.).py(px(12.)).child(away))
            })
            .when(is_silent, |screen| {
                screen.child(self.silent_line(theme, 24., cx))
            });
        if self.arrived.all.is_empty() {
            return screen.child(self.nothing_yet(theme));
        }
        let ids: Vec<u64> = self.arrived.all.iter().map(|arrived| arrived.id).collect();
        self.crosses.retain(|row, _| ids.contains(row));
        let mut crosses = Vec::new();
        for id in ids {
            crosses.push(self.cross(theme, id, false, window, cx));
        }
        let rows = self.arrived.all.iter().zip(crosses);
        let rows: Vec<_> = rows
            .map(|(arrived, cross)| (row(theme, arrived, cross).into_any_element(), RowKind::Row))
            .collect();

        screen
            .child(
                div()
                    .id("alerts")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .px(px(16.))
                    .py(px(8.))
                    .flex()
                    .flex_col()
                    // In Material the rows are one group, no wider than can be read.
                    .when(theme.is_material(), |list| {
                        list.px(px(24.)).pt(px(0.)).items_center()
                    })
                    .children(in_groups(theme, rows)),
            )
            .child(
                div()
                    .flex_none()
                    .px(px(24.))
                    .pt(px(8.))
                    .pb(px(16.))
                    .line_height(px(16.))
                    .text_color(theme.muted)
                    .child(under_the_list(&phone, self.phone_closes)),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_panel_has_what_the_screen_has_under_its_header() {
        // Switched off here: only the words that say so, whatever the phone does.
        for is_silent in [false, true] {
            for has_any in [false, true] {
                assert_eq!(in_panel(false, is_silent, has_any), InPanel::SwitchedOff);
            }
        }
        // The phone shows none here, and nothing is listed: the line that asks it, alone.
        assert_eq!(in_panel(true, true, false), InPanel::Silent);
        // With something listed from before, that line is above the list, as in the window.
        assert_eq!(in_panel(true, true, true), InPanel::Lines);
        // Otherwise the lines, and the list or "Nothing has come yet".
        assert_eq!(in_panel(true, false, false), InPanel::Lines);
        assert_eq!(in_panel(true, false, true), InPanel::Lines);
        assert_eq!(
            away_says("Zoë’s phone"),
            "Zoë’s phone is away. Nothing new arrives"
        );
    }

    #[test]
    fn says_what_macos_holds_back_and_nothing_else() {
        use State::{Granted, NotAsked, Refused, Unknown};
        let page = Does::OpenSettings(Permission::Notifications);
        let before = |notifications, banners| missing(notifications, banners, false);
        assert_eq!(before(Granted, Granted), None);
        // It doesn't tell, so nobody guesses.
        assert_eq!(before(Unknown, Unknown), None);
        assert_eq!(
            before(NotAsked, NotAsked),
            Some((Says::Nothing, Does::ShowMeOne))
        );
        assert_eq!(before(Refused, Refused), Some((Says::NotYet, page)));
        assert_eq!(before(Granted, Refused), Some((Says::BannersOff, page)));
        // An alert came already, so macOS won't ask again.
        assert_eq!(
            missing(NotAsked, NotAsked, true),
            Some((Says::NotYet, page))
        );
    }

    #[test]
    fn nothing_is_claimed_about_a_phone_that_does_not_say() {
        assert_eq!(phone_shows(Some(false), false), PhoneShows::Nothing);
        assert_eq!(phone_shows(Some(true), false), PhoneShows::Alerts);
        assert_eq!(phone_shows(None, false), PhoneShows::NobodyKnows);
        // Someone may have changed it since it left.
        for said in [Some(false), Some(true), None] {
            assert_eq!(phone_shows(said, true), PhoneShows::NobodyKnows);
        }
        let promises = |shows| what_comes("Zoë’s phone", shows).contains("arrives on");
        assert!(promises(PhoneShows::Alerts) && !promises(PhoneShows::NobodyKnows));
    }

    #[test]
    fn the_button_is_there_whenever_asking_does_something() {
        let answered = |answer, is_too_soon| {
            let asking = Asking::Answered {
                answer,
                is_too_soon,
            };
            asking.says("Zoë’s phone")
        };
        assert_eq!(Asking::Not.says("Zoë’s phone"), (None, true));
        let (words, can_ask) = Asking::Waits.says("Zoë’s phone");
        assert_eq!(words.as_deref(), Some("Asked. Look at Zoë’s phone"));
        assert!(!can_ask);
        // After a no the phone wouldn't ask anyone for a while.
        assert!(!answered(Answer::No, true).1);
        assert!(answered(Answer::No, false).1);
        assert!(answered(Answer::NoAnswer, false).1);
        assert!(answered(Answer::Away, false).1);
        // It can't know the question, however often it's asked.
        assert!(!answered(Answer::TooOld, false).1);
        for answer in [Answer::No, Answer::NoAnswer, Answer::TooOld, Answer::Away] {
            assert!(answered(answer, false).0.is_some(), "{answer:?}");
        }
    }

    fn alert(key: &str) -> Alert {
        Alert {
            key: key.into(),
            app: "Messages".into(),
            title: "Zoë".into(),
            text: "See you at six?".into(),
        }
    }

    fn keys(arrivals: &Arrivals) -> Vec<&str> {
        let all = arrivals.all.iter();
        all.map(|arrived| arrived.alert.key.as_str()).collect()
    }

    #[test]
    fn what_is_gone_from_the_phone_is_gone_here() {
        let mut arrivals = Arrivals::default();
        for key in ["chat", "call", "rain"] {
            arrivals.add(alert(key), false);
        }
        arrivals.remove("call");
        assert_eq!(keys(&arrivals), ["rain", "chat"]);
        // One that was never here, or that's gone already.
        arrivals.remove("call");
        arrivals.remove("");
        assert_eq!(keys(&arrivals), ["rain", "chat"]);
        // It comes once more, as something new.
        let before = arrivals.all[0].id;
        arrivals.add(alert("call"), false);
        assert_eq!(keys(&arrivals), ["call", "rain", "chat"]);
        assert!(arrivals.all[0].id > before);
        assert_eq!(arrivals.unseen(), 3);
    }

    #[test]
    fn the_number_counts_what_is_listed_and_not_seen() {
        let mut arrivals = Arrivals::default();
        arrivals.add(alert("chat"), false);
        arrivals.add(alert("call"), false);
        // Another message in the same chat is still one row.
        arrivals.add(alert("chat"), false);
        assert_eq!(arrivals.unseen(), 2);

        arrivals.remove("call");
        assert_eq!(arrivals.unseen(), 1);
        arrivals.see_all();
        arrivals.add(alert("rain"), false);
        // One that was seen doesn't take anything off the number.
        arrivals.remove("chat");
        assert_eq!(arrivals.unseen(), 1);
        // It came while someone was looking.
        arrivals.add(alert("post"), true);
        assert_eq!(arrivals.unseen(), 1);
    }

    #[test]
    fn says_what_a_cross_does_before_anyone_presses_one() {
        assert_eq!(closes_both("Zoë’s phone"), "Close here and on Zoë’s phone");
        let says = |closes| under_the_list("Zoë’s phone", closes);
        assert!(says(true).contains("Closing one here closes it on Zoë’s phone too"));
        assert!(says(true).contains("“Clear” only empties this list"));
        // An older phone doesn't close anything, so nothing is said about it, and there's no
        // cross either.
        assert!(!says(false).contains("clos") && !says(false).contains("Clos"));
        for closes in [true, false] {
            assert!(says(closes).starts_with("What arrived on your phone"));
        }
    }

    #[test]
    fn the_keyboard_goes_on_to_the_next_row_when_one_leaves() {
        let rows = [9, 7, 4];
        assert_eq!(next_after(&rows, 9), Some(7));
        assert_eq!(next_after(&rows, 7), Some(4));
        // The last one: back to the one before it.
        assert_eq!(next_after(&rows, 4), Some(7));
        // The only one, or one that's gone already.
        assert_eq!(next_after(&[9], 9), None);
        assert_eq!(next_after(&rows, 5), None);
    }
}
