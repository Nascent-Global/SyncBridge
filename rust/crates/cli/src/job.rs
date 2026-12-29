//! Pairing and transfers. One window plays the computer, and another plays the phone.

use std::collections::VecDeque;
use std::io::{self, Write};
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::PathBuf;
use std::process::{Command, Stdio};

use syncbridge_core::net::{
    Code, Event, Fingerprint, Found, Identity, Link, LinkEvent, Me, Paired, Save, Search, Session,
    Side, local_address,
};
use syncbridge_core::{folders, format, user};

const PAIRING_PORT: u16 = 48370;

/// Each role has its own identity and its own list of paired devices, so both can be tried on
/// the same computer.
#[derive(Clone, Copy)]
enum Role {
    Computer,
    Phone,
}

enum Work {
    Pairing(Session),
    /// Looking for a computer to pair with.
    Looking {
        search: Search,
        /// The one we're asking about.
        found: Option<Found>,
    },
    Linked(Linked),
}

/// Connected to the paired device, or trying to be.
struct Linked {
    link: Link,
    role: Role,
    other: Fingerprint,
    other_name: String,
    is_here: bool,
    /// Files waiting for a yes, oldest first: their ids, and the question to ask.
    offers: VecDeque<(u64, String)>,
}

pub struct Job {
    work: Work,
    pub status: String,
    /// A pairing code to show.
    pub code: Option<String>,
    /// A file, a number or a computer waiting for a yes or no.
    pub is_asking: bool,
    /// From 0 to 1.
    pub progress: Option<f64>,
    /// What happened, newest last.
    pub log: Vec<String>,
}

impl Job {
    pub fn show_code() -> io::Result<Self> {
        let role = Role::Computer;
        let session = Session::show_code(
            role.me()?,
            everywhere(PAIRING_PORT),
            local_address()?,
            role.file("paired")?,
        )?;
        Ok(Self::new(Work::Pairing(session), "Starting"))
    }

    pub fn use_code(typed: &str) -> io::Result<Self> {
        let role = Role::Phone;
        let code: Code = typed.parse().map_err(io::Error::other)?;
        let session = Session::use_code(role.me()?, code, role.file("paired")?)?;
        Ok(Self::new(Work::Pairing(session), "Pairing"))
    }

    pub fn be_found() -> io::Result<Self> {
        let role = Role::Phone;
        let list = role.file("paired")?;
        let session = Session::be_found(role.me()?, Side::Phone, everywhere(0), list)?;
        Ok(Self::new(Work::Pairing(session), "Starting"))
    }

    pub fn find_computer() -> io::Result<Self> {
        let search = Search::start(Side::Computer)?;
        Ok(Self::new(
            Work::Looking {
                search,
                found: None,
            },
            "Looking for a computer",
        ))
    }

    /// Stays connected to the desktop app, or to `link_as_computer` in another window.
    pub fn link_as_phone() -> io::Result<Self> {
        Self::link(Role::Phone, Side::Phone)
    }

    pub fn link_as_computer() -> io::Result<Self> {
        Self::link(Role::Computer, Side::Computer)
    }

    fn link(role: Role, side: Side) -> io::Result<Self> {
        let paired = role.paired()?;
        // The one paired most recently.
        let other = paired.devices().last();
        let other = other.ok_or(io::Error::other("Pair first"))?;
        let linked = Linked {
            link: Link::start(role.identity()?, side, other)?,
            role,
            other: other.fingerprint,
            other_name: other.name.clone(),
            is_here: false,
            offers: VecDeque::new(),
        };
        let status = format!("Calling {}", other.name);
        Ok(Self::new(Work::Linked(linked), &status))
    }

    fn new(work: Work, status: &str) -> Self {
        Self {
            work,
            status: status.into(),
            code: None,
            is_asking: false,
            progress: None,
            log: Vec::new(),
        }
    }

    /// Sends a file over a connection that's already there. Returns false if this job has none.
    pub fn send(&mut self, path: PathBuf) -> bool {
        let Work::Linked(linked) = &self.work else {
            return false;
        };
        self.log.push(format!("Offered {}", path.display()));
        linked.link.send(path);
        true
    }

    pub fn answer(&mut self, accept: bool) {
        self.is_asking = false;
        self.status = if accept { "Said yes" } else { "Said no" }.into();
        match &mut self.work {
            Work::Pairing(session) => session.answer(accept),
            Work::Looking { found, .. } => match found.take() {
                Some(found) if accept => self.ask(found),
                _ => {}
            },
            Work::Linked(linked) => {
                if let Some((id, _)) = linked.offers.pop_front() {
                    match linked.role.inbox() {
                        Ok(folder) if accept => linked.link.accept(id, Save::In(folder)),
                        Ok(_) => linked.link.decline(id),
                        Err(error) => {
                            linked.link.decline(id);
                            self.log.push(error.to_string());
                        }
                    }
                }
                self.show_link();
            }
        }
    }

