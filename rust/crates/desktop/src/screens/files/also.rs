//! What else goes over the link, besides files, text and the remote: what each device can do, a
//! picture that was copied, a web address that opens on the other device, ringing the phone,
//! closing a notification on it, and how loud this computer plays. It's here because everything
//! shares the one link. How it looks is up to the screens, the bubble and the icon's menu.

use std::time::Duration;

use gpui::{Context, Task};
use syncbridge_core::net::{
    AddressEvent, Answer, Can, Picture, RingEvent, RingRefusal, WebAddress,
};

use super::FilesScreen;

/// How long the phone can't be rung again after it said that it can't, unless it said how long.
const RING_RESTS: Duration = Duration::from_secs(10);
/// How often to ask the system how loud it plays. The phone hears it four times a second at most.
#[cfg(target_os = "macos")]
const LISTEN_EVERY: Duration = Duration::from_millis(250);
/// More of an address than this isn't shown. The host is always shown whole: it's 60 letters at
/// most, and comes first.
const MOST_SHOWN: usize = 200;
/// Of a longer name only the start is in a question, or there'd be no room for what it asks.
const LONGEST_NAME: usize = 32;

/// The phone copied this picture, and offers it for pasting here.
pub struct PictureArrived {
    pub picture: Picture,
    /// The phone was in control of this computer when it came.
    pub is_controlled: bool,
}

/// The phone would like a web address opened here, and someone has to say yes.
pub struct LinkAsked;

/// What became of the address that `FilesScreen::offer_address` sent with this id.
pub struct AddressAnswered {
    pub id: u64,
    pub answer: Answer,
}

/// The phone rings, or doesn't any more: see `FilesScreen::ring_state`.
pub struct RingChanged;

/// There's a connection to the phone now, or there isn't any more: see
/// `FilesScreen::is_connected`. That's also so in a gap that's too short to mention anywhere.
pub struct ReachChanged;

/// What the bubble says after a choice from the icon's menu is something else now: see
/// `FilesScreen::note`.
pub struct NoteChanged;

/// How it goes with ringing the phone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ring {
    Rest,
    /// The phone was asked, and hasn't said yet. That takes a moment at most.
    Starting,
    Ringing,
    /// The phone said that it can't. It can be asked again after a while.
    Cannot(Why),
}

impl Ring {
    /// What there is to say about the phone while it rings, or just couldn't. It's said with
    /// the phone, in the sidebar and in the panel under the icon.
    pub fn says(self) -> Option<&'static str> {
        match self {
            Ring::Ringing => Some("Ringing"),
            Ring::Cannot(_) => Some("Couldn’t ring it"),
            Ring::Rest | Ring::Starting => None,
        }
    }
}

/// The button that's with the phone, in the sidebar and in the panel under the icon.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RingButton {
    /// "Ring my phone". It can't be pressed while the phone is away, or is being asked.
    Ring { can_press: bool },
    /// While it rings.
    Stop,
}

impl RingButton {
    pub fn name(self) -> &'static str {
        match self {
            RingButton::Ring { .. } => "Ring my phone",
            RingButton::Stop => "Stop ringing",
        }
    }

    pub fn can_press(self) -> bool {
        match self {
            RingButton::Ring { can_press } => can_press,
            RingButton::Stop => true,
        }
    }
}

/// Which button it is for how the ringing goes.
fn ring_button(ring: Ring, can_ring: bool) -> RingButton {
    match ring {
        Ring::Ringing => RingButton::Stop,
        Ring::Rest | Ring::Starting | Ring::Cannot(_) => RingButton::Ring {
            can_press: can_ring,
        },
    }
}

/// Why the phone didn't ring.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    /// It didn't answer.
    Silent,
    /// It can't ring at the moment.
    NotNow,
    /// It rang too often lately, and won't for this long.
    TooOften(Duration),
}

impl Why {
    fn of(why: RingRefusal, wait: Duration) -> Self {
        match why {
            RingRefusal::Away => Why::Silent,
            RingRefusal::TooOld => Why::NotNow,
            RingRefusal::TooOften => Why::TooOften(wait),
        }
    }

