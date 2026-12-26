//! What the engine tells the app, in words that both Rust and Kotlin understand.

use std::fmt;

use syncbridge_core::net::{
    self, AskEvent, Device, Error, Event, Found, LinkEvent, Paired, RemoteEvent, RemoteRefusal,
    Session,
};

use crate::{By, Engine, Shown, State};

/// A computer nearby, or the one this phone belongs to.
#[derive(uniffi::Record, Clone, Debug, PartialEq, Eq)]
pub struct Computer {
    /// Its fingerprint, as text.
    pub id: String,
    pub name: String,
    pub is_mac: bool,
}

impl Computer {
    pub(crate) fn of(device: &Device) -> Self {
        Self {
            id: device.fingerprint.to_string(),
            name: device.name.clone(),
            is_mac: device.model == "Mac",
        }
    }

    pub(crate) fn found(found: &Found) -> Self {
        Self {
            id: found.fingerprint.to_string(),
            name: found.name.clone(),
            is_mac: found.model == "Mac",
        }
    }
}

#[derive(uniffi::Enum, Clone, Debug, PartialEq, Eq)]
pub enum EngineEvent {
    /// Ask if the computer shows the same number. Reply with `Engine::answer_number`, and
    /// say which number it was. This can
    /// also come by itself while the app is looking: then a computer found this phone, and asks.
    Number {
        number: String,
        /// What the computer calls itself.
        name: String,
    },
    /// Both trust each other from now on, and the engine starts connecting.
    Paired { computer: Computer },
    /// Whoever started it. The phone can still be found, as long as the app is looking.
    PairingFailed {
        why: Problem,
        /// In English, for the log and for problems that have no words of their own.
        reason: String,
    },

    /// The computer is connected.
    Here,
    /// The connection is gone. The engine keeps trying, and nothing can be sent until `Here`.
    Away,
    /// Someone disconnected this phone, on the computer. It follows `Away`. The engine has stopped
    /// connecting. Call `Engine::disconnect` to forget the computer here too.
    Forgotten,
    /// The computer wants to send this. Reply with `Engine::accept` or `Engine::decline`, or with
    /// `Engine::accept_folder` when it's a folder.
    Offered {
        id: i64,
        name: String,
        /// For a folder, all its files together.
        size: u64,
        /// How many files, when it's a folder.
        files: Option<u32>,
    },
    /// How far a file is, in either direction.
    Progress { id: i64, bytes: u64, size: u64 },
    /// A file from the computer is complete.
    Saved { id: i64 },
    /// The computer has the file.
    Sent { id: i64 },
    /// The computer copied this text, and offers it for pasting here.
    Clip { text: String },
    /// The computer said this about itself, for the Home screen. It says so again now and then,
    /// with newer numbers. Each one is `None` when the computer couldn't find it out.
    Details {
        /// Like "macOS 27.3".
        os: Option<String>,
        /// Like "MacBook Air".
        model: Option<String>,
        /// Like "Apple M3".
        chip: Option<String>,
        /// In bytes. Both are there, or neither.
        memory_used: Option<u64>,
        memory_all: Option<u64>,
        /// In bytes. Both are there, or neither.
        disk_free: Option<u64>,
        disk_all: Option<u64>,
        /// From 0 to 100. Not every computer has one.
        battery: Option<u8>,
        is_charging: bool,
        /// Seconds since the computer started.
        uptime: Option<u64>,
        /// Of SyncBridge on the computer.
        version: Option<String>,
        /// Whether the computer lets this phone be its remote right now. It says so again as soon
        /// as that changes. `None` from an older one.
        allows_remote: Option<bool>,
        /// Whether the computer can type what this phone sends in the remote. `None` from an older
        /// one, which can't. The keyboard is only offered when this is true.
        takes_text: Option<bool>,
    },
    /// The computer has the text that was sent with `Engine::send_clip`.
    ClipSent { id: i64 },
    /// It doesn't have it.
    ClipFailed { id: i64, reason: String },
    /// One file didn't make it.
    Failed { id: i64, reason: String },
    /// The computer said yes to the remote. What the person does from now on arrives there.
    RemoteOpened,
    /// The remote didn't open.
    RemoteRefused { why: RemoteProblem },
    /// The remote was open and isn't any more. `by_computer` is true when it was ended over there,
    /// and false when it was closed here or the connection was lost.
    RemoteClosed { by_computer: bool },
    /// What became of `Engine::ask_remote`.
    RemoteAnswered {
        answer: RemoteAnswer,
        /// In seconds: asking again before that gets the same no, and nobody there is asked. 0
        /// when it can work right away.
        wait: u32,
    },
    /// The computer's person would like this phone's notifications there. Ask the one who's here,
    /// and reply with `Engine::answer_alerts`. There's only one question at a time.
    AlertsAsked,
    /// Nobody waits for that answer any more, so take the question away.
    AlertsAskOver,
    /// The engine gave up connecting. `Engine::wake` starts again.
    Stopped { reason: String },
}

