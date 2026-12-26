//! The signal: rings that spread out from the QR code.
//!
//! Each ring grows exactly until where the next one started, and then starts over. That looks like
//! rings that keep going, without a visible restart. The window moves them by itself, in steps
//! smaller than a pixel, so nothing else has to be drawn again.

use std::time::Duration;

use gpui::{Hsla, TimedTransformation, Transformation, div, prelude::*, px, size, svg};

use crate::theme::Theme;

/// How wide the signal gets.
pub const REACH: f32 = 486.;
/// Hidden behind the card, so new rings appear from under it.
const START: f32 = super::CARD - 6.;
const RINGS: usize = 3;
/// How long a ring takes to become the next one.
const STEP: Duration = Duration::from_millis(1700);
const STRONGEST: f32 = 0.8;

/// While nothing is being looked for, the rings stay where they are.
pub fn radar(theme: &Theme, is_looking: bool) -> impl IntoElement + use<> {
    let color = theme.accent;

    div()
        .relative()
        .flex_none()
        .size(px(REACH))
        .children((0..RINGS).map(|index| ring(index, color, is_looking)))
}

fn ring(index: usize, color: Hsla, is_looking: bool) -> impl IntoElement {
    let pose = |step: usize| {
        let along = step as f32 / RINGS as f32;
        let scale = (START + (REACH - START) * along) / REACH;
        Transformation::scale(size(scale, scale)).with_alpha(STRONGEST * (1. - along))
    };

    let ring = svg()
        .data(
            br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 486 486"><circle cx="243" cy="243" r="241" fill="#000" fill-opacity=".05" stroke="#000" stroke-width="2.6"/></svg>"##,
        )
        .absolute()
        .inset_0()
        .size(px(REACH))
        .text_color(color);
    if is_looking {
        let step = TimedTransformation::new(STEP);
        ring.with_timed_transformation(step.from(pose(index)).to(pose(index + 1)))
    } else {
        ring.with_transformation(pose(index))
    }
}
