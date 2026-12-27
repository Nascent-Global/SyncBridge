//! The sidebar, one flowing column: header, phone, features, settings.

mod device;
mod header;
mod material;
mod nav;

pub use header::header;
pub use material::{TURNING, shape_of_phone};

use gpui::{Context, div, prelude::*, px};

use crate::app::SyncBridge;
use crate::screens::Screen;
use crate::theme::{EXPANDED, Theme};

const ROW: f32 = 40.;
const ABOVE_ROWS: f32 = 10.;
const BELOW_ROWS: f32 = 8.;

/// The patch behind the selected row. It glides from one row to the next.
pub struct Highlight {
    pub top: f32,
    pub speed: f32,
}

/// Where a row is, from the top of the window. `has_ring` says that "Ring my phone" is under the
/// phone, which pushes the rows down.
pub fn row_top(screen: Screen, window_height: f32, has_ring: bool) -> f32 {
    let phone = device::height(has_ring);
    match screen {
        Screen::Settings => window_height - BELOW_ROWS - ROW,
        _ => header::HEIGHT + phone + ABOVE_ROWS + ROW * screen.position() as f32,
    }
}

impl SyncBridge {
    /// `turned` is how far the phone's shape has turned into the one it has while it's away,
    /// which only Material has.
    pub fn sidebar(
        &self,
        theme: &Theme,
        phone_is_there: bool,
        (away, turned): (f32, f32),
        highlight: Highlight,
        cx: &mut Context<Self>,
    ) -> gpui::Div {
        if let Some(roles) = theme.material {
            return self.drawer(theme, roles, turned, cx);
        }
        // Stretches a little while it moves, like a drop.
        let stretch = (highlight.speed.abs() * 0.022).min(18.);
        let highlight = div()
            .absolute()
            .left(px(8.))
            .right(px(8.))
            .top(px(highlight.top - stretch / 2.))
            .h(px(ROW + stretch))
            .rounded(px(8.))
            .bg(theme.selected);

        div()
            .relative()
            .flex_none()
            .w(px(EXPANDED))
            .h_full()
            .overflow_hidden()
            .pb(px(BELOW_ROWS))
            .flex()
            .flex_col()
            .child(highlight)
            .child(header::header())
            .child(self.device(theme, phone_is_there, away, cx))
            // Takes the leftover height, and scrolls when the window is short.
            .child(
                div()
                    .id("features")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .mt(px(ABOVE_ROWS))
                    .px(px(8.))
                    .children(Screen::FEATURES.map(|screen| self.nav_row(theme, screen, cx))),
            )
            .child(
                div()
                    .flex_none()
                    .px(px(8.))
                    .child(self.nav_row(theme, Screen::Settings, cx)),
            )
    }
}
