//! The bar on top of the big window on Windows, as round 13 draws it: the app's own colour runs up
//! into it, with the app's mark and name at the left, where Windows puts them, and the three
//! buttons at the right. Elsewhere the system draws the top of the window, and there's no bar.
//!
//! Windows does the work: each part only says what it is, and Windows then drags the window by
//! the bar, closes it, makes it small or big, and offers its own ways to arrange windows. None of
//! this was ever seen on Windows.

use gpui::{Div, Pixels, Size, Stateful, Window, WindowControlArea, div, prelude::*, px, svg};

use crate::theme::Theme;

/// How tall the bar is. Windows' own is 32.
pub const HEIGHT: f32 = if cfg!(windows) { 32. } else { 0. };
/// How wide Windows makes each of its three buttons.
const BUTTON: f32 = 46.;

/// How much room the window has under its bar.
pub fn room(window: &Window) -> Size<Pixels> {
    under_bar(window.viewport_size())
}

fn under_bar(mut window: Size<Pixels>) -> Size<Pixels> {
    window.height = (window.height - px(HEIGHT)).max(px(0.));
    window
}

/// The bar, where the app draws it itself.
pub fn title_bar(theme: &Theme, window: &Window) -> Option<Div> {
    cfg!(windows).then(|| bar(theme, window.is_maximized()))
}

fn bar(theme: &Theme, is_maximized: bool) -> Div {
    let mark = div()
        .flex_none()
        .size(px(16.))
        .rounded(px(4.))
        .bg(theme.fill)
        .flex()
        .items_center()
        .justify_center()
        .child(drawing("mark", 11.).text_color(theme.on_accent));
    let (to_size, its_drawing) = if is_maximized {
        ("Restore", "restore")
    } else {
        ("Maximize", "maximize")
    };
    div()
        .flex_none()
        .w_full()
        .h(px(HEIGHT))
        .flex()
        .text_color(theme.text)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .h_full()
                .pl(px(12.))
                .flex()
                .items_center()
                .gap(px(8.))
                .text_size(px(12.))
                .line_height(px(16.))
                // The window is moved by this part, and a double click makes it big.
                .window_control_area(WindowControlArea::Drag)
                .child(mark)
                .child("SyncBridge"),
        )
        .child(window_button(
            theme,
            "Minimize",
            "minimize",
            WindowControlArea::Min,
        ))
        .child(window_button(
            theme,
            to_size,
            its_drawing,
            WindowControlArea::Max,
        ))
        .child(window_button(
            theme,
            "Close",
            "close",
            WindowControlArea::Close,
        ))
}

/// One of the three buttons. It listens for nothing itself: a press that nobody takes is what
/// Windows acts on.
fn window_button(
    theme: &Theme,
    name: &'static str,
    its_drawing: &'static str,
    area: WindowControlArea,
) -> Stateful<Div> {
    let (hovered, pressed) = (theme.hover, theme.selected_pressed);
    div()
        .id(name)
        .role(gpui::Role::Button)
        .aria_label(name)
        .flex_none()
        .w(px(BUTTON))
        .h_full()
        .flex()
        .items_center()
        .justify_center()
        .hover(move |button| button.bg(hovered))
        .active(move |button| button.bg(pressed))
        .window_control_area(area)
        .child(drawing(its_drawing, 10.).text_color(theme.text))
}

/// One of the drawings for this bar, from `assets/windows`.
fn drawing(name: &str, size: f32) -> gpui::Svg {
    svg()
        .path(format!("windows/{name}.svg"))
        .size(px(size))
        .flex_none()
}

#[cfg(test)]
mod tests {
    use gpui::size;

    use super::*;

    #[test]
    fn the_bar_takes_its_height_from_the_window() {
        let window = size(px(900.), px(680.));
        assert_eq!(under_bar(window), size(px(900.), px(680. - HEIGHT)));
        // Only Windows has it.
        assert_eq!(HEIGHT == 0., !cfg!(windows));
        // A window that's smaller than its bar has no room, and not less than none.
        assert_eq!(under_bar(size(px(10.), px(0.))).height, px(0.));
    }

    #[test]
    fn every_drawing_of_the_bar_is_built_in() {
        use gpui::AssetSource;

        for name in ["mark", "minimize", "maximize", "restore", "close"] {
            let path = format!("windows/{name}.svg");
            let file = crate::assets::Assets.load(&path).unwrap();
            assert!(
                file.is_some_and(|file| file.starts_with(b"<svg ")),
                "{path}"
            );
        }
    }
}
