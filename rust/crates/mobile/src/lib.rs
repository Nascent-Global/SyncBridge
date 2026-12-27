//! The bridge between the Android app and `core`.
//!
//! Kotlin can't call Rust by itself. Everything marked `uniffi` here gets a Kotlin twin, written
//! by the `uniffi-bindgen` tool, and that twin calls into this library.
//!
//! The app asks for things with the functions of `Engine`, and reads what happened with
//! `Engine::events`, a few times a second. Nothing here waits for the network, with one
//! exception: ending a pairing or a connection says goodbye first, which can take half a second.
//! So the app calls these from a background thread.

mod events;
mod keys;

use std::fs::File;
use std::io;
use std::os::fd::{FromRawFd, RawFd};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use syncbridge_core::net::{
    self, Alert, Can, Code, Details, Device, Error, Event, FileToSend, Found, Identity, Link, Me,
    Paired, Picture, PictureKind, PictureProblem, RemoteInput, Save, Search, Session, Side,
    WebAddress,
};

pub use events::{
    Computer, CopiedPicture, EngineError, EngineEvent, Hidden, MediaKey, Problem, RemoteAnswer,
    RemoteButton, RemoteKey, RemoteProblem, TypingKey,
};
use keys::SentKeys;

uniffi::setup_scaffolding!();

/// One per app. It remembers who this phone is and which computer it belongs to.
#[derive(uniffi::Object)]
pub struct Engine {
    /// The app's own folder, where no other app can read.
    folder: PathBuf,
    name: String,
    model: String,
    state: Mutex<State>,
}

#[derive(Default)]
struct State {
    search: Option<Search>,
    /// The pairing that was started here.
    pairing: Option<Session>,
    /// Waits for a computer that starts one. Only while the app is looking and nothing is paired.
    findable: Option<Session>,
    /// The number that's on the screen, if any.
    number: Option<Shown>,
    link: Option<Link>,
    /// Whether this phone's notifications are shown on the computer, once the app has said.
    alerts_on: Option<bool>,
    /// The app has heard `AlertsAsked`, and neither answered nor heard that it's over.
    alerts_asked: bool,
    /// What the app said it can do with the newer things. It's about this app and not about a
    /// computer, so it stays when another one is paired.
    can: Can,
    /// The computer is connected, as far as the app has heard.
    is_here: bool,
    /// The notifications that went to the computer in this connection.
    sent_keys: SentKeys,
    /// The newest picture that the computer copied, until the app takes it.
    picture: Option<Picture>,
    /// The id of `AddressAsked`, while the app has neither answered nor heard that it's over.
    address_asked: Option<i64>,
    /// The app has heard `RingStart`, and neither `RingStop` nor said that it stopped.
    is_ringing: bool,
    computer: Option<Device>,
    /// The computer disconnected this phone, and the app hasn't forgotten it yet.
    is_forgotten: bool,
    /// Events that didn't come from a session or the link, for the next `Engine::events`.
    unread: Vec<EngineEvent>,
}

/// A number that people are comparing.
struct Shown {
    number: String,
    by: By,
}

/// Who started the pairing. The answer has to go back to the same session.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum By {
    /// This phone asked a computer.
    Us,
    /// A computer asked this phone.
    Them { said_yes: bool },
}

impl State {
    /// Forgets the number, if it's one of these. True if it was.
    fn take_number_if(&mut self, is_one: impl Fn(By) -> bool) -> bool {
        self.number.take_if(|shown| is_one(shown.by)).is_some()
    }

    /// Call this when a link is dropped here. It can't say any more that its questions are over
    /// or that the phone should stop ringing, and the app may still be doing both.
    fn end_question(&mut self) {
        if std::mem::take(&mut self.alerts_asked) {
            self.unread.push(EngineEvent::AlertsAskOver);
        }
        if let Some(id) = self.address_asked.take() {
            self.unread.push(EngineEvent::AddressAskOver { id });
        }
        if std::mem::take(&mut self.is_ringing) {
            self.unread.push(EngineEvent::RingStop);
        }
        self.computer_left();
        // It came from the computer that's gone now.
        self.picture = None;
    }