    /// How long until the button can be pressed again.
    fn rests(self) -> Duration {
        match self {
            Why::TooOften(wait) => wait.max(RING_RESTS),
            Why::Silent | Why::NotNow => RING_RESTS,
        }
    }

    /// The line under "(phone) couldn't ring".
    pub fn words(self) -> String {
        match self {
            Why::Silent => "It didn’t answer".into(),
            Why::NotNow => "It can’t ring right now".into(),
            Why::TooOften(wait) => match wait.as_secs().div_ceil(60) {
                0 | 1 => "It rang too often. Try again in a minute".into(),
                minutes => format!("It rang too often. Try again in {minutes} minutes"),
            },
        }
    }
}

/// What the ring is after the link said this. `None` for what's only said to a phone.
fn ring_after(event: RingEvent) -> Option<Ring> {
    match event {
        RingEvent::Ringing => Some(Ring::Ringing),
        RingEvent::Refused { why, wait } => Some(Ring::Cannot(Why::of(why, wait))),
        RingEvent::Over { .. } => Some(Ring::Rest),
        RingEvent::Start | RingEvent::Stop => None,
    }
}

/// What the bubble says after a choice from the icon's menu, where there may be no window to say
/// it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Note {
    /// A web address was offered to the phone. `answer` is `None` until its person has said.
    Link {
        host: String,
        answer: Option<Answer>,
    },
    Ringing,
    CouldNotRing(Why),
}

impl Note {
    /// Whether it goes away by itself after a few seconds. What went wrong stays until someone
    /// has seen it, and what's still going on stays for as long as it does.
    pub fn leaves(&self) -> bool {
        matches!(self, Note::Link { answer, .. } if *answer == Some(Answer::Yes))
    }

    /// Whether it has a cross, because nothing else takes it away.
    pub fn stays_until_closed(&self) -> bool {
        match self {
            Note::Link { answer, .. } => answer.is_some_and(|answer| answer != Answer::Yes),
            Note::CouldNotRing(_) => true,
            Note::Ringing => false,
        }
    }

    /// The headline and the line under it.
    pub fn words(&self, phone: &str) -> (String, String) {
        match self {
            Note::Link { host, answer } => (host.clone(), opens_there(*answer, phone, true)),
            Note::Ringing => (
                format!("{phone} is ringing"),
                "It stops by itself after a minute".into(),
            ),
            Note::CouldNotRing(why) => (format!("{phone} couldn’t ring"), why.words()),
        }
    }
}

/// How it goes with an address that was offered to the phone: `None` while its person hasn't
/// said. `in_bubble` has room to say what a no means.
pub fn opens_there(answer: Option<Answer>, phone: &str, in_bubble: bool) -> String {
    match answer {
        None => format!("Asked. Look at {phone}"),
        Some(Answer::Yes) => format!("It opened on {phone}"),
        Some(Answer::No) if in_bubble => format!("{phone} said no thanks. The link wasn’t opened."),
        Some(Answer::No) => format!("{phone} said no thanks"),
        Some(Answer::NoAnswer) => format!("Nobody answered on {phone}"),
        Some(Answer::TooOld) => {
            format!("SyncBridge on {phone} is too old to be asked. Update it there")
        }
        Some(Answer::Away) => format!("{phone} is away"),
    }
}

/// What was chosen in the icon's menu, for as long as the bubble has something to say about it.
enum FromMenu {
    /// `id` is `None` if it couldn't even be sent.
    Link {
        id: Option<u64>,
        host: String,
        answer: Option<Answer>,
    },
    Ring {
        could_not: Option<Why>,
    },
}

/// A web address that the phone would like opened here.
struct Asked {
    /// What the link calls the question.
    id: u64,
    /// Files that were offered before have a lower number than this.
    at: u64,
    address: WebAddress,
}

