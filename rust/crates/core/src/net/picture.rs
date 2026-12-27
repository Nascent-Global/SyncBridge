//! A picture that was copied on one device, sent so that the other can paste it.
//!
//! It's the clip of `clip.rs` again, with a picture where the text was: a PNG or a JPEG file, as
//! it is. Nothing here opens the file or looks inside. Only its first bytes are compared with how
//! those two kinds start, so that what arrives is at least called the right thing.
//!
//! A picture can be big, so two things differ from text. Its length is looked at before any of it
//! is read, and the device that receives can say no before it reads anything: see `Arriving`.
//!
//! Text clips are untouched by this. They have their own first byte, and an older version only
//! knows that one.

use quinn::{RecvStream, SendStream};

use super::protocol::{self, About, Outgoing};
use super::{Connection, Error, Result};

/// The biggest picture that fits on the clipboard: 5 MB. A screenshot fits, a film doesn't, and
/// what's bigger can go as a file.
pub const MAX_PICTURE: usize = 5 * 1024 * 1024;
/// How every PNG file starts.
const PNG: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
/// How every JPEG file starts.
const JPEG: [u8; 3] = [0xff, 0xd8, 0xff];
/// How many bytes are looked at. No picture is shorter.
const START: usize = PNG.len();

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PictureKind {
    Png,
    Jpeg,
}

/// Why something can't go onto the clipboard as a picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PictureProblem {
    /// It's more than 5 MB. Send it as a file.
    TooBig,
    /// It doesn't start like a PNG or a JPEG file.
    NotAPicture,
}

impl std::fmt::Display for PictureProblem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::TooBig => "That picture is too big for the clipboard. Send it as a file",
            Self::NotAPicture => "That isn't a PNG or JPEG picture",
        })
    }
}

impl std::error::Error for PictureProblem {}

/// A PNG or JPEG file of at most 5 MB, as bytes. Whether it's a picture that can be shown is for
/// whoever opens it to find out: only the first bytes were looked at.
#[derive(Clone, PartialEq, Eq)]
pub struct Picture {
    kind: PictureKind,
    bytes: Vec<u8>,
}

impl Picture {
    /// Refuses what's too big before anything is sent, and what isn't a picture.
    pub fn new(bytes: Vec<u8>) -> std::result::Result<Self, PictureProblem> {
        if bytes.len() > MAX_PICTURE {
            return Err(PictureProblem::TooBig);
        }
        let kind = kind_of(&bytes).ok_or(PictureProblem::NotAPicture)?;
        Ok(Self { kind, bytes })
    }

    pub fn kind(&self) -> PictureKind {
        self.kind
    }

    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    pub fn into_bytes(self) -> Vec<u8> {
        self.bytes
    }
}

/// Leaves out the picture, so it can't end up in a log by accident.
impl std::fmt::Debug for Picture {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}, {} bytes", self.kind, self.bytes.len())
    }
}

/// What kind of picture starts like this, if any. `None` too when it's shorter than what's
/// looked at.
fn kind_of(bytes: &[u8]) -> Option<PictureKind> {
    let start = bytes.get(..START)?;
    if start == PNG {
        Some(PictureKind::Png)
    } else if start.starts_with(&JPEG) {
        Some(PictureKind::Jpeg)
    } else {
        None
    }
}

impl Connection {
    /// Sends a copied picture, and waits until the other device says it has it.
    pub async fn send_picture(&self, picture: &Picture) -> Result<()> {
        let (to, mut from) = self.0.open_bi().await?;
        // Leaving early resets the stream, so the far side gives up too.
        let mut to = Outgoing::new(to);
        protocol::write_about(&mut to, About::Picture).await?;
        let length = picture.bytes.len() as u32;
        to.write_all(&length.to_be_bytes()).await?;
        to.write_all(&picture.bytes).await?;
        let has_it = protocol::read_answer(&mut from).await?;
        to.finish().await;
        if has_it { Ok(()) } else { Err(Error::Declined) }
    }
}

/// A picture that's on its way in. Nothing of it was read yet, and no memory was set aside.
pub(super) struct Arriving {
    to: Outgoing,
    from: RecvStream,
}

impl Arriving {
    pub fn new(to: SendStream, from: RecvStream) -> Self {
        let to = Outgoing::new(to);
        Self { to, from }
    }

