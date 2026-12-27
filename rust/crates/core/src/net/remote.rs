//! The phone as a trackpad and as a slide remote for the computer.
//!
//! One stream stays open for as long as the phone shows its remote screen. The phone says hello,
//! the computer says yes or no, and from then on only the phone talks, in frames of five bytes. A
//! frame can say that text follows. Nobody answers a frame, so none of them ever waits for the one
//! before.
//!
//! This is the only way one device can act on the other, so it's kept narrow. A frame can move the
//! pointer, press one of two buttons, scroll, press one of four keys or one of six media keys,
//! bring text, switch the spot around the pointer on and off, or say how loud the computer
//! plays. There's no
//! frame for Cmd, Ctrl or any shortcut, and text can't smuggle one in: see `RemoteText`. That's a
//! limit on what's said here, and not on what can be reached with it: a pointer can do whatever a
//! mouse can, and text can go into any field, also one that runs it as a command.
//!
//! What's typed is nobody else's business. It isn't kept or logged anywhere, and even `Debug` only
//! says how long it is.
//!
//! What has to be certain is the end. A button that's held down on the computer stays down until
//! someone lets go, and the phone may be gone by then. So the computer gets a `Remote`, and
//! `Remote::next` returns `None` on every way out, whatever went wrong.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError, mpsc};
use std::time::Duration;

use quinn::{RecvStream, SendStream};
use tokio::sync::Notify;
use tokio::time::{Instant, sleep, timeout, timeout_at};

use super::link::LinkEvent;
use super::protocol::{self, About, Outgoing};
use super::question::Answer;
use super::{Connection, Error, Result};

/// How long the computer may take to say yes or no.
const PATIENCE: Duration = Duration::from_secs(5);
/// The pause between two sends. Everything that happens in between goes together, so a phone that
/// notices every touch 240 times a second doesn't fill the air with tiny messages.
const SEND_EVERY: Duration = Duration::from_millis(5);
/// While something is held down, the phone says that it's still there this often.
const STILL_HOLDING: Duration = Duration::from_millis(500);
/// It only says so while the app on the phone has said something lately. An app that froze with a
/// finger down can't say that the finger is gone, so after this long everything is let go.
const APP_PATIENCE: Duration = Duration::from_millis(1500);
/// Between the last thing the person did and the end. The computer does nothing more once it's
/// over, and a last tap on "next" still has to count.
const LAST_LOOK: Duration = Duration::from_millis(50);
/// While something is held down, silence for this long means that the phone is gone. The connection
/// itself needs 15 seconds to notice, and that's a long time for a mouse button to be stuck.
const HOLD_PATIENCE: Duration = Duration::from_secs(3);

/// What can wait on either side. Movements are added up, so this only counts what can't be.
const MAX_WAITING: usize = 256;
/// More frames than this in a second don't come from a finger. It has room for everything that was
/// held up on bad Wi-Fi and then arrives together.
const MAX_FRAMES: u32 = 4000;
/// The same for buttons and keys going down or up.
const MAX_PRESSES: u32 = 100;
/// The longest piece of text in one frame, in bytes. A word or a sentence fits, longer text goes in
/// several, and there's never more than this to set aside before it's checked.
const MAX_PIECE: usize = 256;
/// The most text in a second, in bytes. A pressed Backspace counts as one. It's far more than
/// anyone dictates, and has room for what bad Wi-Fi held up.
const MAX_TEXT: usize = 16 * 1024;
/// The phone itself takes less than that, so a computer never has a reason to cut it off. For
/// longer text there's the clipboard.
const MAX_TYPED: usize = 4 * 1024;
/// The furthest that one movement goes, in points. No screen is this big.
const MAX_DISTANCE: f32 = 10_000.;

/// Frames carry sixteenths of a point, so slow movements stay smooth.
const STEPS: f32 = 16.;
const FRAME: usize = 5;

/// Something the person did on the phone.
#[derive(Clone, Debug, PartialEq)]
pub enum RemoteInput {
    /// The pointer goes this far from where it is, in points. Positive is right and down.
    Move {
        dx: f32,
        dy: f32,
    },
    /// The fingers moved this far, in points. Positive is right and down. Which way the page goes
    /// is up to the computer.
    Scroll {
        dx: f32,
        dy: f32,
    },
    Button {
        button: RemoteButton,
        is_down: bool,
    },
    Key {
        key: RemoteKey,
        is_down: bool,
    },
    /// Text that was typed, to go wherever the computer is typing. Only after `Link::set_takes_text`,
    /// like the next one.
    Text(RemoteText),
    /// A key that belongs to typing, pressed this many times and let go again.
    Typing {
        key: TypingKey,
        times: u16,
    },
    /// A media key went down or up, like the two for slides. Only after the computer said that it
    /// takes them, with `Can::media_keys`.
    Media {
        key: MediaKey,
        is_down: bool,
    },
    /// The spot around the computer's pointer goes on or off, so that people who watch slides can
    /// follow it. It comes in order with the movements. Only after the computer said that it draws
    /// one, with `Can::spot`. It's off when the remote ends: nothing says so then, like nothing
    /// says that a button is let go.
    Spot {
        is_on: bool,
    },
    /// How loud the computer plays from now on, from 0 to 100. It comes from a slider, so many in
    /// a row are added up to the last one, like movements. Only after the computer said how loud
    /// it is, with `Link::set_volume`, like the next one.
    Volume {
        level: u8,
    },
    /// The computer's sound goes off or on again, whatever its level is.
    Mute {
        is_muted: bool,
    },
}

/// The keys for what's playing on the computer, and for how loud. Each is one key that the system
/// knows by this name, so there's still no way to send a letter or a shortcut.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MediaKey {
    PlayPause,
    Next,
    Previous,
    VolumeUp,
    VolumeDown,
    Mute,
}

impl MediaKey {
    pub const ALL: [Self; 6] = [
        Self::PlayPause,
        Self::Next,
        Self::Previous,
        Self::VolumeUp,
        Self::VolumeDown,
        Self::Mute,
    ];
}

/// The keys of a phone's keyboard that don't make text. Its arrows are `RemoteKey`. Nothing here is
/// ever held down.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TypingKey {
    Enter,
    Backspace,
}

/// A piece of text from the phone's keyboard. It's at least one byte and at most 256.
///
/// There are no control characters in it. To a terminal the character 3 is Ctrl+C, and 27 is Esc, so
/// with those a phone could press what it has no frame for. The Mac also has characters of its own
/// that mean arrows and function keys, and those are left out for the same reason.
#[derive(Clone, PartialEq, Eq)]
pub struct RemoteText(String);

