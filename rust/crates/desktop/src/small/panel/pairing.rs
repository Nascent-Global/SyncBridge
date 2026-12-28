//! The panel without a phone: it does what the window's Connect screen does, so that a phone
//! can be connected without the window. The code to scan with "Copy link", one line that says
//! how a phone connects without scanning, and then the number to compare. No phones are listed:
//! the phone finds this computer and asks.
//!
//! Everything it says and does is the Connect screen's (`screens/connect/small.rs`): the same
//! sentences for no network, for a network that may not be searched, for a phone that
//! disconnected and for a pairing that failed, and the same answers. An answer about the number
//! goes through `Panel::answer_number`, which doesn't take one in the first half second.
//! Neither answer ever has the keyboard by itself.

use gpui::{Context, Div, Role, SharedString, Stateful, Window, div, prelude::*, px};

use super::{Panel, small_phone};
use crate::material::Roles;
use crate::permissions::Permission;
use crate::screens::connect::{Pairing, Step, waiting_mark};
use crate::small::bubble::count_lines;
use crate::small::wide;
use crate::theme::{Theme, role};
use crate::ui::{
    Shape, Type, behind_code, button, button_with_icon, flat_handset, on, pressed_button,
    primary_button, spinning,
};

/// How big the code is, and the white card around it.
const CODE: f32 = 168.;
const CARD: f32 = CODE + 2. * 12.;
/// A button of the ordinary size.
const BUTTON: f32 = 28.;
/// The mark that turns beside the line about the other way, with the room between the two.
const MARK: f32 = 16. + 8.;
/// What a sentence may take at most. All of them are shorter.
const MOST_LINES: f32 = 4.;
/// The button of debug builds that connects a phone that doesn't exist, with the room above it.
const PRETEND: f32 = if cfg!(debug_assertions) {
    10. + BUTTON
} else {
    0.
};

/// What's under the code.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Under {
    /// The network may not be searched, and a button leads to where that's allowed.
    OpenSettings,
    /// This computer listens for a phone: a mark turns, and a line beside it says how that way
    /// works.
    OtherWay,
    /// Nothing can be looked for right now, and the sentence over the code says why.
    Nothing,
}

pub(super) fn under(opens_settings: bool, has_other_way: bool) -> Under {
    if opens_settings {
        Under::OpenSettings
    } else if has_other_way {
        Under::OtherWay
    } else {
        Under::Nothing
    }
}

/// How tall the page with the code is: the title, the sentence under it on so many lines, the
/// code, "Copy link", and what's under that: the button, or the line about the other way on so
/// many lines.
pub(super) fn code_height(sentence_lines: f32, under: Under, way_lines: f32) -> f32 {
    let under = match under {
        Under::OpenSettings => 12. + BUTTON,
        Under::OtherWay => 12. + 16. * way_lines,
        Under::Nothing => 0.,
    };
    20. + 2. + 16. * sentence_lines + 12. + CARD + 10. + BUTTON + under + PRETEND
}

/// How tall the page with the number is: the phone, the number, the question on so many lines,
/// the lines under it, and the answers.
pub(super) fn number_height(title_lines: f32, lines_under: f32) -> f32 {
    44. + 12. + 40. + 12. + 20. * title_lines + 2. + 16. * lines_under + 16. + 32.
}

