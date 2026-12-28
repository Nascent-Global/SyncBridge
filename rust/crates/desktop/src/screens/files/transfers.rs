//! Sending and receiving, behind the picture. The work itself happens in `core`.

use std::io;
use std::path::PathBuf;
use std::time::{Duration, Instant, SystemTime};

use gpui::Context;
use syncbridge_core::net::{AskEvent, Details, Device, Error, Link, LinkEvent, Save, Side};
use syncbridge_core::{Direction, Status, Transfer, folders};

use super::presence::{Presence, Whereabouts};
use super::{
    AlertArrived, AlertGone, AlertsAnswered, ClipArrived, ClipNotSent, ClipReached, FileOffered,
    FilesScreen, Moving, PhoneDetails, PhoneForgot, PhoneSeen, PictureArrived, ReachChanged,
    WhereaboutsChanged,
};
use crate::screens::PhoneChanged;
use crate::screens::connect::{drop_later, me};
use crate::screens::problem::{self, During};
use crate::settings::{Allowed, Settings};

/// How often to look for news: while something moves, while the phone is here, and while it's
/// away.
const CHECK_BUSY: Duration = Duration::from_millis(40);
const CHECK_QUIET: Duration = Duration::from_millis(200);
const CHECK_AWAY: Duration = Duration::from_secs(1);
/// How long the phone is expected any moment, after this computer started, woke up, changed
/// networks or opened its window.
const EXPECT_FOR: Duration = Duration::from_secs(15);

impl FilesScreen {
    /// Starts over with another phone, or stops when there's none.
    pub fn set_phone(&mut self, phone: Option<Device>, why: PhoneChanged, cx: &mut Context<Self>) {
        let same = |a: &Option<Device>, b: &Option<Device>| {
            a.as_ref().map(|phone| phone.fingerprint) == b.as_ref().map(|phone| phone.fingerprint)
        };
        if same(&self.phone, &phone) {
            return;
        }
        if phone.is_some() {
            // What was meant for the last phone is none of this one's business.
            self.transfers.clear();
        }
        // Nobody is left to answer, or to be asked.
        self.give_up(&why_unfinished(why, &self.phone_name()));
        self.no_link_for_remote(cx);
        if tells_the_phone(why)
            && let Some(link) = self.link.take()
        {
            // It says goodbye for good, which can take a moment.
            let goodbye = async move { link.disconnect() };
            cx.background_executor().spawn(goodbye).detach();
        }
        self.phone = phone;
        self.forget_what_phone_can(cx);
        self.restore_what_is_allowed();
        self.watch_permission(cx);
        self.listen_to_volume(cx);
        self.start_link(cx);
        #[cfg(debug_assertions)]
        self.set_pretend(cx);

        self.keep_checking(cx);
        cx.notify();
    }

    /// What was allowed belongs to the phone it was allowed for. It has that again whenever it's
    /// connected, also after "Disconnect". The fingerprint is the one that pairing proved, so
    /// another phone starts with what every phone starts with, whatever it calls itself.
    fn restore_what_is_allowed(&mut self) {
        let phone = self.phone.as_ref().map(|phone| phone.fingerprint);
        let allowed = phone.map(|phone| Settings::load().allowed(phone));
        let allowed = allowed.unwrap_or(Allowed::NOTHING);
        self.takes_without_asking = allowed.take_without_asking;
        self.controlled.restore(allowed.let_phone_control);
    }

    /// Looks for news from the link right now, and from then on as often as makes sense. Only
    /// with a phone.
    fn keep_checking(&mut self, cx: &mut Context<Self>) {
        self.checking = self.phone.is_some().then(|| {
            cx.spawn(async move |this, cx| {
                loop {
                    let Ok(pause) = this.update(cx, |this, cx| this.check(cx)) else {
                        return;
                    };
                    cx.background_executor().timer(pause).await;
                }
            })
        });
    }

    /// Someone is looking, so news about the phone should show right away.
    pub fn expect_phone(&mut self, cx: &mut Context<Self>) {
        self.expected = Some(Instant::now());
        self.keep_checking(cx);
    }

    /// Nothing that isn't over yet will still happen.
    fn give_up(&mut self, reason: &str) {
        self.looking.clear();
        fail_unfinished(&mut self.transfers, reason);
    }

