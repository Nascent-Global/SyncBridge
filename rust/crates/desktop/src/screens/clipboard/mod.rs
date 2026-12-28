//! Things copied on one device, to paste on the other.
//!
//! While "Sync the clipboard" is on, what's copied on this computer is sent to the phone, and what
//! the phone sends goes straight onto this computer's clipboard. Everything is listed here as
//! cards, lighter for the phone's and darker for this computer's, each with one button: copy for
//! what the phone sent, send again for what was copied here. They're forgotten after three hours,
//! as on the phone. The connection itself belongs to the Files screen, so this one only says what
//! it wants sent: see `ClipCopied` and `PictureCopied`.
//!
//! A picture is a card like the others, led by a small preview of it (`picture.rs`). One that's
//! too big for the clipboard, or that the phone doesn't take there, can go as a file. A web
//! address that was copied here can be opened on the phone, if its person says yes.

mod address;
mod empty;
mod picture;
mod watch;

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::SystemTime;

use std::time::Duration;

use futures_channel::mpsc::{UnboundedSender, unbounded};
use gpui::{
    AnyElement, ClipboardItem, Context, Entity, EventEmitter, FocusHandle, RenderImage,
    SvgRenderer, Task, Window, div, img, prelude::*, px,
};
use syncbridge_core::net::{Answer, Can, MAX_PICTURE, Picture, WebAddress};
use syncbridge_core::{Clip, Direction, format};

use super::problem::{self, During};
use super::{ForPanel, Nothing, Whereabouts, nothing_here, opens_there, pane_header};
use crate::settings::Settings;
use crate::theme::{self, Theme, role};
use crate::ui::{
    Follows, Type, button, focus_of, icon_button, room, round_button, round_word, round_word_plain,
    switch,
};
use address::web_address;
use empty::{Empty, Says};
use watch::{Copied, Watch};

#[cfg(target_os = "macos")]
pub use watch::is_secret;

/// How often to see if something new was copied. On macOS that's only a number to compare.
const LOOK_EVERY: Duration = Duration::from_millis(500);
/// Older ones drop off the end.
const MOST_CLIPS: usize = 50;
/// How long copied text is kept, and how often to look for what's older.
const CLIP_LASTS: Duration = Duration::from_secs(3 * 60 * 60);
const FORGET_EVERY: Duration = Duration::from_secs(60);

/// All the pictures in the list together don't take more memory than this. Older ones drop off
/// the end, and the newest always stays.
const MOST_PICTURE_BYTES: u64 = 64 * 1024 * 1024;

/// Something was copied on this computer, and should go to the phone.
pub struct ClipCopied(pub String);

/// A picture was copied on this computer, and should go to the phone. `clip` is its card, which
/// hears how that went with `ClipboardScreen::picture_went`.
pub struct PictureCopied {
    pub clip: u64,
    pub picture: Picture,
}

/// Someone wants this web address opened on the phone. `clip` is its card, which hears how that
/// went with `ClipboardScreen::address_offered`.
pub struct OpenOnPhone {
    pub clip: u64,
    pub address: WebAddress,
}

/// A picture should go to the phone as a file. It's here.
pub struct SendAsFile(pub PathBuf);

/// "Sync the clipboard" was switched on or off: see `ClipboardScreen::is_syncing`.
pub struct SyncChanged;

/// What to send to the phone once more when it's back.
pub enum Again {
    Text(String),
    Picture(Picture),
}

/// A picture in the list. Its card is the `Clip` with the same number, which has no text.
struct Shot {
    holds: Holds,
    /// 96 pixels square.
    preview: Arc<RenderImage>,
    /// It's on its way to the phone. Each picture knows that for itself, because a second one
    /// can be copied before the first has arrived.
    going: Option<Going>,
    /// It was copied before the phone said what it takes, and goes once the phone says it
    /// takes pictures.
    waits: bool,
    /// Where it is as a file, once it went as one.
    as_file: Option<PathBuf>,
}

#[derive(Clone, Copy)]
struct Going {
    /// What the link calls it. `None` for the moment before it's sent.
    sent_as: Option<u64>,
    /// Someone pressed its button, and waits to see if it worked.
    by_hand: bool,
}

/// The picture itself.
enum Holds {
    /// As it goes to the phone, or onto this computer's clipboard.
    Fits(Picture),
    /// More than the clipboard takes. It can only go as a file.
    TooBig(Vec<u8>),
}

impl Holds {
    fn bytes(&self) -> &[u8] {
        match self {
            Holds::Fits(picture) => picture.bytes(),
            Holds::TooBig(bytes) => bytes,
        }
    }
}

/// How a picture stands, which decides what its card says and ends in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stands {
    /// Where it's from and when, with the button that a card of text has.
    AsText,
    /// On its way to the phone. Nothing to press.
    Going,
    /// These two have "Send as a file".
    TooBig,
    PhoneCannot,
    WentAsFile,
}

/// `takes_pictures` is what the phone said about its clipboard, and `None` until it has said:
/// nothing is claimed about a phone that hasn't.
fn stands(
    is_from_phone: bool,
    fits: bool,
    takes_pictures: Option<bool>,
    is_going: bool,
    went_as_file: bool,
) -> Stands {
    if is_from_phone {
        Stands::AsText
    } else if went_as_file {
        Stands::WentAsFile
    } else if !fits {
        Stands::TooBig
    } else if takes_pictures == Some(false) {
        Stands::PhoneCannot
    } else if is_going {
        Stands::Going
    } else {
        Stands::AsText
    }
}

