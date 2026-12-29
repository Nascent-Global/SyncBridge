//! Finding devices on the local network.
//!
//! There are two questions. Both go to a multicast address, on every network this device is on,
//! and are answered directly.
//!
//! 1. "Which phones are here?", or computers. Devices that can be paired with right now answer
//!    with their name. The question says nothing about who is asking.
//! 2. "Where are you?", for a device that's already paired but has moved. See `ask_paired`. Only
//!    that device recognises it, and neither the question nor the answer names anyone.
//!
//! Anyone on the network can answer, so an answer proves nothing. Trust comes from pairing, and
//! from the fingerprint that every connection checks.

use std::collections::VecDeque;
use std::io;
use std::net::{IpAddr, Ipv4Addr, SocketAddr, UdpSocket};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use super::pairing::random;
use super::{Fingerprint, Me, Side, networks, text};

const GROUP: Ipv4Addr = Ipv4Addr::new(239, 255, 83, 66);

const START: &str = "SYNCBRIDGE 1";

const ASK_EVERY: Duration = Duration::from_secs(2);
/// Someone is waiting for this one, and it only goes on for a few seconds.
const ASK_PAIRED_EVERY: Duration = Duration::from_secs(1);
/// Long enough to miss a couple of answers on bad Wi-Fi.
const FORGET_AFTER: Duration = Duration::from_secs(7);
/// How often to see if there's a new network to listen on, like a hotspot that was switched on.
const CHECK_NETWORKS_EVERY: Duration = Duration::from_secs(3);
/// How quickly a search notices that it should stop, and how long to wait when something is wrong.
const NOTICE: Duration = Duration::from_millis(100);
const MAX_FOUND: usize = 32;
const MAX_TEXT: usize = 60;

impl Side {
    /// Where this kind of device listens for questions. Two ports, so that a phone and a computer
    /// can both be tried on one machine.
    pub(super) fn question_port(self) -> u16 {
        match self {
            Side::Phone => 48369,
            Side::Computer => 48368,
        }
    }

    /// Where to ask this kind of device something.
    pub(super) fn everyone(self) -> SocketAddr {
        (GROUP, self.question_port()).into()
    }

    fn word(self) -> &'static str {
        match self {
            Side::Phone => "PHONE",
            Side::Computer => "COMPUTER",
        }
    }
}

/// A device that answered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    /// What it claims. Pairing checks whether it's true.
    pub fingerprint: Fingerprint,
    /// Where it can be paired with.
    pub address: SocketAddr,
    pub name: String,
    pub model: String,
}

/// Asks questions, and hears the answers.
struct Asker {
    socket: UdpSocket,
    target: SocketAddr,
}

impl Asker {
    fn new(target: SocketAddr) -> io::Result<Self> {
        let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0))?;
        // Stay on this network, and don't go through a router.
        socket.set_multicast_ttl_v4(1)?;
        socket.set_read_timeout(Some(NOTICE))?;
        Ok(Self { socket, target })
    }

    /// Asks on every network. The result is about the main one.
    fn ask(&self, question: &str) -> io::Result<()> {
        let send = || self.socket.send_to(question.as_bytes(), self.target);
        if !self.target.ip().is_multicast() {
            return send().map(|_| ());
        }
        networks::ask_on(&self.socket, Ipv4Addr::UNSPECIFIED)?;
        let main = send().map(|_| ());
        // The main one gets it twice, which is harmless. A phone with a hotspot has another one
        // that only this reaches.
        for own_address in networks::own_addresses().unwrap_or_default() {
            if networks::ask_on(&self.socket, own_address).is_ok() {
                let _ = send();
            }
        }
        main
    }

    /// Waits a moment for an answer, and says which address it came from.
    fn hear<T>(&self, read: impl FnOnce(&[u8], IpAddr) -> Option<T>) -> Option<T> {
        let mut buffer = [0; 1024];
        match self.socket.recv_from(&mut buffer) {
            Ok((length, from)) => read(&buffer[..length], from.ip()),
            Err(error) => {
                if !is_timeout(&error) {
                    thread::sleep(NOTICE);
                }
                None
            }
        }
    }
}

