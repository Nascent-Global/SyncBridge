//! A web address that one device offers, to be opened on the other.
//!
//! It's a question like the ones in `question.rs`, with one thing added: what it's about travels
//! along. The person on the other device is asked, says yes or no, and the one who offered hears
//! which. Nothing here opens anything. The interface gets the address and does that itself, after
//! its person said yes.
//!
//! An address from another device can show one place and lead to another, so only the plainest
//! ones get through: see `WebAddress`. It's checked before it leaves and again when it arrives,
//! before anyone sees it.
//!
//! The address is nobody else's business. It isn't kept or logged, and `Debug` only says how long
//! it is.

use std::time::Duration;

use quinn::RecvStream;

use super::protocol::About;
use super::question::{self, Answer};
use super::{Connection, Error, Result};

/// The longest address, in bytes. Longer than any that someone would send to open it.
pub const MAX_ADDRESS: usize = 2048;
/// A longer name doesn't fit in a question, and then its end, which is what counts, is out of
/// sight.
const LONGEST_HOST: usize = 60;

/// A web address that's safe to show and to open: http or https, a plain name or four numbers, and
/// nothing but the ordinary letters and signs of an address.
///
/// So there's no space, line break or control character in it, nothing that can't be seen or that
/// turns the text around, no letter that only looks like another one, and no name in front of the
/// host: "https://bank.example@evil.example" goes to evil.example.
#[derive(Clone, PartialEq, Eq)]
pub struct WebAddress(String);

impl WebAddress {
    /// `None` unless the text is one such address and nothing else, apart from space around it.
    /// The scheme comes out in small letters, because that's what finds a browser. So does the
    /// host: a browser reads it that way whatever was typed, and a capital I that passes for a
    /// small l must not be what the person is shown.
    pub fn new(text: &str) -> Option<Self> {
        let address = text.trim();
        let is_ordinary = |letter: char| {
            letter.is_ascii_alphanumeric() || "-._~:/?#[]@!$&'()*+,;=%".contains(letter)
        };
        if address.len() > MAX_ADDRESS || !address.chars().all(is_ordinary) {
            return None;
        }
        let (scheme, rest) = address.split_once("://")?;
        let scheme = scheme.to_ascii_lowercase();
        if !matches!(scheme.as_str(), "http" | "https") {
            return None;
        }
        let place = rest.split(['/', '?', '#']).next()?;
        let (host, port) = match place.split_once(':') {
            Some((host, port)) => (host, Some(port)),
            None => (place, None),
        };
        let after = &rest[place.len()..];
        let host_as_read = host.to_ascii_lowercase();
        let port_as_sent = port.map(|port| format!(":{port}")).unwrap_or_default();
        (is_host(host) && port.is_none_or(is_port))
            .then(|| Self(format!("{scheme}://{host_as_read}{port_as_sent}{after}")))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Leaves out the address, so it can't end up in a log by accident.
impl std::fmt::Debug for WebAddress {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} bytes", self.0.len())
    }
}

/// The address to open, if the text is one. The same check as `WebAddress::new`, for an interface
/// that only wants to know whether copied text may get an "Open" button.
pub fn web_address(text: &str) -> Option<String> {
    WebAddress::new(text).map(|address| address.0)
}

fn is_port(text: &str) -> bool {
    let is_number = !text.is_empty() && text.len() <= 5 && text.bytes().all(|c| c.is_ascii_digit());
    is_number && text.parse::<u16>().is_ok_and(|port| port > 0)
}

/// Names with dots between, or four numbers.
fn is_host(host: &str) -> bool {
    let is_name = |part: &str| {
        !part.is_empty()
            && !part.starts_with('-')
            && !part.ends_with('-')
            && part.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-')
    };
    if host.len() > LONGEST_HOST || !host.split('.').all(is_name) {
        return false;
    }
    let ends_in_number = host
        .rsplit('.')
        .next()
        .is_some_and(|last| last.starts_with(|first: char| first.is_ascii_digit()));
    // Browsers read "2130706433" and "0x7f.1" as numbers in disguise. Only the usual way of
    // writing them passes, which is also the only one that Rust reads.
    !ends_in_number || host.parse::<std::net::Ipv4Addr>().is_ok()
}