impl RemoteText {
    /// `None` if it's too long, empty, or has something in it that isn't text.
    pub fn new(text: &str) -> Option<Self> {
        let is_fine = (1..=MAX_PIECE).contains(&text.len()) && text.chars().all(is_text);
        is_fine.then(|| Self(text.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Leaves out the text, so it can't end up in a log by accident.
impl std::fmt::Debug for RemoteText {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} bytes", self.0.len())
    }
}

fn is_text(letter: char) -> bool {
    let is_mac_key = ('\u{f700}'..='\u{f8ff}').contains(&letter);
    // The two that Unicode has for a new line and a new paragraph. Some programs take them for
    // Enter, and Enter has a frame of its own.
    let is_new_line = matches!(letter, '\u{2028}' | '\u{2029}');
    !letter.is_control() && !is_mac_key && !is_new_line
}

/// What the keyboard handed over, as text and Enter. Everything else that isn't text is left out.
fn read_typed(typed: &str) -> Vec<RemoteInput> {
    let mut inputs = Vec::new();
    for (number, line) in typed.replace("\r\n", "\n").split(['\n', '\r']).enumerate() {
        if number > 0 {
            let (key, times) = (TypingKey::Enter, 1);
            inputs.push(RemoteInput::Typing { key, times });
        }
        let line: String = line.chars().filter(|letter| is_text(*letter)).collect();
        let mut rest = line.as_str();
        while !rest.is_empty() {
            // Never in the middle of a letter.
            let (piece, after) = rest.split_at(rest.floor_char_boundary(MAX_PIECE));
            inputs.extend(RemoteText::new(piece).map(RemoteInput::Text));
            rest = after;
        }
    }
    inputs
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RemoteButton {
    Left,
    Right,
}

/// What slides need. They're also the arrows to the right and left.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RemoteKey {
    Next,
    Back,
}

/// What happens around the remote. The first two are for the computer, the others for the phone.
#[derive(Debug)]
pub enum RemoteEvent {
    /// The phone controls this computer from now on. Everything it does comes from `remote`.
    /// Dropping that ends it.
    Started { remote: Remote },
    /// It's over. `Remote::next` has said so too, and it's the one to rely on: this event can't be
    /// read any more once the link is dropped.
    Ended,

    /// The computer said yes. What the person does before this isn't sent.
    Opened,
    /// It didn't start.
    Refused { why: RemoteRefusal },
    /// It was open and isn't any more. `by_computer` is true when it was ended over there, also
    /// because the app quits, and false when it was closed here or the connection was lost.
    Closed { by_computer: bool },

    /// On the computer: the phone's person would like to use the remote. Ask the one who sits here,
    /// and reply with `Link::answer_remote`. There's only one question at a time.
    Asked,
    /// On the computer: nobody waits for that answer any more, so take the question away.
    AskOver,
    /// On the phone: what became of `Link::ask_remote`.
    /// Asking again only works after `wait`.
    Answered { answer: Answer, wait: Duration },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RemoteRefusal {
    /// It isn't switched on, on the computer.
    NotAllowed,
    /// The computer has an older version, which doesn't know the remote.
    TooOld,
    /// The computer isn't connected, or didn't answer.
    Away,
}

/// What waits to be sent, or to be done.
#[derive(Default)]
struct Waiting {
    inputs: VecDeque<RemoteInput>,
    /// What's down after everything in `inputs`.
    held: Held,
}

/// Left, right, next and back, then the six media keys. And whether the spot is on, which isn't
/// something that's held down.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
struct Held {
    down: [bool; 4 + MediaKey::ALL.len()],
    spot: bool,
}

impl Held {
    fn is_any(self) -> bool {
        self.down.contains(&true)
    }

    /// False if it's like that already, which happens when messages are repeated.
    fn change(&mut self, input: &RemoteInput) -> bool {
        let (index, is_down) = match *input {
            RemoteInput::Button { button, is_down } => (button as usize, is_down),
            RemoteInput::Key { key, is_down } => (2 + key as usize, is_down),
            RemoteInput::Media { key, is_down } => (4 + key as usize, is_down),
            RemoteInput::Spot { is_on } => {
                return std::mem::replace(&mut self.spot, is_on) != is_on;
            }
            // Nothing of these is ever held.
            RemoteInput::Move { .. }
            | RemoteInput::Scroll { .. }
            | RemoteInput::Text(_)
            | RemoteInput::Typing { .. }
            | RemoteInput::Volume { .. }
            | RemoteInput::Mute { .. } => return true,
        };
        std::mem::replace(&mut self.down[index], is_down) != is_down
    }
}

impl Waiting {
    /// Lets go of everything.
    fn release(&mut self) {
        for button in [RemoteButton::Left, RemoteButton::Right] {
            let is_down = false;
            self.add(RemoteInput::Button { button, is_down });
        }
        for key in [RemoteKey::Next, RemoteKey::Back] {
            let is_down = false;
            self.add(RemoteInput::Key { key, is_down });
        }
        for key in MediaKey::ALL {
            let is_down = false;
            self.add(RemoteInput::Media { key, is_down });
        }
    }

    /// Movements in a row become one, so a slow reader gets one big step and not a thousand small
    /// ones. The same goes for text, up to the length of a piece. False if there's too much that can't be added up.
    fn add(&mut self, input: RemoteInput) -> bool {
        use RemoteInput::{Move, Mute, Scroll, Text, Typing, Volume};

        let sum = |a: f32, b: f32| (a + b).clamp(-MAX_DISTANCE, MAX_DISTANCE);
        let is_full = self.inputs.len() >= MAX_WAITING;
        match (self.inputs.back_mut(), input) {
            // Not a number, or nothing at all.
            (_, Move { dx, dy } | Scroll { dx, dy })
                if !(dx.is_finite() && dy.is_finite()) || (dx, dy) == (0., 0.) => {}
            (Some(Move { dx, dy }), Move { dx: x, dy: y })
            | (Some(Scroll { dx, dy }), Scroll { dx: x, dy: y }) => {
                (*dx, *dy) = (sum(*dx, x), sum(*dy, y));
            }
            // A slider that's dragged says where it is all the time, and only the last counts.
            (Some(Volume { level }), Volume { level: newer }) => *level = newer,
            (Some(Mute { is_muted }), Mute { is_muted: newer }) => *is_muted = newer,
            (Some(Text(last)), Text(more)) if last.0.len() + more.0.len() <= MAX_PIECE => {
                last.0.push_str(&more.0);
            }
            (
                Some(Typing { key, times }),
                Typing {
                    key: more,
                    times: by,
                },
            ) if *key == more && usize::from(*times + by) <= MAX_PIECE => {
                *times += by;
            }
            (_, input) if !self.held.change(&input) => {}
            _ if is_full => return false,
            (_, Move { dx, dy }) => self.inputs.push_back(Move {
                dx: sum(dx, 0.),
                dy: sum(dy, 0.),
            }),
            (_, Scroll { dx, dy }) => self.inputs.push_back(Scroll {
                dx: sum(dx, 0.),
                dy: sum(dy, 0.),
            }),
            (_, input) => self.inputs.push_back(input),
        }
        true
    }
}

fn lock<T>(state: &Mutex<T>) -> MutexGuard<'_, T> {
    state.lock().unwrap_or_else(PoisonError::into_inner)
}

// ---- The computer's side

/// Everything the phone does, one by one. For a thread of its own, so that nothing the interface is
/// busy with can hold up the pointer.
pub struct Remote(Arc<Shared>);

/// Between the link's thread and the one that reads.
#[derive(Default)]
struct Shared {
    state: Mutex<(Waiting, bool)>,
    changed: Condvar,
    /// Nobody reads any more.
    left: Notify,
}

/// What this computer does with what the phone sends: whether it can type, press media keys,
/// draw the spot, and set how loud it plays. Each can change while the remote is open. What it
/// doesn't take is thrown away.
#[derive(Default)]
pub(super) struct Takes {
    pub text: AtomicBool,
    pub media: AtomicBool,
    pub spot: AtomicBool,
    pub volume: AtomicBool,
}

impl Takes {
    /// Whether this goes on to the interface. Letting go always does: a key that went down while
    /// it was taken has to come up again.
    fn takes(&self, input: &RemoteInput) -> bool {
        let is_taken = |what: &AtomicBool| what.load(Ordering::Relaxed);
        match input {
            RemoteInput::Text(_) | RemoteInput::Typing { .. } => is_taken(&self.text),
            RemoteInput::Media { is_down, .. } => !is_down || is_taken(&self.media),
            RemoteInput::Spot { is_on } => !is_on || is_taken(&self.spot),
            RemoteInput::Volume { .. } | RemoteInput::Mute { .. } => is_taken(&self.volume),
            RemoteInput::Move { .. }
            | RemoteInput::Scroll { .. }
            | RemoteInput::Button { .. }
            | RemoteInput::Key { .. } => true,
        }
    }
}

impl Shared {
    /// From here on nothing goes in or comes out. What nobody has read yet is thrown away, so that
    /// the end is the last thing that happens.
    fn end(&self) {
        let (waiting, is_over) = &mut *lock(&self.state);
        waiting.inputs.clear();
        *is_over = true;
        self.changed.notify_all();
    }
}

impl Remote {
    /// Waits for the next thing the phone does. `None` means that it's over: let go of everything
    /// that's held down. That comes on every way out, also when the link is dropped or crashes.
    pub fn next(&self) -> Option<RemoteInput> {
        let mut state = lock(&self.0.state);
        loop {
            let (waiting, is_over) = &mut *state;
            if *is_over {
                return None;
            }
            if let Some(input) = waiting.inputs.pop_front() {
                return Some(input);
            }
            let woken = self.0.changed.wait(state);
            state = woken.unwrap_or_else(PoisonError::into_inner);
        }
    }
}

#[cfg(test)]
impl Remote {
    /// What `next` would return right now, or `None` if it would wait.
    pub fn look(&self) -> Option<Option<RemoteInput>> {
        let (waiting, is_over) = &mut *lock(&self.0.state);
        if *is_over {
            return Some(None);
        }
        waiting.inputs.pop_front().map(Some)
    }

    /// Like `next`, but a test that goes wrong fails instead of waiting for ever.
    pub fn next_soon(&self) -> Option<RemoteInput> {
        let start = Instant::now();
        loop {
            if let Some(next) = self.look() {
                return next;
            }
            assert!(start.elapsed() < PATIENCE, "it's still going on");
            std::thread::sleep(Duration::from_micros(200));
        }
    }
}

impl std::fmt::Debug for Remote {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Remote")
    }
}

impl Drop for Remote {
    fn drop(&mut self) {
        self.0.left.notify_one();
    }
}

/// The other end of a `Remote`. Dropping it ends that, and this is why the end can't be missed:
/// whatever happens to the task that has it, it's dropped.
struct Feed(Arc<Shared>);

impl Feed {
    /// False if it's over, or if there's too much.
    fn add(&self, input: RemoteInput) -> bool {
        let (waiting, is_over) = &mut *lock(&self.0.state);
        let is_fine = !*is_over && waiting.add(input);
        self.0.changed.notify_one();
        is_fine
    }

