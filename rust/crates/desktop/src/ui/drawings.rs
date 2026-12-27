//! Simple device drawings for empty screens. `active` lights them up.

use gpui::{Div, Hsla, div, prelude::*, px};

use super::{between, qr};
use crate::theme::Theme;

/// A small battery, filled as far as the phone's is.
pub fn drawn_battery(color: Hsla, percent: u8) -> Div {
    const INSIDE: f32 = 14.;

    div()
        .flex_none()
        .w(px(INSIDE + 4.))
        .h(px(10.))
        .p(px(1.))
        .rounded(px(3.))
        .border_1()
        .border_color(color)
        .child(
            div()
                .h_full()
                .w(px(INSIDE * f32::from(percent.min(100)) / 100.))
                .rounded(px(1.))
                .bg(color),
        )
}

pub fn phone_drawing(theme: &Theme, width: f32, active: bool) -> Div {
    let (edge, screen) = colors(theme, active);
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

/// The connected phone at 1, a plain white square of `card` wide at 0, and in between something on
/// its way from one to the other. The square is white in the dark too, because the QR code is on it.
pub fn card_to_phone(theme: &Theme, card: f32, progress: f32) -> Div {
    let move_from = |from, to| px(between(from, to, progress));
    let body = qr::behind().blend(theme.pane.opacity(progress));

    div()
        .w(move_from(card, 98.))
        .h(move_from(card, 204.))
        .p(px(4.))
        .rounded(move_from(26., 19.))
        .border_2()
        .border_color(theme.frame_text.opacity(progress))
        .bg(body)
        .child(
            div()
                .size_full()
                .pt(px(7.))
                .flex()
                .justify_center()
                .rounded(move_from(20., 13.))
                .bg(theme.device.opacity(progress))
                // The camera.
                .child(div().size(px(6.)).rounded_full().bg(body)),
        )
}

pub fn laptop_drawing(theme: &Theme, width: f32, active: bool) -> Div {
    laptop_showing(theme, width, active, None::<Div>)
}

/// The same with something on its screen.
pub fn laptop_showing(
    theme: &Theme,
    width: f32,
    active: bool,
    shows: Option<impl IntoElement>,
) -> Div {
    let (edge, screen) = colors(theme, active);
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
                .child(
                    div()
                        .relative()
                        .size_full()
                        .rounded(px(6.))
                        .bg(screen)
                        .children(shows),
                ),
        )
        .child(div().w(px(width)).h(px(9.)).rounded_b(px(9.)).bg(edge))
}

fn colors(theme: &Theme, active: bool) -> (Hsla, Hsla) {
    if active {
        (theme.accent, theme.accent.opacity(0.25))
    } else {
        (theme.frame_text, theme.frame)
    }
}