/// What happens around an address that was offered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AddressEvent {
    /// The other device's person would like this opened here. Ask the one who's here, and reply
    /// with `Link::answer_address` and this id. There's one such question at a time: a newer one
    /// takes the place of the one before, which gets an `AskOver` first.
    Asked { id: u64, address: WebAddress },
    /// Nobody waits for that answer any more, so take the question away.
    AskOver { id: u64 },
    /// What became of `Link::offer_address`, which returned this id. After a no, offering again
    /// only works after `wait`.
    Answered {
        id: u64,
        answer: Answer,
        wait: Duration,
    },
}

impl Connection {
    /// Offers the address, and waits for as long as a person needs to answer.
    pub(super) async fn offer_address(
        &self,
        address: &WebAddress,
        patience: Duration,
    ) -> (Answer, Duration) {
        let text = address.as_str().as_bytes();
        let mut said = (text.len() as u16).to_be_bytes().to_vec();
        said.extend(text);
        question::ask_about(self, About::Address, &said, patience).await
    }
}

/// What comes after the first byte: the address. Whatever isn't exactly one of ours is refused
/// here, so nothing else ever gets as far as a person.
pub(super) async fn read(from: &mut RecvStream) -> Result<WebAddress> {
    let mut length = [0; 2];
    from.read_exact(&mut length).await?;
    let length = usize::from(u16::from_be_bytes(length));
    if length == 0 || length > MAX_ADDRESS {
        return Err(Error::BadMessage);
    }
    // There's always room for the longest one, so nothing is set aside for what a device claims.
    let mut text = [0; MAX_ADDRESS];
    let text = &mut text[..length];
    from.read_exact(text).await?;
    let text = std::str::from_utf8(text).map_err(|_| Error::BadMessage)?;
    // Our own devices send it as the check hands it out. Anything else wasn't checked over there.
    let address = WebAddress::new(text).filter(|address| address.as_str() == text);
    address.ok_or(Error::BadMessage)
}

#[cfg(test)]
mod tests {
    use super::super::node::tests::pair;
    use super::super::protocol;
    use super::super::question::Asker;
    use super::*;

    const QUICK: Duration = Duration::from_secs(5);

    #[test]
    fn ordinary_addresses_pass() {
        for address in [
            "https://museu.example/visit/tickets",
            "http://museu.example",
            "https://museu.example:8080/a?b=c#d",
            "https://museu.example?next=https://other.example/",
            // An @ after the host is only part of the page's name.
            "https://social.example/@maya",
            "https://museu.example/?mail=maya@museu.example",
            "https://xn--mnchen-3ya.example/a%20b",
            "http://192.168.1.5:3000/",
            "http://localhost:3000",
        ] {
            assert_eq!(web_address(address).as_deref(), Some(address));
        }
        // The host is shown the way a browser reads it, so capitals can't pass for other letters.
        // What comes after it stays as it was sent: there, capitals are part of the page's name.
        for (sent, shown) in [
            (
                "https://paypaI.example/Login",
                "https://paypai.example/Login",
            ),
            (
                "https://Museu.Example:8080/A?B=C#D",
                "https://museu.example:8080/A?B=C#D",
            ),
            ("HTTP://LOCALHOST:3000", "http://localhost:3000"),
        ] {
            assert_eq!(web_address(sent).as_deref(), Some(shown));
            // Checking it twice changes nothing more, which the receiving side relies on.
            assert_eq!(web_address(shown).as_deref(), Some(shown));
        }
        // Copying often takes a line break along, and some keyboards start with a capital.
        let tidied = WebAddress::new("  HTTPS://museu.example/A \r\n").unwrap();
        assert_eq!(tidied.as_str(), "https://museu.example/A");
        // It doesn't show up where someone prints an event.
        let shown = format!(
            "{:?}",
            AddressEvent::Asked {
                id: 7,
                address: tidied
            }
        );
        assert_eq!(shown, "Asked { id: 7, address: 23 bytes }");
    }