pub(super) struct Also {
    /// What the phone said that it can do. It's kept while the phone is away, so that what's for
    /// it stays in its place, and forgotten with the phone.
    phone_can: Can,
    asked: Option<Asked>,
    from_menu: Option<FromMenu>,
    ring: Ring,
    /// Until the phone can be rung again.
    ring_rests: Option<Task<()>>,
    /// How loud this computer plays, as far as it says.
    volume: Option<(u8, bool)>,
    /// Notices when that changes. Only with a phone.
    listening: Option<Task<()>>,
    /// Whether this computer draws the spot around its pointer. It says so until that went wrong.
    draws_spot: bool,
}

impl Also {
    pub fn new() -> Self {
        Self {
            phone_can: Can::default(),
            asked: None,
            from_menu: None,
            ring: Ring::Rest,
            ring_rests: None,
            volume: None,
            listening: None,
            draws_spot: true,
        }
    }
}

/// The systems that differ in what they can do with the newer things.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum System {
    Mac,
    Windows,
    Linux,
}

impl System {
    /// The one this was built for.
    pub fn this() -> Self {
        if cfg!(target_os = "macos") {
            Self::Mac
        } else if cfg!(windows) {
            Self::Windows
        } else {
            Self::Linux
        }
    }
}

/// What this computer can do with the newer things, which the phone goes by: it only offers what
/// works here. A Mac and Windows press media keys, and only a Mac draws the spot. Only a Mac
/// takes pictures on its clipboard too: on Linux GPUI's clipboard only writes text, so a picture
/// from the phone would empty it. On Windows GPUI writes a picture in a way that browsers and
/// newer programs paste from, and not as the plain bitmap that many others want, so nobody
/// knows yet where it could be pasted, and it isn't promised. Pictures still go from a computer
/// with Linux or Windows to the phone. Closing notifications and ringing are a phone's.
pub fn this_computer_can(system: System, draws_spot: bool) -> Can {
    let is_mac = system == System::Mac;
    Can {
        open_links: true,
        take_pictures: is_mac,
        media_keys: is_mac || system == System::Windows,
        spot: is_mac && draws_spot,
        ..Can::default()
    }
}

/// The host of an address, with its port if it has one, in small letters. That's how a browser
/// reads it, and a capital I can't pass for a small L like that. The link hands it over in small
/// letters already, and this doesn't rely on it. It's whole: the link lets none through that's
/// longer than 60 letters.
pub fn host_of(address: &WebAddress) -> String {
    let after_scheme = address.as_str().split_once("://");
    let rest = after_scheme.map_or("", |(_, rest)| rest);
    let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
    host.to_ascii_lowercase()
}

/// The address as it's shown under a question: as the link checked it, letter for letter. A very
/// long one ends in "…" after 200 letters. Its start is never cut, and the host is there.
pub fn readable(address: &WebAddress) -> String {
    let address = address.as_str();
    // The link only lets ordinary letters through, so each is one byte.
    if address.len() <= MOST_SHOWN || !address.is_ascii() {
        return address.into();
    }
    format!("{}…", &address[..MOST_SHOWN - 1])
}

/// The question about an address from the phone. It names the site, never a page's title.
pub fn may_it_open(address: &WebAddress, phone: &str) -> String {
    format!("Open {} from {}?", host_of(address), short_name(phone))
}

/// A name that leaves room for the rest of a question.
pub(super) fn short_name(phone: &str) -> String {
    if phone.chars().count() > LONGEST_NAME {
        let start: String = phone.chars().take(LONGEST_NAME - 1).collect();
        format!("{}…", start.trim_end())
    } else {
        phone.to_string()
    }
}

impl FilesScreen {
    /// What the phone said that it can do, also while it's away.
    pub fn phone_can(&self) -> Can {
        self.also.phone_can
    }

    /// Every new link starts out knowing nothing about this computer.
    pub(super) fn tell_link_what_this_can(&self) {
        if let Some(link) = &self.link {
            link.set_can(this_computer_can(System::this(), self.also.draws_spot));
            link.set_volume(self.also.volume);
        }
    }

    /// The phone said what it can do. Whoever shows something for it hears about it.
    pub(super) fn phone_said(&mut self, can: Can, cx: &mut Context<Self>) {
        if self.also.phone_can != can {
            self.also.phone_can = can;
            cx.notify();
        }
    }

