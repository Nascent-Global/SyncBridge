//! What both sides say.
//!
//! Two paired devices keep one connection open, the `Link`. Everything on it gets its own QUIC
//! stream, so nothing can hold up anything else. Either side can start one. The first byte says
//! what it's about:
//!
//! FILE, from whoever sends a file:
//! 1. Sender:   size (8 bytes), length of the name (2 bytes), name
//! 2. Receiver: YES or NO
//! 3. Sender:   the file, then its BLAKE3 checksum (32 bytes)
//! 4. Receiver: YES if it was saved, NO if not
//!
//! Either side can stop halfway by resetting the stream. The connection stays.
//!
//! FOLDER, from whoever sends a folder. It's one question and one answer for everything in it:
//! 1. Sender:   size of all its files together (8 bytes), how many files (4 bytes), its name
//! 2. Receiver: YES or NO
//! 3. Sender:   for each file: its path inside the folder, with "/" between the parts, its size
//!    (8 bytes), the file, then its BLAKE3 checksum (32 bytes)
//! 4. Receiver: YES if all of it was saved, NO if not
//!
//! The receiver keeps all of it or none of it.
//!
//! CLIP, from whoever copied some text that the other device should be able to paste:
//! 1. Sender:   length of the text (4 bytes), then the text
//! 2. Receiver: YES
//!
//! There's no question first. A clip is only shown on the other device, and goes onto its
//! clipboard when someone asks for that there.
//!
//! DETAILS, from either device, about itself:
//! 1. Sender:   length of the text (4 bytes), then a few lines of text (see `details.rs`)
//! 2. Receiver: YES
//!
//! ALERT, from the phone, when a notification shows up there:
//! 1. Phone:    length of the text (4 bytes), then the text (see `alert.rs`)
//! 2. Computer: YES
//!
//! ALERT GONE, from the phone, when that notification isn't there any more:
//! 1. Phone:    length of its key (2 bytes), then the key, the same as in ALERT
//! 2. Computer: YES
//!
//! An older computer doesn't know this one, and refuses it. Then the notification stays there.
//!
//! REMOTE, from the phone, while it's a trackpad or a slide remote for the computer:
//! 1. Phone:    nothing more
//! 2. Computer: YES or NO. It's NO unless someone switched the remote on there
//! 3. Phone:    frames of 5 bytes, for as long as it lasts (see `remote.rs`). Nobody answers them
//!
//! Either side ends it by ending the stream. An older computer refuses this one too.
//!
//! REMOTE ASK and ALERTS ASK, when one device's person would like the other's to allow something.
//! The phone asks for the remote, and the computer for the phone's notifications:
//! 1. Asker: nothing more
//! 2. Other: YES or NO, when the person there has answered, which can take a while. After a NO,
//!    how many seconds it lasts (2 bytes)
//!
//! The asker takes the question back by resetting the stream. See `question.rs`. An older version
//! refuses the ones it doesn't know.
//!
//! ADDRESS, when one device's person would like a web address to open on the other:
//! 1. Asker: length of the address (2 bytes), then the address (see `address.rs`)
//! 2. Other: YES or NO, when the person there has answered. After a NO, how many seconds it lasts
//!    (2 bytes), like the two questions above
//!
//! PICTURE, from whoever copied a picture that the other device should be able to paste:
//! 1. Sender:   length of the picture (4 bytes), then the picture, a PNG or a JPEG file
//! 2. Receiver: YES if it has it, NO if it doesn't want it (see `picture.rs`)
//!
//! ALERT CLOSE, from the computer, when its person closed a notification there:
//! 1. Computer: length of its key (2 bytes), then the key, the same as in ALERT
//! 2. Phone:    YES
//!
//! RING, from the computer, to make the phone ring so that it can be found:
//! 1. Computer: nothing more
//! 2. Phone:    YES, and it rings. Or NO, and how many seconds it lasts (2 bytes)
//! 3. Nobody says anything while it rings. Either side stops it by ending the stream, and the
//!    phone does so by itself after a minute (see `ring.rs`)
//!
//! An older version knows none of these four, and refuses them. Nobody sends it one anyway: each
//! device says in its details what it can do (see `details.rs`).
//!
//! PICKED, from the computer, always the first stream on a connection:
//! 1. Computer: nothing more. It means "let's use this connection from now on"
//! 2. Phone:    YES
//!
//! Both devices call each other, so there can be two connections for a moment. The computer
//! decides, so they never disagree: a call from the phone wins from its own call. The other
//! connection is closed once the files on it are done.
//!
//! PING, to find out if the other device is still there:
//! 1. Asker: nothing more
//! 2. Other: YES
//!
//! Pairing has its own steps, in `pairing.rs` and `number.rs`. Finding a device that moved happens
//! outside of a connection, in `nearby.rs`.