    fn is_holding(&self) -> bool {
        lock(&self.0.state).0.held.is_any()
    }
}

impl Drop for Feed {
    fn drop(&mut self) {
        self.0.end();
    }
}

/// The remote that's running on this computer, for the link.
pub(super) struct Running(Arc<Shared>);

impl Running {
    /// Ends it right now.
    pub fn end(self) {
        self.0.end();
        self.0.left.notify_one();
    }
}

/// A phone that wants to control this computer, waiting for a yes or no.
pub(super) struct Ask {
    to: Outgoing,
    from: RecvStream,
}

impl Ask {
    pub fn new(to: SendStream, from: RecvStream) -> Self {
        let to = Outgoing::new(to);
        Self { to, from }
    }

    pub async fn refuse(mut self) {
        let _ = protocol::write_answer(&mut self.to, false).await;
        self.to.finish().await;
    }

    /// Says yes. The future does the work, and is done when the remote is over.
    pub fn accept(mut self, takes: Arc<Takes>) -> (Remote, Running, impl Future<Output = ()>) {
        let shared = Arc::<Shared>::default();
        let feed = Feed(shared.clone());
        let work = async move {
            let left = feed.0.clone();
            let is_done = tokio::select! {
                result = self.listen(&feed, &takes) => result.is_ok(),
                () = left.left.notified() => false,
            };
            drop(feed);
            // After any other end, `self` is thrown away. That's how the phone hears that it's over.
            if is_done {
                self.to.finish().await;
            }
        };
        (Remote(shared.clone()), Running(shared), work)
    }

    /// Goes on until the phone closes it, which is `Ok`, or something is wrong.
    async fn listen(&mut self, feed: &Feed, takes: &Takes) -> Result<()> {
        protocol::write_answer(&mut self.to, true).await?;
        let mut pace = Pace::new(Instant::now());
        loop {
            let mut frame = [0; FRAME];
            let read = self.read(&mut frame, feed).await?;
            // An end between two frames is how the phone says that it's done.
            if let Err(quinn::ReadExactError::FinishedEarly(0)) = read {
                return Ok(());
            }
            read?;

            // Whatever isn't right ends the remote. After a wrong length nobody could tell any more
            // where the next frame starts, and our own phones never send one.
            let input = if frame[0] == TEXT {
                let length = read_length(frame).ok_or(Error::BadMessage)?;
                // There's always room for this much, so nothing is set aside for what comes.
                let mut text = [0; MAX_PIECE];
                let text = &mut text[..length];
                self.read(text, feed).await??;
                let text = std::str::from_utf8(text).ok().and_then(RemoteText::new);
                RemoteInput::Text(text.ok_or(Error::BadMessage)?)
            } else {
                read_frame(frame).ok_or(Error::BadMessage)?
            };
            if !pace.allows(&input, Instant::now()) {
                return Err(Error::BadMessage);
            }
            if !takes.takes(&input) {
                // The phone knew better a moment ago.
                continue;
            }
            if !feed.add(input) {
                return Err(Error::BadMessage);
            }
        }
    }

    /// Fills all of `buffer`. While something is held down, that can't take long.
    async fn read(
        &mut self,
        buffer: &mut [u8],
        feed: &Feed,
    ) -> Result<std::result::Result<(), quinn::ReadExactError>> {
        let read = self.from.read_exact(buffer);
        if feed.is_holding() {
            let read = timeout(HOLD_PATIENCE, read).await;
            read.map_err(|_| Error::NoAnswer)
        } else {
            Ok(read.await)
        }
    }
}

/// Counts frames, one second at a time.
struct Pace {
    since: Instant,
    frames: u32,
    presses: u32,
    /// In bytes.
    text: usize,
}

impl Pace {
    fn new(since: Instant) -> Self {
        Self {
            since,
            frames: 0,
            presses: 0,
            text: 0,
        }
    }