    /// Another phone, or none: what the last one could do says nothing about it.
    pub(super) fn forget_what_phone_can(&mut self, cx: &mut Context<Self>) {
        self.also.phone_can = Can::default();
        self.also.from_menu = None;
        cx.emit(NoteChanged);
    }

    /// The link is gone, and with it whatever was asked or rang. Nothing says so any more.
    pub(super) fn no_link_for_also(&mut self, cx: &mut Context<Self>) {
        self.also.asked = None;
        if self.also.ring != Ring::Rest {
            self.ring_is(Ring::Rest, cx);
        }
        if let Some(FromMenu::Link { answer, .. }) = &mut self.also.from_menu
            && answer.is_none()
        {
            *answer = Some(Answer::Away);
            cx.emit(NoteChanged);
        }
    }

    /// Sends a copied picture to the phone. Returns the id that `ClipReached` or `ClipNotSent` has
    /// later, or `None` while the phone isn't connected: nothing is kept for later.
    pub fn send_picture(&self, picture: Picture) -> Option<u64> {
        let link = self.link.as_ref()?;
        self.is_connected().then(|| link.send_picture(picture))
    }

    /// Has the phone ask its person whether to open this address there. `AddressAnswered` follows
    /// with the id that this returns, after 2 minutes at the latest. `None` without a connection,
    /// and then nothing does. `from_menu` says that there may be no window, so the bubble says
    /// how it goes.
    pub fn offer_address(
        &mut self,
        address: WebAddress,
        from_menu: bool,
        cx: &mut Context<Self>,
    ) -> Option<u64> {
        let link = self.link.as_ref().filter(|_| self.is_connected());
        let id = link.map(|link| link.offer_address(address.clone()));
        if from_menu {
            self.also.from_menu = Some(FromMenu::Link {
                id,
                host: host_of(&address),
                answer: id.is_none().then_some(Answer::Away),
            });
            cx.emit(NoteChanged);
            cx.notify();
        }
        id
    }

    pub(super) fn address_event(&mut self, event: AddressEvent, cx: &mut Context<Self>) {
        match event {
            AddressEvent::Asked { id, address } => {
                let at = self.next_id;
                // It has a place among the files, so the question that came first can stay.
                self.next_id += 1;
                self.also.asked = Some(Asked { id, at, address });
                cx.emit(LinkAsked);
            }
            AddressEvent::AskOver { id } => {
                self.also.asked.take_if(|asked| asked.id == id);
            }
            AddressEvent::Answered { id, answer, .. } => {
                if let Some(FromMenu::Link {
                    id: offered,
                    answer: said,
                    ..
                }) = &mut self.also.from_menu
                    && *offered == Some(id)
                {
                    *said = Some(answer);
                    cx.emit(NoteChanged);
                }
                cx.emit(AddressAnswered { id, answer });
            }
        }
        cx.notify();
    }

    /// The address that the phone would like opened here: when it asked among the files, and what
    /// the link calls the question.
    pub(super) fn asked_about_address(&self) -> Option<(u64, u64)> {
        self.also.asked.as_ref().map(|asked| (asked.at, asked.id))
    }

    /// The same for whoever draws the question.
    pub fn asked_address(&self) -> Option<&WebAddress> {
        self.also.asked.as_ref().map(|asked| &asked.address)
    }

    /// Someone answered. After a yes the system's own browser opens the address that the link
    /// checked, and nothing else ever does.
    pub(super) fn answer_address(&mut self, id: u64, opens: bool, cx: &mut Context<Self>) {
        let Some(asked) = self.also.asked.take_if(|asked| asked.id == id) else {
            return;
        };
        if let Some(link) = &self.link {
            link.answer_address(id, opens);
        }
        if opens {
            cx.open_url(asked.address.as_str());
        }
    }

    /// Someone closed a notification here, so the phone closes it too. False means that the phone
    /// wasn't told and nothing is kept for later: it's away, or it doesn't do this.
    pub fn close_alert(&self, key: String) -> bool {
        let link = self.link.as_ref().filter(|_| self.is_connected());
        link.is_some_and(|link| link.close_alert(key))
    }

