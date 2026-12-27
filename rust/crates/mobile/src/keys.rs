//! Which notifications the computer may close on this phone.
//!
//! The computer names a notification by the key that this phone gave it. Whatever it names is
//! only passed on to the app if it's a key that this phone sent while this computer was
//! connected, so a computer can't close a notification that it was never shown.
//!
//! A key travels tidied: on one line and cut to 200 characters. Android only knows a notification
//! by the key as it was. So this keeps both, and hands back the one that Android gave.

use std::collections::VecDeque;

use syncbridge_core::net::Alert;

/// How many keys are remembered. It's more than a computer keeps on its list, and when there are
/// more, the oldest is forgotten: that notification can then only be closed on the phone.
const MAX_KEYS: usize = 256;
/// A key that's longer than this isn't remembered at all. Android's keys are far shorter.
const MAX_KEY: usize = 1024;

/// The keys of the notifications that were sent since the computer arrived: as they were sent,
/// and as the app gave them. At most 256 of them, of at most 1,024 bytes each.
#[derive(Default)]
pub(crate) struct SentKeys(VecDeque<(String, String)>);

impl SentKeys {
    /// A notification with this key goes to the computer.
    pub fn sent(&mut self, key: &str) {
        let as_sent = Alert::key_as_sent(key);
        if as_sent.is_empty() || key.len() > MAX_KEY {
            return;
        }
        // The same one again, like a chat with a new message, is still one notification.
        self.0.retain(|(sent, _)| *sent != as_sent);
        self.0.push_back((as_sent, key.to_owned()));
        if self.0.len() > MAX_KEYS {
            self.0.pop_front();
        }
    }

    /// It's gone from the phone, so there's nothing left to close.
    pub fn gone(&mut self, key: &str) {
        let as_sent = Alert::key_as_sent(key);
        self.0.retain(|(sent, _)| *sent != as_sent);
    }

    /// The computer says that this one was closed there. If it's one of ours, this returns the
    /// key as the app gave it, once: saying it again does nothing.
    pub fn closed(&mut self, named: &str) -> Option<String> {
        let index = self.0.iter().position(|(sent, _)| sent == named)?;
        self.0.remove(index).map(|(_, given)| given)
    }

    /// The computer is gone. What was sent to it doesn't count for the next connection.
    pub fn clear(&mut self) {
        self.0.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_keys_that_were_sent_can_be_closed() {
        let mut keys = SentKeys::default();
        // Nothing was sent, so nothing can be closed, whatever the computer names.
        assert_eq!(keys.closed("0|com.chat|7|null|10123"), None);
        keys.sent("0|com.chat|7|null|10123");
        for stranger in [
            "",
            "0|com.chat|8|null|10123",
            "0|com.chat|7",
            "0|COM.CHAT|7|null|10123",
        ] {
            assert_eq!(keys.closed(stranger), None, "{stranger}");
        }
        // The right one works once.
        let given = keys.closed("0|com.chat|7|null|10123");
        assert_eq!(given.as_deref(), Some("0|com.chat|7|null|10123"));
        assert_eq!(keys.closed("0|com.chat|7|null|10123"), None);

        // One that's gone from the phone can't be closed any more, and neither can anything
        // after the computer left.
        keys.sent("a");
        keys.sent("b");
        keys.gone("a");
        assert_eq!(keys.closed("a"), None);
        keys.clear();
        assert_eq!(keys.closed("b"), None);
    }

    #[test]
    fn the_app_gets_its_own_key_back() {
        let mut keys = SentKeys::default();
        // The computer only ever sees the tidied key, and Android only knows the other one.
        let long = format!("0|com.chat|7|{}|10123", "tag ".repeat(100));
        for given in ["0|com.chat|7|two  spaces\n|10123", long.as_str()] {
            keys.sent(given);
            let as_sent = Alert::key_as_sent(given);
            assert_ne!(as_sent, given);
            assert_eq!(keys.closed(given), None);
            assert_eq!(keys.closed(&as_sent).as_deref(), Some(given));
        }
        // A newer notification with the same key takes the place of the one before.
        keys.sent("chat");
        keys.sent("chat");
        assert!(keys.closed("chat").is_some());
        assert_eq!(keys.closed("chat"), None);
        // Nothing to remember, and far too much to remember.
        keys.sent(" \n");
        keys.sent(&"x".repeat(MAX_KEY + 1));
        assert_eq!(keys.0.len(), 0);
    }

    #[test]
    fn what_it_remembers_has_a_limit() {
        let mut keys = SentKeys::default();
        for number in 0..MAX_KEYS + 10 {
            keys.sent(&format!("chat|{number}"));
        }
        assert_eq!(keys.0.len(), MAX_KEYS);
        // The oldest were forgotten, and the newest are all there.
        assert_eq!(keys.closed("chat|9"), None);
        assert!(keys.closed("chat|10").is_some());
        assert!(keys.closed(&format!("chat|{}", MAX_KEYS + 9)).is_some());
    }
}
