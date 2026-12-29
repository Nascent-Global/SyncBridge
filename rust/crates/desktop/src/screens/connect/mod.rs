//! The only screen until a phone is connected: a QR code to scan, and the question whether the
//! phone that's connecting is the right one. The phone finds this computer and asks. This computer
//! lists no phones and asks none.

mod code;
mod material;
mod nearby;
mod radar;
mod small;

use std::io;
use std::net::IpAddr;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use gpui::{
    Context, Entity, EventEmitter, Task, TimedTransformation, Transformation, Window, div,
    prelude::*, px,
};
use syncbridge_core::net::{
    Device, Error, Event, Fingerprint, Identity, Me, PAIRING_BY_NUMBER, Paired, Search, Session,
    Side,
};
use syncbridge_core::{folders, user};

use super::READABLE_AFTER;
use super::problem::{self, During};
use crate::permissions::Known;
use crate::sidebar::TURNING;
use crate::theme;
use crate::ui::{Motion, icon, link, window_drag_area};
use code::{Drawing, Showing};
pub use small::Pairing;

/// How often to look for news from the background.
const CHECK_EVERY: Duration = Duration::from_millis(150);

/// How often to see if this computer is still on the same network.
const CHECK_NETWORK_EVERY: Duration = Duration::from_secs(2);

/// When the network can't be searched. On a Mac that's a permission, and `nearby.rs` has a button
/// for it. It can't get further than Privacy & Security, so the rest of the way is said here. On
/// Linux it's a firewall that's known to keep the phone out, and the button goes to SyncBridge's
/// own page of permissions, which says what's in the way and asks the firewall. Windows has no
/// page that helps, so nobody knows why.
pub(super) const BLOCKED: &str = if cfg!(target_os = "macos") {
    "SyncBridge isn’t allowed to use the local network yet. It’s in Privacy & Security, then Local \
     Network"
} else if cfg!(target_os = "linux") {
    "Your phone can’t reach this computer yet. Settings says what’s in the way"
} else {
    "SyncBridge can’t look for phones on this network. Scanning the code may still work"
};

/// While pairing by number has to wait. It can be someone playing tricks, and the code still works.
const PAUSED: &str = "Too many devices asked to connect. Scan the code instead";

/// How long it takes to show that a yes was taken.
const TAKING: Duration = Duration::from_millis(180);

/// Also what the greyed code says, for whoever scans it anyway.
const NO_NETWORK: &str = "This computer isn’t on a network";

/// What there is to do without a phone, wherever the code is shown.
pub const SCAN: &str = "Scan to connect your phone";

/// The sentence under that while there's nothing else to say.
const ON_THE_SAME_WIFI: &str = "Open SyncBridge on your phone, on the same Wi-Fi";

/// The white card behind the QR code. It becomes the phone, so the window draws it.
pub const CARD: f32 = 224.;
/// From the top of this screen to the middle of the card.
pub const CARD_MIDDLE: f32 = 258.;
/// How tall everything on this screen is together.
pub const CONTENT: f32 = 640.;

/// Another phone, or none.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PhoneChanged {
    /// It was just paired, or the app started and knows it from before.
    Connected,
    /// Someone pressed "Disconnect" here. Only then is the phone told.
    Disconnected,
    /// Someone disconnected this computer on the phone.
    Forgotten,
}

/// Whether the phone is remembered couldn't be changed on the disk, and this is what to say about
/// it. This screen isn't there with a phone, so the window says it.
pub struct NotSaved(pub String);

pub struct ConnectScreen {
    title: String,
    /// Only while the window is open and no phone is connected. What it finds is shown nowhere:
    /// it's how the app knows whether the local network may be used.
    search: Option<Search>,
    /// The search heard a phone, which says that the local network can be used.
    has_found: bool,
    /// Lets phones find this computer, just as long.
    findable: Option<Session>,
    /// What this computer told phones it's called, once it let itself be found.
    name: Option<String>,
    /// Knows whether the network can be searched, from what `check` tells it.
    known: Entity<Known>,
    /// Too many devices asked to pair, so for now nobody can by comparing a number.
    is_paused: bool,
    asking: Option<Asking>,
    /// The yes to its number was taken here.
    taken: Motion,
    /// In Material: the phone's shape turns into another one when there's a number to compare.
    shape: Motion,
    showing: Option<Showing>,
    drawing: Option<Drawing>,
    has_network: bool,
    network_checked: Instant,
    /// What went wrong last time.
    problem: Option<String>,
    pub phone: Option<Device>,
    /// How often a phone was disconnected. A session from before that has nothing to say any more.
    disconnected: usize,
    checking: Option<Task<()>>,
    /// Whether pairing by number, and by code, got SyncBridge's own port.
    number_port: OwnPort,
    code_port: OwnPort,
}

