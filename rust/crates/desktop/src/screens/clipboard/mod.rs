//! Things copied on one device, to paste on the other.
//!
//! While "Sync the clipboard" is on, what's copied on this computer is sent to the phone, and what
//! the phone sends goes straight onto this computer's clipboard. Everything is listed here as
//! cards, lighter for the phone's and darker for this computer's, each with one button: copy for
//! what the phone sent, send again for what was copied here. They're forgotten after three hours,
//! as on the phone. The connection itself belongs to the Files screen, so this one only says what
//! it wants sent: see `ClipCopied`.

mod address;
mod empty;
mod watch;

use std::time::SystemTime;

use std::time::Duration;

use gpui::{
    ClipboardItem, Context, Entity, EventEmitter, FocusHandle, Task, Window, div, prelude::*, px,
};
use syncbridge_core::{Clip, Direction, format};

use super::{Whereabouts, pane_header};
use crate::settings::Settings;
use crate::theme::{self, Theme};
use crate::ui::{Follows, focus_of, icon_button, round_button, round_word, switch};
use address::web_address;
use empty::{Empty, Says};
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
    /// The last one whose button did its work: it was copied, or the phone has it.
    done: Option<u64>,
    /// The one that couldn't be sent when someone pressed its button, and why.
    not_sent: Option<(u64, String)>,
    /// The text whose button was just pressed. The answer comes back in a moment.
    pressed: Option<String>,
    next_id: u64,
    /// The last clip that went to the phone, and the id it was sent with. `None` once the phone
    /// has it.
    unconfirmed: Option<Unconfirmed>,
    /// On until someone switches it off.
    syncs: bool,
    /// What the phone is called. `None` without one.
    phone: Option<String>,
    whereabouts: Whereabouts,
    /// `Some` while syncing is on and there's a phone. What a password manager copies is left
    /// alone either way (see `watch.rs`).
    watch: Option<Watch>,
    watching: Option<Task<()>>,
    _forgetting: Task<()>,
    empty: Entity<Empty>,
    list: Follows,
}

struct Unconfirmed {
    clip: u64,
    sent_as: u64,
    /// Someone pressed its button, and waits to see if it worked.
    by_hand: bool,
}

impl EventEmitter<ClipCopied> for ClipboardScreen {}

impl ClipboardScreen {
    pub fn new(first_name: Option<&str>, cx: &mut Context<Self>) -> Self {
        Self {
            clips: Vec::new(),
            done: None,
            not_sent: None,
            pressed: None,
            next_id: 0,
            unconfirmed: None,
            syncs: Settings::load().sync_clipboard,
            // `phone_changed` says so, and then the watching starts.
            phone: None,
            whereabouts: Whereabouts::Looking,
            watch: None,
            watching: None,
            _forgetting: Self::forget_old_clips(cx),
            empty: cx.new(|_| Empty::new(first_name)),
            list: Follows::default(),
        }
    }

    pub fn is_syncing(&self) -> bool {
        self.syncs
    }

    /// Another phone was connected, or none is left. What the last one didn't get is none of this
    /// one's business.
    pub fn phone_changed(&mut self, phone: Option<String>, cx: &mut Context<Self>) {
        self.unconfirmed = None;
        self.not_sent = None;
        self.phone = phone;
        self.watch_clipboard(cx);
        self.tell_empty(cx);
    }

    /// The phone arrived or left, or it's being looked for.
    pub fn phone_is(&mut self, whereabouts: Whereabouts, cx: &mut Context<Self>) {
        self.whereabouts = whereabouts;
        // It said why at that moment.
        self.not_sent = None;
        self.tell_empty(cx);
        cx.notify();
    }

    fn phone_name(&self) -> &str {
        self.phone.as_deref().unwrap_or("Your phone")
    }

    /// The empty screen has words of its own for each of these.
    fn tell_empty(&self, cx: &mut Context<Self>) {
        let phone = self.phone_name().to_string();
        let says = if !self.syncs {
            Says::Off
        } else if self.whereabouts == Whereabouts::Away {
            Says::Away(phone)
        } else {
            Says::Ready(phone)
        };
        self.empty.update(cx, |empty, cx| empty.say(says, cx));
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
        self.tell_empty(cx);
    }

    /// Text from this computer went to the phone, with this id.
    pub fn sent(&mut self, text: String, sent_as: u64, cx: &mut Context<Self>) {
        let by_hand = self.was_pressed(&text);
        self.add(text, Direction::ToPhone, cx);
        self.unconfirmed = self.clips.first().map(|clip| Unconfirmed {
            clip: clip.id,
            sent_as,
            by_hand,
        });
    }

    /// The same clip went once more.
    pub fn sent_again(&mut self, sent_as: u64) {
        if let Some(unconfirmed) = &mut self.unconfirmed {
            unconfirmed.sent_as = sent_as;
        }
    }

