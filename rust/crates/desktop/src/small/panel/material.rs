//! The panel in Material: the same pages with the same things on them, drawn with Material's
//! parts. The phone in its shape, "Ring my phone" and "Disconnect" side by side, the four parts
//! as a small navigation bar, the cover while the phone is away, the question before
//! disconnecting as a card, and the bottom row. What each of them does is in `panel.rs`, which
//! both looks share.

use gpui::{Context, Div, FontWeight, KeyDownEvent, Role, Stateful, Window, div, prelude::*, px};
use syncbridge_core::Phone;

use super::{GHOST, HEAD, HeadSays, PART, Panel, Part, Sizes, cannot_ring, cover_says, head_says};
use crate::alerts::battery_says;
use crate::app::before_disconnecting;
use crate::material::Roles;
use crate::screens::{RingButton, Screen};
use crate::sidebar::shape_of_phone;
use crate::small::bubble::count_lines;
use crate::theme::{COVER, Theme, role};
use crate::ui::{
    Type, button, button_with_icon, danger_button, drawn_battery, flat_handset, icon, on,
    primary_button, primary_button_with_icon, ring_inside, text_button, turning,
};

/// The phone's shape in the head, and the pill behind a part's icon.
const SHAPE: f32 = 44.;
const PILL: (f32, f32) = (56., 32.);
/// The card with the question before disconnecting: the room inside it, and its corners.
const CARD: (f32, f32) = (16., 20.);

/// How tall the question before disconnecting is, with the room above it: its headline and
/// what it means on so many lines, and the two answers.
pub(super) fn leaving_height(title_lines: f32, means_lines: f32, button: f32) -> f32 {
    14. + CARD.0 + 24. * title_lines + 4. + 20. * means_lines + 14. + button + CARD.0
}