/// The line under a picture's size, where it isn't the usual one.
fn about_picture(stands: Stands, phone: &str) -> Option<String> {
    match stands {
        Stands::AsText => None,
        Stands::Going => Some(format!("Going to {phone}")),
        Stands::TooBig => Some(
            "Too big for the clipboard, which takes pictures up to 5 MB. It can go as a file."
                .into(),
        ),
        Stands::PhoneCannot => Some(format!(
            "{phone} can’t take a picture on its clipboard. It can go as a file."
        )),
        Stands::WentAsFile => Some("Sent as a file. It’s in Files".into()),
    }
}

/// A picture that has to be opened before it's listed: one that was copied here, as the
/// clipboard holds it, or one that the phone sent.
enum ToOpen {
    Copied(gpui::Image),
    Arrived {
        picture: Picture,
        is_controlled: bool,
    },
}

/// The same once it's open, with its preview.
enum Open {
    Copied(Vec<u8>),
    Arrived {
        picture: Picture,
        is_controlled: bool,
    },
}

impl ToOpen {
    /// `None` for what isn't a picture that can be shown. That's never listed, sent, or put on
    /// the clipboard.
    fn open(self, renderer: SvgRenderer) -> Option<(Open, Arc<RenderImage>)> {
        match self {
            ToOpen::Copied(copied) => {
                let bytes = picture::for_phone(copied)?;
                let preview = picture::preview(&bytes, renderer)?;
                Some((Open::Copied(bytes), preview))
            }
            ToOpen::Arrived {
                picture,
                is_controlled,
            } => {
                let preview = picture::preview(picture.bytes(), renderer)?;
                let open = Open::Arrived {
                    picture,
                    is_controlled,
                };
                Some((open, preview))
            }
        }
    }
}

/// The web address that the phone was asked to open.
struct Offered {
    clip: u64,
    /// What the link calls the question. `None` until it's sent.
    id: Option<u64>,
    /// `None` while the phone's person hasn't said.
    answer: Option<Answer>,
}