/// Why pairing didn't work, so the app can say it in its own words and language.
#[derive(uniffi::Enum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Problem {
    /// The computer said no, or the numbers were different.
    Declined,
    /// The computer took too long to answer.
    NoAnswer,
    /// The code was already used, is too old, or isn't one of ours.
    BadCode,
    /// The computer couldn't be reached at all.
    Unreachable,
    Other,
}

/// What the person at the computer said about the remote.
#[derive(uniffi::Enum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum RemoteAnswer {
    /// It's allowed. Call `Engine::open_remote`.
    Yes,
    /// They said no.
    No,
    /// Nobody answered in time. It's fine to ask again.
    NoAnswer,
    /// SyncBridge on the computer is too old for the question.
    TooOld,
    /// The computer isn't connected, or the connection was lost before there was an answer.
    Away,
}

impl From<net::RemoteAnswer> for RemoteAnswer {
    fn from(answer: net::RemoteAnswer) -> Self {
        match answer {
            net::RemoteAnswer::Yes => Self::Yes,
            net::RemoteAnswer::No => Self::No,
            net::RemoteAnswer::NoAnswer => Self::NoAnswer,
            net::RemoteAnswer::TooOld => Self::TooOld,
            net::RemoteAnswer::Away => Self::Away,
        }
    }
}

/// Why the remote didn't open.
#[derive(uniffi::Enum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum RemoteProblem {
    /// The person at the computer hasn't allowed it, or stopped it. See `Engine::ask_remote`.
    NotAllowed,
    /// SyncBridge on the computer is too old for it.
    TooOld,
    /// The computer isn't connected, or didn't answer.
    Away,
}

#[derive(uniffi::Enum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum RemoteButton {
    Left,
    Right,
}

/// What slides need. There's no way to send any other key.
#[derive(uniffi::Enum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum RemoteKey {
    Next,
    Back,
}

/// The keys of a phone's keyboard that don't make text. There's no Cmd, Ctrl or shortcut.
#[derive(uniffi::Enum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum TypingKey {
    Enter,
    Backspace,
}

impl From<TypingKey> for net::TypingKey {
    fn from(key: TypingKey) -> Self {
        match key {
            TypingKey::Enter => Self::Enter,
            TypingKey::Backspace => Self::Backspace,
        }
    }
}

impl From<RemoteButton> for net::RemoteButton {
    fn from(button: RemoteButton) -> Self {
        match button {
            RemoteButton::Left => Self::Left,
            RemoteButton::Right => Self::Right,
        }
    }
}

impl From<RemoteKey> for net::RemoteKey {
    fn from(key: RemoteKey) -> Self {
        match key {
            RemoteKey::Next => Self::Next,
            RemoteKey::Back => Self::Back,
        }
    }
}

impl EngineEvent {
    pub(crate) fn pairing_failed(error: &Error) -> Self {
        Self::PairingFailed {
            why: Problem::of(error),
            reason: error.to_string(),
        }
    }
}

