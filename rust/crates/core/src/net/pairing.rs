//! How two devices that have never met learn to trust each other.
//!
//! 1. The computer shows a code: its address, its fingerprint and a secret made just for this.
//! 2. The phone scans it. It now knows exactly which device to trust.
//! 3. The phone connects and tells the computer the secret, which proves it saw the screen.
//! 4. Both remember each other's fingerprint. The secret is never used again.
//!
//! The phone only tells the secret to a device with the right fingerprint, so nobody in between
//! can learn it.

use std::fmt;
use std::net::SocketAddr;
use std::str::FromStr;
use std::sync::Arc;
use std::time::Duration;

use quinn::RecvStream;
use tokio::task::JoinSet;
use tokio::time::timeout;

use super::{Connection, Device, Error, Fingerprint, Me, Node, Result, protocol, text};

/// Long enough for bad Wi-Fi. Someone who takes longer isn't really pairing.
const PATIENCE: Duration = Duration::from_secs(10);

const START: &str = "syncbridge://";

/// What the computer shows, as a QR code or as text. Anyone who sees it can pair, once.
#[derive(Clone, PartialEq, Eq)]
pub struct Code {
    pub address: SocketAddr,
    pub fingerprint: Fingerprint,
    secret: [u8; 16],
}

impl Code {
    /// Makes a code with a new secret. `address` is where other devices can reach this one.
    pub(super) fn new(fingerprint: Fingerprint, address: SocketAddr) -> Result<Self> {
        let [secret @ .., _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _] = random()?;
        Ok(Self {
            address,
            fingerprint,
            secret,
        })
    }
}

/// 32 bytes that nobody can guess.
pub(super) fn random() -> Result<[u8; 32]> {
    let mut bytes = [0; 32];
    rustls::crypto::aws_lc_rs::default_provider()
        .secure_random
        .fill(&mut bytes)
        .map_err(|_| std::io::Error::other("This computer can't make random numbers"))?;
    Ok(bytes)
}

/// Leaves out the secret, so it can't end up in a log by accident.
impl fmt::Debug for Code {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Code for {}", self.address)
    }
}

impl fmt::Display for Code {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            address,
            fingerprint,
            secret,
        } = self;
        let fingerprint = text::encode(fingerprint.as_bytes());
        write!(f, "{START}{address}/{fingerprint}/{}", text::encode(secret))
    }
}

impl FromStr for Code {
    type Err = Error;

    fn from_str(text: &str) -> Result<Self> {
        let mut parts = text
            .trim()
            .strip_prefix(START)
            .ok_or(Error::BadCode)?
            .split('/');
        let mut next = || parts.next().ok_or(Error::BadCode);
        let code = Self {
            address: next()?.parse().map_err(|_| Error::BadCode)?,
            fingerprint: text::decode(next()?)
                .map(Fingerprint::from_bytes)
                .ok_or(Error::BadCode)?,
            secret: text::decode(next()?).ok_or(Error::BadCode)?,
        };
        if parts.next().is_some() {
            return Err(Error::BadCode);
        }
        Ok(code)
    }
}

/// The computer's side: waits for one phone that knows the secret.
///
/// Everyone who connects is checked at the same time, so nobody can block the real phone.
pub(super) async fn host(node: &Node, code: &Code, me: Arc<Me>) -> Result<Device> {
    let mut visitors = JoinSet::new();
    loop {
        tokio::select! {
            connection = node.accept() => {
                let connection = connection.ok_or(Error::Connection("stopped".into()))?;
                let (secret, me) = (code.secret, me.clone());
                visitors.spawn(async move {
                    timeout(PATIENCE, welcome(&connection, secret, &me)).await
                });
            }
            Some(checked) = visitors.join_next() => {
                if let Ok(Ok(Ok(device))) = checked {
                    return Ok(device);
                }
            }
        }
    }
}

async fn welcome(connection: &Connection, secret: [u8; 16], me: &Me) -> Result<Device> {
    let (mut to, mut from) = connection.0.accept_bi().await?;
    let mut told = [0; 16];
    from.read_exact(&mut told).await?;
    let phone = device(connection, &mut from).await?;

    // Comparing BLAKE3 hashes always takes the same time, so timing gives no hints.
    if blake3::hash(&told) != blake3::hash(&secret) {
        protocol::write_answer(&mut to, false).await?;
        let _ = to.finish();
        let _ = to.stopped().await;
        return Err(Error::BadCode);
    }
    protocol::write_answer(&mut to, true).await?;
    me.introduce(&mut to).await?;
    // The phone has saved us, so now we can save it.
    if !protocol::read_answer(&mut from).await? {
        return Err(Error::BadMessage);
    }
    Ok(phone)
}

/// The phone's side. `save` runs before the computer hears that all went well.
pub(super) async fn join(
    node: &Node,
    code: &Code,
    me: &Me,
    save: impl FnOnce(&Device) -> std::io::Result<()>,
) -> Result<Device> {
    let talk = async {
        let connection = node.connect(code.address).await?;
        let (mut to, mut from) = connection.0.open_bi().await?;
        to.write_all(&code.secret).await?;
        me.introduce(&mut to).await?;
        if !protocol::read_answer(&mut from).await? {
            return Err(Error::BadCode);
        }
        let device = device(&connection, &mut from).await?;
        save(&device)?;
        protocol::write_answer(&mut to, true).await?;
        let _ = to.finish();
        let _ = to.stopped().await;
        Ok(device)
    };
    timeout(PATIENCE, talk).await.map_err(|_| Error::NoAnswer)?
}