/// Whether one way of pairing waits on SyncBridge's own port. If another program has that port,
/// the engine takes a free one and says so (`Event::PortTaken`). A firewall only lets the own
/// ports in, so Permissions says it on Linux while one is on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct OwnPort {
    /// It was taken the last time anyone knew. This stays while a new session is starting, so
    /// that nothing says for a moment that all is well.
    is_taken: bool,
    /// The session that's running now said so.
    said_now: bool,
}

impl OwnPort {
    /// A new session starts. It hasn't said anything yet.
    pub(super) fn starts(&mut self) {
        self.said_now = false;
    }

    /// The session had to take another port.
    fn was_taken(&mut self) {
        (self.is_taken, self.said_now) = (true, true);
    }

    /// The session is up. If it had to move, it said so before this.
    pub(super) fn is_up(&mut self) {
        self.is_taken = self.said_now;
    }
}

/// What to do about a phone that turns out to be paired just as its session was let go.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Late {
    /// Both people said yes, and the phone counts on it.
    Keep,
    /// The session wrote it into the list, and it shouldn't be there.
    Forget,
    /// It's the one that's connected already.
    Known,
}

/// `was_refused` says that someone said no after all, or disconnected since. Only one phone at a
/// time can be connected, and the first one stays.
fn late(paired: Fingerprint, connected: Option<Fingerprint>, was_refused: bool) -> Late {
    match connected {
        Some(phone) if phone == paired => Late::Known,
        None if !was_refused => Late::Keep,
        _ => Late::Forget,
    }
}

/// Whether an answer still counts. `seen` is the number that was on the screen when the button was
/// drawn, and `asked` the one that's asked about by now.
fn is_about(seen: &str, asked: Option<&str>) -> bool {
    asked == Some(seen)
}

/// Whether an answer counts: only for the number that's asked about, and only once that has
/// stood there long enough to be read. `asked` is that number, with how long ago it came up. When
/// one phone's visit ends just before a click, the next phone's number comes up under the
/// pointer, and that click was meant for what was there before. The panel under the icon takes
/// no press for as long after what it asks has changed. The keyboard gets here too.
fn may_answer(seen: &str, asked: Option<(&str, Duration)>) -> bool {
    asked.is_some_and(|(number, stood)| is_about(seen, Some(number)) && stood >= READABLE_AFTER)
}

/// How the other way of connecting works, under the code: the phone finds this computer, and one
/// tap there asks. `name` is what this computer tells phones it's called.
fn other_way(name: Option<&str>) -> String {
    let name = name.unwrap_or("this computer");
    format!("Or open SyncBridge on your phone and tap {name}")
}

/// A phone found this computer and asks to connect, by comparing a number. `ConnectScreen::findable`
/// does the talking.
struct Asking {
    name: String,
    /// To compare with the phone.
    number: String,
    /// When that number came up here. An answer right then doesn't count: see `may_answer`.
    since: Instant,
    /// We said yes, and now it's up to the phone.
    we_agree: bool,
}

/// How far that is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// Someone here has to compare the numbers.
    Comparing,
    /// Someone here said yes, and the phone's person hasn't yet.
    Waiting,
}

impl Asking {
    /// The number that's asked about, and how long it has stood here.
    fn asked(&self) -> (&str, Duration) {
        (&self.number, self.since.elapsed())
    }

    fn step(&self) -> Step {
        if self.we_agree {
            Step::Waiting
        } else {
            Step::Comparing
        }
    }

    /// The title, and up to two lines under it. The number stays until it's over, because the
    /// phone's person may still be comparing.
    fn words(&self) -> [String; 3] {
        let (name, number) = (&self.name, &self.number);
        let compare = format!("Does {name} show {number}?");
        match self.step() {
            Step::Comparing => [
                compare,
                "So nobody else can pretend to be your phone".into(),
                String::new(),
            ],
            Step::Waiting => [
                compare,
                format!("Waiting for {name}"),
                "Tap “Yes, they match” there too".into(),
            ],
        }
    }
}

impl EventEmitter<PhoneChanged> for ConnectScreen {}
impl EventEmitter<NotSaved> for ConnectScreen {}

