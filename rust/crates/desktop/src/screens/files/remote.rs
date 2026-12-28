//! The phone as this computer's trackpad and slide clicker. It's here because everything shares the
//! one link. What the phone does with it is in `remote/`.
//!
//! The link only allows it while someone switched it on for this phone and the system lets
//! SyncBridge do it. Otherwise the phone is told no, and doesn't move a pointer that stands still.
//! Whoever stops it at this computer switches it off, or the phone would be back at once.

use std::time::{Duration, Instant};

use gpui::{AsyncApp, Context, Task, WeakEntity};
use syncbridge_core::net::RemoteEvent;

use super::also::short_name;
use super::{FilesScreen, PermissionMissing, RemoteAsked, RemoteChanged};
use crate::remote::{self, Control};

/// How long a question has to be there before a yes counts. Whoever clicks or types right when it
/// shows up meant something else, like the second click of a double click. The panel under the
/// icon takes no press for as long after what it asks has changed.
pub const READABLE_AFTER: Duration = Duration::from_millis(500);

pub(super) struct Controlled {
    /// Someone switched it on. It belongs to the phone it was switched on for.
    is_on: bool,
    /// Whether the system lets SyncBridge do it. `None` until it said so.
    is_allowed: Option<bool>,
    /// It was switched on a moment ago, so whoever did that sees what's missing.
    may_ask: bool,
    /// The phone's person would like to use it.
    asked: Option<Asked>,
    /// The question on the screen, and since when.
    shown: Option<(Question, Instant)>,
    /// While the phone is in control.
    running: Option<(Control, Task<()>)>,
    /// Notices when the system changes its mind. Only while it's switched on and there's a phone.
    watching: Option<Task<()>>,
}

#[derive(Clone, Copy)]
struct Asked {
    /// Files that were offered before have a lower number than this.
    at: u64,
    /// Someone said yes, and now it's up to the system.
    has_yes: bool,
}

impl Controlled {
    /// Off, until there's a phone that it was switched on for (`FilesScreen::set_phone`).
    pub fn off() -> Self {
        Self {
            is_on: false,
            is_allowed: None,
            may_ask: false,
            asked: None,
            shown: None,
            running: None,
            watching: None,
        }
    }

    /// As it was when this phone was last connected. Nobody just asked for it, so nothing opens by itself.
    pub fn restore(&mut self, is_on: bool) {
        self.is_on = is_on;
        self.may_ask = false;
    }

    fn choose(&mut self, on: bool) {
        self.is_on = on;
        self.may_ask = on;
    }
}

/// What someone has to answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Question {
    /// Whether to take the file with this number.
    File(u64),
    /// Whether the phone may control this computer.
    Remote,
    /// Whether to open the web address that the phone offers. The number is the link's for the
    /// question, so a yes can only be about the address that was on the screen.
    Link(u64),
}

/// Whether the link lets the phone take over. Without the permission it doesn't, so that the phone
/// hears a plain no.
fn may_start(is_on: bool, is_allowed: Option<bool>) -> bool {
    is_on && is_allowed == Some(true)
}

/// The question to show, of which there's one at a time. The one that came first stays until it's
/// answered. If another could take its place, a click on its way to "No thanks" would land on
/// something else. `offer` is the oldest file, `asked` when the phone asked about the remote, and
/// `link` when it offered a web address, with the link's number for that question. Each has a
/// number of its own, in the order they came.
///
/// While the phone is in control nothing is asked: its own pointer could say yes. A file or an
/// address waits until that's over, and the remote isn't asked about.
fn question(
    offer: Option<u64>,
    asked: Option<u64>,
    link: Option<(u64, u64)>,
    is_controlled: bool,
) -> Option<Question> {
    if is_controlled {
        return None;
    }
    let remote = asked.map(|at| (at, Question::Remote));
    let file = offer.map(|file| (file, Question::File(file)));
    let link = link.map(|(at, id)| (at, Question::Link(id)));
    let all = [remote, file, link].into_iter().flatten();
    all.min_by_key(|(at, _)| *at).map(|(_, question)| question)
}

/// Whether a yes to `to` counts. It doesn't if something else is on the screen by now, or if this
/// has only just appeared.
fn may_say_yes(to: Question, shown: Option<(Question, Instant)>, now: Instant) -> bool {
    shown.is_some_and(|(question, since)| {
        question == to && now.duration_since(since) >= READABLE_AFTER
    })
}

/// What happens after someone said yes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AfterYes {
    /// The phone hears it.
    Tell,
    /// The system has to allow it first.
    AskSystem,
    /// Nobody knows yet whether it does.
    Wait,
}

fn after_yes(is_allowed: Option<bool>) -> AfterYes {
    match is_allowed {
        Some(true) => AfterYes::Tell,
        Some(false) => AfterYes::AskSystem,
        None => AfterYes::Wait,
    }
}

