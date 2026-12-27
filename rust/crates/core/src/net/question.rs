//! Asking the other device's person to allow something that can only be allowed over there.
//!
//! There's a short list of those things, and it's closed: see `Topic`. For each of them a button
//! on one device brings up the question on the other, so nobody is sent to look for a switch. The
//! rules are the same for all:
//!
//! - There's one question at a time about each thing. Asking again while it's open is the same
//!   question.
//! - The question goes away when nobody waits for the answer any more.
//! - A no says how long it lasts. Whoever asks before that gets the same no, and nobody is
//!   bothered with it.
//! - A yes is only an answer. Allowing it is up to the interface, and it says yes when that's done.

use std::time::Duration;

use quinn::{RecvStream, SendStream};
use tokio::sync::oneshot;
use tokio::time::{Instant, sleep, timeout};

use super::number::Visits;
use super::protocol::{self, About, Outgoing};
use super::{Connection, Error, Side};

/// How long the asker waits for a person to answer.
pub(super) const ANSWER_PATIENCE: Duration = Duration::from_secs(2 * 60);
/// The question goes away after this long, whatever the asker does.
const QUESTION_LASTS: Duration = Duration::from_secs(150);
/// How long a no lasts. It's also what a no means from an older version, which doesn't say.
const NO_LASTS: Duration = Duration::from_secs(30);
/// The seconds come along with the no, so there's no reason for them to take long.
const WAIT_PATIENCE: Duration = Duration::from_secs(5);
/// Nobody makes the other device wait longer than this.
const LONGEST_NO: Duration = Duration::from_secs(5 * 60);
/// How many questions can come up in how much time, when the asker takes them back itself.
const MAX_QUESTIONS: usize = 6;
const QUESTIONS_PER: Duration = Duration::from_secs(60);

/// What can be asked about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Topic {
    /// The phone asks the computer: may it move the pointer?
    Remote,
    /// The computer asks the phone: will it show its notifications here?
    Alerts,
}

impl Topic {
    pub const ALL: [Self; 2] = [Self::Remote, Self::Alerts];

    /// Each has a first byte of its own. An older version refuses one it doesn't know, and that's
    /// how the asker can tell.
    pub fn about(self) -> About {
        match self {
            Self::Remote => About::RemoteAsk,
            Self::Alerts => About::AlertsAsk,
        }
    }

    /// Whose person decides.
    pub fn decided_by(self) -> Side {
        match self {
            Self::Remote => Side::Computer,
            Self::Alerts => Side::Phone,
        }
    }
}

/// What the asker hears.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    /// It's allowed now.
    Yes,
    No,
    /// Nobody answered in time. It's fine to ask again.
    NoAnswer,
    /// The other device has an older version, which doesn't know the question.
    TooOld,
    /// The other device isn't connected, or the connection was lost meanwhile.
    Away,
}

/// What happens around a question.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AskEvent {
    /// The other device's person would like this. Ask the one who's here.
    Asked,
    /// Nobody waits for that answer any more, so take the question away.
    AskOver,
    /// What became of a question from here. Asking again only works after `wait`.
    Answered { answer: Answer, wait: Duration },
}

/// A yes, or a no and how long it lasts.
pub(super) type Reply = std::result::Result<(), Duration>;

/// Asks, and waits for as long as a person needs.
pub(super) async fn ask(
    connection: &Connection,
    topic: Topic,
    patience: Duration,
) -> (Answer, Duration) {
    ask_about(connection, topic.about(), &[], patience).await
}