/// Looks for phones or computers in the background until it's dropped.
pub struct Search {
    state: Arc<Mutex<State>>,
    _running: Running,
}

#[derive(Default)]
struct State {
    /// In the order they were found, with when they last answered.
    found: Vec<(Found, Instant)>,
    blocked: bool,
}

impl Search {
    pub fn start(wanted: Side) -> io::Result<Self> {
        Self::ask(wanted, wanted.everyone(), ASK_EVERY, FORGET_AFTER)
    }

    fn ask(
        wanted: Side,
        target: SocketAddr,
        every: Duration,
        forget_after: Duration,
    ) -> io::Result<Self> {
        let asker = Asker::new(target)?;
        let state = Arc::<Mutex<State>>::default();
        let shared = state.clone();
        let mut last_asked: Option<Instant> = None;
        let running = Running::start("search", move || {
            if last_asked.is_none_or(|at| at.elapsed() >= every) {
                let sent = asker.ask(&question(wanted));
                lock(&shared).blocked = sent.is_err();
                last_asked = Some(Instant::now());
            }
            let answer = asker.hear(|bytes, from| read_answer(wanted, bytes, from));
            let mut state = lock(&shared);
            if let Some(found) = answer {
                state.remember(found);
            }
            state
                .found
                .retain(|(_, seen)| seen.elapsed() < forget_after);
        })?;
        Ok(Self {
            state,
            _running: running,
        })
    }

    /// Devices that answered recently, in the order they were found.
    pub fn devices(&self) -> Vec<Found> {
        let state = lock(&self.state);
        state.found.iter().map(|(found, _)| found.clone()).collect()
    }

    /// True when the network can't be searched: no connection, or no permission.
    pub fn is_blocked(&self) -> bool {
        lock(&self.state).blocked
    }
}

impl State {
    fn remember(&mut self, found: Found) {
        let known = self
            .found
            .iter_mut()
            .find(|(known, _)| known.fingerprint == found.fingerprint);
        if let Some(known) = known {
            *known = (found, Instant::now());
        } else if self.found.len() < MAX_FOUND {
            self.found.push((found, Instant::now()));
        }
    }
}

fn lock(state: &Mutex<State>) -> MutexGuard<'_, State> {
    state.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Asks where a paired device is, until it's dropped.
///
/// The question is a random value and a hash of that value with both fingerprints. Only a device
/// that knows both can tell what it means, and the next question looks completely different. The
/// answer works the same way.
///
/// Fingerprints aren't secret: someone who already learned both of them could recognise the
/// question too. It gives nothing away to anyone else, and nobody can use it to get in.
pub(super) struct AskPaired {
    _running: Running,
}

impl AskPaired {
    /// `found` hears every address where the device says it is.
    pub fn start(
        target: SocketAddr,
        me: Fingerprint,
        wanted: Fingerprint,
        found: impl Fn(SocketAddr) + Send + 'static,
    ) -> io::Result<Self> {
        let asker = Asker::new(target)?;
        let mut last_asked: Option<Instant> = None;
        // An answer can come in after the next question went out.
        let mut asked = Vec::new();
        let running = Running::start("ask paired", move || {
            if last_asked.is_none_or(|at| at.elapsed() >= ASK_PAIRED_EVERY) {
                last_asked = Some(Instant::now());
                if let Ok(value) = random() {
                    let _ = asker.ask(&write_where(me, wanted, value));
                    asked.push(value);
                }
            }
            let answer = asker.hear(|bytes, from| {
                let port = asked
                    .iter()
                    .find_map(|value| read_here(wanted, me, value, bytes))?;
                Some(SocketAddr::new(from, port))
            });
            if let Some(address) = answer {
                found(address);
            }
        })?;
        Ok(Self { _running: running })
    }
}

/// Answers questions until it's dropped.
pub(super) struct Beacon {
    _running: Running,
}

impl Beacon {
    /// Lets anyone find this device, to pair with it. `port` is where it waits for that.
    pub fn for_everyone(side: Side, me: &Me, port: u16) -> io::Result<Self> {
        Self::listen(side, reply_to_everyone(side, me, port))
    }

