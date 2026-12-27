//! A notification that showed up on the phone, sent so that the computer can show it too.
//!
//! It travels as text: three lines that say which one it is, which app it's from and its title,
//! and then whatever it says, which can have lines of its own.

use quinn::{RecvStream, SendStream};

use super::protocol::{self, Outgoing};
use super::{Connection, Error, Result};

/// The longest a key, an app's name or a title can be.
const MAX_LINE: usize = 200;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Alert {
    /// The same for a notification and what replaces it later, like a chat that gets another
    /// message. It means nothing to the computer otherwise.
    pub key: String,
    /// The app's name, as the phone shows it.
    pub app: String,
    /// Often who it's from. Can be empty.
    pub title: String,
    /// What it says. Can be empty, but not along with the title.
    pub text: String,
}

impl Alert {
    fn write(&self) -> String {
        let (key, app, title) = (line(&self.key), line(&self.app), line(&self.title));
        let mut text = format!("{key}\n{app}\n{title}\n{}", self.text.trim());
        // Cut at a letter, and never in the middle of one.
        let mut end = text.len().min(protocol::MAX_ALERT);
        while !text.is_char_boundary(end) {
            end -= 1;
        }
        text.truncate(end);
        text
    }

    /// `None` if it says nothing, or doesn't say which app it's from.
    fn read(text: &str) -> Option<Self> {
        let mut parts = text.splitn(4, '\n');
        let (key, app, title) = (parts.next()?, parts.next()?, parts.next()?);
        let alert = Self {
            key: line(key),
            app: line(app),
            title: line(title),
            text: parts.next().unwrap_or_default().trim().to_string(),
        };
        let says_something = !(alert.title.is_empty() && alert.text.is_empty());
        (says_something && !alert.app.is_empty()).then_some(alert)
    }
}

impl Alert {
    /// A key as it travels: on one line and not too long. The phone remembers its keys like this,
    /// so that it knows one again when the computer names it.
    pub fn key_as_sent(key: &str) -> String {
        line(key)
    }
}

/// The key of a notification that was closed on the computer. It says which notification someone
/// has on their phone, so `Debug` only says how long it is.
#[derive(Clone, PartialEq, Eq)]
pub struct AlertKey(String);

impl AlertKey {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Leaves out the key, so it can't end up in a log by accident.
impl std::fmt::Debug for AlertKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} bytes", self.0.len())
    }
}

/// On one line, and not too long.
fn line(text: &str) -> String {
    let words: Vec<&str> = text.split_whitespace().collect();
    let cut: String = words.join(" ").chars().take(MAX_LINE).collect();
    // The cut can leave a space at the end. Without it, doing this twice gives the same again,
    // which is what a key that's compared later needs.
    cut.trim_end().to_owned()
}

impl Connection {
    /// Sends a notification, and waits until the other device says it has it.
    pub async fn send_alert(&self, alert: &Alert) -> Result<()> {
        // Checked here, so that nonsense doesn't even leave.
        let text = alert.write();
        if Alert::read(&text).is_none() {
            return Err(Error::BadMessage);
        }
        let (to, mut from) = self.0.open_bi().await?;
        // Leaving early resets the stream, so the far side gives up too.
        let mut to = Outgoing::new(to);
        protocol::write_alert(&mut to, &text).await?;
        let has_it = protocol::read_answer(&mut from).await?;
        to.finish().await;
        if has_it { Ok(()) } else { Err(Error::Declined) }
    }
}

impl Connection {
    /// Says that a notification isn't on the phone any more, and waits until the other device
    /// knows. An older version refuses this, which is fine.
    pub async fn send_alert_gone(&self, key: &str) -> Result<()> {
        // The same shape as in the notification itself. Otherwise the two wouldn't match.
        let key = line(key);
        if key.is_empty() {
            return Err(Error::BadMessage);
        }
        let (to, mut from) = self.0.open_bi().await?;
        let mut to = Outgoing::new(to);
        protocol::write_alert_gone(&mut to, &key).await?;
        let knows = protocol::read_answer(&mut from).await?;
        to.finish().await;
        if knows { Ok(()) } else { Err(Error::Declined) }
    }
}

