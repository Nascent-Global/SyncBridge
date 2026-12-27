//! The white side: a slot that files from the phone come out of.

use gpui::{Context, Div, SharedString, Window, div, prelude::*, px};
use syncbridge_core::{Direction, Transfer};

use super::item::{Listed, file_art, how_much};
use super::send::{NOTHING_KEPT, side_title, trail};
use super::{FilesScreen, Question, Whereabouts, may_it_control, may_it_open, readable};
use crate::screens::problem::{self, During};
use crate::theme::Theme;
use crate::ui::{artwork, between, button, link, primary_button};

/// What's said when the link to the phone couldn't be started, above the reason.
pub const CANNOT_RECEIVE: &str = "Can’t receive right now";
/// And when something that was added couldn't be sent.
pub const DID_NOT_WORK: &str = "That didn’t work";

const SLOT: f32 = 132.;
const PAPER: (f32, f32) = (92., 112.);

impl FilesScreen {
    pub(super) fn receive_side(
        &mut self,
        theme: &Theme,
        width: f32,
        height: f32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let offer = self.offer().cloned();
        let has_files = self
            .all(Direction::FromPhone)
            .any(|transfer| Some(transfer.id) != offer.as_ref().map(|offer| offer.id));
        let busy = if has_files { 1. } else { 0. };
        let busy = self.receive_busy.pull(busy, window, cx);
        self.look_at_question();
        // A web address that the phone offers comes out of the slot like a file would.
        let asks_about_link = matches!(self.question(), Some(Question::Link(_)));
        let peek = if offer.is_some() || asks_about_link {
            1.
        } else if !self.arriving.is_empty() {
            0.7
        } else if self.is_receive_hovered && !cx.reduce_motion() {
            0.42
        } else {
            0.2
        };
        let peek = self.peek.pull(peek, window, cx);

        let art = offer
            .as_ref()
            .or(self.arriving())
            .map_or("file-text", |file| file_art(file));
        let art = if asks_about_link { "link" } else { art };
        let is_listening = self.link.is_some() && self.whereabouts() == Whereabouts::Here;
        let can_clear = self
            .all(Direction::FromPhone)
            .any(|transfer| transfer.is_over());
        let below = self.below_slot(theme, offer.as_ref(), cx);
        let asked = offer.as_ref().map(|offer| offer.id);
        let listed = Listed::Side(Direction::FromPhone);
        let (items, focused) = self.items(theme, listed, asked, window, cx);
        self.received_list.keep_in_sight(focused, window);

        div()
            .w(px(width))
            .h(px(height))
            .flex()
            .flex_col()
            .child(
                side_title("From your phone", "down", theme.text).when(can_clear, |row| {
                    row.child(link("clear-received", "Clear", theme.muted).on_click(
                        cx.listener(|this, _, _, cx| this.clear(Direction::FromPhone, cx)),
                    ))
                }),
            )
            .child(
                div()
                    .id("slot")
                    .flex_none()
                    .w_full()
                    .pt(px(between((height - 330.) / 2. - 30., 0., busy).max(0.)))
                    .flex()
                    .flex_col()
                    .items_center()
                    .on_hover(cx.listener(|this, hovered, _, cx| {
                        this.is_receive_hovered = *hovered;
                        cx.notify();
                    }))
                    .child(slot(
                        theme,
                        art,
                        peek,
                        is_listening,
                        // While it waits, arrowheads come out of it. A paper takes their place.
                        is_listening
                            && offer.is_none()
                            && !asks_about_link
                            && self.arriving.is_empty()
                            && !has_files,
                        between(1., 0.62, busy),
                    ))
                    .child(below),
            )
            .child(
                div()
                    .id("received")
                    .track_scroll(&self.received_list.scroll)
                    .flex_1()
                    .min_h_0()
                    .mt(px(18.))
                    .px(px(16.))
                    .pb(px(16.))
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .overflow_y_scroll()
                    .children(items),
            )
            .children(self.debug_button(theme, cx))
    }

    /// The question about a file, or what this side is doing.
    fn below_slot(&self, theme: &Theme, offer: Option<&Transfer>, cx: &mut Context<Self>) -> Div {
        let headline = |title: String| {
            div()
                .w_full()
                .px(px(18.))
                .flex()
                .flex_col()
                .items_center()
                .child(
                    div()
                        .max_w_full()
                        .truncate()
                        .text_size(px(20.))
                        .child(title),
                )
        };
        let hint = |hint: String| div().max_w_full().text_color(theme.muted).child(hint);
        let words = |title: String, detail: String| headline(title).child(hint(detail).truncate());

        let question = self.question();
        if question == Some(Question::Remote) {
            let asks = may_it_control(&self.phone_name());
            return div()
                .w_full()
                .px(px(18.))
                .flex()
                .flex_col()
                .items_center()
                .child(div().text_size(px(17.)).text_center().child(asks))
                .child(self.answers(theme, Question::Remote, "Allow", cx));
        }
        if let Some(to @ Question::Link(_)) = question
            && let Some(address) = self.asked_address()
        {
            // The site is in the question and the whole address under it. A long one wraps, and
            // its start is never cut.
            let asks = may_it_open(address, &self.phone_name());
            let address = readable(address);
            return div()
                .w_full()
                .px(px(18.))
                .flex()
                .flex_col()
                .items_center()
                .child(
                    div()
                        .max_w_full()
                        .text_size(px(17.))
                        .line_height(px(24.))
                        .text_center()
                        .child(asks),
                )
                .child(
                    div()
                        .max_w_full()
                        .mt(px(2.))
                        .text_center()
                        .text_color(theme.muted)
                        .child(address),
                )
                .child(self.answers(theme, to, "Open", cx));
        }
        if let Some(offer) = offer {
            let is_asked = question == Some(Question::File(offer.id));
            let hint = if is_asked {
                format!("{} from {}", how_much(offer), self.phone_name())
            } else {
                // The phone's own pointer could take it.
                "You can take it once the remote is off".into()
            };
            return words(offer.name.clone(), hint).when(is_asked, |asks| {
                asks.child(self.answers(theme, Question::File(offer.id), "Take it", cx))
            });
        }
        if let Some(problem) = &self.receive_problem {
            // All of it can be read, because it says what to do.
            return headline(CANNOT_RECEIVE.into())
                .child(hint(problem.clone()).text_center())
                .child(
                    div().mt(px(14.)).child(
                        button(theme, "Try again")
                            .on_click(cx.listener(|this, _, _, cx| this.start_link(cx))),
                    ),
                );
        }
        let (title, hint) = self.receiving_says();
        words(title, hint.into()).child(
            link("open-folder", "Open the folder", theme.accent)
                .mt(px(8.))
                .on_click(cx.listener(|this, _, _, cx| {
                    let folder = this.inbox().and_then(|folder| {
                        std::fs::create_dir_all(&folder)?;
                        Ok(folder)
                    });
                    match folder {
                        Ok(folder) => cx.open_with_system(&folder),
                        // Files couldn't be saved either.
                        Err(error) => {
                            let phone = this.phone_name();
                            let why = problem::words(error, During::Receiving, &phone);
                            this.receive_problem = Some(why);
                            cx.notify();
                        }
                    }
                })),
        )
    }

