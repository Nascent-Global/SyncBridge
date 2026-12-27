//! The two small windows, for when the big one would be too much: a bubble under the menu bar
//! icon when the phone sends a file, and a window for files handed in from outside the app. And
//! one that's smaller still: the spot around the pointer, while the phone shows slides.
//!
//! Like the app itself, both live outside their windows (see `background.rs`). They show files
//! that the Files screen keeps, and tell it what to do with them.

mod bubble;
mod sending;
mod spot;

use gpui::{AnyWindowHandle, App, Div, Hsla, Stateful, div, prelude::*, px};
use syncbridge_core::{Status, Transfer, format};

use crate::screens::file_art;
use crate::theme::Theme;
use crate::ui::{artwork, progress_line};

pub use bubble::{About, Bubble};
pub use sending::Sending;
pub use spot::Spot;

/// How tall a file is in a small window, and how tall with a line that fills up under it.
const ROW: f32 = 36.;
const ROW_WITH_LINE: f32 = 46.;

/// One file: its drawing, its name on up to so many lines, and a line about it. With `progress`, from 0 to 1, a thin
/// line under that fills up. Whatever is added to it goes at its right end.
fn file_row(
    theme: &Theme,
    file: &Transfer,
    name_lines: usize,
    detail: Div,
    progress: Option<f32>,
) -> Div {
    let name = div().text_size(px(14.)).child(file.name.clone());
    let name = if name_lines > 1 {
        name.line_clamp(name_lines).text_ellipsis()
    } else {
        name.truncate()
    };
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
                .child(name)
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

/// Does something with the system's own window for each window of the app that `is_it` picks.
#[cfg(target_os = "macos")]
fn with_native_windows(
    is_it: impl Fn(&objc2::runtime::AnyObject) -> bool,
    act: impl Fn(&objc2::runtime::AnyObject),
) {
    use objc2::runtime::AnyObject;

    // SAFETY: `sharedApplication`, `windows` and `count` take nothing. `objectAtIndex:` gets an
    // index below `count`. What isn't there is skipped.
    unsafe {
        let app: *mut AnyObject = objc2::msg_send![objc2::class!(NSApplication), sharedApplication];
        let windows: *mut AnyObject = objc2::msg_send![app, windows];
        if windows.is_null() {
            return;
        }
        let count: usize = objc2::msg_send![windows, count];
        for index in 0..count {
            let window: *mut AnyObject = objc2::msg_send![windows, objectAtIndex: index];
            if let Some(window) = window.as_ref().filter(|window| is_it(window)) {
                act(window);
            }
        }
    }
}

/// The one that's this wide. Only the small windows can be told apart like that.
#[cfg(target_os = "macos")]
fn is_wide(window: &objc2::runtime::AnyObject, width: f32) -> bool {
    // SAFETY: a window's `frame` takes nothing and returns a rectangle.
    let frame: objc2_foundation::NSRect = unsafe { objc2::msg_send![window, frame] };
    (frame.size.width - f64::from(width)).abs() < 0.5
}

/// Puts a window in front of those of other apps without giving it the keyboard.
#[cfg(target_os = "macos")]
fn put_in_front(window: &objc2::runtime::AnyObject) {
    // SAFETY: `orderFrontRegardless` takes nothing and returns nothing.
    let _: () = unsafe { objc2::msg_send![window, orderFrontRegardless] };
}

/// The same for the big window, by its title. Not while the app is busy, because the system may
/// answer right away.
pub fn raise_window_called(title: &str) {
    #[cfg(target_os = "macos")]
    with_native_windows(
        |window| {
            use objc2::rc::Retained;
            use objc2_foundation::NSString;
            // SAFETY: a window's `title` takes nothing and returns a string.
            let name: Retained<NSString> = unsafe { objc2::msg_send![window, title] };
            name.to_string() == title
        },
        put_in_front,
    );
    #[cfg(not(target_os = "macos"))]
    let _ = title;
}
