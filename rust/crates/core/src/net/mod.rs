//! Talking to other devices over QUIC.
//!
//! Every device has a certificate it made itself. Its fingerprint is how others recognise it, so
//! both sides must already trust each other's fingerprint before they can connect. Pairing is how
//! they get to know it. After that, a `Link` keeps them connected.

mod address;
mod alert;
mod background;
mod clip;
mod details;
mod error;
mod identity;
mod link;
mod nearby;
mod networks;
mod node;
mod number;
mod paired;
mod pairing;
mod picture;
mod protocol;
mod question;
mod receive;
mod remote;
mod ring;
mod send;
mod session;
mod text;
mod trust;

pub use address::{AddressEvent, MAX_ADDRESS, WebAddress, web_address};
pub use alert::{Alert, AlertKey};
pub use details::{Can, Details};
pub use error::{Error, Result};
pub use identity::{Fingerprint, Identity};
pub use link::{Link, LinkEvent, Save};
pub use nearby::{Found, Search};
pub use node::{Connection, Node, local_address};
pub use paired::{Device, Me, Paired};
pub use pairing::Code;
pub use picture::{MAX_PICTURE, Picture, PictureKind, PictureProblem};
pub use protocol::MAX_CLIP;
pub use question::{Answer, Answer as RemoteAnswer, AskEvent};
pub use remote::{
    MediaKey, Remote, RemoteButton, RemoteEvent, RemoteInput, RemoteKey, RemoteRefusal, RemoteText,
    TypingKey,
};
pub use ring::{RingEvent, RingRefusal};
pub use send::{FileToSend, FolderToSend};
pub use session::{CODE_LASTS, Event, Session};

/// What kind of device this is. Most things work both ways, but some need the two to differ.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Computer,
    Phone,
}

impl Side {
    pub fn other(self) -> Self {
        match self {
            Side::Computer => Side::Phone,
            Side::Phone => Side::Computer,
        }
    }

    /// Where this kind of device waits for the one it's paired with. They differ, so that both can
    /// run on one computer to try things out.
    pub fn port(self) -> u16 {
        match self {
            Side::Computer => 48371,
            Side::Phone => 48372,
        }
    }
}

/// Where a computer waits for a phone that wants to pair: one port for comparing a number, one for
/// a code. They're fixed, so that a firewall can be told to let them in. A phone takes any free
/// port, because nothing on a phone stands in the way.
///
/// Both are below 32768. From there on up, Linux hands out ports to any program that needs one
/// for a moment, and one of those could sit on ours by chance. The ports for questions and for
/// the link (48368 to 48372) are in that range. They stay where they are, because phones with an
/// older version ask for them by number.
pub const PAIRING_BY_NUMBER: u16 = 28373;
pub const PAIRING_BY_CODE: u16 = 28374;

/// Every UDP port a computer has to be reached on: questions, the link, and the two for pairing.
/// This is the whole list a firewall has to let in.
pub fn computer_ports() -> [u16; 4] {
    let computer = Side::Computer;
    [
        computer.question_port(),
        computer.port(),
        PAIRING_BY_NUMBER,
        PAIRING_BY_CODE,
    ]
}