    pub fn ring_state(&self) -> Ring {
        self.also.ring
    }

    /// Whether pressing "Ring my phone" does something right now.
    pub fn can_ring(&self) -> bool {
        self.also.phone_can.ring && self.is_connected() && self.also.ring == Ring::Rest
    }

    /// The button that's with the phone right now. A phone that never rings has none: see
    /// `phone_can`.
    pub fn ring_button(&self) -> RingButton {
        ring_button(self.also.ring, self.can_ring())
    }

    /// That button was pressed, wherever it's drawn.
    pub fn press_ring_button(&mut self, cx: &mut Context<Self>) {
        match self.ring_button() {
            RingButton::Stop => self.stop_ring(),
            RingButton::Ring { .. } => self.ring(false, cx),
        }
    }

    /// Makes the phone ring, so that it can be found. `RingChanged` follows. `from_menu` says that
    /// there may be no window, so the bubble says how it goes.
    pub fn ring(&mut self, from_menu: bool, cx: &mut Context<Self>) {
        let Some(link) = self.link.as_ref().filter(|_| self.can_ring()) else {
            return;
        };
        link.ring();
        // What the bubble said about the ring before is about the last time.
        let was_about_ring = |from_menu: &mut FromMenu| matches!(from_menu, FromMenu::Ring { .. });
        self.also.from_menu.take_if(was_about_ring);
        if from_menu {
            self.also.from_menu = Some(FromMenu::Ring { could_not: None });
        }
        self.ring_is(Ring::Starting, cx);
    }

    /// "Stop ringing". The link says when the phone has heard.
    pub fn stop_ring(&mut self) {
        if let Some(link) = &self.link
            && matches!(self.also.ring, Ring::Starting | Ring::Ringing)
        {
            link.stop_ring();
        }
    }

    pub(super) fn ring_event(&mut self, event: RingEvent, cx: &mut Context<Self>) {
        if let Some(ring) = ring_after(event) {
            self.ring_is(ring, cx);
        }
    }

    fn ring_is(&mut self, ring: Ring, cx: &mut Context<Self>) {
        self.also.ring = ring;
        match (ring, &mut self.also.from_menu) {
            // The bubble keeps saying why, also after the button can be pressed again.
            (Ring::Cannot(why), Some(FromMenu::Ring { could_not })) => *could_not = Some(why),
            (Ring::Rest, from_menu @ Some(FromMenu::Ring { could_not: None })) => *from_menu = None,
            _ => {}
        }
        self.also.ring_rests = match ring {
            Ring::Cannot(why) => Some(cx.spawn(async move |this, cx| {
                cx.background_executor().timer(why.rests()).await;
                let _ = this.update(cx, |this, cx| {
                    if this.also.ring == Ring::Cannot(why) {
                        this.ring_is(Ring::Rest, cx);
                    }
                });
            })),
            _ => None,
        };
        cx.emit(RingChanged);
        cx.emit(NoteChanged);
        cx.notify();
    }

    /// What the bubble says after a choice from the icon's menu, if anything.
    pub fn note(&self) -> Option<Note> {
        match self.also.from_menu.as_ref()? {
            FromMenu::Link { host, answer, .. } => Some(Note::Link {
                host: host.clone(),
                answer: *answer,
            }),
            FromMenu::Ring {
                could_not: Some(why),
            } => Some(Note::CouldNotRing(*why)),
            FromMenu::Ring { could_not: None } => {
                (self.also.ring == Ring::Ringing).then_some(Note::Ringing)
            }
        }
    }

    /// Someone opened the icon's menu, which is where the bubble hangs. What only waits for its
    /// cross has been seen by then, and goes. That's also how the keyboard takes it away: the
    /// bubble itself never has the keyboard unless someone clicks it, and the menu can be opened
    /// without the pointer.
    pub fn menu_opened(&mut self, cx: &mut Context<Self>) {
        if self.note().is_some_and(|note| note.stays_until_closed()) {
            self.dismiss_note(cx);
        }
    }