/// The same, for a question that isn't on the list of `Topic`, because what it's about travels
/// along: `said` goes right after the first byte. The answer has the same shape and rules.
pub(super) async fn ask_about(
    connection: &Connection,
    about: About,
    said: &[u8],
    patience: Duration,
) -> (Answer, Duration) {
    let ask = async {
        let (to, mut from) = connection.0.open_bi().await?;
        // Giving up resets the stream, which takes the question away over there.
        let mut to = Outgoing::new(to);
        protocol::write_about(&mut to, about).await?;
        to.write_all(said).await?;
        let mut answer = [0];
        match from.read_exact(&mut answer).await {
            // An older version lets go of a stream it doesn't know, without a word.
            Err(quinn::ReadExactError::FinishedEarly(_)) => return Ok(None),
            read => read?,
        }
        let reply = match protocol::answer(answer[0]) {
            Some(true) => Ok(()),
            Some(false) => Err(read_wait(&mut from).await),
            // Only a clear yes is one.
            None => Err(NO_LASTS),
        };
        to.finish().await;
        Ok(Some(reply))
    };
    let answer = match timeout(patience, ask).await {
        Ok(Ok(Some(Ok(())))) => Answer::Yes,
        Ok(Ok(Some(Err(wait)))) => return (Answer::No, wait),
        Ok(Ok(None)) => Answer::TooOld,
        Ok(Err(Error::Cancelled)) | Err(_) => Answer::NoAnswer,
        Ok(Err(_)) => Answer::Away,
    };
    (answer, Duration::ZERO)
}

/// What comes after a no: how many seconds it lasts (2 bytes). The no counts already, so whatever
/// goes wrong here, it's the usual time. The first version with the remote never says how long.
async fn read_wait(from: &mut RecvStream) -> Duration {
    let mut seconds = [0; 2];
    match timeout(WAIT_PATIENCE, from.read_exact(&mut seconds)).await {
        Ok(Ok(())) => Duration::from_secs(u16::from_be_bytes(seconds).into()).min(LONGEST_NO),
        _ => NO_LASTS,
    }
}

/// Someone who asked, waiting for the answer.
pub(super) struct Asker {
    to: Outgoing,
    from: RecvStream,
}

impl Asker {
    pub fn new(to: SendStream, from: RecvStream) -> Self {
        let to = Outgoing::new(to);
        Self { to, from }
    }

    pub async fn reply(mut self, reply: Reply) {
        let write = async {
            protocol::write_answer(&mut self.to, reply.is_ok()).await?;
            if let Err(wait) = reply {
                // Rounded up, so that asking after it surely works.
                let seconds = wait.as_millis().div_ceil(1000);
                let seconds = u16::try_from(seconds).unwrap_or(u16::MAX);
                self.to.write_all(&seconds.to_be_bytes()).await?;
            }
            Ok::<_, Error>(())
        };
        if write.await.is_ok() {
            self.to.finish().await;
        }
    }

    /// Ends it without a word, which is what an older version does with a question it doesn't
    /// know. For a device that can't do what's asked.
    pub async fn let_go(mut self) {
        self.to.finish().await;
    }

    /// Waits for the person here, and passes on what they say. It's also done when the asker gives
    /// up, or `answer` is dropped, and then the asker doesn't hear a yes or no.
    pub async fn wait(mut self, answer: oneshot::Receiver<Reply>) {
        let reply = tokio::select! {
            reply = answer => reply.ok(),
            _ = self.from.received_reset() => None,
            () = sleep(QUESTION_LASTS) => None,
        };
        if let Some(reply) = reply {
            self.reply(reply).await;
        }
    }
}

/// When a person may be asked, so that the other device can't keep asking.
pub(super) struct Quiet {
    refused: Option<Instant>,
    asked: Visits,
}

impl Default for Quiet {
    fn default() -> Self {
        Self {
            refused: None,
            asked: Visits::new(MAX_QUESTIONS, QUESTIONS_PER),
        }
    }
}

impl Quiet {
    /// How long until a question can come up. Nothing means right now.
    pub fn wait(&mut self, now: Instant) -> Duration {
        let no = self.refused.map_or(Duration::ZERO, |refused| {
            NO_LASTS.saturating_sub(now.saturating_duration_since(refused))
        });
        no.max(self.asked.pause().unwrap_or_default())
    }

    pub fn asked(&mut self) {
        self.asked.count();
    }

    pub fn refused(&mut self, now: Instant) {
        self.refused = Some(now);
    }
}