pub struct ClipboardScreen {
    /// Newest first.
    clips: Vec<Clip>,
    /// The last one whose button did its work: it was copied, or the phone has it.
    done: Option<u64>,
    /// The one that couldn't be sent when someone pressed its button, and why.
    not_sent: Option<(u64, String)>,
    /// The text whose button was just pressed. The answer comes back in a moment.
    pressed: Option<String>,
    /// The same for a picture, by its card.
    pressed_picture: Option<u64>,
    /// The pictures among the clips, by their number.
    pictures: HashMap<u64, Shot>,
    /// Pictures are opened one after the other, away from the screen. This is where they wait.
    to_open: UnboundedSender<ToOpen>,
    _opening: Task<()>,
    /// What the phone said that it can do. `None` until it has said, and then nothing is
    /// claimed about it.
    phone_can: Option<Can>,
    /// The phone controls this computer right now.
    is_controlled: bool,
    offered: Option<Offered>,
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
impl EventEmitter<PictureCopied> for ClipboardScreen {}
impl EventEmitter<OpenOnPhone> for ClipboardScreen {}
impl EventEmitter<SendAsFile> for ClipboardScreen {}
impl EventEmitter<SyncChanged> for ClipboardScreen {}

impl ClipboardScreen {
    pub fn new(first_name: Option<&str>, cx: &mut Context<Self>) -> Self {
        // What went as a file the last time is of no use any more.
        if let Ok(folder) = picture::folder() {
            picture::tidy_up(&folder);
        }
        let (to_open, opening) = Self::open_pictures(cx);
        Self {
            clips: Vec::new(),
            done: None,
            not_sent: None,
            pressed: None,
            pressed_picture: None,
            pictures: HashMap::new(),
            to_open,
            _opening: opening,
            phone_can: None,
            is_controlled: false,
            offered: None,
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

    /// How many things are listed, for whoever has to know how tall the list is.
    pub fn listed(&self) -> usize {
        self.clips.len()
    }

    pub fn is_syncing(&self) -> bool {
        self.syncs
    }

    /// Another phone was connected, or none is left. What the last one didn't get is none of this
    /// one's business.
    pub fn phone_changed(&mut self, phone: Option<String>, cx: &mut Context<Self>) {
        self.unconfirmed = None;
        self.not_sent = None;
        self.offered = None;
        self.phone_can = None;
        self.nothing_is_going();
        self.phone = phone;
        self.watch_clipboard(cx);
        self.tell_empty(cx);
    }

    /// The phone arrived or left, or it's being looked for.
    pub fn phone_is(&mut self, whereabouts: Whereabouts, cx: &mut Context<Self>) {
        self.whereabouts = whereabouts;
        // It said why at that moment.
        self.not_sent = None;
        if whereabouts == Whereabouts::Away {
            // Whatever was under way went with the connection, also if nothing said so.
            self.nothing_is_going();
            if let Some(offered) = &mut self.offered {
                offered.answer.get_or_insert(Answer::Away);
            }
        }
        self.tell_empty(cx);
        cx.notify();
    }

    /// The phone said what it can do with pictures and web addresses. A picture that was copied
    /// before it said goes now, if the phone takes pictures: the oldest first, so that the newest
    /// is what the phone can paste.
    pub fn phone_can(&mut self, can: Can, cx: &mut Context<Self>) {
        if self.phone_can == Some(can) {
            return;
        }
        self.phone_can = Some(can);
        let goes = goes_now(can.take_pictures, self.syncs, self.whereabouts);
        for clip in self.clips.iter().rev() {
            let Some(shot) = self.pictures.get_mut(&clip.id) else {
                continue;
            };
            if std::mem::take(&mut shot.waits)
                && goes
                && let Holds::Fits(picture) = &shot.holds
            {
                shot.going = Some(Going {
                    sent_as: None,
                    by_hand: false,
                });
                let (clip, picture) = (clip.id, picture.clone());
                cx.emit(PictureCopied { clip, picture });
            }
        }
        cx.notify();
    }

    /// The phone took control of this computer, or let go.
    pub fn controlled(&mut self, is_controlled: bool) {
        self.is_controlled = is_controlled;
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
        cx.emit(SyncChanged);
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
            if let Some(shot) = self.pictures.get_mut(&unconfirmed.clip) {
                shot.going = Some(Going {
                    sent_as: Some(sent_as),
                    by_hand: false,
                });
            }
        }
    }

    /// No picture is on its way any more, or waits to go.
    fn nothing_is_going(&mut self) {
        for shot in self.pictures.values_mut() {
            shot.going = None;
            shot.waits = false;
        }
    }

    /// The picture that went with this id, if it's still on its way: its card and how it went.
    fn picture_going(&mut self, sent_as: u64) -> Option<(u64, Going)> {
        let is_it = |going: &Going| going.sent_as == Some(sent_as);
        let mut going = self.pictures.iter_mut();
        let (clip, shot) = going.find(|(_, shot)| shot.going.as_ref().is_some_and(is_it))?;
        Some((*clip, shot.going.take()?))
    }

    /// The phone has what was sent with this id. A picture's card says so by itself, because
    /// it said before that the picture was on its way.
    pub fn reached(&mut self, sent_as: u64, cx: &mut Context<Self>) {
        let reached = self.unconfirmed.take_if(|clip| clip.sent_as == sent_as);
        let picture = self.picture_going(sent_as).map(|(clip, _)| clip);
        let text = reached.filter(|clip| clip.by_hand).map(|clip| clip.clip);
        if let Some(clip) = picture.or(text) {
            self.done = Some(clip);
            self.not_sent = None;
        }
        cx.notify();
    }

    /// The phone doesn't have what was sent with this id. It goes once more when the phone is
    /// back, so only someone who pressed the button hears about it.
    pub fn not_sent(&mut self, sent_as: u64, reason: String, cx: &mut Context<Self>) {
        let picture = self.picture_going(sent_as);
        let picture = picture.map(|(clip, going)| (clip, going.by_hand));
        let is_it = |clip: &&Unconfirmed| clip.sent_as == sent_as;
        let text = self.unconfirmed.as_ref().filter(is_it);
        let text = text.map(|clip| (clip.clip, clip.by_hand));
        if let Some((clip, true)) = picture.or(text) {
            self.not_sent = Some((clip, reason));
        }
        cx.notify();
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
    /// Returns its number. A picture has no text.
    fn add(&mut self, text: String, direction: Direction, cx: &mut Context<Self>) -> u64 {
        // The same text again only moves up.
        self.clips.retain(|clip| {
            clip.text.is_empty() || clip.text != text || clip.direction != direction
        });
        let id = self.next_id;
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
        self.tidy();
        cx.notify();
        id
    }

    /// Lets go of the pictures whose cards are gone, and of the oldest ones when together they
    /// take too much memory. Whatever was said about a card that's gone is forgotten too.
    fn tidy(&mut self) {
        let sizes = self.clips.iter().filter_map(|clip| {
            let shot = self.pictures.get(&clip.id)?;
            Some((clip.id, shot.holds.bytes().len() as u64))
        });
        let too_many = too_many_pictures(&sizes.collect::<Vec<_>>(), MOST_PICTURE_BYTES);
        self.clips.retain(|clip| !too_many.contains(&clip.id));
        let clips = &self.clips;
        let is_listed = |id: u64| clips.iter().any(|clip| clip.id == id);
        self.pictures.retain(|id, _| is_listed(*id));
        self.offered.take_if(|offered| !is_listed(offered.clip));
        self.unconfirmed.take_if(|sent| !is_listed(sent.clip));
    }

    /// Opens the pictures that wait for it, one at a time and away from the screen: each takes a
    /// lot of memory for a moment.
    fn open_pictures(cx: &mut Context<Self>) -> (UnboundedSender<ToOpen>, Task<()>) {
        let (to_open, mut waiting) = unbounded::<ToOpen>();
        let opening = cx.spawn(async move |this, cx| {
            while let Ok(picture) = waiting.recv().await {
                let renderer = cx.update(|cx| cx.svg_renderer());
                let open = async move { picture.open(renderer) };
                let open = cx.background_executor().spawn(open).await;
                let listed = this.update(cx, |this, cx| {
                    if let Some((picture, preview)) = open {
                        this.opened(picture, preview, cx);
                    }
                });
                if listed.is_err() {
                    return;
                }
            }
        });
        (to_open, opening)
    }

    /// The phone copied this picture. It's listed once it could be opened, and while syncing is
    /// on it also goes onto this computer's clipboard, as text from the phone does.
    pub fn picture_arrived(&mut self, picture: Picture, is_controlled: bool) {
        let _ = self.to_open.unbounded_send(ToOpen::Arrived {
            picture,
            is_controlled,
        });
    }

    fn opened(&mut self, picture: Open, preview: Arc<RenderImage>, cx: &mut Context<Self>) {
        let mut waits = false;
        let (holds, direction, goes) = match picture {
            Open::Arrived {
                picture,
                is_controlled,
            } => {
                // Or by now: the phone may have taken over since it sent this.
                let is_controlled = is_controlled || self.is_controlled;
                if let Some(watch) = &mut self.watch
                    && lands_by_itself(self.syncs, is_controlled)
                    && let Some(copy) = picture::for_clipboard(picture.bytes())
                {
                    // Or it would go straight back to the phone.
                    watch.wrote_picture(&copy);
                    cx.write_to_clipboard(ClipboardItem::new_image(&copy));
                }
                (Holds::Fits(picture), Direction::FromPhone, None)
            }
            // The switch was flipped off while this was being opened, or the phone is away:
            // nothing is sent, and what isn't sent isn't listed.
            Open::Copied(_) if !sends_copies(self.watch.is_some(), self.whereabouts) => return,
            Open::Copied(bytes) if bytes.len() > MAX_PICTURE => {
                (Holds::TooBig(bytes), Direction::ToPhone, None)
            }
            Open::Copied(bytes) => {
                let Ok(picture) = Picture::new(bytes) else {
                    return;
                };
                let takes = self.phone_can.map(|can| can.take_pictures);
                let goes = (takes == Some(true)).then(|| picture.clone());
                waits = takes.is_none();
                (Holds::Fits(picture), Direction::ToPhone, goes)
            }
        };
        let clip = self.add(String::new(), direction, cx);
        let shot = Shot {
            holds,
            preview,
            // `picture_went` says in a moment what the link calls it.
            going: goes.as_ref().map(|_| Going {
                sent_as: None,
                by_hand: false,
            }),
            waits,
            as_file: None,
        };
        self.pictures.insert(clip, shot);
        // A picture may be big enough on its own to push older ones out.
        self.tidy();
        if let Some(picture) = goes {
            cx.emit(PictureCopied { clip, picture });
        }
    }

    /// How it went with sending the picture on this card: the id that `reached` or `not_sent` has
    /// later, or `None` while the phone isn't connected.
    pub fn picture_went(&mut self, clip: u64, sent_as: Option<u64>, cx: &mut Context<Self>) {
        let by_hand = self.pressed_picture.take_if(|card| *card == clip).is_some();
        let Some(shot) = self.pictures.get_mut(&clip) else {
            return;
        };
        shot.going = sent_as.map(|sent_as| Going {
            sent_as: Some(sent_as),
            by_hand,
        });
        match sent_as {
            Some(sent_as) => {
                self.unconfirmed = Some(Unconfirmed {
                    clip,
                    sent_as,
                    by_hand,
                });
            }
            None if by_hand => {
                let reason = not_here(self.phone_name(), self.whereabouts);
                self.not_sent = Some((clip, reason));
            }
            // It was copied in a moment without the phone. Like text, it's only listed if it
            // could be sent.
            None => {
                self.clips.retain(|listed| listed.id != clip);
                self.tidy();
            }
        }
        cx.notify();
    }

    /// The picture on this card goes to the phone the way files go, and is asked about there.
    /// It's written to a file once, and that file goes again when the button is pressed again.
    fn send_as_file(&mut self, clip: u64, cx: &mut Context<Self>) {
        let Some(shot) = self.pictures.get_mut(&clip) else {
            return;
        };
        let is_there = |file: &PathBuf| picture::is_real(file, false);
        let file = match shot.as_file.clone().filter(is_there) {
            Some(file) => Ok(file),
            None => picture::folder()
                .and_then(|folder| picture::save_as_file(&folder, clip, shot.holds.bytes())),
        };
        match file {
            Ok(file) => {
                shot.as_file = Some(file.clone());
                self.not_sent = None;
                cx.emit(SendAsFile(file));
            }
            Err(error) => {
                let reason = problem::words(error, During::Sending, self.phone_name());
                self.not_sent = Some((clip, reason));
            }
        }
        cx.notify();
    }

    /// The phone was asked to open the address on this card, with this id, or it couldn't be
    /// asked at all.
    pub fn address_offered(&mut self, clip: u64, id: Option<u64>, cx: &mut Context<Self>) {
        self.offered = Some(Offered {
            clip,
            id,
            answer: id.is_none().then_some(Answer::Away),
        });
        cx.notify();
    }

    /// What the phone's person said to the address that was offered with this id.
    pub fn address_answered(&mut self, id: u64, answer: Answer, cx: &mut Context<Self>) {
        let is_it = |offered: &&mut Offered| offered.id == Some(id);
        if let Some(offered) = self.offered.as_mut().filter(is_it) {
            offered.answer = Some(answer);
            cx.notify();
        }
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
    pub fn to_send_again(&self) -> Option<Again> {
        let unconfirmed = self.unconfirmed.as_ref().filter(|_| self.syncs)?;
        let clip = to_send_again(&self.clips, unconfirmed.clip)?;
        match self.pictures.get(&clip.id) {
            None => Some(Again::Text(clip.text.clone())),
            Some(Shot {
                holds: Holds::Fits(picture),
                ..
            }) => Some(Again::Picture(picture.clone())),
            Some(_) => None,
        }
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
                        this.tidy();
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
                        match this.watch.as_mut().and_then(|watch| watch.new_copy(cx)) {
                            Some(Copied::Text(text)) => cx.emit(ClipCopied(text)),
                            // It's listed and sent once it could be opened.
                            Some(Copied::Picture(picture)) => {
                                let _ = this.to_open.unbounded_send(ToOpen::Copied(picture));
                            }
                            None => {}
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
                // In Material "Clear" is a word, as the pictures have it.
                let clear = if theme.is_material() {
                    button(theme, "Clear")
                } else {
                    icon_button(theme, "trash", "Clear")
                };
                header.child(clear.on_click(cx.listener(|this, _, _, cx| this.clear(cx))))
            })
    }

    /// "Clear", here and in the panel under the icon: empties the list.
    pub fn clear(&mut self, cx: &mut Context<Self>) {
        self.clips.clear();
        self.done = None;
        self.not_sent = None;
        self.tidy();
        cx.notify();
    }

    /// Every card from the top, and which of them the keyboard is in. `is_narrow` is for the
    /// panel under the icon: see `card`.
    fn cards(
        &self,
        theme: &Theme,
        is_narrow: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> (Vec<AnyElement>, Option<usize>) {
        let mut cards = Vec::new();
        let mut focused = None;
        for (index, clip) in self.clips.iter().enumerate() {
            let focus = focus_of(("card", clip.id), window, cx);
            if focus.contains_focused(window, cx) {
                focused = Some(index);
            }
            cards.push(self.card(theme, clip, &focus, is_narrow, cx));
        }
        (cards, focused)
    }

    /// The Clipboard part of the panel under the icon: every card as on this screen, pictures
    /// too, with the grey card above them while nothing is sent, and under them how long they
    /// stay. With nothing copied yet, what the empty screen says.
    pub fn for_panel(
        &mut self,
        theme: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> ForPanel {
        if self.clips.is_empty() {
            // In Material's compact panel the two devices say it, and no sentence.
            let rows = if theme.is_material() {
                Vec::new()
            } else {
                let (title, sentence) = self.empty.read(cx).words_at_rest();
                vec![nothing_here(theme, title, sentence).into_any_element()]
            };
            let nothing = if self.syncs {
                Nothing::Yet
            } else {
                Nothing::SwitchedOff
            };
            return ForPanel {
                rows,
                focused: None,
                can_clear: false,
                nothing: Some(nothing),
            };
        }
        let note = nothing_is_sent(self.phone_name(), self.syncs, self.whereabouts);
        let mut rows: Vec<AnyElement> = Vec::new();
        rows.extend(note.map(|note| grey_card(theme, note).into_any_element()));
        let above = rows.len();
        let (cards, focused) = self.cards(theme, true, window, cx);
        rows.extend(cards);
        let stays = div()
            .flex_none()
            .text_size(px(12.))
            .line_height(px(16.))
            .text_color(theme.muted)
            .child(FORGOTTEN);
        rows.push(stays.into_any_element());
        ForPanel {
            rows,
            focused: focused.map(|card| card + above),
            can_clear: true,
            nothing: None,
        }
    }

    /// One thing that was copied, with the one thing to do with it: copy what the phone sent,
    /// or send what was copied here once more. Sending can't be pressed while the phone is away.
    /// What the phone sent can also be opened if it's a web address, and one that was copied here
    /// can be opened on the phone. A picture has its preview in front.
    ///
    /// In the panel under the icon (`is_narrow`) the buttons that are words go under what was
    /// copied, or they'd leave it no room. They're the same buttons.
    fn card(
        &self,
        theme: &Theme,
        clip: &Clip,
        focus: &FocusHandle,
        is_narrow: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let id = clip.id;
        let is_from_phone = clip.direction == Direction::FromPhone;
        let from = if is_from_phone {
            "From your phone"
        } else {
            "From this computer"
        };
        let when = format::ago(clip.copied_at, SystemTime::now());
        let color = if is_from_phone {
            theme.from_phone
        } else {
            theme.from_here
        };
        let is_away = self.whereabouts == Whereabouts::Away;
        let shot = self.pictures.get(&id);
        let stands = shot.map_or(Stands::AsText, |shot| {
            let fits = matches!(shot.holds, Holds::Fits(_));
            let takes = self.phone_can.map(|can| can.take_pictures);
            let is_going = shot.going.is_some();
            stands(is_from_phone, fits, takes, is_going, shot.as_file.is_some())
        });

        // "Open" for what the phone sent, "Open on my phone" for what was copied here.
        let open = self.opens(clip).map(|address| {
            round_word(theme, ("open", id), "Open", color)
                .on_click(move |_, _, cx| cx.open_url(&address))
        });
        let phone_opens = !is_from_phone && self.phone_can.is_some_and(|can| can.open_links);
        let there = WebAddress::new(&clip.text).filter(|_| phone_opens);
        let offered = self.offered.as_ref().filter(|offered| offered.clip == id);
        let is_asked = offered.is_some_and(|offered| offered.answer.is_none());
        let there = there.map(|address| {
            let can_press = !is_away && !is_asked;
            let word = "Open on my phone";
            round_word_plain(theme, ("there", id), word, color, can_press).when(
                can_press,
                |button| {
                    button.on_click(cx.listener(move |_, _, _, cx| {
                        let address = address.clone();
                        cx.emit(OpenOnPhone { clip: id, address });
                    }))
                },
            )
        });

        let title = match shot {
            Some(shot) => picture::title(shot.holds.bytes().len() as u64),
            None => clip.text.trim().to_string(),
        };
        let phone = self.phone_name();
        // After pressing its button in vain, that's what there is to know about it.
        let about = match (&self.not_sent, offered) {
            (Some((clip, reason)), _) if *clip == id => format!("Not sent. {reason}"),
            (_, Some(offered)) => opens_there(offered.answer, phone, false),
            _ => about_picture(stands, phone)
                .unwrap_or_else(|| format!("{from}, {}", when.to_lowercase())),
        };
        // What a picture ends in when it can't go as one is a word, and the rest are round.
        let as_file = matches!(stands, Stands::TooBig | Stands::PhoneCannot).then(|| {
            let word = "Send as a file";
            let button = round_word_plain(theme, ("file", id), word, color, !is_away);
            button.when(!is_away, |button| {
                button.on_click(cx.listener(move |this, _, _, cx| this.send_as_file(id, cx)))
            })
        });
        let end = match stands {
            Stands::Going | Stands::TooBig | Stands::PhoneCannot => None,
            Stands::WentAsFile => {
                let name = "Sent as a file";
                let button = round_button(theme, ("file", id), "check", name, color, !is_away);
                Some(button.when(!is_away, |button| {
                    button.on_click(cx.listener(move |this, _, _, cx| this.send_as_file(id, cx)))
                }))
            }
            Stands::AsText => Some(self.usual_button(theme, clip, cx)),
        };
        // In Material's panel under the icon the card is compact, as round 17 has it: 44
        // high, everything to press 32 high, and what was copied on one line. "Open" stays
        // beside it, and the longer words go under it.
        let is_compact = is_narrow && theme.is_material();
        let small = |word: gpui::Stateful<gpui::Div>| {
            if is_compact {
                word.h(px(COMPACT)).px(px(8.))
            } else {
                word
            }
        };
        let (open, there, as_file) = (open.map(small), there.map(small), as_file.map(small));
        let end = end.map(|end| {
            if is_compact {
                end.size(px(COMPACT))
            } else {
                end
            }
        });
        let (under, beside) = if is_compact {
            let under: Vec<_> = [there, as_file].into_iter().flatten().collect();
            (under, open.into_iter().collect())
        } else {
            let words: Vec<_> = [open, there, as_file].into_iter().flatten().collect();
            words_go(is_narrow, words)
        };
        let under = (!under.is_empty()).then(|| {
            div()
                .mt(px(8.))
                .flex()
                .flex_wrap()
                .gap(px(8.))
                .children(under)
        });

        if let Some(roles) = theme.material {
            // The same card with Material's corners and sizes. What's on this computer's card
            // has that card's own colour for words.
            let (ink, soft) = if is_from_phone {
                (theme.text, theme.muted)
            } else {
                let ink = role(roles.on_primary_container);
                (ink, ink)
            };
            if is_compact {
                let second = Type::LabelMedium
                    .on(div())
                    .font_weight(gpui::FontWeight::NORMAL)
                    .truncate()
                    .text_color(soft);
                return div()
                    .flex_none()
                    .min_h(px(44.))
                    .py(px(4.))
                    .pl(px(if shot.is_some() { 6. } else { 12. }))
                    .pr(px(6.))
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .rounded(px(12.))
                    .bg(color)
                    .text_color(ink)
                    .track_focus(focus)
                    .children(shot.map(|shot| {
                        img(shot.preview.clone())
                            .flex_none()
                            .size(px(36.))
                            .mr(px(4.))
                            .rounded(px(8.))
                    }))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(Type::BodyMedium.on(div()).truncate().child(title))
                            .child(second.child(about))
                            .children(under),
                    )
                    .children(beside)
                    .children(end)
                    .into_any_element();
            }
            return div()
                .flex_none()
                .py(px(10.))
                .pl(px(if shot.is_some() { 12. } else { 18. }))
                .pr(px(6.))
                .flex()
                .items_center()
                .gap(px(8.))
                .rounded(px(20.))
                .bg(color)
                .text_color(ink)
                .track_focus(focus)
                .children(shot.map(|shot| {
                    img(shot.preview.clone())
                        .flex_none()
                        .size(px(48.))
                        .rounded(px(12.))
                }))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(
                            Type::BodyLarge
                                .on(div())
                                .line_clamp(3)
                                .text_ellipsis()
                                .child(title),
                        )
                        .child(Type::BodyMedium.on(div()).text_color(soft).child(about))
                        .children(under),
                )
                .children(beside)
                .children(end)
                .into_any_element();
        }
        div()
            .flex_none()
            .py(px(11.))
            .pl(px(if shot.is_some() { 11. } else { 14. }))
            .pr(px(12.))
            .flex()
            .items_center()
            .gap(px(12.))
            .rounded(px(10.))
            .bg(color)
            .track_focus(focus)
            .children(shot.map(|shot| {
                img(shot.preview.clone())
                    .flex_none()
                    .size(px(48.))
                    .rounded(px(8.))
            }))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .line_clamp(3)
                            .text_size(px(14.))
                            .line_height(px(20.))
                            .child(title),
                    )
                    .child(
                        div()
                            .mt(px(2.))
                            .text_size(px(12.))
                            .line_height(px(17.))
                            .text_color(theme.muted)
                            .child(about),
                    )
                    .children(under),
            )
            .children(beside)
            .children(end)
            .into_any_element()
    }