    /// The phone has what was sent with this id.
    pub fn reached(&mut self, sent_as: u64, cx: &mut Context<Self>) {
        let reached = self.unconfirmed.take_if(|clip| clip.sent_as == sent_as);
        if let Some(clip) = reached.filter(|clip| clip.by_hand) {
            self.done = Some(clip.clip);
            self.not_sent = None;
            cx.notify();
        }
    }

    /// The phone doesn't have what was sent with this id. It goes once more when the phone is
    /// back, so only someone who pressed the button hears about it.
    pub fn not_sent(&mut self, sent_as: u64, reason: String, cx: &mut Context<Self>) {
        let is_it = |clip: &&Unconfirmed| clip.sent_as == sent_as && clip.by_hand;
        if let Some(clip) = self.unconfirmed.as_ref().filter(is_it) {
            self.not_sent = Some((clip.clip, reason));
            cx.notify();
        }
    }

    /// Whether this text is there because someone pressed its button.
    fn was_pressed(&mut self, text: &str) -> bool {
        self.pressed.take_if(|pressed| pressed == text).is_some()
    }

    /// This was copied here while the phone was away, so it's only here. If it's something new,
    /// what came before it is old now.
    pub fn missed(&mut self, text: &str, cx: &mut Context<Self>) {
        self.unconfirmed
            .take_if(|_| self.clips.first().is_none_or(|clip| clip.text != text));
        if self.was_pressed(text) {
            let from_here = |clip: &&Clip| clip.direction == Direction::ToPhone;
            let mut clips = self.clips.iter().filter(from_here);
            let reason = not_here(self.phone_name(), self.whereabouts);
            let clip = clips.find(|clip| clip.text == text);
            self.not_sent = clip.map(|clip| (clip.id, reason));
            cx.notify();
        }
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
        self.done = None;
        self.not_sent = None;
        cx.notify();
    }