/// The question about the remote.
pub fn may_it_control(phone: &str) -> String {
    let name = short_name(phone);
    format!("Let {name} move the pointer, click and type here?")
}

impl FilesScreen {
    /// What someone chose, which is also what the switch shows. Whether macOS goes along with it is
    /// said under the switch.
    pub fn lets_phone_control(&self) -> bool {
        self.controlled.is_on
    }

    /// What the system says about it. `None` while nobody switched it on, or it hasn't answered.
    pub fn is_control_allowed(&self) -> Option<bool> {
        self.controlled.is_allowed
    }

    /// Whether the phone may take over right now: someone switched it on, and the system lets
    /// SyncBridge do it.
    pub(super) fn may_be_controlled(&self) -> bool {
        may_start(self.controlled.is_on, self.controlled.is_allowed)
    }

    /// Where the phone moved the pointer, as a share of its screen.
    pub fn pointer(&self) -> Option<(f32, f32)> {
        self.controlled.running.as_ref()?.0.pointer()
    }

    /// Whether the phone wants the spot around the pointer right now. Never without a remote.
    pub fn shows_spot(&self) -> bool {
        let running = self
            .controlled
            .running
            .as_ref()
            .filter(|_| self.draws_spot());
        running.is_some_and(|(control, _)| control.shows_spot())
    }

    /// Whether the phone is in control right now.
    pub fn is_controlled(&self) -> bool {
        self.controlled.running.is_some()
    }

    /// What to ask, in the bubble or in the big window.
    pub fn question(&self) -> Option<Question> {
        let offer = self.offer().map(|offer| offer.id);
        // After a yes there's nothing left to ask.
        let asked = self.controlled.asked.filter(|asked| !asked.has_yes);
        let link = self.asked_about_address();
        question(
            offer,
            asked.map(|asked| asked.at),
            link,
            self.is_controlled(),
        )
    }

    /// Whether the phone's person asked for the remote, and nobody here has said yet.
    pub(super) fn is_asked_about_remote(&self) -> bool {
        self.controlled.asked.is_some_and(|asked| !asked.has_yes)
    }

    /// Someone answered the question that was there when the button was drawn.
    pub fn answer(&mut self, to: Question, accept: bool, cx: &mut Context<Self>) {
        self.look_at_question();
        let is_there = self.question() == Some(to);
        if !is_there || accept && !may_say_yes(to, self.controlled.shown, Instant::now()) {
            return;
        }
        match to {
            Question::File(_) => self.settle(accept, cx),
            Question::Remote if accept => self.let_phone_control(true, cx),
            Question::Remote => self.refuse_question(),
            Question::Link(id) => self.answer_address(id, accept, cx),
        }
        self.look_at_question();
        cx.notify();
    }

    /// Remembers since when the question is there. Called whenever it can have changed.
    pub(super) fn look_at_question(&mut self) {
        let question = self.question();
        if self.controlled.shown.map(|(shown, _)| shown) != question {
            self.controlled.shown = question.map(|question| (question, Instant::now()));
        }
    }

    fn refuse_question(&mut self) {
        if self.controlled.asked.take().is_some()
            && let Some(link) = &self.link
        {
            link.answer_remote(false);
        }
    }

    /// The switch in Settings was clicked, or someone answered the phone's question, or stopped the
    /// remote. It's remembered for this phone, for the next time it's connected. Off, it ends what's
    /// going on, and the phone can't start again before someone here says yes.
    pub fn let_phone_control(&mut self, on: bool, cx: &mut Context<Self>) {
        // It's always about one phone, so without any it can't be on.
        let on = on && self.has_phone();
        self.controlled.choose(on);
        self.remember_what_is_allowed();
        self.watch_permission(cx);
        if on {
            if let Some(asked) = &mut self.controlled.asked {
                asked.has_yes = true;
            }
            self.go_on_after_yes(cx);
        } else {
            self.refuse_question();
            self.tell_link_about_remote();
            self.end_remote_here(cx);
        }
        cx.notify();
    }

    /// Someone picked "Stop the remote".
    pub fn stop_remote(&mut self, cx: &mut Context<Self>) {
        if self.is_controlled() {
            self.let_phone_control(false, cx);
        }
    }

    /// For when the app quits. What comes back says when everything is let go of.
    pub fn let_go_of_remote(&mut self) -> Option<Control> {
        let (control, _) = self.controlled.running.take()?;
        control.stop();
        if let Some(link) = &self.link {
            link.end_remote();
        }
        Some(control)
    }

    /// Every new link starts out with a no.
    pub(super) fn tell_link_about_remote(&self) {
        if let Some(link) = &self.link {
            let may_start = may_start(self.controlled.is_on, self.controlled.is_allowed);
            link.allow_remote(may_start);
            // A computer that can't type what the phone sends doesn't say so, and the phone
            // doesn't offer its keyboard there.
            link.set_takes_text(remote::WORKS_HERE);
        }
    }