    /// Where received files go.
    pub(super) fn inbox(&self) -> io::Result<PathBuf> {
        #[cfg(debug_assertions)]
        if self.pretend.is_some() {
            return Ok(crate::pretend::folder().join("on the computer"));
        }
        folders::received()
    }

    /// Sends copied text to the phone. Returns the id that `ClipReached` or `ClipNotSent` has
    /// later, or `None` while the phone isn't connected: nothing is kept for later. The link is
    /// here because files were first, and everything shares the one link.
    pub fn send_clip(&self, text: String) -> Option<u64> {
        let link = self.link.as_ref()?;
        self.presence.is_connected().then(|| link.send_clip(text))
    }

    /// Tells the phone about this computer, for its Home screen. Nothing happens while it's away.
    pub fn send_details(&self, details: Details) {
        if let Some(link) = &self.link
            && self.presence.is_connected()
        {
            link.send_details(details);
        }
    }

    /// Has the phone ask its person whether its notifications may show here. `AlertsAnswered`
    /// follows, after 2 minutes at the latest. False without a connection, and then nothing does.
    pub fn ask_alerts(&self) -> bool {
        let link = self.link.as_ref().filter(|_| self.presence.is_connected());
        link.map(Link::ask_alerts).is_some()
    }

    /// Whether this is the link there is now, by its number.
    pub fn is_link(&self, number: usize) -> bool {
        is_current(number, self.link.as_ref().map(|_| self.links))
    }

    /// Lets go of the old link, and starts a new one if there's a phone.
    pub(super) fn start_link(&mut self, cx: &mut Context<Self>) {
        self.give_up("The connection was started again");
        self.no_link_for_remote(cx);
        if let Some(old) = self.link.take() {
            // The new one waits until this one has let go of the port.
            drop_later(old, cx);
        }
        self.sending = None;
        self.arriving.clear();
        self.receive_problem = None;
        self.expected = Some(Instant::now());
        self.presence_changes(cx, |presence, now| *presence = Presence::looking(now));

        if let Some(phone) = &self.phone {
            match me().and_then(|me| Link::start(me.identity, Side::Computer, phone)) {
                Ok(link) => {
                    self.link = Some(link);
                    self.links += 1;
                    self.tell_link_about_remote();
                    self.tell_link_what_this_can();
                }
                Err(error) => {
                    let name = self.phone_name();
                    self.receive_problem = Some(problem::words(error, During::Listening, &name));
                }
            }
        }
        cx.notify();
    }

    /// Something happened to the connection, or time passed. Tells whoever shows it, and lets the
    /// files go that waited for an answer: to the phone if it's here, and otherwise they fail.
    fn presence_changes(
        &mut self,
        cx: &mut Context<Self>,
        change: impl FnOnce(&mut Presence, Instant),
    ) {
        let before = (self.presence.whereabouts(), self.presence.is_settled());
        let was_connected = self.presence.is_connected();
        change(&mut self.presence, Instant::now());
        if self.presence.is_connected() != was_connected {
            // Also in a gap that's too short to mention: what needs the phone right now can't
            // be pressed in it.
            cx.emit(ReachChanged);
            cx.notify();
        }
        let (whereabouts, is_settled) = (self.presence.whereabouts(), self.presence.is_settled());
        if whereabouts != before.0 {
            // What's going on with the phone matters more by now.
            self.forget_send_problem();
            cx.emit(WhereaboutsChanged);
            cx.notify();
        }
        if is_settled && !before.1 {
            self.send_next(cx);
            cx.notify();
        }
    }

    /// The same as `send_next`, for when someone just asked for it: what comes of it shows right
    /// away.
    pub(super) fn send_now(&mut self, cx: &mut Context<Self>) {
        self.send_next(cx);
        self.keep_checking(cx);
    }