    /// The phone copied this. It's listed, and while syncing is on it also goes straight onto this
    /// computer's clipboard, ready to paste, as the phone does with what's copied here.
    /// Not while the phone controls this computer: then it could put anything there and paste it
    /// with a right click, which is as good as typing.
    pub fn arrived(&mut self, text: String, is_controlled: bool, cx: &mut Context<Self>) {
        if let Some(watch) = &mut self.watch
            && lands_by_itself(self.syncs, is_controlled)
        {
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
        let on = self.syncs && self.phone.is_some();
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

    fn header(
        &self,
        theme: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let set = cx.listener(|this, on: &bool, _, cx| this.sync(*on, cx));
        pane_header(theme, "Clipboard")
            .child(switch(
                theme,
                "Sync the clipboard",
                self.syncs,
                window,
                cx,
                set,
            ))
            .when(!self.clips.is_empty(), |header| {
                let clear = icon_button(theme, "trash", "Clear");
                header.child(clear.on_click(cx.listener(|this, _, _, cx| {
                    this.clips.clear();
                    this.done = None;
                    this.not_sent = None;
                    cx.notify();
                })))
            })
    }

    /// One thing that was copied, with the one thing to do with it: copy what the phone sent,
    /// or send what was copied here once more. Sending can't be pressed while the phone is away.
    /// What the phone sent can also be opened if it's a web address.
    fn card(
        &self,
        theme: &Theme,
        clip: &Clip,
        focus: &FocusHandle,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let id = clip.id;
        let text = clip.text.clone();
        let is_from_phone = clip.direction == Direction::FromPhone;
        let from = if is_from_phone {
            "From your phone"
        } else {
            "From this computer"
        };
        let when = format::ago(clip.copied_at, SystemTime::now());
        let (picture, does) = match (is_from_phone, self.done == Some(id)) {
            (true, true) => ("check", "Copied"),
            (false, true) => ("check", "It arrived"),
            (true, false) => ("copy", "Copy"),
            (false, false) => ("send", "Send again"),
        };
        let color = if is_from_phone {
            theme.from_phone
        } else {
            theme.from_here
        };
        let can_press = is_from_phone || self.whereabouts != Whereabouts::Away;
        let address = web_address(&clip.text).filter(|_| is_from_phone);
        let open = address.map(|address| {
            round_word(theme, ("open", id), "Open", color)
                .on_click(move |_, _, cx| cx.open_url(&address))
        });
        // After pressing its button in vain, that's what there is to know about it.
        let about = match &self.not_sent {
            Some((clip, reason)) if *clip == id => format!("Not sent. {reason}"),
            _ => format!("{from}, {}", when.to_lowercase()),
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
            .bg(color)
            .track_focus(focus)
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
                            .child(about),
                    ),
            )
            .children(open)
            .child(
                round_button(theme, ("do", id), picture, does, color, can_press).when(
                    can_press,
                    |button| {
                        button.on_click(cx.listener(move |this, _, _, cx| {
                            if is_from_phone {
                                cx.write_to_clipboard(ClipboardItem::new_string(text.clone()));
                                // Or it would go straight back to the phone.
                                if let Some(watch) = &mut this.watch {
                                    watch.wrote(&text);
                                }
                                this.done = Some(id);
                                cx.notify();
                            } else {
                                // The same way as when it was copied: it moves to the top if it left.
                                // `reached`, `not_sent` or `missed` says how it went.
                                this.pressed = Some(text.clone());
                                cx.emit(ClipCopied(text.clone()));
                            }
                        }))
                    },
                ),
            )
    }
}

/// Whether text from the phone goes onto this computer's clipboard without anyone asking for it.
fn lands_by_itself(syncs: bool, is_controlled: bool) -> bool {
    syncs && !is_controlled
}

/// Why something can't be sent at this moment, after someone tried.
fn not_here(phone: &str, whereabouts: Whereabouts) -> String {
    match whereabouts {
        Whereabouts::Away => format!("{phone} is away"),
        // Also in a gap that's too short to mention anywhere else.
        Whereabouts::Looking | Whereabouts::Here => {
            format!("Looking for {phone}. Try again in a moment")
        }
    }
}

/// What the grey card above the others says while nothing is sent: what's going on, and what that
/// means. There's nothing to press on it, because the phone connects by itself and the switch is
/// right above it.
fn nothing_is_sent(phone: &str, syncs: bool, whereabouts: Whereabouts) -> Option<(String, String)> {
    if !syncs {
        let means = format!("What you copy stays here. What {phone} sends is only listed.");
        Some(("Sync is off".into(), means))
    } else if whereabouts == Whereabouts::Away {
        Some((format!("{phone} is away"), empty::AWAY.into()))
    } else {
        None
    }
}

fn grey_card(theme: &Theme, (title, means): (String, String)) -> impl IntoElement + use<> {
    div()
        .flex_none()
        .px(px(14.))
        .py(px(11.))
        .rounded(px(10.))
        .bg(theme.grey)
        .text_color(theme.grey_text)
        .child(div().text_size(px(14.)).line_height(px(20.)).child(title))
        .child(div().mt(px(2.)).text_size(px(12.)).child(means))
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
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = theme::of(window);
        let screen = div()
            .size_full()
            .flex()
            .flex_col()
            .child(self.header(theme, window, cx));
        if self.clips.is_empty() {
            return screen.child(div().flex_1().min_h_0().child(self.empty.clone()));
        }

        let note = nothing_is_sent(self.phone_name(), self.syncs, self.whereabouts);
        let above = usize::from(note.is_some());
        let mut cards = Vec::new();
        let mut focused = None;
        for (index, clip) in self.clips.iter().enumerate() {
            let focus = focus_of(("card", clip.id), window, cx);
            if focus.contains_focused(window, cx) {
                focused = Some(above + index);
            }
            cards.push(self.card(theme, clip, &focus, cx));
        }
        self.list.keep_in_sight(focused, window);
        screen
            .child(
                div()
                    .id("clips")
                    .track_scroll(&self.list.scroll)
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .px(px(20.))
                    .py(px(14.))
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .children(note.map(|note| grey_card(theme, note)))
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
    fn says_so_while_nothing_can_be_sent() {
        use Whereabouts::{Away, Here, Looking};
        let says = |syncs, whereabouts| {
            let note = nothing_is_sent("Zoë’s phone", syncs, whereabouts);
            note.map(|(title, means)| format!("{title}. {means}"))
        };
        assert_eq!(
            says(true, Away).unwrap(),
            "Zoë’s phone is away. What you copy now isn’t sent. Nothing is kept for later."
        );
        // Without syncing nothing would be sent anyway, whether the phone is here or not.
        for whereabouts in [Away, Here, Looking] {
            assert_eq!(
                says(false, whereabouts).unwrap(),
                "Sync is off. What you copy stays here. What Zoë’s phone sends is only listed."
            );
        }
        // Short gaps aren't worth it.
        assert_eq!((says(true, Here), says(true, Looking)), (None, None));

        assert_eq!(not_here("Zoë’s phone", Away), "Zoë’s phone is away");
        assert_eq!(
            not_here("Zoë’s phone", Looking),
            "Looking for Zoë’s phone. Try again in a moment"
        );
    }

    #[test]
    fn a_phone_in_control_cannot_fill_the_clipboard() {
        assert!(lands_by_itself(true, false));
        assert!(!lands_by_itself(true, true));
        assert!(!lands_by_itself(false, false) && !lands_by_itself(false, true));
    }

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