impl Panel {
    /// The page, how tall it is, and the number that's on it, which an answer has to be about.
    pub(super) fn pairing(
        &self,
        theme: &Theme,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> (Stateful<Div>, f32, Option<String>) {
        let is_blocked = self.known.read(cx).is_blocked();
        let says = self.connect.read(cx).pairing(is_blocked);
        let number = says.number.clone();
        let spoken = format!("{}. {}", says.title, says.caption);
        let (page, tall) = match (says.step, theme.material) {
            (Some(step), Some(roles)) => self.material_number(theme, roles, says, step, window, cx),
            (None, Some(_)) => self.material_code(theme, says, window, cx),
            (Some(step), None) => self.number(theme, says, step, window, cx),
            (None, None) => self.code(theme, says, window, cx),
        };
        let page = page.id("pairing").role(Role::Group).aria_label(spoken);
        (page, tall, number)
    }

    /// How many lines these words take across the panel.
    fn lines_of(&self, words: &str, size: f32, window: &Window) -> f32 {
        self.lines_beside(words, size, 0., window)
    }

    /// The same with something this wide beside them, like the mark that turns.
    fn lines_beside(&self, words: &str, size: f32, beside: f32, window: &Window) -> f32 {
        let lines = count_lines(words, size, self.room() - beside, window) as f32;
        lines.clamp(1., MOST_LINES)
    }

    /// The code, and under it how a phone connects without scanning.
    fn code(
        &self,
        theme: &Theme,
        says: Pairing,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> (Div, f32) {
        let under = under(says.opens_settings, says.other_way.is_some());
        let way = says.other_way.filter(|_| under == Under::OtherWay);
        let sentence_lines = self.lines_of(&says.caption, 12., window);
        let way_lines = way
            .as_ref()
            .map(|way| self.lines_beside(way, 12., MARK, window));
        let way_lines = way_lines.unwrap_or(0.);
        let tall = code_height(sentence_lines, under, way_lines);

        // The card is white in the dark too, because the code is on it.
        let card = div()
            .flex_none()
            .size(px(CARD))
            .p(px(12.))
            .rounded(px(16.))
            .bg(behind_code())
            .children(self.connect.read(cx).code(CODE));
        let copy = says.link.map(|is_copied| {
            let words = if is_copied { "Copied" } else { "Copy link" };
            on(theme.raised, theme, button(theme, words))
                .id("copy link")
                .on_click(cx.listener(|this, _, _, cx| {
                    this.connect.update(cx, |connect, cx| connect.copy_link(cx));
                }))
        });
        let below = match under {
            Under::OpenSettings => {
                let settings = on(theme.raised, theme, button(theme, "Open settings"))
                    .on_click(|_, _, cx| Permission::LocalNetwork.open_settings(cx));
                div().mt(px(12.)).flex().justify_center().child(settings)
            }
            // Where the phones nearby were listed: the mark that turns while this computer
            // listens for a phone, and beside it how that way works.
            Under::OtherWay => div()
                .mt(px(12.))
                .h(px(16. * way_lines))
                .overflow_hidden()
                .flex()
                .items_center()
                .justify_center()
                .gap(px(8.))
                .text_size(px(12.))
                .line_height(px(16.))
                .text_color(theme.muted)
                .child(waiting_mark(theme))
                .children(way.map(|way| div().min_w_0().child(way))),
            Under::Nothing => div(),
        };
        let page = div()
            .flex_none()
            .child(centered(15., 20.).child(says.title))
            .child(
                centered(12., 16.)
                    .mt(px(2.))
                    .h(px(16. * sentence_lines))
                    .overflow_hidden()
                    .text_color(theme.muted)
                    .child(says.caption),
            )
            .child(div().mt(px(12.)).flex().justify_center().child(card))
            .child(
                div()
                    .mt(px(10.))
                    .h(px(BUTTON))
                    .flex()
                    .justify_center()
                    .children(copy),
            )
            .child(below);
        #[cfg(debug_assertions)]
        let page = page.child(
            div()
                .mt(px(PRETEND - BUTTON))
                .flex()
                .justify_center()
                .child(
                    on(
                        theme.raised,
                        theme,
                        button(theme, "Debug: connect a pretend phone"),
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.connect
                            .update(cx, |connect, cx| connect.connect_pretend_phone(cx));
                    })),
                ),
        );
        (page, tall)
    }

    /// A phone is being connected by comparing a number: the number, the question, and its
    /// answers.
    fn number(
        &self,
        theme: &Theme,
        says: Pairing,
        step: Step,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> (Div, f32) {
        let title_lines = self.lines_of(&says.title, 15., window);
        let lines_under = [&says.caption, &says.what_to_do];
        let lines_under: f32 = lines_under
            .iter()
            .filter(|words| !words.is_empty())
            .map(|words| self.lines_of(words, 12., window))
            .sum();
        let tall = number_height(title_lines, lines_under);
        // That a yes was taken fades in, as in the window.
        let is_waiting = step == Step::Waiting;
        let clear = if is_waiting {
            self.connect.read(cx).taken(window)
        } else {
            1.
        };

        let number = says.number.clone().map(|number| {
            div().mt(px(12.)).flex().justify_center().child(
                div()
                    .h(px(40.))
                    .px(px(16.))
                    .flex()
                    .items_center()
                    .rounded(px(12.))
                    .bg(theme.control)
                    .text_size(px(24.))
                    .line_height(px(32.))
                    .child(number),
            )
        });
        let caption = (!says.caption.is_empty()).then(|| {
            div()
                .flex()
                .items_center()
                .justify_center()
                .gap(px(8.))
                .opacity(clear)
                .children(is_waiting.then(|| waiting_mark(theme)))
                .child(centered(12., 16.).min_w_0().child(says.caption.clone()))
        });
        let what_to_do = (!says.what_to_do.is_empty()).then(|| {
            centered(12., 16.)
                .opacity(clear)
                .child(says.what_to_do.clone())
        });

        // What's on the panel now is what the answers are about. The number is part of what
        // each is called, so the keyboard has to come to every new one.
        let seen = says.number.clone();
        let named = seen.clone().unwrap_or_default();
        let refused = seen.clone();
        let no = wide(on(theme.raised, theme, button(theme, "No")))
            .id(SharedString::from(format!("panel No to {named}")))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.answer_number(false, refused.clone(), cx);
            }));
        let yes = match step {
            Step::Comparing => wide(on(
                theme.raised,
                theme,
                primary_button(theme, "Yes, they match"),
            ))
            .id(SharedString::from(format!("panel yes to {named}")))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.answer_number(true, seen.clone(), cx);
            }))
            .into_any_element(),
            Step::Waiting => wide(pressed_button(theme, "Yes, they match")).into_any_element(),
        };
        let page = div()
            .flex_none()
            .child(
                div()
                    .h(px(44.))
                    .flex()
                    .justify_center()
                    .child(small_phone(theme, true)),
            )
            .children(number)
            .child(centered(15., 20.).mt(px(12.)).child(says.title))
            .child(
                div()
                    .mt(px(2.))
                    .h(px(16. * lines_under))
                    .overflow_hidden()
                    .text_color(theme.muted)
                    .children(caption)
                    .children(what_to_do),
            )
            .child(div().mt(px(16.)).flex().gap(px(8.)).child(no).child(yes));
        (page, tall)
    }
}

