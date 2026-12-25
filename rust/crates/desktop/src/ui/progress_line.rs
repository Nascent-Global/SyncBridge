use gpui::{Div, div, prelude::*, px, relative};

use crate::theme;

/// A thin line that fills up from the left while something moves. `progress` goes from 0 to 1.
pub fn progress_line(progress: f32) -> Div {
    let theme = theme::light();

    div()
        .w_full()
        .h(px(4.))
        .rounded_full()
        .overflow_hidden()
        .bg(theme.control)
        .child(
            div()
                .h_full()
                .w(relative(progress.clamp(0., 1.)))
                .rounded_full()
                .bg(theme.accent),
        )
}