    /// The computer isn't connected any more. What was sent to it doesn't count for the next
    /// connection.
    fn computer_left(&mut self) {
        self.is_here = false;
        self.sent_keys.clear();
    }
}

type Result<T> = std::result::Result<T, EngineError>;

#[uniffi::export]
impl Engine {
    /// `name` is what the phone is called, like "Pixel 9", and `model` what it is.
    #[uniffi::constructor]
    pub fn new(folder: String, name: String, model: String) -> Result<Arc<Self>> {
        let engine = Self {
            folder: folder.into(),
            name,
            model,
            state: Mutex::default(),
        };
        // Makes the identity on the first start, so a problem with it shows up right away.
        engine.identity()?;
        // The one paired most recently. There's only ever one.
        let computer = engine.paired()?.devices().last().cloned();
        let mut state = engine.lock();
        state.computer = computer;
        engine.start_link(&mut state)?;
        drop(state);
        Ok(Arc::new(engine))
    }

    /// What other devices recognise this phone by.
    pub fn fingerprint(&self) -> Result<String> {
        Ok(self.identity()?.fingerprint().to_string())
    }

    /// The computer this phone belongs to.
    pub fn computer(&self) -> Option<Computer> {
        self.lock().computer.as_ref().map(Computer::of)
    }

    /// Starts looking for computers on this network. Android must have allowed that. While nothing
    /// is paired, computers can find this phone too, and ask to pair with it. Then there's an
    /// `EngineEvent::Number` that nobody here asked for.
    pub fn look(&self) -> Result<()> {
        let mut state = self.lock();
        if state.search.is_none() {
            state.search = Some(Search::start(Side::Computer)?);
        }
        self.update_findable(&mut state);
        Ok(())
    }

    /// Computers can't find this phone any more either. Call it when the app leaves the screen,
    /// and `look` when it's back: both are quick, and doing them twice does no harm. If a computer
    /// was asking, that ends, with `EngineEvent::PairingFailed`.
    pub fn stop_looking(&self) {
        let mut state = self.lock();
        state.search = None;
        self.update_findable(&mut state);
    }

    /// The computers that answered lately, in the order they were found.
    pub fn nearby(&self) -> Vec<Computer> {
        let found = self.lock().search.as_ref().map(Search::devices);
        found
            .unwrap_or_default()
            .iter()
            .map(Computer::found)
            .collect()
    }

    /// True when the network can't be searched: no connection, or no permission.
    pub fn is_blocked(&self) -> bool {
        self.lock().search.as_ref().is_some_and(Search::is_blocked)
    }

    /// Asks a computer from `nearby` to pair. Both then show a number: see `EngineEvent::Number`.
    /// It ends a pairing that's under way. If that one had just worked, it counts, and nothing new
    /// starts: `EngineEvent::Paired` follows. The same goes for `use_code`.
    pub fn connect(&self, id: String) -> Result<()> {
        let mut state = self.lock();
        let found = state.search.as_ref().map(Search::devices);
        let found: Option<Found> = found
            .unwrap_or_default()
            .into_iter()
            .find(|found| found.fingerprint.to_string() == id);
        let found = found.ok_or_else(|| EngineError::new("That computer is gone"))?;
        if !self.end_pairing(&mut state) {
            state.pairing = Some(Session::ask(self.me()?, found, self.list())?);
        }
        Ok(())
    }

    /// Pairs with the computer whose QR code said `code`.
    pub fn use_code(&self, code: String) -> Result<()> {
        let code: Code = code.parse().map_err(EngineError::new)?;
        let mut state = self.lock();
        if !self.end_pairing(&mut state) {
            state.pairing = Some(Session::use_code(self.me()?, code, self.list())?);
        }
        Ok(())
    }