impl ConnectScreen {
    pub fn new(first_name: Option<&str>, known: Entity<Known>) -> Self {
        // A damaged list is put aside right here. Pairing starts from the list as it is, and with
        // a damaged one no phone could be paired at all.
        let (phone, problem) = match list().and_then(|path| load_or_put_aside(&path)) {
            Ok((paired, was_damaged)) => (
                paired.devices().last().cloned(),
                was_damaged.then(|| {
                    "The list of paired phones was damaged. Connect your phone again".into()
                }),
            ),
            Err(error) => (None, Some(in_words(error, None))),
        };
        Self {
            title: match first_name {
                Some(name) => format!("{SCAN}, {name}"),
                None => SCAN.into(),
            },
            search: None,
            has_found: false,
            findable: None,
            name: None,
            known,
            is_paused: false,
            asking: None,
            taken: Motion::new(false, TAKING),
            shape: Motion::new(false, TURNING),
            showing: None,
            drawing: None,
            has_network: true,
            network_checked: Instant::now(),
            problem,
            phone,
            disconnected: 0,
            checking: None,
            number_port: OwnPort::default(),
            code_port: OwnPort::default(),
        }
    }

    /// Shows a code and starts searching. Called when the window opens, and when the panel under
    /// the icon does: only while someone is looking at one of them.
    pub fn start(&mut self, cx: &mut Context<Self>) {
        if self.phone.is_some() || self.search.is_some() {
            return;
        }
        self.search = Search::start(Side::Phone).ok();
        self.be_findable(cx);
        self.show_code(cx);
        self.tell_how_the_search_goes(cx);
        self.checking = Some(cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(CHECK_EVERY).await;
                if this.update(cx, |this, cx| this.check(cx)).is_err() {
                    return;
                }
            }
        }));
        cx.notify();
    }

    /// Stops everything. Called when the window and the panel are both closed, or when a phone is
    /// connected.
    pub fn stop(&mut self, cx: &mut Context<Self>) {
        self.search = None;
        self.checking = None;
        self.has_found = false;
        self.asking = None;
        if let Some(session) = self.findable.take() {
            self.let_go(session, false, cx);
        }
        self.is_paused = false;
        self.hide_code(cx);
        // Nothing waits on a port any more, so none is in anyone's way.
        (self.number_port, self.code_port) = Default::default();
        self.known
            .update(cx, |known, cx| known.port_taken(false, cx));
        cx.notify();
    }

    /// Asks for SyncBridge's own ports once more, after another program had one of them: "Try
    /// again" on the Local network line. Not while a phone is being connected, which would
    /// end that.
    pub fn take_ports_again(&mut self, cx: &mut Context<Self>) {
        if self.checking.is_none() || self.asking.is_some() {
            return;
        }
        self.be_findable(cx);
        self.show_code(cx);
        cx.notify();
    }

    /// Ends a session away from the screen, because that can take a moment. The phone may have
    /// said yes just before, and then the two are paired after all. `was_refused` says that
    /// someone here didn't want that.
    fn let_go(&self, session: Session, was_refused: bool, cx: &mut Context<Self>) {
        let before = self.disconnected;
        let ending = async move { session.finish() };
        let ending = cx.background_executor().spawn(ending);
        cx.spawn(async move |this, cx| {
            let mut events = ending.await.into_iter();
            let paired = events.find_map(|event| match event {
                Event::Paired(phone) => Some(phone),
                _ => None,
            });
            if let Some(phone) = paired {
                let _ = this.update(cx, |this, cx| {
                    let was_refused = was_refused || this.disconnected != before;
                    this.paired_late(phone, was_refused, cx);
                });
            }
        })
        .detach();
    }

    fn paired_late(&mut self, phone: Device, was_refused: bool, cx: &mut Context<Self>) {
        let connected = self.phone.as_ref().map(|phone| phone.fingerprint);
        match late(phone.fingerprint, connected, was_refused) {
            Late::Keep => self.set_phone(phone, cx),
            Late::Known => {}
            Late::Forget => {
                let forgotten = list().and_then(|path| forget_in(&path, phone.fingerprint));
                if let Err(error) = forgotten {
                    let why = problem::words(error, During::Saving, &phone.name);
                    cx.emit(NotSaved(format!(
                        "{} couldn’t be forgotten. {why}",
                        phone.name
                    )));
                }
            }
        }
        cx.notify();
    }

    /// Lets phones on this network find this computer. Also starts over if it already did.
    fn be_findable(&mut self, cx: &mut Context<Self>) {
        if let Some(old) = self.findable.take() {
            // It starts over to take back a yes.
            self.let_go(old, true, cx);
        }
        // The same port every time, so that a firewall can be told to let it in.
        let port = ([0, 0, 0, 0], PAIRING_BY_NUMBER).into();
        let session = me().and_then(|me| {
            let name = me.name.clone();
            let session = Session::be_found(me, Side::Computer, port, list()?)?;
            Ok((session, name))
        });
        match session {
            Ok((session, name)) => {
                self.findable = Some(session);
                self.name = Some(name);
                self.number_port.starts();
            }
            Err(error) => self.went_wrong(error, None),
        }
    }

    /// Says what went wrong, with the name of the phone if it's known.
    fn went_wrong(&mut self, error: impl Into<Error>, phone: Option<&str>) {
        self.problem = Some(in_words(error, phone));
    }

    /// Whoever shows whether the local network can be used goes by this: this screen, and
    /// Permissions.
    fn tell_how_the_search_goes(&self, cx: &mut Context<Self>) {
        // Without a search there's nothing to ask with, which is the same as a no.
        let is_blocked = self.search.as_ref().is_none_or(Search::is_blocked);
        let (has_network, has_found) = (self.has_network, self.has_found);
        let port_taken = self.number_port.is_taken || self.code_port.is_taken;
        self.known.update(cx, |known, cx| {
            let seen = known.seen().searched(has_network, is_blocked, has_found);
            known.network(seen, cx);
            known.port_taken(port_taken, cx);
        });
    }

    /// As when a phone found this computer and asks to connect, long enough ago for an answer to
    /// count.
    #[cfg(test)]
    pub fn is_asked(&mut self, name: &str, cx: &mut Context<Self>) {
        let since = Instant::now().checked_sub(READABLE_AFTER);
        self.asking = Some(Asking {
            name: name.into(),
            number: "123 456".into(),
            since: since.expect("the computer runs for longer than that"),
            we_agree: false,
        });
        cx.notify();
    }

    /// Someone has something to answer or to wait for here.
    pub fn is_asking(&self) -> bool {
        self.asking.is_some()
    }

    /// Catches up with what happened in the background.
    fn check(&mut self, cx: &mut Context<Self>) {
        // Nobody is shown what was found. That something was heard is all that counts.
        let has_found = |search: &Search| !search.devices().is_empty();
        self.has_found = self.search.as_ref().is_some_and(has_found);
        let is_paused = self.findable.as_ref().is_some_and(Session::is_paused);
        if is_paused != self.is_paused {
            self.is_paused = is_paused;
            cx.notify();
        }
        if self.network_checked.elapsed() > CHECK_NETWORK_EVERY {
            self.network_checked = Instant::now();
            self.check_address(cx);
        }
        let findable: Vec<_> = self.findable.iter().flat_map(Session::events).collect();
        for event in findable {
            match event {
                Event::PortTaken => {
                    self.number_port.was_taken();
                    continue;
                }
                Event::Waiting => {
                    self.number_port.is_up();
                    continue;
                }
                Event::Number { number, name } => {
                    if self.asking.is_none() {
                        self.problem = None;
                        self.asking = Some(Asking {
                            name,
                            number,
                            since: Instant::now(),
                            we_agree: false,
                        });
                    } else if let Some(findable) = &self.findable {
                        // Busy with another phone.
                        findable.answer_to(&number, false);
                    }
                }
                Event::Paired(phone) => self.set_phone(phone, cx),
                // Someone can knock and leave again before there was anything to see.
                Event::Failed(error) if self.asking.is_some() => {
                    let name = self.asking.take().map(|asking| asking.name);
                    self.went_wrong(error, name.as_deref());
                }
                _ => continue,
            }
            cx.notify();
        }

        // In Material the phone's shape turns when there's a number to compare.
        self.shape.set(self.asking.is_some());

        let showing = self
            .showing
            .iter()
            .flat_map(|showing| showing.session.events());
        let showing: Vec<_> = showing.collect();
        for event in showing {
            match event {
                Event::PortTaken => self.code_port.was_taken(),
                Event::Code(code) => {
                    self.code_port.is_up();
                    self.draw_code(code);
                }
                Event::Paired(phone) => self.set_phone(phone, cx),
                Event::Failed(Error::CodeExpired) => self.show_code(cx),
                Event::Failed(error) => {
                    self.show_code(cx);
                    self.went_wrong(error, None);
                }
                _ => {}
            }
            cx.notify();
        }
        // After the sessions had their say, so that a port that was got back counts at once.
        // Not once a phone was connected just now: then everything here has stopped.
        if self.checking.is_some() {
            self.tell_how_the_search_goes(cx);
        }
    }

    pub fn set_phone(&mut self, phone: Device, cx: &mut Context<Self>) {
        self.stop(cx);
        // Only one phone at a time, even if two of them were quick.
        self.problem = None;
        if let Err(error) = remember(Some(phone.clone())) {
            let name = &phone.name;
            let why = problem::words(error, During::Saving, name);
            cx.emit(NotSaved(format!(
                "{name} couldn’t be saved for next time. {why}"
            )));
        }
        self.phone = Some(phone);
        cx.emit(PhoneChanged::Connected);
    }

    /// Yes, the phone shows `number` too: the one that was there when the button was drawn. By now
    /// there can be another one, which nobody compared, or this one has only just come up.
    pub fn agree(&mut self, number: &str, cx: &mut Context<Self>) {
        if let Some(asking) = &mut self.asking
            && may_answer(number, Some(asking.asked()))
        {
            if let Some(session) = &self.findable {
                session.answer_to(number, true);
            }
            asking.we_agree = true;
            self.taken.jump(false);
            self.taken.set(true);
            cx.notify();
        }
    }

    /// Someone pressed "No". `number` is the one that was on the screen. It counts when "Yes,
    /// they match" would.
    pub fn refuse(&mut self, number: &str, cx: &mut Context<Self>) {
        if may_answer(number, self.asking.as_ref().map(Asking::asked)) {
            self.end_asking(cx);
        }
    }

    /// Stops pairing by number, because someone here said no.
    fn end_asking(&mut self, cx: &mut Context<Self>) {
        match self.asking.take() {
            // A yes can't be taken back, except by hanging up.
            Some(asking) if asking.we_agree => self.be_findable(cx),
            Some(asking) => {
                if let Some(findable) = &self.findable {
                    findable.answer_to(&asking.number, false);
                }
            }
            None => {}
        }
        cx.notify();
    }

    /// Remembers where the phone is now.
    pub fn phone_moved(&mut self, address: IpAddr) {
        let Some(phone) = &mut self.phone else { return };
        if phone.address != address {
            phone.address = address;
            // If this fails, the phone is searched for again next time.
            let _ = list()
                .and_then(|path| Paired::load(&path))
                .and_then(|mut paired| paired.moved(phone.fingerprint, address));
        }
    }

    /// Forgets the phone, and starts looking for another one.
    pub fn disconnect(&mut self, cx: &mut Context<Self>) {
        match remember(None) {
            Ok(()) => {
                self.phone = None;
                self.disconnected += 1;
                self.problem = None;
                self.drawing = None;
                cx.emit(PhoneChanged::Disconnected);
                self.start(cx);
            }
            Err(error) => {
                let name = self.phone.as_ref().map(|phone| phone.name.as_str());
                let name = name.unwrap_or("Your phone");
                let why = problem::words(error, During::Saving, name);
                cx.emit(NotSaved(format!("{name} is still connected. {why}")));
            }
        }
        cx.notify();
    }

    /// Someone disconnected this computer on the phone, so it's forgotten here too. The screen says
    /// so the next time anyone looks at it. The search starts with the window, as always.
    pub fn forgotten(&mut self, cx: &mut Context<Self>) {
        let Some(phone) = self.phone.take() else {
            return;
        };
        let name = &phone.name;
        self.disconnected += 1;
        self.problem = Some(left(name));
        self.drawing = None;
        if let Err(error) = remember(None) {
            let why = problem::words(error, During::Saving, name);
            cx.emit(NotSaved(format!("{name} couldn’t be forgotten. {why}")));
        }
        cx.emit(PhoneChanged::Forgotten);
        cx.notify();
    }

    /// Connects a phone that doesn't exist, to try the interface without one. Nothing is saved, so
    /// it's gone after a restart.
    #[cfg(debug_assertions)]
    pub fn connect_pretend_phone(&mut self, cx: &mut Context<Self>) {
        match crate::pretend::device() {
            Ok(phone) => {
                self.stop(cx);
                self.phone = Some(phone);
                cx.emit(PhoneChanged::Connected);
            }
            Err(error) => self.went_wrong(error, None),
        }
    }

    /// Only in debug builds.
    #[cfg(debug_assertions)]
    fn pretend_button(
        &self,
        theme: &theme::Theme,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let button = crate::ui::button(theme, "Debug: connect a pretend phone");
        div().absolute().left(px(14.)).bottom(px(10.)).child(
            crate::ui::on(theme.frame, theme, button)
                .on_click(cx.listener(|this, _, _, cx| this.connect_pretend_phone(cx))),
        )
    }

    /// Whether anything is being looked for right now. With a number on the screen, it was found.
    fn is_looking(&self, is_blocked: bool) -> bool {
        self.has_network && !is_blocked && self.asking.is_none()
    }

    /// The line that says how the other way works, while a phone can find this computer and ask.
    /// Not while those who ask have to wait: then the sentence above says to scan the code.
    fn other_way(&self, is_blocked: bool) -> Option<String> {
        let can_ask = self.is_looking(is_blocked) && !self.is_paused;
        can_ask.then(|| other_way(self.name.as_deref()))
    }

    /// The title, and the lines under it.
    fn text(&self, is_blocked: bool) -> [String; 3] {
        let none = String::new;
        if let Some(phone) = &self.phone {
            return [format!("Connected to {}", phone.name), none(), none()];
        }
        if let Some(asking) = &self.asking {
            return asking.words();
        }
        let problem = self.problem.as_deref();
        let caption = caption(self.has_network, is_blocked, self.is_paused, problem);
        [self.title.clone(), caption.into(), none()]
    }
}

