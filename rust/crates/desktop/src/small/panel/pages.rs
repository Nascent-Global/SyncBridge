//! The pages of the panel that aren't about the phone's parts: Settings with what they lead to,
//! and the permissions that come up once after a first phone was connected. Both are as tall as
//! everything above the bottom is with a phone, and their lines scroll.
//!
//! The lines are the window's own. Settings makes them (`SettingsScreen::in_panel`), and
//! Permissions makes its lines for both places (`screens::permissions::lines`). So a switch that's
//! flipped here is flipped there, and nothing is decided twice.

use gpui::{AnyElement, Context, Div, Role, Stateful, Window, div, prelude::*, px};

use super::{BODY, HEAD, Panel};
use crate::screens::permissions::lines as permission_lines;
use crate::theme::Theme;
use crate::ui::{Follows, RowKind, icon_button, in_groups, on, primary_button};

/// The room between the lines and what's under them, and the button there.
const UNDER: f32 = 12. + 28.;

impl Panel {
    /// Settings inside the panel, or the page of permissions they lead to: the way back, what
    /// the page is called, and its lines.
    pub(super) fn settings_page(
        &mut self,
        theme: &'static Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let settings = self.settings.clone();
        let page = settings.update(cx, |settings, cx| settings.in_panel(theme, window, cx));
        let to = if page.is_inside {
            "Back to Settings"
        } else {
            "Back"
        };
        let back =
            icon_button(theme, "back", to).on_click(cx.listener(|this, _, _, cx| this.back(cx)));
        div()
            .child(top(page.title, Some(back)))
            .child(self.scrolling(page.title, page.lines, page.focused, BODY - HEAD, window))
    }

    /// What this computer has to allow, right after a first phone was connected, as the window
    /// shows it once. Nothing on it asks by itself, and "Done" is there from the first moment.
    pub(super) fn first_permissions(
        &mut self,
        theme: &'static Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        const TITLE: &str = "Permissions";
        let phone = self.files.read(cx).phone_in_text();
        let rows = permission_lines(theme, &self.known, &phone, theme.raised, window, cx);
        let focused = rows
            .iter()
            .position(|(_, focus)| focus.contains_focused(window, cx));
        // In Material they're one group, as over the window.
        let rows = rows.into_iter().map(|(row, _)| (row, RowKind::Row));
        let rows = in_groups(theme, rows.collect());
        let done = on(theme.raised, theme, primary_button(theme, "Done"))
            .on_click(cx.listener(|this, _, _, cx| this.done_with_permissions(cx)));
        let under = div()
            .flex_none()
            .mt(px(UNDER - 28.))
            .h(px(28.))
            .flex()
            .items_center()
            .gap(px(12.))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_size(px(12.))
                    .text_color(theme.muted)
                    .child("You’ll find this in Settings"),
            )
            .child(done);
        div()
            .id("first permissions")
            .role(Role::Dialog)
            .aria_label(TITLE)
            .child(top(TITLE, None))
            // Its own name for the list, so it starts at its top and not where Settings were.
            .child(self.scrolling("first", rows, focused, BODY - HEAD - UNDER, window))
            .child(under)
    }

    /// The lines of a page or of a part, in a place this tall that scrolls, and follows the
    /// keyboard. `page` names it, so that another one starts at its top.
    pub(super) fn scrolling(
        &mut self,
        page: &'static str,
        lines: Vec<AnyElement>,
        focused: Option<usize>,
        tall: f32,
        window: &Window,
    ) -> Stateful<Div> {
        if self.listed != page {
            self.listed = page;
            self.list = Follows::default();
        }
        self.list.keep_in_sight(focused, window);
        div()
            .id(page)
            .track_scroll(&self.list.scroll)
            .flex_none()
            .h(px(tall))
            // Or the place shrinks them, and nothing is there to scroll to.
            .flex()
            .flex_col()
            .overflow_y_scroll()
            .children(lines)
    }
}

/// The top of a page, as tall as the phone's place: the way back, if there's one, and what the
/// page is called.
fn top(title: &'static str, back: Option<Stateful<Div>>) -> Div {
    div()
        .flex_none()
        .h(px(HEAD))
        .flex()
        .items_center()
        .gap(px(10.))
        .children(back)
        .child(div().text_size(px(15.)).line_height(px(20.)).child(title))
}
