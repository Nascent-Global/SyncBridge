use gpui::{Context, div, prelude::*, px};

use crate::alerts::is_low;
use crate::app::SyncBridge;
use crate::screens::{CARD, Ring, Whereabouts};
use crate::theme::Theme;
use crate::ui::{between, card_to_phone, danger_button, on, primary_button, sidebar_button};

/// How tall the phone's part of the sidebar is. "Ring my phone" has a line to itself, for a
/// phone that rings.
pub(super) fn height(has_ring: bool) -> f32 {
    if has_ring { 334. } else { 298. }
}

/// The line under the name. It keeps its height when there's nothing to say, so nothing jumps.
const STATE: f32 = 16.;

/// How visible the phone still is while it's away.
const DIMMED: f32 = 0.4;

impl SyncBridge {
    /// The connected phone. `is_there` is false while it's still flying in. `away` goes to 1 when
    /// it can't be reached, and then the phone goes dark.
    pub(super) fn device(
        &self,
        theme: &Theme,
        is_there: bool,
        away: f32,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let has_ring = self.has_ring_button(cx);
        let area = div()
            .flex_none()
            .w_full()
            .h(px(height(has_ring)))
            .flex()
            .flex_col()
            .items_center();
        let Some(phone) = &self.last_phone else {
            return area;
        };

        let files = self.files.read(cx);
        let is_here = files.whereabouts() == Whereabouts::Here;
        let (ring, can_ring) = (files.ring_state(), files.can_ring());
        // While it rings, or just couldn't, that's what there is to say about the phone.
        let about_ring = match ring {
            Ring::Ringing => Some("Ringing"),
            Ring::Cannot(_) => Some("Couldn’t ring it"),
            Ring::Rest | Ring::Starting => None,
        };
        let battery = self.phone_battery.filter(|_| about_ring.is_none());
        // Red when it's low, with the number and the small battery saying the same.
        let state_color = match battery {
            Some(battery) if is_low(battery) => theme.danger,
            _ => theme.frame_text,
        };
        let ring_button = has_ring.then(|| match ring {
            Ring::Ringing => on(theme.frame, theme, primary_button(theme, "Stop ringing"))
                .mt(px(8.))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.files.update(cx, |files, _| files.stop_ring());
                })),
            _ => sidebar_button(theme, "Ring my phone", can_ring)
                .mt(px(8.))
                .when(can_ring, |button| {
                    button.on_click(cx.listener(|this, _, _, cx| {
                        this.files.update(cx, |files, cx| files.ring(false, cx));
                    }))
                }),
        });
        let drawing = card_to_phone(theme, CARD, 1.).opacity(between(1., DIMMED, away));
        area.child(drawing.when(!is_there, |phone| phone.invisible()))
            .child(
                div()
                    .mt(px(8.))
                    .max_w(px(212.))
                    .truncate()
                    .text_size(px(15.))
                    .line_height(px(20.))
                    .text_color(if is_here {
                        theme.text
                    } else {
                        theme.frame_text
                    })
                    .child(self.about_phone(phone, cx)),
            )
            .child(
                div()
                    .mt(px(4.))
                    .h(px(STATE))
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .text_size(px(12.))
                    .line_height(px(16.))
                    .text_color(state_color)
                    .children(about_ring)
                    .children(battery.map(|(percent, _)| drawn_battery(state_color, percent)))
                    .children(battery.map(|(percent, is_charging)| {
                        if is_charging {
                            format!("{percent}%, charging")
                        } else {
                            format!("{percent}%")
                        }
                    })),
            )
            .children(ring_button)
            .child(
                on(theme.frame, theme, danger_button(theme, "Disconnect"))
                    .mt(px(8.))
                    .on_click(cx.listener(|this, _, _, cx| this.ask_to_disconnect(true, cx))),
            )
    }
}

/// A small battery, filled as far as the phone's is.
fn drawn_battery(color: gpui::Hsla, percent: u8) -> impl IntoElement + use<> {
    const INSIDE: f32 = 14.;

    div()
        .flex_none()
        .w(px(INSIDE + 4.))
        .h(px(10.))
        .p(px(1.))
        .rounded(px(3.))
        .border_1()
        .border_color(color)
        .child(
            div()
                .h_full()
                .w(px(INSIDE * f32::from(percent.min(100)) / 100.))
                .rounded(px(1.))
                .bg(color),
        )
}