impl Panel {
    /// Which phone, in its shape, and how things stand with it. Under that, "Ring my phone"
    /// and "Disconnect", each as wide as the other.
    pub(super) fn material_head(
        &self,
        theme: &Theme,
        roles: &'static Roles,
        phone: &Phone,
        sizes: Sizes,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let app = self.app.read(cx);
        let files = self.files.read(cx);
        let says = head_says(
            files.whereabouts(),
            files.ring_state().says(),
            files.is_controlled(),
            app.phone_battery,
        );
        let is_away = says == HeadSays::Away;
        // While it's away, the words over the parts say so, and here it's the name and a word.
        let name = if is_away {
            phone.name.clone()
        } else {
            app.about_phone(phone, cx)
        };
        let turned = app.phone_turned(window, cx);
        // Lit while it's here. Away, the phone in the drawing is as quiet as its shape.
        let (body, screen) = if turned > 0.5 {
            (theme.muted, theme.line)
        } else {
            (role(roles.on_primary_container), theme.accent)
        };
        let shape = turning(
            shape_of_phone(false, roles),
            shape_of_phone(true, roles),
            turned,
            SHAPE,
        )
        .child(flat_handset(26., body, screen));
        let line = Type::BodyMedium
            .on(div())
            .flex()
            .items_center()
            .gap(px(6.))
            .overflow_hidden()
            .whitespace_nowrap()
            .text_color(theme.muted);
        // The line has one line's height. Words that are longer than it end in an ellipsis,
        // and aren't cut off in the middle of a letter.
        let cut = |words: gpui::SharedString| div().min_w_0().truncate().child(words);
        let line = match says {
            HeadSays::Words(words) => line.child(cut(words.into())),
            HeadSays::Away => line.child("Away"),
            HeadSays::InUse => line
                .text_color(theme.accent)
                .child(icon("trackpad", theme.accent).size(px(16.)))
                .child("In use"),
            HeadSays::Battery(battery, is_low) => {
                let color = if is_low { theme.danger } else { theme.muted };
                line.text_color(color)
                    .children(battery.map(|(percent, _)| drawn_battery(color, percent)))
                    .children(battery.map(|battery| cut(battery_says(battery).into())))
            }
        };

        // Narrower at their sides than a button is elsewhere, so both fit beside each other.
        // In a window of its own that's too narrow for both, each keeps its words whole and
        // the second goes under the first.
        let wraps = self.is_own_window();
        let narrow = move |button: Stateful<Div>| {
            let button = button.flex_1().px(px(10.)).gap(px(6.));
            if wraps { button } else { button.min_w_0() }
        };
        let ring_button = files.ring_button();
        let ring = app.has_ring_button(cx).then(|| {
            let name = ring_button.name();
            let ring = cx.listener(|this, _: &gpui::ClickEvent, _, cx| {
                this.files
                    .update(cx, |files, cx| files.press_ring_button(cx));
            });
            match ring_button {
                RingButton::Stop => {
                    narrow(on(theme.raised, theme, primary_button(theme, name))).on_click(ring)
                }
                RingButton::Ring { can_press: true } => narrow(on(
                    theme.raised,
                    theme,
                    button_with_icon(theme, "notifications", name),
                ))
                .on_click(ring),
                // It stays in its place, dimmed, and the keyboard passes it by.
                RingButton::Ring { can_press: false } => {
                    let ink = role(roles.on_secondary_container);
                    div()
                        .id(name)
                        .role(Role::Button)
                        .aria_label(cannot_ring(name, &phone.name, is_away))
                        .flex_1()
                        .min_w_0()
                        .h(px(sizes.button))
                        .flex()
                        .items_center()
                        .justify_center()
                        .gap(px(6.))
                        .rounded_full()
                        .bg(theme.control)
                        .text_color(ink)
                        .opacity(0.38)
                        .child(icon("notifications", ink).size(px(18.)))
                        .child(Type::LabelLarge.of(name))
                }
            }
        });
        let leave = narrow(on(theme.raised, theme, danger_button(theme, "Disconnect")))
            .track_focus(&self.leaves)
            .on_click(cx.listener(|this, _, _, cx| this.leave(true, cx)));

        let about = div()
            .h(px(HEAD))
            .flex()
            .items_center()
            .gap(px(12.))
            .child(shape)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(Type::TitleMedium.of(name).truncate())
                    .child(line),
            );
        div().flex_none().child(about).child(
            div()
                .mt(px(sizes.actions - sizes.button))
                .flex()
                .when(wraps, |buttons| buttons.flex_wrap())
                .gap(px(8.))
                .children(ring)
                .child(leave),
        )
    }

    /// One of the four parts in the row: its icon in a pill, and its name under it. `can_use`
    /// is false for the faint picture of the row while the phone is away.
    fn material_part(&self, theme: &Theme, roles: &Roles, part: Part, is_chosen: bool) -> Div {
        let screen = part.screen();
        let (ink, words) = if is_chosen {
            (role(roles.on_secondary_container), theme.text)
        } else {
            (theme.muted, theme.muted)
        };
        div()
            .flex_1()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(4.))
            .child(
                div()
                    .w(px(PILL.0))
                    .h(px(PILL.1))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .when(is_chosen, |pill| pill.bg(theme.selected))
                    .child(icon(screen.icon(), ink)),
            )
            .child(
                Type::LabelMedium
                    .on(div())
                    .text_color(words)
                    // The chosen one's name is heavier, so it isn't told apart by colour alone.
                    .when(is_chosen, |name| name.font_weight(FontWeight::BOLD))
                    .child(screen.title()),
            )
    }

    /// The row that switches between the parts, as a small navigation bar. It's one stop for
    /// Tab, and the arrow keys move along it and choose as they go, as in Classic.
    pub(super) fn material_parts(
        &self,
        theme: &Theme,
        roles: &'static Roles,
        sizes: Sizes,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let has_keyboard = self.row.is_focused(window) && window.last_input_was_keyboard();
        let tabs = Part::ALL.into_iter().enumerate().map(|(place, part)| {
            let is_chosen = part == self.part;
            let title = part.screen().title();
            self.material_part(theme, roles, part, is_chosen)
                .id(("part", place))
                .role(Role::Tab)
                .aria_label(title)
                .aria_selected(is_chosen)
                .aria_position_in_set(place + 1)
                .aria_size_of_set(Part::ALL.len())
                .cursor_pointer()
                .rounded(px(12.))
                .when(!is_chosen, |tab| tab.hover(|tab| tab.bg(theme.row_hover)))
                .when(is_chosen && has_keyboard, |tab| {
                    tab.shadow(ring_inside(theme.accent))
                })
                .on_click(cx.listener(move |this, _, _, cx| this.choose(part, cx)))
        });
        div()
            .id("parts")
            .role(Role::TabList)
            .aria_label("Parts")
            .track_focus(&self.row)
            .tab_index(0)
            .flex_none()
            .mt(px(sizes.above_parts))
            .flex()
            .gap(px(4.))
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                if let Some(part) = this.part.after(&event.keystroke.key) {
                    this.choose(part, cx);
                    cx.stop_propagation();
                }
            }))
            .children(tabs)
    }

    /// The row and the part while the phone is away: a faint picture of the row, and over it
    /// what happened and what to do.
    pub(super) fn material_away(
        &self,
        theme: &Theme,
        roles: &'static Roles,
        phone: &str,
        sizes: Sizes,
        cx: &mut Context<Self>,
    ) -> Div {
        let ghost = Part::ALL.map(|part| self.material_part(theme, roles, part, part == self.part));
        let problem = self.files.read(cx).receive_problem().map(str::to_owned);
        let (is_away, means) = cover_says(phone, problem);
        let again = on(
            theme.grey,
            theme,
            primary_button_with_icon(theme, "retry", "Try again"),
        )
        .on_click(cx.listener(|this, _, _, cx| this.look_again(cx)));
        let cover = div()
            .id("away")
            .role(Role::Group)
            .aria_label(format!("{is_away}. {means}"))
            .absolute()
            .top(px(-6.))
            .left(px(-6.))
            .right(px(-6.))
            .bottom(px(-6.))
            .p(px(16.))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .text_center()
            .rounded(px(20.))
            .bg(theme.grey.opacity(COVER))
            // Nothing behind it is there to be pressed, and nothing should pass through it.
            .occlude()
            .child(Type::TitleMedium.of(is_away).max_w_full())
            .child(
                Type::BodyMedium
                    .of(means)
                    .max_w_full()
                    .text_color(theme.muted),
            )
            .child(div().mt(px(14.)).child(again));
        div()
            .relative()
            .flex_none()
            .mt(px(sizes.above_parts))
            .h(px(sizes.row_of_parts - sizes.above_parts + PART))
            .child(div().flex().gap(px(4.)).opacity(GHOST).children(ghost))
            .child(cover)
    }

    /// "Disconnect (phone)?" as a card in the place of the row and the part, and how tall it
    /// is. "Stay connected" is the filled answer and has the keyboard.
    pub(super) fn material_leaving(
        &self,
        theme: &Theme,
        phone: &str,
        sizes: Sizes,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> (Stateful<Div>, f32) {
        let (title, means) = before_disconnecting(phone);
        let room = self.room() - 2. * CARD.0;
        let lines = |words: &str, size: f32| count_lines(words, size, room, window) as f32;
        let tall = leaving_height(lines(&title, 16.), lines(&means, 14.), sizes.button);
        let stay = on(theme.frame, theme, primary_button(theme, "Stay connected"))
            .flex_1()
            .min_w_0()
            .px(px(10.))
            .track_focus(&self.stays)
            .on_click(cx.listener(|this, _, _, cx| this.leave(false, cx)));
        // Not the same button as the one under the phone's name, though it says the same.
        let leave = on(theme.frame, theme, danger_button(theme, "Disconnect"))
            .id("disconnect for good")
            .flex_1()
            .min_w_0()
            .px(px(10.))
            .gap(px(6.))
            .on_click(cx.listener(|this, _, _, cx| this.disconnect(cx)));
        let question = div()
            .id("leaving")
            .role(Role::AlertDialog)
            .aria_label(title.clone())
            .flex_none()
            .mt(px(14.))
            .p(px(CARD.0))
            .rounded(px(CARD.1))
            .bg(theme.frame)
            .child(Type::TitleMedium.of(title))
            .child(
                Type::BodyMedium
                    .of(means)
                    .mt(px(4.))
                    .text_color(theme.muted),
            )
            .child(
                div()
                    .mt(px(14.))
                    .flex()
                    .gap(px(8.))
                    .child(stay)
                    .child(leave),
            );
        (question, tall)
    }

    /// The bottom row: "Open SyncBridge" as the ordinary button, and "Settings" and "Quit" as
    /// words. Nothing is between it and what's above it but room.
    pub(super) fn material_foot(
        &self,
        theme: &Theme,
        screen: Option<Screen>,
        sizes: Sizes,
        cx: &mut Context<Self>,
    ) -> Div {
        // In a window of its own that's too narrow for all three, "Open SyncBridge" keeps
        // its words whole, and "Settings" and "Quit" go under it.
        let wraps = self.is_own_window();
        let open = on(theme.raised, theme, button(theme, "Open SyncBridge"))
            .flex_1()
            .when(!wraps, |open| open.min_w_0())
            .px(px(12.))
            .on_click(cx.listener(move |this, _, _, cx| this.go_to(screen, cx)));
        let settings = on(theme.raised, theme, text_button(theme, "Settings"))
            .on_click(cx.listener(|this, _, _, cx| this.open_settings(cx)));
        // Choosing it is no accident, so that quits right away, as from the menu.
        let quit =
            on(theme.raised, theme, text_button(theme, "Quit")).on_click(|_, _, cx| cx.quit());
        div()
            .flex_none()
            .mt(px(sizes.foot - sizes.button))
            .flex()
            .when(wraps, |foot| foot.flex_wrap())
            .gap(px(8.))
            .child(open)
            .child(settings)
            .child(quit)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_question_before_disconnecting_is_as_tall_as_its_words() {
        // One line of headline, three of what it means, and the answers, in a card with 16
        // around what's in it, 14 under the phone.
        let tall = leaving_height(1., 3., 40.);
        assert_eq!(tall, 14. + 16. + 24. + 4. + 60. + 14. + 40. + 16.);
        // A long name takes a second line, and the card grows by exactly that.
        assert_eq!(leaving_height(2., 3., 40.), tall + 24.);
        assert_eq!(leaving_height(1., 4., 40.), tall + 20.);
    }
}
