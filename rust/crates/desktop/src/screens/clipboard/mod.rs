//! Things copied on one device, to paste on the other.
//!
//! While "Sync the clipboard" is on, what's copied on this computer is sent to the phone, and what
//! the phone sends goes straight onto this computer's clipboard. Everything is listed here as
//! cards, lighter for the phone's and darker for this computer's, each with one button: copy for
//! what the phone sent, send again for what was copied here. They're forgotten after three hours,
//! as on the phone. The connection itself belongs to the Files screen, so this one only says what
//! it wants sent: see `ClipCopied`.

mod empty;
mod watch;

use std::time::SystemTime;

use std::time::Duration;

use gpui::{ClipboardItem, Context, Entity, EventEmitter, Task, Window, div, prelude::*, px};
use syncbridge_core::{Clip, Direction, format};

use super::pane_header;
use crate::settings::Settings;
use crate::theme;
use crate::ui::{icon, icon_button, switch};
use empty::Empty;
use watch::Watch;

/// How often to see if something new was copied. On macOS that's only a number to compare.
const LOOK_EVERY: Duration = Duration::from_millis(500);
/// Older ones drop off the end.
const MOST_CLIPS: usize = 50;
/// How long copied text is kept, and how often to look for what's older.
const CLIP_LASTS: Duration = Duration::from_secs(3 * 60 * 60);
const FORGET_EVERY: Duration = Duration::from_secs(60);

/// Something was copied on this computer, and should go to the phone.
pub struct ClipCopied(pub String);

pub struct ClipboardScreen {
    /// Newest first.
    clips: Vec<Clip>,
    /// The last one copied from this screen, to confirm it worked.
    copied: Option<u64>,
    next_id: u64,
    /// The last clip that went to the phone, and the id it was sent with. `None` once the phone
    /// has it.
    unconfirmed: Option<Unconfirmed>,
    /// On until someone switches it off.
    syncs: bool,
    has_phone: bool,
    /// `Some` while syncing is on and there's a phone. What a password manager copies is left
    /// alone either way (see `watch.rs`).
    watch: Option<Watch>,
    watching: Option<Task<()>>,
    _forgetting: Task<()>,
    empty: Entity<Empty>,
}

struct Unconfirmed {
    clip: u64,
    sent_as: u64,
}

impl EventEmitter<ClipCopied> for ClipboardScreen {}

impl ClipboardScreen {
    pub fn new(first_name: Option<&str>, cx: &mut Context<Self>) -> Self {
        Self {
            clips: Vec::new(),
            copied: None,
            next_id: 0,
            unconfirmed: None,
            syncs: Settings::load().sync_clipboard,
            // `phone_changed` says so, and then the watching starts.
            has_phone: false,
            watch: None,
            watching: None,
            _forgetting: Self::forget_old_clips(cx),
            empty: cx.new(|_| Empty::new(first_name)),
        }
    }

    pub fn is_syncing(&self) -> bool {
        self.syncs
    }

    /// Another phone was connected, or none is left. What the last one didn't get is none of this
    /// one's business.
    pub fn phone_changed(&mut self, has_phone: bool, cx: &mut Context<Self>) {
        self.unconfirmed = None;
        self.has_phone = has_phone;
        self.watch_clipboard(cx);
    }

    /// The switch was clicked, here or in Settings. It's remembered for the next time the app
    /// starts.
    pub fn sync(&mut self, on: bool, cx: &mut Context<Self>) {
        let mut settings = Settings::load();
        settings.sync_clipboard = on;
        // If it can't be saved it still changes for now.
        let _ = settings.save();
        self.syncs = on;
        self.watch_clipboard(cx);
    }

    /// Text from this computer went to the phone, with this id.
    pub fn sent(&mut self, text: String, sent_as: u64, cx: &mut Context<Self>) {
        self.add(text, Direction::ToPhone, cx);
        self.unconfirmed = self.clips.first().map(|clip| Unconfirmed {
            clip: clip.id,
            sent_as,
        });
    }

    /// The same clip went once more.
    pub fn sent_again(&mut self, sent_as: u64) {
        if let Some(unconfirmed) = &mut self.unconfirmed {
            unconfirmed.sent_as = sent_as;
        }
    }

    /// The phone has what was sent with this id.
    pub fn reached(&mut self, sent_as: u64) {
        self.unconfirmed.take_if(|clip| clip.sent_as == sent_as);
    }

    /// This was copied here while the phone was away, so it's only here. If it's something new,
    /// what came before it is old now.
    pub fn missed(&mut self, text: &str) {
        self.unconfirmed
            .take_if(|_| self.clips.first().is_none_or(|clip| clip.text != text));
    }

