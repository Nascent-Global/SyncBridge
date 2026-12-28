//! What the small windows ask of the Files screen. They show a few of the same files: the bubble
//! under the menu bar icon, and the window for files handed in from outside.

use std::path::PathBuf;

use gpui::{Context, Div, Window, div, prelude::*, px};
use syncbridge_core::{Direction, Status, Transfer};

use super::item::Listed;
use super::receive::{CANNOT_RECEIVE, DID_NOT_WORK};
use super::{FilesScreen, Whereabouts};
use crate::screens::{ForPanel, Nothing, nothing_here};
use crate::theme::Theme;
use crate::ui::{button, on};

impl FilesScreen {
    /// Queues what was handed in from outside the window. Returns what the list calls each of
    /// them, oldest first. What can't be sent isn't among them.
    pub fn add_from_outside(&mut self, paths: &[PathBuf], cx: &mut Context<Self>) -> Vec<u64> {
        let first = self.next_id;
        self.add(paths, cx);
        (first..self.next_id).collect()
    }

    /// Sends a file once more if it failed.
    pub fn try_again(&mut self, id: u64, cx: &mut Context<Self>) {
        let has_failed = |file: &Transfer| matches!(file.status, Status::Failed { .. });
        if self.transfer(id).is_some_and(has_failed) {
            self.retry(id, cx);
        }
    }

    /// Looks for the phone once more, right now: "Try again", where the phone is away. It's what
    /// "Try again" on the Files screen does.
    pub fn look_again(&mut self, cx: &mut Context<Self>) {
        self.start_link(cx);
    }

    /// Why the link to the phone couldn't be started, if it couldn't. "Try again" is
    /// `look_again`.
    pub fn receive_problem(&self) -> Option<&str> {
        self.receive_problem.as_deref()
    }

    /// The Files part of the panel under the icon: everything that moved, both ways in one
    /// list, the newest first, each row as on this screen with all it can do there. Above them,
    /// what went wrong: why the link couldn't start, with "Try again", and why the last thing
    /// couldn't be sent. With nothing at all, what the Receive side says.
    pub fn for_panel(
        &mut self,
        theme: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> ForPanel {
        let asked = self.offer().map(|offer| offer.id);
        let mut rows = Vec::new();
        if let Some(problem) = self.receive_problem.clone() {
            let again = on(theme.raised, theme, button(theme, "Try again"))
                .on_click(cx.listener(|this, _, _, cx| this.start_link(cx)));
            let row = went_wrong(theme, CANNOT_RECEIVE, problem).child(again);
            rows.push(row.into_any_element());
        }
        if let Some(problem) = self.send_problem.clone() {
            rows.push(went_wrong(theme, DID_NOT_WORK, problem).into_any_element());
        }
        let above = rows.len();
        let (items, focused) = self.items(theme, Listed::Both, asked, window, cx);
        // In Material's compact panel the empty shelf says it, and no sentence.
        let nothing = (rows.is_empty() && items.is_empty()).then_some(Nothing::Yet);
        if nothing.is_some() && !theme.is_material() {
            let (title, hint) = self.receiving_says();
            rows.push(nothing_here(theme, title, hint.into()).into_any_element());
        }
        let focused = focused.map(|row| row + above);
        rows.extend(items);
        // Only a build for trying things out has a phone that sends when it's told.
        rows.extend(
            self.debug_button(theme, cx)
                .map(IntoElement::into_any_element),
        );
        ForPanel {
            rows,
            focused,
            can_clear: self.transfers.iter().any(Transfer::is_over),
            nothing,
        }
    }

    /// "Clear" in the panel under the icon, where both ways are one list: takes what's done off
    /// both sides.
    pub fn clear_all(&mut self, cx: &mut Context<Self>) {
        self.clear(Direction::ToPhone, cx);
        self.clear(Direction::FromPhone, cx);
    }

    /// `None` once it was taken off the list.
    pub fn transfer(&self, id: u64) -> Option<&Transfer> {
        self.transfers.iter().find(|transfer| transfer.id == id)
    }

    /// What to show when the phone has just offered something: the question, or without one what's
    /// arriving. If that's already over, it's still the newest thing from the phone.
    pub fn news(&self) -> Option<&Transfer> {
        let newest = || self.all(Direction::FromPhone).next();
        self.offer().or_else(|| self.arriving()).or_else(newest)
    }

    /// The newest files that moved or are moving, in either direction, for the panel under the
    /// icon. One that the phone only offers isn't among them: that's a question.
    pub fn latest(&self, most: usize) -> Vec<Transfer> {
        let offer = self.offer().map(|offer| offer.id);
        let listed = self.transfers.iter();
        let listed = listed.filter(|transfer| Some(transfer.id) != offer);
        listed.take(most).cloned().collect()
    }

    /// How many questions there are besides the one that's shown: files that are offered, the
    /// remote, and a web address.
    pub fn more_questions(&self) -> usize {
        let files = self.all(Direction::FromPhone);
        let files = files.filter(|transfer| transfer.status == Status::Asking);
        let others = [self.is_asked_about_remote(), self.asked_address().is_some()];
        let others = others.into_iter().filter(|is_asked| *is_asked).count();
        besides_the_one_shown(files.count() + others, self.question().is_some())
    }

    pub fn has_phone(&self) -> bool {
        self.phone.is_some()
    }

    /// What to say about the phone.
    pub fn whereabouts(&self) -> Whereabouts {
        self.presence.whereabouts()
    }

    /// Whether something can be sent right now, though it may not arrive.
    pub fn is_connected(&self) -> bool {
        self.presence.is_connected()
    }

    /// Whether files that are added now wait until it's known if the phone is here. That's so right
    /// after starting, and also in a gap that's too short to mention. It takes seconds at most.
    pub fn is_unsure(&self) -> bool {
        self.link.is_some() && !self.presence.is_settled()
    }

    /// Whether something is on its way in either direction, or about to be. Quitting would stop it.
    pub fn is_moving(&self) -> bool {
        self.transfers.iter().any(|transfer| !transfer.is_over())
    }

    /// Why the last thing that was added couldn't be sent, if it couldn't.
    pub fn send_problem(&self) -> Option<&str> {
        self.send_problem.as_deref()
    }
}

/// Something that went wrong, in a list: what happened, and all of why, because that says what
/// to do. What's added to it goes at its end.
fn went_wrong(theme: &Theme, title: &'static str, why: String) -> Div {
    div().flex_none().flex().items_center().gap(px(10.)).child(
        div()
            .flex_1()
            .min_w_0()
            .line_height(px(16.))
            .child(title)
            .child(
                div()
                    .mt(px(2.))
                    .text_size(px(12.))
                    .text_color(theme.muted)
                    .child(why),
            ),
    )
}

/// How many questions wait behind the one that's shown. While the phone is in control none is
/// shown, and all of them wait.
fn besides_the_one_shown(all: usize, is_one_shown: bool) -> usize {
    all.saturating_sub(usize::from(is_one_shown))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_the_questions_behind_the_one_that_shows() {
        assert_eq!(besides_the_one_shown(0, false), 0);
        assert_eq!(besides_the_one_shown(1, true), 0);
        assert_eq!(besides_the_one_shown(3, true), 2);
        // The phone is in control, so none is shown.
        assert_eq!(besides_the_one_shown(2, false), 2);
    }
}
