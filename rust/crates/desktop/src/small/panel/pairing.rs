//! The panel without a phone: it does what the window's Connect screen does, so that a phone
//! can be connected without the window. The code to scan with "Copy link", that phones nearby
//! are being looked for, each of them with "Connect", and then the number to compare.
//!
//! Everything it says and does is the Connect screen's (`screens/connect/small.rs`): the same
//! sentences for no network, for a network that may not be searched, for a phone that
//! disconnected and for a pairing that failed, and the same answers. An answer about the number
//! goes through `Panel::answer_number`, which doesn't take one in the first half second.
//! Neither answer ever has the keyboard by itself.

use gpui::{Context, Div, Role, SharedString, Stateful, Window, div, prelude::*, px};
use syncbridge_core::net::Found;

use super::{Panel, small_phone};
use crate::material::Roles;
use crate::permissions::Permission;
use crate::screens::connect::{Pairing, Step, waiting_mark};
use crate::small::bubble::count_lines;
use crate::small::wide;
use crate::theme::{Theme, role};
use crate::ui::{
    RowKind, Shape, Type, artwork, behind_code, button, button_with_icon, flat_handset, in_groups,
    on, pressed_button, primary_button, shaped, spinning,
};

/// How big the code is, and the white card around it.
const CODE: f32 = 168.;
const CARD: f32 = CODE + 2. * 12.;
/// A button of the ordinary size, and one phone nearby.
const BUTTON: f32 = 28.;
const PHONE: f32 = 40.;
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
    /// It's looking, and lists what it found.
    Looking,
    /// Nothing can be looked for right now, and the sentence over the code says why.
    Nothing,
}

pub(super) fn under(opens_settings: bool, is_looking: bool) -> Under {
    if opens_settings {
        Under::OpenSettings
    } else if is_looking {
        Under::Looking
    } else {
        Under::Nothing
    }
}

/// How tall the page with the code is: the title, the sentence under it on so many lines, the
/// code, "Copy link", and what's under that, with so many phones nearby.
pub(super) fn code_height(sentence_lines: f32, under: Under, phones: usize, has_more: bool) -> f32 {
    let under = match under {
        Under::OpenSettings => 12. + BUTTON,
        Under::Looking => {
            let more = if has_more { 6. + 15. } else { 0. };
            12. + 16. + phones as f32 * (8. + PHONE) + more
        }
        Under::Nothing => 0.,
    };
    20. + 2. + 16. * sentence_lines + 12. + CARD + 10. + BUTTON + under + PRETEND
}

