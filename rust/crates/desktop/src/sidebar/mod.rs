//! The sidebar, one flowing column: header, phone, features, settings.

mod device;
mod header;
mod nav;

use std::time::Duration;

use gpui::{Animation, AnimationExt, Context, div, ease_out_quint, prelude::*, px};

use crate::app::SyncBridge;
use crate::screens::Screen;
use crate::theme::{self, COLLAPSED, EXPANDED};

const ROW: f32 = 40.;
const ABOVE_ROWS: f32 = 10.;
const BELOW_ROWS: f32 = 8.;

/// The patch behind the selected row. It glides from one row to the next.
pub struct Highlight {
    pub top: f32,
    pub speed: f32,
}

/// Where a row is, from the top of the window.
pub fn row_top(screen: Screen, window_height: f32) -> f32 {
    match screen {
        Screen::Settings => window_height - BELOW_ROWS - ROW,
        _ => header::HEIGHT + device::HEIGHT + ABOVE_ROWS + ROW * screen.position() as f32,
    }
}

impl SyncBridge {
    pub fn sidebar(
        &self,
        phone_is_there: bool,
        away: f32,
        highlight: Highlight,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        // Stretches a little while it moves, like a drop.
        let stretch = (highlight.speed.abs() * 0.022).min(18.);
        let highlight = div()
            .absolute()
            .left(px(8.))
            .right(px(8.))
            .top(px(highlight.top - stretch / 2.))
            .h(px(ROW + stretch))
            .rounded(px(9.))
            .bg(theme::light().selected);

        let (from, to) = if self.collapsed {
            (EXPANDED, COLLAPSED)
        } else {
            (COLLAPSED, EXPANDED)
        };

        // Laid out at its final width straight away, so nothing shifts while the edge slides.
        let content = div()
            .relative()
            .w(px(to))
            .h_full()
            .pb(px(BELOW_ROWS))
            .flex()
            .flex_col()
            .child(highlight)
            .child(header::header())
            .child(self.device(phone_is_there, away, cx))
            // Takes the leftover height, and scrolls when the window is short.
            .child(
                div()
                    .id("features")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .mt(px(ABOVE_ROWS))
                    .px(px(8.))
                    .children(Screen::FEATURES.map(|screen| self.nav_row(screen, cx))),
            )
            .child(
                div()
                    .flex_none()
                    .px(px(8.))
                    .child(self.nav_row(Screen::Settings, cx)),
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
