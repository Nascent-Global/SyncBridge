//! Whether the phone is here, as far as anyone can tell. The link says when a connection comes and
//! goes. In between there are moments when nobody knows yet, and files wait for those to pass.

use std::time::{Duration, Instant};

/// How long the phone has to be gone before it counts as away.
const AWAY_AFTER: Duration = Duration::from_secs(2);
/// After this computer woke up, a connection can look fine while nobody is at the other end. The
/// link asks, and lets go of it when there's no answer in 4 seconds. It doesn't say when there
/// was one, so a phone that's still connected after this long is here.
const ANSWERS_WITHIN: Duration = Duration::from_millis(4500);

/// What to say about the phone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Whereabouts {
    /// Also when it's gone for less than two seconds. That isn't worth mentioning.
    Here,
    /// This computer just started or woke up, and nobody knows yet.
    Looking,
    Away,
}

pub struct Presence {
    /// Since when it hasn't been connected. `None` while it is.
    gone_since: Option<Instant>,
    /// Since when this computer has been looking for it, until there's an answer.
    looking_since: Option<Instant>,
    is_away: bool,
}

impl Presence {
    /// This computer just started, and looks for the phone.
    pub fn looking(now: Instant) -> Self {
        Self {
            gone_since: Some(now),
            looking_since: Some(now),
            is_away: false,
        }
    }

    /// This computer woke up or changed networks, so what was known may not be true any more.
    pub fn look_again(&mut self, now: Instant) {
        // It gets its two seconds once more.
        self.gone_since = self.gone_since.and(Some(now));
        self.looking_since = Some(now);
        self.is_away = false;
    }

    pub fn arrived(&mut self) {
        self.gone_since = None;
        self.looking_since = None;
        self.is_away = false;
    }

    pub fn left(&mut self, now: Instant) {
        self.gone_since = Some(now);
    }

    /// Something came from the phone. If it's connected, that settles it.
    pub fn heard(&mut self) {
        if self.is_connected() {
            self.looking_since = None;
        }
    }

    /// Time passed.
    pub fn check(&mut self, now: Instant) {
        let is_over = |since: Option<Instant>, after| {
            since.is_some_and(|since| now.saturating_duration_since(since) >= after)
        };
        if is_over(self.gone_since, AWAY_AFTER) {
            self.is_away = true;
            self.looking_since = None;
        } else if self.is_connected() && is_over(self.looking_since, ANSWERS_WITHIN) {
            self.looking_since = None;
        }
    }

    /// There's a connection, so something can be sent, though it may not arrive.
    pub fn is_connected(&self) -> bool {
        self.gone_since.is_none()
    }

    /// Whether the phone is surely here or counts as away. Until then files wait, so that a short
    /// gap doesn't make them fail. It takes seconds at most.
    pub fn is_settled(&self) -> bool {
        self.is_away || self.is_connected() && self.looking_since.is_none()
    }

    pub fn whereabouts(&self) -> Whereabouts {
        if self.is_away {
            Whereabouts::Away
        } else if self.looking_since.is_some() {
            Whereabouts::Looking
        } else {
            Whereabouts::Here
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MOMENT: Duration = Duration::from_millis(100);

    fn says(presence: &Presence) -> (Whereabouts, bool) {
        (presence.whereabouts(), presence.is_settled())
    }

    #[test]
    fn looks_for_two_seconds_after_starting() {
        let start = Instant::now();
        let mut presence = Presence::looking(start);
        presence.check(start + AWAY_AFTER - MOMENT);
        assert_eq!(says(&presence), (Whereabouts::Looking, false));
        presence.check(start + AWAY_AFTER);
        assert_eq!(says(&presence), (Whereabouts::Away, true));

        presence.arrived();
        assert_eq!(says(&presence), (Whereabouts::Here, true));
    }

    #[test]
    fn a_short_gap_is_not_mentioned_but_files_wait() {
        let start = Instant::now();
        let mut presence = Presence::looking(start);
        presence.arrived();
        presence.left(start);
        presence.check(start + MOMENT);
        assert_eq!(says(&presence), (Whereabouts::Here, false));
        assert!(!presence.is_connected());
        // It's back.
        presence.arrived();
        presence.check(start + AWAY_AFTER);
        assert_eq!(says(&presence), (Whereabouts::Here, true));

        presence.left(start);
        presence.check(start + AWAY_AFTER);
        assert_eq!(says(&presence), (Whereabouts::Away, true));
    }

    #[test]
    fn looks_again_after_waking_up() {
        let start = Instant::now();
        let mut presence = Presence::looking(start);

        // It was away, and gets two more seconds.
        presence.check(start + AWAY_AFTER);
        let woke = start + Duration::from_secs(600);
        presence.look_again(woke);
        presence.check(woke + AWAY_AFTER - MOMENT);
        assert_eq!(says(&presence), (Whereabouts::Looking, false));
        presence.check(woke + AWAY_AFTER);
        assert_eq!(says(&presence), (Whereabouts::Away, true));

        // It was here, and the link finds out whether it still is.
        presence.arrived();
        presence.look_again(woke);
        presence.check(woke + ANSWERS_WITHIN - MOMENT);
        assert_eq!(says(&presence), (Whereabouts::Looking, false));
        presence.check(woke + ANSWERS_WITHIN);
        assert_eq!(says(&presence), (Whereabouts::Here, true));

        // Or something comes from it sooner.
        presence.look_again(woke);
        presence.heard();
        assert_eq!(says(&presence), (Whereabouts::Here, true));

        // Or it's gone after all.
        presence.look_again(woke);
        presence.left(woke + Duration::from_secs(4));
        presence.heard();
        presence.check(woke + Duration::from_secs(5));
        assert_eq!(says(&presence), (Whereabouts::Looking, false));
        presence.check(woke + Duration::from_secs(6));
        assert_eq!(says(&presence), (Whereabouts::Away, true));
    }
}
