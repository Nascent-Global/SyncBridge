//! Pairing with a device from the list: both screens show a number, and people compare them.
//!
//! The number is made from both certificates, so someone in the middle would cause two different
//! numbers. They could still try many random values until the numbers match by luck, so the
//! computer first sends a hash of its random value. That locks it in: neither side can pick its
//! value after seeing the other's.
//!
//! One hole is left: whoever goes first knows the number before the other side sees it, and can
//! leave and come back for a better one. So only a few visits are allowed: see `Visits`.
//!
//! 1. Computer: hash of its random value, name, model
//! 2. Phone:    its random value, name, model
//! 3. Computer: its random value
//! 4. Both show the number, and both send YES or NO
//!
//! This is written for a computer that picked a phone from its list. When a phone picks a computer,
//! they swap places: whoever asks goes first.

use std::collections::VecDeque;
use std::future::Future;
use std::pin::pin;
use std::time::Duration;

use quinn::{RecvStream, SendStream};
use tokio::sync::mpsc;
use tokio::task::JoinSet;
use tokio::time::{Instant, timeout};

use super::pairing::{device, random};
use super::{Connection, Device, Error, Fingerprint, Me, Node, Result, protocol};

/// For everything that doesn't wait for a person.
const PATIENCE: Duration = Duration::from_secs(10);

/// How long the other device gets to show the random value it locked in. It does that by itself, and
/// everyone behind it in line has to wait. So this is shorter than `PATIENCE`, which is all the
/// time that they have.
const TIME_TO_REVEAL: Duration = Duration::from_secs(5);

/// Visitors to listen to at the same time, with the ones waiting in line. More would only come from
/// someone playing tricks.
const MAX_VISITORS: usize = 16;

/// How many visitors get our random value in how much time. The time is longer than any number
/// stays on a screen, and few people need five tries in three minutes.
const MAX_VISITS: usize = 5;
const VISITS_PER: Duration = Duration::from_secs(3 * 60);

/// How long people get to compare.
const TIME_TO_COMPARE: Duration = Duration::from_secs(2 * 60);

/// The side that picked the other one from its list. `show` gets that device and the number. `save`
/// runs the moment both people have agreed, before anything else is waited for.
pub(super) async fn ask(
    connection: &Connection,
    me: &Me,
    show: impl FnOnce(&Device, String),
    agree: impl Future<Output = bool>,
    save: impl FnOnce(&Device) -> std::io::Result<()>,
) -> Result<Device> {
    let greeting = async {
        let (mut to, mut from) = connection.0.open_bi().await?;
        let mine = random()?;
        to.write_all(blake3::hash(&mine).as_bytes()).await?;
        me.introduce(&mut to).await?;
        let theirs = protocol::read_random(&mut from).await?;
        let phone = device(connection, &mut from).await?;
        to.write_all(&mine).await?;
        let number = number(me.identity.fingerprint(), phone.fingerprint, mine, theirs);
        Ok::<_, Error>((to, from, phone, number))
    };
    let (to, from, phone, number) = timeout(PATIENCE, greeting)
        .await
        .map_err(|_| Error::NoAnswer)??;
    show(&phone, number);
    compare(to, from, agree, || save(&phone)).await?;
    Ok(phone)
}

/// Counts visits, and says when there were too many.
///
/// Someone in the middle wants the numbers on both screens to be the same. While one screen shows
/// its number, they could visit the other device again and again, work out the number of each visit,
/// and only stay for one that fits. Hundreds of tries a second would make that likely enough to
/// worry about. A handful in all doesn't. Every visit counts, whatever became of it: hanging up,
/// and showing a number and then leaving, are both a try.
pub(super) struct Visits {
    most: usize,
    per: Duration,
    /// When the latest ones started, oldest first.
    started: VecDeque<Instant>,
}

impl Default for Visits {
    fn default() -> Self {
        Self::new(MAX_VISITS, VISITS_PER)
    }
}

impl Visits {
    pub fn new(most: usize, per: Duration) -> Self {
        Self {
            most,
            per,
            started: VecDeque::new(),
        }
    }