impl Connection {
    /// From the computer: says that its person closed a notification there, so that the phone
    /// closes it too. `key` is what the phone sent it with. An older phone refuses this, and keeps
    /// the notification.
    pub async fn send_alert_close(&self, key: &str) -> Result<()> {
        // The same shape as in the notification itself. Otherwise the two wouldn't match.
        let key = line(key);
        if key.is_empty() {
            return Err(Error::BadMessage);
        }
        let (to, mut from) = self.0.open_bi().await?;
        let mut to = Outgoing::new(to);
        protocol::write_alert_close(&mut to, &key).await?;
        let knows = protocol::read_answer(&mut from).await?;
        to.finish().await;
        if knows { Ok(()) } else { Err(Error::Declined) }
    }
}

/// Reads which notification was closed on the computer, and says thanks. It has the shape of the
/// news that one is gone, the other way round: the key's length is checked before it's read, and
/// the key is tidied the same way. The thanks only means that it arrived. What the phone does
/// with it is up to the phone.
pub(super) async fn receive_close(
    to: SendStream,
    from: RecvStream,
    tell: impl FnOnce(AlertKey),
) -> Result<()> {
    receive_gone(to, from, |key| tell(AlertKey(key))).await
}

/// Reads what a stream about a notification carries, and says thanks.
///
/// `tell` comes before the thanks. The phone waits for those before it sends the next one, so
/// whoever listens here hears about everything in the order it happened.
pub(super) async fn receive(
    to: SendStream,
    mut from: RecvStream,
    tell: impl FnOnce(Alert),
) -> Result<()> {
    let mut to = Outgoing::new(to);
    let text = protocol::read_alert(&mut from).await?;
    tell(Alert::read(&text).ok_or(Error::BadMessage)?);
    protocol::write_answer(&mut to, true).await?;
    to.finish().await;
    Ok(())
}