    /// Copy for what the phone sent, send again for what was copied here. It turns into a check
    /// once it did its work.
    fn usual_button(
        &self,
        theme: &Theme,
        clip: &Clip,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let id = clip.id;
        let (picture, does, can_press) = self.button_of(clip);
        let color = if clip.direction == Direction::FromPhone {
            theme.from_phone
        } else {
            theme.from_here
        };
        round_button(theme, ("do", id), picture, does, color, can_press).when(can_press, |button| {
            button.on_click(cx.listener(move |this, _, _, cx| this.press(id, cx)))
        })
    }

    /// What the button at the end of this clip's card shows and is called, and whether it can
    /// be pressed. It's the same button on the Clipboard screen and in the panel under the icon.
    pub fn button_of(&self, clip: &Clip) -> (&'static str, &'static str, bool) {
        let is_from_phone = clip.direction == Direction::FromPhone;
        let (picture, does) = match (is_from_phone, self.done == Some(clip.id)) {
            (true, true) => ("check", "Copied"),
            (false, true) => ("check", "It arrived"),
            (true, false) => ("copy", "Copy"),
            (false, false) => ("send", "Send again"),
        };
        let can_press = is_from_phone || self.whereabouts != Whereabouts::Away;
        (picture, does, can_press)
    }

    /// That button was pressed: what the phone sent is copied here, and what was copied here
    /// goes to the phone once more.
    pub fn press(&mut self, id: u64, cx: &mut Context<Self>) {
        let Some(clip) = self.clips.iter().find(|clip| clip.id == id) else {
            return;
        };
        let text = clip.text.clone();
        let is_from_phone = clip.direction == Direction::FromPhone;
        if !self.button_of(clip).2 {
            return;
        }
        let shot = self.pictures.get_mut(&id);
        match (is_from_phone, shot) {
            (true, None) => {
                cx.write_to_clipboard(ClipboardItem::new_string(text.clone()));
                // Or it would go straight back to the phone.
                if let Some(watch) = &mut self.watch {
                    watch.wrote(&text);
                }
                self.done = Some(id);
            }
            (true, Some(shot)) => {
                let Some(copy) = picture::for_clipboard(shot.holds.bytes()) else {
                    return;
                };
                if let Some(watch) = &mut self.watch {
                    watch.wrote_picture(&copy);
                }
                cx.write_to_clipboard(ClipboardItem::new_image(&copy));
                self.done = Some(id);
            }
            // The same way as when it was copied: it moves to the top if it left.
            // `reached`, `not_sent` or `missed` says how it went.
            (false, None) => {
                self.pressed = Some(text.clone());
                cx.emit(ClipCopied(text));
            }
            // A picture stays where it is. `picture_went` says how it went.
            (false, Some(shot)) => {
                let Holds::Fits(picture) = &shot.holds else {
                    return;
                };
                let picture = picture.clone();
                self.pressed_picture = Some(id);
                self.done = None;
                self.not_sent = None;
                cx.emit(PictureCopied { clip: id, picture });
            }
        }
        cx.notify();
    }