    /// Lets only one paired device find this one. `port` is where it waits for connections.
    pub fn for_paired(
        side: Side,
        me: Fingerprint,
        paired: Fingerprint,
        port: u16,
    ) -> io::Result<Self> {
        Self::listen(side, reply_to_paired(me, paired, port))
    }

    fn listen(
        side: Side,
        mut reply: impl FnMut(&[u8]) -> Option<String> + Send + 'static,
    ) -> io::Result<Self> {
        let mut socket: Option<UdpSocket> = None;
        let mut checked = Instant::now();
        let mut running = Running::start("beacon", move || {
            // The port can still be in use for a moment, by the beacon before this one.
            let Some(open) = &socket else {
                socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, side.question_port())).ok();
                match &socket {
                    Some(socket) => join_networks(socket),
                    None => thread::sleep(NOTICE),
                }
                checked = Instant::now();
                return;
            };
            let left = CHECK_NETWORKS_EVERY.saturating_sub(checked.elapsed());
            if left.is_zero() {
                checked = Instant::now();
                join_networks(open);
                return;
            }
            // Sleeps until there's a question, or until it's time to look for networks again.
            if open.set_read_timeout(Some(left)).is_err() {
                thread::sleep(NOTICE);
            }
            answer_next(open, &mut reply);
        })?;
        running.wake = Some((Ipv4Addr::LOCALHOST, side.question_port()).into());
        Ok(Self { _running: running })
    }

    /// Only hears questions that are sent straight to `socket`.
    #[cfg(test)]
    pub fn on(
        socket: UdpSocket,
        mut reply: impl FnMut(&[u8]) -> Option<String> + Send + 'static,
    ) -> io::Result<Self> {
        let address = socket.local_addr()?;
        let mut running = Running::start("beacon", move || answer_next(&socket, &mut reply))?;
        running.wake = Some(address);
        Ok(Self { _running: running })
    }
}

/// Networks it already listens on report an error, which is fine.
fn join_networks(socket: &UdpSocket) {
    let _ = socket.join_multicast_v4(&GROUP, &Ipv4Addr::UNSPECIFIED);
    for own_address in networks::own_addresses().unwrap_or_default() {
        let _ = socket.join_multicast_v4(&GROUP, &own_address);
    }
}

fn answer_next(socket: &UdpSocket, reply: &mut impl FnMut(&[u8]) -> Option<String>) {
    let mut buffer = [0; 1024];
    match socket.recv_from(&mut buffer) {
        Ok((length, from)) => {
            if let Some(answer) = reply(&buffer[..length]) {
                // If it's lost, the other device asks again soon.
                let _ = socket.send_to(answer.as_bytes(), from);
            }
        }
        Err(error) if is_timeout(&error) => {}
        Err(_) => thread::sleep(NOTICE),
    }
}

/// A background thread that repeats something short until it's dropped.
struct Running {
    stop: Arc<AtomicBool>,
    /// Where the thread waits for something to arrive, if it can wait there for long.
    wake: Option<SocketAddr>,
}

impl Running {
    fn start(name: &str, mut repeat: impl FnMut() + Send + 'static) -> io::Result<Self> {
        let stop = Arc::<AtomicBool>::default();
        let stopped = stop.clone();
        thread::Builder::new().name(name.into()).spawn(move || {
            while !stopped.load(Ordering::Relaxed) {
                repeat();
            }
        })?;
        Ok(Self { stop, wake: None })
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        // An empty message from this device to itself ends the wait, so the thread sees that it
        // should stop. Without it that would still happen, only a few seconds later.
        if let Some(address) = self.wake {
            let _ = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0))
                .and_then(|socket| socket.send_to(&[], address));
        }
    }
}

fn is_timeout(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
    )
}

fn question(wanted: Side) -> String {
    format!("{START} SEARCH {}", wanted.word())
}