/// The line under the title, while nobody is being connected.
fn caption(has_network: bool, is_blocked: bool, is_paused: bool, problem: Option<&str>) -> &str {
    if !has_network {
        NO_NETWORK
    } else if is_blocked && has_a_page() {
        // Its button is right under this, so nothing else may be said here.
        BLOCKED
    } else if is_paused {
        PAUSED
    } else if let Some(problem) = problem {
        problem
    } else if is_blocked {
        BLOCKED
    } else {
        ON_THE_SAME_WIFI
    }
}

/// Whether there's a page for the local network, and with it the button: the system's on a
/// Mac, and SyncBridge's own on Linux, where it's about the firewall.
fn has_a_page() -> bool {
    cfg!(any(target_os = "macos", target_os = "linux"))
}

impl Render for ConnectScreen {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = theme::of(window);
        if let Some(roles) = theme.material {
            return self
                .in_material(theme, roles, window, cx)
                .into_any_element();
        }
        let is_blocked = self.known.read(cx).is_blocked();
        let [title, caption, what_to_do] = self.text(is_blocked);
        let step = self.asking.as_ref().map(Asking::step);
        let is_waiting = self.phone.is_none() && step == Some(Step::Waiting);
        // That a click was taken fades in, also under "Reduce motion".
        let clear = if is_waiting {
            self.taken.fade(window)
        } else {
            1.
        };
        let is_copied = self
            .drawing
            .as_ref()
            .is_some_and(|drawing| drawing.copied.is_some());