    /// The link is gone, and with it whatever the phone did or asked.
    pub(super) fn no_link_for_remote(&mut self, cx: &mut Context<Self>) {
        self.controlled.asked = None;
        self.remote_is_over(cx);
        self.no_link_for_also(cx);
    }

    pub(super) fn watch_permission(&mut self, cx: &mut Context<Self>) {
        let is_wanted = self.controlled.is_on && self.phone.is_some();
        if !is_wanted {
            self.controlled.watching = None;
            self.controlled.is_allowed = None;
        } else if self.controlled.watching.is_none() {
            self.controlled.watching = watch(cx);
        }
    }

    #[cfg_attr(not(any(target_os = "macos", windows)), allow(dead_code))]
    fn permission_changed(&mut self, is_allowed: bool, cx: &mut Context<Self>) {
        self.controlled.is_allowed = Some(is_allowed);
        self.go_on_after_yes(cx);
        if !is_allowed {
            self.end_remote_here(cx);
        }
        cx.notify();
    }

    /// It's switched on. Goes as far as the system lets it.
    fn go_on_after_yes(&mut self, cx: &mut Context<Self>) {
        // The link first: the phone starts as soon as it hears yes.
        self.tell_link_about_remote();
        match after_yes(self.controlled.is_allowed) {
            AfterYes::Tell => {
                self.controlled.may_ask = false;
                if self.controlled.asked.take().is_some()
                    && let Some(link) = &self.link
                {
                    link.answer_remote(true);
                }
            }
            AfterYes::AskSystem => {
                // The Remote screen says so, with why and the button that makes macOS ask.
                if std::mem::take(&mut self.controlled.may_ask) {
                    cx.emit(PermissionMissing);
                }
            }
            AfterYes::Wait => {}
        }
    }

    pub(super) fn remote_event(&mut self, event: RemoteEvent, cx: &mut Context<Self>) {
        match event {
            RemoteEvent::Started { remote: phone } => {
                // Someone may have stopped the one before a moment ago. Then this one is refused.
                self.remote_is_over(cx);
                let may_start = may_start(self.controlled.is_on, self.controlled.is_allowed);
                // Dropping `phone` tells it that it's over.
                if may_start && !remote::is_locked() {
                    self.take_over(phone, cx);
                }
            }
            RemoteEvent::Ended => self.remote_is_over(cx),
            RemoteEvent::Asked => {
                self.controlled.asked = Some(Asked {
                    at: self.next_id,
                    has_yes: false,
                });
                // It has a place among the files, so the question that came first can stay.
                self.next_id += 1;
                if self.is_controlled() || !remote::WORKS_HERE {
                    // There's nothing to ask, or nothing that a yes could do.
                    self.refuse_question();
                } else {
                    cx.emit(RemoteAsked);
                }
            }
            // The yes stays if someone gave it. The switch shows it, and what's missing is under it.
            RemoteEvent::AskOver => self.controlled.asked = None,
            // For the phone.
            _ => {}
        }
    }

    fn take_over(&mut self, phone: syncbridge_core::net::Remote, cx: &mut Context<Self>) {
        let Some((control, is_over)) = Control::start(phone) else {
            return;
        };
        let waiting = cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            // Also if whoever would have said so is gone.
            let was_stopped_here = is_over.await.unwrap_or(true);
            let _ = this.update(cx, |this, cx| {
                this.remote_is_over(cx);
                // Only then the link has to end it too. When the phone did, it may have started
                // again by now, and that would end the wrong one. After a locked screen it may come
                // back, so the link is told anew whether that's allowed.
                if was_stopped_here && let Some(link) = &this.link {
                    link.end_remote();
                    this.tell_link_about_remote();
                }
            });
        });
        self.controlled.running = Some((control, waiting));
        cx.emit(RemoteChanged);
        cx.notify();
    }

    /// It ended, whoever ended it. If someone pressed Esc twice, it's also switched off.
    fn remote_is_over(&mut self, cx: &mut Context<Self>) {
        let running = self.controlled.running.as_ref();
        if running.is_some_and(|(control, _)| control.is_refused()) {
            self.let_phone_control(false, cx);
        } else {
            self.end_remote_here(cx);
        }
    }

    fn end_remote_here(&mut self, cx: &mut Context<Self>) {
        // Dropping it stops it.
        if self.controlled.running.take().is_some() {
            cx.emit(RemoteChanged);
            cx.notify();
        }
    }
}