    /// Says no without reading it: this device doesn't take pictures, or there were too many.
    pub async fn refuse(mut self) {
        if protocol::write_answer(&mut self.to, false).await.is_ok() {
            self.to.finish().await;
        }
    }

    /// Reads it, and says thanks.
    pub async fn read(mut self) -> Result<Picture> {
        let mut length = [0; 4];
        self.from.read_exact(&mut length).await?;
        let length = u32::from_be_bytes(length) as usize;
        // Checked before making room for it, so nobody can ask for 4 GB of memory.
        if !(START..=MAX_PICTURE).contains(&length) {
            return Err(Error::BadMessage);
        }
        // And how it starts is checked before making room for the rest.
        let mut start = [0; START];
        self.from.read_exact(&mut start).await?;
        let kind = kind_of(&start).ok_or(Error::BadMessage)?;
        let mut bytes = vec![0; length];
        bytes[..START].copy_from_slice(&start);
        self.from.read_exact(&mut bytes[START..]).await?;
        protocol::write_answer(&mut self.to, true).await?;
        self.to.finish().await;
        Ok(Picture { kind, bytes })
    }
}

#[cfg(test)]
pub(super) mod tests {
    use std::time::Duration;

    use super::super::node::tests::pair;
    use super::*;

    const QUICK: Duration = Duration::from_secs(5);

    /// Bytes that start like a PNG file, this many of them.
    pub fn png(length: usize) -> Vec<u8> {
        let mut bytes = PNG.to_vec();
        bytes.resize(length, 7);
        bytes
    }

    /// The same for a JPEG file.
    pub fn jpeg(length: usize) -> Vec<u8> {
        let mut bytes = JPEG.to_vec();
        bytes.resize(length, 7);
        bytes
    }

    async fn arriving(connection: &Connection) -> Arriving {
        let (to, mut from) = connection.0.accept_bi().await.unwrap();
        let about = protocol::read_about(&mut from).await.unwrap();
        assert_eq!(about, About::Picture);
        Arriving::new(to, from)
    }

    #[test]
    fn only_pictures_that_fit_are_pictures() {
        for (bytes, kind) in [
            (png(8), PictureKind::Png),
            (png(MAX_PICTURE), PictureKind::Png),
            (jpeg(8), PictureKind::Jpeg),
            (jpeg(300_000), PictureKind::Jpeg),
        ] {
            let picture = Picture::new(bytes.clone()).unwrap();
            assert_eq!(picture.kind(), kind);
            assert!(picture.bytes() == bytes);
            // What's in it doesn't show up where someone prints an event.
            let shown = format!("{picture:?}");
            assert_eq!(shown, format!("{kind:?}, {} bytes", bytes.len()));
        }
        // One byte more is too big, whatever it is. That's said before anything else is.
        let too_big = Picture::new(png(MAX_PICTURE + 1));
        assert_eq!(too_big, Err(PictureProblem::TooBig));
        let too_big = Picture::new(vec![0; MAX_PICTURE + 1]);
        assert_eq!(too_big, Err(PictureProblem::TooBig));
        // Nothing, too short to tell, a GIF, text, and a PNG that starts one byte late.
        let late = [&[0][..], &PNG].concat();
        for bytes in [
            Vec::new(),
            PNG[..7].to_vec(),
            JPEG.to_vec(),
            b"GIF89a, and more".to_vec(),
            b"<svg onload=''>".to_vec(),
            late,
        ] {
            assert_eq!(Picture::new(bytes), Err(PictureProblem::NotAPicture));
        }
    }

    #[tokio::test]
    async fn a_picture_arrives_as_it_was_copied() {
        let (_a, _b, to_b, to_a) = pair().await;
        for bytes in [png(8), jpeg(70_000), png(MAX_PICTURE)] {
            let picture = Picture::new(bytes).unwrap();
            let receiving = async { arriving(&to_a).await.read().await };
            let (sent, received) = tokio::join!(to_b.send_picture(&picture), receiving);
            sent.unwrap();
            assert!(received.unwrap() == picture);
        }
    }

