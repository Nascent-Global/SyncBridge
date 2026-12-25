//! Runs pairing in the background, so an interface never has to wait for the network.
//!
//! The interface starts a session, reads its events whenever it likes, and drops it to stop. Once
//! two devices are paired, a `Link` takes over.

use std::io;
use std::net::{IpAddr, SocketAddr};
use std::path::PathBuf;
use std::sync::{Arc, mpsc};
use std::time::Duration;

use tokio::sync::mpsc as answers;

use super::background::Background;
use super::nearby::Beacon;
use super::node::{BY_CODE, BY_NUMBER};
use super::trust::Guests;
use super::{Code, Device, Error, Found, Me, Node, Paired, Result, Side, number, pairing};

/// How long a pairing code works.
pub const CODE_LASTS: Duration = Duration::from_secs(5 * 60);

type Answers = answers::UnboundedReceiver<bool>;

#[derive(Debug)]
pub enum Event {
    /// Ready for the other device to connect.
    Waiting,
    /// Show this to the other device. It works once.
    Code(Code),
    /// Ask if the other device shows the same number. Reply with `Session::answer`.
    Number {
        number: String,
        /// What the other device calls itself.
        name: String,
    },
    /// Both devices trust each other from now on.
    Paired(Device),
    /// It didn't work. With `Session::be_found`, others can still try.
    Failed(Error),
}

pub struct Session {
    background: Background<Event>,
    answers: answers::UnboundedSender<bool>,
}

impl Session {
    /// Shows a code and waits for another device to use it. `reachable` is this device's address
    /// on the network, and `list` is where to remember the other device.
    pub fn show_code(
        me: Me,
        address: SocketAddr,
        reachable: IpAddr,
        list: PathBuf,
    ) -> io::Result<Self> {
        let me = Arc::new(me);
        let open = {
            let me = me.clone();
            move || Node::open_for_pairing(address, &me.identity, Guests::Anyone, BY_CODE)
        };
        Self::start(open, async move |node, events, _| {
            let address = SocketAddr::new(reachable, node.address()?.port());
            let code = Code::new(me.identity.fingerprint(), address)?;
            let _ = events.send(Event::Code(code.clone()));
            let device = tokio::time::timeout(CODE_LASTS, pairing::host(node, &code, me)).await;
            let device = device.map_err(|_| Error::CodeExpired)??;
            Paired::load(&list)?.add(device.clone())?;
            let _ = events.send(Event::Paired(device));
            Ok(())
        })
    }

    /// Pairs with the device that's showing `code`.
    pub fn use_code(me: Me, code: Code, list: PathBuf) -> io::Result<Self> {
        let me = Arc::new(me);
        let open = {
            let (me, from) = (me.clone(), any_port(code.address));
            let guests = Guests::Only(vec![code.fingerprint]);
            move || Node::open_for_pairing(from, &me.identity, guests, BY_CODE)
        };
        Self::start(open, async move |node, events, _| {
            let save = |device: &Device| Paired::load(&list)?.add(device.clone());
            let device = pairing::join(node, &code, &me, save).await?;
            let _ = events.send(Event::Paired(device));
            Ok(())
        })
    }

    /// Pairs with a device that was found on the network. Both sides show a number to compare.
    pub fn ask(me: Me, device: Found, list: PathBuf) -> io::Result<Self> {
        let me = Arc::new(me);
        let open = {
            let (me, from) = (me.clone(), any_port(device.address));
            // Anyone could have sent that fingerprint, but at least it must be the same device.
            let guests = Guests::Only(vec![device.fingerprint]);
            move || Node::open_for_pairing(from, &me.identity, guests, BY_NUMBER)
        };
        Self::start(open, async move |node, events, answers| {
            let connection = node.connect(device.address).await?;
            let show = show_number(events);
            let device = number::ask(&connection, &me, show, next_answer(answers)).await?;
            Paired::load(&list)?.add(device.clone())?;
            let _ = events.send(Event::Paired(device));
            Ok(())
        })
    }

    /// Lets the other kind of device find this one on the network, and ask to pair with it.
    pub fn be_found(me: Me, side: Side, address: SocketAddr, list: PathBuf) -> io::Result<Self> {
        let me = Arc::new(me);
        let open = {
            let me = me.clone();
            move || Node::open_for_pairing(address, &me.identity, Guests::Anyone, BY_NUMBER)
        };
        Self::start(open, async move |node, events, answers| {
            let port = node.address()?.port();
            let _beacon = Beacon::for_everyone(side, &me, port)?;
            let _ = events.send(Event::Waiting);
            while let Some(connection) = node.accept().await {
                let show = show_number(events);
                let paired = number::answer(&connection, &me, show, next_answer(answers)).await;
                let saved = paired.and_then(|device| {
                    Paired::load(&list)?.add(device.clone())?;
                    Ok(device)
                });
                let _ = events.send(match saved {
                    Ok(device) => Event::Paired(device),
                    Err(error) => Event::Failed(error),
                });
            }
            Ok(())
        })
    }

    /// Everything that has happened since last time.
    pub fn events(&self) -> impl Iterator<Item = Event> + '_ {
        self.background.events()
    }

    /// Says if the other device shows the same number.
    pub fn answer(&self, accept: bool) {
        let _ = self.answers.send(accept);
    }

    fn start(
        open: impl FnOnce() -> Result<Node> + Send + 'static,
        work: impl AsyncFnOnce(&Node, &mpsc::Sender<Event>, &mut Answers) -> Result<()> + Send + 'static,
    ) -> io::Result<Self> {
        let (sender, mut answers) = answers::unbounded_channel();
        let background = Background::start(
            "pairing",
            Event::Failed,
            async move || open(),
            async move |node, events| work(&node, &events, &mut answers).await,
        )?;
        Ok(Self {
            background,
            answers: sender,
        })
    }
}