/// How tall the page with the number is: the phone, the number once there's one, the question
/// on so many lines, the lines under it, and the answers.
pub(super) fn number_height(has_number: bool, title_lines: f32, lines_under: f32) -> f32 {
    let number = if has_number { 12. + 40. } else { 0. };
    44. + number + 12. + 20. * title_lines + 2. + 16. * lines_under + 16. + 32.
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
            (None, Some(roles)) => self.material_code(theme, roles, says, window, cx),
            (Some(step), None) => self.number(theme, says, step, window, cx),
            (None, None) => self.code(theme, says, window, cx),
        };
        let page = page.id("pairing").role(Role::Group).aria_label(spoken);
        (page, tall, number)
    }

    /// How many lines these words take across the panel.
    fn lines_of(&self, words: &str, size: f32, window: &Window) -> f32 {
        let lines = count_lines(words, size, self.room(), window) as f32;
        lines.clamp(1., MOST_LINES)
    }

    /// The code, and under it the phones nearby.
    fn code(
        &self,
        theme: &Theme,
        says: Pairing,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> (Div, f32) {
        let under = under(says.opens_settings, says.is_looking);
        let found = if under == Under::Looking {
            says.found.as_slice()
        } else {
            &[]
        };
        let more = says.more.filter(|_| under == Under::Looking);
        let sentence_lines = self.lines_of(&says.caption, 12., window);
        let tall = code_height(sentence_lines, under, found.len(), more.is_some());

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
            Under::Looking => {
                let looking = div()
                    .mt(px(12.))
                    .h(px(16.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap(px(8.))
                    .text_size(px(12.))
                    .text_color(theme.muted)
                    .child(waiting_mark(theme))
                    .child("Looking for phones nearby");
                let phones: Vec<_> = found
                    .iter()
                    .map(|phone| self.nearby(theme, phone, cx))
                    .collect();
                div()
                    .child(looking)
                    .children(phones)
                    .children(more.map(|more| {
                        div()
                            .mt(px(6.))
                            .text_center()
                            .text_size(px(12.))
                            .line_height(px(15.))
                            .text_color(theme.muted)
                            .child(more)
                    }))
            }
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

    /// One phone nearby, with the button that asks it.
    fn nearby(&self, theme: &Theme, phone: &Found, cx: &mut Context<Self>) -> Div {
        let asked = phone.clone();
        let connect = on(theme.raised, theme, button(theme, "Connect"))
            .id(SharedString::from(format!("connect {}", phone.fingerprint)))
            .aria_label(format!("Connect to {}", phone.name))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.connect
                    .update(cx, |connect, cx| connect.ask(&asked, cx));
            }));
        div()
            .flex_none()
            .mt(px(8.))
            .h(px(PHONE))
            .flex()
            .items_center()
            .gap(px(10.))
            .child(artwork("device-mobile", 24., theme.accent))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .truncate()
                            .line_height(px(16.))
                            .child(phone.name.clone()),
                    )
                    .child(
                        div()
                            .truncate()
                            .text_size(px(12.))
                            .line_height(px(15.))
                            .text_color(theme.muted)
                            .child("Right here, on this Wi-Fi"),
                    ),
            )
            .child(connect)
    }

    /// A phone is being connected by comparing a number: the number, the question, and its
    /// answers. Before there's a number, only "Cancel".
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
        let tall = number_height(says.number.is_some(), title_lines, lines_under);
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
                .child(centered(12., 16.).child(says.caption.clone()))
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
        let leave = if step == Step::Connecting {
            "Cancel"
        } else {
            "No"
        };
        let refused = seen.clone();
        let no = wide(on(theme.raised, theme, button(theme, leave)))
            .id(SharedString::from(format!("panel {leave} to {named}")))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.answer_number(false, refused.clone(), cx);
            }));
        let yes = match step {
            Step::Connecting => None,
            Step::Comparing => Some(
                wide(on(
                    theme.raised,
                    theme,
                    primary_button(theme, "Yes, they match"),
                ))
                .id(SharedString::from(format!("panel yes to {named}")))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.answer_number(true, seen.clone(), cx);
                }))
                .into_any_element(),
            ),
            Step::Waiting => {
                Some(wide(pressed_button(theme, "Yes, they match")).into_any_element())
            }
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
            .child(div().mt(px(16.)).flex().gap(px(8.)).child(no).children(yes));
        (page, tall)
    }
}

/// The same two pages in Material, with its own measures: a title of 24 and lines of 20, the
/// code on a card with 16 around it, buttons 40 high, and phones nearby as rows of a group.
const M_CARD: f32 = CODE + 2. * 16.;
const M_BUTTON: f32 = 40.;
const M_PHONE: f32 = 60.;
const M_LOOKING: f32 = 22.;
/// The phone in its shape while a number is compared, and the number's own box.
const M_SHAPE: f32 = 56.;
const M_NUMBER: f32 = 48.;
const M_PRETEND: f32 = if cfg!(debug_assertions) {
    10. + M_BUTTON
} else {
    0.
};

pub(super) fn material_code_height(
    sentence_lines: f32,
    under: Under,
    phones: usize,
    has_more: bool,
) -> f32 {
    let under = match under {
        Under::OpenSettings => 12. + M_BUTTON,
        Under::Looking => {
            // The rows are one group, with 2 between them.
            let rows = phones as f32;
            let group = if phones > 0 {
                12. + rows * M_PHONE + (rows - 1.) * 2.
            } else {
                0.
            };
            let more = if has_more { 6. + 20. } else { 0. };
            12. + M_LOOKING + group + more
        }
        Under::Nothing => 0.,
    };
    24. + 20. * sentence_lines + 12. + M_CARD + 10. + M_BUTTON + under + M_PRETEND
}