/// Reads what the other device says about itself. The fingerprint comes from the connection, so
/// it can't lie about that.
pub(super) async fn device(connection: &Connection, from: &mut RecvStream) -> Result<Device> {
    let fingerprint = connection.fingerprint().ok_or(Error::BadMessage)?;
    let name = protocol::read_text(from).await?;
    let model = protocol::read_text(from).await?;
    Ok(Device::new(
        &name,
        &model,
        fingerprint,
        connection.address().ip(),
    ))
}

#[cfg(test)]
mod tests {
    use super::super::node::BY_CODE;
    use super::super::node::tests::HERE;
    use super::super::trust::Guests;
    use super::*;

    fn device(name: &str) -> Arc<Me> {
        Arc::new(Me::test(name))
    }

    fn show_code(me: &Me) -> (Node, Code) {
        let node = Node::open_for_pairing(HERE, &me.identity, Guests::Anyone, BY_CODE).unwrap();
        let code = Code::new(me.identity.fingerprint(), node.address().unwrap()).unwrap();
        (node, code)
    }

    fn knock(me: &Me, code: &Code) -> Node {
        Node::open_for_pairing(
            HERE,
            &me.identity,
            Guests::Only(vec![code.fingerprint]),
            BY_CODE,
        )
        .unwrap()
    }

    async fn join_with(code: &Code, me: &Me) -> Result<Device> {
        join(&knock(me, code), code, me, |_| Ok(())).await
    }

    #[test]
    fn codes_survive_being_copied() {
        let code = Code {
            address: "192.168.1.5:48372".parse().unwrap(),
            fingerprint: Me::test("Laptop").identity.fingerprint(),
            secret: [9; 16],
        };
        let text = code.to_string();
        assert!(format!(" {text}\n").parse::<Code>().unwrap() == code);
        for bad in [
            "",
            "hello",
            "syncbridge://",
            &text[..text.len() - 1],
            &format!("{text}/x"),
            &text.replace("192", "abc"),
        ] {
            assert!(matches!(bad.parse::<Code>(), Err(Error::BadCode)), "{bad}");
        }
    }

    #[tokio::test]
    async fn both_sides_learn_who_the_other_is() {
        let (laptop, phone) = (device("Laptop"), device("Phone"));
        let (node, code) = show_code(&laptop);
        let (by_laptop, by_phone) =
            tokio::join!(host(&node, &code, laptop.clone()), join_with(&code, &phone));
        let (by_laptop, by_phone) = (by_laptop.unwrap(), by_phone.unwrap());
        assert_eq!(by_laptop.name, "Phone");
        assert_eq!(by_laptop.fingerprint, phone.identity.fingerprint());
        assert_eq!(by_phone.name, "Laptop");
        assert_eq!(by_phone.fingerprint, laptop.identity.fingerprint());
    }

    #[tokio::test]
    async fn strangers_cannot_pair_or_get_in_the_way() {
        let (laptop, phone, stranger) = (device("Laptop"), device("Phone"), device("Stranger"));
        let (node, code) = show_code(&laptop);
        let guess = Code {
            secret: [0; 16],
            ..code.clone()
        };
        let visitors = async {
            let guessed = join_with(&guess, &stranger).await;
            assert!(matches!(guessed, Err(Error::BadCode)));
            // This one connects and then says nothing.
            let silent = knock(&stranger, &code);
            let _silent = silent.connect(code.address).await.unwrap();
            let real = timeout(Duration::from_secs(3), join_with(&code, &phone)).await;
            real.expect("the silent stranger blocked the phone")
                .unwrap();
        };
        let (paired, ()) = tokio::join!(host(&node, &code, laptop.clone()), visitors);
        assert_eq!(paired.unwrap().fingerprint, phone.identity.fingerprint());
    }

    #[tokio::test]
    async fn an_impostor_never_hears_the_secret() {
        // Someone answers at the computer's address, but with their own certificate.
        let (laptop, impostor, phone) = (device("Laptop"), device("Laptop"), device("Phone"));
        let (node, code) = show_code(&impostor);
        let code = Code {
            fingerprint: laptop.identity.fingerprint(),
            ..code
        };
        tokio::select! {
            result = join_with(&code, &phone) => {
                assert!(matches!(result, Err(Error::NotTrusted)), "{:?}", result.err());
            }
            _ = host(&node, &code, laptop.clone()) => panic!("paired with an impostor"),
        }
    }

    #[tokio::test]
    async fn the_pairing_door_is_only_for_pairing() {
        let (laptop, phone) = (device("Laptop"), device("Phone"));
        let (node, code) = show_code(&laptop);
        let normal =
            Node::open(HERE, &phone.identity, vec![laptop.identity.fingerprint()]).unwrap();
        tokio::select! {
            result = async { normal.connect(code.address).await?.0.accept_uni().await?; Ok::<_, Error>(()) } => {
                assert!(result.is_err());
            }
            _ = node.accept() => panic!("let in without pairing"),
        }
    }
}