    /// Sends the oldest file that's still waiting, unless one is on its way. While nobody knows if
    /// the phone is here, they wait for the seconds that takes (`presence.rs`). While it's away,
    /// the link lets each of them fail right away. Nothing is kept for later.
    pub(super) fn send_next(&mut self, cx: &mut Context<Self>) {
        while self.sending.is_none() && (self.link.is_none() || self.presence.is_settled()) {
            let next = next_to_send(&self.transfers, |id| self.looking.contains_key(&id));
            let Some(next) = next.and_then(|index| self.transfers.get_mut(index)) else {
                return;
            };
            if let Some(link) = &self.link {
                next.status = Status::Asking;
                self.sending = Some(Moving {
                    id: next.id,
                    link_id: link.send(next.path.clone().unwrap_or_default()),
                    since: None,
                });
            } else {
                // Why there's no connection, if it's known.
                let problem = self
                    .receive_problem
                    .clone()
                    .filter(|_| self.phone.is_some());
                next.status = Status::Failed {
                    reason: problem.unwrap_or_else(|| "No phone is connected".into()),
                };
            }
            cx.notify();
        }
    }

    /// Catches up with what happened in the background. Returns how long to wait before the next
    /// time.
    fn check(&mut self, cx: &mut Context<Self>) -> Duration {
        #[cfg(debug_assertions)]
        if let Some(pretend) = &mut self.pretend {
            pretend.check();
        }
        if self.surroundings.have_changed()
            && let Some(link) = &self.link
        {
            link.wake();
            self.expected = Some(Instant::now());
            self.presence_changes(cx, Presence::look_again);
        }
        let events: Vec<_> = self.link.iter().flat_map(Link::events).collect();
        let number = self.links;
        for event in events {
            // What a link said before it was replaced is about nothing that's still there.
            if !self.is_link(number) {
                break;
            }
            self.handle(event, cx);
            cx.notify();
        }
        self.presence_changes(cx, Presence::check);
        self.look_at_question();
        let is_moving = self.sending.is_some() || !self.arriving.is_empty();
        let is_expected = self
            .expected
            .is_some_and(|since| since.elapsed() < EXPECT_FOR);
        let is_away = self.presence.whereabouts() == Whereabouts::Away;
        pause(is_moving, is_away, is_expected)
    }

    fn handle(&mut self, event: LinkEvent, cx: &mut Context<Self>) {
        // These only come from a phone that's there.
        if matches!(
            event,
            LinkEvent::Offered { .. }
                | LinkEvent::Clip { .. }
                | LinkEvent::ClipPicture { .. }
                | LinkEvent::Alert { .. }
                | LinkEvent::Details { .. }
                | LinkEvent::Sent { .. }
                | LinkEvent::ClipSent { .. }
        ) {
            self.presence_changes(cx, |presence, _| presence.heard());
        }
        match event {
            LinkEvent::Here { address } => {
                self.presence_changes(cx, |presence, _| presence.arrived());
                cx.emit(PhoneSeen(address));
            }
            LinkEvent::Away => self.presence_changes(cx, Presence::left),
            LinkEvent::Offered {
                id,
                name,
                size,
                folder,
            } => {
                self.arriving.push(Moving {
                    id: self.next_id,
                    link_id: id,
                    since: None,
                });
                self.insert(
                    name,
                    size,
                    folder,
                    Direction::FromPhone,
                    Status::Asking,
                    None,
                );
                if self.takes_without_asking {
                    self.settle(true, cx);
                }
                cx.emit(FileOffered);
            }
            LinkEvent::Progress {
                id,
                bytes_done,
                size,
            } => {
                let mut all = self.sending.iter_mut().chain(&mut self.arriving);
                if let Some(moving) = all.find(|moving| moving.link_id == id) {
                    let (id, status) = (moving.id, moving.progress(bytes_done, size));
                    self.set_status(id, status);
                }
            }
            LinkEvent::Clip { text } => {
                let is_controlled = self.is_controlled();
                cx.emit(ClipArrived {
                    text,
                    is_controlled,
                });
            }
            LinkEvent::ClipSent { id } => cx.emit(ClipReached(id)),
            // Nobody hears that it's there, so it goes again when the phone is back. The reason is
            // for whoever sent it by hand.
            LinkEvent::ClipFailed { id, error } => {
                let reason = problem::words(error, During::Sending, &self.phone_name());
                cx.emit(ClipNotSent { id, reason });
            }
            LinkEvent::ClipPicture { picture } => {
                let is_controlled = self.is_controlled();
                cx.emit(PictureArrived {
                    picture,
                    is_controlled,
                });
            }
            LinkEvent::Details { details } => {
                self.phone_said(details.can, cx);
                cx.emit(PhoneDetails(details));
            }
            LinkEvent::Address(event) => self.address_event(event, cx),
            LinkEvent::Ring(event) => self.ring_event(event, cx),
            LinkEvent::Alert { alert } => cx.emit(AlertArrived(alert)),
            LinkEvent::AlertGone { key } => cx.emit(AlertGone(key)),
            LinkEvent::Remote(event) => self.remote_event(event, cx),
            LinkEvent::AlertsAsk(AskEvent::Answered { answer, wait }) => {
                cx.emit(AlertsAnswered { answer, wait });
            }
            // For the phone.
            LinkEvent::AlertsAsk(_) | LinkEvent::AlertClosed { .. } => {}
            // The app forgets the phone, and comes back here with `set_phone`.
            LinkEvent::Forgotten => cx.emit(PhoneForgot(self.links)),
            LinkEvent::Saved { id, path } => {
                if let Some(id) = self.end(id, finished(), cx)
                    && let Some(transfer) = self.find(id)
                {
                    transfer.path = path;
                }
            }
            LinkEvent::Sent { id } => {
                self.end(id, finished(), cx);
            }
            LinkEvent::Failed { id, error } => {
                let is_it = |moving: &Moving| moving.link_id == id;
                let is_sent = self.sending.as_ref().is_some_and(is_it);
                let is_away = self.presence.whereabouts() == Whereabouts::Away;
                if is_sent && !is_away && matches!(error, Error::Away) {
                    // The phone left just before this one could go. It may be a short gap, so the
                    // file waits for the answer like any other.
                    if let Some(sent) = self.sending.take() {
                        self.set_status(sent.id, Status::Waiting);
                    }
                    return self.send_next(cx);
                }
                let during = if is_sent {
                    During::Sending
                } else {
                    During::Receiving
                };
                let reason = problem::words(error, during, &self.phone_name());
                self.end(id, Status::Failed { reason }, cx);
            }
            LinkEvent::Stopped(error) => {
                let reason = problem::words(error, During::Listening, &self.phone_name());
                self.link = None;
                self.no_link_for_remote(cx);
                self.presence_changes(cx, Presence::left);
                let unfinished = self.sending.take().into_iter();
                for moving in unfinished.chain(std::mem::take(&mut self.arriving)) {
                    let reason = reason.clone();
                    self.set_status(moving.id, Status::Failed { reason });
                }
                self.receive_problem = Some(reason);
                self.send_next(cx);
            }
        }
    }

