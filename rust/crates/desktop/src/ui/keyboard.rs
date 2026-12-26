//! Getting around with the keyboard: Tab goes from one control to the next. Enter and Space press
//! the one it's at, which GPUI does by itself.

use gpui::{App, Context, FocusHandle, Focusable, InteractiveElement, KeyBinding, Window, actions};

actions!(
    syncbridge,
    [
        /// Goes to the next control in the window.
        NextControl,
        /// Goes back to the one before.
        PreviousControl,
    ]
);

pub fn set_tab_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("tab", NextControl, None),
        KeyBinding::new("shift-tab", PreviousControl, None),
    ]);
}

/// Lets Tab go around in the window that has this at its root. `focus` is the window's own: it
/// has the focus while no control has it.
pub fn follow_tab<E: InteractiveElement>(root: E, focus: &FocusHandle) -> E {
    root.track_focus(focus)
        .on_action(|_: &NextControl, window, cx| window.focus_next(cx))
        .on_action(|_: &PreviousControl, window, cx| window.focus_prev(cx))
}

/// Goes to the next control inside `place`, or to the one before. For a question over the window:
/// what's behind it can't be reached.
pub fn stay_inside(place: &FocusHandle, forward: bool, window: &mut Window, cx: &mut App) {
    /// More than there are in any window.
    const MOST: usize = 500;
    for _ in 0..MOST {
        if forward {
            window.focus_next(cx);
        } else {
            window.focus_prev(cx);
        }
        if place.contains_focused(window, cx) {
            return;
        }
    }
}

/// What every window needs once, when it opens. It takes up the computer's look as soon as that
/// changes. The focus starts with the window itself, so no key presses anything before someone
/// went there with Tab, and it comes back when the control that had it is gone.
pub fn follow_window<T: Focusable>(view: &T, window: &mut Window, cx: &mut Context<T>) {
    let focus = view.focus_handle(cx);
    window.focus(&focus, cx);
    cx.on_focus_lost(window, |view, window, cx| {
        let focus = view.focus_handle(cx);
        window.focus(&focus, cx);
    })
    .detach();
    cx.observe_window_appearance(window, |_, window, _| window.refresh())
        .detach();
}
