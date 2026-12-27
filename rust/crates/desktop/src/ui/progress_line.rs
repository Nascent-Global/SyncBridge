use gpui::{Div, div, prelude::*, px, relative};

use super::material::thick_line;
use crate::theme::Theme;

/// A thin line that fills up from the left while something moves. `progress` goes from 0 to 1.
/// In Material it's the thick one, with its dot at the end.
pub fn progress_line(theme: &Theme, progress: f32) -> Div {
    if theme.is_material() {
        return thick_line(theme.accent, theme.control, theme.raised, progress);
    }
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