    #[tokio::test]
    async fn a_device_can_say_no_before_it_reads_anything() {
        let (_a, _b, to_b, to_a) = pair().await;
        let picture = Picture::new(png(MAX_PICTURE)).unwrap();
        let refusing = async { arriving(&to_a).await.refuse().await };
        let (sent, ()) = tokio::join!(to_b.send_picture(&picture), refusing);
        // The no can arrive while the picture is still leaving, and then that stops halfway.
        assert!(
            matches!(sent, Err(Error::Declined | Error::Cancelled)),
            "{sent:?}"
        );
        assert!(to_b.0.close_reason().is_none());
    }

    #[tokio::test]
    async fn an_older_version_does_not_know_pictures() {
        let (_a, _b, to_b, to_a) = pair().await;
        let picture = Picture::new(jpeg(70_000)).unwrap();
        let older = async {
            let (to, mut from) = to_a.0.accept_bi().await.unwrap();
            let mut about = [0];
            from.read_exact(&mut about).await.unwrap();
            assert_eq!(about, [13]);
            // What it does with a number it doesn't know.
            drop((to, from));
        };
        let (sent, ()) = tokio::join!(to_b.send_picture(&picture), older);
        assert!(sent.is_err(), "{sent:?}");
        // Text still goes, as it always did.
        let receiving = async {
            let (to, mut from) = to_a.0.accept_bi().await.unwrap();
            let about = protocol::read_about(&mut from).await.unwrap();
            assert_eq!(about, About::Clip);
            super::super::clip::receive(to, from).await.unwrap()
        };
        let (sent, text) = tokio::join!(to_b.send_clip("Dinner at 7"), receiving);
        sent.unwrap();
        assert_eq!(text, "Dinner at 7");
    }

    #[tokio::test]
    async fn nonsense_is_refused_before_room_is_made_for_it() {
        let (_a, _b, to_b, to_a) = pair().await;
        let said = |length: u32, bytes: &[u8]| [&length.to_be_bytes()[..], bytes].concat();
        for (number, bytes) in [
            // Nothing, too short to tell, one byte too big, and as big as a length can say. None
            // of these is followed by that many bytes, and nobody waits for them.
            said(0, b""),
            said(7, &PNG[..7]),
            said(MAX_PICTURE as u32 + 1, &PNG),
            said(u32::MAX, &PNG),
            // Not a picture: a GIF, text, and a program.
            said(16, b"GIF89a, and more"),
            said(16, b"Dinner at seven."),
            said(16, b"#!/bin/sh\nrm -r "),
        ]
        .into_iter()
        .enumerate()
        {
            let (mut to, _from) = to_b.0.open_bi().await.unwrap();
            protocol::write_about(&mut to, About::Picture)
                .await
                .unwrap();
            to.write_all(&bytes).await.unwrap();
            let reading = async { arriving(&to_a).await.read().await };
            let read = tokio::time::timeout(QUICK, reading).await.unwrap();
            assert!(matches!(read, Err(Error::BadMessage)), "{number}");
        }

        // A picture that stops halfway isn't one either.
        let (mut to, _from) = to_b.0.open_bi().await.unwrap();
        protocol::write_about(&mut to, About::Picture)
            .await
            .unwrap();
        to.write_all(&said(70_000, &png(1000))).await.unwrap();
        to.finish().unwrap();
        let read = arriving(&to_a).await.read().await;
        assert!(matches!(read, Err(Error::BadMessage)), "{read:?}");
        assert!(to_b.0.close_reason().is_none());
    }

    #[tokio::test]
    async fn a_picture_is_lost_with_the_connection() {
        let (a, _b, to_b, to_a) = pair().await;
        // Only the start of it leaves before the device is gone.
        let (mut to, _from) = to_b.0.open_bi().await.unwrap();
        protocol::write_about(&mut to, About::Picture)
            .await
            .unwrap();
        let length = (MAX_PICTURE as u32).to_be_bytes();
        to.write_all(&[&length[..], &png(1000)].concat())
            .await
            .unwrap();
        let reading = async { arriving(&to_a).await.read().await };
        let leaving = async {
            tokio::time::sleep(Duration::from_millis(100)).await;
            a.close().await;
        };
        let (read, ()) = tokio::time::timeout(QUICK, async { tokio::join!(reading, leaving) })
            .await
            .unwrap();
        assert!(matches!(read, Err(Error::Connection(_))), "{read:?}");
    }
}