    /// Puts a clip at the top of the list: one that came from the phone, or one that went there.
    fn add(&mut self, text: String, direction: Direction, cx: &mut Context<Self>) {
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
        self.copied = None;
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

    /// What the phone gets once more when it's back, while syncing is on. It may have been asleep
    /// when that was sent, before anyone noticed it was gone.
    pub fn to_send_again(&self) -> Option<String> {
        let unconfirmed = self.unconfirmed.as_ref().filter(|_| self.syncs)?;
        to_send_again(&self.clips, unconfirmed.clip).map(|clip| clip.text.clone())
    }

    /// Drops what was copied more than three hours ago, for as long as the screen lives.
    fn forget_old_clips(cx: &mut Context<Self>) -> Task<()> {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(FORGET_EVERY).await;
                let looked = this.update(cx, |this, cx| {
                    let before = this.clips.len();
                    this.clips.retain(|clip| is_fresh(clip, SystemTime::now()));
                    if this.clips.len() != before {
                        cx.notify();
                    }
                });
                if looked.is_err() {
                    return;
                }
            }
        })
    }

    /// Starts or stops looking for what's copied on this computer. Without a phone there's nobody
    /// to send it to.
    fn watch_clipboard(&mut self, cx: &mut Context<Self>) {
        let on = self.syncs && self.has_phone;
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

    fn header(&self, cx: &mut Context<Self>) -> impl IntoElement {
        pane_header("Clipboard")
            .child(
                switch("Sync the clipboard", self.syncs)
                    .on_click(cx.listener(|this, _, _, cx| this.sync(!this.syncs, cx))),
            )
            .when(!self.clips.is_empty(), |header| {
                header.child(icon_button("trash").on_click(cx.listener(|this, _, _, cx| {
                    this.clips.clear();
                    this.copied = None;
                    cx.notify();
                })))
            })
    }

    /// One thing that was copied, with the one thing to do with it: copy what the phone sent,
    /// or send what was copied here once more.
    fn card(&self, clip: &Clip, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let theme = theme::light();
        let id = clip.id;
        let text = clip.text.clone();
        let is_from_phone = clip.direction == Direction::FromPhone;
        let from = if is_from_phone {
            "From your phone"
        } else {
            "From this computer"
        };
        let when = format::ago(clip.copied_at, SystemTime::now());
        let picture = match (is_from_phone, self.copied == Some(id)) {
            (true, true) => "check",
            (true, false) => "copy",
            (false, _) => "send",
        };

        div()
            .flex_none()
            .py(px(11.))
            .pl(px(14.))
            .pr(px(12.))
            .flex()
            .items_center()
            .gap(px(12.))
            .rounded(px(10.))
            .bg(if is_from_phone {
                theme.from_phone
            } else {
                theme.from_here
            })
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .line_clamp(3)
                            .text_size(px(14.))
                            .line_height(px(20.))
                            .child(clip.text.trim().to_string()),
                    )
                    .child(
                        div()
                            .mt(px(2.))
                            .text_size(px(12.))
                            .text_color(theme.muted)
                            .child(format!("{from}, {}", when.to_lowercase())),
                    ),
            )
            .child(
                div()
                    .id(("do", id))
                    .size(px(32.))
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .bg(theme.pane.opacity(0.7))
                    .hover(|button| button.bg(theme.pane))
                    .child(icon(picture, theme.accent).size(px(16.)))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if is_from_phone {
                            cx.write_to_clipboard(ClipboardItem::new_string(text.clone()));
                            // Or it would go straight back to the phone.
                            if let Some(watch) = &mut this.watch {
                                watch.wrote(&text);
                            }
                            this.copied = Some(id);
                            cx.notify();
                        } else {
                            // The same way as when it was copied: it moves to the top if it left.
                            cx.emit(ClipCopied(text.clone()));
                        }
                    })),
            )
    }
}

/// The clip to send again when the phone is back: the newest of all, if it's the one that the
/// phone never confirmed. Anything older would take the place of what's on the phone's clipboard
/// by now. `clips` has the newest first.
fn to_send_again(clips: &[Clip], unconfirmed: u64) -> Option<&Clip> {
    clips
        .first()
        .filter(|newest| newest.direction == Direction::ToPhone && newest.id == unconfirmed)
}

/// Whether something was copied less than three hours ago. A clock that was set back doesn't
/// make anything old.
fn is_fresh(clip: &Clip, now: SystemTime) -> bool {
    now.duration_since(clip.copied_at)
        .is_ok_and(|age| age < CLIP_LASTS)
        || clip.copied_at > now
}

impl Render for ClipboardScreen {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = theme::light();
        let screen = div().size_full().flex().flex_col().child(self.header(cx));
        if self.clips.is_empty() {
            return screen.child(div().flex_1().min_h_0().child(self.empty.clone()));
        }

        let cards: Vec<_> = self.clips.iter().map(|clip| self.card(clip, cx)).collect();
        screen
            .child(
                div()
                    .id("clips")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .px(px(20.))
                    .py(px(14.))
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .children(cards),
            )
            .child(
                div()
                    .flex_none()
                    .px(px(20.))
                    .pt(px(6.))
                    .pb(px(14.))
                    .text_size(px(12.))
                    .text_color(theme.muted)
                    .child("Copied text is forgotten after 3 hours"),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sends_again_only_what_the_phone_may_have_missed() {
        let clip = |id, direction| Clip {
            id,
            text: format!("text {id}"),
            direction,
            copied_at: SystemTime::now(),
        };
        let from_here = |id| clip(id, Direction::ToPhone);
        let again = |clips: &[Clip], id| to_send_again(clips, id).map(|clip| clip.id);

        assert_eq!(again(&[from_here(4), from_here(3)], 4), Some(4));
        // The phone copied something after it.
        assert_eq!(
            again(&[clip(5, Direction::FromPhone), from_here(4)], 4),
            None
        );
        // Something newer went from here, and that one is confirmed.
        assert_eq!(again(&[from_here(5), from_here(4)], 4), None);
        // The list was emptied, or it was forgotten after three hours.
        assert_eq!(again(&[], 4), None);
        assert_eq!(again(&[from_here(3)], 4), None);
    }

    #[test]
    fn forgets_after_three_hours() {
        let now = SystemTime::now();
        let copied = |ago: Duration| Clip {
            id: 0,
            text: "Rua das Flores 12".into(),
            direction: Direction::FromPhone,
            copied_at: now - ago,
        };
        assert!(is_fresh(&copied(Duration::ZERO), now));
        assert!(is_fresh(&copied(CLIP_LASTS - Duration::from_secs(1)), now));
        assert!(!is_fresh(&copied(CLIP_LASTS), now));
        // The clock was set back since.
        assert!(is_fresh(
            &copied(Duration::ZERO),
            now - Duration::from_secs(600)
        ));
    }
}
