//! The phone as a trackpad and as a slide remote for the computer.
//!
//! One stream stays open for as long as the phone shows its remote screen. The phone says hello,
//! the computer says yes or no, and from then on only the phone talks, in frames of five bytes.
//! Nobody answers a frame, so none of them ever waits for the one before.
//!
//! This is the only way one device can act on the other, so it's kept narrow. A frame can move the
//! pointer, press one of two buttons, scroll, or press one of two keys. There's no frame for a
//! letter. That's a limit on what's said here, and not on what can be reached with it: a pointer
//! can do whatever a mouse can, also click the keys of a keyboard that's on the screen.
//!
//! What has to be certain is the end. A button that's held down on the computer stays down until
//! someone lets go, and the phone may be gone by then. So the computer gets a `Remote`, and
//! `Remote::next` returns `None` on every way out, whatever went wrong.

use std::collections::VecDeque;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError, mpsc};
use std::time::Duration;

use quinn::{RecvStream, SendStream};
use tokio::sync::{Notify, oneshot};
use tokio::time::{Instant, sleep, timeout, timeout_at};

use super::link::LinkEvent;
use super::number::Visits;
use super::protocol::{self, About, Outgoing};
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
/// The furthest that one movement goes, in points. No screen is this big.
const MAX_DISTANCE: f32 = 10_000.;

/// Frames carry sixteenths of a point, so slow movements stay smooth.
const STEPS: f32 = 16.;
const FRAME: usize = 5;

/// Something the person did on the phone.
#[derive(Clone, Copy, Debug, PartialEq)]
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
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RemoteButton {
    Left,
    Right,
}

/// What slides need. There's no frame for any other key.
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
    Answered { answer: RemoteAnswer },
}

/// What the phone hears after it asked to use the remote.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RemoteAnswer {
    /// It's allowed, so open it.
    Yes,
    No,
    /// Nobody answered in time. It's fine to ask again.
    NoAnswer,
    /// The computer has an older version, which doesn't know the question.
    TooOld,
    /// The computer isn't connected, or the connection was lost meanwhile.
    Away,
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

/// Left, right, next and back.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
struct Held([bool; 4]);

impl Held {
    fn is_any(self) -> bool {
        self.0.contains(&true)
    }

    /// False if it's like that already, which happens when messages are repeated.
    fn change(&mut self, input: RemoteInput) -> bool {
        let (index, is_down) = match input {
            RemoteInput::Button { button, is_down } => (button as usize, is_down),
            RemoteInput::Key { key, is_down } => (2 + key as usize, is_down),
            RemoteInput::Move { .. } | RemoteInput::Scroll { .. } => return true,
        };
        std::mem::replace(&mut self.0[index], is_down) != is_down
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
    }