    /// False when it's more than a person can do.
    fn allows(&mut self, input: &RemoteInput, now: Instant) -> bool {
        if now - self.since >= Duration::from_secs(1) {
            *self = Self::new(now);
        }
        self.frames += 1;
        match input {
            // A level counts like a movement and not like a press: a slider that's dragged sends
            // up to two hundred a second, and they add up to the last one anyway.
            RemoteInput::Move { .. } | RemoteInput::Scroll { .. } | RemoteInput::Volume { .. } => {}
            RemoteInput::Button { .. }
            | RemoteInput::Key { .. }
            | RemoteInput::Media { .. }
            | RemoteInput::Spot { .. }
            | RemoteInput::Mute { .. } => self.presses += 1,
            RemoteInput::Text(text) => self.text += text.0.len(),
            RemoteInput::Typing { times, .. } => self.text += usize::from(*times),
        }
        self.frames <= MAX_FRAMES && self.presses <= MAX_PRESSES && self.text <= MAX_TEXT
    }
}

// ---- The phone's side

/// What the person does on the phone, on its way to the computer. It goes around the link's own
/// queue, so a movement never waits for anything else the link has to do.
#[derive(Default)]
pub(super) struct Outbox {
    state: Mutex<Out>,
    changed: Notify,
    /// What the computer said that it takes: text, media keys and the spot. An older one never
    /// says so, and would end the remote at the first frame that it doesn't know.
    takes: Takes,
}

struct Out {
    waiting: Waiting,
    /// When the app last said anything.
    heard_app: Instant,
    /// The computer said yes.
    is_open: bool,
    /// The person closed it, or there was more than fits.
    is_closing: bool,
    /// How much was typed since when, in bytes.
    typed: (Instant, usize),
}

impl Default for Out {
    fn default() -> Self {
        Self {
            waiting: Waiting::default(),
            heard_app: Instant::now(),
            is_open: false,
            is_closing: false,
            typed: (Instant::now(), 0),
        }
    }
}

impl Outbox {
    /// The app is alive, and nothing else is new.
    pub fn still_down(&self) {
        lock(&self.state).heard_app = Instant::now();
    }

    pub fn add(&self, input: RemoteInput) {
        let mut state = lock(&self.state);
        state.heard_app = Instant::now();
        // What the computer doesn't take is left out here, so it never gets a frame that it would
        // take for nonsense.
        if !self.takes.takes(&input) {
            return;
        }
        if state.is_open && !state.is_closing {
            state.is_closing = !state.waiting.add(input);
            self.changed.notify_one();
        }
    }

    /// What the computer said that it takes: text, media keys, the spot and a level for how loud
    /// it plays, in that order.
    pub fn set_takes(&self, text: bool, media: bool, spot: bool, volume: bool) {
        self.takes.text.store(text, Ordering::Relaxed);
        self.takes.media.store(media, Ordering::Relaxed);
        self.takes.spot.store(spot, Ordering::Relaxed);
        self.takes.volume.store(volume, Ordering::Relaxed);
    }

    /// Text from the keyboard, however long. All of it goes, or nothing does and this is false.
    pub fn add_text(&self, text: &str) -> bool {
        // Looked at first, so that a whole book isn't even taken apart.
        text.len() <= MAX_TYPED && self.add_typed(read_typed(text), text.len())
    }

    /// Enter or Backspace, this many times.
    pub fn add_key(&self, key: TypingKey, times: u16) -> bool {
        let mut inputs = Vec::new();
        let mut left = times;
        while left > 0 && usize::from(times) <= MAX_TYPED {
            let times = left.min(MAX_PIECE as u16);
            inputs.push(RemoteInput::Typing { key, times });
            left -= times;
        }
        usize::from(times) <= MAX_TYPED && self.add_typed(inputs, times.into())
    }

    fn add_typed(&self, inputs: Vec<RemoteInput>, length: usize) -> bool {
        let mut state = lock(&self.state);
        state.heard_app = Instant::now();
        if state.typed.0.elapsed() >= Duration::from_secs(1) {
            state.typed = (Instant::now(), 0);
        }
        let has_room = state.waiting.inputs.len() + inputs.len() <= MAX_WAITING;
        let is_fine = state.is_open
            && !state.is_closing
            && self.takes.text.load(Ordering::Relaxed)
            && has_room
            && state.typed.1 + length <= MAX_TYPED;
        if is_fine {
            state.typed.1 += length;
            for input in inputs {
                state.waiting.add(input);
            }
            self.changed.notify_one();
        }
        is_fine
    }

    pub fn close(&self) {
        lock(&self.state).is_closing = true;
        self.changed.notify_one();
    }

    /// Call this before `run`. What's left from the time before is thrown away.
    pub fn reset(&self) {
        *lock(&self.state) = Out::default();
    }

    /// Asks the computer, and then sends what the person does until it's over.
    pub async fn run(&self, connection: Connection, events: mpsc::Sender<LinkEvent>) {
        let tell = |event| drop(events.send(LinkEvent::Remote(event)));
        let asked = tokio::select! {
            asked = timeout(PATIENCE, ask(&connection)) => asked,
            () = self.closed() => return tell(RemoteEvent::Closed { by_computer: false }),
        };
        let (mut to, mut from) = match asked.unwrap_or(Err(Error::NoAnswer)) {
            Ok(Some(streams)) => streams,
            Ok(None) => {
                let why = RemoteRefusal::NotAllowed;
                return tell(RemoteEvent::Refused { why });
            }
            Err(error) => {
                // An older version lets go of a stream it doesn't know, without a word.
                let why = match error {
                    Error::BadMessage => RemoteRefusal::TooOld,
                    _ => RemoteRefusal::Away,
                };
                return tell(RemoteEvent::Refused { why });
            }
        };
        lock(&self.state).is_open = true;
        tell(RemoteEvent::Opened);

        let mut nothing = [0];
        let ended = tokio::select! {
            result = self.send(&mut to) => result,
            // The computer says nothing more, so whatever this hears is the end.
            result = from.read_exact(&mut nothing) => result.map_err(Error::from),
        };
        {
            let mut state = lock(&self.state);
            state.is_open = false;
            // Nothing of what was typed stays behind.
            state.waiting = Waiting::default();
        }
        let by_computer = matches!(ended, Err(Error::Cancelled | Error::BadMessage));
        tell(RemoteEvent::Closed { by_computer });
        if ended.is_ok() {
            // The computer gets all of it, up to the end.
            let _ = timeout(PATIENCE, to.finish()).await;
        }
    }

    async fn closed(&self) {
        while !lock(&self.state).is_closing {
            self.changed.notified().await;
        }
    }

