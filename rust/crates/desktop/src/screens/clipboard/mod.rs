//! Things copied on one device, to paste on the other.
//! Only the interface for now. `clips` stays empty until syncing is built.

mod empty;

use std::time::SystemTime;

use gpui::{ClipboardItem, Context, Entity, Window, div, prelude::*, px};
use syncbridge_core::{Clip, Direction, format};

use super::pane_header;
use crate::theme;
use crate::ui::{artwork, button, icon, primary_button, switch};
use empty::Empty;

pub struct ClipboardScreen {
    /// Newest first.
    clips: Vec<Clip>,
    /// The newest one is open when this is `None`.
    selected: Option<u64>,
    /// The last one copied from this screen, to confirm it worked.
    copied: Option<u64>,
    /// Off by default, because people copy passwords.
    send_what_i_copy: bool,
    empty: Entity<Empty>,
}

impl ClipboardScreen {
    pub fn new(first_name: Option<&str>, cx: &mut Context<Self>) -> Self {
        Self {
            clips: Vec::new(),
            selected: None,
            copied: None,
            send_what_i_copy: false,
            empty: cx.new(|_| Empty::new(first_name)),
        }
    }

    fn open_clip(&self) -> Option<&Clip> {
        let selected = self
            .clips
            .iter()
            .find(|clip| Some(clip.id) == self.selected);
        selected.or(self.clips.first())
    }

    fn remove(&mut self, id: u64, cx: &mut Context<Self>) {
        self.clips.retain(|clip| clip.id != id);
        self.selected = None;
        cx.notify();
    }

    fn header(&self, cx: &mut Context<Self>) -> impl IntoElement {
        pane_header("Clipboard")
            .child(
                switch("Send what I copy", self.send_what_i_copy).on_click(cx.listener(
                    |this, _, _, cx| {
                        this.send_what_i_copy = !this.send_what_i_copy;
                        cx.notify();
                    },
                )),
            )
            .when(!self.clips.is_empty(), |header| {
                header.child(button("Clear all").on_click(cx.listener(|this, _, _, cx| {
                    this.clips.clear();
                    this.selected = None;
                    cx.notify();
                })))
            })
    }

    fn row(&self, clip: &Clip, open: bool, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let theme = theme::light();
        let id = clip.id;
        let from = match clip.direction {
            Direction::ToPhone => "This computer",
            Direction::FromPhone => "Phone",
        };
        let when = format::ago(clip.copied_at, SystemTime::now());
        let picture = if clip.is_link() {
            artwork("link", 18., theme.muted)
        } else {
            icon("clipboard", theme.muted).size(px(17.))
        };

        div()
            .id(("clip", id))
            .flex_none()
            .h(px(52.))
            .px(px(9.))
            .flex()
            .items_center()
            .gap(px(10.))
            .rounded(px(7.))
            .map(|row| {
                if open {
                    row.bg(theme.control)
                } else {
                    row.hover(|row| row.bg(theme.row_hover))
                }
            })
            .child(
                div()
                    .size(px(30.))
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(6.))
                    .bg(if open { theme.pane } else { theme.control })
                    .child(picture),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .line_height(px(18.))
                    .child(div().truncate().child(clip.title().to_owned()))
                    .child(
                        div()
                            .truncate()
                            .text_size(px(12.))
                            .text_color(theme.muted)
                            .child(format!("{from}, {}", when.to_lowercase())),
                    ),
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                this.selected = Some(id);
                cx.notify();
            }))
    }

    fn detail(&self, clip: &Clip, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let theme = theme::light();
        let id = clip.id;
        let text = clip.text.clone();
        let copy_label = if self.copied == Some(id) {
            "Copied"
        } else {
            "Copy"
        };

        div()
            .flex_1()
            .min_w_0()
            .p(px(24.))
            .flex()
            .flex_col()
            .gap(px(18.))
            .child(
                div()
                    .id(("text", id))
                    .flex_shrink(1.)
                    .min_h_0()
                    .overflow_y_scroll()
                    .text_size(px(18.))
                    .line_height(px(26.))
                    .child(clip.text.clone()),
            )
            .child(
                div()
                    .flex_none()
                    .flex()
                    .gap(px(8.))
                    .child(primary_button(copy_label).on_click(cx.listener(
                        move |this, _, _, cx| {
                            cx.write_to_clipboard(ClipboardItem::new_string(text.clone()));
                            this.copied = Some(id);
                            cx.notify();
                        },
                    )))
                    .child(
                        button("Remove")
                            .on_click(cx.listener(move |this, _, _, cx| this.remove(id, cx))),
                    ),
            )
            .child(div().flex_1())
            .child(
                div()
                    .flex_none()
                    .text_size(px(12.))
                    .text_color(theme.muted)
                    .child("Everything here is forgotten when you quit SyncBridge"),
            )
    }
}

impl Render for ClipboardScreen {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = theme::light();
        let screen = div().size_full().flex().flex_col().child(self.header(cx));
        let Some(open) = self.open_clip() else {
            return screen.child(div().flex_1().min_h_0().child(self.empty.clone()));
        };

        let rows: Vec<_> = self
            .clips
            .iter()
            .map(|clip| self.row(clip, clip.id == open.id, cx))
            .collect();
        screen.child(
            div()
                .flex_1()
                .min_h_0()
                .flex()
                .child(
                    div()
                        .id("clips")
                        .flex_none()
                        .w(px(230.))
                        .p(px(6.))
                        .flex()
                        .flex_col()
                        .overflow_y_scroll()
                        .border_r_1()
                        .border_color(theme.line)
                        .children(rows),
                )
                .child(self.detail(open, cx)),
        )
    }
}
