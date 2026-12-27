//! The Connect screen in Material. Everything it says and does is the screen's own: only how
//! it's drawn is different. The code is on white inside a scalloped shape, with what to do
//! beside it and the phones nearby as rows of a group. While a phone is being connected by
//! comparing a number, the phone in its shape with the number under it, and the two answers.

use gpui::{Context, Div, SharedString, Window, div, prelude::*, px, svg};
use syncbridge_core::net::Found;

use super::{ConnectScreen, Pairing, Step, waiting_mark};
use crate::material::Roles;
use crate::permissions::Permission;
use crate::theme::{Theme, role};
use crate::ui::{
    RowKind, Shape, Type, behind_code, button, button_with_icon, flat_handset, group, in_groups,
    line, on, pressed_button, primary_button, shaped, turning, window_drag_area,
};

/// How big the code is here, and the shape around its white card.
const CODE: f32 = 208.;
const AROUND_CODE: f32 = 320.;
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
            None => self.code_page(theme, roles, says, title, cx),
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

    /// The code, and beside it what to do with it and the phones nearby.
    fn code_page(
        &self,
        theme: &'static Theme,
        roles: &'static Roles,
        says: Pairing,
        title: String,
        cx: &mut Context<Self>,
    ) -> Div {
        // The card is white in every look, because the code is on it.
        let card = div()
            .flex_none()
            .size(px(CODE + 32.))
            .p(px(16.))
            .rounded(px(28.))
            .bg(behind_code())
            .children(self.code(CODE));
        let code = shaped(Shape::Cookie12, AROUND_CODE, role(roles.primary_container)).child(card);

        let copy = says.link.map(|is_copied| {
            let words = if is_copied { "Copied" } else { "Copy link" };
            on(theme.pane, theme, button_with_icon(theme, "copy", words))
                .id("copy link")
                .on_click(cx.listener(|this, _, _, cx| this.copy_link(cx)))
        });
        let under = if says.opens_settings {
            let settings = on(theme.pane, theme, button(theme, "Open settings"))
                .on_click(|_, _, cx| Permission::LocalNetwork.open_settings(cx));
            div().mt(px(12.)).flex().child(settings)
        } else if says.is_looking {
            let mut lines = vec![(group(theme, "Nearby").into_any_element(), RowKind::Label)];
            for phone in &says.found {
                let row = self.nearby_row(theme, roles, phone, cx);
                lines.push((row.into_any_element(), RowKind::Row));
            }
            let looking = says.found.is_empty().then(|| {
                div()
                    .px(px(16.))
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .text_color(theme.muted)
                    .child(waiting_mark(theme))
                    .child("Looking for phones nearby")
            });
            let more = says.more.map(|more| {
                div()
                    .mt(px(8.))
                    .px(px(16.))
                    .text_color(theme.muted)
                    .child(more)
            });
            div()
                .children(in_groups(theme, lines))
                .children(looking)
                .children(more)
        } else {
            div()
        };
        let beside = div()
            .w(px(320.))
            .min_w_0()
            .child(Type::HeadlineLarge.of(title))
            .child(
                Type::BodyLarge
                    .of(says.caption)
                    .mt(px(8.))
                    .mb(px(20.))
                    .text_color(theme.muted),
            )
            .child(div().flex().children(copy))
            .child(under);
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .items_center()
            .justify_center()
            .gap(px(40.))
            .child(code)
            .child(beside)
    }

    /// One phone nearby as a row: the phone in its shape, its name, and the button that asks.
    fn nearby_row(
        &self,
        theme: &Theme,
        roles: &Roles,
        phone: &Found,
        cx: &mut Context<Self>,
    ) -> Div {
        let asked = phone.clone();
        let shape = shaped(Shape::Cookie9, 44., role(roles.primary_container)).child(flat_handset(
            26.,
            role(roles.on_primary_container),
            theme.accent,
        ));
        let connect = on(theme.frame, theme, button(theme, "Connect"))
            .id(SharedString::from(format!("connect {}", phone.fingerprint)))
            .aria_label(format!("Connect to {}", phone.name))
            .on_click(cx.listener(move |this, _, _, cx| this.ask(&asked, cx)));
        let here = Some("Right here, on this Wi-Fi".into());
        // The shape goes in front of the words, so the row is put together here.
        div().flex().items_center().gap(px(16.)).child(shape).child(
            line(theme, phone.name.clone(), here)
                .flex_1()
                .min_w_0()
                .child(connect),
        )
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
                .flex()
                .items_center()
                .justify_center()
                .gap(px(8.))
                .opacity(clear)
                .text_color(theme.muted)
                .children(is_waiting.then(|| waiting_mark(theme)))
                .child(Type::BodyLarge.of(says.caption.clone()))
        });
        let what_to_do = (!says.what_to_do.is_empty()).then(|| {
            Type::BodyLarge
                .of(says.what_to_do.clone())
                .opacity(clear)
                .text_color(theme.muted)
        });

        // What's on the screen now is what the answers are about. The number is part of what
        // "Yes, they match" is called, so that a yes to one is never a yes to the next.
        let seen = says.number.clone();
        let named = seen.clone().unwrap_or_default();
        let leave = if step == Step::Connecting {
            "Cancel"
        } else {
            "No"
        };
        let no = on(theme.pane, theme, button(theme, leave))
            .min_w(px(120.))
            .on_click(cx.listener(move |this, _, _, cx| this.refuse(seen.as_deref(), cx)));
        let yes = match step {
            Step::Connecting => None,
            Step::Comparing => {
                let agreed = named.clone();
                Some(
                    on(theme.pane, theme, primary_button(theme, "Yes, they match"))
                        .id(SharedString::from(format!("yes to {named}")))
                        .on_click(cx.listener(move |this, _, _, cx| this.agree(&agreed, cx)))
                        .into_any_element(),
                )
            }
            Step::Waiting => Some(pressed_button(theme, "Yes, they match").into_any_element()),
        };
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .text_center()
            .child(phone)
            .children(number)
            .child(Type::HeadlineSmall.of(says.title).mt(px(20.)).max_w_full())
            .children(caption)
            .children(what_to_do)
            .child(div().mt(px(28.)).flex().gap(px(8.)).child(no).children(yes))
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
