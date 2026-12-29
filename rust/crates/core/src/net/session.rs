//! Runs pairing in the background, so an interface never has to wait for the network.
//!
//! The interface starts a session, reads its events whenever it likes, and drops it to stop. Once
//! two devices are paired, a `Link` takes over.

use std::cell::{Cell, RefCell};
use std::io;
use std::net::{IpAddr, SocketAddr};
use std::path::{Path, PathBuf};
use std::pin::pin;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, mpsc};
use std::time::{Duration, Instant};

use tokio::sync::mpsc as inside;

use super::background::Background;
use super::nearby::Beacon;
use super::node::{BY_CODE, BY_NUMBER};
use super::number::Visits;
use super::trust::Guests;
use super::{
    Code, Device, Error, Found, Identity, Me, Node, Paired, Result, Side, number, pairing,
};

/// How long a pairing code works.
pub const CODE_LASTS: Duration = Duration::from_secs(5 * 60);

/// How long to wait for a port that the session before this one hasn't let go of yet.
const PORT_PATIENCE: Duration = Duration::from_secs(2);

/// A yes or no, and which number it's about. The first number is 1.
type Answer = (u32, bool);
type Answers = inside::UnboundedReceiver<Answer>;

#[derive(Debug)]
pub enum Event {
    /// Ready for the other device to connect.
    Waiting,
    /// Show this to the other device. It works once.
    Code(Code),
    /// Another program has the port this session asked for, so it waits on a different one. The
    /// other device is told which, but a firewall may only let the usual one in.
    PortTaken,
    /// Ask if the other device shows the same number. Reply with `Session::answer`.
    Number {
        number: String,
        /// What the other device calls itself.
        name: String,
    },
    /// Both devices trust each other from now on.
    Paired(Device),
    /// It didn't work. With `Session::be_found`, others can still try, and this is only about
    /// someone whose number was shown.
    Failed(Error),
}