    /// Someone has read it, or its time is over.
    pub fn dismiss_note(&mut self, cx: &mut Context<Self>) {
        if self.also.from_menu.take().is_some() {
            cx.emit(NoteChanged);
            cx.notify();
        }
    }

    /// Whether this computer draws the spot around its pointer.
    pub(super) fn draws_spot(&self) -> bool {
        self.also.draws_spot
    }

    /// The window for the spot couldn't be made as it has to be. The phone hears that this
    /// computer doesn't draw one, and has no control for it any more.
    pub fn spot_failed(&mut self) {
        self.also.draws_spot = false;
        self.tell_link_what_this_can();
    }

    /// Tells the phone how loud this computer plays, and again whenever that changes, also when
    /// someone changes it here. Only a Mac says so, and only while the phone may use the remote:
    /// it's connected, the switch is on and macOS allows it. Otherwise the system isn't asked,
    /// the phone hears nothing about it, and has no slider.
    pub(super) fn listen_to_volume(&mut self, cx: &mut Context<Self>) {
        self.also.volume = None;
        self.also.listening = self.phone.as_ref().and_then(|_| listen(cx));
    }

    #[cfg(target_os = "macos")]
    fn volume_is(&mut self, volume: Option<(u8, bool)>) {
        if self.also.volume != volume {
            self.also.volume = volume;
            if let Some(link) = &self.link {
                link.set_volume(volume);
            }
        }
    }
}

#[cfg(target_os = "macos")]
fn listen(cx: &mut Context<FilesScreen>) -> Option<Task<()>> {
    Some(cx.spawn(async move |this, cx| {
        loop {
            let tells = |this: &mut FilesScreen| {
                tells_volume(this.is_connected(), this.may_be_controlled())
            };
            let Ok(asks) = this.update(cx, |this, _| tells(this)) else {
                return;
            };
            let volume = if asks {
                // Away from the screen: the system may take a moment to answer.
                let asking = async { crate::remote::sound::now() };
                cx.background_executor().spawn(asking).await
            } else {
                None
            };
            // The switch may have been flipped while the system was asked.
            let told = this.update(cx, |this, _| {
                let volume = volume.filter(|_| tells(this));
                this.volume_is(volume);
            });
            if told.is_err() {
                return;
            }
            cx.background_executor().timer(LISTEN_EVERY).await;
        }
    }))
}

/// Whether the phone is told how loud this computer plays. It's none of the phone's business
/// while it can't use the remote, which is the only place where it can do something with it.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn tells_volume(is_connected: bool, may_be_controlled: bool) -> bool {
    is_connected && may_be_controlled
}

