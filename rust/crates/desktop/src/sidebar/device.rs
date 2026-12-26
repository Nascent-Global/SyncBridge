use gpui::{Context, div, prelude::*, px};

use crate::app::SyncBridge;
use crate::screens::{CARD, Whereabouts};
use crate::theme::Theme;
use crate::ui::{between, card_to_phone, control, ring};

pub(super) const HEIGHT: f32 = 298.;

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
        let area = div()
            .flex_none()
            .w_full()
            .h(px(HEIGHT))
            .flex()
            .flex_col()
            .items_center();
        let Some(phone) = &self.last_phone else {
            return area;
        };

        let is_here = self.files.read(cx).whereabouts() == Whereabouts::Here;
        let drawing = card_to_phone(theme, CARD, 1.).opacity(between(1., DIMMED, away));
        area.child(drawing.when(!is_there, |phone| phone.invisible()))
            .child(
                div()
                    .mt(px(8.))
                    .max_w(px(212.))
                    .truncate()
                    .text_size(px(15.))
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
                    .text_color(theme.frame_text)
                    .children(
                        self.phone_battery
                            .map(|(percent, _)| battery(theme, percent)),
                    )
                    .children(self.phone_battery.map(|(percent, is_charging)| {
                        if is_charging {
                            format!("{percent}%, charging")
                        } else {
                            format!("{percent}%")
                        }
                    })),
            )
            .child(
                control("disconnect", "Disconnect")
                    .mt(px(8.))
                    .h(px(24.))
                    .px(px(11.))
                    .flex()
                    .items_center()
                    .rounded_full()
                    .bg(theme.selected)
                    .text_size(px(12.))
                    .text_color(theme.frame_text)
                    .hover(|pill| pill.bg(theme.round_hover))
                    .active(|pill| pill.bg(theme.selected_pressed))
                    .focus_visible(|pill| pill.shadow(ring(theme.accent, theme.frame)))
                    .child("Disconnect")
                    .on_click(cx.listener(|this, _, _, cx| this.ask_to_disconnect(true, cx))),
            )
    }
}

/// A small battery, filled as far as the phone's is.
fn battery(theme: &Theme, percent: u8) -> impl IntoElement + use<> {
    const INSIDE: f32 = 14.;

    div()
        .flex_none()
        .w(px(INSIDE + 4.))
        .h(px(10.))
        .p(px(1.))
        .rounded(px(3.))
        .border_1()
        .border_color(theme.frame_text)
        .child(
            div()
                .h_full()
                .w(px(INSIDE * f32::from(percent.min(100)) / 100.))
                .rounded(px(1.))
                .bg(theme.frame_text),
        )
}