        let screen = window_drag_area();
        #[cfg(debug_assertions)]
        let screen = screen.when(self.phone.is_none(), |screen| {
            screen.child(self.pretend_button(theme, cx))
        });

        screen
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .pt(px(CARD_MIDDLE - radar::REACH / 2.))
            .child(radar::radar(theme, self.is_looking(is_blocked)))
            .child(div().mt(px(14.)).text_size(px(20.)).child(title))
            .child(
                div()
                    .max_w_full()
                    .h(px(21.))
                    .px(px(20.))
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .opacity(clear)
                    .text_color(if is_waiting {
                        theme.text
                    } else {
                        theme.frame_text
                    })
                    .children(is_waiting.then(|| waiting_mark(theme)))
                    .child(div().min_w_0().truncate().child(caption)),
            )
            // In the space above the buttons, so they stay where they are.
            .child(
                div()
                    .h(px(20.))
                    .opacity(clear)
                    .text_color(theme.frame_text)
                    .child(what_to_do),
            )
            .child(self.below(theme, is_blocked, cx))
            .when(self.showing.is_some() && self.drawing.is_some(), |screen| {
                screen.child(
                    link(
                        "copy-link",
                        if is_copied { "Copied" } else { "Copy link" },
                        theme.frame_text,
                    )
                    .absolute()
                    .right(px(9.))
                    .bottom(px(11.))
                    .on_click(cx.listener(|this, _, _, cx| this.copy_link(cx))),
                )
            })
            .into_any_element()
    }
}