use std::ops::{Deref, DerefMut};

use quinn::{RecvStream, SendStream};

use super::{Error, Result};

pub(super) const CHUNK: usize = 64 * 1024;
pub(super) const MAX_TEXT: usize = 1024;
/// The most files in one folder. More than this isn't a folder someone meant to send. The sender
/// stops there, and the receiver refuses more, because it can't count on the sender.
pub(super) const MAX_FILES: u32 = 100_000;
/// The most text that fits in one clip. Whole chapters fit, a film doesn't.
pub const MAX_CLIP: usize = 1024 * 1024;
/// A notification is short, and a long one is cut off.
pub(super) const MAX_ALERT: usize = 4096;
/// What a computer says about itself is a few short lines.
const MAX_DETAILS: usize = 4096;

const YES: u8 = 1;
const NO: u8 = 0;

/// What a stream is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum About {
    File = 1,
    Picked = 2,
    Ping = 3,
    Folder = 4,
    Clip = 5,
    Details = 6,
    Alert = 7,
    AlertGone = 8,
    Remote = 9,
    RemoteAsk = 10,
    AlertsAsk = 11,
    Address = 12,
    Picture = 13,
    AlertClose = 14,
    Ring = 15,
}

pub(super) async fn write_about(stream: &mut SendStream, about: About) -> Result<()> {
    Ok(stream.write_all(&[about as u8]).await?)
}

pub(super) async fn read_about(stream: &mut RecvStream) -> Result<About> {
    let mut about = [0];
    stream.read_exact(&mut about).await?;
    let all = [
        About::File,
        About::Picked,
        About::Ping,
        About::Folder,
        About::Clip,
        About::Details,
        About::Alert,
        About::AlertGone,
        About::Remote,
        About::RemoteAsk,
        About::AlertsAsk,
        About::Address,
        About::Picture,
        About::AlertClose,
        About::Ring,
    ];
    all.into_iter()
        .find(|known| *known as u8 == about[0])
        .ok_or(Error::BadMessage)
}

/// Our half of a stream. Dropping it before `finish` tells the other side that we gave up. A plain
/// `SendStream` would end normally, as if there was nothing more to say.
pub(super) struct Outgoing {
    stream: SendStream,
    is_finished: bool,
}

impl Outgoing {
    pub fn new(stream: SendStream) -> Self {
        Self {
            stream,
            is_finished: false,
        }
    }

    /// Says that this was all, and waits until it has arrived.
    pub async fn finish(&mut self) {
        self.is_finished = true;
        let _ = self.stream.finish();
        let _ = self.stream.stopped().await;
    }
}

impl Deref for Outgoing {
    type Target = SendStream;

    fn deref(&self) -> &SendStream {
        &self.stream
    }
}

impl DerefMut for Outgoing {
    fn deref_mut(&mut self) -> &mut SendStream {
        &mut self.stream
    }
}

impl Drop for Outgoing {
    fn drop(&mut self) {
        if !self.is_finished {
            let _ = self.stream.reset(0u32.into());
        }
    }
}

pub(super) async fn write_offer(stream: &mut SendStream, name: &str, size: u64) -> Result<()> {
    write_about(stream, About::File).await?;
    stream.write_all(&size.to_be_bytes()).await?;
    write_text(stream, name).await
}

/// What comes after the first byte.
pub(super) async fn read_offer(stream: &mut RecvStream) -> Result<(String, u64)> {
    let size = read_size(stream).await?;
    Ok((read_text(stream).await?, size))
}

pub(super) async fn write_folder_offer(
    stream: &mut SendStream,
    name: &str,
    size: u64,
    files: u32,
) -> Result<()> {
    write_about(stream, About::Folder).await?;
    stream.write_all(&size.to_be_bytes()).await?;
    stream.write_all(&files.to_be_bytes()).await?;
    write_text(stream, name).await
}

/// What comes after the first byte: the name, the size of everything, and how many files.
pub(super) async fn read_folder_offer(stream: &mut RecvStream) -> Result<(String, u64, u32)> {
    let size = read_size(stream).await?;
    let mut files = [0; 4];
    stream.read_exact(&mut files).await?;
    Ok((read_text(stream).await?, size, u32::from_be_bytes(files)))
}

/// Before each file in a folder: where it goes inside the folder, and how big it is.
pub(super) async fn write_inside(stream: &mut SendStream, path: &str, size: u64) -> Result<()> {
    write_text(stream, path).await?;
    Ok(stream.write_all(&size.to_be_bytes()).await?)
}

pub(super) async fn read_inside(stream: &mut RecvStream) -> Result<(String, u64)> {
    let path = read_text(stream).await?;
    Ok((path, read_size(stream).await?))
}