    #[test]
    fn everything_else_is_refused() {
        for text in [
            "",
            "Rua da Bica 14, 2nd floor",
            "museu.example",
            "See https://museu.example",
            "https://museu.example and more",
            "https://museu.example\nhttps://other.example",
            "https://museu.example/\ttickets",
            // Other schemes start other programs.
            "file:///etc/passwd",
            "javascript:alert(1)",
            "javascript://museu.example/%0Aalert(1)",
            "x-apple.systempreferences://museu.example",
            "syncbridge://192.168.1.5/ab/cd",
            "intent://museu.example#Intent;scheme=https;end",
            "ftp://museu.example",
            "//museu.example",
            "https:museu.example",
            "https:/museu.example",
            // Nowhere to go.
            "https://",
            "https:///museu.example",
            "https://?a",
            "https://:80/",
            "https://.example",
            "https://museu..example",
            "https://-museu.example",
            "https://museu.example:",
            "https://museu.example:0",
            "https://museu.example:99999",
            "https://museu.example:80:80",
        ] {
            assert_eq!(web_address(text), None, "{text}");
        }
    }

    #[test]
    fn what_leads_somewhere_else_than_it_says_is_refused() {
        for text in [
            "https://bank.example@evil.example",
            "https://bank.example:443@evil.example/",
            "https://maya:secret@museu.example",
            "https://bank.example%40evil.example",
            "https://bank.example\u{FF20}evil.example",
            // For a browser the host ends at the backslash, for others at the slash.
            "https://evil.example\\@bank.example/",
            // Turns the letters around, so it reads as another address.
            "https://evil.example/\u{202E}elpmaxe.knab",
            "https://evil.example/\u{2066}bank\u{2069}",
            "https://evil.example/\u{200F}bank",
            // Can't be seen, or looks like something else.
            "https://ba\u{200B}nk.example",
            "https://bank.example\u{0}.evil.example",
            "https://bank.example/\u{1b}[2J",
            "https://bank.example\u{7F}",
            "https://bank.example\u{A0}.evil.example",
            "https://b\u{430}nk.example",
            "\u{FEFF}https://bank.example",
            // This computer, written so that nobody notices.
            "http://2130706433/",
            "http://0x7f.1/",
            "http://127.1/",
            "http://0177.0.0.1/",
            "http://1.2.3.256/",
        ] {
            assert_eq!(web_address(text), None, "{text:?}");
        }
    }

    fn page(bytes: usize) -> String {
        format!("https://a.example/{}", "a".repeat(bytes - 18))
    }

    #[test]
    fn what_nobody_would_read_is_refused() {
        assert_eq!(page(MAX_ADDRESS).len(), MAX_ADDRESS);
        assert!(web_address(&page(MAX_ADDRESS)).is_some());
        assert_eq!(web_address(&page(MAX_ADDRESS + 1)), None);
        let host = |letters: usize| format!("https://{}.example", "a".repeat(letters - 8));
        assert!(web_address(&host(LONGEST_HOST)).is_some());
        assert_eq!(web_address(&host(LONGEST_HOST + 1)), None);
    }

    /// The other side of one offer: what arrived, and who waits for the answer.
    async fn offered(connection: &Connection) -> Result<(WebAddress, Asker)> {
        let (to, mut from) = connection.0.accept_bi().await?;
        assert_eq!(protocol::read_about(&mut from).await?, About::Address);
        let address = read(&mut from).await?;
        Ok((address, Asker::new(to, from)))
    }

