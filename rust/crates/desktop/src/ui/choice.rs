//! A few things of which one holds: the look in Settings, and the colours of Material.
//!
//! The keyboard reaches each of them with Tab and chooses it with Enter or Space, and a screen
//! reader hears a group of radio buttons with the chosen one checked.

use std::rc::Rc;

use gpui::{
    App, Div, FontWeight, Hsla, Role, Stateful, Toggled, Window, div, prelude::*, px, rgb,
    transparent_black,
};

use super::control::{control, painted, ring, ring_inside};
use super::icon;
use crate::material::Roles;
use crate::theme::{Colour, HOVERED, PRESSED, Theme};

/// What happens when one is chosen. It's told which, counted from 0.
type Pick = Rc<dyn Fn(&usize, &mut Window, &mut App)>;

/// A few words side by side, joined, of which `chosen` holds. `name` says what's chosen here, for
/// a screen reader, and `behind` is the colour around it, for the keyboard's ring.
///
/// In Material these are its joined buttons: the chosen one is filled and fully round, with a
/// tick. In Classic they have the size and the colours of the app's other buttons, and the chosen
/// one is violet with a tick, so it isn't told apart by colour alone.
pub fn choices(
    theme: &Theme,
    name: &'static str,
    words: &[&'static str],
    chosen: usize,
    behind: Hsla,
    pick: impl Fn(&usize, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let pick: Pick = Rc::new(pick);
    let last = words.len().saturating_sub(1);
    let all = words.iter().enumerate().map(|(place, word)| {
        let is_chosen = place == chosen;
        let looks = if is_chosen {
            [theme.fill, theme.fill_hover, theme.fill_pressed]
        } else {
            [theme.control, theme.track, theme.control_pressed]
        };
        let pick = pick.clone();
        let one = painted(control((name, place), *word), looks)
            .role(Role::RadioButton)
            .aria_toggled(Toggled::from(is_chosen))
            .aria_position_in_set(place + 1)
            .aria_size_of_set(words.len())
            .flex()
            .items_center()
            .justify_center()
            .focus_visible(|one| one.shadow(ring(theme.accent, behind)))
            .on_click(move |_, window, cx| pick(&place, window, cx));
        // Where two of them meet, the corners are small. The chosen one is whole.
        let (outside, between, tick, one) = match theme.material {
            Some(roles) => (
                24.,
                8.,
                18.,
                one.flex_1()
                    .min_h(px(48.))
                    .px(px(8.))
                    .py(px(6.))
                    .gap(px(6.))
                    .text_size(px(14.))
                    .line_height(px(18.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(roles.on_secondary_container)),
            ),
            None => (
                8.,
                3.,
                14.,
                one.flex_none()
                    .h(px(28.))
                    .px(px(12.))
                    .gap(px(6.))
                    .text_size(px(13.)),
            ),
        };
        let is_whole = is_chosen && theme.is_material();
        let corner = |is_at_end: bool| {
            px(if is_at_end || is_whole {
                outside
            } else {
                between
            })
        };
        one.rounded_l(corner(place == 0))
            .rounded_r(corner(place == last))
            .when(is_chosen, |one| {
                one.text_color(theme.on_accent)
                    .child(icon("check", theme.on_accent).size(px(tick)))
            })
            .child(*word)
    });
    div()
        .id(name)
        .role(Role::RadioGroup)
        .aria_label(name)
        .flex()
        .gap(px(2.))
        .children(all)
}

/// The four sets of colours Material can be in, to choose from. Each shows its own colour over its
/// lighter one, as a light computer has them, with its name under it. The chosen one has a tick
/// and stands on a ground of its own.
pub fn colour_choice(
    theme: &Theme,
    roles: &Roles,
    chosen: Colour,
    pick: impl Fn(&usize, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let pick: Pick = Rc::new(pick);
    let all = Colour::ALL.into_iter().enumerate().map(|(place, colour)| {
        let is_chosen = colour == chosen;
        let own = colour.roles();
        let around = if is_chosen {
            theme.accent
        } else {
            transparent_black()
        };
        let tick = div()
            .absolute()
            .top(px(9.))
            .left(px(9.))
            .size(px(22.))
            .flex()
            .items_center()
            .justify_center()
            .rounded_full()
            .bg(rgb(own.primary))
            .shadow(ring(transparent_black(), rgb(own.on_primary).into()))
            .child(icon("check", rgb(own.on_primary).into()).size(px(14.)));
        // The darker colour is a whole circle of which only the upper half shows.
        let upper = div()
            .absolute()
            .top_0()
            .left_0()
            .w(px(40.))
            .h(px(20.))
            .overflow_hidden()
            .child(
                div()
                    .flex_none()
                    .size(px(40.))
                    .rounded_full()
                    .bg(rgb(own.primary)),
            );
        let swatch = div()
            .relative()
            .flex_none()
            .size(px(40.))
            .rounded_full()
            .bg(rgb(own.primary_container))
            .shadow(ring(around, theme.pane))
            .child(upper)
            .when(is_chosen, |swatch| swatch.child(tick));
        let words: Hsla = if is_chosen {
            rgb(roles.on_secondary_container).into()
        } else {
            theme.muted
        };
        let pick = pick.clone();
        control(("colour", place), colour.name())
            .role(Role::RadioButton)
            .aria_toggled(Toggled::from(is_chosen))
            .aria_position_in_set(place + 1)
            .aria_size_of_set(Colour::ALL.len())
            .flex_1()
            .min_w_0()
            .pt(px(10.))
            .px(px(2.))
            .pb(px(8.))
            .flex()
            .flex_col()
            .items_center()
            .gap(px(8.))
            .rounded(px(16.))
            .map(|one| {
                if is_chosen {
                    return one.bg(theme.selected);
                }
                one.hover(|one| one.bg(words.opacity(HOVERED)))
                    .active(|one| one.bg(words.opacity(PRESSED)))
            })
            .focus_visible(|one| one.shadow(ring_inside(theme.accent)))
            .on_click(move |_, window, cx| pick(&place, window, cx))
            .child(swatch)
            .child(
                div()
                    .max_w_full()
                    .truncate()
                    .text_size(px(12.))
                    .line_height(px(16.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(words)
                    .child(colour.name()),
            )
    });
    div()
        .id("colours")
        .role(Role::RadioGroup)
        .aria_label("Colour")
        .flex()
        .gap(px(4.))
        .children(all)
}
