//! Pairing with a device from the list: both screens show a number, and people compare them.
//!
//! The number is made from both certificates, so someone in the middle would cause two different
//! numbers. They could still try many random values until the numbers match by luck, so the
//! computer first sends a hash of its random value. That locks it in: neither side can pick its
//! value after seeing the other's.
//!
//! 1. Computer: hash of its random value, name, model
//! 2. Phone:    its random value, name, model
//! 3. Computer: its random value
//! 4. Both show the number, and both send YES or NO
//!
//! This is written for a computer that picked a phone from its list. When a phone picks a computer,
//! they swap places: whoever asks goes first.

use std::future::Future;
use std::pin::pin;
use std::time::Duration;

use tokio::time::timeout;

use super::pairing::{device, random};
use super::{Connection, Device, Error, Fingerprint, Me, Result, protocol};

/// For everything that doesn't wait for a person.
const PATIENCE: Duration = Duration::from_secs(10);

/// How long people get to compare.
const TIME_TO_COMPARE: Duration = Duration::from_secs(2 * 60);

/// The side that picked the other one from its list. `show` gets that device and the number.
pub(super) async fn ask(
    connection: &Connection,
    me: &Me,
    show: impl FnOnce(&Device, String),
    agree: impl Future<Output = bool>,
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
    compare(to, from, agree).await?;
    Ok(phone)
}

/// The side that was picked.
pub(super) async fn answer(
    connection: &Connection,
    me: &Me,
    show: impl FnOnce(&Device, String),
    agree: impl Future<Output = bool>,
) -> Result<Device> {
    let greeting = async {
        let (mut to, mut from) = connection.0.accept_bi().await?;
        let locked_in = protocol::read_random(&mut from).await?;
        let computer = device(connection, &mut from).await?;
        let mine = random()?;
        to.write_all(&mine).await?;
        me.introduce(&mut to).await?;
        let theirs = protocol::read_random(&mut from).await?;
        if blake3::hash(&theirs) != locked_in {
            return Err(Error::NotTrusted);
        }
        let number = number(
            computer.fingerprint,
            me.identity.fingerprint(),
            theirs,
            mine,
        );
        Ok((to, from, computer, number))
    };
    let (to, from, computer, number) = timeout(PATIENCE, greeting)
        .await
        .map_err(|_| Error::NoAnswer)??;
    show(&computer, number);
    compare(to, from, agree).await?;
    Ok(computer)
}

/// Waits until both people say yes. One no is enough to stop.
async fn compare(
    mut to: quinn::SendStream,
    mut from: quinn::RecvStream,
    agree: impl Future<Output = bool>,
) -> Result<()> {
    let both = async {
        let (mut agree, mut their_answer) = (pin!(agree), pin!(protocol::read_answer(&mut from)));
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
                yes = &mut their_answer, if !they_agree => {
                    they_agree = yes?;
                    if !they_agree {
                        break;
                    }
                }
            }
        }
        // Make sure our answer arrives before the connection ends.
        let _ = to.finish();
        let _ = timeout(PATIENCE, to.stopped()).await;
        if we_agree && they_agree {
            Ok(())
        } else {
            Err(Error::Declined)
        }
    };
    timeout(TIME_TO_COMPARE, both)
        .await
        .map_err(|_| Error::NoAnswer)?
}

/// Six digits, like "482 913". An attacker gets one try, with a chance of one in a million.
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

    use super::super::node::tests::HERE;
    use super::super::node::{BY_NUMBER, Node};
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
