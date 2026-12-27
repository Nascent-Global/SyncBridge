//! The two small windows, for when the big one would be too much: a bubble under the menu bar
//! icon when the phone sends a file, and a window for files handed in from outside the app. And
//! one that's smaller still: the spot around the pointer, while the phone shows slides.
//!
//! Like the app itself, both live outside their windows (see `background.rs`). They show files
//! that the Files screen keeps, and tell it what to do with them.

mod bubble;
mod panel;
mod sending;
mod spot;

use gpui::{AnyWindowHandle, App, Div, Hsla, Stateful, div, prelude::*, px};
use syncbridge_core::{Status, Transfer, format};

use crate::screens::file_art;
use crate::theme::{Theme, role};
use crate::ui::{Shape, artwork, progress_line, shaped};

pub use bubble::{About, Bubble, Hint};
pub use panel::{Asked, OpenedBy, Panel, PanelPlace};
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
    // In Material the file's kind is in a soft square, and the line that fills is the thick
    // one. Both keep the room the row has always had, because these windows are as tall as
    // what's measured to be in them.
    let (kind, above_line) = match theme.material {
        Some(roles) => {
            let drawn = role(roles.on_secondary_container);
            let kind = shaped(Shape::Cookie4, ROW, theme.control).child(artwork(
                file_art(file),
                20.,
                drawn,
            ));
            (kind.into_any_element(), 2.)
        }
        None => (
            artwork(file_art(file), 30., theme.accent).into_any_element(),
            6.,
        ),
    };
    div()
        .flex_none()
        .flex()
        .items_center()
        .gap(px(12.))
        .child(kind)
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
                .children(
                    progress.map(|progress| progress_line(theme, progress).mt(px(above_line))),
                ),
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

/// Whether a mouse button is down right now, anywhere on the screen.
#[cfg(target_os = "macos")]
fn mouse_is_down() -> bool {
    // SAFETY: a class property that takes nothing and returns a number with a bit for each
    // button that's down.
    let down: usize = unsafe { objc2::msg_send![objc2::class!(NSEvent), pressedMouseButtons] };
    down != 0
}

/// On Windows the panel opens from the icon too, and asks the same.
#[cfg(windows)]
fn mouse_is_down() -> bool {
    crate::windows::flyout::mouse_is_down()
}

/// Nothing hangs from an icon on Linux, so nobody asks.
#[cfg(not(any(target_os = "macos", windows)))]
fn mouse_is_down() -> bool {
    false
}

/// Whether the pointer is over the app's window that's this wide: the bubble or the panel, of
/// which there's one at a time.
#[cfg(target_os = "macos")]
fn pointer_is_over(width: f32) -> bool {
    use objc2_foundation::{NSPoint, NSRect};

    // SAFETY: a class property that takes nothing and returns a place.
    let at: NSPoint = unsafe { objc2::msg_send![objc2::class!(NSEvent), mouseLocation] };
    let is_over = std::cell::Cell::new(false);
    with_native_windows(
        |window| is_wide(window, width),
        |window| {
            // SAFETY: a window's `frame` takes nothing and returns a rectangle.
            let frame: NSRect = unsafe { objc2::msg_send![window, frame] };
            let window = (
                frame.origin.x,
                frame.origin.y,
                frame.size.width,
                frame.size.height,
            );
            is_over.set(is_over.get() || is_inside(window, (at.x, at.y)));
        },
    );
    is_over.get()
}

#[cfg(windows)]
fn pointer_is_over(width: f32) -> bool {
    crate::windows::flyout::pointer_is_over(width)
}

#[cfg(not(any(target_os = "macos", windows)))]
fn pointer_is_over(_: f32) -> bool {
    false
}

/// Whether a place is inside a rectangle, given as its corner, its width and its height.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn is_inside((left, bottom, width, height): (f64, f64, f64, f64), (x, y): (f64, f64)) -> bool {
    (left..left + width).contains(&x) && (bottom..bottom + height).contains(&y)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knows_whether_the_pointer_is_over_a_window() {
        // A window 320 wide and 400 high, with its bottom left corner at 100, 500.
        let window = (100., 500., 320., 400.);
        assert!(is_inside(window, (100., 500.)));
        assert!(is_inside(window, (260., 700.)));
        assert!(!is_inside(window, (420., 700.)));
        assert!(!is_inside(window, (260., 900.)));
        assert!(!is_inside(window, (99., 700.)));
        assert!(!is_inside(window, (260., 499.)));
    }

    /// Whether AppKit has these, and returns what's written above. Nothing is called.
    #[cfg(target_os = "macos")]
    #[test]
    fn appkit_says_where_the_mouse_is() {
        use objc2::runtime::AnyClass;
        use objc2::sel;
        use objc2_foundation::NSPoint;

        let events = AnyClass::get(c"NSEvent").unwrap().metaclass();
        let down = sel!(pressedMouseButtons);
        events.verify_sel::<(), usize>(down).unwrap();
        events
            .verify_sel::<(), NSPoint>(sel!(mouseLocation))
            .unwrap();
        // Nobody holds a mouse button down during a test.
        assert!(!mouse_is_down());
    }
}