/// The same two pages in Material, with its own measures: a title of 24 and lines of 20, the
/// code on a card with 16 around it, and buttons 40 high.
const M_CARD: f32 = CODE + 2. * 16.;
const M_BUTTON: f32 = 40.;
/// The shape that turns beside the line about the other way, and the room between the two.
const M_LOOKING: f32 = 22.;
const M_MARK: f32 = M_LOOKING + 10.;
/// The phone in its shape while a number is compared, and the number's own box.
const M_SHAPE: f32 = 56.;
const M_NUMBER: f32 = 48.;
const M_PRETEND: f32 = if cfg!(debug_assertions) {
    10. + M_BUTTON
} else {
    0.
};

pub(super) fn material_code_height(sentence_lines: f32, under: Under, way_lines: f32) -> f32 {
    let under = match under {
        Under::OpenSettings => 12. + M_BUTTON,
        // One line is lower than the shape beside it.
        Under::OtherWay => 12. + M_LOOKING.max(20. * way_lines),
        Under::Nothing => 0.,
    };
    24. + 20. * sentence_lines + 12. + M_CARD + 10. + M_BUTTON + under + M_PRETEND
}

pub(super) fn material_number_height(title_lines: f32, lines_under: f32) -> f32 {
    M_SHAPE + 12. + M_NUMBER + 12. + 24. * title_lines + 20. * lines_under + 16. + M_BUTTON
}