/// Goes around for as long as something is waited for. Under "Reduce motion" it stands still.
pub fn waiting_mark(theme: &theme::Theme) -> impl IntoElement + use<> {
    const AROUND: Duration = Duration::from_millis(1000);
    let turn = TimedTransformation::rotation(AROUND, Transformation::default());
    icon("circle-notch", theme.accent)
        .size(px(16.))
        .with_timed_transformation(turn)
}

/// The phone ended it, not this computer.
fn left(name: &str) -> String {
    format!("{name} disconnected. Scan the code to connect again.")
}

/// What went wrong with connecting a phone. Whoever scanned the code has no name yet.
fn in_words(error: impl Into<Error>, phone: Option<&str>) -> String {
    problem::words(error, During::Pairing, phone.unwrap_or("Your phone"))
}

/// Letting go of a link can take a moment, so don't hold up the window for it.
pub(in crate::screens) fn drop_later(session: impl Send + 'static, cx: &gpui::App) {
    let goodbye = async move { drop(session) };
    cx.background_executor().spawn(goodbye).detach();
}

/// This computer, as the phone sees it.
pub(in crate::screens) fn me() -> io::Result<Me> {
    Ok(Me {
        identity: Identity::load_or_create(&folders::data()?.join("identity"))?,
        name: user::computer_name(),
        model: user::computer_model().into(),
    })
}

