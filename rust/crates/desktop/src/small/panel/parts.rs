//! The four parts of the panel: Files, Clipboard, Alerts and Remote. Each is its screen's own
//! list, made by the screen for this narrower place (`ForPanel`), so a row here can do what it
//! does in the window: every file with stop, "Try again" and "Show", every card with its
//! picture and its buttons, every notification with its cross, and the lines about what this
//! computer allows. On top of each is what its screen has on top: the frame to drop files on,
//! or its switch, and "Clear".
//!
//! A part is always as tall as the others. Its list scrolls inside it and follows the keyboard,
//! and with nothing to list it says what the window's empty screen says.

use gpui::{AnyElement, App, Context, Div, Stateful, Window, div, prelude::*, px};

use super::{PART, Panel, Part, switch_line};
use crate::background;
use crate::screens::{ALERTS_SWITCH, ForPanel, control_line, permission_line, screen_with_pointer};
use crate::theme::Theme;
use crate::ui::{RowKind, button, icon_button, in_groups, on, primary_button};

/// The room for what's in a part, under the room above it.
const INSIDE: f32 = PART - 12.;
/// The frame to drop files on, the line with a switch, and the room between that and the list.
/// In Material both are taller: its buttons are, and "Clear" is one there.
const FRAME: f32 = 48.;
const SWITCH: f32 = 32.;
const FRAME_IN_MATERIAL: f32 = 56.;
const SWITCH_IN_MATERIAL: f32 = 40.;
const GAP: f32 = 8.;
/// This computer's screen in Remote, and the pointer in it.
const SCREEN: f32 = 132.;
const POINTER: f32 = 20.;
/// "Stop the remote", with the room above it.
const STOP: f32 = 4. + 32.;

/// How tall the line with a part's switch is: as tall as "Clear" beside it.
fn switch_tall(theme: &Theme) -> f32 {
    if theme.is_material() {
        SWITCH_IN_MATERIAL
    } else {
        SWITCH
    }
}

/// How tall the list of a part is under what's on top of it, which is this tall.
fn list_under(top: f32) -> f32 {
    INSIDE - top - GAP
}

