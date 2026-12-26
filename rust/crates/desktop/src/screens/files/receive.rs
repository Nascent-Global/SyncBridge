//! The white side: a slot that files from the phone come out of.

use std::time::Duration;

use gpui::{Context, Div, TimedTransformation, Transformation, Window, div, prelude::*, px, svg};
use syncbridge_core::Direction;

use super::item::{file_art, how_much};
use super::send::{clear_link, side_title, trail};
use super::{FilesScreen, Whereabouts};
use crate::theme;
use crate::ui::{artwork, between, button, primary_button};

const SLOT: f32 = 132.;
const PAPER: (f32, f32) = (92., 112.);

impl FilesScreen {
    pub(super) fn receive_side(
        &mut self,
        width: f32,
        height: f32,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let theme = theme::light();
        let offer = self.offer().cloned();
        let has_files = self
            .all(Direction::FromPhone)
            .any(|transfer| Some(transfer.id) != offer.as_ref().map(|offer| offer.id));
        let busy = if has_files { 1. } else { 0. };
        let busy = self.receive_busy.pull(busy, window, cx);
        let peek = if offer.is_some() {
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
        let is_listening = self.link.is_some() && self.whereabouts() == Whereabouts::Here;
        let can_clear = self
            .all(Direction::FromPhone)
            .any(|transfer| transfer.is_over());
        let below = self.below_slot(offer.as_ref(), cx);
        let items: Vec<_> = self
            .all(Direction::FromPhone)
            .filter(|transfer| Some(transfer.id) != offer.as_ref().map(|offer| offer.id))
            .map(|transfer| self.item(transfer, cx))
            .collect();

        div()
            .w(px(width))
            .h(px(height))
            .flex()
            .flex_col()
            .child(
                side_title("From your phone", "down", theme.text).when(can_clear, |row| {
                    row.child(clear_link("clear-received", theme.text).on_click(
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
                        art,
                        peek,
                        is_listening,
                        // While it waits, arrowheads come out of it. A paper takes their place.
                        is_listening && offer.is_none() && self.arriving.is_empty() && !has_files,
                        between(1., 0.62, busy),
                        cx.reduce_motion(),
                    ))
                    .child(below),
            )
            .child(
                div()
                    .id("received")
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
            .children(self.debug_button(cx))
    }

    /// The question about a file, or what this side is doing.
    fn below_slot(&self, offer: Option<&syncbridge_core::Transfer>, cx: &mut Context<Self>) -> Div {
        let theme = theme::light();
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

        if let Some(offer) = offer {
            let hint = format!("{} from {}", how_much(offer), self.phone_name());
            return words(offer.name.clone(), hint).child(
                div()
                    .mt(px(14.))
                    .flex()
                    .gap(px(8.))
                    .child(
                        button("No thanks")
                            .on_click(cx.listener(|this, _, _, cx| this.answer(false, cx))),
                    )
                    .child(
                        primary_button("Take it")
                            .on_click(cx.listener(|this, _, _, cx| this.answer(true, cx))),
                    ),
            );
        }
        if let Some(problem) = &self.receive_problem {
            // All of it can be read, because it says what to do.
            return headline("Can’t receive right now".into())
                .child(hint(problem.clone()).text_center())
                .child(div().mt(px(14.)).child(
                    button("Try again").on_click(cx.listener(|this, _, _, cx| this.start_link(cx))),
                ));
        }
        let (title, hint) = if !self.arriving.is_empty() {
            ("Here it comes".into(), "It’s safe to do something else")
        } else {
            let phone = self.phone_name();
            match self.whereabouts() {
                Whereabouts::Here => ("Ready to receive".into(), "Files from your phone land here"),
                Whereabouts::Looking => (format!("Looking for {phone}"), "It connects by itself"),
                Whereabouts::Away => {
                    let title = format!("{phone} is away");
                    (title, "It connects by itself when it’s back")
                }
            }
        };
        words(title, hint.into()).child(
            div()
                .id("open-folder")
                .mt(px(8.))
                .px(px(10.))
                .py(px(3.))
                .rounded_full()
                .text_size(px(12.))
                .text_color(theme.accent)
                .hover(|link| link.bg(theme.accent.opacity(0.08)))
                .cursor_pointer()
                .child("Open the folder")
                .on_click(cx.listener(|this, _, _, cx| {
                    let folder = this.inbox().and_then(|folder| {
                        std::fs::create_dir_all(&folder)?;
                        Ok(folder)
                    });
                    if let Ok(folder) = folder {
                        cx.open_with_system(&folder);
                    }
                })),
        )
    }

    #[cfg(not(debug_assertions))]
    fn debug_button(&self, _: &mut Context<Self>) -> Option<Div> {
        None
    }

    #[cfg(debug_assertions)]
    fn debug_button(&self, cx: &mut Context<Self>) -> Option<Div> {
        self.pretend.as_ref()?;
        Some(
            div().flex_none().p(px(14.)).flex().justify_end().child(
                button("Debug: send me something")
                    .on_click(cx.listener(|this, _, _, cx| this.send_me_something(cx))),
            ),
        )
    }
}

/// A paper coming out of a slot, `peek` of the way.
fn slot(
    art: &'static str,
    peek: f32,
    is_listening: bool,
    has_trail: bool,
    scale: f32,
    is_still: bool,
) -> impl IntoElement {
    let theme = theme::light();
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
                        .bg(theme.frame)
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
                .when(is_listening, |slot| slot.child(light())),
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
                    .child(trail(false, theme.accent, is_still)),
            )
        })
}

/// Breathes while the computer is ready for files.
fn light() -> impl IntoElement {
    svg()
        .data(br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10"><circle cx="5" cy="5" r="5"/></svg>"##)
        .size(px(5.))
        .text_color(gpui::rgb(0xB9A4FF))
        .with_timed_transformation(
            TimedTransformation::new(Duration::from_millis(2600))
                .from(Transformation::alpha(1.))
                .to(Transformation::alpha(0.25))
                .with_easing(gpui::Easing::EaseInOut)
                .alternate()
                // It's always there, so keep it cheap.
                .with_max_fps(30.),
        )
}