    /// Says whether the computer shows the same number. `number` is the one that was on the screen,
    /// from `EngineEvent::Number`. By now there can be another one that the person hasn't seen, and
    /// the answer never counts for that. A no ends the pairing without an event, also after a yes,
    /// so there's no need for `stop_pairing`.
    pub fn answer_number(&self, number: String, matches: bool) {
        let mut state = self.lock();
        let state = &mut *state;
        match &mut state.number {
            Some(shown) if shown.number == number => {
                if !matches {
                    self.end_pairing(state);
                    return;
                }
                let session = match &mut shown.by {
                    By::Us => &state.pairing,
                    By::Them { said_yes } => {
                        *said_yes = true;
                        &state.findable
                    }
                };
                if let Some(session) = session {
                    session.answer_to(&number, true);
                }
            }
            // The app is still showing one that's over, so this takes it off the screen.
            None if matches && state.computer.is_none() => {
                let event = EngineEvent::pairing_failed(&Error::NoAnswer);
                state.unread.push(event);
            }
            _ => {}
        }
    }

    /// Ends the pairing that's under way, whoever started it. If it had just worked, it counts, and
    /// `EngineEvent::Paired` follows.
    pub fn stop_pairing(&self) {
        self.end_pairing(&mut self.lock());
    }

    /// Forgets the computer, and tells it so if it's connected. It has to be paired again
    /// afterwards. Also call this after `EngineEvent::Forgotten`.
    pub fn disconnect(&self) -> Result<()> {
        let mut state = self.lock();
        // These write to the list too, so they go first. If one of them had just paired, that's
        // forgotten as well: disconnecting means that nobody is left.
        for session in [state.pairing.take(), state.findable.take()] {
            drop(session);
        }
        state.number = None;
        // Before telling the computer, because it forgets this phone when it hears about it. If
        // this fails, the two are still paired, on both sides.
        self.paired()?.replace(None)?;
        state.unread.clear();
        if let Some(link) = state.link.take() {
            link.disconnect();
        }
        state.end_question();
        state.computer = None;
        state.alerts_on = None;
        state.is_forgotten = false;
        self.update_findable(&mut state);
        Ok(())
    }

    /// Call this when the network changed, the phone woke up, or someone tapped "Try again".
    pub fn wake(&self) -> Result<()> {
        let mut state = self.lock();
        match &state.link {
            Some(link) => link.wake(),
            // There's nobody to call.
            None if state.is_forgotten => {}
            // It had given up, or never started.
            None => self.start_link(&mut state)?,
        }
        Ok(())
    }

    /// Offers a file to the computer. `fd` is the open file, which now belongs to the engine, and
    /// `size` is how many bytes it has. Events about it carry the id that this returns.
    pub fn send(&self, fd: i32, name: String, size: u64) -> Result<i64> {
        let file = owned(fd);
        let state = self.lock();
        let link = state
            .link
            .as_ref()
            .ok_or_else(|| EngineError::new("No computer is paired"))?;
        Ok(link.send_open(FileToSend::new(file, name, size)) as i64)
    }

    /// Sends copied text to the computer, for pasting there. `ClipSent` or `ClipFailed` follows,
    /// with the id that this returns.
    pub fn send_clip(&self, text: String) -> Result<i64> {
        let state = self.lock();
        let link = state
            .link
            .as_ref()
            .ok_or_else(|| EngineError::new("No computer is paired"))?;
        Ok(link.send_clip(text) as i64)
    }

    /// Shows a notification from this phone on the computer. `key` is the same for a notification
    /// and what replaces it later. Nothing follows, and while the computer is away it's dropped.
    pub fn send_alert(&self, key: String, app: String, title: String, text: String) {
        let mut state = self.lock();
        let state = &mut *state;
        if let Some(link) = &state.link {
            // Remembered, so that the computer can close this one and no other. Only while the
            // computer is here: otherwise it's dropped, and was never sent.
            if state.is_here {
                state.sent_keys.sent(&key);
            }
            link.send_alert(Alert {
                key,
                app,
                title,
                text,
            });
        }
    }