#[cfg(test)]
mod tests {
    use super::super::node::tests::pair;
    use super::*;

    const QUICK: Duration = Duration::from_secs(5);

    /// The other side of one question.
    async fn asker(connection: &Connection, topic: Topic) -> Asker {
        let (to, mut from) = connection.0.accept_bi().await.unwrap();
        let about = protocol::read_about(&mut from).await.unwrap();
        assert_eq!(about, topic.about());
        Asker::new(to, from)
    }

    #[tokio::test]
    async fn every_answer_gets_back() {
        let (_a, _b, to_b, to_a) = pair().await;
        let seconds = Duration::from_secs;
        for topic in Topic::ALL {
            for (reply, answer, wait) in [
                (Ok(()), Answer::Yes, seconds(0)),
                (Err(seconds(30)), Answer::No, seconds(30)),
                (Err(Duration::from_millis(1)), Answer::No, seconds(1)),
                // Nobody has to wait for hours.
                (Err(seconds(1 << 40)), Answer::No, LONGEST_NO),
            ] {
                let reply = async { asker(&to_a, topic).await.reply(reply).await };
                let (heard, ()) = tokio::join!(ask(&to_b, topic, QUICK), reply);
                assert_eq!(heard, (answer, wait));
            }
        }
    }

    #[tokio::test]
    async fn a_broken_answer_is_a_no() {
        let (_a, _b, to_b, to_a) = pair().await;
        for (bytes, is_reset, answer, wait) in [
            // Nothing at all is what an older version says.
            (&[][..], false, Answer::TooOld, Duration::ZERO),
            (&[0], false, Answer::No, NO_LASTS),
            (&[0, 0], false, Answer::No, NO_LASTS),
            (&[0], true, Answer::No, NO_LASTS),
            (&[2], false, Answer::No, NO_LASTS),
            (&[255, 0, 1], false, Answer::No, NO_LASTS),
        ] {
            let reply = async {
                let (mut to, from) = to_a.0.accept_bi().await.unwrap();
                to.write_all(bytes).await.unwrap();
                if is_reset {
                    // Otherwise the reset could overtake the no.
                    sleep(Duration::from_millis(100)).await;
                    to.reset(0u32.into()).unwrap();
                } else {
                    to.finish().unwrap();
                    let _ = to.stopped().await;
                }
                drop(from);
            };
            let (heard, ()) = tokio::join!(ask(&to_b, Topic::Remote, QUICK), reply);
            assert_eq!(heard, (answer, wait), "{bytes:?}");
        }
    }

    #[tokio::test]
    async fn a_question_that_nobody_answers_goes_away() {
        let (_a, _b, to_b, to_a) = pair().await;
        let (_answer, answered) = oneshot::channel();
        let waiting = async {
            // It hears that the asker gave up, long before its own time is over.
            asker(&to_a, Topic::Alerts).await.wait(answered).await;
        };
        let asking = ask(&to_b, Topic::Alerts, Duration::from_millis(200));
        let both = async { tokio::join!(asking, waiting) };
        let ((answer, _), ()) = timeout(QUICK, both).await.unwrap();
        assert_eq!(answer, Answer::NoAnswer);
    }

    #[test]
    fn asking_again_and_again_is_limited() {
        let (mut quiet, now) = (Quiet::default(), Instant::now());
        assert_eq!(quiet.wait(now), Duration::ZERO);
        quiet.asked();
        quiet.refused(now);
        let left = quiet.wait(now + Duration::from_secs(20));
        assert_eq!(left, Duration::from_secs(10));
        assert_eq!(quiet.wait(now + NO_LASTS), Duration::ZERO);

        // Without a no, because the asker took them all back.
        let mut quiet = Quiet::default();
        for _ in 0..MAX_QUESTIONS {
            assert_eq!(quiet.wait(now), Duration::ZERO);
            quiet.asked();
        }
        let wait = quiet.wait(now);
        assert!(wait > NO_LASTS && wait <= QUESTIONS_PER, "{wait:?}");
    }
}