fn reply_to_everyone(
    side: Side,
    me: &Me,
    port: u16,
) -> impl FnMut(&[u8]) -> Option<String> + Send + 'static {
    let answer = write_answer(side, me.identity.fingerprint(), port, &me.name, &me.model);
    let question = question(side);
    move |asked| (asked == question.as_bytes()).then(|| answer.clone())
}

fn write_answer(side: Side, me: Fingerprint, port: u16, name: &str, model: &str) -> String {
    format!("{START} {}\n{me}\n{port}\n{name}\n{model}", side.word())
}

fn read_answer(wanted: Side, bytes: &[u8], address: IpAddr) -> Option<Found> {
    let mut lines = std::str::from_utf8(bytes).ok()?.lines();
    let kind = lines.next()?.strip_prefix(START)?.strip_prefix(' ')?;
    if kind != wanted.word() {
        return None;
    }
    let fingerprint = lines.next()?.parse().ok()?;
    let port = lines.next()?.parse().ok()?;
    let mut text = || {
        let clean = |c: &char| !c.is_control();
        let text: String = lines.next()?.chars().filter(clean).take(MAX_TEXT).collect();
        let text = text.trim();
        (!text.is_empty()).then(|| text.to_owned())
    };
    Some(Found {
        fingerprint,
        address: SocketAddr::new(address, port),
        name: text()?,
        model: text()?,
    })
}

pub(super) fn reply_to_paired(
    me: Fingerprint,
    paired: Fingerprint,
    port: u16,
) -> impl FnMut(&[u8]) -> Option<String> + Send + 'static {
    const REMEMBER: usize = 64;
    let mut answered = VecDeque::new();
    move |asked| {
        let value = read_where(paired, me, asked)?;
        // Someone could repeat a question they overheard, to see if this device is here.
        if answered.contains(&value) {
            return None;
        }
        answered.push_back(value);
        if answered.len() > REMEMBER {
            answered.pop_front();
        }
        Some(write_here(me, paired, &value, port))
    }
}

/// Only someone who knows both fingerprints can make this, or recognise it.
fn mark(kind: &str, from: Fingerprint, to: Fingerprint, value: &[u8; 32], port: u16) -> String {
    let mut hasher = blake3::Hasher::new_derive_key(kind);
    for part in [from.as_bytes(), to.as_bytes(), value] {
        hasher.update(part);
    }
    hasher.update(&port.to_be_bytes());
    text::encode(hasher.finalize().as_bytes())
}

const WHERE: &str = "syncbridge 2026 where are you";
const HERE: &str = "syncbridge 2026 here I am";

fn write_where(me: Fingerprint, wanted: Fingerprint, value: [u8; 32]) -> String {
    let mark = mark(WHERE, me, wanted, &value, 0);
    format!("{START} WHERE\n{}\n{mark}", text::encode(&value))
}

/// The random value, if `from` is looking for `me`.
fn read_where(from: Fingerprint, me: Fingerprint, bytes: &[u8]) -> Option<[u8; 32]> {
    let rest = std::str::from_utf8(bytes).ok()?.strip_prefix(START)?;
    let (value, told) = rest.strip_prefix(" WHERE\n")?.split_once('\n')?;
    let value = text::decode(value)?;
    (told == mark(WHERE, from, me, &value, 0)).then_some(value)
}

fn write_here(me: Fingerprint, asked_by: Fingerprint, value: &[u8; 32], port: u16) -> String {
    let mark = mark(HERE, me, asked_by, value, port);
    format!("{START} HERE\n{port}\n{mark}")
}