pub(super) fn material_number_height(has_number: bool, title_lines: f32, lines_under: f32) -> f32 {
    let number = if has_number { 12. + M_NUMBER } else { 0. };
    M_SHAPE + number + 12. + 24. * title_lines + 20. * lines_under + 16. + M_BUTTON
}

impl Panel {
    /// The code in Material: on white with rounder corners, "Copy link" with its icon, a small
    /// shape that turns while phones are looked for, and those nearby as rows of a group.
    fn material_code(
        &self,
        theme: &Theme,
        roles: &'static Roles,
        says: Pairing,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> (Div, f32) {
        let under = under(says.opens_settings, says.is_looking);
        let found = if under == Under::Looking {
            says.found.as_slice()
        } else {
            &[]
        };
        let more = says.more.filter(|_| under == Under::Looking);
        let sentence_lines = self.lines_of(&says.caption, 14., window);
        let tall = material_code_height(sentence_lines, under, found.len(), more.is_some());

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
            Under::Looking => {
                // The shape turns only here, where phones are being looked for.
                let looking = div()
                    .mt(px(12.))
                    .h(px(M_LOOKING))
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap(px(10.))
                    .text_color(theme.muted)
                    .child(spinning(Shape::Cookie6, M_LOOKING, theme.accent, window))
                    .child("Looking for phones nearby");
                let rows: Vec<_> = found
                    .iter()
                    .map(|phone| {
                        let row = self.material_nearby(theme, roles, phone, cx);
                        (row.into_any_element(), RowKind::Row)
                    })
                    .collect();
                let group =
                    (!rows.is_empty()).then(|| div().mt(px(12.)).children(in_groups(theme, rows)));
                div()
                    .child(looking)
                    .children(group)
                    .children(more.map(|more| {
                        div()
                            .mt(px(6.))
                            .h(px(20.))
                            .text_center()
                            .text_color(theme.muted)
                            .child(more)
                    }))
            }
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

    /// One phone nearby as a row of the group: the phone in its shape, its name, and the
    /// button that asks it.
    fn material_nearby(
        &self,
        theme: &Theme,
        roles: &Roles,
        phone: &Found,
        cx: &mut Context<Self>,
    ) -> Div {
        let asked = phone.clone();
        let shape = shaped(Shape::Cookie9, 40., role(roles.primary_container)).child(flat_handset(
            24.,
            role(roles.on_primary_container),
            theme.accent,
        ));
        let connect = on(theme.frame, theme, primary_button(theme, "Connect"))
            .id(SharedString::from(format!("connect {}", phone.fingerprint)))
            .aria_label(format!("Connect to {}", phone.name))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.connect
                    .update(cx, |connect, cx| connect.ask(&asked, cx));
            }));
        div()
            .h(px(M_PHONE))
            .flex()
            .items_center()
            .gap(px(12.))
            .child(shape)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(Type::BodyLarge.of(phone.name.clone()).truncate())
                    .child(
                        Type::BodyMedium
                            .of("Right here, on this Wi-Fi")
                            .truncate()
                            .text_color(theme.muted),
                    ),
            )
            .child(connect)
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
        let tall = material_number_height(says.number.is_some(), title_lines, lines_under);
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
                .child(div().max_w_full().text_center().child(says.caption.clone()))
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
        let leave = if step == Step::Connecting {
            "Cancel"
        } else {
            "No"
        };
        let refused = seen.clone();
        let no = on(theme.raised, theme, button(theme, leave))
            .id(SharedString::from(format!("panel {leave} to {named}")))
            .flex_1()
            .min_w_0()
            .on_click(cx.listener(move |this, _, _, cx| {
                this.answer_number(false, refused.clone(), cx);
            }));
        let yes = match step {
            Step::Connecting => None,
            Step::Comparing => Some(
                on(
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
            ),
            Step::Waiting => Some(
                pressed_button(theme, "Yes, they match")
                    .flex_1()
                    .min_w_0()
                    .px(px(10.))
                    .into_any_element(),
            ),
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
            .child(div().mt(px(16.)).flex().gap(px(8.)).child(no).children(yes));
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
