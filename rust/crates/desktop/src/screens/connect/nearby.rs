//! Phones on the same Wi-Fi, for when scanning isn't possible.

use std::time::Duration;

use gpui::{
    Animation, AnimationExt, Context, Div, SharedString, div, ease_out_quint, prelude::*, px,
};
use syncbridge_core::net::Found;

use super::ConnectScreen;
use crate::theme::Theme;
use crate::ui::{artwork, button, on_frame, primary_button};

/// More than this don't fit next to each other.
const MOST: usize = 3;

impl ConnectScreen {
    /// The row below the text. Always the same height, so nothing above it moves.
    pub(super) fn below(&self, theme: &Theme, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let row = div()
            .h(px(44.))
            .mt(px(20.))
            .flex()
            .items_center()
            .gap(px(10.));

        if let Some(asking) = &self.asking {
            let can_agree = asking.number.is_some() && !asking.we_agree;
            // While there's a question, it's an answer.
            let leave = if can_agree { "No" } else { "Cancel" };
            return row
                .child(
                    on_frame(button(theme, leave), theme)
                        .on_click(cx.listener(|this, _, _, cx| this.cancel(cx))),
                )
                .when(can_agree, |row| {
                    // The number is part of what it's called, so that a yes to one is never a
                    // yes to the next: the keyboard has to come to each of them.
                    let number = asking.number.as_deref().unwrap_or_default();
                    row.child(
                        on_frame(primary_button(theme, "Yes, they match"), theme)
                            .id(SharedString::from(format!("yes to {number}")))
                            .on_click(cx.listener(|this, _, _, cx| this.agree(cx))),
                    )
                });
        }
        if self.is_blocked && self.has_network && cfg!(target_os = "macos") {
            let settings = on_frame(button(theme, "Open settings"), theme);
            return row.child(settings.on_click(|_, _, cx| {
                cx.open_url(
                    "x-apple.systempreferences:com.apple.preference.security?Privacy_LocalNetwork",
                )
            }));
        }
        let phones = self.found.iter().take(MOST).map(|phone| {
            let id = SharedString::from(phone.fingerprint.to_string());
            let arrive = Animation::new(Duration::from_millis(500)).with_easing(ease_out_quint());
            chip(theme, phone, cx).with_animation(id, arrive, |chip, progress| {
                chip.relative()
                    .top(px(14. * (1. - progress)))
                    .opacity(progress)
            })
        });
        row.children(phones.collect::<Vec<_>>())
    }
}

fn chip(theme: &Theme, phone: &Found, cx: &mut Context<ConnectScreen>) -> Div {
    let clicked = phone.clone();
    let id = SharedString::from(format!("connect {}", phone.fingerprint));

    div()
        .h_full()
        .max_w(px(270.))
        .pl(px(10.))
        .pr(px(8.))
        .flex()
        .items_center()
        .gap(px(9.))
        .rounded(px(14.))
        .bg(theme.pane)
        .shadow_sm()
        .child(artwork("device-mobile", 24., theme.accent))
        .child(div().min_w_0().truncate().child(phone.name.clone()))
        .child(
            button(theme, "Connect")
                .id(id)
                .aria_label(format!("Connect to {}", phone.name))
                .on_click(cx.listener(move |this, _, _, cx| this.ask(&clicked, cx))),
        )
}
