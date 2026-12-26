//! Sending and receiving, behind the picture. The work itself happens in `core`.

use std::io;
use std::path::PathBuf;
use std::time::{Duration, Instant, SystemTime};

use gpui::Context;
use syncbridge_core::net::{Details, Device, Error, Link, LinkEvent, Save, Side};
use syncbridge_core::{Direction, Status, Transfer, folders};

use super::{
    AlertArrived, ClipArrived, ClipReached, FileOffered, FilesScreen, Moving, PhoneDetails,
    PhoneSeen,
};
use crate::screens::connect::{drop_later, me};

/// How often to look for news: while something moves, while the phone is here, and while it's
/// away.
const CHECK_BUSY: Duration = Duration::from_millis(40);
const CHECK_QUIET: Duration = Duration::from_millis(200);
const CHECK_AWAY: Duration = Duration::from_secs(1);
/// How long the phone is expected any moment, after this computer started, woke up, changed
/// networks or opened its window.
const EXPECT_FOR: Duration = Duration::from_secs(15);

/// Shorter drops aren't worth mentioning.
const SAY_AWAY_AFTER: Duration = Duration::from_secs(2);

impl FilesScreen {
    /// Starts over with another phone, or stops when there's none.
    pub fn set_phone(&mut self, phone: Option<Device>, cx: &mut Context<Self>) {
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
        self.give_up(&format!("You disconnected {}", self.phone_name()));
        // Neither is trusting it blindly. When the app starts there was no phone before, and
        // the choice stays as it was saved.
        if self.phone.is_some() && self.takes_without_asking {
            self.take_without_asking(false, cx);
        }
        self.phone = phone;
        self.start_link(cx);
        #[cfg(debug_assertions)]
        self.set_pretend(cx);

        self.keep_checking(cx);
        cx.notify();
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

    /// Sends copied text to the phone. Returns the id that `ClipReached` has once it's there, or
    /// `None` while the phone is away: nothing is kept for later. The link is here because files
    /// were first, and everything shares the one link.
    pub fn send_clip(&self, text: String) -> Option<u64> {
        let link = self.link.as_ref()?;
        self.away_since.is_none().then(|| link.send_clip(text))
    }

    /// Tells the phone about this computer, for its Home screen. Nothing happens while it's away.
    pub fn send_details(&self, details: Details) {
        if let Some(link) = &self.link
            && self.away_since.is_none()
        {
            link.send_details(details);
        }
    }

    /// Lets go of the old link, and starts a new one if there's a phone.
    pub(super) fn start_link(&mut self, cx: &mut Context<Self>) {
        self.give_up("The connection was started again");
        if let Some(old) = self.link.take() {
            // The new one waits until this one has let go of the port.
            drop_later(old, cx);
        }
        self.sending = None;
        self.arriving.clear();
        self.receive_problem = None;
        self.away_since = Some(Instant::now());
        self.is_away = false;
        self.expected = self.away_since;

        if let Some(phone) = &self.phone {
            match me().and_then(|me| Link::start(me.identity, Side::Computer, phone)) {
                Ok(link) => self.link = Some(link),
                Err(error) => self.receive_problem = Some(error.to_string()),
            }
        }
        cx.notify();
    }

    /// The same as `send_next`, for when someone just asked for it: what comes of it shows right
    /// away.
    pub(super) fn send_now(&mut self, cx: &mut Context<Self>) {
        self.send_next(cx);
        self.keep_checking(cx);
    }

    /// Sends the oldest file that's still waiting, unless one is on its way. While the phone is
    /// away, the link lets each of them fail right away. Nothing is kept for later.
    pub(super) fn send_next(&mut self, cx: &mut Context<Self>) {
        while self.sending.is_none() {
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
                next.status = Status::Failed {
                    reason: "Not connected to your phone".into(),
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
        }
        let events: Vec<_> = self.link.iter().flat_map(Link::events).collect();
        for event in events {
            self.handle(event, cx);
            cx.notify();
        }
        let is_away = self
            .away_since
            .is_some_and(|since| since.elapsed() >= SAY_AWAY_AFTER);
        if is_away && !self.is_away {
            self.is_away = true;
            cx.emit(PhoneSeen(None));
            cx.notify();
        }
        let is_moving = self.sending.is_some() || !self.arriving.is_empty();
        let is_expected = self
            .expected
            .is_some_and(|since| since.elapsed() < EXPECT_FOR);
        pause(is_moving, self.is_away, is_expected)
    }

    fn handle(&mut self, event: LinkEvent, cx: &mut Context<Self>) {
        match event {
            LinkEvent::Here { address } => {
                self.away_since = None;
                self.is_away = false;
                cx.emit(PhoneSeen(Some(address)));
            }
            LinkEvent::Away => self.away_since = Some(Instant::now()),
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
                    self.answer(true, cx);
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
            LinkEvent::Clip { text } => cx.emit(ClipArrived(text)),
            // Whether it arrived isn't shown. If it didn't, the phone is away, and that is shown.
            LinkEvent::ClipSent { id } => cx.emit(ClipReached(id)),
            // So nobody hears that it's there, and it goes again when the phone is back.
            LinkEvent::ClipFailed { .. } => {}
            LinkEvent::Details { details } => cx.emit(PhoneDetails(details)),
            LinkEvent::Alert { alert } => cx.emit(AlertArrived(alert)),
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
                let reason = match error {
                    Error::Away => format!("{} is away", self.phone_name()),
                    error => error.to_string(),
                };
                self.end(id, Status::Failed { reason }, cx);
            }
            LinkEvent::Stopped(error) => {
                let reason = error.to_string();
                self.link = None;
                self.away_since = Some(Instant::now());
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

    /// Accepts or declines the file that the phone offers.
    pub fn answer(&mut self, accept: bool, cx: &mut Context<Self>) {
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
                let reason = error.to_string();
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
            self.receive_problem = Some(error.to_string());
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

/// What was waiting, asked or moving failed, in both directions. What was over stays as it was.
fn fail_unfinished(transfers: &mut [Transfer], reason: &str) {
    for transfer in transfers.iter_mut().filter(|transfer| !transfer.is_over()) {
        let reason = reason.to_owned();
        transfer.status = Status::Failed { reason };
    }
}

/// How long to wait before looking for news again. In the first two seconds without the phone it
/// doesn't count as away yet.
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
            reason: "The other device stopped it".into(),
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
    fn looks_less_often_while_the_phone_is_away() {
        assert_eq!(pause(false, true, false), CHECK_AWAY);
        // It may be back any moment.
        assert_eq!(pause(false, true, true), CHECK_QUIET);
        assert_eq!(pause(false, false, false), CHECK_QUIET);
        assert_eq!(pause(true, false, false), CHECK_BUSY);
        assert_eq!(pause(true, true, false), CHECK_BUSY);
    }
}