    fn ask(&mut self, computer: Found) {
        let role = Role::Phone;
        let session = role
            .me()
            .and_then(|me| Session::ask(me, computer, role.file("paired")?));
        match session {
            Ok(session) => {
                self.work = Work::Pairing(session);
                self.status = "Pairing".into();
            }
            Err(error) => self.status = error.to_string(),
        }
    }

    pub fn copy_code(&mut self) {
        let Some(code) = &self.code else { return };
        self.status = match copy(code) {
            Ok(()) => "Copied. Paste it in the other window".into(),
            Err(error) => format!("Couldn't copy: {error}"),
        };
    }

    /// Catches up with what happened in the background.
    pub fn update(&mut self) {
        match &mut self.work {
            Work::Pairing(session) => {
                let events: Vec<_> = session.events().collect();
                for event in events {
                    self.pairing_event(event);
                }
            }
            Work::Looking { search, found } => {
                // Only the first one, until there's an answer.
                if found.is_none()
                    && let Some(computer) = search.devices().into_iter().next()
                {
                    self.is_asking = true;
                    self.status = format!("Found {}. Connect? Press Y or N", computer.name);
                    *found = Some(computer);
                }
            }
            Work::Linked(linked) => {
                let events: Vec<_> = linked.link.events().collect();
                for event in events {
                    self.link_event(event);
                }
            }
        }
    }

    fn pairing_event(&mut self, event: Event) {
        self.is_asking = false;
        self.code = None;
        match event {
            Event::Waiting => self.status = "Ready for the other device".into(),
            Event::Number { number, name } => {
                self.is_asking = true;
                self.status = format!("Does {name} show {number}? Press Y or N");
            }
            Event::Code(code) => {
                self.code = Some(code.to_string());
                self.status = "Press C to copy this code. It works once, for 5 minutes".into();
            }
            Event::PortTaken => {
                let taken = "Another program has the usual port, so this is on a free one";
                self.log.push(taken.into());
            }
            Event::Paired(device) => self.status = format!("Paired with {}", device.name),
            Event::Failed(error) => {
                self.status = "Stopped".into();
                self.log.push(error.to_string());
            }
        }
    }

    fn link_event(&mut self, event: LinkEvent) {
        let Work::Linked(linked) = &mut self.work else {
            return;
        };
        if let LinkEvent::Progress {
            bytes_done, size, ..
        } = event
        {
            self.progress = Some(bytes_done as f64 / size.max(1) as f64);
            return;
        }
        match event {
            LinkEvent::Here { address } => {
                linked.is_here = true;
                self.log.push(format!("Connected, at {address}"));
                if let Err(error) = linked.remember(address) {
                    self.log.push(error.to_string());
                }
            }
            LinkEvent::Away => {
                linked.is_here = false;
                self.log.push("Lost the connection. Calling again".into());
            }
            LinkEvent::Forgotten => {
                linked.is_here = false;
                linked.offers.clear();
                self.log
                    .push("The other device disconnected. Pair again".into());
            }
            LinkEvent::Offered {
                id,
                name,
                size,
                folder,
            } => {
                let what = match folder {
                    Some(files) => format!("the folder {name} with {files} files"),
                    None => name,
                };
                let question = format!("Accept {what}, {}? Press Y or N", format::size(size));
                linked.offers.push_back((id, question));
            }
            LinkEvent::Clip { text } => {
                self.log.push(format!("Copied on the other device: {text}"))
            }
            LinkEvent::ClipSent { .. } => self.log.push("The copied text arrived".into()),
            // Nothing here says that it takes pictures, opens addresses, closes notifications or
            // rings, so none of these come. If one did, what's in it stays out of the log.
            LinkEvent::ClipPicture { .. } => self.log.push("A copied picture arrived".into()),
            LinkEvent::Address(_) => self.log.push("About a web address".into()),
            LinkEvent::AlertClosed { .. } => {
                self.log
                    .push("A notification was closed on the computer".into());
            }
            LinkEvent::Ring(event) => self.log.push(format!("Ring: {event:?}")),
            LinkEvent::Alert { alert } => self.log.push(format!(
                "On the phone, from {}: {} {}",
                alert.app, alert.title, alert.text
            )),
            LinkEvent::AlertGone { key } => {
                self.log.push(format!("Gone from the phone: {key}"));
            }
            // It's never allowed here, so there's nothing to do.
            LinkEvent::Remote(event) => self.log.push(format!("Remote: {event:?}")),
            LinkEvent::AlertsAsk(event) => self.log.push(format!("Notifications: {event:?}")),
            LinkEvent::Details { details } => {
                self.log.push(format!("About the computer: {details:?}"))
            }
            LinkEvent::ClipFailed { error, .. } => self.log.push(format!("Text not sent: {error}")),
            LinkEvent::Sent { .. } => {
                self.progress = None;
                self.log.push("Sent".into());
            }
            LinkEvent::Saved { path, .. } => {
                self.progress = None;
                let path = path.unwrap_or_default();
                self.log.push(format!("Saved {}", path.display()));
            }
            LinkEvent::Failed { id, error } => {
                self.progress = None;
                linked.offers.retain(|(offer, _)| *offer != id);
                self.log.push(error.to_string());
            }
            LinkEvent::Stopped(error) => {
                linked.is_here = false;
                linked.offers.clear();
                self.log.push(format!("Gave up: {error}"));
            }
            LinkEvent::Progress { .. } => {}
        }
        self.show_link();
    }

