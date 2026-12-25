use gpui::{Div, MouseButton, Stateful, div, prelude::*, px};

use crate::theme;

/// An on/off switch with its label. Clicking either one works.
pub fn switch(label: &'static str, on: bool) -> Stateful<Div> {
    let theme = theme::light();

    div()
        .id(label)
        .flex_none()
        .flex()
        .items_center()
        .gap(px(8.))
        .text_size(px(12.))
        .text_color(theme.muted)
        .child(label)
        .child(toggle(on))
        // Keep a press here from dragging the window.
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
}

/// Only the switch itself, for a row that has words of its own.
pub fn toggle(on: bool) -> Div {
    let theme = theme::light();

    div()
        .flex_none()
        .w(px(30.))
        .h(px(18.))
        .p(px(2.))
        .flex()
        .rounded_full()
        .bg(if on { theme.accent } else { theme.track })
        .when(on, |track| track.justify_end())
        .child(div().size(px(14.)).rounded_full().bg(theme.pane))
}