    /// How long until the next visitor may be answered. `None` means right now.
    pub fn pause(&mut self) -> Option<Duration> {
        self.started.retain(|started| started.elapsed() < self.per);
        let oldest = self
            .started
            .front()
            .filter(|_| self.started.len() >= self.most)?;
        Some(self.per.saturating_sub(oldest.elapsed()))
    }

    /// Call this before the visitor gets our random value.
    pub fn count(&mut self) {
        self.started.push_back(Instant::now());
    }
}

/// Someone who asked to pair and locked in their random value. They don't have ours yet.
pub(super) struct Visitor {
    connection: Connection,
    to: SendStream,
    from: RecvStream,
    locked_in: [u8; 32],
    computer: Device,
}

impl Visitor {
    /// Gave up while waiting in line.
    pub fn has_left(&self) -> bool {
        self.connection.0.close_reason().is_some()
    }
}

/// Listens to everyone who connects at the same time, so one who says nothing doesn't hold up the
/// real device. Whoever asks to pair goes to `line`, to be answered one by one. It's not a cure for
/// everything: `MAX_VISITORS` silent ones together still fill all places, for as long as `PATIENCE`.
pub(super) async fn greet(node: &Node, line: mpsc::Sender<Visitor>) {
    let mut visitors = JoinSet::new();
    loop {
        tokio::select! {
            connection = node.accept(), if visitors.len() < MAX_VISITORS => {
                let Some(connection) = connection else { return };
                let line = line.clone();
                let wait = async move {
                    let visitor = hear(&connection).await?;
                    tokio::select! {
                        _ = line.send(visitor) => {}
                        () = connection.closed() => {}
                    }
                    Ok::<_, Error>(())
                };
                // The other device gives up after this long too, so nobody stays in line for ever.
                visitors.spawn(timeout(PATIENCE, wait));
            }
            Some(_) = visitors.join_next() => {}
        }
    }
}

/// The first step of someone who asks to pair. Nothing is said back yet.
async fn hear(connection: &Connection) -> Result<Visitor> {
    let (to, mut from) = connection.0.accept_bi().await?;
    let locked_in = protocol::read_random(&mut from).await?;
    let computer = device(connection, &mut from).await?;
    Ok(Visitor {
        connection: connection.clone(),
        to,
        from,
        locked_in,
        computer,
    })
}

/// The side that was picked. Finish with one visitor before answering the next.
///
/// That's not only because people can compare just one number at a time. Our random value is what
/// makes the number, so a visitor who has it knows the number before anyone sees it. Someone in the
/// middle who had many of them at once could pick the visit whose number happens to match.
pub(super) async fn answer(
    visitor: Visitor,
    me: &Me,
    show: impl FnOnce(&Device, String),
    agree: impl Future<Output = bool>,
    save: impl FnOnce(&Device) -> std::io::Result<()>,
) -> Result<Device> {
    let Visitor {
        connection: _connection,
        mut to,
        mut from,
        locked_in,
        computer,
    } = visitor;
    let reveal = async {
        let mine = random()?;
        to.write_all(&mine).await?;
        me.introduce(&mut to).await?;
        let theirs = protocol::read_random(&mut from).await?;
        if blake3::hash(&theirs) != locked_in {
            return Err(Error::NotTrusted);
        }
        Ok(number(
            computer.fingerprint,
            me.identity.fingerprint(),
            theirs,
            mine,
        ))
    };
    let number = timeout(TIME_TO_REVEAL, reveal)
        .await
        .map_err(|_| Error::NoAnswer)??;
    show(&computer, number);
    compare(to, from, agree, || save(&computer)).await?;
    Ok(computer)
}

