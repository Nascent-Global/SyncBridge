use gpui::{
    App, Div, FocusHandle, MouseButton, Role, SharedString, Stateful, Toggled, Window, div,
    prelude::*, px,
};

use super::control::{focus_of, ring};
use crate::theme::Theme;

/// An on/off switch with its label. Clicking either one works. `set` is as in `switch_in`.
pub fn switch(
    theme: &Theme,
    label: &'static str,
    on: bool,
    window: &mut Window,
    cx: &mut App,
    set: impl Fn(&bool, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let focus = focus_of(label, window, cx);
    let row = div()
        .flex_none()
        .flex()
        .items_center()
        .gap(px(8.))
        .text_size(px(13.))
        .text_color(theme.muted)
        .child(label);
    switch_in(theme, row, label, on, &focus, window, set)
}

/// Turns `row`, which has words of its own, into a switch by that `name`. The switch itself goes
/// at its end, and `focus` is the row's.
///
/// `set` gets the opposite of `on`, the value that's drawn, so a click always changes what someone
/// sees. `on` has to be the choice itself, and nothing that also depends on the system: a switch
/// that's drawn off while the choice is on could never be switched off.
pub fn switch_in(
    theme: &Theme,
    row: Div,
    name: impl Into<SharedString>,
    on: bool,
    focus: &FocusHandle,
    window: &Window,
    set: impl Fn(&bool, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let name = name.into();
    // The ring goes around the switch, though the whole row can be pressed.
    let has_ring = focus.is_focused(window) && window.last_input_was_keyboard();
    row.id(name.clone())
        .group(name.clone())
        .role(Role::Switch)
        .aria_label(name.clone())
        .aria_toggled(Toggled::from(on))
        .track_focus(&focus.clone().tab_index(0).tab_stop(true))
        .cursor_pointer()
        .child(toggle(theme, on, name, has_ring))
        // Keep a press here from dragging the window.
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_click(move |_, window, cx| set(&!on, window, cx))
}

/// The same row with a switch that can't be flipped right now. The keyboard passes it by.
pub fn switch_out_of_reach(
    theme: &Theme,
    row: Div,
    name: impl Into<SharedString>,
    on: bool,
) -> Stateful<Div> {
    let name = name.into();
    row.id(name.clone())
        .role(Role::Switch)
        .aria_label(name)
        .aria_toggled(Toggled::from(on))
        .child(
            div()
                .opacity(0.45)
                .child(toggle(theme, on, "out of reach", false)),
        )
}

/// Only the switch itself. It answers to the pointer anywhere on the row called `group`. Pressed,
/// its knob gets a little wider.
fn toggle(
    theme: &Theme,
    on: bool,
    group: impl Into<SharedString>,
    has_ring: bool,
) -> impl IntoElement {
    let group = group.into();
    let (rest, hovered) = if on {
        (theme.accent, theme.on_hover)
    } else {
        (theme.off, theme.off_hover)
    };

    div()
        .id("track")
        .flex_none()
        .w(px(30.))
        .h(px(18.))
        .p(px(2.))
        .flex()
        .rounded_full()
        .bg(rest)
        .group_hover(group.clone(), |track| track.bg(hovered))
        .when(has_ring, |track| {
            track.shadow(ring(theme.accent, theme.pane))
        })
        .when(on, |track| track.justify_end())
        .child(
            div()
                .id("knob")
                .w(px(14.))
                .h(px(14.))
                .rounded_full()
                .bg(if on { theme.knob_on } else { theme.knob })
                .group_active(group, |knob| knob.w(px(17.))),
        )
}
