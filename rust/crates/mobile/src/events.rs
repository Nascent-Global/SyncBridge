//! What the engine tells the app, in words that both Rust and Kotlin understand.

use std::fmt;

use syncbridge_core::net::{Device, Error, Event, Found, LinkEvent, Paired};

use crate::{Engine, State};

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
    /// Ask if the computer shows the same number. Reply with `Engine::answer_number`.
    Number { number: String },
    /// Both trust each other from now on, and the engine starts connecting.
    Paired { computer: Computer },
    PairingFailed {
        why: Problem,
        /// In English, for the log and for problems that have no words of their own.
        reason: String,
    },

    /// The computer is connected.
    Here,
    /// The connection is gone. The engine keeps trying, and nothing can be sent until `Here`.
    Away,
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
    },
    /// The computer has the text that was sent with `Engine::send_clip`.
    ClipSent { id: i64 },
    /// It doesn't have it.
    ClipFailed { id: i64, reason: String },
    /// One file didn't make it.
    Failed { id: i64, reason: String },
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
        let Some(pairing) = &state.pairing else {
            return;
        };
        let news: Vec<Event> = pairing.events().collect();
        for event in news {
            match event {
                Event::Number { number, .. } => events.push(EngineEvent::Number { number }),
                Event::Paired(computer) => {
                    state.pairing = None;
                    state.search = None;
                    events.push(match self.keep(state, computer) {
                        Ok(computer) => EngineEvent::Paired { computer },
                        Err(error) => EngineEvent::PairingFailed {
                            why: Problem::Other,
                            reason: error.to_string(),
                        },
                    });
                }
                Event::Failed(error) => {
                    state.pairing = None;
                    events.push(EngineEvent::PairingFailed {
                        why: Problem::of(&error),
                        reason: error.to_string(),
                    });
                }
                Event::Waiting | Event::Code(_) => {}
            }
        }
    }

    /// A phone belongs to one computer, so this one replaces any other.
    fn keep(&self, state: &mut State, computer: Device) -> std::io::Result<Computer> {
        self.paired()?.replace(Some(computer.clone()))?;
        state.link = None;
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
                LinkEvent::Alert { .. } => continue,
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