async fn read_size(stream: &mut RecvStream) -> Result<u64> {
    let mut size = [0; 8];
    stream.read_exact(&mut size).await?;
    Ok(u64::from_be_bytes(size))
}

pub(super) async fn write_clip(stream: &mut SendStream, text: &str) -> Result<()> {
    if text.is_empty() || text.len() > MAX_CLIP {
        return Err(Error::BadMessage);
    }
    write_about(stream, About::Clip).await?;
    stream.write_all(&(text.len() as u32).to_be_bytes()).await?;
    Ok(stream.write_all(text.as_bytes()).await?)
}

/// What comes after the first byte.
pub(super) async fn read_clip(stream: &mut RecvStream) -> Result<String> {
    read_long_text(stream, MAX_CLIP).await
}

/// What a computer says about itself: the same shape as a clip, but short.
pub(super) async fn write_details(stream: &mut SendStream, text: &str) -> Result<()> {
    if text.is_empty() || text.len() > MAX_DETAILS {
        return Err(Error::BadMessage);
    }
    write_about(stream, About::Details).await?;
    stream.write_all(&(text.len() as u32).to_be_bytes()).await?;
    Ok(stream.write_all(text.as_bytes()).await?)
}

/// What comes after the first byte.
pub(super) async fn read_details(stream: &mut RecvStream) -> Result<String> {
    read_long_text(stream, MAX_DETAILS).await
}

/// A notification from the phone: the same shape as a clip, but short.
pub(super) async fn write_alert(stream: &mut SendStream, text: &str) -> Result<()> {
    if text.is_empty() || text.len() > MAX_ALERT {
        return Err(Error::BadMessage);
    }
    write_about(stream, About::Alert).await?;
    stream.write_all(&(text.len() as u32).to_be_bytes()).await?;
    Ok(stream.write_all(text.as_bytes()).await?)
}

/// What comes after the first byte.
pub(super) async fn read_alert(stream: &mut RecvStream) -> Result<String> {
    read_long_text(stream, MAX_ALERT).await
}

/// Which notification is gone: only its key, which is short.
pub(super) async fn write_alert_gone(stream: &mut SendStream, key: &str) -> Result<()> {
    write_about(stream, About::AlertGone).await?;
    write_text(stream, key).await
}

/// Which notification was closed on the computer: the same shape as the one that's gone.
pub(super) async fn write_alert_close(stream: &mut SendStream, key: &str) -> Result<()> {
    write_about(stream, About::AlertClose).await?;
    write_text(stream, key).await
}

/// Text that can be long: its length (4 bytes), then the text.
async fn read_long_text(stream: &mut RecvStream, most: usize) -> Result<String> {
    let mut length = [0; 4];
    stream.read_exact(&mut length).await?;
    let length = u32::from_be_bytes(length) as usize;
    // Checked before making room for it, so nobody can ask for 4 GB of memory.
    if length == 0 || length > most {
        return Err(Error::BadMessage);
    }
    let mut text = vec![0; length];
    stream.read_exact(&mut text).await?;
    String::from_utf8(text).map_err(|_| Error::BadMessage)
}

/// Short text, like a name: its length (2 bytes), then the text.
pub(super) async fn write_text(stream: &mut SendStream, text: &str) -> Result<()> {
    if text.is_empty() || text.len() > MAX_TEXT {
        return Err(Error::BadMessage);
    }
    stream.write_all(&(text.len() as u16).to_be_bytes()).await?;
    Ok(stream.write_all(text.as_bytes()).await?)
}

pub(super) async fn read_text(stream: &mut RecvStream) -> Result<String> {
    let mut length = [0; 2];
    stream.read_exact(&mut length).await?;
    let length = u16::from_be_bytes(length) as usize;
    if length == 0 || length > MAX_TEXT {
        return Err(Error::BadMessage);
    }
    let mut text = vec![0; length];
    stream.read_exact(&mut text).await?;
    String::from_utf8(text).map_err(|_| Error::BadMessage)
}

/// A random value, or the hash of one.
pub(super) async fn read_random(stream: &mut RecvStream) -> Result<[u8; 32]> {
    let mut value = [0; 32];
    stream.read_exact(&mut value).await?;
    Ok(value)
}

pub(super) async fn write_answer(stream: &mut SendStream, yes: bool) -> Result<()> {
    Ok(stream.write_all(&[if yes { YES } else { NO }]).await?)
}

pub(super) async fn read_answer(stream: &mut RecvStream) -> Result<bool> {
    let mut byte = [0];
    stream.read_exact(&mut byte).await?;
    answer(byte[0]).ok_or(Error::BadMessage)
}

/// Yes or no, or `None` when it's neither.
pub(super) fn answer(byte: u8) -> Option<bool> {
    match byte {
        YES => Some(true),
        NO => Some(false),
        _ => None,
    }
}
