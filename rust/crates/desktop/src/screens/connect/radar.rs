//! This computer sending out a signal, with the phones it finds around it.

use std::time::Duration;

use gpui::{Animation, AnimationExt, Div, div, ease_out_quint, prelude::*, px};
use syncbridge_core::Phone;

use crate::theme;
use crate::ui::artwork;

const STAGE: (f32, f32) = (480., 310.);
const COMPUTER: f32 = 84.;
const REACH: f32 = 310.;
const RINGS: usize = 3;
const CARD: (f32, f32) = (156., 46.);

/// Where phones appear, from the middle. Any more than this are only counted in the title.
const PLACES: [(f32, f32); 6] = [
    (150., -78.),
    (-154., -54.),
    (146., 82.),
    (-142., 96.),
    (0., -128.),
    (0., 128.),
];

pub fn radar(phones: &[Phone]) -> impl IntoElement {
    div()
        .relative()
        .flex_none()
        .w(px(STAGE.0))
        .h(px(STAGE.1))
        .children((0..RINGS).map(ring))
        .child(computer())
        .children(
            phones
                .iter()
                .zip(PLACES)
                .enumerate()
                .map(|(index, (phone, place))| phone_card(index, phone, place)),
        )
}

/// One wave of the signal, growing and fading out. The rings are evenly spread in time.
fn ring(index: usize) -> impl IntoElement {
    let theme = theme::light();
    let offset = index as f32 / RINGS as f32;

    div()
        .absolute()
        .rounded_full()
        .border_2()
        .border_color(theme.accent)
        .bg(theme.accent.opacity(0.06))
        .with_animation(
            ("ring", index),
            Animation::new(Duration::from_millis(3600)).repeat(),
            move |ring, progress| {
                let age = (progress + offset).fract();
                let size = COMPUTER + (REACH - COMPUTER) * age;
                centred(ring, (0., 0.), (size, size)).opacity((1. - age) * 0.75)
            },
        )
}

fn computer() -> impl IntoElement {
    let theme = theme::light();

    centred(div(), (0., 0.), (COMPUTER, COMPUTER))
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .bg(theme.accent)
        .child(artwork("laptop", 42., theme.on_accent))
}

fn phone_card(index: usize, phone: &Phone, (x, y): (f32, f32)) -> impl IntoElement {
    let theme = theme::light();

    div()
        .absolute()
        .pl(px(8.))
        .pr(px(12.))
        .flex()
        .items_center()
        .gap(px(6.))
        .rounded(px(13.))
        .bg(theme.pane)
        .border_1()
        .border_color(theme.line)
        .shadow_md()
        .child(artwork("device-mobile", 28., theme.accent))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .line_height(px(16.))
                .child(div().truncate().child(phone.name.clone()))
                .child(
                    div()
                        .truncate()
                        .text_size(px(11.))
                        .text_color(theme.muted)
                        .child(phone.model.clone()),
                ),
        )
        // Comes out from the computer to its place.
        .with_animation(
            ("phone", index),
            Animation::new(Duration::from_millis(600)).with_easing(ease_out_quint()),
            move |card, progress| {
                centred(card, (x * progress, y * progress), CARD).opacity(progress)
            },
        )
}

/// Places something by its middle, measured from the middle of the stage.
fn centred(element: Div, (x, y): (f32, f32), (width, height): (f32, f32)) -> Div {
    element
        .absolute()
        .left(px((STAGE.0 - width) / 2. + x))
        .top(px((STAGE.1 - height) / 2. + y))
        .w(px(width))
        .h(px(height))
}
