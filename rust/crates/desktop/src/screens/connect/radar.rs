//! The signal: rings that spread out from the QR code.
//!
//! Each ring grows exactly until where the next one started, and then starts over. That looks like
//! rings that keep going, without a visible restart. The window moves them by itself, in steps
//! smaller than a pixel, so nothing else has to be drawn again.

use std::time::Duration;

use gpui::{TimedTransformation, Transformation, div, prelude::*, px, size, svg};

use crate::theme;

/// How wide the signal gets.
pub const REACH: f32 = 486.;
/// Hidden behind the card, so new rings appear from under it.
const START: f32 = super::CARD - 6.;
const RINGS: usize = 3;
/// How long a ring takes to become the next one.
const STEP: Duration = Duration::from_millis(1700);
const STRONGEST: f32 = 0.8;

pub fn radar() -> impl IntoElement {
    div()
        .relative()
        .flex_none()
        .size(px(REACH))
        .children((0..RINGS).map(ring))
}

fn ring(index: usize) -> impl IntoElement {
    let pose = |step: usize| {
        let along = step as f32 / RINGS as f32;
        let scale = (START + (REACH - START) * along) / REACH;
        Transformation::scale(size(scale, scale)).with_alpha(STRONGEST * (1. - along))
    };

    svg()
        .data(
            br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 486 486"><circle cx="243" cy="243" r="241" fill="#000" fill-opacity=".05" stroke="#000" stroke-width="2.6"/></svg>"##,
        )
        .absolute()
        .inset_0()
        .size(px(REACH))
        .text_color(theme::light().accent)
        .with_timed_transformation(
            TimedTransformation::new(STEP)
                .from(pose(index))
                .to(pose(index + 1)),
        )
}
