//! The violet side: a place to drop files, with papers that fan out when you come near.

use gpui::{
    Context, Div, Hsla, Stateful, Svg, Transformation, Window, div, point, prelude::*, px, radians,
    size, svg,
};
use syncbridge_core::{Direction, Status, Transfer};

use super::item::Listed;
use super::receive::DID_NOT_WORK;
use super::{FilesScreen, Whereabouts};
use crate::theme::{SOFT, TINT, Theme};
use crate::ui::{artwork, between, control, icon, link, ring, window_drag_area};

/// What both sides say about a phone that's away.
pub const NOTHING_KEPT: &str = "Nothing is kept for later";
/// Nothing else in the window says that the Finder can send too.
pub(super) const FROM_FINDER: &str = "Or right-click a file in the Finder, then Send to phone";

/// Only the app itself has a place in the Finder's menu, and only on a Mac.
fn has_finder_entry() -> bool {
    #[cfg(target_os = "macos")]
    return crate::permissions::is_in_bundle();
    #[cfg(not(target_os = "macos"))]
    false
}

/// Includes a little empty space around it, which keeps the edges smooth when it turns.
const PAPER: (f32, f32) = (84., 102.);

impl FilesScreen {
    pub(super) fn send_side(
        &mut self,
        theme: &Theme,
        width: f32,
        height: f32,
        is_dragging: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let is_away = self.whereabouts() == Whereabouts::Away;
        // Under "Reduce motion" nothing moves because of the pointer.
        let is_still = cx.reduce_motion();
        let has_files = self.all(Direction::ToPhone).next().is_some();
        let busy = if has_files { 1. } else { 0. };
        let busy = self.send_busy.pull(busy, window, cx);
        let spread = if is_dragging {
            1.35
        } else if is_away {
            0.3
        } else if self.is_send_hovered && !is_still {
            1.
        } else {
            0.6
        };
        let spread = self.fan.pull(spread, window, cx);

        let (title, hint) = self.sending_says(is_dragging);
        let tells_of_finder = self.tells_of_finder(is_dragging);
        let can_clear = self
            .all(Direction::ToPhone)
            .any(|transfer| transfer.is_over());
        let listed = Listed::Side(Direction::ToPhone);
        let (items, focused) = self.items(theme, listed, None, window, cx);
        self.sent_list.keep_in_sight(focused, window);

        div()
            .w(px(width))
            .h(px(height))
            .flex()
            .flex_col()
            .text_color(theme.on_accent)
            .child(
                side_title("Send to your phone", "up", theme.on_accent).when(can_clear, |row| {
                    row.child(
                        link("clear-sent", "Clear", theme.on_accent).on_click(
                            cx.listener(|this, _, _, cx| this.clear(Direction::ToPhone, cx)),
                        ),
                    )
                }),
            )
            .child(
                div()
                    .id("choose")
                    .flex_none()
                    .w_full()
                    // In the middle with nothing below it, at the top otherwise.
                    .pt(px(between((height - 330.) / 2. - 30., 0., busy).max(0.)))
                    .px(px(14.))
                    .flex()
                    .flex_col()
                    .items_center()
                    .child(
                        // The dashed frame is the sign for "drop it here". It lights up when
                        // files are held over it.
                        div()
                            .id("drop-here")
                            .w_full()
                            .max_w(px(320.))
                            .py(px(between(18., 10., busy)))
                            .flex()
                            .flex_col()
                            .items_center()
                            .rounded(px(22.))
                            .border_2()
                            .border_dashed()
                            .border_color(theme.on_accent.opacity(if is_dragging {
                                1.
                            } else if is_away {
                                0.2
                            } else {
                                0.45
                            }))
                            .bg(if is_dragging {
                                theme.drop_here_lit
                            } else {
                                theme.drop_here
                            })
                            .when(!is_away, |area| area.cursor_pointer())
                            .on_hover(cx.listener(|this, hovered, _, cx| {
                                this.is_send_hovered = *hovered;
                                cx.notify();
                            }))
                            .on_click(cx.listener(|this, _, _, cx| {
                                if this.whereabouts() != Whereabouts::Away {
                                    this.choose(cx);
                                }
                            }))
                            .when(!is_away && !has_files, |area| {
                                area.child(trail(true, theme.on_accent))
                            })
                            .child(
                                div()
                                    .when(is_away, |papers| papers.opacity(0.5))
                                    .child(papers(theme, spread, between(1., 0.62, busy))),
                            )
                            .child(
                                div()
                                    .max_w_full()
                                    .px(px(8.))
                                    .text_size(px(20.))
                                    .text_center()
                                    .child(title),
                            )
                            .when(!hint.is_empty(), |area| {
                                area.child(
                                    div()
                                        .max_w_full()
                                        .px(px(18.))
                                        .truncate()
                                        .text_color(theme.on_accent.opacity(SOFT))
                                        .child(hint),
                                )
                            })
                            .when(!is_away && !is_dragging, |area| {
                                area.child(
                                    choose_button(theme)
                                        .on_click(cx.listener(|this, _, _, cx| this.choose(cx))),
                                )
                            })
                            .when(tells_of_finder, |area| {
                                area.child(
                                    div()
                                        .mt(px(10.))
                                        .px(px(14.))
                                        .line_height(px(19.))
                                        .text_center()
                                        .text_color(theme.on_accent.opacity(SOFT))
                                        .child(FROM_FINDER),
                                )
                            }),
                    ),
            )
            .child(
                div()
                    .id("sent")
                    .track_scroll(&self.sent_list.scroll)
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
    }
}

impl FilesScreen {
    /// What the Send side says: what to do there, or how things stand. The same in both looks.
    pub(super) fn sending_says(&self, is_dragging: bool) -> (String, String) {
        let is_away = self.whereabouts() == Whereabouts::Away;
        let (title, hint) = if is_dragging {
            ("Let go to send".to_owned(), String::new())
        } else if is_away {
            (
                format!("{} is away", self.phone_name()),
                NOTHING_KEPT.into(),
            )
        } else if let Some(problem) = &self.send_problem {
            (DID_NOT_WORK.into(), problem.clone())
        } else if self.whereabouts() == Whereabouts::Looking {
            // What's dropped now waits for the answer.
            (
                "Drop files here".into(),
                format!("Looking for {}", self.phone_name()),
            )
        } else {
            ("Drop files here".into(), "or".into())
        };
        if self.sending.is_some() && !is_dragging {
            ("On its way".into(), "Drop more any time".into())
        } else {
            (title, hint)
        }
    }