    /// What this side says while nothing is asked and nothing went wrong: what it's doing, or
    /// how the phone stands. The panel under the icon says the same where it has nothing to list.
    pub(super) fn receiving_says(&self) -> (String, &'static str) {
        if !self.arriving.is_empty() {
            return ("Here it comes".into(), "It’s safe to do something else");
        }
        let phone = self.phone_name();
        match self.whereabouts() {
            Whereabouts::Here => ("Ready to receive".into(), "Files from your phone land here"),
            Whereabouts::Looking => (format!("Looking for {phone}"), "It connects by itself"),
            Whereabouts::Away => (format!("{phone} is away"), NOTHING_KEPT),
        }
    }

    /// The two answers to a question. They belong to this one. When another one follows right after
    /// it, the keyboard isn't at its answers, so pressing Enter twice doesn't say yes to both.
    pub(super) fn answers(
        &self,
        theme: &Theme,
        to: Question,
        yes: &'static str,
        cx: &mut Context<Self>,
    ) -> Div {
        let id = |answer: &str| SharedString::from(format!("{answer} {to:?}"));
        div()
            .mt(px(14.))
            .flex()
            .gap(px(8.))
            .child(
                button(theme, "No thanks")
                    .id(id("no"))
                    .on_click(cx.listener(move |this, _, _, cx| this.answer(to, false, cx))),
            )
            .child(
                primary_button(theme, yes)
                    .id(id("yes"))
                    .on_click(cx.listener(move |this, _, _, cx| this.answer(to, true, cx))),
            )
    }

    #[cfg(not(debug_assertions))]
    pub(super) fn debug_button(&self, _: &Theme, _: &mut Context<Self>) -> Option<Div> {
        None
    }

    #[cfg(debug_assertions)]
    pub(super) fn debug_button(&self, theme: &Theme, cx: &mut Context<Self>) -> Option<Div> {
        self.pretend.as_ref()?;
        Some(
            div().flex_none().p(px(14.)).flex().justify_end().child(
                button(theme, "Debug: send me something")
                    .on_click(cx.listener(|this, _, _, cx| this.send_me_something(cx))),
            ),
        )
    }
}

/// A paper coming out of a slot, `peek` of the way.
fn slot(
    theme: &Theme,
    art: &'static str,
    peek: f32,
    is_listening: bool,
    has_trail: bool,
    scale: f32,
) -> impl IntoElement + use<> {
    let (width, height) = (PAPER.0 * scale, PAPER.1 * scale);

    div()
        .relative()
        .flex_none()
        .w(px(SLOT + 20.))
        .h(px(176. * scale))
        .child(
            // Cuts the paper off at the slot.
            div()
                .absolute()
                .top(px(26. * scale + 5.))
                .left_0()
                .w_full()
                .h(px(height + 12.))
                .overflow_hidden()
                .child(
                    div()
                        .absolute()
                        .left(px((SLOT + 20. - width) / 2.))
                        .top(px(height * (peek - 1.)))
                        .w(px(width))
                        .h(px(height))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded_b(px(13. * scale))
                        .border_1()
                        .border_color(theme.accent.opacity(0.35))
                        .bg(theme.paper)
                        .child(artwork(art, 40. * scale, theme.accent)),
                ),
        )
        .child(
            div()
                .absolute()
                .top(px(26. * scale))
                .left(px(10.))
                .w(px(SLOT))
                .h(px(11.))
                .flex()
                .items_center()
                .justify_end()
                .pr(px(5.))
                .rounded_full()
                .bg(theme.ink)
                .when(is_listening, |slot| {
                    // The light says that it's ready for files.
                    slot.child(div().size(px(5.)).rounded_full().bg(theme.slot_light))
                }),
        )
        .when(has_trail, |slot| {
            slot.child(
                div()
                    .absolute()
                    .top(px(26. * scale + 18.))
                    .left_0()
                    .w_full()
                    .flex()
                    .justify_center()
                    .child(trail(false, theme.accent)),
            )
        })
}