/// The same for one that's gone. `tell` gets its key.
pub(super) async fn receive_gone(
    to: SendStream,
    mut from: RecvStream,
    tell: impl FnOnce(String),
) -> Result<()> {
    let mut to = Outgoing::new(to);
    let key = line(&protocol::read_text(&mut from).await?);
    if key.is_empty() {
        return Err(Error::BadMessage);
    }
    tell(key);
    protocol::write_answer(&mut to, true).await?;
    to.finish().await;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::node::tests::pair;
    use super::*;

    #[test]
    fn a_line_stays_the_same_when_made_twice() {
        // The cut falls right after a space.
        let text = format!("{} tail", "x".repeat(MAX_LINE - 1));
        let once = line(&text);
        assert_eq!(once.chars().count(), MAX_LINE - 1);
        assert_eq!(line(&once), once);
        assert_eq!(line("  two   words \n"), "two words");
    }

    fn message() -> Alert {
        Alert {
            key: "chat|42".into(),
            app: "Messages".into(),
            title: "Zoë".into(),
            text: "See you at six?\nBring the charger".into(),
        }
    }

    #[test]
    fn says_what_it_was_told() {
        assert_eq!(Alert::read(&message().write()), Some(message()));

        // Only a title, or only text, is enough.
        let only_title = Alert {
            text: String::new(),
            ..message()
        };
        assert_eq!(Alert::read(&only_title.write()), Some(only_title));
        let only_text = Alert {
            title: String::new(),
            ..message()
        };
        assert_eq!(Alert::read(&only_text.write()), Some(only_text));
    }

    #[test]
    fn tidies_and_refuses() {
        // A title can't push the text down a line, and long things are cut.
        let messy = Alert {
            title: "Zoë\nand  Ana".into(),
            text: "é".repeat(protocol::MAX_ALERT),
            ..message()
        };
        let read = Alert::read(&messy.write()).unwrap();
        assert_eq!(read.title, "Zoë and Ana");
        assert!(messy.write().len() <= protocol::MAX_ALERT);
        assert!(read.text.chars().all(|letter| letter == 'é'));

        // Nothing to say, or nobody who says it.
        let empty = Alert {
            title: " ".into(),
            text: "\n".into(),
            ..message()
        };
        assert_eq!(Alert::read(&empty.write()), None);
        let from_nobody = Alert {
            app: String::new(),
            ..message()
        };
        assert_eq!(Alert::read(&from_nobody.write()), None);
        assert_eq!(Alert::read("only\ntwo lines"), None);
    }

    #[tokio::test]
    async fn alerts_arrive() {
        let (_a, _b, to_b, to_a) = pair().await;
        let receiving = async {
            let (to, mut from) = to_a.0.accept_bi().await?;
            assert_eq!(
                protocol::read_about(&mut from).await?,
                protocol::About::Alert
            );
            let mut heard = None;
            receive(to, from, |alert| heard = Some(alert)).await?;
            Ok::<_, Error>(heard)
        };
        let alert = message();
        let (sent, received) = tokio::join!(to_b.send_alert(&alert), receiving);
        sent.unwrap();
        assert_eq!(received.unwrap(), Some(message()));

        let nothing = to_b.send_alert(&Alert::default()).await;
        assert!(matches!(nothing, Err(Error::BadMessage)));
    }

    #[tokio::test]
    async fn the_same_key_arrives_when_it_is_gone() {
        let (_a, _b, to_b, to_a) = pair().await;
        let receive_one = async || {
            let (to, mut from) = to_a.0.accept_bi().await?;
            let about = protocol::read_about(&mut from).await?;
            assert_eq!(about, protocol::About::AlertGone);
            let mut heard = None;
            receive_gone(to, from, |key| heard = Some(key)).await?;
            Ok::<_, Error>(heard)
        };
        // However odd the key is, both messages make the same thing of it.
        for key in ["chat|42".into(), " a\n b ".into(), "é😀".repeat(500)] {
            let alert = Alert { key, ..message() };
            let as_shown = Alert::read(&alert.write()).unwrap().key;
            let (sent, heard) = tokio::join!(to_b.send_alert_gone(&alert.key), receive_one());
            sent.unwrap();
            assert_eq!(heard.unwrap(), Some(as_shown));
        }
        let nothing = to_b.send_alert_gone(" \n").await;
        assert!(matches!(nothing, Err(Error::BadMessage)));

        // A length that's too long is refused before anything else is read.
        for length in [0u16, 1025, u16::MAX] {
            let (mut to, _from) = to_b.0.open_bi().await.unwrap();
            protocol::write_about(&mut to, protocol::About::AlertGone)
                .await
                .unwrap();
            to.write_all(&length.to_be_bytes()).await.unwrap();
            let quick = std::time::Duration::from_secs(2);
            let heard = tokio::time::timeout(quick, receive_one()).await.unwrap();
            assert!(matches!(heard, Err(Error::BadMessage)), "{heard:?}");
        }
    }

    #[tokio::test]
    async fn the_computer_names_the_one_that_was_closed() {
        let (_a, _b, to_b, to_a) = pair().await;
        let receive_one = async || {
            let (to, mut from) = to_a.0.accept_bi().await?;
            let about = protocol::read_about(&mut from).await?;
            assert_eq!(about, protocol::About::AlertClose);
            let mut heard = None;
            receive_close(to, from, |key| heard = Some(key)).await?;
            Ok::<_, Error>(heard)
        };
        // However odd the key is, it comes back as the phone remembers it.
        for key in ["chat|42".into(), " a\n b ".into(), "é😀".repeat(500)] {
            let as_remembered = Alert::key_as_sent(&key);
            let (sent, heard) = tokio::join!(to_b.send_alert_close(&key), receive_one());
            sent.unwrap();
            let heard = heard.unwrap().unwrap();
            assert_eq!(heard.as_str(), as_remembered);
            // Which notification it was doesn't show up where someone prints an event.
            assert_eq!(
                format!("{heard:?}"),
                format!("{} bytes", as_remembered.len())
            );
        }
        let nothing = to_b.send_alert_close(" \n").await;
        assert!(matches!(nothing, Err(Error::BadMessage)));

        // No key, one that's too long, and one that isn't text. Each is refused before or as it's
        // read, and the connection goes on.
        let quick = std::time::Duration::from_secs(2);
        for said in [
            vec![0, 0],
            vec![4, 1],
            vec![0xff, 0xff],
            vec![0, 2, 0xc3, 0x28],
            vec![0, 2, b' ', b'\n'],
        ] {
            let (mut to, _from) = to_b.0.open_bi().await.unwrap();
            protocol::write_about(&mut to, protocol::About::AlertClose)
                .await
                .unwrap();
            to.write_all(&said).await.unwrap();
            let heard = tokio::time::timeout(quick, receive_one()).await.unwrap();
            assert!(matches!(heard, Err(Error::BadMessage)), "{said:?}");
        }

        // An older phone drops what it doesn't know, and the computer isn't bothered by that.
        let older = async {
            let (to, mut from) = to_a.0.accept_bi().await.unwrap();
            let mut about = [0];
            from.read_exact(&mut about).await.unwrap();
            assert_eq!(about, [14]);
            drop((to, from));
        };
        let (sent, ()) = tokio::join!(to_b.send_alert_close("chat|42"), older);
        assert!(sent.is_err());
        assert!(to_b.0.close_reason().is_none());
    }
}