    /// Goes on until the person closes it.
    async fn send(&self, to: &mut Outgoing) -> Result<()> {
        let mut writer = Writer::default();
        let mut last_said = Instant::now();
        loop {
            let (inputs, is_holding, heard_app, is_closing) = {
                let mut state = lock(&self.state);
                if state.heard_app.elapsed() >= APP_PATIENCE {
                    state.waiting.release();
                }
                let inputs = std::mem::take(&mut state.waiting.inputs);
                let is_holding = state.waiting.held.is_any();
                (inputs, is_holding, state.heard_app, state.is_closing)
            };
            let mut frames = Vec::new();
            for input in &inputs {
                writer.write(input, &mut frames);
            }
            // Counted from what was really said. A finger that trembles wakes this all the time, and
            // moves too little for a frame.
            if frames.is_empty() && is_holding && last_said.elapsed() >= STILL_HOLDING {
                frames.extend(write_frame(1, 0, 0));
            }
            if !frames.is_empty() {
                to.write_all(&frames).await?;
                last_said = Instant::now();
            }
            if is_closing {
                if !inputs.is_empty() {
                    sleep(LAST_LOOK).await;
                }
                return Ok(());
            }
            sleep(SEND_EVERY).await;
            if is_holding {
                let next = (last_said + STILL_HOLDING).min(heard_app + APP_PATIENCE);
                let _ = timeout_at(next, self.changed.notified()).await;
            } else {
                self.changed.notified().await;
            }
        }
    }
}

/// `None` means that the computer said no.
async fn ask(connection: &Connection) -> Result<Option<(Outgoing, RecvStream)>> {
    let (to, mut from) = connection.0.open_bi().await?;
    let mut to = Outgoing::new(to);
    // Whenever there's room for one more packet, this goes before any file.
    let _ = to.set_priority(1);
    protocol::write_about(&mut to, About::Remote).await?;
    let is_yes = protocol::read_answer(&mut from).await?;
    if !is_yes {
        to.finish().await;
    }
    Ok(is_yes.then_some((to, from)))
}

// ---- Frames: what it is (1 byte), then two numbers (2 bytes each)

/// The only one that something comes after: as many bytes of text as the first number says.
const TEXT: u8 = 5;
/// A media key: which one, then down or up. It has a frame of its own, apart from the two keys
/// for slides, so that a computer can take those and not these.
const MEDIA: u8 = 7;
/// The spot: on or off, then nothing.
const SPOT: u8 = 8;
/// How loud the computer plays: a level from 0 to 100, then nothing.
const VOLUME: u8 = 9;
/// Its sound: off or on again, then nothing.
const MUTE: u8 = 10;
/// The highest level there is.
const LOUDEST: u8 = 100;

/// Turns inputs into frames. A movement hardly ever ends on a whole step, so what's left over goes
/// with the next one.
#[derive(Default)]
struct Writer {
    moved: (f32, f32),
    scrolled: (f32, f32),
}

impl Writer {
    fn write(&mut self, input: &RemoteInput, frames: &mut Vec<u8>) {
        let (kind, rest, (dx, dy)) = match *input {
            RemoteInput::Move { dx, dy } => (1, &mut self.moved, (dx, dy)),
            RemoteInput::Scroll { dx, dy } => (2, &mut self.scrolled, (dx, dy)),
            RemoteInput::Button { button, is_down } => {
                frames.extend(write_frame(3, button as i16, is_down.into()));
                return;
            }
            RemoteInput::Key { key, is_down } => {
                frames.extend(write_frame(4, key as i16, is_down.into()));
                return;
            }
            RemoteInput::Text(ref text) => {
                frames.extend(write_frame(TEXT, text.0.len() as i16, 0));
                frames.extend(text.0.as_bytes());
                return;
            }
            RemoteInput::Typing { key, times } => {
                frames.extend(write_frame(6, key as i16, times as i16));
                return;
            }
            RemoteInput::Media { key, is_down } => {
                frames.extend(write_frame(MEDIA, key as i16, is_down.into()));
                return;
            }
            RemoteInput::Spot { is_on } => {
                frames.extend(write_frame(SPOT, is_on.into(), 0));
                return;
            }
            RemoteInput::Volume { level } => {
                frames.extend(write_frame(VOLUME, level.min(LOUDEST).into(), 0));
                return;
            }
            RemoteInput::Mute { is_muted } => {
                frames.extend(write_frame(MUTE, is_muted.into(), 0));
                return;
            }
        };
        *rest = (rest.0 + dx * STEPS, rest.1 + dy * STEPS);
        loop {
            // Going to `i16` stops at its limits. What didn't fit goes in the next frame.
            let steps = (rest.0 as i16, rest.1 as i16);
            if steps == (0, 0) {
                return;
            }
            *rest = (rest.0 - f32::from(steps.0), rest.1 - f32::from(steps.1));
            frames.extend(write_frame(kind, steps.0, steps.1));
        }
    }
}

fn write_frame(kind: u8, a: i16, b: i16) -> [u8; FRAME] {
    let ([a, b], [c, d]) = (a.to_be_bytes(), b.to_be_bytes());
    [kind, a, b, c, d]
}

/// How much text comes after a `TEXT` frame, if that's a length of ours.
fn read_length([_, a, b, c, d]: [u8; FRAME]) -> Option<usize> {
    let length = usize::from(u16::from_be_bytes([a, b]));
    ((1..=MAX_PIECE).contains(&length) && [c, d] == [0, 0]).then_some(length)
}

/// `None` for everything that isn't exactly one of ours.
fn read_frame([kind, a, b, c, d]: [u8; FRAME]) -> Option<RemoteInput> {
    let (a, b) = (i16::from_be_bytes([a, b]), i16::from_be_bytes([c, d]));
    let points = || (f32::from(a) / STEPS, f32::from(b) / STEPS);
    let is_down = || match b {
        0 => Some(false),
        1 => Some(true),
        _ => None,
    };
    Some(match kind {
        1 => {
            let (dx, dy) = points();
            RemoteInput::Move { dx, dy }
        }
        2 => {
            let (dx, dy) = points();
            RemoteInput::Scroll { dx, dy }
        }
        3 => RemoteInput::Button {
            button: match a {
                0 => RemoteButton::Left,
                1 => RemoteButton::Right,
                _ => return None,
            },
            is_down: is_down()?,
        },
        4 => RemoteInput::Key {
            key: match a {
                0 => RemoteKey::Next,
                1 => RemoteKey::Back,
                _ => return None,
            },
            is_down: is_down()?,
        },
        6 => RemoteInput::Typing {
            key: match a {
                0 => TypingKey::Enter,
                1 => TypingKey::Backspace,
                _ => return None,
            },
            times: u16::try_from(b)
                .ok()
                .filter(|times| (1..=MAX_PIECE as u16).contains(times))?,
        },
        MEDIA => RemoteInput::Media {
            key: *usize::try_from(a)
                .ok()
                .and_then(|key| MediaKey::ALL.get(key))?,
            is_down: is_down()?,
        },
        SPOT => RemoteInput::Spot {
            is_on: match (a, b) {
                (0, 0) => false,
                (1, 0) => true,
                _ => return None,
            },
        },
        VOLUME => RemoteInput::Volume {
            level: u8::try_from(a)
                .ok()
                .filter(|level| *level <= LOUDEST && b == 0)?,
        },
        MUTE => RemoteInput::Mute {
            is_muted: match (a, b) {
                (0, 0) => false,
                (1, 0) => true,
                _ => return None,
            },
        },
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEFT_DOWN: RemoteInput = RemoteInput::Button {
        button: RemoteButton::Left,
        is_down: true,
    };
    const LEFT_UP: RemoteInput = RemoteInput::Button {
        button: RemoteButton::Left,
        is_down: false,
    };

    fn move_by(dx: f32, dy: f32) -> RemoteInput {
        RemoteInput::Move { dx, dy }
    }

    #[test]
    fn frames_say_what_was_done_and_nothing_else() {
        let mut inputs = vec![move_by(1.5, -2.), RemoteInput::Scroll { dx: 0., dy: 99. }];
        for is_down in [true, false] {
            for button in [RemoteButton::Left, RemoteButton::Right] {
                inputs.push(RemoteInput::Button { button, is_down });
            }
            for key in [RemoteKey::Next, RemoteKey::Back] {
                inputs.push(RemoteInput::Key { key, is_down });
            }
        }
        for key in [TypingKey::Enter, TypingKey::Backspace] {
            for times in [1, 256] {
                inputs.push(RemoteInput::Typing { key, times });
            }
        }
        for is_down in [true, false] {
            for key in MediaKey::ALL {
                inputs.push(RemoteInput::Media { key, is_down });
            }
            inputs.push(RemoteInput::Spot { is_on: is_down });
            inputs.push(RemoteInput::Mute { is_muted: is_down });
        }
        for level in [0, 1, 40, 100] {
            inputs.push(RemoteInput::Volume { level });
        }
        for input in inputs {
            let mut frames = Vec::new();
            Writer::default().write(&input, &mut frames);
            assert_eq!(read_frame(frames.try_into().unwrap()), Some(input));
        }

        // Text isn't one of these, and a computer that doesn't know it takes it for nothing else.
        // Another kind, a third button or key, and something between down and up.
        for (kind, a, b) in [
            (0, 0, 0),
            (5, 0, 0),
            (255, 1, 1),
            (3, 2, 1),
            (3, -1, 1),
            (3, 0, 2),
            (4, 2, 1),
            (4, 65, 1),
            (4, 0, -1),
            (6, 2, 1),
            (6, 0, 0),
            (6, 1, 257),
            (6, 1, -1),
            // A seventh media key, one before the first, and something between down and up.
            (7, 6, 1),
            (7, -1, 1),
            (7, 0, 2),
            (7, 0, -1),
            // A spot that's neither on nor off, or that says more than that.
            (8, 2, 0),
            (8, -1, 0),
            (8, 1, 1),
            (8, 0, 7),
            // Louder than all of it, less than nothing, and a level that says more than that.
            (9, 101, 0),
            (9, 256, 0),
            (9, i16::MAX, 0),
            (9, -1, 0),
            (9, 40, 1),
            // Sound that's neither off nor on.
            (10, 2, 0),
            (10, -1, 0),
            (10, 1, 1),
            (11, 0, 0),
        ] {
            assert_eq!(read_frame(write_frame(kind, a, b)), None, "{kind} {a} {b}");
        }
    }

    #[test]
    fn text_has_no_keys_in_it() {
        for text in ["a", "Zoë’s 📷", "👩‍👩‍👧 مرحبا", " ", &"x".repeat(256)] {
            let read = RemoteText::new(text).unwrap();
            assert_eq!(read.as_str(), text);
            // What was typed doesn't show up where someone prints an input.
            let shown = format!("{:?}", RemoteInput::Text(read));
            assert_eq!(shown, format!("Text({} bytes)", text.len()));
        }
        // Ctrl+C, Esc, a new line, Tab, Backspace, and what a Mac takes for an arrow.
        for bad in [
            "",
            "\u{3}",
            "a\u{1b}",
            "a\nb",
            "\t",
            "\u{8}",
            "\u{7f}",
            "\u{85}",
            "\u{f700}",
            "a\u{2028}b",
            "\u{2029}",
        ] {
            assert_eq!(RemoteText::new(bad), None, "{bad:?}");
        }
        assert_eq!(RemoteText::new(&"x".repeat(257)), None);

        for (length, second, expected) in [
            (1, 0, Some(1)),
            (256, 0, Some(256)),
            (0, 0, None),
            (257, 0, None),
            (-1, 0, None),
            (5, 1, None),
        ] {
            assert_eq!(read_length(write_frame(TEXT, length, second)), expected);
        }
    }

    #[test]
    fn a_keyboard_hands_over_text_and_enter() {
        let enter = || RemoteInput::Typing {
            key: TypingKey::Enter,
            times: 1,
        };
        let text = |text: &str| RemoteInput::Text(RemoteText::new(text).unwrap());
        assert_eq!(
            read_typed("one\r\ntwo\n"),
            [text("one"), enter(), text("two"), enter()]
        );
        assert_eq!(read_typed("a\tb\u{1b}[A\u{f700}"), [text("ab[A")]);
        assert_eq!(read_typed("\u{3}"), []);
        // Long text is cut between letters, and nothing is lost.
        let long = "é📷".repeat(200);
        let pieces = read_typed(&long);
        assert_eq!(pieces.len(), 5);
        let whole: String = pieces
            .iter()
            .map(|piece| match piece {
                RemoteInput::Text(text) => text.as_str(),
                other => panic!("{other:?}"),
            })
            .collect();
        assert_eq!(whole, long);
    }

    #[test]
    fn text_waits_in_order_and_has_a_limit() {
        let text = |text: &str| RemoteInput::Text(RemoteText::new(text).unwrap());
        let (key, times) = (TypingKey::Backspace, 200);
        let mut waiting = Waiting::default();
        for input in [
            text("Hel"),
            text("lo"),
            move_by(1., 0.),
            text("there"),
            RemoteInput::Typing { key, times },
            RemoteInput::Typing { key, times: 1 },
            RemoteInput::Typing { key, times },
            text(&"x".repeat(200)),
            text(&"y".repeat(57)),
        ] {
            assert!(waiting.add(input));
        }
        let expected = [
            text("Hello"),
            move_by(1., 0.),
            text("there"),
            RemoteInput::Typing { key, times: 201 },
            RemoteInput::Typing { key, times },
            text(&"x".repeat(200)),
            text(&"y".repeat(57)),
        ];
        assert_eq!(waiting.inputs, expected);
        assert!(!waiting.held.is_any());

        // On the way in.
        let (now, piece) = (Instant::now(), text(&"x".repeat(256)));
        let mut pace = Pace::new(now);
        assert!((0..64).all(|_| pace.allows(&piece, now)));
        assert!(!pace.allows(&RemoteInput::Typing { key, times: 1 }, now));
        // On the way out it's less, and too much is refused as a whole.
        let outbox = Outbox::default();
        assert!(!outbox.add_text("closed"));
        lock(&outbox.state).is_open = true;
        assert!(!outbox.add_text("the computer can't type"));
        outbox.set_takes(true, false, false, false);
        assert!(!outbox.add_text(&"x".repeat(MAX_TYPED + 1)));
        assert!(!outbox.add_text(&"x\n".repeat(200)));
        assert!(!outbox.add_key(key, MAX_TYPED as u16 + 1));
        assert!(lock(&outbox.state).waiting.inputs.is_empty());
        assert!(outbox.add_key(key, 300) && outbox.add_text(&"x".repeat(MAX_TYPED - 300)));
        assert!(!outbox.add_text("x"));
        assert!(!lock(&outbox.state).is_closing);
    }

    #[test]
    fn small_and_huge_movements_get_there() {
        let total = |inputs: &[RemoteInput]| {
            let (mut writer, mut frames) = (Writer::default(), Vec::new());
            for input in inputs {
                writer.write(input, &mut frames);
            }
            let frames =
                frames
                    .chunks(FRAME)
                    .map(|frame| match read_frame(frame.try_into().unwrap()) {
                        Some(RemoteInput::Move { dx, dy }) => (dx, dy),
                        other => panic!("{other:?}"),
                    });
            frames.fold((0., 0.), |sum, by| (sum.0 + by.0, sum.1 + by.1))
        };
        // Far less than one step each time, and still not lost.
        assert_eq!(total(&vec![move_by(0.015625, 0.); 64]), (1., 0.));
        assert_eq!(total(&[move_by(-9000., 5000.)]), (-9000., 5000.));
    }

    #[test]
    fn nothing_comes_after_the_end() {
        // Both have something waiting when it ends: by itself, and by someone here.
        for is_stopped_here in [false, true] {
            let shared = Arc::<Shared>::default();
            let (remote, feed) = (Remote(shared.clone()), Feed(shared.clone()));
            assert!(feed.add(LEFT_DOWN) && feed.add(move_by(1., 0.)));
            assert_eq!(remote.next(), Some(LEFT_DOWN));
            if is_stopped_here {
                Running(shared.clone()).end();
                // This one was on its way.
                assert!(!feed.add(LEFT_UP));
            } else {
                drop(feed);
            }
            assert_eq!((remote.next(), remote.next()), (None, None));
            // Whatever would still be in there doesn't come out either.
            lock(&shared.state).0.inputs.push_back(LEFT_DOWN);
            assert_eq!(remote.next(), None);
        }
    }

    #[test]
    fn more_than_a_person_can_do_is_too_much() {
        let start = Instant::now();
        let step = move_by(1., 0.);
        for (input, most) in [(step, MAX_FRAMES), (LEFT_DOWN, MAX_PRESSES)] {
            let mut pace = Pace::new(start);
            // As much as is allowed, every second, and then one more.
            for second in 0..3 {
                let now = start + Duration::from_secs(second);
                assert!((0..most).all(|_| pace.allows(&input, now)));
            }
            assert!(!pace.allows(&input, start + Duration::from_millis(2999)));
        }
    }

    #[test]
    fn movements_add_up_and_the_rest_has_a_limit() {
        let mut waiting = Waiting::default();
        for _ in 0..100_000 {
            assert!(waiting.add(move_by(0.5, 0.)));
        }
        // Nonsense is left out, and so is what's down already.
        for nothing in [
            move_by(f32::NAN, 1.),
            move_by(f32::INFINITY, 1.),
            move_by(0., 0.),
        ] {
            assert!(waiting.add(nothing));
        }
        assert!(waiting.add(LEFT_UP));
        assert!(waiting.add(LEFT_DOWN) && waiting.add(LEFT_DOWN));
        assert!(waiting.held.is_any());
        // A movement doesn't go past a click, because that would click somewhere else.
        assert!(waiting.add(move_by(1., 1.)) && waiting.add(LEFT_UP));
        let expected = [
            move_by(MAX_DISTANCE, 0.),
            LEFT_DOWN,
            move_by(1., 1.),
            LEFT_UP,
        ];
        assert_eq!(waiting.inputs, expected);

        let presses = [LEFT_DOWN, LEFT_UP].into_iter().cycle();
        let fitted = presses
            .take_while(|input| waiting.add(input.clone()))
            .count();
        assert_eq!(fitted + expected.len(), MAX_WAITING);
    }

    fn media(key: MediaKey, is_down: bool) -> RemoteInput {
        RemoteInput::Media { key, is_down }
    }

    #[test]
    fn media_keys_are_keys_with_frames_of_their_own() {
        // Each one says which key it is, in the order of the list. That order is the protocol.
        let numbers = MediaKey::ALL.map(|key| write_frame(MEDIA, key as i16, 1)[2]);
        assert_eq!(numbers, [0, 1, 2, 3, 4, 5]);
        // A computer that only knows the keys for slides takes none of them for one of those.
        let frame = write_frame(MEDIA, MediaKey::Next as i16, 1);
        assert_ne!(frame[0], 4);

        // They're held and let go like the others. A key that's down already isn't pressed again,
        // and everything comes up when the app goes quiet.
        let mut waiting = Waiting::default();
        let (play, louder) = (MediaKey::PlayPause, MediaKey::VolumeUp);
        for input in [
            media(play, true),
            media(play, true),
            media(louder, true),
            media(play, false),
            media(play, false),
        ] {
            assert!(waiting.add(input));
        }
        let expected = [media(play, true), media(louder, true), media(play, false)];
        assert_eq!(waiting.inputs, expected);
        assert!(waiting.held.is_any());
        waiting.inputs.clear();
        waiting.release();
        assert_eq!(waiting.inputs, [media(louder, false)]);
        assert!(!waiting.held.is_any());

        // They count as presses: more than a person can do is too much.
        let start = Instant::now();
        let mut pace = Pace::new(start);
        let press = media(MediaKey::Mute, true);
        assert!((0..MAX_PRESSES).all(|_| pace.allows(&press, start)));
        assert!(!pace.allows(&press, start));
    }

    #[test]
    fn the_spot_goes_on_and_off_in_order_with_the_moves() {
        let spot = |is_on| RemoteInput::Spot { is_on };
        let mut waiting = Waiting::default();
        for input in [
            // Off when it's off already is nothing.
            spot(false),
            move_by(1., 0.),
            spot(true),
            spot(true),
            move_by(2., 0.),
            move_by(3., 0.),
            spot(false),
            move_by(4., 0.),
        ] {
            assert!(waiting.add(input));
        }
        // Movements add up between two changes, and never across one.
        let expected = [
            move_by(1., 0.),
            spot(true),
            move_by(5., 0.),
            spot(false),
            move_by(4., 0.),
        ];
        assert_eq!(waiting.inputs, expected);
        // It isn't something that's held down, so nobody has to keep saying that it's there.
        assert!(waiting.add(spot(true)));
        assert!(!waiting.held.is_any());
        // Switching it all the time is cut off like clicking all the time.
        let start = Instant::now();
        let mut pace = Pace::new(start);
        assert!((0..MAX_PRESSES).all(|number| pace.allows(&spot(number % 2 == 0), start)));
        assert!(!pace.allows(&spot(true), start));
    }

    #[test]
    fn a_computer_only_gets_what_it_said_it_takes() {
        let spot = |is_on| RemoteInput::Spot { is_on };
        let play = |is_down| media(MediaKey::PlayPause, is_down);
        let waiting = |outbox: &Outbox| -> Vec<RemoteInput> {
            lock(&outbox.state).waiting.inputs.drain(..).collect()
        };
        // An older computer says nothing, so nothing of this leaves the phone. The rest does.
        let outbox = Outbox::default();
        lock(&outbox.state).is_open = true;
        for input in [play(true), play(false), spot(true), spot(false), LEFT_DOWN] {
            outbox.add(input);
        }
        assert_eq!(waiting(&outbox), [LEFT_DOWN]);
        // Each has a yes of its own.
        outbox.set_takes(false, true, false, false);
        for input in [play(true), spot(true), play(false)] {
            outbox.add(input);
        }
        assert_eq!(waiting(&outbox), [play(true), play(false)]);
        outbox.set_takes(false, false, true, false);
        for input in [play(true), spot(true), spot(false)] {
            outbox.add(input);
        }
        assert_eq!(waiting(&outbox), [spot(true), spot(false)]);
        // A key that's down when the computer stops taking them still comes up.
        outbox.set_takes(false, true, true, false);
        outbox.add(play(true));
        outbox.add(spot(true));
        outbox.set_takes(false, false, false, false);
        outbox.add(play(false));
        outbox.add(spot(false));
        let expected = [play(true), spot(true), play(false), spot(false)];
        assert_eq!(waiting(&outbox), expected);
        // The same goes for text, whichever way it comes.
        let (key, times) = (TypingKey::Enter, 1);
        outbox.add(RemoteInput::Text(RemoteText::new("x").unwrap()));
        outbox.add(RemoteInput::Typing { key, times });
        assert_eq!(waiting(&outbox), []);

        // The computer's side of the same rule, for a phone that doesn't keep to it.
        let takes = Takes::default();
        for refused in [play(true), spot(true)] {
            assert!(!takes.takes(&refused));
        }
        for taken in [play(false), spot(false), LEFT_DOWN, move_by(1., 0.)] {
            assert!(takes.takes(&taken));
        }
        takes.media.store(true, Ordering::Relaxed);
        assert!(takes.takes(&play(true)) && !takes.takes(&spot(true)));
        takes.spot.store(true, Ordering::Relaxed);
        assert!(takes.takes(&spot(true)));
    }

    #[test]
    fn a_dragged_slider_adds_up_to_where_it_ends() {
        let volume = |level| RemoteInput::Volume { level };
        let mute = |is_muted| RemoteInput::Mute { is_muted };
        let mut waiting = Waiting::default();
        // A whole drag from one end to the other, and then two taps on mute.
        for level in 0..=100 {
            assert!(waiting.add(volume(level)));
        }
        assert!(waiting.add(mute(true)) && waiting.add(mute(false)));
        // A level after something else is a new one: it doesn't jump over the mute before it.
        assert!(waiting.add(volume(30)) && waiting.add(volume(20)));
        assert!(waiting.add(move_by(1., 0.)) && waiting.add(volume(20)));
        let expected = [
            volume(100),
            mute(false),
            volume(20),
            move_by(1., 0.),
            volume(20),
        ];
        assert_eq!(waiting.inputs, expected);
        // Neither is something that's held down.
        assert!(!waiting.held.is_any());

        // A drag counts like a movement, so its two hundred a second are far from too much. Mute
        // is pressed, and counts like a press.
        let start = Instant::now();
        let mut pace = Pace::new(start);
        assert!((0..MAX_FRAMES).all(|number| pace.allows(&volume((number % 101) as u8), start)));
        assert!(!pace.allows(&volume(50), start));
        let mut pace = Pace::new(start);
        assert!((0..MAX_PRESSES).all(|number| pace.allows(&mute(number % 2 == 0), start)));
        assert!(!pace.allows(&mute(true), start));

        // The phone never writes more than all of it, whatever it was handed.
        let mut frames = Vec::new();
        Writer::default().write(&volume(250), &mut frames);
        assert_eq!(read_frame(frames.try_into().unwrap()), Some(volume(100)));

        // Only a computer that said how loud it is gets a level, or is told to be quiet. An older
        // one never said so, and then nothing of this leaves the phone.
        let outbox = Outbox::default();
        lock(&outbox.state).is_open = true;
        outbox.set_takes(true, true, true, false);
        for input in [volume(40), mute(true), LEFT_DOWN] {
            outbox.add(input);
        }
        assert_eq!(lock(&outbox.state).waiting.inputs, [LEFT_DOWN]);
        outbox.set_takes(false, false, false, true);
        for input in [volume(40), volume(41), mute(true)] {
            outbox.add(input);
        }
        let expected = [LEFT_DOWN, volume(41), mute(true)];
        assert_eq!(lock(&outbox.state).waiting.inputs, expected);
        // And a computer that didn't say so throws them away.
        let takes = Takes::default();
        assert!(!takes.takes(&volume(40)) && !takes.takes(&mute(false)));
        takes.volume.store(true, Ordering::Relaxed);
        assert!(takes.takes(&volume(40)) && takes.takes(&mute(false)));
    }

    #[test]
    fn small_movements_add_up_while_the_spot_is_on() {
        // Turning the phone moves the pointer a little at a time, many times a second.
        let spot = |is_on| RemoteInput::Spot { is_on };
        let mut waiting = Waiting::default();
        assert!(waiting.add(spot(true)));
        for _ in 0..10_000 {
            assert!(waiting.add(move_by(0.015625, -0.03125)));
        }
        assert!(waiting.add(spot(false)));
        // They become one, between the two changes of the spot, however slow the reader is.
        let expected = [spot(true), move_by(156.25, -312.5), spot(false)];
        assert_eq!(waiting.inputs, expected);

        // On the wire nothing of them is lost either, also when each is less than one step and
        // they go out one by one.
        let (mut writer, mut frames) = (Writer::default(), Vec::new());
        writer.write(&spot(true), &mut frames);
        for _ in 0..640 {
            writer.write(&move_by(0.015625, -0.03125), &mut frames);
        }
        writer.write(&spot(false), &mut frames);
        let read: Vec<_> = frames
            .chunks(FRAME)
            .map(|frame| read_frame(frame.try_into().unwrap()).unwrap())
            .collect();
        assert_eq!(read.first(), Some(&spot(true)));
        assert_eq!(read.last(), Some(&spot(false)));
        let moved = read[1..read.len() - 1].iter().map(|input| match input {
            RemoteInput::Move { dx, dy } => (*dx, *dy),
            other => panic!("{other:?}"),
        });
        let total = moved.fold((0., 0.), |sum, by| (sum.0 + by.0, sum.1 + by.1));
        assert_eq!(total, (10., -20.));
        // And they count like any other movement: far more than a hand makes are let through.
        let start = Instant::now();
        let mut pace = Pace::new(start);
        assert!(pace.allows(&spot(true), start));
        assert!((1..MAX_FRAMES).all(|_| pace.allows(&move_by(0.1, 0.), start)));
    }
}
