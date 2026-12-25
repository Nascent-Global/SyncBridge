use gpui::{Div, MouseButton, Stateful, div, prelude::*, px};

use super::icon;
use crate::theme;

pub fn button(label: &'static str) -> Stateful<Div> {
    let theme = theme::light();
    base(label)
        .bg(theme.control)
        .hover(|button| button.bg(theme.track))
}

/// For the main action on a screen. Use one per screen.
pub fn primary_button(label: &'static str) -> Stateful<Div> {
    let theme = theme::light();
    base(label)
        .bg(theme.accent)
        .text_color(theme.on_accent)
        .hover(|button| button.opacity(0.9))
}

/// A small square button with only an icon from `assets/icons`, for the top of a screen.
pub fn icon_button(name: &'static str) -> Stateful<Div> {
    let theme = theme::light();
    div()
        .id(name)
        .size(px(28.))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(7.))
        .bg(theme.control)
        .hover(|button| button.bg(theme.track))
        .child(icon(name, theme.muted).size(px(16.)))
        // Keep a press on the button from dragging the window.
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
}

fn base(label: &'static str) -> Stateful<Div> {
    div()
        .id(label)
        .h(px(28.))
        .px(px(12.))
        .flex_none()
        .flex()
        .items_center()
        .rounded(px(7.))
        .text_size(px(12.))
        .child(label)
        // Keep a press on the button from dragging the window.
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
}
