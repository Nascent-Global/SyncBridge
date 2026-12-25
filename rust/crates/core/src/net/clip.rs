//! Text that was copied on one device, sent so that the other can paste it.

use quinn::{RecvStream, SendStream};

use super::protocol::{self, Outgoing};
use super::{Connection, Error, Result};

impl Connection {
    /// Sends copied text, and waits until the other device says it has it.
    pub async fn send_clip(&self, text: &str) -> Result<()> {
        if text.len() > protocol::MAX_CLIP {
            return Err(std::io::Error::other("That's too much text to send").into());
        }
        let (to, mut from) = self.0.open_bi().await?;
        // Leaving early resets the stream, so the far side gives up too.
        let mut to = Outgoing::new(to);
        protocol::write_clip(&mut to, text).await?;
        let has_it = protocol::read_answer(&mut from).await?;
        to.finish().await;
        if has_it { Ok(()) } else { Err(Error::Declined) }
    }
}

/// Reads what a stream about a clip carries, and says thanks.
pub(super) async fn receive(to: SendStream, mut from: RecvStream) -> Result<String> {
    let mut to = Outgoing::new(to);
    let text = protocol::read_clip(&mut from).await?;
    protocol::write_answer(&mut to, true).await?;
    to.finish().await;
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::super::node::tests::pair;
    use super::*;

    async fn next_clip(connection: &Connection) -> Result<String> {
        let (to, mut from) = connection.0.accept_bi().await?;
        assert_eq!(
            protocol::read_about(&mut from).await?,
            protocol::About::Clip
        );
        receive(to, from).await
    }

    #[tokio::test]
    async fn text_arrives_as_it_was_copied() {
        let (_a, _b, to_b, to_a) = pair().await;
        let long = "é".repeat(protocol::MAX_CLIP / 2);
        for text in ["Dinner at 7, Rua das Flores 12", " two\n lines \n", &long] {
            let (sent, received) = tokio::join!(to_b.send_clip(text), next_clip(&to_a));
            sent.unwrap();
            assert!(received.unwrap() == text);
        }

        // Nothing, and more than fits, don't even leave.
        assert!(matches!(to_b.send_clip("").await, Err(Error::BadMessage)));
        let too_long = "a".repeat(protocol::MAX_CLIP + 1);
        assert!(matches!(to_b.send_clip(&too_long).await, Err(Error::Io(_))));
    }

    #[tokio::test]
    async fn nonsense_is_refused() {
        let (_a, _b, to_b, to_a) = pair().await;
        // A length that's far too long, and text that isn't text.
        for bytes in [&[0xff, 0xff, 0xff, 0xff][..], &[0, 0, 0, 2, 0xc3, 0x28][..]] {
            let (mut to, _from) = to_b.0.open_bi().await.unwrap();
            protocol::write_about(&mut to, protocol::About::Clip)
                .await
                .unwrap();
            to.write_all(bytes).await.unwrap();
            let received = next_clip(&to_a).await;
            assert!(matches!(received, Err(Error::BadMessage)), "{received:?}");
        }
    }
}