/// Waits until both people say yes, and then saves that. One no is enough to stop.
async fn compare(
    mut to: quinn::SendStream,
    mut from: quinn::RecvStream,
    agree: impl Future<Output = bool>,
    save: impl FnOnce() -> std::io::Result<()>,
) -> Result<()> {
    let both = async {
        let mut agree = pin!(agree);
        let (mut we_agree, mut they_agree) = (false, false);
        while !(we_agree && they_agree) {
            tokio::select! {
                yes = &mut agree, if !we_agree => {
                    protocol::write_answer(&mut to, yes).await?;
                    we_agree = yes;
                    if !yes {
                        break;
                    }
                }
                // An answer is one byte, so nothing is lost when the other arm wins and this
                // starts to read anew.
                answer = protocol::read_answer(&mut from) => {
                    // It goes on listening after their yes. Nothing more is due then, so the only
                    // thing to hear is that they left. Without this, the yes of a device that's
                    // gone would stay good for as long as our person takes, and its number would
                    // stay on the screen.
                    if they_agree {
                        return Err(Error::Cancelled);
                    }
                    they_agree = answer?;
                    if !they_agree {
                        break;
                    }
                }
            }
        }
        Ok::<_, Error>(we_agree && they_agree)
    };
    let both = timeout(TIME_TO_COMPARE, both)
        .await
        .map_err(|_| Error::NoAnswer)??;
    // The other device may save us any moment now. So this one doesn't wait with that.
    let saved = if both {
        save().map_err(Error::from)
    } else {
        Err(Error::Declined)
    };
    // Make sure our answer arrives before the connection ends.
    let _ = to.finish();
    let _ = timeout(PATIENCE, to.stopped()).await;
    saved
}

/// Six digits, like "482 913". Each try of an attacker has a chance of one in a million, and
/// `Visits` allows only a few.
fn number(computer: Fingerprint, phone: Fingerprint, a: [u8; 32], b: [u8; 32]) -> String {
    let mut hasher = blake3::Hasher::new_derive_key("syncbridge 2026 pairing number");
    for part in [computer.as_bytes(), phone.as_bytes(), &a, &b] {
        hasher.update(part);
    }
    let mut bytes = [0; 8];
    hasher.finalize_xof().fill(&mut bytes);
    let number = u64::from_be_bytes(bytes) % 1_000_000;
    format!("{:03} {:03}", number / 1000, number % 1000)
}

#[cfg(test)]
mod tests {
    use std::future::{pending, ready};
    use std::sync::Mutex;

    use super::super::node::BY_NUMBER;
    use super::super::node::tests::HERE;
    use super::super::trust::Guests;
    use super::*;

    async fn connect(computer: &Me, phone: &Me) -> (Node, Node, Connection, Connection) {
        let open = |me: &Me| {
            Node::open_for_pairing(HERE, &me.identity, Guests::Anyone, BY_NUMBER).unwrap()
        };
        let (a, b) = (open(computer), open(phone));
        let address = b.address().unwrap();
        let (to_b, to_a) = tokio::join!(a.connect(address), b.accept());
        (a, b, to_b.unwrap(), to_a.unwrap())
    }

    async fn ask(
        connection: &Connection,
        me: &Me,
        show: impl FnOnce(&Device, String),
        agree: impl Future<Output = bool>,
    ) -> Result<Device> {
        super::ask(connection, me, show, agree, |_| Ok(())).await
    }

    /// Both steps of the side that was picked, for a single visitor.
    async fn answer(
        connection: &Connection,
        me: &Me,
        show: impl FnOnce(&Device, String),
        agree: impl Future<Output = bool>,
    ) -> Result<Device> {
        super::answer(hear(connection).await?, me, show, agree, |_| Ok(())).await
    }

    #[tokio::test]
    async fn both_see_the_same_number() {
        let (laptop, phone) = (Me::test("Laptop"), Me::test("Phone"));
        let (_a, _b, to_phone, to_laptop) = connect(&laptop, &phone).await;
        let seen = Mutex::new(vec![]);
        let show = |_: &Device, number| seen.lock().unwrap().push(number);
        let (by_laptop, by_phone) = tokio::join!(
            ask(&to_phone, &laptop, show, ready(true)),
            answer(&to_laptop, &phone, show, ready(true))
        );
        let (by_laptop, by_phone) = (by_laptop.unwrap(), by_phone.unwrap());
        assert_eq!(
            (&*by_laptop.name, by_laptop.fingerprint),
            ("Phone", phone.identity.fingerprint())
        );
        assert_eq!(
            (&*by_phone.name, by_phone.fingerprint),
            ("Laptop", laptop.identity.fingerprint())
        );
        let seen = seen.into_inner().unwrap();
        assert_eq!(seen[0], seen[1]);
        assert_eq!(seen[0].len(), 7);
    }