    /// Takes a notification away on the computer, because it's gone from this phone. `key` is what
    /// it was sent with. Nothing follows, and while the computer is away it's dropped. An older
    /// computer keeps the notification.
    pub fn send_alert_gone(&self, key: String) {
        let mut state = self.lock();
        state.sent_keys.gone(&key);
        if let Some(link) = &state.link {
            link.send_alert_gone(key);
        }
    }

    /// What this app can do with the newer things, so the computer only offers what works: ask
    /// its person about a web address and open it, take pictures on the clipboard, close a
    /// notification that was closed on the computer, and ring. All off until this is called. Call
    /// it when the app starts and whenever one of them changes, for example when Android takes
    /// back the permission to read notifications. The computer hears it right away. What's off
    /// here never comes as an event.
    pub fn set_can(&self, open_links: bool, take_pictures: bool, close_alerts: bool, ring: bool) {
        let mut state = self.lock();
        state.can = Can {
            open_links,
            take_pictures,
            close_alerts,
            ring,
            ..Can::default()
        };
        if let Some(link) = &state.link {
            link.set_can(state.can);
        }
    }

    /// Offers a web address to the computer, to be opened there if its person says yes.
    /// `AddressAnswered` follows with the id that this returns, after 2 minutes at the latest:
    /// `Away` at once while the computer is away, `TooOld` when it can't do this (see
    /// `opens_links` in the details). One offer waits at a time: a new one takes the place of the
    /// one before, which is answered with `NoAnswer`. Fails when the text isn't a web address
    /// that passes `web_address`, and then nothing is sent.
    pub fn offer_address(&self, address: String) -> Result<i64> {
        let address = WebAddress::new(&address);
        let address = address.ok_or_else(|| EngineError::new("That isn't a web address"))?;
        let state = self.lock();
        let link = state
            .link
            .as_ref()
            .ok_or_else(|| EngineError::new("No computer is paired"))?;
        Ok(link.offer_address(address) as i64)
    }

    /// Replies to `AddressAsked`, with its id. Say yes when the person did, and open the address
    /// from the event: the engine opens nothing. Nothing happens if that question is over, so a
    /// yes never counts for an address that the person didn't see.
    pub fn answer_address(&self, id: i64, opens: bool) {
        let mut state = self.lock();
        state.address_asked.take_if(|asked| *asked == id);
        if let Some(link) = &state.link {
            link.answer_address(id as u64, opens);
        }
    }

    /// Sends a copied picture to the computer, for pasting there: the bytes of a PNG or JPEG
    /// file, 5 MB at most (`max_picture_bytes`). `ClipSent` or `ClipFailed` follows, with the id
    /// that this returns. It fails with `TooBig` before anything is sent when it's more than
    /// that, so the app can offer to send it as a file. It also fails when it isn't a PNG or a
    /// JPEG. Only offer this when the computer takes pictures: see `takes_pictures` in the
    /// details.
    pub fn send_picture(&self, bytes: Vec<u8>) -> Result<i64> {
        let picture = Picture::new(bytes).map_err(|problem| match problem {
            PictureProblem::TooBig => EngineError::TooBig,
            PictureProblem::NotAPicture => EngineError::new(problem),
        })?;
        let state = self.lock();
        let link = state
            .link
            .as_ref()
            .ok_or_else(|| EngineError::new("No computer is paired"))?;
        Ok(link.send_picture(picture) as i64)
    }

    /// The picture that the computer copied, after `EngineEvent::Picture`. It's the newest one,
    /// and it's handed over once: a clipboard holds one thing. `None` if there's none, or it was
    /// taken already.
    pub fn take_picture(&self) -> Option<CopiedPicture> {
        let picture = self.lock().picture.take()?;
        Some(CopiedPicture {
            is_png: picture.kind() == PictureKind::Png,
            bytes: picture.into_bytes(),
        })
    }

