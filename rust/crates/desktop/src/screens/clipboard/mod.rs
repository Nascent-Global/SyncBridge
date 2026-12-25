//! Things copied on one device, to paste on the other.
//!
//! While "Sync the clipboard" is on, what's copied on this computer is sent to the phone, and what
//! the phone sends goes straight onto this computer's clipboard. Everything is listed here, and
//! "Copy" puts an older one back on the clipboard. The connection itself belongs
//! to the Files screen, so this one only says what it wants sent: see `ClipCopied`.

mod empty;
mod watch;

use std::time::SystemTime;

use std::time::Duration;

use gpui::{ClipboardItem, Context, Entity, EventEmitter, Task, Window, div, prelude::*, px};
use syncbridge_core::{Clip, Direction, format};

use super::pane_header;
use crate::settings::Settings;
use crate::theme;
use crate::ui::{artwork, button, icon, primary_button, switch};
use empty::Empty;
use watch::Watch;

/// How often to see if something new was copied. On macOS that's only a number to compare.
const LOOK_EVERY: Duration = Duration::from_millis(500);
/// Older ones drop off the end.
const MOST_CLIPS: usize = 50;

/// Something was copied on this computer, and should go to the phone.
pub struct ClipCopied(pub String);

pub struct ClipboardScreen {
    /// Newest first.
    clips: Vec<Clip>,
    /// The newest one is open when this is `None`.
    selected: Option<u64>,
    /// The last one copied from this screen, to confirm it worked.
    copied: Option<u64>,
    next_id: u64,
    /// `Some` while syncing is on, which it is until someone switches it off. What a password
    /// manager copies is left alone either way (see `watch.rs`).
    watch: Option<Watch>,
    watching: Option<Task<()>>,
    empty: Entity<Empty>,
}

impl EventEmitter<ClipCopied> for ClipboardScreen {}

impl ClipboardScreen {
    pub fn new(first_name: Option<&str>, cx: &mut Context<Self>) -> Self {
        let mut this = Self {
            clips: Vec::new(),
            selected: None,
            copied: None,
            next_id: 0,
            watch: None,
            watching: None,
            empty: cx.new(|_| Empty::new(first_name)),
        };
        if Settings::load().sync_clipboard {
            this.send_what_i_copy(true, cx);
        }
        this
    }

    /// The switch was clicked. It's remembered for the next time the app starts.
    fn sync(&mut self, on: bool, cx: &mut Context<Self>) {
        let mut settings = Settings::load();
        settings.sync_clipboard = on;
        // If it can't be saved it still changes for now.
        let _ = settings.save();
        self.send_what_i_copy(on, cx);
    }

    /// Puts a clip at the top of the list: one that came from the phone, or one that went there.
    pub fn add(&mut self, text: String, direction: Direction, cx: &mut Context<Self>) {
        // The same thing again only moves up.
        self.clips
            .retain(|clip| clip.text != text || clip.direction != direction);
        self.clips.insert(
            0,
            Clip {
                id: self.next_id,
                text,
                direction,
                copied_at: SystemTime::now(),
            },
        );
        self.next_id += 1;
        self.clips.truncate(MOST_CLIPS);
        self.selected = None;
        cx.notify();
    }

    /// The phone copied this. It's listed, and while syncing is on it also goes straight onto this
    /// computer's clipboard, ready to paste, as the phone does with what's copied here.
    pub fn arrived(&mut self, text: String, cx: &mut Context<Self>) {
        if let Some(watch) = &mut self.watch {
            cx.write_to_clipboard(ClipboardItem::new_string(text.clone()));
            // Or it would go straight back to the phone.
            watch.wrote(&text);
        }
        self.add(text, Direction::FromPhone, cx);
    }

    /// The last thing that was copied here and sent, while sending is on. The phone gets it again
    /// when it comes back, in case it was away when it was copied.
    pub fn last_copied(&self) -> Option<String> {
        self.watch.as_ref()?;
        let sent = self
            .clips
            .iter()
            .find(|clip| clip.direction == Direction::ToPhone);
        sent.map(|clip| clip.text.clone())
    }

    /// Starts or stops sending what's copied on this computer.
    fn send_what_i_copy(&mut self, on: bool, cx: &mut Context<Self>) {
        self.watch = on.then(|| Watch::start(cx));
        self.watching = on.then(|| {
            cx.spawn(async move |this, cx| {
                loop {
                    cx.background_executor().timer(LOOK_EVERY).await;
                    let looked = this.update(cx, |this, cx| {
                        let copied = this.watch.as_mut().and_then(|watch| watch.new_text(cx));
                        if let Some(text) = copied {
                            cx.emit(ClipCopied(text));
                        }
                    });
                    if looked.is_err() {
                        return;
                    }
                }
            })
        });
        cx.notify();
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
                switch("Sync the clipboard", self.watch.is_some())
                    .on_click(cx.listener(|this, _, _, cx| this.sync(this.watch.is_none(), cx))),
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
                            // Or it would go straight back to the phone.
                            if let Some(watch) = &mut this.watch {
                                watch.wrote(&text);
                            }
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
