use std::rc::Rc;

use gpui::{App, MouseButton, Window, div, prelude::*, px};

use crate::theme;

/// A row of choices where one is always picked.
pub fn segmented<T: Copy + PartialEq + 'static>(
    choices: impl IntoIterator<Item = (T, &'static str)>,
    picked: T,
    on_pick: impl Fn(T, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let theme = theme::light();
    let on_pick = Rc::new(on_pick);

    div()
        .flex_none()
        .flex()
        .p(px(2.))
        .rounded(px(7.))
        .bg(theme.control)
        .text_size(px(12.))
        // Keep a press here from dragging the window.
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .children(choices.into_iter().map(|(value, label)| {
            let on_pick = on_pick.clone();
            div()
                .id(label)
                .h(px(24.))
                .px(px(11.))
                .flex()
                .items_center()
                .rounded(px(5.))
                .map(|choice| {
                    if value == picked {
                        choice.bg(theme.control_picked)
                    } else {
                        choice.text_color(theme.muted)
                    }
                })
                .child(label)
                .on_click(move |_, window, cx| on_pick(value, window, cx))
        }))
}