/// The port where `from` is waiting, if this really answers the question with `value`.
fn read_here(from: Fingerprint, me: Fingerprint, value: &[u8; 32], bytes: &[u8]) -> Option<u16> {
    let rest = std::str::from_utf8(bytes).ok()?.strip_prefix(START)?;
    let (port, told) = rest.strip_prefix(" HERE\n")?.split_once('\n')?;
    let port = port.parse().ok()?;
    (told == mark(HERE, from, me, value, port)).then_some(port)
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc;

    use super::super::Identity;
    use super::*;

    const LOCAL: IpAddr = IpAddr::V4(Ipv4Addr::LOCALHOST);

    fn someone() -> Fingerprint {
        Identity::create().unwrap().fingerprint()
    }

    /// What a firewall is told to let in is every port a computer listens on, and none of a
    /// phone's, so both can still be tried on one machine.
    #[test]
    fn a_computer_has_four_ports_of_its_own() {
        use super::super::{PAIRING_BY_CODE, PAIRING_BY_NUMBER, computer_ports};
        let ports = computer_ports();
        let (computer, phone) = (Side::Computer, Side::Phone);
        for port in [
            computer.question_port(),
            computer.port(),
            PAIRING_BY_NUMBER,
            PAIRING_BY_CODE,
        ] {
            assert_eq!(ports.iter().filter(|other| **other == port).count(), 1);
        }
        // Linux hands out the ports from 32768 on to whoever needs one for a moment.
        // And below 1024 only an administrator's programs may listen.
        for port in [PAIRING_BY_NUMBER, PAIRING_BY_CODE] {
            assert!((1024..32768).contains(&port), "{port}");
        }
        // The CLI shows its code on 48370.
        for taken in [phone.question_port(), phone.port(), 48370] {
            assert!(!ports.contains(&taken), "{taken}");
        }
    }

    fn local_socket() -> (UdpSocket, SocketAddr) {
        let socket = UdpSocket::bind((LOCAL, 0)).unwrap();
        let address = socket.local_addr().unwrap();
        (socket, address)
    }

    #[test]
    fn reads_what_it_writes() {
        let me = someone();
        for side in [Side::Phone, Side::Computer] {
            let answer = write_answer(side, me, 99, "Zoë’s phone", "Test");
            let found = read_answer(side, answer.as_bytes(), LOCAL).unwrap();
            assert_eq!((found.fingerprint, found.address), (me, (LOCAL, 99).into()));
            assert_eq!((&*found.name, &*found.model), ("Zoë’s phone", "Test"));
            // Someone looking for a phone doesn't want a computer.
            assert_eq!(read_answer(side.other(), answer.as_bytes(), LOCAL), None);
        }
    }

    #[test]
    fn ignores_junk() {
        let me = someone();
        let answer = "SYNCBRIDGE 1 PHONE";
        for junk in [
            String::new(),
            "hello".into(),
            question(Side::Phone),
            answer.into(),
            format!("{answer}\n{me}\n99\nName"),
            format!("{answer}\n{me}\n99\n \nModel"),
            format!("{answer}\n{me}\n99999\nName\nModel"),
            format!("{answer}\nabc\n99\nName\nModel"),
        ] {
            let read = read_answer(Side::Phone, junk.as_bytes(), LOCAL);
            assert_eq!(read, None, "{junk:?}");
        }
        assert_eq!(read_answer(Side::Phone, &[0xff, 0xfe], LOCAL), None);
        let name = format!("\u{7}{}", "x".repeat(500));
        let long = write_answer(Side::Phone, me, 99, &name, "Test");
        assert_eq!(
            read_answer(Side::Phone, long.as_bytes(), LOCAL)
                .unwrap()
                .name,
            "x".repeat(MAX_TEXT)
        );
    }

    #[test]
    fn remembers_each_device_once() {
        let mut state = State::default();
        let found = |fingerprint, name: &str| Found {
            fingerprint,
            address: (LOCAL, 99).into(),
            name: name.into(),
            model: "Test".into(),
        };
        let (a, b) = (someone(), someone());
        state.remember(found(a, "Old name"));
        state.remember(found(b, "Other"));
        state.remember(found(a, "New name"));
        let names: Vec<_> = state.found.iter().map(|(found, _)| &*found.name).collect();
        assert_eq!(names, ["New name", "Other"]);
        for _ in 0..MAX_FOUND + 5 {
            state.remember(found(someone(), "Flood"));
        }
        assert_eq!(state.found.len(), MAX_FOUND);
    }

    #[test]
    fn finds_devices_and_forgets_them_when_they_leave() {
        for side in [Side::Phone, Side::Computer] {
            let (socket, target) = local_socket();
            let reply = reply_to_everyone(side, &Me::test("Mine"), 99);
            let beacon = Beacon::on(socket, reply).unwrap();
            let (every, forget) = (Duration::from_millis(50), Duration::from_millis(400));
            let search = Search::ask(side, target, every, forget).unwrap();
            let wait_for = |count| {
                let start = Instant::now();
                while search.devices().len() != count {
                    assert!(start.elapsed() < Duration::from_secs(5), "waited too long");
                    thread::sleep(Duration::from_millis(10));
                }
            };
            wait_for(1);
            assert_eq!(search.devices()[0].name, "Mine");
            assert!(!search.is_blocked());
            drop(beacon);
            wait_for(0);
        }
    }

    #[test]
    fn a_beacon_stops_right_away() {
        // The reply is dropped together with the thread, and this notices.
        let sign_of_life = || {
            let alive = Arc::new(());
            let watch = Arc::downgrade(&alive);
            let reply = move |_: &[u8]| {
                let _ = &alive;
                None
            };
            (reply, watch)
        };
        let (on_socket, socket_watch) = sign_of_life();
        let (on_network, network_watch) = sign_of_life();
        let beacons = [
            Beacon::on(local_socket().0, on_socket).unwrap(),
            Beacon::listen(Side::Phone, on_network).unwrap(),
        ];
        // Long enough for both to be waiting.
        thread::sleep(Duration::from_millis(300));
        assert!(socket_watch.upgrade().is_some() && network_watch.upgrade().is_some());
        drop(beacons);
        let start = Instant::now();
        while socket_watch.strong_count() + network_watch.strong_count() > 0 {
            assert!(start.elapsed() < Duration::from_secs(1), "still running");
            thread::sleep(Duration::from_millis(5));
        }
    }

    #[test]
    fn a_paired_device_says_where_it_is() {
        let (me, phone) = (someone(), someone());
        let (socket, target) = local_socket();
        let _beacon = Beacon::on(socket, reply_to_paired(phone, me, 4321)).unwrap();
        let (found, addresses) = mpsc::channel();
        let _asking = AskPaired::start(target, me, phone, move |address| {
            let _ = found.send(address);
        })
        .unwrap();
        let address = addresses.recv_timeout(Duration::from_secs(5)).unwrap();
        assert_eq!(address, (LOCAL, 4321).into());
    }

    #[test]
    fn nobody_else_learns_anything_from_the_question() {
        let (me, phone, stranger) = (someone(), someone(), someone());
        let asked = write_where(me, phone, [1; 32]);

        // It names nobody, in any form, and never looks the same twice.
        for fingerprint in [me, phone] {
            assert!(!asked.contains(&fingerprint.to_string()));
            assert!(!asked.contains(&text::encode(fingerprint.as_bytes())));
        }
        let again = write_where(me, phone, [2; 32]);
        for (a, b) in asked.lines().zip(again.lines()).skip(1) {
            assert_ne!(a, b);
        }

        // Only the right device answers, only to the right one, and only once.
        assert!(reply_to_paired(stranger, me, 99)(asked.as_bytes()).is_none());
        assert!(reply_to_paired(phone, stranger, 99)(asked.as_bytes()).is_none());
        let mut reply = reply_to_paired(phone, me, 99);
        let answer = reply(asked.as_bytes()).unwrap();
        assert!(reply(asked.as_bytes()).is_none());
        assert!(!answer.contains(&phone.to_string()));

        // An answer from someone else, to another question, or with another port doesn't count.
        let read = |from, value, answer: &str| read_here(from, me, &value, answer.as_bytes());
        assert_eq!(read(phone, [1; 32], &answer), Some(99));
        assert_eq!(read(stranger, [1; 32], &answer), None);
        assert_eq!(read(phone, [2; 32], &answer), None);
        assert_eq!(
            read(phone, [1; 32], &answer.replace("\n99\n", "\n98\n")),
            None
        );
        for junk in ["", "SYNCBRIDGE 1 WHERE", "SYNCBRIDGE 1 WHERE\nabc\nabc"] {
            assert!(reply(junk.as_bytes()).is_none());
        }
    }
}
