//! The sidebar, one flowing column: header, phone, features, settings, collapse.

mod device;
mod header;
mod nav;

use std::time::Duration;

use gpui::{Animation, AnimationExt, Context, div, ease_out_quint, prelude::*, px};

use crate::app::SyncBridge;
use crate::screens::Screen;
use crate::theme::{COLLAPSED, EXPANDED};

impl SyncBridge {
    pub fn sidebar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let (from, to) = if self.collapsed {
            (EXPANDED, COLLAPSED)
        } else {
            (COLLAPSED, EXPANDED)
        };

        // Laid out at its final width straight away, so nothing shifts while the edge slides.
        let content = div()
            .w(px(to))
            .h_full()
            .pb(px(8.))
            .flex()
            .flex_col()
            .child(header::header())
            .child(self.device())
            // Takes the leftover height, and scrolls when the window is short.
            .child(
                div()
                    .id("features")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .mt(px(16.))
                    .px(px(8.))
                    .children(Screen::FEATURES.map(|screen| self.nav_row(screen, cx))),
            )
            .child(
                div()
                    .flex_none()
                    .px(px(8.))
                    .child(self.nav_row(Screen::Settings, cx))
                    .child(self.collapse_row(cx)),
            );

        let bar = div()
            .flex_none()
            .w(px(to))
            .h_full()
            .overflow_hidden()
            .child(content);

        if self.toggles == 0 {
            return bar.into_any_element();
        }
        bar.with_animation(
            ("sidebar", self.toggles),
            Animation::new(Duration::from_millis(220)).with_easing(ease_out_quint()),
            move |bar, progress| bar.w(px(from + (to - from) * progress)),
        )
        .into_any_element()
    }
}
