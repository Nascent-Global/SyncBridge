use gpui::{div, prelude::*, px, relative};

use crate::theme;

/// `progress` goes from 0 to 1.
pub fn progress_bar(progress: f32) -> impl IntoElement {
    let theme = theme::light();

    div()
        .w_full()
        .h(px(4.))
        .rounded(px(2.))
        .bg(theme.track)
        .overflow_hidden()
        .child(
            div()
                .h_full()
                .w(relative(progress))
                .rounded(px(2.))
                .bg(theme.accent),
        )
}
