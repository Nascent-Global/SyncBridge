//! What everything that can be pressed has in common, and the looks of the smaller things.
//! The keyboard reaches each of them and shows where it is, a screen reader knows them by name,
//! and the pointer turns into a hand.

use gpui::{App, Div, Window};
use gpui::{
    BoxShadow, ElementId, FocusHandle, Hsla, MouseButton, Role, ScrollHandle, SharedString,
    Stateful, div, prelude::*, px,
};

use super::icon;
use crate::theme::{self, Theme};

/// Something to press, called `name`. It has no look yet, not even the ring for the keyboard.
/// Only the keyboard moves the focus, so Enter never presses what was last clicked.
pub fn control(id: impl Into<ElementId>, name: impl Into<SharedString>) -> Stateful<Div> {
    div()
        .id(id)
        .role(Role::Button)
        .aria_label(name)
        .tab_index(0)
        .cursor_pointer()
        // Keep a press here from dragging the window, or from pressing what's behind it.
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
}

/// The ring for the keyboard, with some air between it and the control. `behind` is the colour
/// around the control.
pub fn ring(color: Hsla, behind: Hsla) -> Vec<BoxShadow> {
    let wide = |color, by| BoxShadow::new(px(0.), px(0.), color).spread_radius(px(by));
    // The one in front comes last.
    vec![wide(color, 4.), wide(behind, 2.)]
}

/// The ring for what has no room around it: inside its edge.
pub fn ring_inside(color: Hsla) -> Vec<BoxShadow> {
    let line = BoxShadow::new(px(0.), px(0.), color);
    vec![line.spread_radius(px(2.)).inset()]
}

/// The colours of something at rest, under the pointer, and while it's pressed.
pub(super) fn painted(
    control: Stateful<Div>,
    [rest, hovered, pressed]: [Hsla; 3],
) -> Stateful<Div> {
    control
        .bg(rest)
        .hover(|control| control.bg(hovered))
        .active(|control| control.bg(pressed))
}

/// A small word to press, in the colour of what it's about.
pub fn link(id: &'static str, label: &'static str, color: Hsla) -> Stateful<Div> {
    let [hovered, pressed] = theme::tints();
    control(id, label)
        .flex_none()
        .px(px(9.))
        .py(px(3.))
        .rounded_full()
        .text_size(px(12.))
        .text_color(color)
        .hover(|link| link.bg(color.opacity(hovered)))
        .active(|link| link.bg(color.opacity(pressed)))
        .focus_visible(|link| link.shadow(ring_inside(color)))
        .child(label)
}

/// A small round button for the end of a file's row. Only its icon shows until the pointer comes.
pub fn row_button(
    id: impl Into<ElementId>,
    icon_name: &str,
    name: impl Into<SharedString>,
    color: Hsla,
) -> Stateful<Div> {
    let [hovered, pressed] = theme::tints();
    control(id, name)
        .flex_none()
        .size(px(26.))
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .hover(|button| button.bg(color.opacity(hovered)))
        .active(|button| button.bg(color.opacity(pressed)))
        .focus_visible(|button| button.shadow(ring_inside(color)))
        .child(icon(icon_name, color).size(px(14.)))
}

/// The round button on a card. One that can't be pressed loses its violet, and the keyboard
/// passes it by.
pub fn round_button(
    theme: &Theme,
    id: impl Into<ElementId>,
    icon_name: &str,
    name: impl Into<SharedString>,
    card: Hsla,
    can_press: bool,
) -> Stateful<Div> {
    let button = |button: Stateful<Div>| {
        button
            .flex_none()
            .size(px(32.))
            .flex()
            .items_center()
            .justify_center()
            .rounded_full()
    };
    if !can_press {
        return button(div().id(id).role(Role::Button).aria_label(name))
            .bg(theme.round)
            .child(icon(icon_name, theme.disabled).size(px(16.)));
    }
    painted(button(control(id, name)), on_a_card(theme))
        .focus_visible(|button| button.shadow(ring(theme.accent, card)))
        .child(icon(icon_name, theme.accent).size(px(16.)))
}

/// The same button with a word in it.
pub fn round_word(
    theme: &Theme,
    id: impl Into<ElementId>,
    label: &'static str,
    card: Hsla,
) -> Stateful<Div> {
    worded(painted(control(id, label), on_a_card(theme)), label)
        .text_color(theme.accent)
        .focus_visible(|button| button.shadow(ring(theme.accent, card)))
}

/// The same on this computer's darker card, where violet words are too faint in the dark: these
/// have the colour of a quiet button's words. One that can't be pressed is dimmed, and the
/// keyboard passes it by.
pub fn round_word_plain(
    theme: &Theme,
    id: impl Into<ElementId>,
    label: &'static str,
    card: Hsla,
    can_press: bool,
) -> Stateful<Div> {
    if !can_press {
        let button = div().id(id).role(Role::Button).aria_label(label);
        return worded(button, label)
            .bg(theme.round)
            .text_color(theme.disabled);
    }
    worded(painted(control(id, label), on_a_card(theme)), label)
        .text_color(theme.text)
        .focus_visible(|button| button.shadow(ring(theme.accent, card)))
}

fn worded(button: Stateful<Div>, label: &'static str) -> Stateful<Div> {
    button
        .flex_none()
        .h(px(32.))
        .px(px(13.))
        .flex()
        .items_center()
        .rounded_full()
        .text_size(px(12.))
        .whitespace_nowrap()
        .child(label)
}

fn on_a_card(theme: &Theme) -> [Hsla; 3] {
    [theme.round, theme.round_hover, theme.selected_pressed]
}

/// Where the keyboard is, for whatever has to know that while it's being drawn. `id` is anything
/// that no other control on the same screen uses. It's the same handle for as long as it's drawn.
pub fn focus_of(id: impl Into<ElementId>, window: &mut Window, cx: &mut App) -> FocusHandle {
    let focus = window.use_keyed_state(id, cx, |_, cx| cx.focus_handle());
    focus.read(cx).clone()
}

/// A list that scrolls along when the keyboard goes to something in it that's out of sight.
#[derive(Default)]
pub struct Follows {
    pub scroll: ScrollHandle,
    /// Which one it last scrolled to. Once is enough, or the list couldn't be scrolled away.
    row: Option<usize>,
}

impl Follows {
    /// `row` is the child of the list that has the focus, if one has it.
    pub fn keep_in_sight(&mut self, row: Option<usize>, window: &Window) {
        let row = row.filter(|_| window.last_input_was_keyboard());
        if let Some(row) = row.filter(|row| self.row != Some(*row)) {
            self.scroll.scroll_to_item(row);
        }
        self.row = row;
    }
}
