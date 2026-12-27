//! Ring my phone: the computer makes the phone ring, so that it can be found.
//!
//! A ring is one stream that stays open for as long as the phone rings. The computer opens it, the
//! phone says yes, and after that nobody says anything. Ending the stream is the only message
//! there is: the computer ends it to say "stop", the phone ends it to say "it stopped here",
//! because someone picked it up or the time is over. A connection that's lost ends it too. So both
//! always agree on whether it rings, and there's no state that one of them could miss.
//!
//! The clock that ends a ring after a minute is on the phone, in `Asked::ring`. The phone is the
//! one that makes the noise, so it has to be able to stop by itself, also when the computer has
//! frozen, sleeps or has gone wrong. A clock on the computer would need the network to reach it.
//!
//! Nothing here makes a sound. The phone's interface hears `RingEvent::Start` and `Stop`, and
//! does that.

use std::time::Duration;

use quinn::{RecvStream, SendStream};
use tokio::sync::oneshot;
use tokio::time::{sleep, timeout};

use super::protocol::{self, About, Outgoing};
use super::{Connection, Error, Result};

/// How long a ring lasts if nobody stops it.
pub(super) const RING_LASTS: Duration = Duration::from_secs(60);
/// How long the phone may take to say yes or no.
const PATIENCE: Duration = Duration::from_secs(5);
/// How much longer than a ring the computer waits before it stops asking. The phone's clock
/// counts, and this is only for a phone whose clock went wrong.
const MARGIN: Duration = Duration::from_secs(10);

/// What happens around a ring. The first two are for the phone, the others for the computer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RingEvent {
    /// Ring now, until `Stop`. That always comes, a minute later at most.
    Start,
    /// Stop ringing: the computer said so, the minute is over, or the computer is gone. It doesn't
    /// come after `Link::ring_stopped`, because then the phone knows already.
    Stop,

    /// The phone rings.
    Ringing,
    /// It doesn't.
    Refused { why: RingRefusal, wait: Duration },
    /// It rang and doesn't any more. `by_phone` is true when it stopped over there: someone picked
    /// it up, or the minute was over. It's false after `Link::stop_ring`, and when the connection
    /// was lost.
    Over { by_phone: bool },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RingRefusal {
    /// The phone isn't connected, or didn't answer.
    Away,
    /// The phone has an older version, or said that it can't ring.
    TooOld,
    /// It rang too often lately. `wait` says how long until it can ring again.
    TooOften,
}

/// On the computer: asks the phone to ring, and goes on until the ring is over. `tell` hears what
/// becomes of it, and nothing happens after its last word. Sending to `stop`, or dropping the
/// other end of it, stops the ring.
pub(super) async fn ring(
    connection: &Connection,
    stop: oneshot::Receiver<()>,
    tell: impl Fn(RingEvent),
) {
    let refused = |why, wait| RingEvent::Refused { why, wait };
    let asked = timeout(PATIENCE, ask(connection)).await;
    let (mut to, mut from) = match asked.unwrap_or(Err(Error::NoAnswer)) {
        Ok(Ok(streams)) => streams,
        Ok(Err(None)) => return tell(refused(RingRefusal::TooOld, Duration::ZERO)),
        Ok(Err(Some(wait))) => return tell(refused(RingRefusal::TooOften, wait)),
        Err(_) => return tell(refused(RingRefusal::Away, Duration::ZERO)),
    };
    tell(RingEvent::Ringing);

    let mut nothing = [0];
    let by_phone = tokio::select! {
        // The phone says nothing more, so whatever this hears is the end. Only a lost connection
        // isn't the phone's doing.
        heard = from.read_exact(&mut nothing) => {
            !matches!(heard, Err(quinn::ReadExactError::ReadError(quinn::ReadError::ConnectionLost(_))))
        }
        _ = stop => false,
        () = sleep(RING_LASTS + MARGIN) => false,
    };
    // This is the "stop". After a lost connection there's nobody to hear it, so it can't take long.
    let _ = timeout(PATIENCE, to.finish()).await;
    tell(RingEvent::Over { by_phone });
}

/// The streams of a ring that the phone said yes to. `Err(None)` means that the phone doesn't know
/// rings, and `Err(Some(wait))` that it said no for this long.
async fn ask(
    connection: &Connection,
) -> Result<std::result::Result<(Outgoing, RecvStream), Option<Duration>>> {
    let (to, mut from) = connection.0.open_bi().await?;
    // Leaving early resets the stream, which stops the ring over there.
    let mut to = Outgoing::new(to);
    protocol::write_about(&mut to, About::Ring).await?;
    let mut answer = [0];
    match from.read_exact(&mut answer).await {
        // An older version lets go of a stream it doesn't know, without a word.
        Err(quinn::ReadExactError::FinishedEarly(_)) => return Ok(Err(None)),
        read => read?,
    }
    if protocol::answer(answer[0]) == Some(true) {
        return Ok(Ok((to, from)));
    }
    // Only a clear yes is one. What follows a no has the same shape as after a question.
    let mut seconds = [0; 2];
    let wait = match from.read_exact(&mut seconds).await {
        Ok(()) => Duration::from_secs(u16::from_be_bytes(seconds).into()),
        Err(_) => Duration::ZERO,
    };
    to.finish().await;
    Ok(Err(Some(wait)))
}

