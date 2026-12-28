//! The Connect screen in Material. Everything it says and does is the screen's own: only how
//! it's drawn is different. The code is on white inside a scalloped shape, with what to do
//! beside it. While a phone is being connected by comparing a number, the phone in its shape
//! with the number under it, and the two answers.

use gpui::{Context, Div, SharedString, Window, div, prelude::*, px, svg};

use super::{ConnectScreen, Pairing, Step, waiting_mark};
use crate::material::Roles;
use crate::permissions::Permission;
use crate::theme::{Theme, role};
use crate::ui::{
    Shape, Type, behind_code, button, button_with_icon, flat_handset, on, pressed_button,
    primary_button, shaped, spinning, turning, window_drag_area,
};

/// How big the code is here, and the shape around its white card.
const CODE: f32 = 196.;
const AROUND_CODE: f32 = 300.;
/// The phone in its shape while a number is compared.
const PHONE: f32 = 120.;

/// The shape behind the phone while it's being connected: plain until there's a number to
/// compare, and then the one the phone has in the sidebar once it's here.
pub(super) fn shape_while_asking(has_number: bool) -> Shape {
    if has_number {
        Shape::Cookie9
    } else {
        Shape::Circle
    }
}

/// What's on the page, in the middle of the room under the window's name. In a window too low
/// for it, it starts at the top and the page scrolls, so the answers can always be reached.
fn in_the_middle(id: &'static str, page: Div) -> Div {
    // The room around it is shared out above and below only while there is some.
    let page = page.flex_none().w_full().my_auto();
    let scrolls = div()
        .id(id)
        .size_full()
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .child(page);
    div().flex_1().min_h_0().child(scrolls)
}

impl ConnectScreen {
    pub(super) fn in_material(
        &mut self,
        theme: &'static Theme,
        roles: &'static Roles,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let is_blocked = self.known.read(cx).is_blocked();
        let says = self.pairing(is_blocked);
        // The window greets by name, which the panel under the icon has no room for.
        let [title, _, _] = self.text(is_blocked);
        let body = match says.step {
            Some(step) => self.number_page(theme, roles, says, step, window, cx),
            None => self.code_page(theme, roles, says, title, window, cx),
        };
        let name = div()
            .flex_none()
            .h(px(36.))
            .flex()
            .items_center()
            .justify_center()
            .gap(px(8.))
            .child(
                svg()
                    .path("windows/mark.svg")
                    .size(px(20.))
                    .flex_none()
                    .text_color(theme.accent),
            )
            .child(Type::TitleMedium.of("SyncBridge"));
        let screen = window_drag_area()
            .relative()
            .size_full()
            .pt(px(8.))
            .px(px(24.))
            .pb(px(24.))
            .flex()
            .flex_col()
            .child(name)
            .child(body);
        #[cfg(debug_assertions)]
        let screen = screen.child(
            div().absolute().left(px(16.)).bottom(px(12.)).child(
                on(
                    theme.pane,
                    theme,
                    button(theme, "Debug: connect a pretend phone"),
                )
                .on_click(cx.listener(|this, _, _, cx| this.connect_pretend_phone(cx))),
            ),
        );
        screen
    }

    /// The code alone, as round 17 has it, in the shape that the first start's drawing had:
    /// beside it the title, one line about how a phone connects without scanning, with the
    /// small shape that turns while this computer can be found, and "Copy link". No phones
    /// are listed. Where something has to be said, it's under the title. Where the local
    /// network isn't allowed, that's the title, the code is faint, and the one button opens
    /// the settings.
    fn code_page(
        &self,
        theme: &'static Theme,
        roles: &'static Roles,
        says: Pairing,
        title: String,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let is_refused = says.opens_settings;
        // The card is white in every look, because the code is on it.
        let card = div()
            .flex_none()
            .size(px(CODE + 32.))
            .p(px(16.))
            .rounded(px(28.))
            .bg(behind_code())
            .when(is_refused, |card| card.opacity(0.25))
            .children(self.code(CODE));
        let code = shaped(Shape::Cookie12, AROUND_CODE, role(roles.primary_container)).child(card);

        let beside = div().w(px(310.)).min_w_0();
        let beside = if is_refused {
            // What's wrong, where it is, and the button that opens it.
            let (wrong, where_it_is) = match says.caption.split_once(". ") {
                Some((wrong, where_it_is)) => (wrong.to_owned(), Some(where_it_is.to_owned())),
                None => (says.caption.clone(), None),
            };
            let settings = on(theme.pane, theme, primary_button(theme, "Open settings"))
                .on_click(|_, _, cx| Permission::LocalNetwork.open_settings(cx));
            beside
                .child(Type::HeadlineSmall.of(wrong))
                .children(where_it_is.map(|where_it_is| {
                    Type::BodyLarge
                        .of(where_it_is)
                        .mt(px(8.))
                        .text_color(theme.muted)
                }))
                .child(div().mt(px(20.)).flex().child(settings))
        } else {
            let copy = says.link.map(|is_copied| {
                let words = if is_copied { "Copied" } else { "Copy link" };
                on(theme.pane, theme, button_with_icon(theme, "copy", words))
                    .id("copy link")
                    .on_click(cx.listener(|this, _, _, cx| this.copy_link(cx)))
            });
            // The sentence that only says what the line under it says is left out.
            let sentence = Some(says.caption).filter(|_| !says.is_plain);
            // The shape turns only here, while this computer can be found by a phone, and
            // stands still under "Reduce motion".
            let way = says.other_way.map(|way| {
                div()
                    .mt(px(12.))
                    .flex()
                    .gap(px(10.))
                    .child(div().pt(px(2.)).child(spinning(
                        Shape::Cookie6,
                        20.,
                        theme.accent,
                        window,
                    )))
                    .child(Type::BodyLarge.of(way).min_w_0().text_color(theme.muted))
            });
            beside
                .child(Type::HeadlineLarge.of(title))
                .children(sentence.map(|sentence| {
                    Type::BodyLarge
                        .of(sentence)
                        .mt(px(8.))
                        .text_color(theme.muted)
                }))
                .children(way)
                .child(div().mt(px(24.)).flex().children(copy))
        };
        // In a window too narrow for both, the words go under the code.
        let page = div()
            .flex()
            .flex_wrap()
            .items_center()
            .justify_center()
            .gap(px(40.))
            .child(code)
            .child(beside);
        in_the_middle("code page", page)
    }

