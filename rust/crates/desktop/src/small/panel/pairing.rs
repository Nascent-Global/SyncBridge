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

/// The same two pages in Material, in the compact panel's measures (`design/desktop/round17.py`,
/// `alone_panel` and `number_panel`): a title of 24 and lines of 20, the code on a white card
/// with 10 around it, and everything to press 32 high. They're as tall as what's on them and
/// measured once they're drawn (`Panel::region`), so these only count what the panel opens with.
const M_CARD: f32 = CODE + 2. * 10.;
const M_BUTTON: f32 = 32.;
/// The small shape that turns beside the line about the other way, and the room between the
/// two.
const M_LOOKING: f32 = 20.;
const M_MARK: f32 = M_LOOKING + 8.;
/// The phone in its shape beside the number that's compared.
const M_SHAPE: f32 = 44.;
const M_PRETEND: f32 = if cfg!(debug_assertions) {
    10. + M_BUTTON
} else {
    0.
};

/// The code's page: its title, the sentence under it if something has to be said, the code,
/// one button, and the line about the other way. Where the local network isn't allowed, the
/// sentence that says so is the title, and the button opens the settings.
pub(super) fn material_code_height(sentence_lines: f32, under: Under, way_lines: f32) -> f32 {
    let top = match under {
        Under::OpenSettings => 20. * sentence_lines,
        _ if sentence_lines > 0. => 24. + 2. + 20. * sentence_lines,
        _ => 24.,
    };
    let way = match under {
        Under::OtherWay => 8. + 20. * way_lines,
        _ => 0.,
    };
    top + 8. + M_CARD + 8. + M_BUTTON + way + M_PRETEND
}

/// The number's page: the phone beside the number, the question on so many lines, the lines
/// under it, and the answers.
pub(super) fn material_number_height(title_lines: f32, lines_under: f32) -> f32 {
    M_SHAPE + 10. + 24. * title_lines + 16. * lines_under + 12. + M_BUTTON
}

/// A second line: 12 on 16, and not heavier than what it's about.
fn second(theme: &Theme) -> Div {
    Type::LabelMedium
        .on(div())
        .font_weight(gpui::FontWeight::NORMAL)
        .text_color(theme.muted)
}