    /// Whether the line about the Finder is there: while nothing else is going on, in the app
    /// that the Finder knows.
    pub(super) fn tells_of_finder(&self, is_dragging: bool) -> bool {
        let is_away = self.whereabouts() == Whereabouts::Away;
        let has_files = self.all(Direction::ToPhone).next().is_some();
        !is_away && !is_dragging && !has_files && has_finder_entry()
    }
}

/// Three papers held like cards. `spread` is how far apart they are.
fn papers(theme: &Theme, spread: f32, scale: f32) -> impl IntoElement + use<> {
    let stage = (230., 176. * scale);
    // The outer ones are a shade darker, so they stay apart.
    let tint = theme.sheet_behind;
    let paper = |art: &str, side: f32, color: Hsla| {
        // The outer ones sit lower, as if held at the bottom.
        let turn = radians(side * spread * 0.26);
        let x = side * spread * 50. * scale;
        let y = side.abs() * spread * 11. * scale;
        let place = |drawing: Svg, width: f32, height: f32, dy: f32| {
            drawing
                .absolute()
                .left(px((stage.0 - width) / 2.))
                .top(px((stage.1 - height) / 2.))
                .w(px(width))
                .h(px(height))
                .with_transformation(
                    Transformation::rotate(turn)
                        .with_translation(point(px(x), px(y + dy)))
                        .with_scaling(size(scale, scale)),
                )
        };
        let sheet = || {
            svg().data(br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="-3 -3 84 102"><path d="M13 0H54L78 24V83A13 13 0 0 1 65 96H13A13 13 0 0 1 0 83V13A13 13 0 0 1 13 0Z"/></svg>"##)
        };
        [
            place(sheet(), PAPER.0, PAPER.1, 5.).text_color(theme.paper_shade),
            place(sheet(), PAPER.0, PAPER.1, 0.).text_color(color),
            place(artwork(art, 38., theme.on_sheet), 38., 38., 0.),
        ]
    };

    div()
        .relative()
        .w(px(stage.0))
        .h(px(stage.1))
        .children(paper("music-notes", -1., tint))
        .children(paper("film-strip", 1., tint))
        .children(paper("image", 0., theme.sheet))
}

/// A button that looks like one, for people who don't think of dropping, and for the keyboard.
fn choose_button(theme: &Theme) -> Stateful<Div> {
    control("choose-files", "Choose files")
        .mt(px(10.))
        .h(px(36.))
        .pl(px(12.))
        .pr(px(16.))
        .flex()
        .items_center()
        .gap(px(7.))
        .rounded_full()
        .bg(theme.sheet)
        .text_size(px(13.))
        .text_color(theme.on_sheet)
        .hover(|button| button.bg(theme.sheet.blend(theme.sheet_behind.opacity(0.4))))
        .active(|button| button.bg(theme.sheet_behind))
        .focus_visible(|button| {
            let behind = theme.fill.blend(theme.drop_here);
            button.shadow(ring(theme.on_accent, behind))
        })
        .child(icon("plus", theme.on_sheet).size(px(16.)))
        .child("Choose files")
}

/// Arrowheads that point to the other device, so it's plain which way files travel.
pub(super) fn trail(is_up: bool, color: Hsla) -> impl IntoElement {
    // The one in front is the clearest.
    let heads: &[u8] = if is_up {
        br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 34" fill="none" stroke="#000" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"><path d="M3 9l7-6 7 6"/><path d="M3 20l7-6 7 6" opacity=".55"/><path d="M3 31l7-6 7 6" opacity=".25"/></svg>"##
    } else {
        br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 34" fill="none" stroke="#000" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"><path d="M3 25l7 6 7-6"/><path d="M3 14l7 6 7-6" opacity=".55"/><path d="M3 3l7 6 7-6" opacity=".25"/></svg>"##
    };
    svg()
        .data(heads)
        .flex_none()
        .w(px(20.))
        .h(px(34.))
        .text_color(color)
}

/// The top of a side, which also moves the window. It says which way things go here.
pub(super) fn side_title(title: &'static str, arrow: &'static str, color: Hsla) -> Div {
    window_drag_area()
        .flex_none()
        .h(px(52.))
        .px(px(20.))
        .pt(px(6.))
        .flex()
        .items_center()
        .justify_between()
        .child(
            div()
                .h(px(30.))
                .pl(px(9.))
                .pr(px(13.))
                .flex()
                .items_center()
                .gap(px(7.))
                .rounded_full()
                .bg(color.opacity(TINT))
                .text_size(px(13.))
                .text_color(color)
                .child(icon(arrow, color).size(px(16.)))
                .child(title),
        )
}

/// What a file that isn't moving yet is waiting for.
pub fn waiting_text(transfer: &Transfer) -> Option<&'static str> {
    match (&transfer.status, transfer.direction) {
        (Status::Waiting, _) => Some("Up next"),
        (Status::Asking, Direction::ToPhone) => Some("Say yes on your phone"),
        (Status::Asking, Direction::FromPhone) => Some("Waiting for your answer"),
        _ => None,
    }
}