    /// The shape behind the phone that's being connected, this big, on its way from the plain
    /// one to the scalloped one. The panel under the icon has the same, smaller.
    pub fn phone_in_shape(
        &self,
        theme: &Theme,
        roles: &Roles,
        size: f32,
        window: &Window,
        cx: &gpui::App,
    ) -> Div {
        let turned = self.shape.follow(window, cx);
        let quiet = (shape_while_asking(false), theme.grey);
        let live = (shape_while_asking(true), role(roles.primary_container));
        turning(quiet, live, turned, size)
    }

    /// A phone is being connected by comparing a number.
    fn number_page(
        &self,
        theme: &'static Theme,
        roles: &'static Roles,
        says: Pairing,
        step: Step,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let is_waiting = step == Step::Waiting;
        // That a yes was taken fades in, also under "Reduce motion".
        let clear = if is_waiting {
            self.taken.fade(window)
        } else {
            1.
        };
        // The shape turns into the scalloped one when the number comes. Under "Reduce motion"
        // it's the other one at once.
        let phone = self
            .phone_in_shape(theme, roles, PHONE, window, cx)
            .child(flat_handset(
                64.,
                role(roles.on_primary_container),
                theme.accent,
            ));
        let number = says.number.clone().map(|number| {
            div()
                .mt(px(20.))
                .px(px(28.))
                .py(px(8.))
                .rounded(px(28.))
                .bg(theme.frame)
                .child(Type::Display.of(number))
        });
        let caption = (!says.caption.is_empty()).then(|| {
            div()
                .mt(px(4.))
                .max_w_full()
                .flex()
                .items_center()
                .justify_center()
                .gap(px(8.))
                .opacity(clear)
                .text_color(theme.muted)
                .children(is_waiting.then(|| waiting_mark(theme)))
                // Beside the mark the words can go onto a second line.
                .child(Type::BodyLarge.of(says.caption.clone()).min_w_0())
        });
        let what_to_do = (!says.what_to_do.is_empty()).then(|| {
            Type::BodyLarge
                .of(says.what_to_do.clone())
                .opacity(clear)
                .text_color(theme.muted)
        });

        // What's on the screen now is what the answers are about. The number is part of what
        // "Yes, they match" is called, so that a yes to one is never a yes to the next.
        let named = says.number.clone().unwrap_or_default();
        let seen = named.clone();
        let no = on(theme.pane, theme, button(theme, "No"))
            .min_w(px(120.))
            .on_click(cx.listener(move |this, _, _, cx| this.refuse(&seen, cx)));
        let yes = match step {
            Step::Comparing => {
                let agreed = named.clone();
                on(theme.pane, theme, primary_button(theme, "Yes, they match"))
                    .id(SharedString::from(format!("yes to {named}")))
                    .on_click(cx.listener(move |this, _, _, cx| this.agree(&agreed, cx)))
                    .into_any_element()
            }
            Step::Waiting => pressed_button(theme, "Yes, they match").into_any_element(),
        };
        // In a window too narrow for both answers, one goes under the other.
        let answers = div()
            .mt(px(28.))
            .max_w_full()
            .flex()
            .flex_wrap()
            .justify_center()
            .gap(px(8.))
            .child(no)
            .child(yes);
        let page = div()
            .flex()
            .flex_col()
            .items_center()
            .text_center()
            .child(phone)
            .children(number)
            .child(Type::HeadlineSmall.of(says.title).mt(px(20.)).max_w_full())
            .children(caption)
            .children(what_to_do)
            .child(answers);
        in_the_middle("number page", page)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_phone_gets_its_shape_when_there_is_a_number() {
        // Still connecting: nothing to compare yet, and a plain shape.
        assert_eq!(shape_while_asking(false), Shape::Circle);
        // The number is there: the shape the phone has in the sidebar once it's here.
        assert_eq!(shape_while_asking(true), Shape::Cookie9);
    }
}
