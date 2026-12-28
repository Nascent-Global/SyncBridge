//! The lines that Settings, Permissions and Remote are made of.

use gpui::{Div, SharedString, Stateful, div, prelude::*, px};

use super::control::{control, ring_inside};
use super::icon;
use super::material::Type;
use crate::theme::{PRESSED, Theme};

/// A list doesn't get wider than this. In a wide window it stays in the middle.
const WIDEST: f32 = 640.;

/// What a scrolling list of lines looks like. Its children go through `fit`.
pub fn list(id: &'static str) -> Stateful<Div> {
    div()
        .id(id)
        .flex_1()
        .min_h_0()
        .px(px(24.))
        .flex()
        .flex_col()
        .items_center()
        .overflow_y_scroll()
}

/// As wide as the list, and no wider than what can be read comfortably.
pub fn fit<E: Styled>(line: E) -> E {
    line.flex_none().w_full().max_w(px(WIDEST))
}

/// The shape of a line, with nothing in it.
pub fn bare_line(theme: &Theme) -> Div {
    if theme.is_material() {
        // A row of a group: the group's container keeps it apart from the next, so there's
        // no line under it.
        return Type::BodyMedium
            .on(div())
            .min_h(px(56.))
            .py(px(8.))
            .flex()
            .items_center()
            .gap(px(16.));
    }
    div()
        .min_h(px(52.))
        .py(px(10.))
        .flex()
        .items_center()
        .gap(px(16.))
        .border_b_1()
        .border_color(theme.line)
}

/// One line: what it is, and maybe a sentence about it, which can wrap. What it ends in is added as
/// a child.
pub fn line(theme: &Theme, title: impl Into<SharedString>, detail: Option<SharedString>) -> Div {
    line_with(theme, title, detail, None)
}

/// The same with something of its own under the words.
pub fn line_with(
    theme: &Theme,
    title: impl Into<SharedString>,
    detail: Option<SharedString>,
    below: Option<Div>,
) -> Div {
    if theme.is_material() {
        let detail = detail.map(|detail| div().text_color(theme.muted).child(detail));
        return bare_line(theme).child(
            div()
                .flex_1()
                .min_w_0()
                .child(Type::BodyLarge.of(title))
                .children(detail)
                .children(below),
        );
    }
    bare_line(theme).child(
        div()
            .flex_1()
            .min_w_0()
            .line_height(px(16.))
            .child(title.into())
            .children(detail.map(|detail| div().mt(px(2.)).text_color(theme.muted).child(detail)))
            .children(below),
    )
}

/// One line in Material's small places, like the panel under the icon: what it is, with room
/// at its end for a switch or a button. 44 high, and no sentence under it.
pub fn compact_line(title: impl Into<SharedString>) -> Div {
    Type::BodyMedium
        .on(div())
        .min_h(px(44.))
        .flex()
        .items_center()
        .gap(px(12.))
        .child(div().flex_1().min_w_0().child(title.into()))
}

/// The same as a line that leads somewhere, with what's said about it at its end.
pub fn compact_way_to(
    theme: &Theme,
    id: &'static str,
    title: &'static str,
    about: Option<SharedString>,
) -> Stateful<Div> {
    control(id, title)
        .mx(px(-8.))
        .px(px(8.))
        .rounded(px(12.))
        .hover(|way| way.bg(theme.row_hover))
        .active(|way| way.bg(theme.text.opacity(PRESSED)))
        .focus_visible(|way| way.shadow(ring_inside(theme.accent)))
        .child(
            compact_line(title)
                .children(about.map(|about| div().text_color(theme.muted).child(about)))
                .child(icon("caret", theme.muted).size(px(18.))),
        )
}

/// A line that leads somewhere.
pub fn way_to(
    theme: &Theme,
    id: &'static str,
    title: &'static str,
    detail: Option<SharedString>,
) -> Stateful<Div> {
    // In Material a pressed line is tinted with the colour of its words, like a hovered one, only
    // stronger. A button's pressed colour is too close to the small words there.
    let pressed = if theme.is_material() {
        theme.text.opacity(PRESSED)
    } else {
        theme.track
    };
    control(id, title)
        .rounded(px(8.))
        // In Material the row's own container has 16 around it. What lights up under the
        // pointer reaches half of that, with corners that fit inside the container's.
        .when(theme.is_material(), |way| {
            way.mx(px(-8.)).px(px(8.)).rounded(px(12.))
        })
        .hover(|way| way.bg(theme.row_hover))
        .active(|way| way.bg(pressed))
        .focus_visible(|way| way.shadow(ring_inside(theme.accent)))
        .child(line(theme, title, detail).child(icon("caret", theme.muted).size(px(16.))))
}

/// The name of a group of lines, above them.
pub fn group(theme: &Theme, name: impl Into<SharedString>) -> Div {
    if theme.is_material() {
        // In sentence case, in the live colour.
        return Type::LabelLarge
            .of(name)
            .pt(px(20.))
            .px(px(16.))
            .pb(px(8.))
            .text_color(theme.accent);
    }
    div()
        .mt(px(16.))
        .mb(px(2.))
        .text_size(px(12.))
        .line_height(px(15.))
        .text_color(theme.muted)
        .child(name.into())
}

/// How something stands, with an icon and in words, because a colour alone says nothing to some.
pub fn stands(theme: &Theme, icon_name: Option<&str>, words: impl Into<SharedString>) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(8.))
        .line_height(px(16.))
        .children(icon_name.map(|name| {
            // The check is violet, because it's live.
            let color = if name == "check" {
                theme.accent
            } else {
                theme.muted
            };
            icon(name, color).size(px(16.))
        }))
        // Where there's less room than the words take, they go onto a second line.
        .child(div().min_w_0().child(words.into()))
}