    /// The address that "Open" on this clip's card opens, if it has that button.
    pub fn opens(&self, clip: &Clip) -> Option<String> {
        web_address(&clip.text).filter(|_| clip.direction == Direction::FromPhone)
    }
}

/// How wide the list gets in Material, with the room at its sides.
const WIDEST: f32 = 640. + 2. * 20.;

/// How long what's listed stays, under the list.
const FORGOTTEN: &str = "What’s copied is forgotten after 3 hours";

/// How high everything to press is on a card in Material's panel under the icon.
const COMPACT: f32 = 32.;

/// A pane narrower than this has its cards' buttons that are words under what was copied, as
/// the panel under the icon has them: beside it they'd leave it no room. The window at its
/// smallest size is wider.
const NARROW: f32 = 500.;

fn is_narrow(pane: f32) -> bool {
    pane < NARROW
}

/// Where a card's buttons that are words go: under what was copied where the card is narrow,
/// and beside it otherwise. First what's under, then what's beside.
fn words_go<T>(is_narrow: bool, words: Vec<T>) -> (Vec<T>, Vec<T>) {
    if is_narrow {
        (words, Vec::new())
    } else {
        (Vec::new(), words)
    }
}

/// Whether what's copied here goes to the phone right now. `is_watching` says that syncing is on
/// and there's a phone, at this moment and not when the copy was noticed: a picture takes a
/// moment to open, and the switch can be flipped in between.
fn sends_copies(is_watching: bool, whereabouts: Whereabouts) -> bool {
    is_watching && whereabouts != Whereabouts::Away
}

/// Whether a picture that waited for the phone to say what it takes goes now.
fn goes_now(takes_pictures: bool, syncs: bool, whereabouts: Whereabouts) -> bool {
    takes_pictures && sends_copies(syncs, whereabouts)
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
        .px(px(if theme.is_material() { 18. } else { 14. }))
        .py(px(11.))
        .rounded(px(if theme.is_material() { 20. } else { 10. }))
        .bg(theme.grey)
        .text_color(theme.grey_text)
        .child(div().text_size(px(14.)).line_height(px(20.)).child(title))
        .child(div().mt(px(2.)).text_size(px(12.)).child(means))
}

/// Which pictures leave the list because all of them together take more than `most` bytes.
/// `sizes` has each picture's number and bytes, the newest first. The newest always stays,
/// however big it is.
fn too_many_pictures(sizes: &[(u64, u64)], most: u64) -> Vec<u64> {
    let mut all = 0u64;
    let mut too_many = Vec::new();
    for (place, (id, size)) in sizes.iter().enumerate() {
        all = all.saturating_add(*size);
        if place > 0 && all > most {
            too_many.push(*id);
        }
    }
    too_many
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
        // This screen fills the pane, which ends 8 from the edges of the window.
        let pane = room(window).width / px(1.) - theme::EXPANDED - 8.;
        let (cards, focused) = self.cards(theme, is_narrow(pane), window, cx);
        self.list
            .keep_in_sight(focused.map(|card| card + above), window);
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
                    // In Material the list is no wider than can be read, and in the middle.
                    .when(theme.is_material(), |list| {
                        list.w_full().max_w(px(WIDEST)).mx_auto().pt(px(0.))
                    })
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
                    .child(FORGOTTEN),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_narrow_card_has_its_words_to_press_under_what_was_copied() {
        let words = vec!["Open", "Open on my phone", "Send as a file"];
        // In the window they're beside it, in the order they always were.
        assert_eq!(words_go(false, words.clone()), (vec![], words.clone()));
        // Also in the window at its smallest size: 760 wide, less the sidebar and the edge.
        assert!(!is_narrow(760. - theme::EXPANDED - 8.));
        // A window that a tiling window manager made narrower has them under it too.
        assert!(is_narrow(683. - theme::EXPANDED - 8.));
        assert!(is_narrow(0.));
        // In the panel under the icon they're under it. None is left out.
        assert_eq!(words_go(true, words.clone()), (words, vec![]));
        assert_eq!(words_go::<&str>(true, vec![]), (vec![], vec![]));
    }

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

    #[test]
    fn a_picture_says_how_it_stands_and_what_to_do_next() {
        use Stands::{AsText, Going, PhoneCannot, TooBig, WentAsFile};
        // From the phone it's always a card like text: it's on the clipboard, and can be copied.
        for (fits, takes, is_going, went) in [
            (true, Some(true), false, false),
            (true, Some(false), true, true),
            (false, None, false, false),
        ] {
            assert_eq!(stands(true, fits, takes, is_going, went), AsText);
        }
        // Copied here: on its way, and then a card like text again.
        assert_eq!(stands(false, true, Some(true), true, false), Going);
        assert_eq!(stands(false, true, Some(true), false, false), AsText);
        // Too big comes first: that it's too big is so whatever the phone takes.
        for takes in [Some(true), Some(false), None] {
            assert_eq!(stands(false, false, takes, false, false), TooBig);
        }
        assert_eq!(stands(false, true, Some(false), false, false), PhoneCannot);
        // A phone that hasn't said yet isn't said to be unable.
        assert_eq!(stands(false, true, None, false, false), AsText);
        // And once it went as a file, that's what there is to know.
        assert_eq!(stands(false, false, Some(true), false, true), WentAsFile);
        assert_eq!(stands(false, true, Some(false), false, true), WentAsFile);

        let says = |stands| about_picture(stands, "Zoë’s phone");
        assert_eq!(says(AsText), None);
        assert_eq!(says(Going).unwrap(), "Going to Zoë’s phone");
        assert_eq!(
            says(TooBig).unwrap(),
            "Too big for the clipboard, which takes pictures up to 5 MB. It can go as a file."
        );
        assert_eq!(
            says(PhoneCannot).unwrap(),
            "Zoë’s phone can’t take a picture on its clipboard. It can go as a file."
        );
        assert_eq!(says(WentAsFile).unwrap(), "Sent as a file. It’s in Files");
        // What it says is too big is what the link refuses.
        assert_eq!(MAX_PICTURE, 5 * 1024 * 1024);
    }

    #[test]
    fn a_picture_only_goes_while_copies_are_sent_at_that_moment() {
        use Whereabouts::{Away, Here, Looking};
        assert!(sends_copies(true, Here) && sends_copies(true, Looking));
        // The switch was flipped off while the picture was being opened, or there's no phone
        // any more.
        assert!(!sends_copies(false, Here));
        assert!(!sends_copies(true, Away));

        // One that waited for the phone to say what it takes goes when it says pictures, and
        // not when it says none, or when nothing is sent by then.
        assert!(goes_now(true, true, Here));
        assert!(!goes_now(false, true, Here));
        assert!(!goes_now(true, false, Here));
        assert!(!goes_now(true, true, Away));
    }

    #[test]
    fn old_pictures_leave_before_they_fill_the_memory() {
        let mb = |megabytes: u64| megabytes * 1024 * 1024;
        // The newest first. Together they're 13 MB.
        let sizes = [(9, mb(5)), (7, mb(4)), (4, mb(3)), (2, mb(1))];
        assert_eq!(too_many_pictures(&sizes, mb(64)), Vec::<u64>::new());
        assert_eq!(too_many_pictures(&sizes, mb(13)), Vec::<u64>::new());
        assert_eq!(too_many_pictures(&sizes, mb(12)), [2]);
        assert_eq!(too_many_pictures(&sizes, mb(9)), [4, 2]);
        // The newest stays, however big it is, and then it's the only one.
        assert_eq!(too_many_pictures(&sizes, mb(1)), [7, 4, 2]);
        assert_eq!(
            too_many_pictures(&[(9, mb(300))], mb(64)),
            Vec::<u64>::new()
        );
        assert_eq!(too_many_pictures(&[], mb(64)), Vec::<u64>::new());
    }
}
