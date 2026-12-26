use gpui::{Div, SharedString, Stateful, prelude::*, px};

use super::control::{control, painted, ring};
use super::icon;
use crate::theme::Theme;

pub fn button(theme: &Theme, label: &'static str) -> Stateful<Div> {
    let looks = [theme.control, theme.track, theme.control_pressed];
    base(theme, painted(control(label, label), looks)).child(label)
}

/// For the main action on a screen. Use one per screen.
pub fn primary_button(theme: &Theme, label: &'static str) -> Stateful<Div> {
    let looks = [theme.fill, theme.fill_hover, theme.fill_pressed];
    base(theme, painted(control(label, label), looks))
        .text_color(theme.on_accent)
        .child(label)
}

/// The same button on the frame's colour instead of a pane's.
pub fn on_frame(button: Stateful<Div>, theme: &Theme) -> Stateful<Div> {
    button.focus_visible(|button| button.shadow(ring(theme.accent, theme.frame)))
}

/// A small square button with only an icon from `assets/icons`, for the top of a screen. `name`
/// is for a screen reader.
pub fn icon_button(
    theme: &Theme,
    icon_name: &'static str,
    name: impl Into<SharedString>,
) -> Stateful<Div> {
    let looks = [theme.control, theme.track, theme.control_pressed];
    painted(control(icon_name, name), looks)
        .size(px(28.))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(7.))
        .focus_visible(|button| button.shadow(ring(theme.accent, theme.pane)))
        .child(icon(icon_name, theme.muted).size(px(16.)))
}

fn base(theme: &Theme, button: Stateful<Div>) -> Stateful<Div> {
    button
        .h(px(28.))
        .px(px(12.))
        .flex_none()
        .flex()
        .items_center()
        .rounded(px(7.))
        .text_size(px(12.))
        .focus_visible(|button| button.shadow(ring(theme.accent, theme.pane)))
}
