use gpui::{
    App, Div, FocusHandle, MouseButton, Role, SharedString, Stateful, Toggled, Window, div,
    prelude::*, px,
};

use super::control::{focus_of, ring};
use super::icon;
use super::material::slide_of;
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
        .gap(px(if theme.is_material() { 12. } else { 8. }))
        .text_size(px(if theme.is_material() { 14. } else { 13. }))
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
        .child(toggle(theme, on, name, has_ring, Some(window)))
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
                .child(toggle(theme, on, "out of reach", false, None)),
        )
}

/// Only the switch itself. It answers to the pointer anywhere on the row called `group`. Pressed,
/// its knob gets a little wider.
fn toggle(
    theme: &Theme,
    on: bool,
    group: impl Into<SharedString>,
    has_ring: bool,
    window: Option<&Window>,
) -> gpui::AnyElement {
    let group = group.into();
    if theme.is_material() {
        // One that can't be flipped has nothing to slide for.
        let slid = window.map_or(1., |window| slide_of(&group, on, window));
        return material_toggle(theme, on, group, has_ring, slid).into_any_element();
    }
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
        .into_any_element()
}

/// How far the knob is from the left of its track, and how big it is, when it's `along` the way
/// from off (0) to on (1). Off it's small and at the left, on it's big and at the right, and
/// its middle stays on the track's middle line.
fn knob_at(along: f32) -> (f32, f32) {
    let along = along.clamp(0., 1.);
    (4. + 18. * along, 16. + 8. * along)
}

/// Material's switch: 52 by 32. Off it has a line around it and a small knob. On it's filled
/// with the live colour, and the knob is bigger and has a tick, so on and off aren't told
/// apart by colour alone. `slid` is how far the knob has come since the switch was flipped.
fn material_toggle(
    theme: &Theme,
    on: bool,
    group: SharedString,
    has_ring: bool,
    slid: f32,
) -> impl IntoElement {
    let along = if on { slid } else { 1. - slid };
    let (left, across) = knob_at(along);
    let (track, edge, knob, hovered) = if on {
        (theme.accent, theme.accent, theme.knob_on, theme.on_hover)
    } else {
        (theme.grey, theme.off, theme.off, theme.grey)
    };
    div()
        .id("track")
        .relative()
        .flex_none()
        // The knob is placed from the inside of the track's edge, which is 2 wide.
        .flex()
        .w(px(52.))
        .h(px(32.))
        .rounded_full()
        .border_2()
        .border_color(edge)
        .bg(track)
        .group_hover(group, |track| track.bg(hovered))
        .when(has_ring, |track| {
            track.shadow(ring(theme.accent, theme.pane))
        })
        .child(
            div()
                .id("knob")
                .absolute()
                .left(px(left))
                .top(px((28. - across) / 2.))
                .size(px(across))
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .bg(knob)
                // The tick comes with the bigger knob.
                .when(on && along > 0.5, |knob| {
                    knob.child(icon("check", theme.accent).size(px(14.)))
                }),
        )
}