    /// Nothing more will happen to this file. Returns our id for it, unless it was already gone.
    fn end(&mut self, link_id: u64, status: Status, cx: &mut Context<Self>) -> Option<u64> {
        let is_it = |moving: &mut Moving| moving.link_id == link_id;
        let id = if let Some(sent) = self.sending.take_if(is_it) {
            sent.id
        } else {
            let index = self.arriving.iter_mut().position(is_it)?;
            self.arriving.remove(index).id
        };
        self.set_status(id, status);
        self.send_next(cx);
        Some(id)
    }

    /// Accepts or declines the oldest file that the phone offers.
    pub(super) fn settle(&mut self, accept: bool, cx: &mut Context<Self>) {
        let Some(id) = self.offer().map(|offer| offer.id) else {
            return;
        };
        if !accept {
            return self.remove(id, cx);
        }
        let moving = self.arriving.iter().find(|moving| moving.id == id);
        let (Some(link), Some(moving)) = (&self.link, moving) else {
            return;
        };
        match self.inbox() {
            Ok(folder) => {
                link.accept(moving.link_id, Save::In(folder));
                let status = Status::Active {
                    bytes_done: 0,
                    seconds_left: None,
                };
                self.set_status(id, status);
            }
            Err(error) => {
                link.decline(moving.link_id);
                let reason = problem::words(error, During::Receiving, &self.phone_name());
                self.end(moving.link_id, Status::Failed { reason }, cx);
            }
        }
        cx.notify();
    }

