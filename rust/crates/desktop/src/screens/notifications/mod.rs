//! What arrived on the phone, newest first.
//!
//! Each notification the phone passes on is shown as one of this computer's own (`alerts.rs`)
//! and listed here until it's gone from the phone, or SyncBridge quits. The switch at the top turns
//! both off. The phone decides what it passes on at all, on its Alerts tab. This screen is called
//! Alerts too.

use std::time::SystemTime;

use gpui::{Context, Window, div, prelude::*, px};
use syncbridge_core::format;
use syncbridge_core::net::Alert;

use super::{Screen, pane_header};
use crate::alerts;
use crate::settings::Settings;
use crate::theme::{self, Theme};
use crate::ui::{button, icon, icon_button, switch};

/// What the switch is called, here and in Settings.
pub const SWITCH: &str = "Show alerts on this computer";
/// The page about SyncBridge in System Settings.
const BANNER_SETTINGS: &str = "x-apple.systempreferences:com.apple.Notifications-Settings.extension?id=com.nascent.syncbridge";
/// Older ones drop off the end.
const MOST: usize = 100;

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
    first_name: Option<String>,
    /// What the phone is called.
    phone: Option<String>,
}

impl NotificationsScreen {
    pub fn new(first_name: Option<&str>) -> Self {
        Self {
            arrived: Arrivals::default(),
            shows: Settings::load().show_alerts,
            first_name: first_name.map(str::to_string),
            phone: None,
        }
    }

    /// Another phone was connected, or none is left.
    pub fn phone_changed(&mut self, phone: Option<String>, cx: &mut Context<Self>) {
        self.phone = phone;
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
        cx.notify();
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
        pane_header(theme, Screen::Notifications.title())
            .child(
                switch(theme, SWITCH, shows, window, cx)
                    .on_click(cx.listener(move |this, _, _, cx| this.show(!shows, cx))),
            )
            .when(!self.arrived.all.is_empty(), |header| {
                let clear = icon_button(theme, "trash", "Clear");
                header.child(clear.on_click(cx.listener(|this, _, _, cx| {
                    this.arrived.all.clear();
                    cx.notify();
                })))
            })
    }

    /// With nothing to list, it says how to get something here.
    fn empty(&self, theme: &Theme) -> impl IntoElement + use<> {
        let title = match &self.first_name {
            Some(name) => format!("Nothing from your phone yet, {name}"),
            None => "Nothing from your phone yet".into(),
        };
        let how = if self.shows {
            how_to_switch_on(self.phone.as_deref().unwrap_or("your phone"))
        } else {
            "Alerts are switched off on this computer. The switch is at the top.".into()
        };

        div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(10.))
            .child(icon("notifications", theme.accent).size(px(34.)))
            .child(div().text_size(px(17.)).child(title))
            .child(
                div()
                    .max_w(px(380.))
                    .text_center()
                    .line_height(px(19.))
                    .text_color(theme.muted)
                    .child(how),
            )
    }
}

/// The phone calls its own switch this, and names the computer the same way.
fn how_to_switch_on(phone: &str) -> String {
    let is_mac = cfg!(target_os = "macos");
    let computer = if is_mac { "your Mac" } else { "your computer" };
    format!(
        "On {phone}, open SyncBridge and go to Alerts. Switch on “Show this phone’s alerts on \
         {computer}”, and say yes when Android asks."
    )
}

/// On a Mac, notifications can be switched off for SyncBridge without anyone knowing it. Nobody
/// tells the app, so this is always there, with the way to the switch.
fn about_banners(theme: &Theme) -> impl IntoElement + use<> {
    div()
        .flex_none()
        .pl(px(20.))
        .pr(px(16.))
        .py(px(10.))
        .flex()
        .items_center()
        .gap(px(12.))
        .border_t_1()
        .border_color(theme.line)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_size(px(12.))
                .line_height(px(18.))
                .text_color(theme.muted)
                .child("No banners? macOS may hold them back until they’re allowed."),
        )
        .child(
            button(theme, "Open notification settings")
                .on_click(|_, _, cx| cx.open_url(BANNER_SETTINGS)),
        )
}

fn row(theme: &Theme, arrived: &Arrived) -> impl IntoElement + use<> {
    let (headline, text) = alerts::words(&arrived.alert);
    let letter: String = arrived.alert.app.chars().take(1).collect();
    let when = format::ago(arrived.at, SystemTime::now());

    div()
        .id(("alert", arrived.id))
        .flex_none()
        .h(px(52.))
        .px(px(9.))
        .flex()
        .items_center()
        .gap(px(10.))
        .rounded(px(7.))
        .child(
            div()
                .size(px(30.))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(6.))
                .bg(theme.control)
                .text_color(theme.muted)
                .child(letter.to_uppercase()),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .line_height(px(18.))
                .child(div().truncate().child(headline))
                .child(
                    div()
                        .truncate()
                        .text_size(px(12.))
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
}

impl Render for NotificationsScreen {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = theme::of(window);
        let screen = div()
            .size_full()
            .flex()
            .flex_col()
            .child(self.header(theme, window, cx));
        // With the switch off there are none to hold back.
        let has_banners = cfg!(target_os = "macos") && self.shows;
        let banners = has_banners.then(|| about_banners(theme));
        if self.arrived.all.is_empty() {
            return screen.child(self.empty(theme)).children(banners);
        }

        screen
            .child(
                div()
                    .id("alerts")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .p(px(6.))
                    .flex()
                    .flex_col()
                    .children(self.arrived.all.iter().map(|arrived| row(theme, arrived))),
            )
            .child(
                div()
                    .flex_none()
                    .px(px(20.))
                    .pt(px(6.))
                    .pb(px(12.))
                    .text_size(px(12.))
                    .text_color(theme.muted)
                    .child(
                        "What arrived on your phone since SyncBridge opened. Forgotten when you \
                         quit.",
                    ),
            )
            .children(banners)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