impl Problem {
    pub(crate) fn of(error: &Error) -> Self {
        match error {
            Error::Declined => Self::Declined,
            Error::NoAnswer => Self::NoAnswer,
            Error::BadCode | Error::CodeExpired => Self::BadCode,
            Error::Connection(_) | Error::Away => Self::Unreachable,
            _ => Self::Other,
        }
    }
}

/// Something couldn't even be started.
#[derive(uniffi::Error, Debug)]
pub enum EngineError {
    Failed { reason: String },
}

impl EngineError {
    pub(crate) fn new(reason: impl fmt::Display) -> Self {
        Self::Failed {
            reason: reason.to_string(),
        }
    }
}

impl fmt::Display for EngineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self::Failed { reason } = self;
        write!(f, "{reason}")
    }
}

impl std::error::Error for EngineError {}

impl From<std::io::Error> for EngineError {
    fn from(error: std::io::Error) -> Self {
        Self::new(error)
    }
}

impl Engine {
    pub(crate) fn pairing_events(&self, state: &mut State, events: &mut Vec<EngineEvent>) {
        let news: Vec<Event> = state.pairing.iter().flat_map(Session::events).collect();
        for event in news {
            match event {
                Event::Number { number, name } => {
                    state.number = Some(Shown {
                        number: number.clone(),
                        by: By::Us,
                    });
                    events.push(EngineEvent::Number { number, name });
                }
                Event::Paired(computer) => events.push(self.keep_or_fail(state, computer)),
                Event::Failed(error) => {
                    state.pairing = None;
                    state.number = None;
                    events.push(EngineEvent::pairing_failed(&error));
                }
                Event::Waiting | Event::Code(_) => {}
            }
        }

        // After a pairing that was started here, this is gone already, and has no events.
        let news: Vec<Event> = state.findable.iter().flat_map(Session::events).collect();
        for event in news {
            match event {
                Event::Number { number, name } => {
                    if state.pairing.is_none() {
                        state.number = Some(Shown {
                            number: number.clone(),
                            by: By::Them { said_yes: false },
                        });
                        events.push(EngineEvent::Number { number, name });
                    } else if let Some(findable) = &state.findable {
                        // Busy with a pairing that was started here. Two numbers at once would
                        // only confuse people.
                        findable.answer(false);
                    }
                }
                Event::Paired(computer) => {
                    events.push(self.keep_or_fail(state, computer));
                    return;
                }
                // That computer left or said no. The session goes on, for the next one.
                Event::Failed(error) if state.take_number_if(|by| by != By::Us) => {
                    events.push(EngineEvent::pairing_failed(&error));
                }
                // It was turned away here, so nobody is waiting to hear about it.
                Event::Failed(_) | Event::Waiting | Event::Code(_) => {}
            }
        }
    }

    /// Pairing worked, whoever started it. That ends every other way to pair.
    pub(crate) fn keep_or_fail(&self, state: &mut State, computer: Device) -> EngineEvent {
        // Before the list is saved, because these sessions write to it too. And before the link
        // starts, because it answers questions on the same port.
        state.pairing = None;
        state.search = None;
        state.number = None;
        state.findable = None;
        match self.keep(state, computer) {
            Ok(computer) => EngineEvent::Paired { computer },
            Err(error) => EngineEvent::PairingFailed {
                why: Problem::Other,
                reason: error.to_string(),
            },
        }
    }

    /// A phone belongs to one computer, so this one replaces any other.
    fn keep(&self, state: &mut State, computer: Device) -> std::io::Result<Computer> {
        self.paired()?.replace(Some(computer.clone()))?;
        state.link = None;
        state.end_question();
        state.is_forgotten = false;
        state.alerts_on = None;
        state.computer = Some(computer);
        self.start_link(state)?;
        Ok(state.computer.as_ref().map(Computer::of).expect("just set"))
    }