    /// Stops a file, or takes it off the list if it was already over.
    pub fn remove(&mut self, id: u64, cx: &mut Context<Self>) {
        let is_offer = self
            .find(id)
            .is_some_and(|transfer| transfer.status == Status::Asking);
        self.transfers.retain(|transfer| transfer.id != id);

        if let Some(sent) = self.sending.take_if(|moving| moving.id == id) {
            if let Some(link) = &self.link {
                link.cancel(sent.link_id);
            }
            self.send_next(cx);
        }
        // What was added after a folder waited until it was looked through.
        if self.looking.remove(&id).is_some() {
            self.send_now(cx);
        }
        if let Some(index) = self.arriving.iter().position(|moving| moving.id == id) {
            let moving = self.arriving.remove(index);
            match &self.link {
                Some(link) if is_offer => link.decline(moving.link_id),
                Some(link) => link.cancel(moving.link_id),
                None => {}
            }
        }
        cx.notify();
    }

    pub(super) fn retry(&mut self, id: u64, cx: &mut Context<Self>) {
        self.set_status(id, Status::Waiting);
        // A folder that could never be looked through may be fine by now.
        let unknown = self.transfer(id).filter(|file| file.files == Some(0));
        if let Some(path) = unknown.and_then(|folder| folder.path.clone()) {
            self.look_through(id, path, cx);
        }
        self.send_now(cx);
        cx.notify();
    }

    fn find(&mut self, id: u64) -> Option<&mut Transfer> {
        self.transfers.iter_mut().find(|transfer| transfer.id == id)
    }

    fn set_status(&mut self, id: u64, status: Status) {
        if let Some(transfer) = self.find(id) {
            transfer.status = status;
        }
    }
}

#[cfg(debug_assertions)]
impl FilesScreen {
    /// Brings the pretend phone to life when it's the one that's connected.
    fn set_pretend(&mut self, cx: &mut Context<Self>) {
        use crate::pretend::{self, Pretend};

        if let Some(old) = self.pretend.take() {
            drop_later(old, cx);
        }
        let phone = self.phone.as_ref().map(|phone| phone.fingerprint);
        let pretend = pretend::device().ok().map(|phone| phone.fingerprint);
        if phone.is_some() && phone == pretend {
            let started = me().and_then(|me| Pretend::start(me.identity.fingerprint()));
            self.pretend = started.ok();
        }
    }

    pub(super) fn send_me_something(&mut self, cx: &mut Context<Self>) {
        if let Some(Err(error)) = self.pretend.as_mut().map(|phone| phone.send_something()) {
            let name = self.phone_name();
            self.receive_problem = Some(problem::words(error, During::Saving, &name));
            cx.notify();
        }
    }
}

impl Moving {
    fn progress(&mut self, bytes_done: u64, size: u64) -> Status {
        let elapsed = self.since.get_or_insert_with(Instant::now).elapsed();
        let speed = bytes_done as f64 / elapsed.as_secs_f64().max(0.001);
        let left = size.saturating_sub(bytes_done) as f64 / speed.max(1.);
        Status::Active {
            bytes_done,
            // The first moments say little about the rest.
            seconds_left: (elapsed > Duration::from_secs(1)).then_some(left.ceil() as u64),
        }
    }
}

fn finished() -> Status {
    Status::Finished {
        at: SystemTime::now(),
    }
}

/// Which file goes next: the oldest that's waiting, as its place in `transfers`, where the newest
/// is first. `None` while that's a folder that's still being looked through, so that everything
/// goes in the order it was added.
fn next_to_send(transfers: &[Transfer], is_looked_through: impl Fn(u64) -> bool) -> Option<usize> {
    let next = transfers.iter().rposition(|transfer| {
        transfer.direction == Direction::ToPhone && transfer.status == Status::Waiting
    });
    next.filter(|index| !is_looked_through(transfers[*index].id))
}

/// Whether something from the link with this number still counts. `now` is the number of the link
/// there is, if there is one: a phone that was paired since has a link of its own.
fn is_current(number: usize, now: Option<usize>) -> bool {
    now == Some(number)
}

/// Whether the phone hears that it's disconnected. Only when someone here pressed the button: a
/// phone that said so itself knows it, and every other goodbye is only for now.
fn tells_the_phone(why: PhoneChanged) -> bool {
    why == PhoneChanged::Disconnected
}

/// Why a file that was on its way didn't get there when the phone changed.
fn why_unfinished(why: PhoneChanged, phone: &str) -> String {
    match why {
        PhoneChanged::Forgotten => format!("{phone} disconnected"),
        PhoneChanged::Connected | PhoneChanged::Disconnected => format!("You disconnected {phone}"),
    }
}