    /// The phone stopped ringing here, because someone picked it up. Call it after `RingStart`,
    /// when the person stops the ring on the phone. The computer hears it. No `RingStop` follows.
    pub fn ring_stopped(&self) {
        let mut state = self.lock();
        state.is_ringing = false;
        if let Some(link) = &state.link {
            link.ring_stopped();
        }
    }

    /// Whether this phone's notifications are shown on the computer: the switch is on, and Android
    /// allows it. Call this when the app starts and whenever it changes. The computer hears it
    /// right away. After pairing or disconnecting, say it anew: it was meant for the computer before.
    pub fn set_alerts_on(&self, is_on: bool) {
        let mut state = self.lock();
        state.alerts_on = Some(is_on);
        if let Some(link) = &state.link {
            link.set_alerts_on(is_on);
        }
    }

    /// Replies to `EngineEvent::AlertsAsked`. Say yes when it really works: after Android allowed
    /// it, and after `set_alerts_on(true)`. Nothing happens if there's no question any more.
    pub fn answer_alerts(&self, is_on: bool) {
        let mut state = self.lock();
        state.alerts_asked = false;
        if let Some(link) = &state.link {
            link.answer_alerts(is_on);
        }
    }

    /// Asks to be the computer's trackpad and slide remote. Call it when the remote screen opens,
    /// and `close_remote` when it goes away. `RemoteOpened` or `RemoteRefused` follows. If it was
    /// open already, it starts over.
    pub fn open_remote(&self) {
        let mut state = self.lock();
        match &state.link {
            Some(link) => link.open_remote(),
            None => state.unread.push(EngineEvent::RemoteRefused {
                why: RemoteProblem::Away,
            }),
        }
    }

    /// Asks the person at the computer to allow the remote. `RemoteAnswered` follows, after 2 minutes
    /// at the latest. After a yes, call `open_remote`. Calling this again before the answer does
    /// nothing.
    pub fn ask_remote(&self) {
        let mut state = self.lock();
        match &state.link {
            Some(link) => link.ask_remote(),
            None => state.unread.push(EngineEvent::RemoteAnswered {
                answer: RemoteAnswer::Away,
                wait: 0,
            }),
        }
    }

    /// The remote screen is gone. Everything that's held down on the computer is let go.
    pub fn close_remote(&self) {
        if let Some(link) = &self.lock().link {
            link.close_remote();
        }
    }

    /// Moves the computer's pointer this far from where it is, in points. Positive is right and
    /// down. Nothing happens unless the remote is open, and that goes for all of these. Call them
    /// as often as there's something new: movements are added up, and each one goes out at once.
    pub fn remote_move(&self, dx: f32, dy: f32) {
        self.remote_input(RemoteInput::Move { dx, dy });
    }

    /// The fingers moved this far, in points. The computer decides which way its page goes.
    pub fn remote_scroll(&self, dx: f32, dy: f32) {
        self.remote_input(RemoteInput::Scroll { dx, dy });
    }

    /// A button went down or up. A click is both.
    pub fn remote_button(&self, button: RemoteButton, is_down: bool) {
        let button = button.into();
        self.remote_input(RemoteInput::Button { button, is_down });
    }

    /// A finger is still down. Call this every half second for as long as a button or key is held,
    /// from the screen itself, so that it stops when the screen is stuck. If there was no call and
    /// no input for a second and a half, everything is let go on the computer.
    pub fn remote_still_down(&self) {
        if let Some(link) = &self.lock().link {
            link.remote_still_down();
        }
    }

    /// A key for slides went down or up. A press is both.
    pub fn remote_key(&self, key: RemoteKey, is_down: bool) {
        let key = key.into();
        self.remote_input(RemoteInput::Key { key, is_down });
    }

    /// A media key went down or up on the computer: play or pause, next, previous, louder, quieter
    /// or mute. A press is both, like `remote_key`, and a key that's held is let go by the same
    /// rules. Nothing happens unless the computer takes them: see `takes_media` in the details.
    pub fn remote_media(&self, key: MediaKey, is_down: bool) {
        let key = key.into();
        self.remote_input(RemoteInput::Media { key, is_down });
    }