fn show_number(events: &mpsc::Sender<Event>) -> impl FnOnce(&Device, String) {
    |device, number| {
        let name = device.name.clone();
        let _ = events.send(Event::Number { number, name });
    }
}

/// Any free port, on the same kind of network as the other device.
fn any_port(other: SocketAddr) -> SocketAddr {
    match other {
        SocketAddr::V4(_) => ([0, 0, 0, 0], 0).into(),
        SocketAddr::V6(_) => ([0u16; 8], 0).into(),
    }
}

/// Waits for a yes or no. Call it before asking, because it throws away earlier answers.
fn next_answer(answers: &mut Answers) -> impl Future<Output = bool> {
    while answers.try_recv().is_ok() {}
    async { answers.recv().await.unwrap_or(false) }
}

#[cfg(test)]
mod tests {
    use std::time::Instant;
    use std::{fs, thread};

    use super::super::Identity;
    use super::super::node::tests::HERE;
    use super::*;

    fn wait_for<T>(session: &Session, mut wanted: impl FnMut(Event) -> Option<T>) -> T {
        let start = Instant::now();
        loop {
            if let Some(found) = session.events().find_map(&mut wanted) {
                return found;
            }
            assert!(start.elapsed() < Duration::from_secs(10), "waited too long");
            thread::sleep(Duration::from_millis(5));
        }
    }

    /// A free port. Something else could take it, but that's very unlikely during a test.
    fn free_address() -> SocketAddr {
        let socket = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
        socket.local_addr().unwrap()
    }

    #[test]
    fn pairs_by_code() {
        let folder = std::env::temp_dir().join(format!("syncbridge-pairs-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        let path = |name: &str| folder.join(name);
        let laptop = || Me {
            identity: Identity::load_or_create(&path("laptop")).unwrap(),
            ..Me::test("Laptop")
        };
        let phone = || Me {
            identity: Identity::load_or_create(&path("phone")).unwrap(),
            ..Me::test("Phone")
        };
        let here = HERE.ip();

        let show = || Session::show_code(laptop(), HERE, here, path("laptop-list")).unwrap();
        let join = |code| Session::use_code(phone(), code, path("phone-list")).unwrap();
        let paired = |event| match event {
            Event::Paired(device) => Some(device),
            Event::Failed(error) => panic!("{error}"),
            _ => None,
        };
        let shown = |event| match event {
            Event::Code(code) => Some(code),
            _ => None,
        };

        let showing = show();
        let code = wait_for(&showing, shown);
        let joining = join(code.clone());
        assert_eq!(wait_for(&showing, paired).name, "Phone");
        assert_eq!(wait_for(&joining, paired).name, "Laptop");
        drop((showing, joining));

        // The code is spent, even if a new one is showing at the same address.
        let showing =
            Session::show_code(laptop(), code.address, here, path("laptop-list")).unwrap();
        wait_for(&showing, shown);
        let again = join(code);
        wait_for(&again, |event| {
            matches!(event, Event::Failed(Error::BadCode)).then_some(())
        });
        drop((showing, again));

        // Both lists were saved.
        for (list, other) in [("laptop-list", phone()), ("phone-list", laptop())] {
            let list = Paired::load(&path(list)).unwrap();
            assert_eq!(list.fingerprints(), [other.identity.fingerprint()]);
        }
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn pairs_by_number() {
        let folder = std::env::temp_dir().join(format!("syncbridge-number-{}", std::process::id()));
        let list = |name: &str| folder.join(name);
        let phone = Me::test("Phone");
        let found = Found {
            fingerprint: phone.identity.fingerprint(),
            address: free_address(),
            name: "Phone".into(),
            model: "Test".into(),
        };
        let waiting = Session::be_found(phone, Side::Phone, found.address, list("phone")).unwrap();
        wait_for(&waiting, |event| {
            matches!(event, Event::Waiting).then_some(())
        });
        let number = |event| match event {
            Event::Number { number, name } => Some((number, name)),
            Event::Failed(error) => panic!("{error}"),
            _ => None,
        };

        // A no, then a yes. The first answer must not leak into the second attempt.
        for yes in [false, true] {
            let asking = Session::ask(Me::test("Laptop"), found.clone(), list("laptop")).unwrap();
            let (at_laptop, phone_name) = wait_for(&asking, number);
            let (at_phone, laptop_name) = wait_for(&waiting, number);
            assert_eq!(at_laptop, at_phone);
            assert_eq!((&*phone_name, &*laptop_name), ("Phone", "Laptop"));
            asking.answer(true);
            waiting.answer(yes);
            for session in [&asking, &waiting] {
                wait_for(session, |event| match event {
                    Event::Paired(_) => yes.then_some(()),
                    Event::Failed(Error::Declined) => (!yes).then_some(()),
                    _ => None,
                });
            }
            assert_eq!(
                Paired::load(&list("laptop")).unwrap().devices().len(),
                usize::from(yes)
            );
        }
        drop(waiting);
        fs::remove_dir_all(folder).unwrap();
    }
}
