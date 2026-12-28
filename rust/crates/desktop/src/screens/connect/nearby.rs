//! The row under the words: the answers to a phone that asks, the way to the settings, or how a
//! phone connects without scanning. No phones are listed here: the phone finds this computer.

use gpui::{Context, SharedString, div, prelude::*, px};

use super::{ConnectScreen, Step, has_a_page};
use crate::permissions::Permission;
use crate::theme::Theme;
use crate::ui::{button, on, pressed_button, primary_button};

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
            // What's on the screen now is what the answers are about. "No" is the way out until
            // the phone has answered too.
            let seen = asking.number.clone();
            let number = seen.clone();
            return row
                .child(
                    on(theme.frame, theme, button(theme, "No"))
                        .on_click(cx.listener(move |this, _, _, cx| this.refuse(&seen, cx))),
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
        // Where the phones nearby were listed: how the other way works, on two lines at most.
        row.max_w_full()
            .px(px(20.))
            .children(self.other_way(is_blocked).map(|way| {
                div()
                    .min_w_0()
                    .text_center()
                    .text_size(px(12.))
                    .line_height(px(16.))
                    .text_color(theme.frame_text)
                    .line_clamp(2)
                    .child(way)
            }))
    }
}