/// On the phone: a computer that asked for a ring, waiting for a yes or no.
pub(super) struct Asked {
    to: Outgoing,
    from: RecvStream,
}

impl Asked {
    pub fn new(to: SendStream, from: RecvStream) -> Self {
        let to = Outgoing::new(to);
        Self { to, from }
    }

    /// Says no, and how long it lasts: the phone rang too often lately.
    pub async fn refuse(mut self, wait: Duration) {
        let write = async {
            protocol::write_answer(&mut self.to, false).await?;
            // Rounded up, so that asking after it surely works.
            let seconds = u16::try_from(wait.as_millis().div_ceil(1000)).unwrap_or(u16::MAX);
            self.to.write_all(&seconds.to_be_bytes()).await?;
            Ok::<_, Error>(())
        };
        if write.await.is_ok() {
            self.to.finish().await;
        }
    }

    /// Ends it without a word, which is what an older version does. For a phone that can't ring.
    pub async fn let_go(mut self) {
        self.to.finish().await;
    }

    /// Says yes, and is done when the ring is over, whoever ended it: the computer, a lost
    /// connection, someone here (by sending to `stop` or dropping its other end), or the clock.
    /// `lasts` is how long it rings if nobody stops it.
    pub async fn ring(mut self, stop: oneshot::Receiver<()>, lasts: Duration) {
        // The yes is under the same clock as the ring. A computer that leaves no room to write
        // it can't keep this waiting any longer than a ring lasts.
        let rings = async {
            if protocol::write_answer(&mut self.to, true).await.is_err() {
                return;
            }
            // The computer says nothing more, so whatever this hears is the end.
            let mut nothing = [0];
            let _ = self.from.read_exact(&mut nothing).await;
        };
        tokio::select! {
            () = rings => {}
            _ = stop => {}
            () = sleep(lasts) => {}
        }
        // This is how the computer hears that it stopped here.
        let _ = timeout(PATIENCE, self.to.finish()).await;
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use super::super::node::tests::pair;
    use super::*;

    const QUICK: Duration = Duration::from_secs(5);

    async fn asked(connection: &Connection) -> Asked {
        let (to, mut from) = connection.0.accept_bi().await.unwrap();
        assert_eq!(protocol::read_about(&mut from).await.unwrap(), About::Ring);
        Asked::new(to, from)
    }

    /// Everything the computer heard about one ring.
    async fn heard(
        connection: &Connection,
        stop: oneshot::Receiver<()>,
        phone: impl Future<Output = ()>,
    ) -> Vec<RingEvent> {
        let events = Mutex::new(Vec::new());
        let ringing = ring(connection, stop, |event| events.lock().unwrap().push(event));
        let both = async { tokio::join!(ringing, phone) };
        timeout(QUICK, both).await.expect("the ring never ended");
        events.into_inner().unwrap()
    }

    #[tokio::test]
    async fn the_computer_starts_a_ring_and_stops_it() {
        let (_a, _b, to_b, to_a) = pair().await;
        let (stop, stopped) = oneshot::channel();
        let (_pick_up, picked_up) = oneshot::channel();
        let phone = async {
            let asked = asked(&to_a).await;
            let ringing = asked.ring(picked_up, RING_LASTS);
            let stopping = async {
                sleep(Duration::from_millis(100)).await;
                stop.send(()).unwrap();
            };
            // The phone's side is over long before its own clock says so.
            tokio::join!(ringing, stopping);
        };
        let events = heard(&to_b, stopped, phone).await;
        let over = RingEvent::Over { by_phone: false };
        assert_eq!(events, [RingEvent::Ringing, over]);
    }

    #[tokio::test]
    async fn the_phone_says_when_it_stopped() {
        let (_a, _b, to_b, to_a) = pair().await;
        let over = RingEvent::Over { by_phone: true };
        // Someone picks it up, or nobody does and the phone's clock ends it. The computer never
        // says stop in either case.
        for (picks_up, lasts) in [(true, RING_LASTS), (false, Duration::from_millis(200))] {
            let (_stop, stopped) = oneshot::channel();
            let (pick_up, picked_up) = oneshot::channel();
            // Held on to when nobody picks it up, so that only the clock can end it.
            let mut pick_up = Some(pick_up);
            let phone = async {
                let ringing = asked(&to_a).await.ring(picked_up, lasts);
                let picking_up = async {
                    sleep(Duration::from_millis(100)).await;
                    if picks_up {
                        pick_up.take().unwrap().send(()).unwrap();
                    }
                };
                tokio::join!(ringing, picking_up);
            };
            let start = std::time::Instant::now();
            let events = heard(&to_b, stopped, phone).await;
            assert_eq!(events, [RingEvent::Ringing, over], "{picks_up}");
            assert!(start.elapsed() < Duration::from_secs(2), "{picks_up}");
        }
    }

    #[tokio::test]
    async fn a_phone_can_say_no_or_know_nothing_of_it() {
        let (_a, _b, to_b, to_a) = pair().await;
        let seconds = Duration::from_secs;
        // Too often, with the time rounded up.
        for (wait, said) in [
            (seconds(240), seconds(240)),
            (Duration::from_millis(1), seconds(1)),
        ] {
            let (_stop, stopped) = oneshot::channel();
            let phone = async { asked(&to_a).await.refuse(wait).await };
            let events = heard(&to_b, stopped, phone).await;
            let why = RingRefusal::TooOften;
            assert_eq!(events, [RingEvent::Refused { why, wait: said }]);
        }

        // A phone that can't ring, and an older one, which drops what it doesn't know.
        for is_older in [false, true] {
            let (_stop, stopped) = oneshot::channel();
            let phone = async {
                if is_older {
                    let (to, mut from) = to_a.0.accept_bi().await.unwrap();
                    let mut about = [0];
                    from.read_exact(&mut about).await.unwrap();
                    assert_eq!(about, [15]);
                    drop((to, from));
                } else {
                    asked(&to_a).await.let_go().await;
                }
            };
            let events = heard(&to_b, stopped, phone).await;
            let (why, wait) = (RingRefusal::TooOld, Duration::ZERO);
            assert_eq!(events, [RingEvent::Refused { why, wait }], "{is_older}");
        }

        // Neither a yes nor a no is a no.
        let (_stop, stopped) = oneshot::channel();
        let phone = async {
            let (mut to, _from) = to_a.0.accept_bi().await.unwrap();
            to.write_all(&[7]).await.unwrap();
            to.finish().unwrap();
            let _ = to.stopped().await;
        };
        let events = heard(&to_b, stopped, phone).await;
        assert!(
            matches!(
                events[..],
                [RingEvent::Refused {
                    why: RingRefusal::TooOften,
                    ..
                }]
            ),
            "{events:?}"
        );
        assert!(to_b.0.close_reason().is_none());
    }

    #[tokio::test]
    async fn a_ring_ends_with_the_connection() {
        // The computer is gone: the phone stops ringing, long before its clock says so.
        let (a, _b, to_b, to_a) = pair().await;
        let (_stop, stopped) = oneshot::channel::<()>();
        let (_pick_up, picked_up) = oneshot::channel();
        let computer = async {
            let asking = ring(&to_b, stopped, |_| ());
            let leaving = async {
                sleep(Duration::from_millis(100)).await;
                a.close().await;
            };
            tokio::join!(asking, leaving);
        };
        let phone = async { asked(&to_a).await.ring(picked_up, RING_LASTS).await };
        let both = async { tokio::join!(computer, phone) };
        timeout(QUICK, both).await.expect("the phone still rings");

        // The phone is gone: the computer hears that it's over, and not that the phone stopped it.
        let (_a, b, to_b, to_a) = pair().await;
        let (_stop, stopped) = oneshot::channel();
        let (_pick_up, picked_up) = oneshot::channel();
        let phone = async {
            let ringing = asked(&to_a).await.ring(picked_up, RING_LASTS);
            let leaving = async {
                sleep(Duration::from_millis(100)).await;
                b.close().await;
            };
            tokio::join!(ringing, leaving);
        };
        let events = heard(&to_b, stopped, phone).await;
        let over = RingEvent::Over { by_phone: false };
        assert_eq!(events, [RingEvent::Ringing, over]);
    }

    #[tokio::test]
    async fn a_computer_gone_wrong_ends_the_ring() {
        let (_a, _b, to_b, to_a) = pair().await;
        // It says something where nothing is said, or takes its question back without a word.
        for says in [Some(&[1, 2, 3][..]), None] {
            let (mut to, mut from) = to_b.0.open_bi().await.unwrap();
            protocol::write_about(&mut to, About::Ring).await.unwrap();
            let (_pick_up, picked_up) = oneshot::channel();
            let wrong = async {
                assert!(protocol::read_answer(&mut from).await.unwrap());
                match says {
                    Some(bytes) => to.write_all(bytes).await.unwrap(),
                    None => to.reset(0u32.into()).unwrap(),
                }
            };
            let phone = async { asked(&to_a).await.ring(picked_up, RING_LASTS).await };
            let both = async { tokio::join!(wrong, phone) };
            timeout(QUICK, both).await.expect("the phone still rings");
        }
        assert!(to_a.0.close_reason().is_none());
    }
}
