use gpui::{Div, MouseButton, div, prelude::*};

/// An area that moves the window when dragged, standing in for the macOS title bar.
/// Linux windows get a real title bar, so there it's a plain `div`.
pub fn window_drag_area() -> Div {
    div().when(cfg!(target_os = "macos"), |area| {
        area.on_mouse_down(MouseButton::Left, |event, window, _| {
            if event.click_count == 2 {
                window.titlebar_double_click();
            } else {
                window.start_window_move();
            }
        })
    })
}
