//! Simple device drawings for empty screens. `active` lights them up.

use gpui::{Div, Hsla, div, prelude::*, px};

use crate::theme;

pub fn phone_drawing(width: f32, active: bool) -> Div {
    let theme = theme::light();
    let (edge, screen) = colors(active);
    let height = width * 2.08;

    div()
        .w(px(width))
        .h(px(height))
        .p(px(width * 0.04))
        .rounded(px(width * 0.19))
        .border_2()
        .border_color(edge)
        .bg(theme.pane)
        .child(
            div()
                .size_full()
                .pt(px(width * 0.07))
                .flex()
                .justify_center()
                .rounded(px(width * 0.13))
                .bg(screen)
                // The camera.
                .child(div().size(px(6.)).rounded_full().bg(edge)),
        )
}

pub fn laptop_drawing(width: f32, active: bool) -> Div {
    let theme = theme::light();
    let (edge, screen) = colors(active);
    let lid = width * 0.82;

    div()
        .w(px(width))
        .flex()
        .flex_col()
        .items_center()
        .child(
            div()
                .w(px(lid))
                .h(px(lid * 0.66))
                .p(px(4.))
                .rounded_t(px(12.))
                .border_2()
                .border_color(edge)
                .bg(theme.pane)
                .child(div().size_full().rounded(px(6.)).bg(screen)),
        )
        .child(div().w(px(width)).h(px(9.)).rounded_b(px(9.)).bg(edge))
}

fn colors(active: bool) -> (Hsla, Hsla) {
    let theme = theme::light();
    if active {
        (theme.accent, theme.accent.opacity(0.25))
    } else {
        (theme.frame_text, theme.frame)
    }
}
