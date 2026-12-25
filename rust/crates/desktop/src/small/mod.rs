//! The two small windows, for when the big one would be too much: a bubble under the menu bar
//! icon when the phone sends a file, and a window for files handed in from outside the app.
//!
//! Like the app itself, both live outside their windows (see `background.rs`). They show files
//! that the Files screen keeps, and tell it what to do with them.

mod bubble;
mod sending;

use gpui::{AnyWindowHandle, App, Div, Stateful, div, prelude::*, px};
use syncbridge_core::{Status, Transfer, format};

use crate::screens::file_art;
use crate::theme;
use crate::ui::{artwork, progress_line};

pub use bubble::Bubble;
pub use sending::Sending;

/// How tall a file is in a small window, and how tall with a line that fills up under it.
const ROW: f32 = 36.;
const ROW_WITH_LINE: f32 = 46.;

/// One file: its drawing, its name and a line about it. With `progress`, from 0 to 1, a thin
/// line under that fills up. Whatever is added to it goes at its right end.
fn file_row(file: &Transfer, detail: String, progress: Option<f32>) -> Div {
    let theme = theme::light();

    div()
        .flex_none()
        .flex()
        .items_center()
        .gap(px(12.))
        .child(artwork(file_art(file), 30., theme.accent))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .line_height(px(18.))
                .child(div().truncate().text_size(px(14.)).child(file.name.clone()))
                .child(
                    div()
                        .truncate()
                        .text_size(px(12.))
                        .text_color(theme.muted)
                        .child(detail),
                )
                .children(progress.map(|progress| progress_line(progress).mt(px(6.)))),
        )
}

/// How far a file has come, like "2.4 MB of 3.8 MB". `None` unless it's moving.
fn how_far(file: &Transfer) -> Option<String> {
    let Status::Active { bytes_done, .. } = file.status else {
        return None;
    };
    let (done, all) = (format::size(bytes_done), format::size(file.size));
    Some(format!("{done} of {all}"))
}

/// A button that shares the width with its neighbours, a little taller than in the big window.
fn wide(button: Stateful<Div>) -> Stateful<Div> {
    button
        .flex_1()
        .h(px(32.))
        .justify_center()
        .text_size(px(13.))
}

/// Closes a window a moment later, because it may be busy with the click that asked for this.
fn close(window: AnyWindowHandle, cx: &mut App) {
    cx.defer(move |cx| {
        let _ = window.update(cx, |_, window, _| window.remove_window());
    });
}
