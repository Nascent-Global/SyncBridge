//! The two small windows, for when the big one would be too much: a bubble under the menu bar
//! icon when the phone sends a file, and a window for files handed in from outside the app.
//!
//! Like the app itself, both live outside their windows (see `background.rs`). They show files
//! that the Files screen keeps, and tell it what to do with them.

mod bubble;
mod sending;

use gpui::{AnyWindowHandle, App, Div, Hsla, Stateful, div, prelude::*, px};
use syncbridge_core::{Status, Transfer, format};

use crate::screens::file_art;
use crate::theme::Theme;
use crate::ui::{artwork, progress_line};

pub use bubble::Bubble;
pub use sending::Sending;

/// How tall a file is in a small window, and how tall with a line that fills up under it.
const ROW: f32 = 36.;
const ROW_WITH_LINE: f32 = 46.;

/// One file: its drawing, its name and a line about it. With `progress`, from 0 to 1, a thin
/// line under that fills up. Whatever is added to it goes at its right end.
fn file_row(theme: &Theme, file: &Transfer, detail: Div, progress: Option<f32>) -> Div {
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
                    detail
                        .text_size(px(12.))
                        .text_color(detail_color(theme, file)),
                )
                .children(progress.map(|progress| progress_line(theme, progress).mt(px(6.)))),
        )
}

/// Why a file failed is in red, as on the phone.
fn detail_color(theme: &Theme, file: &Transfer) -> Hsla {
    match file.status {
        Status::Failed { .. } => theme.danger,
        _ => theme.muted,
    }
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

/// Does something with the system's own window for a small one, which is this wide. No other window
/// of the app is.
#[cfg(target_os = "macos")]
fn with_native_window(width: f32, act: impl Fn(&objc2::runtime::AnyObject)) {
    use objc2::runtime::AnyObject;
    use objc2_foundation::NSRect;

    // SAFETY: `sharedApplication`, `windows` and `count` take nothing. `objectAtIndex:` gets an
    // index below `count`. `frame` returns a rectangle. What isn't there is skipped.
    unsafe {
        let app: *mut AnyObject = objc2::msg_send![objc2::class!(NSApplication), sharedApplication];
        let windows: *mut AnyObject = objc2::msg_send![app, windows];
        if windows.is_null() {
            return;
        }
        let count: usize = objc2::msg_send![windows, count];
        for index in 0..count {
            let window: *mut AnyObject = objc2::msg_send![windows, objectAtIndex: index];
            let Some(window) = window.as_ref() else {
                continue;
            };
            let frame: NSRect = objc2::msg_send![window, frame];
            if (frame.size.width - f64::from(width)).abs() < 0.5 {
                act(window);
            }
        }
    }
}