    #[tokio::test]
    async fn an_address_is_offered_and_answered() {
        let (_a, _b, to_b, to_a) = pair().await;
        let longest = page(MAX_ADDRESS);
        for (text, reply, answer, wait) in [
            ("https://museu.example/visit", Ok(()), Answer::Yes, 0),
            (
                "http://192.168.1.5:3000/",
                Err(Duration::from_secs(30)),
                Answer::No,
                30,
            ),
            (longest.as_str(), Ok(()), Answer::Yes, 0),
        ] {
            let address = WebAddress::new(text).unwrap();
            let answering = async {
                let (arrived, asker) = offered(&to_a).await.unwrap();
                asker.reply(reply).await;
                arrived
            };
            let (heard, arrived) = tokio::join!(to_b.offer_address(&address, QUICK), answering);
            assert_eq!(heard, (answer, Duration::from_secs(wait)));
            assert!(arrived == address);
        }
    }

    #[tokio::test]
    async fn an_older_version_does_not_know_the_offer() {
        let (_a, _b, to_b, to_a) = pair().await;
        let address = WebAddress::new("https://museu.example").unwrap();
        let older = async {
            let (to, mut from) = to_a.0.accept_bi().await.unwrap();
            let mut about = [0];
            from.read_exact(&mut about).await.unwrap();
            assert_eq!(about, [12]);
            // What it does with a number it doesn't know.
            drop((to, from));
        };
        let (heard, ()) = tokio::join!(to_b.offer_address(&address, QUICK), older);
        assert_eq!(heard, (Answer::TooOld, Duration::ZERO));
        assert!(to_b.0.close_reason().is_none());
    }

    #[tokio::test]
    async fn nonsense_never_gets_to_a_person() {
        let (_a, _b, to_b, to_a) = pair().await;
        let said = |length: u16, text: &[u8]| [&length.to_be_bytes()[..], text].concat();
        let exactly = |text: &str| said(text.len() as u16, text.as_bytes());
        let too_long = page(MAX_ADDRESS + 1);
        for (number, bytes) in [
            // No length, a length that's too long, and one that's as long as it can say.
            said(0, b""),
            said(2049, too_long.as_bytes()),
            said(u16::MAX, b"https://museu.example"),
            // Not text, not an address, another program, and a name in front of the host.
            said(3, &[0xff, 0xfe, b'x']),
            exactly("museu.example"),
            exactly("file:///etc/passwd"),
            exactly("https://bank.example@evil.example"),
            // A line break, a control character, and something that turns the text around.
            exactly("https://museu.example/\nhttps://other.example"),
            exactly("https://museu.example/\u{1b}[2J"),
            exactly("https://evil.example/\u{202E}elpmaxe.knab"),
            // Fine, but not as our own check hands it out.
            exactly(" https://museu.example"),
            exactly("HTTPS://museu.example"),
        ]
        .into_iter()
        .enumerate()
        {
            let (mut to, _from) = to_b.0.open_bi().await.unwrap();
            protocol::write_about(&mut to, About::Address)
                .await
                .unwrap();
            to.write_all(&bytes).await.unwrap();
            let heard = tokio::time::timeout(QUICK, offered(&to_a)).await.unwrap();
            assert!(matches!(heard, Err(Error::BadMessage)), "{number}");
        }
        assert!(to_b.0.close_reason().is_none());
    }

    #[tokio::test]
    async fn an_offer_that_is_taken_back_goes_away() {
        let (_a, _b, to_b, to_a) = pair().await;
        let address = WebAddress::new("https://museu.example").unwrap();
        let (_answer, answered) = tokio::sync::oneshot::channel();
        let waiting = async {
            // It hears that the offer is gone, long before its own time is over.
            let (_address, asker) = offered(&to_a).await.unwrap();
            asker.wait(answered).await;
        };
        let offering = to_b.offer_address(&address, Duration::from_millis(200));
        let both = async { tokio::join!(offering, waiting) };
        let ((answer, _), ()) = tokio::time::timeout(QUICK, both).await.unwrap();
        assert_eq!(answer, Answer::NoAnswer);
    }
}