/// Where paired phones are remembered.
fn list() -> io::Result<PathBuf> {
    Ok(folders::data()?.join("paired"))
}

/// Whether a phone was ever paired with this computer: the list is there, whoever is on it now.
pub fn was_paired() -> bool {
    list().is_ok_and(|list| list.exists())
}

/// Remembers this phone and no other.
fn remember(phone: Option<Device>) -> io::Result<()> {
    remember_in(&list()?, phone)
}

fn remember_in(path: &Path, phone: Option<Device>) -> io::Result<()> {
    load_or_put_aside(path)?.0.replace(phone)
}

/// Takes one phone off the list, and leaves the others.
fn forget_in(path: &Path, phone: Fingerprint) -> io::Result<()> {
    load_or_put_aside(path)?.0.remove(phone)
}

/// The list, and whether it was damaged. Then it starts out empty, and the damaged file stays
/// beside it under another name. A list that just can't be read is still an error: it may be fine.
fn load_or_put_aside(path: &Path) -> io::Result<(Paired, bool)> {
    match Paired::load(path) {
        Err(error) if error.kind() == io::ErrorKind::InvalidData => {
            let names = (1..).map(|number| path.with_extension(format!("damaged-{number}")));
            // One from an earlier time stays too.
            let free = names.into_iter().find(|name| !name.exists());
            std::fs::rename(path, free.ok_or(error)?)?;
            Ok((Paired::load(path)?, true))
        }
        paired => Ok((paired?, false)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn phone(letters: &str) -> Fingerprint {
        letters.repeat(32).parse().unwrap()
    }

    #[test]
    fn a_pairing_that_worked_at_the_last_moment_counts() {
        let (zoe, max) = (phone("ab"), phone("cd"));
        assert_eq!(late(zoe, None, false), Late::Keep);
        // Someone said no after all, or disconnected in the meantime.
        assert_eq!(late(zoe, None, true), Late::Forget);
        // Another phone was quicker, and that one stays.
        assert_eq!(late(zoe, Some(max), false), Late::Forget);
        assert_eq!(late(zoe, Some(max), true), Late::Forget);
        // Never the one that's connected.
        for was_refused in [false, true] {
            assert_eq!(late(zoe, Some(zoe), was_refused), Late::Known);
        }
    }

    #[test]
    fn an_answer_only_counts_for_the_number_that_was_seen() {
        assert!(is_about("123 456", Some("123 456")));
        // Another phone asked just before the click, or the first one is gone.
        assert!(!is_about("123 456", Some("654 321")));
        assert!(!is_about("123 456", None));
    }

    #[test]
    fn an_answer_does_not_count_for_a_number_that_only_just_came_up() {
        let millis = Duration::from_millis;
        let asked = |stood| Some(("123 456", millis(stood)));
        // One phone's visit ended just before the click, and the next phone's number came up
        // under the pointer: neither "Yes, they match" nor "No" was meant for it.
        for stood in [0, 1, 120, 300, 499] {
            assert!(!may_answer("123 456", asked(stood)), "{stood}");
        }
        // Once it could be read, an answer counts.
        assert!(may_answer("123 456", Some(("123 456", READABLE_AFTER))));
        assert!(may_answer("123 456", asked(9000)));
        // Never for another number, however long that has stood, and not when nobody asks.
        assert!(!may_answer("123 456", Some(("654 321", millis(9000)))));
        assert!(!may_answer("123 456", None));
    }

    #[test]
    fn the_other_way_names_this_computer() {
        assert_eq!(
            other_way(Some("Zoë’s MacBook")),
            "Or open SyncBridge on your phone and tap Zoë’s MacBook"
        );
        // Before it let itself be found, nobody was told a name.
        assert_eq!(
            other_way(None),
            "Or open SyncBridge on your phone and tap this computer"
        );
    }

    #[test]
    fn forgetting_a_late_phone_leaves_the_connected_one() {
        let folder = std::env::temp_dir().join(format!("syncbridge-late-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let path = folder.join("paired");
        let device = |fingerprint| Device {
            fingerprint,
            address: [192, 168, 1, 5].into(),
            name: "Zoë’s phone".into(),
            model: "Test".into(),
        };
        let (zoe, max) = (phone("ab"), phone("cd"));
        remember_in(&path, Some(device(zoe))).unwrap();
        // What a session does by itself.
        Paired::load(&path).unwrap().add(device(max)).unwrap();
        forget_in(&path, max).unwrap();
        assert_eq!(Paired::load(&path).unwrap().fingerprints(), [zoe]);
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_yes_shows_at_once_that_it_was_taken() {
        let mut asking = Asking {
            name: "Zoë’s phone".into(),
            number: "123 456".into(),
            since: Instant::now(),
            we_agree: false,
        };
        assert_eq!(asking.step(), Step::Comparing);
        let compare = asking.words();
        // Nobody answered over there yet.
        asking.we_agree = true;
        assert_eq!(asking.step(), Step::Waiting);
        let [title, waiting, what_to_do] = asking.words();
        assert_eq!(title, compare[0], "the number has to stay");
        assert!(title.contains("123 456"));
        assert_eq!(waiting, "Waiting for Zoë’s phone");
        assert_eq!(what_to_do, "Tap “Yes, they match” there too");
    }

    #[test]
    fn a_taken_port_stays_said_until_the_usual_one_was_got() {
        let mut port = OwnPort::default();
        port.starts();
        port.is_up();
        assert!(!port.is_taken);
        // Another program has it: the session says so before it's up.
        port.starts();
        port.was_taken();
        port.is_up();
        assert!(port.is_taken);
        // "Try again" starts a new session. Until that's up, nothing has changed.
        port.starts();
        assert!(port.is_taken);
        // It's still taken.
        port.was_taken();
        port.is_up();
        assert!(port.is_taken);
        // The other program is gone.
        port.starts();
        port.is_up();
        assert!(!port.is_taken);
    }

    #[test]
    fn the_line_fits_the_button_under_it() {
        let words = "Zoë’s phone disconnected";
        let left = Some(words);
        assert_eq!(caption(false, true, true, left), NO_NETWORK);
        // On a Mac "Open settings" is there, whatever else went wrong.
        let blocked = caption(true, true, false, left);
        assert_eq!(blocked == BLOCKED, has_a_page());
        assert_eq!(caption(true, true, false, None), BLOCKED);
        assert_eq!(caption(true, false, true, left), PAUSED);
        assert_eq!(caption(true, false, false, left), words);
        // Nothing went wrong: only how to connect, which the compact panel leaves out,
        // because its line under the code says the same.
        assert_eq!(caption(true, false, false, None), ON_THE_SAME_WIFI);
    }

    #[test]
    fn says_who_disconnected() {
        assert_eq!(
            left("Zoë’s phone"),
            "Zoë’s phone disconnected. Scan the code to connect again."
        );
    }

    #[test]
    fn a_damaged_list_is_put_aside_and_not_lost() {
        let folder = std::env::temp_dir().join(format!("syncbridge-paired-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let path = folder.join("paired");
        let phone = Device {
            fingerprint: "ab".repeat(32).parse().unwrap(),
            address: [192, 168, 1, 5].into(),
            name: "Zoë’s phone".into(),
            model: "Test".into(),
        };
        let saved = || Paired::load(&path).unwrap().devices().to_vec();

        // Nothing there yet, and then an ordinary list.
        remember_in(&path, Some(phone.clone())).unwrap();
        assert_eq!(saved(), std::slice::from_ref(&phone));
        assert!(!load_or_put_aside(&path).unwrap().1);

        // Twice, and the second time it isn't even text.
        for (number, damage) in [(1, &b"half a li"[..]), (2, &[0xff, 0xfe, 0])] {
            std::fs::write(&path, damage).unwrap();
            remember_in(&path, Some(phone.clone())).unwrap();
            assert_eq!(saved(), std::slice::from_ref(&phone));
            let aside = folder.join(format!("paired.damaged-{number}"));
            assert_eq!(std::fs::read(aside).unwrap(), damage);
        }
        // Damaged when the app starts.
        std::fs::write(&path, "half a li").unwrap();
        let (paired, was_damaged) = load_or_put_aside(&path).unwrap();
        assert!(paired.devices().is_empty() && was_damaged);
        assert!(!path.exists() && folder.join("paired.damaged-3").exists());

        // Something else is wrong: a folder is in its place. That's left alone.
        std::fs::create_dir(&path).unwrap();
        assert!(remember_in(&path, Some(phone)).is_err());
        assert!(path.is_dir() && !folder.join("paired.damaged-4").exists());

        std::fs::remove_dir_all(folder).unwrap();
    }
}