/// What was waiting, asked or moving failed, in both directions. What was over stays as it was.
fn fail_unfinished(transfers: &mut [Transfer], reason: &str) {
    for transfer in transfers.iter_mut().filter(|transfer| !transfer.is_over()) {
        let reason = reason.to_owned();
        transfer.status = Status::Failed { reason };
    }
}

/// How long to wait before looking for news again. It doesn't count as away until that's certain
/// (`presence.rs`).
fn pause(is_moving: bool, is_away: bool, is_expected: bool) -> Duration {
    if is_moving {
        CHECK_BUSY
    } else if is_away && !is_expected {
        CHECK_AWAY
    } else {
        CHECK_QUIET
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn transfer(id: u64, direction: Direction, status: Status) -> Transfer {
        Transfer {
            id,
            name: "Beach.jpg".into(),
            size: 3_800_000,
            files: None,
            direction,
            status,
            path: None,
        }
    }

    #[test]
    fn files_go_in_the_order_they_were_added() {
        let waiting = |id| transfer(id, Direction::ToPhone, Status::Waiting);
        // Newest first, as on the screen.
        let mut transfers = vec![
            waiting(3),
            waiting(2),
            transfer(1, Direction::FromPhone, Status::Asking),
            transfer(0, Direction::ToPhone, finished()),
        ];
        assert_eq!(next_to_send(&transfers, |_| false), Some(1));
        // A folder that's still being looked through holds up what was added after it.
        assert_eq!(next_to_send(&transfers, |id| id == 2), None);
        assert_eq!(next_to_send(&transfers, |id| id == 3), Some(1));
        // Stopped, or it turned out to be empty.
        transfers.remove(1);
        assert_eq!(next_to_send(&transfers, |id| id == 2), Some(0));
        assert_eq!(next_to_send(&transfers[1..], |_| false), None);
    }

    #[test]
    fn nothing_is_left_asking_after_disconnecting() {
        let active = Status::Active {
            bytes_done: 5,
            seconds_left: None,
        };
        let stopped = Status::Failed {
            reason: "Zoë’s phone stopped it".into(),
        };
        let done = finished();
        let mut transfers = vec![
            transfer(5, Direction::FromPhone, Status::Asking),
            transfer(4, Direction::FromPhone, active.clone()),
            transfer(3, Direction::ToPhone, Status::Waiting),
            transfer(2, Direction::ToPhone, active),
            transfer(1, Direction::ToPhone, stopped.clone()),
            transfer(0, Direction::FromPhone, done.clone()),
        ];
        fail_unfinished(&mut transfers, "You disconnected Zoë’s phone");

        let reason = "You disconnected Zoë’s phone".to_owned();
        let statuses: Vec<_> = transfers.into_iter().map(|file| file.status).collect();
        let mut expected = vec![Status::Failed { reason }; 4];
        expected.extend([stopped, done]);
        assert_eq!(statuses, expected);
    }

    #[test]
    fn only_the_button_tells_the_phone() {
        assert!(tells_the_phone(PhoneChanged::Disconnected));
        assert!(!tells_the_phone(PhoneChanged::Forgotten));
        // Also when the app starts with the phone it knows.
        assert!(!tells_the_phone(PhoneChanged::Connected));
    }

    #[test]
    fn unfinished_files_say_who_disconnected() {
        let says = |why| why_unfinished(why, "Zoë’s phone");
        assert_eq!(
            says(PhoneChanged::Disconnected),
            "You disconnected Zoë’s phone"
        );
        assert_eq!(says(PhoneChanged::Forgotten), "Zoë’s phone disconnected");
    }

    #[test]
    fn only_the_link_there_is_can_forget_the_phone() {
        assert!(is_current(2, Some(2)));
        // Another phone was paired since, or the same one again.
        assert!(!is_current(1, Some(2)));
        // It was disconnected here in the meantime.
        assert!(!is_current(2, None));
    }

    #[test]
    fn looks_less_often_while_the_phone_is_away() {
        assert_eq!(pause(false, true, false), CHECK_AWAY);
        // It may be back any moment.
        assert_eq!(pause(false, true, true), CHECK_QUIET);
        assert_eq!(pause(false, false, false), CHECK_QUIET);
        assert_eq!(pause(true, false, false), CHECK_BUSY);
        assert_eq!(pause(true, true, false), CHECK_BUSY);
    }
}