impl Panel {
    /// The code in Material: on white with rounder corners, "Copy link" with its icon, and a
    /// small shape that turns while this computer listens for a phone, beside the line about
    /// how a phone connects without scanning.
    fn material_code(
        &self,
        theme: &Theme,
        says: Pairing,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> (Div, f32) {
        let under = under(says.opens_settings, says.other_way.is_some());
        let way = says.other_way.filter(|_| under == Under::OtherWay);
        let sentence_lines = self.lines_of(&says.caption, 14., window);
        let way_lines = way
            .as_ref()
            .map(|way| self.lines_beside(way, 14., M_MARK, window));
        let way_lines = way_lines.unwrap_or(0.);
        let tall = material_code_height(sentence_lines, under, way_lines);

        // The card is white in every look, because the code is on it.
        let card = div()
            .flex_none()
            .size(px(M_CARD))
            .p(px(16.))
            .rounded(px(28.))
            .bg(behind_code())
            .children(self.connect.read(cx).code(CODE));
        let copy = says.link.map(|is_copied| {
            let words = if is_copied { "Copied" } else { "Copy link" };
            on(theme.raised, theme, button_with_icon(theme, "copy", words))
                .id("copy link")
                .on_click(cx.listener(|this, _, _, cx| {
                    this.connect.update(cx, |connect, cx| connect.copy_link(cx));
                }))
        });
        let below = match under {
            Under::OpenSettings => {
                let settings = on(theme.raised, theme, button(theme, "Open settings"))
                    .on_click(|_, _, cx| Permission::LocalNetwork.open_settings(cx));
                div().mt(px(12.)).flex().justify_center().child(settings)
            }
            // Where the phones nearby were listed: the shape turns only here, while this
            // computer listens for a phone, and beside it is how that way works.
            Under::OtherWay => Type::BodyMedium
                .on(div())
                .mt(px(12.))
                .h(px(M_LOOKING.max(20. * way_lines)))
                .overflow_hidden()
                .flex()
                .items_center()
                .justify_center()
                .gap(px(10.))
                .text_color(theme.muted)
                .child(spinning(Shape::Cookie6, M_LOOKING, theme.accent, window))
                .children(way.map(|way| div().min_w_0().child(way))),
            Under::Nothing => div(),
        };
        let page = div()
            .flex_none()
            .child(Type::TitleMedium.of(says.title).text_center())
            .child(
                Type::BodyMedium
                    .of(says.caption)
                    .h(px(20. * sentence_lines))
                    .overflow_hidden()
                    .text_center()
                    .text_color(theme.muted),
            )
            .child(div().mt(px(12.)).flex().justify_center().child(card))
            .child(
                div()
                    .mt(px(10.))
                    .h(px(M_BUTTON))
                    .flex()
                    .justify_center()
                    .children(copy),
            )
            .child(below);
        #[cfg(debug_assertions)]
        let page = page.child(
            div()
                .mt(px(M_PRETEND - M_BUTTON))
                .flex()
                .justify_center()
                .child(
                    on(
                        theme.raised,
                        theme,
                        button(theme, "Debug: connect a pretend phone"),
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.connect
                            .update(cx, |connect, cx| connect.connect_pretend_phone(cx));
                    })),
                ),
        );
        (page, tall)
    }

    /// The number in Material: the phone in its shape, the number in its own box, the
    /// question, and its answers.
    fn material_number(
        &self,
        theme: &Theme,
        roles: &'static Roles,
        says: Pairing,
        step: Step,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> (Div, f32) {
        let title_lines = self.lines_of(&says.title, 16., window);
        let lines_under = [&says.caption, &says.what_to_do];
        let lines_under: f32 = lines_under
            .iter()
            .filter(|words| !words.is_empty())
            .map(|words| self.lines_of(words, 14., window))
            .sum();
        let tall = material_number_height(title_lines, lines_under);
        let is_waiting = step == Step::Waiting;
        let connect = self.connect.read(cx);
        // That a yes was taken fades in, as in the window.
        let clear = if is_waiting {
            connect.taken(window)
        } else {
            1.
        };
        let phone = connect
            .phone_in_shape(theme, roles, M_SHAPE, window, cx)
            .child(flat_handset(
                32.,
                role(roles.on_primary_container),
                theme.accent,
            ));
        let number = says.number.clone().map(|number| {
            div().mt(px(12.)).flex().justify_center().child(
                div()
                    .h(px(M_NUMBER))
                    .px(px(20.))
                    .flex()
                    .items_center()
                    .rounded(px(20.))
                    .bg(theme.frame)
                    .child(Type::HeadlineLarge.of(number)),
            )
        });
        let caption = (!says.caption.is_empty()).then(|| {
            div()
                .flex()
                .items_center()
                .justify_center()
                .gap(px(8.))
                .opacity(clear)
                .children(is_waiting.then(|| waiting_mark(theme)))
                .child(div().min_w_0().text_center().child(says.caption.clone()))
        });
        let what_to_do = (!says.what_to_do.is_empty()).then(|| {
            div()
                .max_w_full()
                .text_center()
                .opacity(clear)
                .child(says.what_to_do.clone())
        });

        // What's on the panel now is what the answers are about. The number is part of what
        // each is called, so the keyboard has to come to every new one.
        let seen = says.number.clone();
        let named = seen.clone().unwrap_or_default();
        let refused = seen.clone();
        let no = on(theme.raised, theme, button(theme, "No"))
            .id(SharedString::from(format!("panel No to {named}")))
            .flex_1()
            .min_w_0()
            .on_click(cx.listener(move |this, _, _, cx| {
                this.answer_number(false, refused.clone(), cx);
            }));
        let yes = match step {
            Step::Comparing => on(
                theme.raised,
                theme,
                primary_button(theme, "Yes, they match"),
            )
            .id(SharedString::from(format!("panel yes to {named}")))
            .flex_1()
            .min_w_0()
            .px(px(10.))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.answer_number(true, seen.clone(), cx);
            }))
            .into_any_element(),
            Step::Waiting => pressed_button(theme, "Yes, they match")
                .flex_1()
                .min_w_0()
                .px(px(10.))
                .into_any_element(),
        };
        let page = div()
            .flex_none()
            .child(div().h(px(M_SHAPE)).flex().justify_center().child(phone))
            .children(number)
            .child(
                Type::TitleMedium
                    .of(says.title)
                    .mt(px(12.))
                    .max_w_full()
                    .text_center(),
            )
            .child(
                div()
                    .h(px(20. * lines_under))
                    .overflow_hidden()
                    .text_color(theme.muted)
                    .children(caption)
                    .children(what_to_do),
            )
            .child(div().mt(px(16.)).flex().gap(px(8.)).child(no).child(yes));
        (page, tall)
    }
}

/// Words in the middle of the panel.
fn centered(size: f32, line: f32) -> Div {
    div()
        .max_w_full()
        .text_center()
        .text_size(px(size))
        .line_height(px(line))
}