impl Panel {
    /// The code in Material: its title, the code on white, "Copy link", and one line about how
    /// a phone connects without scanning, with the small shape that turns while this computer
    /// can be found. No phones are listed. Where something has to be said (no network, too
    /// many asked, a phone that disconnected), it's under the title. Where the local network
    /// isn't allowed, that's the title, the code is faint, and the one button opens the
    /// settings.
    fn material_code(
        &self,
        theme: &Theme,
        says: Pairing,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> (Div, f32) {
        let under = under(says.opens_settings, says.other_way.is_some());
        let is_refused = under == Under::OpenSettings;
        let way = says.other_way.filter(|_| under == Under::OtherWay);
        // The sentence that only says what the line under the code says is left out.
        let sentence = Some(says.caption).filter(|_| !says.is_plain || is_refused);
        let sentence_lines = sentence
            .as_ref()
            .map_or(0., |sentence| self.lines_of(sentence, 14., window));
        let way_lines = way
            .as_ref()
            .map_or(0., |way| self.lines_beside(way, 14., M_MARK, window));
        let tall = material_code_height(sentence_lines, under, way_lines);

        // The card is white in every look, because the code is on it.
        let card = div()
            .flex_none()
            .size(px(M_CARD))
            .p(px(10.))
            .rounded(px(16.))
            .bg(behind_code())
            .children(self.connect.read(cx).code(CODE));
        let small = |button: Stateful<Div>| button.h(px(M_BUTTON)).px(px(12.)).gap(px(6.));
        let does = if is_refused {
            let settings = on(theme.raised, theme, primary_button(theme, "Open settings"))
                .on_click(|_, _, cx| Permission::LocalNetwork.open_settings(cx));
            Some(small(settings).into_any_element())
        } else {
            says.link.map(|is_copied| {
                let words = if is_copied { "Copied" } else { "Copy link" };
                small(on(
                    theme.raised,
                    theme,
                    button_with_icon(theme, "copy", words),
                ))
                .id("copy link")
                .on_click(cx.listener(|this, _, _, cx| {
                    this.connect.update(cx, |connect, cx| connect.copy_link(cx));
                }))
                .into_any_element()
            })
        };
        let top = if is_refused {
            // What's wrong is what the page is about.
            div().children(sentence.map(|sentence| Type::LabelLarge.of(sentence).text_center()))
        } else {
            div()
                .child(Type::TitleMedium.of(says.title).text_center())
                .children(sentence.map(|sentence| {
                    Type::BodyMedium
                        .of(sentence)
                        .mt(px(2.))
                        .text_center()
                        .text_color(theme.muted)
                }))
        };
        // The shape turns only here, while this computer can be found by a phone, and stands
        // still under "Reduce motion".
        let way = way.map(|way| {
            div()
                .mt(px(8.))
                .px(px(6.))
                .flex()
                .justify_center()
                .gap(px(8.))
                .child(spinning(Shape::Cookie6, M_LOOKING, theme.accent, window))
                .child(Type::BodyMedium.of(way).min_w_0().text_color(theme.muted))
        });
        let page = div()
            .flex_none()
            .child(top)
            .child(
                div()
                    .mt(px(8.))
                    .flex()
                    .justify_center()
                    .when(is_refused, |code| code.opacity(0.25))
                    .child(card),
            )
            .child(
                div()
                    .mt(px(8.))
                    .min_h(px(M_BUTTON))
                    .flex()
                    .justify_center()
                    .children(does),
            )
            .children(way);
        #[cfg(debug_assertions)]
        let page = page.child(
            div()
                .mt(px(M_PRETEND - M_BUTTON))
                .flex()
                .justify_center()
                .child(
                    small(on(
                        theme.raised,
                        theme,
                        button(theme, "Debug: connect a pretend phone"),
                    ))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.connect
                            .update(cx, |connect, cx| connect.connect_pretend_phone(cx));
                    })),
                ),
        );
        (page, tall)
    }

    /// A phone asks to connect, in Material: the phone in its shape beside the number, the
    /// question on the lines it needs, why it's asked, and the two answers, of which the yes
    /// is the filled one. After the yes that button shows that it was taken, and what the
    /// panel waits for is under the question. "No" stays as the way out, because a phone on an
    /// older SyncBridge still asks its own person.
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
        let lines_under = self.lines_of(&says.caption, 12., window);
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
                24.,
                role(roles.on_primary_container),
                theme.accent,
            ));
        let number = says.number.clone().map(|number| {
            div()
                .flex_none()
                .px(px(16.))
                .py(px(2.))
                .rounded(px(16.))
                .bg(theme.frame)
                .child(Type::HeadlineLarge.of(number))
        });

        // What's on the panel now is what the answers are about. The number is part of what
        // each is called, so the keyboard has to come to every new one.
        let seen = says.number.clone();
        let named = seen.clone().unwrap_or_default();
        let refused = seen.clone();
        let small = |button: Stateful<Div>| button.h(px(M_BUTTON)).px(px(12.)).min_w_0();
        let no = small(on(theme.raised, theme, button(theme, "No")))
            .id(SharedString::from(format!("panel No to {named}")))
            .flex_grow(1.)
            .on_click(cx.listener(move |this, _, _, cx| {
                this.answer_number(false, refused.clone(), cx);
            }));
        let yes = match step {
            Step::Comparing => small(on(
                theme.raised,
                theme,
                primary_button(theme, "Yes, they match"),
            ))
            .id(SharedString::from(format!("panel yes to {named}")))
            .flex_grow(1.7)
            .on_click(cx.listener(move |this, _, _, cx| {
                this.answer_number(true, seen.clone(), cx);
            }))
            .into_any_element(),
            // It's on a quiet ground with a tick, and can't be pressed again.
            Step::Waiting => Type::LabelLarge
                .on(div())
                .id("yes was taken")
                .role(Role::Button)
                .aria_label("Yes, they match, pressed")
                .flex_grow(1.7)
                .min_w_0()
                .h(px(M_BUTTON))
                .px(px(12.))
                .flex()
                .items_center()
                .justify_center()
                .gap(px(6.))
                .rounded_full()
                .whitespace_nowrap()
                .bg(theme.grey)
                .child(crate::ui::icon("check", theme.accent).size(px(18.)))
                .child("Yes, they match")
                .into_any_element(),
        };
        let page = div()
            .flex_none()
            .child(
                div()
                    .min_h(px(M_SHAPE))
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap(px(10.))
                    .child(phone)
                    .children(number),
            )
            .child(Type::TitleMedium.of(says.title).mt(px(10.)).text_center())
            .child(
                second(theme)
                    .text_center()
                    .opacity(clear)
                    .child(says.caption),
            )
            // One goes under the other where there isn't room for both.
            .child(
                div()
                    .mt(px(12.))
                    .flex()
                    .flex_wrap()
                    .gap(px(8.))
                    .child(no)
                    .child(yes),
            );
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