    pub(crate) fn link_events(&self, state: &mut State, events: &mut Vec<EngineEvent>) {
        let Some(link) = &state.link else { return };
        let news: Vec<LinkEvent> = link.events().collect();
        for event in news {
            events.push(match event {
                LinkEvent::Here { address } => {
                    // It may have moved. Next time, the engine calls there first.
                    if let Some(computer) = &mut state.computer {
                        computer.address = address;
                        let saved = Paired::load(&self.list());
                        let _ =
                            saved.and_then(|mut list| list.moved(computer.fingerprint, address));
                    }
                    EngineEvent::Here
                }
                LinkEvent::Away => EngineEvent::Away,
                LinkEvent::Forgotten => {
                    state.link = None;
                    state.is_forgotten = true;
                    EngineEvent::Forgotten
                }
                LinkEvent::Offered {
                    id,
                    name,
                    size,
                    folder,
                } => EngineEvent::Offered {
                    id: id as i64,
                    name,
                    size,
                    files: folder,
                },
                LinkEvent::Progress {
                    id,
                    bytes_done,
                    size,
                } => EngineEvent::Progress {
                    id: id as i64,
                    bytes: bytes_done,
                    size,
                },
                LinkEvent::Saved { id, .. } => EngineEvent::Saved { id: id as i64 },
                LinkEvent::Sent { id } => EngineEvent::Sent { id: id as i64 },
                LinkEvent::Clip { text } => EngineEvent::Clip { text },
                // Only a phone sends these, and the computer isn't one.
                LinkEvent::Alert { .. } | LinkEvent::AlertGone { .. } => continue,
                LinkEvent::AlertsAsk(event) => match event {
                    AskEvent::Asked => {
                        state.alerts_asked = true;
                        EngineEvent::AlertsAsked
                    }
                    AskEvent::AskOver => {
                        state.alerts_asked = false;
                        EngineEvent::AlertsAskOver
                    }
                    // Only a computer asks about this.
                    AskEvent::Answered { .. } => continue,
                },
                LinkEvent::Remote(event) => match event {
                    RemoteEvent::Opened => EngineEvent::RemoteOpened,
                    RemoteEvent::Refused { why } => EngineEvent::RemoteRefused {
                        why: match why {
                            RemoteRefusal::NotAllowed => RemoteProblem::NotAllowed,
                            RemoteRefusal::TooOld => RemoteProblem::TooOld,
                            RemoteRefusal::Away => RemoteProblem::Away,
                        },
                    },
                    RemoteEvent::Closed { by_computer } => {
                        EngineEvent::RemoteClosed { by_computer }
                    }
                    RemoteEvent::Answered { answer, wait } => EngineEvent::RemoteAnswered {
                        answer: answer.into(),
                        wait: wait.as_secs().try_into().unwrap_or(u32::MAX),
                    },
                    // Only a computer can be controlled, or asked about it.
                    RemoteEvent::Started { .. }
                    | RemoteEvent::Ended
                    | RemoteEvent::Asked
                    | RemoteEvent::AskOver => continue,
                },
                LinkEvent::Details { details } => EngineEvent::Details {
                    os: details.os,
                    model: details.model,
                    chip: details.chip,
                    memory_used: details.memory.map(|(used, _)| used),
                    memory_all: details.memory.map(|(_, all)| all),
                    disk_free: details.disk.map(|(free, _)| free),
                    disk_all: details.disk.map(|(_, all)| all),
                    battery: details.battery.map(|(percent, _)| percent),
                    is_charging: details.battery.is_some_and(|(_, is_charging)| is_charging),
                    uptime: details.uptime,
                    version: details.version,
                    allows_remote: details.allows_remote,
                    takes_text: details.takes_text,
                },
                LinkEvent::ClipSent { id } => EngineEvent::ClipSent { id: id as i64 },
                LinkEvent::ClipFailed { id, error } => EngineEvent::ClipFailed {
                    id: id as i64,
                    reason: reason(&error),
                },
                LinkEvent::Failed { id, error } => EngineEvent::Failed {
                    id: id as i64,
                    reason: reason(&error),
                },
                LinkEvent::Stopped(error) => {
                    state.link = None;
                    EngineEvent::Stopped {
                        reason: reason(&error),
                    }
                }
            });
        }
    }
}

fn reason(error: &Error) -> String {
    error.to_string()
}
