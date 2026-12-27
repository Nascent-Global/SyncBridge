use gpui::{Div, Hsla, MouseButton, Role, SharedString, Stateful, Toggled, div, prelude::*, px};

use super::control::{control, painted, ring};
use super::icon;
use super::material::Type;
use crate::theme::{HOVERED, PRESSED, Theme, role};

/// The ordinary button, for the other thing to do. In Material that's the tonal one.
pub fn button(theme: &Theme, label: &'static str) -> Stateful<Div> {
    let looks = [theme.control, theme.track, theme.control_pressed];
    let button = base(theme, painted(control(label, label), looks)).child(label);
    match theme.material {
        Some(roles) => button.text_color(role(roles.on_secondary_container)),
        None => button,
    }
}

/// The ordinary button with a small drawing in front of its words. Classic's buttons have
/// none, and there it's the ordinary one.
pub fn button_with_icon(
    theme: &Theme,
    icon_name: &'static str,
    label: &'static str,
) -> Stateful<Div> {
    let Some(roles) = theme.material else {
        return button(theme, label);
    };
    let ink = role(roles.on_secondary_container);
    let looks = [theme.control, theme.track, theme.control_pressed];
    base(theme, painted(control(label, label), looks))
        .text_color(ink)
        .child(icon(icon_name, ink).size(px(18.)))
        .child(label)
}

/// The main button with a small drawing in front of its words. Classic's buttons have none,
/// and there it's the main button as it is.
pub fn primary_button_with_icon(
    theme: &Theme,
    icon_name: &'static str,
    label: &'static str,
) -> Stateful<Div> {
    if !theme.is_material() {
        return primary_button(theme, label);
    }
    let looks = [theme.fill, theme.fill_hover, theme.fill_pressed];
    base(theme, painted(control(label, label), looks))
        .text_color(theme.on_accent)
        .child(icon(icon_name, theme.on_accent).size(px(18.)))
        .child(label)
}

/// The quietest: only its words, in the live colour. In Classic it's the ordinary button.
pub fn text_button(theme: &Theme, label: &'static str) -> Stateful<Div> {
    if !theme.is_material() {
        return button(theme, label);
    }
    words_only(theme, label).px(px(12.))
}

fn words_only(theme: &Theme, label: &'static str) -> Stateful<Div> {
    let tint = |by: f32| theme.accent.opacity(by);
    let looks = [gpui::transparent_black(), tint(HOVERED), tint(PRESSED)];
    base(theme, painted(control(label, label), looks))
        .text_color(theme.accent)
        .child(label)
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
    if theme.is_material() {
        // Material's plain icon button: 40 across and round, with nothing behind the icon
        // until the pointer comes.
        let tint = |by: f32| theme.muted.opacity(by);
        let looks = [gpui::transparent_black(), tint(HOVERED), tint(PRESSED)];
        return painted(control(icon_name, name), looks)
            .size(px(40.))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .rounded_full()
            .focus_visible(|button| button.shadow(ring(theme.accent, theme.pane)))
            .child(icon(icon_name, theme.muted).size(px(22.)));
    }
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
    if theme.is_material() {
        // 40 high and fully round, with its words in the size Material has for a label.
        return Type::LabelLarge
            .on(button)
            .h(px(40.))
            .px(px(16.))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .gap(px(8.))
            .rounded_full()
            .whitespace_nowrap()
            .focus_visible(|button| button.shadow(ring(theme.accent, theme.pane)));
    }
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