    /// Shows the next question, or whether the other device is there.
    fn show_link(&mut self) {
        let Work::Linked(linked) = &self.work else {
            return;
        };
        let name = &linked.other_name;
        self.is_asking = !linked.offers.is_empty();
        self.status = match linked.offers.front() {
            Some((_, question)) => question.clone(),
            None if linked.is_here => {
                format!("Connected to {name}. Drag a file here and press Enter to send it")
            }
            None => format!("{name} is away"),
        };
    }
}

impl Linked {
    fn remember(&self, address: IpAddr) -> io::Result<()> {
        self.role.paired()?.moved(self.other, address)
    }
}

impl Role {
    fn file(self, name: &str) -> io::Result<PathBuf> {
        let role = match self {
            Role::Computer => "computer",
            Role::Phone => "phone",
        };
        Ok(folders::data()?.join("test-cli").join(role).join(name))
    }

    fn identity(self) -> io::Result<Identity> {
        Identity::load_or_create(&self.file("identity")?)
    }

    fn paired(self) -> io::Result<Paired> {
        Paired::load(&self.file("paired")?)
    }

    /// The phone's is next to the computer's, so it's clear who got what.
    fn inbox(self) -> io::Result<PathBuf> {
        Ok(match self {
            Role::Computer => folders::received()?,
            Role::Phone => folders::received()?.join("Test phone"),
        })
    }

    /// What the other device sees.
    fn me(self) -> io::Result<Me> {
        let (name, model) = match self {
            Role::Computer => (user::computer_name(), user::computer_model()),
            Role::Phone => ("Test phone".into(), "Pretend phone"),
        };
        Ok(Me {
            identity: self.identity()?,
            name,
            model: model.into(),
        })
    }
}

/// Reachable from other devices on the network, not just this one.
fn everywhere(port: u16) -> SocketAddr {
    (Ipv4Addr::UNSPECIFIED, port).into()
}

/// Copies with whichever clipboard command this computer has.
fn copy(text: &str) -> io::Result<()> {
    let mut last = io::Error::other("No clipboard command found");
    for command in ["pbcopy", "wl-copy", "xsel -ib"] {
        let mut parts = command.split(' ');
        let program = parts.next().unwrap_or_default();
        match Command::new(program)
            .args(parts)
            .stdin(Stdio::piped())
            .spawn()
        {
            Ok(mut running) => {
                if let Some(mut input) = running.stdin.take() {
                    input.write_all(text.as_bytes())?;
                }
                running.wait()?;
                return Ok(());
            }
            Err(error) => last = error,
        }
    }
    Err(last)
}

/// Terminals add quotes or backslashes when you drag a file in.
pub fn dragged_path(typed: &str) -> PathBuf {
    let typed = typed.trim();
    for quote in ['\'', '"'] {
        let inside = typed
            .strip_prefix(quote)
            .and_then(|rest| rest.strip_suffix(quote));
        if let Some(inside) = inside {
            return inside.into();
        }
    }
    let mut path = String::new();
    let mut letters = typed.chars();
    while let Some(letter) = letters.next() {
        path.extend(if letter == '\\' {
            letters.next()
        } else {
            Some(letter)
        });
    }
    path.into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn understands_dragged_files() {
        for typed in [
            "/a/my file.txt ",
            "'/a/my file.txt'",
            "\"/a/my file.txt\"",
            "/a/my\\ file.txt",
        ] {
            assert_eq!(
                dragged_path(typed),
                PathBuf::from("/a/my file.txt"),
                "{typed}"
            );
        }
        assert_eq!(
            dragged_path("/a/it\\'s\\\\.txt"),
            PathBuf::from("/a/it's\\.txt")
        );
    }
}