    /// A phone says yes by itself as soon as it has the number. If it then leaves, that yes must
    /// not wait for the computer's person: the number has to go, so that the next one can ask.
    #[tokio::test]
    async fn a_yes_ends_when_its_device_leaves() {
        let (laptop, phone) = (Me::test("Laptop"), Me::test("Phone"));
        let (_a, _b, to_phone, to_laptop) = connect(&laptop, &phone).await;
        let leaving = async {
            // It says yes at once, waits a moment for the other person, and hangs up.
            let waiting = ask(&to_phone, &laptop, |_, _| (), ready(true));
            assert!(timeout(Duration::from_millis(300), waiting).await.is_err());
            to_phone.0.close(0u32.into(), b"");
        };
        // The other person never answers. It ends anyway, and long before the two minutes.
        let staying = answer(&to_laptop, &phone, |_, _| (), pending());
        let staying = timeout(Duration::from_secs(5), staying);
        let ((), stayed) = tokio::join!(leaving, staying);
        let ended = stayed.expect("the yes of a device that left was still good");
        assert!(matches!(ended, Err(Error::Cancelled)), "{ended:?}");
    }

    #[tokio::test]
    async fn one_no_is_enough() {
        for (laptop_says, phone_says) in [(true, false), (false, true)] {
            let (laptop, phone) = (Me::test("Laptop"), Me::test("Phone"));
            let (_a, _b, to_phone, to_laptop) = connect(&laptop, &phone).await;
            let results = tokio::join!(
                ask(&to_phone, &laptop, |_, _| (), ready(laptop_says)),
                answer(&to_laptop, &phone, |_, _| (), ready(phone_says))
            );
            assert!(
                matches!(results, (Err(Error::Declined), Err(Error::Declined))),
                "{results:?}"
            );
        }
        // Also while the other person is still looking.
        let (laptop, phone) = (Me::test("Laptop"), Me::test("Phone"));
        let (_a, _b, to_phone, to_laptop) = connect(&laptop, &phone).await;
        let results = tokio::join!(
            ask(&to_phone, &laptop, |_, _| (), pending()),
            answer(&to_laptop, &phone, |_, _| (), ready(false))
        );
        assert!(
            matches!(results, (Err(Error::Declined), Err(Error::Declined))),
            "{results:?}"
        );
    }

    #[tokio::test]
    async fn someone_in_the_middle_changes_the_number() {
        let (laptop, phone, middle) = (Me::test("Laptop"), Me::test("Phone"), Me::test("Phone"));
        let (_a, _b, laptop_side, middle_as_phone) = connect(&laptop, &middle).await;
        let (_c, _d, middle_as_laptop, phone_side) = connect(&middle, &phone).await;
        let (at_laptop, at_phone) = (Mutex::new(String::new()), Mutex::new(String::new()));
        let _ = tokio::join!(
            ask(
                &laptop_side,
                &laptop,
                |_, number| *at_laptop.lock().unwrap() = number,
                ready(false)
            ),
            answer(&middle_as_phone, &middle, |_, _| (), ready(true)),
            ask(&middle_as_laptop, &middle, |_, _| (), ready(true)),
            answer(
                &phone_side,
                &phone,
                |_, number| *at_phone.lock().unwrap() = number,
                ready(false)
            )
        );
        let (at_laptop, at_phone) = (
            at_laptop.into_inner().unwrap(),
            at_phone.into_inner().unwrap(),
        );
        assert!(!at_laptop.is_empty() && !at_phone.is_empty());
        assert_ne!(at_laptop, at_phone);
    }

    #[tokio::test]
    async fn changing_the_random_value_is_noticed() {
        let (cheater, phone) = (Me::test("Laptop"), Me::test("Phone"));
        let (_a, _b, to_phone, to_cheater) = connect(&cheater, &phone).await;
        let cheat = async {
            let (mut to, mut from) = to_phone.0.open_bi().await.unwrap();
            to.write_all(blake3::hash(&[1; 32]).as_bytes())
                .await
                .unwrap();
            cheater.introduce(&mut to).await.unwrap();
            protocol::read_random(&mut from).await.unwrap();
            to.write_all(&[2; 32]).await.unwrap();
            (to, from)
        };
        let show = |_: &Device, _| panic!("showed a number");
        let (_streams, result) =
            tokio::join!(cheat, answer(&to_cheater, &phone, show, ready(true)));
        assert!(matches!(result, Err(Error::NotTrusted)));
    }
}
