//! What arrived on the phone, newest first.
//!
//! Each notification the phone passes on is shown as one of this computer's own (`alerts.rs`)
//! and listed here until SyncBridge quits. The switch at the top turns both off. The phone
//! decides what it passes on at all, on its Alerts tab. This screen is called Alerts too.

use std::time::SystemTime;

use gpui::{Context, Window, div, prelude::*, px};
use syncbridge_core::format;
use syncbridge_core::net::Alert;

use super::{Screen, pane_header};
use crate::settings::Settings;
use crate::ui::{icon, icon_button, switch};
use crate::{alerts, theme};

/// What the switch is called, here and in Settings.
pub const SWITCH: &str = "Show alerts on this computer";
/// Older ones drop off the end.
const MOST: usize = 100;

struct Arrived {
    id: u64,
    alert: Alert,
    at: SystemTime,
}

pub struct NotificationsScreen {
    /// Newest first.
    arrived: Vec<Arrived>,
    next_id: u64,
    /// On until someone switches it off. Off, nothing from the phone is shown or listed.
    shows: bool,
    /// How many came since someone last looked at this screen.
    unseen: usize,
    first_name: Option<String>,
    /// What the phone is called.
    phone: Option<String>,
}

impl NotificationsScreen {
    pub fn new(first_name: Option<&str>) -> Self {
        Self {
            arrived: Vec::new(),
            next_id: 0,
            shows: Settings::load().show_alerts,
            unseen: 0,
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
        // A newer one about the same thing takes the older one's place, here as on the phone.
        self.arrived.retain(|old| old.alert.key != alert.key);
        self.arrived.insert(
            0,
            Arrived {
                id: self.next_id,
                alert,
                at: SystemTime::now(),
            },
        );
        self.next_id += 1;
        self.arrived.truncate(MOST);
        if !is_looking {
            self.unseen += 1;
        }
        cx.notify();
    }

    /// How many came since someone last looked, for the number in the sidebar.
    pub fn unseen(&self) -> usize {
        self.unseen
    }

    /// Someone is looking at this screen now.
    pub fn seen(&mut self, cx: &mut Context<Self>) {
        if self.unseen != 0 {
            self.unseen = 0;
            cx.notify();
        }
    }

    fn header(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let shows = self.shows;
        pane_header(Screen::Notifications.title())
            .child(
                switch(SWITCH, shows)
                    .on_click(cx.listener(move |this, _, _, cx| this.show(!shows, cx))),
            )
            .when(!self.arrived.is_empty(), |header| {
                header.child(icon_button("trash").on_click(cx.listener(|this, _, _, cx| {
                    this.arrived.clear();
                    this.unseen = 0;
                    cx.notify();
                })))
            })
    }

    /// With nothing to list, it says how to get something here.
    fn empty(&self) -> impl IntoElement + use<> {
        let theme = theme::light();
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
    let banners = if is_mac {
        " No banners? macOS may hold them back until they’re allowed in System Settings, \
         Notifications, SyncBridge."
    } else {
        ""
    };
    format!(
        "On {phone}, open SyncBridge and go to Alerts. Switch on “Show this phone’s alerts on \
         {computer}”, and say yes when Android asks.{banners}"
    )
}

fn row(arrived: &Arrived) -> impl IntoElement + use<> {
    let theme = theme::light();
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
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = theme::light();
        let screen = div().size_full().flex().flex_col().child(self.header(cx));
        if self.arrived.is_empty() {
            return screen.child(self.empty());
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
                    .children(self.arrived.iter().map(row)),
            )
            .child(
                div()
                    .flex_none()
                    .px(px(20.))
                    .pt(px(6.))
                    .pb(px(14.))
                    .text_size(px(12.))
                    .text_color(theme.muted)
                    .child(
                        "What arrived on your phone since SyncBridge opened. Forgotten when you \
                         quit.",
                    ),
            )
    }
}