    /// Sets how loud the computer plays, from 0 to 100, for a slider. Call it as often as the
    /// slider moves: the ones in a row are added up to the last. Nothing happens unless the
    /// computer said how loud it is: see `volume` in the details, which also comes again when
    /// the level changed there, a few times a second at most. While a finger is on the slider,
    /// don't let those move it.
    pub fn remote_volume(&self, level: u8) {
        let level = level.min(100);
        self.remote_input(RemoteInput::Volume { level });
    }

    /// Switches the computer's sound off, or on again at the level it had. Like `remote_volume`,
    /// only for a computer that said how loud it is.
    pub fn remote_mute(&self, is_muted: bool) {
        self.remote_input(RemoteInput::Mute { is_muted });
    }

    /// Switches the spot around the computer's pointer on or off, so that people who watch slides
    /// can follow it. It's off again when the remote closes. Nothing happens unless the computer
    /// draws one: see `shows_spot` in the details.
    pub fn remote_spot(&self, is_on: bool) {
        self.remote_input(RemoteInput::Spot { is_on });
    }

    /// Types this on the computer, as the phone's keyboard handed it over. A new line is Enter, and
    /// anything else that isn't text is left out. It's all or nothing, and false means nothing went:
    /// the remote isn't open, the computer can't type (see `takes_text` in the details), or it's
    /// more than 4096 bytes in a second. Nothing of the text is kept or logged.
    pub fn remote_text(&self, text: String) -> bool {
        match &self.lock().link {
            Some(link) => link.remote_text(&text),
            None => false,
        }
    }

    /// Presses Enter or Backspace on the computer, this many times. False means the same as for
    /// `remote_text`.
    pub fn remote_typing(&self, key: TypingKey, times: u16) -> bool {
        match &self.lock().link {
            Some(link) => link.remote_typing(key.into(), times),
            None => false,
        }
    }

    /// Tells the computer about this phone, for its sidebar: the system, like "Android 16", and
    /// the battery from 0 to 100. Nothing follows, and while the computer is away it's dropped.
    pub fn send_details(&self, os: Option<String>, battery: Option<u8>, is_charging: bool) {
        if let Some(link) = &self.lock().link {
            link.send_details(Details {
                os,
                battery: battery.map(|percent| (percent.min(100), is_charging)),
                ..Details::default()
            });
        }
    }

    /// Says yes to a file that was offered. It's written into `fd`, an open and empty file, which
    /// now belongs to the engine.
    pub fn accept(&self, id: i64, fd: i32) {
        let file = owned(fd);
        if let Some(link) = &self.lock().link {
            link.accept(id as u64, Save::To(file));
        }
    }

    /// Says yes to a folder that was offered. It's saved in `place`, a folder this app may write
    /// to, under its own name, or "name (2)" and so on if that's taken.
    pub fn accept_folder(&self, id: i64, place: String) {
        if let Some(link) = &self.lock().link {
            link.accept(id as u64, Save::In(place.into()));
        }
    }

    pub fn decline(&self, id: i64) {
        if let Some(link) = &self.lock().link {
            link.decline(id as u64);
        }
    }

    /// Stops one file, in either direction.
    pub fn cancel(&self, id: i64) {
        if let Some(link) = &self.lock().link {
            link.cancel(id as u64);
        }
    }

    /// Everything that happened since the last call, oldest first.
    pub fn events(&self) -> Vec<EngineEvent> {
        let mut state = self.lock();
        let mut events = std::mem::take(&mut state.unread);
        self.pairing_events(&mut state, &mut events);
        self.link_events(&mut state, &mut events);
        events
    }
}

impl Engine {
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn remote_input(&self, input: RemoteInput) {
        if let Some(link) = &self.lock().link {
            link.remote_input(input);
        }
    }

    fn identity(&self) -> io::Result<Identity> {
        Identity::load_or_create(&self.folder.join("identity"))
    }

