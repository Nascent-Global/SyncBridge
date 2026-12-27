use gpui::{Div, Hsla, MouseButton, Role, SharedString, Stateful, Toggled, div, prelude::*, px};

use super::control::{control, painted, ring};
use super::icon;
use crate::theme::Theme;

pub fn button(theme: &Theme, label: &'static str) -> Stateful<Div> {
    let looks = [theme.control, theme.track, theme.control_pressed];
    base(theme, painted(control(label, label), looks)).child(label)
}

/// For the main action on a screen. Use one per screen.
pub fn primary_button(theme: &Theme, label: impl Into<SharedString>) -> Stateful<Div> {
    let label = label.into();
    let looks = [theme.fill, theme.fill_hover, theme.fill_pressed];
    base(theme, painted(control(label.clone(), label.clone()), looks))
        .text_color(theme.on_accent)
        .child(label)
}

/// The same button after it was pressed, while something follows from that. It has the same size,
/// so nothing beside it moves, and it can't be pressed again.
pub fn pressed_button(theme: &Theme, label: &'static str) -> Stateful<Div> {
    let button = div()
        .id(label)
        .role(Role::Button)
        .aria_label(format!("{label}, pressed"))
        .aria_toggled(Toggled::True)
        // Pressing it shouldn't drag the window either.
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation());
    base(theme, button.bg(theme.fill_pressed))
        .opacity(0.6)
        .text_color(theme.on_accent)
        .child(label)
}

/// For what can't be taken back: a cross and red words, on the same fill as an ordinary button.
/// In Material it's the outlined button, with nothing behind its words: red can't be read well
/// enough on a button's fill in every set of colours, and an outline keeps it a button.
pub fn danger_button(theme: &Theme, label: &'static str) -> Stateful<Div> {
    let rest = if theme.is_material() {
        theme.danger_raised
    } else {
        theme.control
    };
    let looks = [rest, theme.danger_hover, theme.danger_pressed];
    base(theme, painted(control(label, label), looks))
        .when(theme.is_material(), |button| {
            button.border_1().border_color(theme.off)
        })
        .gap(px(8.))
        .text_color(theme.danger)
        .child(icon("close", theme.danger).size(px(16.)))
        .child(label)
}

/// A quiet button in the sidebar, on the colour of what can be pressed there. One that can't be
/// pressed right now stays in its place, dimmed, and the keyboard passes it by.
pub fn sidebar_button(theme: &Theme, label: &'static str, can_press: bool) -> Stateful<Div> {
    if !can_press {
        let button = div()
            .id(label)
            .role(Role::Button)
            .aria_label(label)
            // Pressing it shouldn't drag the window either.
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation());
        return base(theme, button.bg(theme.selected))
            .text_color(theme.disabled)
            .child(label);
    }
    let looks = [theme.selected, theme.round_hover, theme.selected_pressed];
    on(
        theme.frame,
        theme,
        base(theme, painted(control(label, label), looks)).child(label),
    )
}

/// The same button on another colour than a pane's, like the frame's, which its ring needs to know.
pub fn on(behind: Hsla, theme: &Theme, button: Stateful<Div>) -> Stateful<Div> {
    button.focus_visible(|button| button.shadow(ring(theme.accent, behind)))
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
        .rounded(px(8.))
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
        .rounded(px(8.))
        .text_size(px(13.))
        .focus_visible(|button| button.shadow(ring(theme.accent, theme.pane)))
}