pub struct Session {
    background: Background<Event>,
    answers: inside::UnboundedSender<Answer>,
    /// How many numbers the interface has read from the events, and the last one.
    numbers_read: Cell<u32>,
    last_number: RefCell<String>,
    is_paused: Arc<AtomicBool>,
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
            async move || open_for_anyone(address, &me.identity, BY_CODE, PORT_PATIENCE).await
        };
        Self::start(open, async move |node, events, _, _| {
            let port = node.address()?.port();
            tell_if_taken(address, port, events);
            let address = SocketAddr::new(reachable, port);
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
            async move || Node::open_for_pairing(from, &me.identity, guests, BY_CODE)
        };
        Self::start(open, async move |node, events, _, is_settled| {
            let save = |device: &Device| settle(device, &list, events, is_settled);
            pairing::join(node, &code, &me, save).await?;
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
            async move || Node::open_for_pairing(from, &me.identity, guests, BY_NUMBER)
        };
        Self::start(open, async move |node, events, answers, is_settled| {
            let connection = node.connect(device.address).await?;
            let show = show_number(events);
            let save = |device: &Device| settle(device, &list, events, is_settled);
            number::ask(&connection, &me, show, answer_about(1, answers), save).await?;
            Ok(())
        })
    }

    /// Lets the other kind of device find this one on the network, and ask to pair with it.
    pub fn be_found(me: Me, side: Side, address: SocketAddr, list: PathBuf) -> io::Result<Self> {
        Self::be_found_by(Visits::default(), me, side, address, list)
    }

    /// The same, with a limit on visits that a test can pick.
    fn be_found_by(
        mut visits: Visits,
        me: Me,
        side: Side,
        address: SocketAddr,
        list: PathBuf,
    ) -> io::Result<Self> {
        let me = Arc::new(me);
        let is_paused = Arc::<AtomicBool>::default();
        let paused = is_paused.clone();
        let open = {
            let me = me.clone();
            async move || open_for_anyone(address, &me.identity, BY_NUMBER, PORT_PATIENCE).await
        };
        let session = Self::start(open, async move |node, events, answers, is_settled| {
            let port = node.address()?.port();
            tell_if_taken(address, port, events);
            let _beacon = Beacon::for_everyone(side, &me, port)?;
            let _ = events.send(Event::Waiting);
            // Everyone is heard at the same time, but answered one by one.
            let (line, mut waiting) = inside::channel::<number::Visitor>(1);
            let answer_all = async {
                let mut numbers = 0;
                loop {
                    while let Some(pause) = visits.pause() {
                        paused.store(true, Ordering::Relaxed);
                        tokio::time::sleep(pause).await;
                    }
                    paused.store(false, Ordering::Relaxed);
                    let Some(visitor) = waiting.recv().await else {
                        return;
                    };
                    // It never got our random value, so it wasn't a try.
                    if visitor.has_left() {
                        continue;
                    }
                    visits.count();
                    let mut is_shown = false;
                    let show = |device: &Device, number| {
                        is_shown = true;
                        show_number(events)(device, number);
                    };
                    let agree = answer_about(numbers + 1, answers);
                    let save = |device: &Device| settle(device, &list, events, is_settled);
                    let paired = number::answer(visitor, &me, show, agree, save).await;
                    // Ready for the next one.
                    is_settled.set(false);
                    numbers += u32::from(is_shown);
                    // One that left before there was a number was never seen by anyone.
                    if let Err(error) = paired
                        && is_shown
                    {
                        let _ = events.send(Event::Failed(error));
                    }
                }
            };
            tokio::select! {
                () = number::greet(node, line) => {}
                () = answer_all => {}
            }
            Ok(())
        })?;
        Ok(Self {
            is_paused,
            ..session
        })
    }

    /// True while pairing by number has to wait, because too many devices asked within a few
    /// minutes. That can be someone playing tricks. Pairing with a code still works, so an interface
    /// can suggest that.
    pub fn is_paused(&self) -> bool {
        self.is_paused.load(Ordering::Relaxed)
    }

    /// Everything that has happened since last time.
    pub fn events(&self) -> impl Iterator<Item = Event> + '_ {
        self.background.events().inspect(|event| {
            if let Event::Number { number, .. } = event {
                self.numbers_read.set(self.numbers_read.get() + 1);
                self.last_number.replace(number.clone());
            }
        })
    }

    /// Ends the session like dropping it, and returns its last events. The other device may have
    /// said yes just now, and then the two are paired: look for `Event::Paired`.
    pub fn finish(mut self) -> Vec<Event> {
        self.background.stop();
        self.events().collect()
    }

    /// Says if the other device shows the same number: the last one that `events` returned. If
    /// that one is over by now, nothing happens. The answer never counts for the next one.
    pub fn answer(&self, accept: bool) {
        let _ = self.answers.send((self.numbers_read.get(), accept));
    }

    /// Like `answer`, for the number that was on the screen when the person decided. By now there
    /// can be another one, which arrived just before they tapped. Then nothing happens.
    pub fn answer_to(&self, number: &str, accept: bool) {
        if *self.last_number.borrow() == number {
            self.answer(accept);
        }
    }

    fn start(
        open: impl AsyncFnOnce() -> Result<Node> + Send + 'static,
        work: impl AsyncFnOnce(&Node, &mpsc::Sender<Event>, &mut Answers, &Cell<bool>) -> Result<()>
        + Send
        + 'static,
    ) -> io::Result<Self> {
        let (sender, mut answers) = inside::unbounded_channel();
        let background = Background::start(
            "pairing",
            Event::Failed,
            open,
            async move |node, events, leaving| {
                let is_settled = Cell::new(false);
                let mut work = pin!(work(&node, &events, &mut answers, &is_settled));
                tokio::select! {
                    result = &mut work => return result,
                    _ = leaving => {}
                }
                // This device counts the two as paired, so the other one has to hear our yes.
                while is_settled.get() {
                    tokio::select! {
                        result = &mut work => return result,
                        () = tokio::time::sleep(Duration::from_millis(5)) => {}
                    }
                }
                Ok(())
            },
        )?;
        Ok(Self {
            background,
            answers: sender,
            numbers_read: Cell::new(0),
            last_number: RefCell::default(),
            is_paused: Arc::default(),
        })
    }
}

/// Both sides agreed. Saving that and saying so is one step, so the interface always hears about
/// what's in the list. `is_settled` keeps the session going until the other device knows it too.
fn settle(
    device: &Device,
    list: &Path,
    events: &mpsc::Sender<Event>,
    is_settled: &Cell<bool>,
) -> io::Result<()> {
    Paired::load(list)?.add(device.clone())?;
    let _ = events.send(Event::Paired(device.clone()));
    is_settled.set(true);
    Ok(())
}

fn show_number(events: &mpsc::Sender<Event>) -> impl FnOnce(&Device, String) {
    |device, number| {
        let name = device.name.clone();
        let _ = events.send(Event::Number { number, name });
    }
}