    /// Movements in a row become one, so a slow reader gets one big step and not a thousand small
    /// ones. False if there's too much that can't be added up.
    fn add(&mut self, input: RemoteInput) -> bool {
        use RemoteInput::{Move, Scroll};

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
            (_, input) if !self.held.change(input) => {}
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

/// A phone that waits for a yes or no: to control this computer, or to be allowed that.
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

    /// Says yes to the question, without starting anything.
    pub async fn allow(mut self) {
        let _ = protocol::write_answer(&mut self.to, true).await;
        self.to.finish().await;
    }

    /// Waits for the person at the computer, and passes on what they say. It's also done when the
    /// phone gives up, or `answer` is dropped, and then the phone doesn't hear a yes or no.
    pub async fn wait(mut self, answer: oneshot::Receiver<bool>) {
        let answer = tokio::select! {
            answer = answer => answer.ok(),
            _ = self.from.received_reset() => None,
            () = sleep(QUESTION_LASTS) => None,
        };
        match answer {
            Some(true) => self.allow().await,
            Some(false) => self.refuse().await,
            None => {}
        }
    }

    /// Says yes. The future does the work, and is done when the remote is over.
    pub fn accept(mut self) -> (Remote, Running, impl Future<Output = ()>) {
        let shared = Arc::<Shared>::default();
        let feed = Feed(shared.clone());
        let work = async move {
            let left = feed.0.clone();
            let is_done = tokio::select! {
                result = self.listen(&feed) => result.is_ok(),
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
    async fn listen(&mut self, feed: &Feed) -> Result<()> {
        protocol::write_answer(&mut self.to, true).await?;
        let mut pace = Pace::new(Instant::now());
        loop {
            let mut frame = [0; FRAME];
            let read = self.from.read_exact(&mut frame);
            let read = if feed.is_holding() {
                timeout(HOLD_PATIENCE, read)
                    .await
                    .map_err(|_| Error::NoAnswer)?
            } else {
                read.await
            };
            // An end between two frames is how the phone says that it's done.
            if let Err(quinn::ReadExactError::FinishedEarly(0)) = read {
                return Ok(());
            }
            read?;

            let input = read_frame(frame).ok_or(Error::BadMessage)?;
            if !pace.allows(input, Instant::now()) || !feed.add(input) {
                return Err(Error::BadMessage);
            }
        }
    }
}

/// Counts frames, one second at a time.
struct Pace {
    since: Instant,
    frames: u32,
    presses: u32,
}

impl Pace {
    fn new(since: Instant) -> Self {
        Self {
            since,
            frames: 0,
            presses: 0,
        }
    }

    /// False when it's more than a person can do.
    fn allows(&mut self, input: RemoteInput, now: Instant) -> bool {
        if now - self.since >= Duration::from_secs(1) {
            *self = Self::new(now);
        }
        self.frames += 1;
        if let RemoteInput::Button { .. } | RemoteInput::Key { .. } = input {
            self.presses += 1;
        }
        self.frames <= MAX_FRAMES && self.presses <= MAX_PRESSES
    }
}

// ---- The phone's side

/// What the person does on the phone, on its way to the computer. It goes around the link's own
/// queue, so a movement never waits for anything else the link has to do.
#[derive(Default)]
pub(super) struct Outbox {
    state: Mutex<Out>,
    changed: Notify,
}

struct Out {
    waiting: Waiting,
    /// When the app last said anything.
    heard_app: Instant,
    /// The computer said yes.
    is_open: bool,
    /// The person closed it, or there was more than fits.
    is_closing: bool,
}

impl Default for Out {
    fn default() -> Self {
        Self {
            waiting: Waiting::default(),
            heard_app: Instant::now(),
            is_open: false,
            is_closing: false,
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
        if state.is_open && !state.is_closing {
            state.is_closing = !state.waiting.add(input);
            self.changed.notify_one();
        }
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
        lock(&self.state).is_open = false;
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
                writer.write(*input, &mut frames);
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

// ---- Asking if it's allowed

/// How long the phone waits for the person at the computer.
pub(super) const ANSWER_PATIENCE: Duration = Duration::from_secs(2 * 60);
/// The computer takes the question away after this long, whatever the phone does.
const QUESTION_LASTS: Duration = Duration::from_secs(150);
/// After a no, asking again is answered with that same no for this long.
const NO_LASTS: Duration = Duration::from_secs(30);
/// Questions that a phone can bring up in how much time, when it takes them back itself.
const MAX_QUESTIONS: usize = 6;
const QUESTIONS_PER: Duration = Duration::from_secs(60);

/// The phone's side: asks, and waits for as long as a person needs.
pub(super) async fn ask_permission(connection: &Connection, patience: Duration) -> RemoteAnswer {
    let ask = async {
        let (to, mut from) = connection.0.open_bi().await?;
        // Giving up resets the stream, which takes the question away on the computer.
        let mut to = Outgoing::new(to);
        protocol::write_about(&mut to, About::RemoteAsk).await?;
        let is_yes = protocol::read_answer(&mut from).await?;
        to.finish().await;
        Ok(is_yes)
    };
    match timeout(patience, ask).await {
        Ok(Ok(true)) => RemoteAnswer::Yes,
        Ok(Ok(false)) => RemoteAnswer::No,
        // An older version lets go of a stream it doesn't know, without a word.
        Ok(Err(Error::BadMessage)) => RemoteAnswer::TooOld,
        Ok(Err(Error::Cancelled)) | Err(_) => RemoteAnswer::NoAnswer,
        Ok(Err(_)) => RemoteAnswer::Away,
    }
}

/// When the person at the computer may be asked, so that a phone can't keep asking.
pub(super) struct Quiet {
    refused: Option<Instant>,
    asked: Visits,
}

impl Default for Quiet {
    fn default() -> Self {
        Self {
            refused: None,
            asked: Visits::new(MAX_QUESTIONS, QUESTIONS_PER),
        }
    }
}

impl Quiet {
    /// If it's true, that counts as asking.
    pub fn may_ask(&mut self, now: Instant) -> bool {
        let is_fresh = |refused| now.saturating_duration_since(refused) < NO_LASTS;
        let may_ask = !self.refused.is_some_and(is_fresh) && self.asked.pause().is_none();
        if may_ask {
            self.asked.count();
        }
        may_ask
    }

    pub fn refused(&mut self) {
        self.refused = Some(Instant::now());
    }
}

// ---- Frames: what it is (1 byte), then two numbers (2 bytes each)

/// Turns inputs into frames. A movement hardly ever ends on a whole step, so what's left over goes
/// with the next one.
#[derive(Default)]
struct Writer {
    moved: (f32, f32),
    scrolled: (f32, f32),
}

impl Writer {
    fn write(&mut self, input: RemoteInput, frames: &mut Vec<u8>) {
        let (kind, rest, (dx, dy)) = match input {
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
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::super::node::tests::pair;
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
        for input in inputs {
            let mut frames = Vec::new();
            Writer::default().write(input, &mut frames);
            assert_eq!(read_frame(frames.try_into().unwrap()), Some(input));
        }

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
        ] {
            assert_eq!(read_frame(write_frame(kind, a, b)), None, "{kind} {a} {b}");
        }
    }

    #[test]
    fn small_and_huge_movements_get_there() {
        let total = |inputs: &[RemoteInput]| {
            let (mut writer, mut frames) = (Writer::default(), Vec::new());
            for input in inputs {
                writer.write(*input, &mut frames);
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
        assert_eq!(total(&[move_by(0.015625, 0.); 64]), (1., 0.));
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

    #[tokio::test]
    async fn a_question_that_nobody_answers_goes_away() {
        let (_a, _b, to_b, to_a) = pair().await;
        let computer = async {
            let (to, mut from) = to_a.0.accept_bi().await.unwrap();
            let about = protocol::read_about(&mut from).await.unwrap();
            assert_eq!(about, About::RemoteAsk);
            let (_answer, answered) = oneshot::channel();
            // It hears that the phone gave up, long before its own time is over.
            Ask::new(to, from).wait(answered).await;
        };
        let both = async { tokio::join!(ask_permission(&to_b, SEND_EVERY * 40), computer) };
        let (answer, ()) = timeout(PATIENCE, both).await.unwrap();
        assert_eq!(answer, RemoteAnswer::NoAnswer);
    }

    #[test]
    fn asking_again_and_again_is_limited() {
        let (mut quiet, now) = (Quiet::default(), Instant::now());
        assert!(quiet.may_ask(now));
        quiet.refused();
        assert!(!quiet.may_ask(now + Duration::from_secs(29)));
        assert!(quiet.may_ask(now + Duration::from_secs(31)));
        // Without a no, because the phone took them all back.
        let mut quiet = Quiet::default();
        let asked = (0..100).filter(|_| quiet.may_ask(now)).count();
        assert_eq!(asked, MAX_QUESTIONS);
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
                assert!((0..most).all(|_| pace.allows(input, now)));
            }
            assert!(!pace.allows(input, start + Duration::from_millis(2999)));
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
        let fitted = presses.take_while(|input| waiting.add(*input)).count();
        assert_eq!(fitted + expected.len(), MAX_WAITING);
    }
}
