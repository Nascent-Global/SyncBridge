//! The sidebar in Material: its navigation drawer. The phone is a card on top, in its shape,
//! with its name, how it stands, and the two things that are done with the phone itself. Then
//! the four parts, with a round ground behind the chosen one, and Settings last.

use std::time::Duration;

use gpui::{Context, Div, Role, div, prelude::*, px};

use super::header;
use crate::alerts::{battery_says, is_low};
use crate::app::SyncBridge;
use crate::material::Roles;
use crate::screens::{NOTHING_KEPT, RingButton, Screen, Whereabouts};
use crate::theme::{EXPANDED, Theme, role};
use crate::ui::{
    Shape, Type, button_with_icon, danger_button, drawn_battery, flat_handset, on, primary_button,
    turning,
};

/// How long the phone's shape takes to turn into the next one. It doesn't bounce.
pub const TURNING: Duration = Duration::from_millis(400);

/// The shape behind the phone, and its colour: scalloped in the live colour while it's here or
/// being looked for, and a plain square in a quiet one while it's away.
pub fn shape_of_phone(is_away: bool, roles: &Roles) -> (Shape, gpui::Hsla) {
    if is_away {
        (Shape::Square, role(roles.highest))
    } else {
        (Shape::Cookie9, role(roles.primary_container))
    }
}

/// The line under the phone's name, while nothing is said about ringing and no battery is
/// known: what it means that it's away, or being looked for.
fn stands(whereabouts: Whereabouts) -> Option<&'static str> {
    match whereabouts {
        Whereabouts::Here => None,
        Whereabouts::Looking => Some("It connects by itself"),
        Whereabouts::Away => Some(NOTHING_KEPT),
    }
}

impl SyncBridge {
    /// `away` goes from 0 to 1 while the phone's shape turns into the one it has when it's
    /// away.
    pub(super) fn drawer(
        &self,
        theme: &Theme,
        roles: &'static Roles,
        away: f32,
        cx: &mut Context<Self>,
    ) -> Div {
        let rows = Screen::FEATURES.map(|screen| self.nav_row(theme, screen, cx));
        div()
            .flex_none()
            .w(px(EXPANDED))
            .h_full()
            .px(px(12.))
            .pb(px(12.))
            .flex()
            .flex_col()
            .child(header::header())
            .child(self.phone_card(theme, roles, away, cx))
            // Takes the leftover height, and scrolls when the window is short.
            .child(
                div()
                    .id("features")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .children(rows),
            )
            .child(self.nav_row(theme, Screen::Settings, cx))
    }

    fn phone_card(
        &self,
        theme: &Theme,
        roles: &'static Roles,
        away: f32,
        cx: &mut Context<Self>,
    ) -> Div {
        let card = div()
            .flex_none()
            .mb(px(12.))
            .p(px(14.))
            .rounded(px(20.))
            .bg(theme.pane);
        let Some(phone) = &self.last_phone else {
            return card;
        };
        let files = self.files.read(cx);
        let whereabouts = files.whereabouts();
        let about_ring = files.ring_state().says();
        let battery = self.phone_battery.filter(|_| about_ring.is_none());
        let state_color = match battery {
            Some(battery) if is_low(battery) => theme.danger,
            _ => theme.muted,
        };
        // Lit while it's here. Away, the phone in the drawing is as quiet as its shape.
        let (body, screen) = if away > 0.5 {
            (theme.muted, theme.line)
        } else {
            (role(roles.on_primary_container), theme.accent)
        };
        let drawing = turning(
            shape_of_phone(false, roles),
            shape_of_phone(true, roles),
            away,
            52.,
        )
        .child(flat_handset(30., body, screen));
        let stands = about_ring.or(stands(whereabouts).filter(|_| battery.is_none()));
        // Words in a row can only go onto a second line inside something that may get
        // narrower than they are. Bare in the row, "Nothing is kept for later" ran out over
        // the card's edge in a font that's wider than a Mac's.
        let wraps = |words: gpui::SharedString| div().min_w_0().child(words);
        let words = div()
            .flex_1()
            .min_w_0()
            // "(name) is away" has room for a second line, so those words aren't lost. A
            // name that's longer than that is cut at its end.
            .child(
                Type::TitleMedium
                    .of(self.about_phone(phone, cx))
                    .line_clamp(2)
                    .text_ellipsis(),
            )
            .child(
                Type::BodyMedium
                    .on(div())
                    .min_h(px(20.))
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .text_color(state_color)
                    .children(stands.map(|stands| wraps(stands.into())))
                    .children(battery.map(|(percent, _)| drawn_battery(state_color, percent)))
                    .children(battery.map(|battery| wraps(battery_says(battery).into()))),
            );

        let ring = self.has_ring_button(cx).then(|| {
            let is = files.ring_button();
            let name = is.name();
            let ring = |this: &mut Self, cx: &mut Context<Self>| {
                this.files
                    .update(cx, |files, cx| files.press_ring_button(cx));
            };
            match is {
                RingButton::Stop => on(theme.pane, theme, primary_button(theme, name))
                    .w_full()
                    .on_click(cx.listener(move |this, _, _, cx| ring(this, cx))),
                RingButton::Ring { can_press: true } => on(
                    theme.pane,
                    theme,
                    button_with_icon(theme, "notifications", name),
                )
                .w_full()
                .on_click(cx.listener(move |this, _, _, cx| ring(this, cx))),
                // It stays in its place, dimmed, and the keyboard passes it by.
                RingButton::Ring { can_press: false } => div()
                    .id(name)
                    .role(Role::Button)
                    .aria_label(format!("{name}. It can’t be pressed right now"))
                    .w_full()
                    .h(px(40.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .bg(theme.control)
                    .text_color(role(roles.on_secondary_container))
                    .opacity(0.38)
                    .child(Type::LabelLarge.of(name)),
            }
        });
        let leave = on(theme.pane, theme, danger_button(theme, "Disconnect"))
            .w_full()
            .on_click(cx.listener(|this, _, _, cx| this.ask_to_disconnect(true, cx)));
        card.child(
            div()
                .mb(px(12.))
                .flex()
                .items_center()
                .gap(px(12.))
                .child(drawing)
                .child(words),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(8.))
                .children(ring)
                .child(leave),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::SETS;

    #[test]
    fn the_phone_has_a_shape_for_each_state() {
        let roles = &SETS[1][0];
        // Here, or still being looked for: scalloped, in the live colour's container.
        let (shape, color) = shape_of_phone(false, roles);
        assert_eq!(shape, Shape::Cookie9);
        assert_eq!(color, role(roles.primary_container));
        // Away: a plain square in a quiet colour, so it's told apart by its shape too.
        let (shape, color) = shape_of_phone(true, roles);
        assert_eq!(shape, Shape::Square);
        assert_eq!(color, role(roles.highest));
    }

    #[test]
    fn the_line_under_the_name_says_what_the_state_means() {
        assert_eq!(stands(Whereabouts::Here), None);
        assert_eq!(stands(Whereabouts::Looking), Some("It connects by itself"));
        assert_eq!(stands(Whereabouts::Away), Some("Nothing is kept for later"));
    }
}