    /// Where the paired computer is remembered.
    fn list(&self) -> PathBuf {
        self.folder.join("paired")
    }

    fn paired(&self) -> io::Result<Paired> {
        Paired::load(&self.list())
    }

    fn me(&self) -> io::Result<Me> {
        Ok(Me {
            identity: self.identity()?,
            name: self.name.clone(),
            model: self.model.clone(),
        })
    }

    /// Starts or stops waiting to be found, whichever is right now.
    fn update_findable(&self, state: &mut State) {
        if state.search.is_none() || state.computer.is_some() {
            let was_shown = state.take_number_if(|by| by != By::Us);
            let session = state.findable.take();
            if !self.end(state, session) && was_shown {
                // Something has to take the number off the screen.
                state
                    .unread
                    .push(EngineEvent::pairing_failed(&Error::NoAnswer));
            }
        } else if state.findable.is_none() {
            // Any free port will do, because the answer to a computer says which one it is.
            let anywhere = ([0, 0, 0, 0], 0).into();
            let session = self
                .me()
                .and_then(|me| Session::be_found(me, Side::Phone, anywhere, self.list()));
            // Without it, this phone can still find computers itself. So it's no reason to fail.
            state.findable = session.ok();
        }
    }

    /// Ends the pairing that's under way, whoever started it, but keeps waiting to be found. True
    /// if it had just worked.
    fn end_pairing(&self, state: &mut State) -> bool {
        let by = state.number.take().map(|shown| shown.by);
        let session = state.pairing.take();
        if self.end(state, session) {
            return true;
        }
        match by {
            Some(By::Them { said_yes: true }) => {
                // A yes can't be taken back, except by hanging up.
                let session = state.findable.take();
                let has_paired = self.end(state, session);
                if !has_paired {
                    self.update_findable(state);
                }
                has_paired
            }
            Some(By::Them { said_yes: false }) => {
                if let Some(findable) = &state.findable {
                    findable.answer(false);
                }
                false
            }
            Some(By::Us) | None => false,
        }
    }

    /// Ends a session. Both people may have said yes just before, and then the computer counts the
    /// two as paired. So this phone does too, and the app hears about it. True if that's so.
    fn end(&self, state: &mut State, session: Option<Session>) -> bool {
        let last = session.into_iter().flat_map(Session::finish);
        let computer = last.filter_map(|event| match event {
            Event::Paired(computer) => Some(computer),
            _ => None,
        });
        let Some(computer) = computer.last() else {
            return false;
        };
        let event = self.keep_or_fail(state, computer);
        state.unread.push(event);
        true
    }

    /// Stays connected to the computer from now on, if there is one.
    fn start_link(&self, state: &mut State) -> io::Result<()> {
        if let Some(computer) = &state.computer {
            let link = Link::start(self.identity()?, Side::Phone, computer)?;
            if let Some(is_on) = state.alerts_on {
                link.set_alerts_on(is_on);
            }
            link.set_can(state.can);
            state.link = Some(link);
        }
        Ok(())
    }
}

/// The web address that this text is, or nothing if it isn't exactly one that's safe to show and
/// to open: http or https, a plain name, and nothing that could show one place and lead to
/// another. It's the check that the engine itself uses for an address that's offered, on both
/// devices. The scheme comes back in small letters.
#[uniffi::export]
pub fn web_address(text: String) -> Option<String> {
    net::web_address(&text)
}

/// The biggest picture that fits on the clipboard, in bytes: 5 MB. Look at a file's size before
/// reading it, and offer to send what's bigger as a file.
#[uniffi::export]
pub fn max_picture_bytes() -> u64 {
    net::MAX_PICTURE as u64
}

/// Takes over an open file from Android.
fn owned(fd: RawFd) -> File {
    // SAFETY: the app hands over a file that it opened and then let go of ("detachFd"), so
    // nothing else uses or closes it. From here on, dropping the `File` closes it.
    unsafe { File::from_raw_fd(fd) }
}

#[cfg(test)]
mod tests;