/// Opens the port where anyone may ask to pair.
///
/// A computer asks for the same port every time, so that a firewall can let it in. The session
/// before this one can take a moment to let go of it, so this waits for `patience`. If something
/// else keeps the port, any free one has to do: the code or the answer says which one it is, and
/// only a firewall minds the difference.
async fn open_for_anyone(
    address: SocketAddr,
    me: &Identity,
    way: &[u8],
    patience: Duration,
) -> Result<Node> {
    let start = Instant::now();
    loop {
        match Node::open_for_pairing(address, me, Guests::Anyone, way) {
            Err(Error::Io(error)) if error.kind() == io::ErrorKind::AddrInUse => {
                if start.elapsed() >= patience {
                    let any = SocketAddr::new(address.ip(), 0);
                    return Node::open_for_pairing(any, me, Guests::Anyone, way);
                }
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
            result => return result,
        }
    }
}

/// Says so when the port that was asked for went to another program. Asking for port 0 means that
/// any will do, and then there's nothing to say.
fn tell_if_taken(wanted: SocketAddr, port: u16, events: &mpsc::Sender<Event>) {
    if wanted.port() != 0 && wanted.port() != port {
        let _ = events.send(Event::PortTaken);
    }
}

/// Any free port, on the same kind of network as the other device.
fn any_port(other: SocketAddr) -> SocketAddr {
    match other {
        SocketAddr::V4(_) => ([0, 0, 0, 0], 0).into(),
        SocketAddr::V6(_) => ([0u16; 8], 0).into(),
    }
}

/// Waits for a yes or no about one number. Someone can tap "yes" just when that number is replaced
/// by another one, and that yes must not count for a number they never saw.
async fn answer_about(number: u32, answers: &mut Answers) -> bool {
    while let Some((about, accept)) = answers.recv().await {
        if about == number {
            return accept;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use std::{fs, thread};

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

    /// A computer's pairing port is the same every time, so a firewall can let it in. The session
    /// before can still hold it for a moment, and then the next one waits.
    #[test]
    fn a_fixed_pairing_port_is_waited_for() {
        let me = Identity::create().unwrap();
        let held = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
        let address = held.local_addr().unwrap();
        let letting_go = thread::spawn(move || {
            thread::sleep(Duration::from_millis(300));
            drop(held);
        });
        let node = runtime()
            .block_on(open_for_anyone(
                address,
                &me,
                BY_NUMBER,
                Duration::from_secs(5),
            ))
            .unwrap();
        assert_eq!(node.address().unwrap(), address);
        letting_go.join().unwrap();
    }

    /// If something else keeps the port, pairing still works where no firewall is in the way.
    #[test]
    fn a_taken_pairing_port_is_replaced_by_a_free_one() {
        let me = Identity::create().unwrap();
        let held = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
        let address = held.local_addr().unwrap();
        let node = runtime()
            .block_on(open_for_anyone(
                address,
                &me,
                BY_CODE,
                Duration::from_millis(200),
            ))
            .unwrap();
        let opened = node.address().unwrap();
        assert_eq!(opened.ip(), address.ip());
        assert_ne!(opened.port(), address.port());
        assert_ne!(opened.port(), 0);
    }

    /// A session whose port went to another program says so before it shows its code, so an
    /// interface can tell someone behind a firewall why their phone doesn't get through.
    #[test]
    fn a_session_says_when_its_port_was_taken() {
        let folder = std::env::temp_dir().join(format!("syncbridge-taken-{}", std::process::id()));
        let held = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
        let address = held.local_addr().unwrap();
        let show = |address: SocketAddr| {
            let me = Me::test("Laptop");
            Session::show_code(me, address, address.ip(), folder.join("list")).unwrap()
        };
        let told = |session: &Session| {
            let mut was_told = false;
            let code = wait_for(session, |event| match event {
                Event::PortTaken => {
                    was_told = true;
                    None
                }
                Event::Code(code) => Some(code),
                Event::Failed(error) => panic!("{error}"),
                _ => None,
            });
            (was_told, code.address.port())
        };

        let (was_told, port) = told(&show(address));
        assert!(was_told);
        assert_ne!(port, address.port());

        // Its own port, or any port, is nothing to talk about.
        drop(held);
        assert_eq!(told(&show(address)), (false, address.port()));
        let anywhere = SocketAddr::new(address.ip(), 0);
        assert!(!told(&show(anywhere)).0);
    }

    /// The same for a device that lets itself be found: it says so, and then waits as usual.
    #[test]
    fn being_found_on_another_port_is_said_too() {
        let folder = std::env::temp_dir().join(format!("syncbridge-found-{}", std::process::id()));
        let held = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
        let address = held.local_addr().unwrap();
        let me = Me::test("Phone");
        let waiting = Session::be_found(me, Side::Phone, address, folder.join("list")).unwrap();
        let mut was_told = false;
        wait_for(&waiting, |event| match event {
            Event::PortTaken => {
                was_told = true;
                None
            }
            Event::Waiting => Some(()),
            Event::Failed(error) => panic!("{error}"),
            _ => None,
        });
        assert!(was_told);
    }

    /// The Connect screen starts the next session while the one before is still ending. The next
    /// one waits for the port and doesn't move to another.
    #[test]
    fn a_new_code_comes_at_the_same_port() {
        let folder = std::env::temp_dir().join(format!("syncbridge-port-{}", std::process::id()));
        let address = free_address();
        let show = || {
            let me = Me::test("Laptop");
            Session::show_code(me, address, address.ip(), folder.join("list")).unwrap()
        };
        let shown = |event| match event {
            Event::Code(code) => Some(code),
            Event::Failed(error) => panic!("{error}"),
            _ => None,
        };
        let mut showing = show();
        assert_eq!(wait_for(&showing, shown).address, address);
        for _ in 0..3 {
            // The old one still holds the port when the new one asks for it.
            let next = show();
            thread::sleep(Duration::from_millis(250));
            assert!(next.events().next().is_none(), "it took another port");
            drop(showing);
            assert_eq!(wait_for(&next, shown).address, address);
            showing = next;
        }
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

    /// A phone that waits to be found, and how to reach it.
    fn waiting_phone(folder: &std::path::Path) -> (Session, Found) {
        waiting_phone_with(Visits::default(), folder)
    }

    fn waiting_phone_with(visits: Visits, folder: &std::path::Path) -> (Session, Found) {
        let phone = Me::test("Phone");
        let found = Found {
            fingerprint: phone.identity.fingerprint(),
            address: free_address(),
            name: "Phone".into(),
            model: "Test".into(),
        };
        let list = folder.join("phone");
        let waiting =
            Session::be_found_by(visits, phone, Side::Phone, found.address, list).unwrap();
        wait_for(&waiting, |event| {
            matches!(event, Event::Waiting).then_some(())
        });
        (waiting, found)
    }

    fn runtime() -> tokio::runtime::Runtime {
        let mut builder = tokio::runtime::Builder::new_current_thread();
        builder.enable_all().build().unwrap()
    }

    /// Someone in the middle, trying their luck once. Says if they got the random value, which is
    /// all it takes to work out the number. They leave before showing their own value, or after.
    async fn try_luck(found: &Found, reveals: bool) -> bool {
        let me = Me::test("Trickster");
        let guests = Guests::Only(vec![found.fingerprint]);
        let node = Node::open_for_pairing(HERE, &me.identity, guests, BY_NUMBER).unwrap();
        let connection = node.connect(found.address).await.unwrap();
        let (mut to, mut from) = connection.0.open_bi().await.unwrap();
        let mine = [7; 32];
        to.write_all(blake3::hash(&mine).as_bytes()).await.unwrap();
        me.introduce(&mut to).await.unwrap();
        let theirs = super::super::protocol::read_random(&mut from);
        let theirs = tokio::time::timeout(Duration::from_secs(1), theirs).await;
        let got_it = matches!(theirs, Ok(Ok(_)));
        if got_it && reveals {
            to.write_all(&mine).await.unwrap();
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        node.close().await;
        got_it
    }

    #[test]
    fn someone_who_keeps_trying_gets_five_tries() {
        for reveals in [false, true] {
            let name = format!("syncbridge-tries-{reveals}-{}", std::process::id());
            let (waiting, found) = waiting_phone(&std::env::temp_dir().join(name));
            assert!(!waiting.is_paused());
            let tries = [(); 8].map(|()| runtime().block_on(try_luck(&found, reveals)));
            let expected = [true, true, true, true, true, false, false, false];
            assert_eq!(tries, expected, "reveals: {reveals}");
            assert!(waiting.is_paused());
            let numbers = waiting.events().filter_map(|event| match event {
                Event::Number { .. } => Some(()),
                _ => None,
            });
            assert_eq!(numbers.count(), if reveals { 5 } else { 0 });
        }
    }

    #[test]
    fn a_real_device_gets_in_after_four_that_left() {
        let folder = std::env::temp_dir().join(format!("syncbridge-fifth-{}", std::process::id()));
        let (waiting, found) = waiting_phone(&folder);
        for _ in 0..4 {
            assert!(runtime().block_on(try_luck(&found, false)));
        }
        let asking = Session::ask(Me::test("Laptop"), found, folder.join("laptop")).unwrap();
        assert_eq!(wait_for(&asking, number).0, wait_for(&waiting, number).0);
    }

    #[test]
    fn the_pause_ends() {
        let folder = std::env::temp_dir().join(format!("syncbridge-pause-{}", std::process::id()));
        let visits = Visits::new(2, Duration::from_secs(3));
        let (waiting, found) = waiting_phone_with(visits, &folder);
        // The third leaves without an answer, and that doesn't use up a visit.
        let tries = [(); 3].map(|()| runtime().block_on(try_luck(&found, false)));
        assert_eq!(tries, [true, true, false]);
        assert!(waiting.is_paused());
        let start = Instant::now();
        while waiting.is_paused() {
            assert!(start.elapsed() < Duration::from_secs(5), "still paused");
            thread::sleep(Duration::from_millis(5));
        }
        let tries = [(); 2].map(|()| runtime().block_on(try_luck(&found, false)));
        assert_eq!(tries, [true, true]);
    }

    fn number(event: Event) -> Option<(String, String)> {
        match event {
            Event::Number { number, name } => Some((number, name)),
            Event::Failed(error) => panic!("{error}"),
            _ => None,
        }
    }

    #[test]
    fn silent_visitors_do_not_keep_the_real_one_out() {
        let folder = std::env::temp_dir().join(format!("syncbridge-silent-{}", std::process::id()));
        let (waiting, found) = waiting_phone(&folder);
        let runtime = runtime();
        // They connect, and that's all they do.
        let silent = [(); 5].map(|()| {
            runtime.block_on(async {
                let guests = Guests::Only(vec![found.fingerprint]);
                let me = Identity::create().unwrap();
                let node = Node::open_for_pairing(HERE, &me, guests, BY_NUMBER).unwrap();
                let connection = node.connect(found.address).await.unwrap();
                (node, connection)
            })
        });

        let start = Instant::now();
        let asking =
            Session::ask(Me::test("Laptop"), found.clone(), folder.join("laptop")).unwrap();
        let (at_laptop, _) = wait_for(&asking, number);
        let (at_phone, name) = wait_for(&waiting, number);
        assert!(start.elapsed() < Duration::from_secs(3), "had to wait");
        assert_eq!((at_laptop, &*name), (at_phone, "Laptop"));

        // The silent ones leave while the number is showing. That's no reason to take it away.
        runtime.block_on(async {
            for (node, _connection) in &silent {
                node.close().await;
            }
        });
        thread::sleep(Duration::from_millis(200));
        assert_eq!(waiting.events().count(), 0);
        asking.answer(true);
        waiting.answer(true);
        let paired = wait_for(&waiting, |event| match event {
            Event::Paired(device) => Some(device),
            Event::Failed(error) => panic!("{error}"),
            _ => None,
        });
        assert_eq!(paired.name, "Laptop");
        drop((asking, waiting));
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn numbers_are_shown_one_at_a_time() {
        let folder = std::env::temp_dir().join(format!("syncbridge-line-{}", std::process::id()));
        let (waiting, found) = waiting_phone(&folder);
        let ask =
            |name: &str| Session::ask(Me::test(name), found.clone(), folder.join(name)).unwrap();
        let first = ask("First");
        wait_for(&first, number);
        assert_eq!(wait_for(&waiting, number).1, "First");

        // The second one is in line, and neither side has a number for it yet.
        let second = ask("Second");
        thread::sleep(Duration::from_millis(500));
        assert_eq!(second.events().count() + waiting.events().count(), 0);

        // The first one leaves, and its yes comes too late. It must not count for the second one,
        // which nobody has looked at yet.
        drop(first);
        wait_for(&second, number);
        second.answer(true);
        thread::sleep(Duration::from_millis(100));
        waiting.answer(true);
        thread::sleep(Duration::from_millis(300));
        let events: Vec<_> = waiting.events().collect();
        assert!(
            matches!(&events[..], [Event::Failed(_), Event::Number { name, .. }] if name == "Second"),
            "{events:?}"
        );

        waiting.answer(true);
        for session in [&waiting, &second] {
            wait_for(session, |event| {
                matches!(event, Event::Paired(_)).then_some(())
            });
        }
        drop((second, waiting));
        fs::remove_dir_all(folder).unwrap();
    }
}