impl Panel {
    pub(super) fn chosen_part(
        &mut self,
        theme: &'static Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let part = match self.part {
            Part::Files => self.files_part(theme, window, cx),
            Part::Clipboard => self.clipboard_part(theme, window, cx),
            Part::Alerts => self.alerts_part(theme, window, cx),
            Part::Remote => self.remote_part(theme, window, cx),
        };
        part.flex_none()
            .h(px(PART))
            .pt(px(12.))
            .flex()
            .flex_col()
            .overflow_hidden()
    }

    /// What's on top of a part with "Clear" beside it, while there's something to clear, and the
    /// part's list under that.
    fn part(
        &mut self,
        theme: &Theme,
        (top, tall): (Stateful<Div>, f32),
        list: ForPanel,
        clear: impl Fn(&mut Panel, &mut Context<Panel>) + 'static,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let name = self.part.screen().title();
        let clear = list.can_clear.then(|| {
            // In Material "Clear" is a word, as on the screens.
            let button = if theme.is_material() {
                on(theme.raised, theme, button(theme, "Clear"))
            } else {
                icon_button(theme, "trash", "Clear")
            };
            button.on_click(cx.listener(move |this, _, _, cx| clear(this, cx)))
        });
        let rows = self
            .scrolling(name, list.rows, list.focused, list_under(tall), window)
            .mt(px(GAP))
            .gap(px(GAP));
        div()
            .child(
                div()
                    .flex_none()
                    // As tall with "Clear" as without it, so the list never moves.
                    .h(px(tall))
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(top.flex_1())
                    .children(clear),
            )
            .child(rows)
    }

    /// A frame to drop onto, "Choose files" for the same without dragging, and everything that
    /// moved, as the Files screen lists it.
    fn files_part(
        &mut self,
        theme: &'static Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let files = self.files.clone();
        let list = files.update(cx, |files, cx| files.for_panel(theme, window, cx));
        let is_held = cx.has_active_drag();
        let words = if is_held {
            "Let go to send"
        } else {
            "Drop files here"
        };
        // In Material it's the filled button: sending is the thing to do here.
        let choose = (!is_held).then(|| {
            let button = if theme.is_material() {
                primary_button(theme, "Choose files")
            } else {
                button(theme, "Choose files")
            };
            on(theme.raised, theme, button)
                // What's picked goes like files from the icon's menu.
                .on_click(|_, _, cx| cx.defer(background::choose_files))
        });
        let (tall, round) = if theme.is_material() {
            (FRAME_IN_MATERIAL, 16.)
        } else {
            (FRAME, 12.)
        };
        let frame = div()
            .id("drop here")
            .h(px(tall))
            .pl(px(if theme.is_material() { 16. } else { 12. }))
            .pr(px(8.))
            .flex()
            .items_center()
            .gap(px(12.))
            .rounded(px(round))
            .border_2()
            .border_dashed()
            .border_color(theme.accent)
            .when(is_held, |frame| frame.bg(theme.accent.opacity(0.12)))
            .child(div().flex_1().child(words))
            .children(choose);
        let clear = |this: &mut Panel, cx: &mut Context<Panel>| {
            this.files.update(cx, |files, cx| files.clear_all(cx));
        };
        self.part(theme, (frame, tall), list, clear, window, cx)
    }

    /// The switch, and everything that was copied, as the Clipboard screen lists it.
    fn clipboard_part(
        &mut self,
        theme: &'static Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let clipboard = self.clipboard.clone();
        let list = clipboard.update(cx, |clips, cx| clips.for_panel(theme, window, cx));
        let is_on = clipboard.read(cx).is_syncing();
        let set = move |on: &bool, _: &mut Window, cx: &mut App| {
            clipboard.update(cx, |clips, cx| clips.sync(*on, cx));
        };
        let switch = switch_line(theme, "Sync the clipboard", is_on, window, cx, set);
        let clear = |this: &mut Panel, cx: &mut Context<Panel>| {
            this.clipboard.update(cx, |clips, cx| clips.clear(cx));
        };
        self.part(theme, (switch, switch_tall(theme)), list, clear, window, cx)
    }

    /// The switch, and what the Alerts screen has under its own: the lines about what this
    /// computer and the phone allow, and every notification with its cross.
    fn alerts_part(
        &mut self,
        theme: &'static Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let notifications = self.notifications.clone();
        let list = notifications.update(cx, |list, cx| list.for_panel(theme, window, cx));
        let is_on = notifications.read(cx).shows();
        let set = move |on: &bool, _: &mut Window, cx: &mut App| {
            notifications.update(cx, |list, cx| list.show(*on, cx));
        };
        let switch = switch_line(theme, ALERTS_SWITCH, is_on, window, cx, set);
        let clear = |this: &mut Panel, cx: &mut Context<Panel>| {
            this.notifications.update(cx, |list, cx| list.clear(cx));
        };
        self.part(theme, (switch, switch_tall(theme)), list, clear, window, cx)
    }

    /// What the Remote screen has: its switch with what that means, how the system stands to
    /// it with the one button for that, and this computer's screen with the pointer where the
    /// phone moves it, and the ring around it while the phone has the spot on. While the phone
    /// is in control, the way to stop it stays in sight under the list.
    fn remote_part(
        &mut self,
        theme: &'static Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let files = self.files.read(cx);
        let is_used = files.is_controlled();
        let has_spot = is_used && files.shows_spot();
        let at = files.pointer().unwrap_or((0.5, 0.5));

        let (switch, on_switch) = control_line(theme, &self.files, true, false, window, cx);
        let mut lines = vec![(switch, RowKind::Row)];
        let mut stops = vec![on_switch];
        if let Some((_, (line, on_line))) =
            permission_line(theme, &self.files, &self.known, window, cx)
        {
            lines.push((line, RowKind::Row));
            stops.push(on_line);
        }
        // In Material the two are one group, as on the Remote screen.
        let mut rows: Vec<AnyElement> = in_groups(theme, lines);
        let focused = stops
            .iter()
            .position(|stop| stop.contains_focused(window, cx));
        let drawing = div()
            .flex_none()
            .py(px(12.))
            .flex()
            .justify_center()
            .when(!crate::remote::WORKS_HERE, |drawing| drawing.opacity(0.4))
            .child(screen_with_pointer(
                theme, SCREEN, POINTER, at, is_used, has_spot,
            ));
        rows.push(drawing.into_any_element());

        let stop = is_used.then(|| {
            div()
                .flex_none()
                .mt(px(STOP - 32.))
                .flex()
                .items_center()
                .gap(px(12.))
                .child(
                    div()
                        .flex_1()
                        .text_size(px(12.))
                        .line_height(px(15.))
                        .text_color(theme.muted)
                        .child("Or press Esc twice"),
                )
                .child(
                    on(
                        theme.raised,
                        theme,
                        primary_button(theme, "Stop the remote"),
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.files.update(cx, |files, cx| files.stop_remote(cx));
                    })),
                )
        });
        let tall = remote_list(is_used);
        div()
            .child(self.scrolling("Remote", rows, focused, tall, window))
            .children(stop)
    }
}

/// How tall the list of Remote is: all of the part, but for "Stop the remote" while the phone
/// is in control.
fn remote_list(is_used: bool) -> f32 {
    if is_used { INSIDE - STOP } else { INSIDE }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_part_is_as_tall_as_the_others_whatever_is_in_it() {
        // What's on top, the room under it, and the list fill the part, with nothing left over
        // and nothing cut off: the frame for files, and a switch for the clipboard and alerts.
        for top in [FRAME, SWITCH] {
            assert_eq!(top + GAP + list_under(top), INSIDE);
        }
        assert_eq!(list_under(FRAME), 164.);
        assert_eq!(list_under(SWITCH), 180.);
        // Material's taller frame and line leave the list a little less.
        for top in [FRAME_IN_MATERIAL, SWITCH_IN_MATERIAL] {
            assert_eq!(top + GAP + list_under(top), INSIDE);
        }
        // Remote has no line on top. While the phone is in control, the way to stop it is
        // under the list, and never scrolls out of sight.
        assert_eq!(remote_list(false), INSIDE);
        assert_eq!(remote_list(true) + STOP, INSIDE);
        assert_eq!(INSIDE + 12., PART);
    }
}
