//! Phones on the same Wi-Fi, for when scanning isn't possible.

use std::time::Duration;

use gpui::{
    Animation, AnimationExt, Context, Div, SharedString, div, ease_out_quint, prelude::*, px,
};
use syncbridge_core::net::Found;

use super::{ConnectScreen, Step, has_a_page};
use crate::permissions::Permission;
use crate::theme::Theme;
use crate::ui::{artwork, button, on, pressed_button, primary_button};

/// More than this don't fit next to each other.
pub(super) const MOST: usize = 3;

impl ConnectScreen {
    /// The row below the text. Always the same height, so nothing above it moves.
    pub(super) fn below(
        &self,
        theme: &Theme,
        is_blocked: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let row = div().h(px(44.)).flex().items_center().gap(px(10.));

        if let Some(asking) = &self.asking {
            let step = asking.step();
            // Once there's a number, it's the answer that it isn't the same. It's the way out until
            // the phone has answered too.
            let leave = if step == Step::Connecting {
                "Cancel"
            } else {
                "No"
            };
            // What's on the screen now is what the answers are about.
            let seen = asking.number.clone();
            let number = seen.clone().unwrap_or_default();
            return row
                .child(
                    on(theme.frame, theme, button(theme, leave)).on_click(
                        cx.listener(move |this, _, _, cx| this.refuse(seen.as_deref(), cx)),
                    ),
                )
                .when(step == Step::Comparing, |row| {
                    // The number is part of what it's called, so that a yes to one is never a
                    // yes to the next: the keyboard has to come to each of them.
                    row.child(
                        on(theme.frame, theme, primary_button(theme, "Yes, they match"))
                            .id(SharedString::from(format!("yes to {number}")))
                            .on_click(cx.listener(move |this, _, _, cx| this.agree(&number, cx))),
                    )
                })
                .when(step == Step::Waiting, |row| {
                    row.child(pressed_button(theme, "Yes, they match"))
                });
        }
        if is_blocked && has_a_page() {
            let settings = on(theme.frame, theme, button(theme, "Open settings"));
            return row
                .child(settings.on_click(|_, _, cx| Permission::LocalNetwork.open_settings(cx)));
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
        // They share the width, and the words after them keep theirs.
        row.max_w_full()
            .px(px(20.))
            .children(phones.collect::<Vec<_>>())
            .children(more(self.found.len()).map(|more| {
                div()
                    .flex_none()
                    .text_size(px(12.))
                    .text_color(theme.frame_text)
                    .child(more)
            }))
    }
}

/// How many phones there's no room for. The code works for them too.
pub(super) fn more(found: usize) -> Option<String> {
    let more = found.checked_sub(MOST).filter(|more| *more > 0)?;
    Some(format!("and {more} more"))
}

fn chip(theme: &Theme, phone: &Found, cx: &mut Context<ConnectScreen>) -> Div {
    let clicked = phone.clone();
    let id = SharedString::from(format!("connect {}", phone.fingerprint));

    div()
        .h_full()
        .min_w_0()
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn says_how_many_phones_there_is_no_room_for() {
        assert_eq!((more(0), more(MOST)), (None, None));
        assert_eq!(more(MOST + 1).unwrap(), "and 1 more");
        assert_eq!(more(MOST + 12).unwrap(), "and 12 more");
    }
}