/// Nothing here sets how loud a computer with Linux plays yet, so it doesn't say how loud it is,
/// and the phone has no slider for it.
#[cfg(not(target_os = "macos"))]
fn listen(_: &mut Context<FilesScreen>) -> Option<Task<()>> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn address(text: &str) -> WebAddress {
        WebAddress::new(text).unwrap()
    }

    #[test]
    fn the_button_with_the_phone_is_one_wherever_it_is() {
        use RingButton::{Ring as RingIt, Stop};
        // While it rings, the button stops it, and can always be pressed.
        assert_eq!(ring_button(Ring::Ringing, false), Stop);
        assert_eq!((Stop.name(), Stop.can_press()), ("Stop ringing", true));
        // Otherwise it rings it, if that does something right now.
        for ring in [Ring::Rest, Ring::Starting, Ring::Cannot(Why::Silent)] {
            for can_press in [true, false] {
                let button = ring_button(ring, can_press);
                assert_eq!(button, RingIt { can_press });
                assert_eq!(
                    (button.name(), button.can_press()),
                    ("Ring my phone", can_press)
                );
            }
        }
        // What's said about the phone meanwhile.
        assert_eq!(Ring::Ringing.says(), Some("Ringing"));
        assert_eq!(Ring::Cannot(Why::Silent).says(), Some("Couldn’t ring it"));
        assert_eq!((Ring::Rest.says(), Ring::Starting.says()), (None, None));
    }

    #[test]
    fn says_truthfully_what_each_system_can_do() {
        let mac = this_computer_can(System::Mac, true);
        assert!(mac.open_links && mac.take_pictures && mac.media_keys && mac.spot);
        // The spot's window went wrong once.
        let mac = this_computer_can(System::Mac, false);
        assert!(mac.media_keys && !mac.spot);
        let linux = this_computer_can(System::Linux, true);
        assert!(linux.open_links);
        // Its clipboard can't be given a picture, so the phone never sends it one.
        assert!(!linux.take_pictures);
        assert!(!linux.media_keys && !linux.spot);
        // Windows opens addresses and presses the media keys. Nobody has seen a picture pasted
        // from its clipboard yet, and it draws no spot.
        let windows = this_computer_can(System::Windows, true);
        assert!(windows.open_links && windows.media_keys);
        assert!(!windows.take_pictures && !windows.spot);
        // Only a phone closes notifications and rings.
        for can in [mac, linux, windows] {
            assert!(!can.close_alerts && !can.ring);
        }
    }

    #[test]
    fn the_phone_only_hears_how_loud_it_is_while_it_may_use_the_remote() {
        assert!(tells_volume(true, true));
        // The remote is switched off, or macOS doesn't allow it.
        assert!(!tells_volume(true, false));
        // Nobody to tell.
        assert!(!tells_volume(false, true));
        assert!(!tells_volume(false, false));
    }

    #[test]
    fn the_question_names_the_site_and_nothing_else() {
        let asks = |text: &str| may_it_open(&address(text), "Zoë’s phone");
        assert_eq!(
            asks("https://museu.example/visit/tickets"),
            "Open museu.example from Zoë’s phone?"
        );
        // The port belongs to the place, and what follows the host doesn't.
        assert_eq!(
            asks("http://192.168.1.5:3000/?next=https://bank.example/"),
            "Open 192.168.1.5:3000 from Zoë’s phone?"
        );
        assert_eq!(
            asks("https://museu.example?bank.example"),
            "Open museu.example from Zoë’s phone?"
        );
        assert_eq!(
            asks("https://museu.example#@bank.example"),
            "Open museu.example from Zoë’s phone?"
        );
        // A capital I looks like a small L, and a browser wouldn't show one either.
        assert_eq!(
            asks("https://PAYPAI.example/"),
            "Open paypai.example from Zoë’s phone?"
        );
        // A name that isn't in ordinary letters stays as the link checked it.
        assert_eq!(
            host_of(&address("https://xn--mnchen-3ya.example/a")),
            "xn--mnchen-3ya.example"
        );
        // A long name for the phone doesn't push the question out of sight.
        let long = may_it_open(&address("https://museu.example"), &"Zoë ".repeat(50));
        assert!(long.starts_with("Open museu.example from Zoë Zoë"));
        assert!(long.ends_with("…?") && long.chars().count() < 60);
    }

    #[test]
    fn the_host_is_never_cut_however_long_the_address_is() {
        // The longest host that the link lets through, with a port.
        let host = format!("{}.example:65535", "a".repeat(52));
        assert_eq!(host.len(), 66);
        let short = address(&format!("https://{host}/tickets"));
        assert_eq!(readable(&short), short.as_str());
        assert_eq!(host_of(&short), host);

        let long = address(&format!("https://{host}/{}", "b".repeat(1900)));
        let shown = readable(&long);
        assert_eq!(shown.chars().count(), MOST_SHOWN);
        assert!(shown.starts_with(&format!("https://{host}/bbb")));
        assert!(shown.ends_with("b…"));
        // Exactly as long as fits is shown as it is.
        let fits = address(&format!(
            "https://a.example/{}",
            "b".repeat(MOST_SHOWN - 18)
        ));
        assert_eq!(readable(&fits), fits.as_str());
    }

    #[test]
    fn says_how_it_goes_with_an_address_on_the_phone() {
        let says = |answer| opens_there(answer, "Zoë’s phone", false);
        assert_eq!(says(None), "Asked. Look at Zoë’s phone");
        assert_eq!(says(Some(Answer::Yes)), "It opened on Zoë’s phone");
        assert_eq!(says(Some(Answer::No)), "Zoë’s phone said no thanks");
        assert_eq!(
            opens_there(Some(Answer::No), "Zoë’s phone", true),
            "Zoë’s phone said no thanks. The link wasn’t opened."
        );
        assert_eq!(says(Some(Answer::Away)), "Zoë’s phone is away");
        assert_eq!(
            says(Some(Answer::NoAnswer)),
            "Nobody answered on Zoë’s phone"
        );
        assert!(says(Some(Answer::TooOld)).contains("too old"));
    }

    #[test]
    fn the_bubble_stays_for_as_long_as_someone_has_to_see_it() {
        let link = |answer| Note::Link {
            host: "museu.example".into(),
            answer,
        };
        // Waiting: it stays, and has no cross, because the answer takes its place.
        assert!(!link(None).leaves() && !link(None).stays_until_closed());
        // It opened: that's read in a moment.
        assert!(link(Some(Answer::Yes)).leaves());
        assert!(!link(Some(Answer::Yes)).stays_until_closed());
        for answer in [Answer::No, Answer::NoAnswer, Answer::TooOld, Answer::Away] {
            let note = link(Some(answer));
            assert!(!note.leaves() && note.stays_until_closed(), "{answer:?}");
        }
        // While it rings, "Stop ringing" is there, and the end of the ring takes it away.
        assert!(!Note::Ringing.leaves() && !Note::Ringing.stays_until_closed());
        let could_not = Note::CouldNotRing(Why::NotNow);
        assert!(!could_not.leaves() && could_not.stays_until_closed());

        assert_eq!(
            Note::Ringing.words("Zoë’s phone"),
            (
                "Zoë’s phone is ringing".into(),
                "It stops by itself after a minute".into()
            )
        );
        assert_eq!(
            could_not.words("Zoë’s phone"),
            (
                "Zoë’s phone couldn’t ring".into(),
                "It can’t ring right now".into()
            )
        );
        let (title, detail) = link(None).words("Zoë’s phone");
        assert_eq!(
            (title.as_str(), detail.as_str()),
            ("museu.example", "Asked. Look at Zoë’s phone")
        );
    }

    #[test]
    fn follows_what_the_link_says_about_the_ring() {
        let seconds = Duration::from_secs;
        assert_eq!(ring_after(RingEvent::Ringing), Some(Ring::Ringing));
        for by_phone in [true, false] {
            assert_eq!(ring_after(RingEvent::Over { by_phone }), Some(Ring::Rest));
        }
        let refused = |why, wait| ring_after(RingEvent::Refused { why, wait });
        let cannot = |why| Some(Ring::Cannot(why));
        assert_eq!(
            refused(RingRefusal::Away, Duration::ZERO),
            cannot(Why::Silent)
        );
        assert_eq!(
            refused(RingRefusal::TooOld, Duration::ZERO),
            cannot(Why::NotNow)
        );
        assert_eq!(
            refused(RingRefusal::TooOften, seconds(240)),
            cannot(Why::TooOften(seconds(240)))
        );
        // These are for a phone.
        assert_eq!(ring_after(RingEvent::Start), None);
        assert_eq!(ring_after(RingEvent::Stop), None);

        // The button is back after as long as the phone said, and never at once.
        assert_eq!(Why::TooOften(seconds(240)).rests(), seconds(240));
        assert_eq!(Why::TooOften(Duration::ZERO).rests(), RING_RESTS);
        assert_eq!(Why::Silent.rests(), RING_RESTS);
        assert_eq!(
            Why::TooOften(seconds(240)).words(),
            "It rang too often. Try again in 4 minutes"
        );
        assert_eq!(
            Why::TooOften(seconds(61)).words(),
            "It rang too often. Try again in 2 minutes"
        );
        assert_eq!(
            Why::TooOften(seconds(20)).words(),
            "It rang too often. Try again in a minute"
        );
    }
}