#[cfg(target_os = "macos")]
fn watch(cx: &mut Context<FilesScreen>) -> Option<Task<()>> {
    let this = cx.weak_entity();
    let changed = move |is_allowed, cx: &mut gpui::App| {
        let _ = this.update(cx, |this, cx| this.permission_changed(is_allowed, cx));
    };
    Some(crate::permissions::accessibility::watch(cx, changed))
}

/// Windows asks nobody before a program moves the pointer, so it counts as allowed from the
/// moment someone switches it on here. So does Linux: most of its desktops ask nobody, and the
/// ones that ask do so themselves, when the phone first takes over.
#[cfg(not(target_os = "macos"))]
fn watch(cx: &mut Context<FilesScreen>) -> Option<Task<()>> {
    remote::WORKS_HERE.then(|| nothing_to_allow(cx))
}

/// Says that the system allows it, a moment later, like an answer from the system would come.
#[cfg_attr(target_os = "macos", allow(dead_code))]
fn nothing_to_allow(cx: &mut Context<FilesScreen>) -> Task<()> {
    cx.spawn(async move |this, cx| {
        let _ = this.update(cx, |this, cx| this.permission_changed(true, cx));
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_phone_only_controls_when_both_say_yes() {
        assert!(may_start(true, Some(true)));
        for (is_on, is_allowed) in [
            (false, Some(true)),
            (true, Some(false)),
            // Nobody knows yet.
            (true, None),
            (false, None),
        ] {
            assert!(!may_start(is_on, is_allowed), "{is_on} {is_allowed:?}");
        }
    }

    #[test]
    fn a_yes_can_be_taken_back_before_macos_allows_it() {
        for is_allowed in [Some(false), None, Some(true)] {
            let mut controlled = Controlled::off();
            controlled.is_allowed = is_allowed;
            // `is_on` is what's drawn, and each click asks for the opposite of that (`switch_in`).
            for shows in [true, false, true, false] {
                controlled.choose(!controlled.is_on);
                assert_eq!(controlled.is_on, shows, "{is_allowed:?}");
            }
            // And it doesn't start by itself once macOS allows it.
            assert!(!may_start(controlled.is_on, Some(true)));
        }
    }

    #[test]
    fn the_question_that_came_first_stays() {
        use Question::{File, Link, Remote};
        // Files 3 and 4 were there, then the phone asked, and then file 6 came.
        let shows = |offer| question(offer, Some(5), None, false);
        assert_eq!(shows(Some(3)), Some(File(3)));
        assert_eq!(shows(Some(4)), Some(File(4)));
        assert_eq!(shows(Some(6)), Some(Remote));
        assert_eq!(shows(None), Some(Remote));
        // Answered, or never asked.
        assert_eq!(question(Some(5), None, None, false), Some(File(5)));
        assert_eq!(question(None, None, None, false), None);

        // An address has its place among them too. 70 is what the link calls its question.
        let link = Some((4, 70));
        assert_eq!(question(Some(3), Some(5), link, false), Some(File(3)));
        assert_eq!(question(Some(6), Some(5), link, false), Some(Link(70)));
        assert_eq!(question(Some(6), Some(2), link, false), Some(Remote));
        assert_eq!(question(None, None, link, false), Some(Link(70)));
    }

    #[test]
    fn nothing_is_asked_while_the_phone_could_answer() {
        for (offer, asked, link) in [
            (Some(3), None, None),
            (None, Some(3), None),
            (Some(3), Some(4), None),
            // Its own pointer could press "Open" too.
            (None, None, Some((3, 70))),
        ] {
            assert_eq!(question(offer, asked, link, true), None);
        }
    }

    #[test]
    fn a_yes_only_counts_once_the_question_could_be_read() {
        let (file, remote) = (Question::File(3), Question::Remote);
        let since = Instant::now();
        let after = |millis| since + Duration::from_millis(millis);
        let shown = Some((remote, since));
        assert!(may_say_yes(remote, shown, after(600)));
        // A double click, or a key that was on its way down.
        assert!(!may_say_yes(remote, shown, after(200)));
        // Something else is there by now, or nothing.
        assert!(!may_say_yes(file, shown, after(600)));
        assert!(!may_say_yes(remote, None, after(600)));
    }

    #[test]
    fn the_phone_hears_yes_only_once_it_works() {
        assert_eq!(after_yes(Some(true)), AfterYes::Tell);
        assert_eq!(after_yes(Some(false)), AfterYes::AskSystem);
        assert_eq!(after_yes(None), AfterYes::Wait);
    }

    #[test]
    fn a_long_name_does_not_hide_what_is_asked() {
        assert_eq!(
            may_it_control("Zoë’s phone"),
            "Let Zoë’s phone move the pointer, click and type here?"
        );
        let long = may_it_control(&"Zoë ".repeat(50));
        assert!(long.starts_with("Let Zoë Zoë") && long.chars().count() < 90);
        assert!(long.ends_with("… move the pointer, click and type here?"));
    }
}
