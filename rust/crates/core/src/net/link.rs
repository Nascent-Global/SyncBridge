//! The lasting connection between this device and the one it's paired with.
//!
//! A `Link` runs in the background until it's dropped. Whenever the other device can be reached,
//! they're connected, and files go both ways over that one connection. When it's lost, the link
//! calls again by itself, with growing pauses. An interface reads the events whenever it likes.
//!
//! Both devices call, because either one can be the first to come back. `protocol.rs` describes
//! how they agree on one connection when both calls succeed.
//!
//! Inside, one task (`Hub`) makes every decision. The others only wait for something slow, and
//! then leave it a `Note`.

use std::collections::{HashMap, HashSet, VecDeque};
use std::io;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, mpsc};
use std::time::{Duration, Instant};

use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};
use tokio::sync::oneshot;
use tokio::task::{AbortHandle, JoinSet, yield_now};
use tokio::time::{sleep, timeout};

use super::address::{self, AddressEvent, WebAddress};
use super::alert::{self, Alert, AlertKey};
use super::background::Background;
use super::clip;
use super::details::{self, Can, Details};
use super::nearby::{AskPaired, Beacon};
use super::node::GOODBYE;
use super::number::Visits;
use super::picture::{self, Picture};
use super::protocol::{self, About, Outgoing};
use super::question::{self, ANSWER_PATIENCE, Answer, AskEvent, Asker, Quiet, Reply, Topic};
use super::receive::Offer;
use super::remote::{
    Ask, Outbox, RemoteEvent, RemoteInput, RemoteRefusal, Running, Takes, TypingKey,
};
use super::ring::{self, RING_LASTS, RingEvent, RingRefusal};
use super::{
    Connection, Device, Error, FileToSend, Fingerprint, FolderToSend, Identity, Node, Result, Side,
};

/// How long one round of calling takes, at most.
const ROUND: Duration = Duration::from_secs(5);
/// The pause after the first round. Every next one is twice as long.
const FIRST_PAUSE: Duration = Duration::from_secs(1);
const LONGEST_PAUSE: Duration = Duration::from_secs(60);
/// After losing a connection. If the other device left on purpose, calling at once is pointless.
const BREATH: Duration = Duration::from_millis(500);

/// How long to wait when checking if the other device is still there.
const PING_PATIENCE: Duration = Duration::from_secs(4);
/// How long an extra connection stays, for files that were just about to use it.
const SPARE_LASTS: Duration = Duration::from_secs(2);
/// How long the port may still be in use, by a link that was just dropped.
const PORT_PATIENCE: Duration = Duration::from_secs(2);
/// How long to wait before the goodbye, for everything that's still in its way.
const MAKE_ROOM: Duration = Duration::from_millis(250);
/// Notifications that wait for the ones before them. The oldest are dropped.
const MAX_ALERTS: usize = 50;
/// The same for news that one is gone, which only takes a few bytes. It's far more than a computer
/// keeps on its list, because one that's dropped leaves a notification there for good.
const MAX_GONE: usize = 1000;
/// How often the remote can start, in how much time. Only a phone gone wrong does it more often, and
/// each time is news for the interface.
const MAX_REMOTES: usize = 20;
const REMOTES_PER: Duration = Duration::from_secs(10);
/// How long a picture may take to get there. It's five times the text, and Wi-Fi can be slow.
const PICTURE_PATIENCE: Duration = Duration::from_secs(30);
/// How many pictures can arrive in how much time, and how many at once. Each one takes up to
/// 5 MB of memory until the interface has read it, and nobody copies pictures faster than this.
const MAX_PICTURES: usize = 8;
const PICTURES_PER: Duration = Duration::from_secs(10);
const MAX_ARRIVING: usize = 2;
/// How many notifications a computer can close on the phone in how much time. Clearing a whole
/// list fits, and more than that doesn't come from a person.
const MAX_CLOSES: usize = 200;
const CLOSES_PER: Duration = Duration::from_secs(10);
/// How often the phone rings in how much time. Each ring lasts a minute at most, so at least one
/// minute in five is quiet, whatever the computer does.
const MAX_RINGS: usize = 4;
const RINGS_PER: Duration = Duration::from_secs(5 * 60);
/// The pause between two times that the computer says how loud it is. Someone who turns a knob
/// changes it far more often, and the phone only needs where it ends up: four times a second
/// looks smooth on a slider, and the last one always goes.
const VOLUME_EVERY: Duration = Duration::from_millis(250);
/// Often enough to look smooth.
const PROGRESS_EVERY: Duration = Duration::from_millis(30);
/// Addresses to try in one round. More would only come from someone playing tricks.
const MAX_TRIES: usize = 8;

/// The next id for a file, a clip or a line. All links share it, so an interface that starts a new
/// link never gets an id it already knows from the one before.
fn new_id() -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

#[derive(Debug)]
pub enum LinkEvent {
    /// The other device is connected. Also when it turns up at another address, so remember that
    /// with `Paired::moved`.
    Here { address: IpAddr },
    /// The connection is gone. The link keeps trying, and nothing can be sent until `Here`. A link
    /// starts out like this, without an event.
    Away,
    /// Someone disconnected the two devices, over there. It follows `Away`, and the link is over:
    /// it doesn't call any more. It's up to the interface to forget the other device. Like after
    /// `Stopped`, there may be no event for files that were under way.
    Forgotten,
    /// The other device wants to send this. Reply with `Link::accept` or `Link::decline`.
    Offered {
        id: u64,
        name: String,
        /// For a folder, all its files together.
        size: u64,
        /// How many files, when it's a folder. A folder can only be saved with `Save::In`.
        folder: Option<u32>,
    },
    /// How far a file is, in either direction.
    Progress { id: u64, bytes_done: u64, size: u64 },
    /// It arrived. The path is `None` if it went into a file that was already open. For a folder,
    /// it's the folder.
    Saved { id: u64, path: Option<PathBuf> },
    /// The other device has it.
    Sent { id: u64 },
    /// The other device copied this text, and offers it for pasting here.
    Clip { text: String },
    /// The other device copied this picture, and offers it for pasting here. Only comes after
    /// `Link::set_can` said that this device takes pictures.
    ClipPicture { picture: Picture },
    /// About a web address that one device offers to open on the other. Reply to `Asked` with
    /// `Link::answer_address`. Whoever offered gets `Answered`.
    Address(AddressEvent),
    /// A notification showed up on the phone.
    Alert { alert: Alert },
    /// The notification with this key isn't on the phone any more. Older phones never say so, and
    /// it can be about one that was never shown here.
    AlertGone { key: String },
    /// On the phone: the computer's person closed the notification with this key there, so close
    /// it here too. The key is whatever the computer sent: check that it's one of this phone's
    /// before acting on it. Only comes after `Link::set_can` said that this phone does this.
    AlertClosed { key: AlertKey },
    /// About ringing the phone so that it can be found. The phone gets `Start` and `Stop`, the
    /// computer the rest.
    Ring(RingEvent),
    /// The phone is a trackpad or slide remote for the computer, or wanted to be.
    Remote(RemoteEvent),
    /// About the question whether the phone will show its notifications on the computer. On the
    /// phone reply to `Asked` with `Link::answer_alerts`. The computer gets the answer.
    AlertsAsk(AskEvent),
    /// The other device said this about itself. It says so again now and then, with newer numbers.
    Details { details: Details },
    /// The other device has the text that was sent with `Link::send_clip`, or the picture that
    /// was sent with `Link::send_picture`.
    ClipSent { id: u64 },
    /// It doesn't have it.
    ClipFailed { id: u64, error: Error },
    /// One file didn't make it. The link keeps going.
    Failed { id: u64, error: Error },
    /// The link itself can't work, and has given up. Start a new one to try again.
    Stopped(Error),
}

/// Where to put a file that's offered.
#[derive(Debug)]
pub enum Save {
    /// Under its own name, or "name (2)" and so on if that's taken.
    In(PathBuf),
    /// In a file that's already open and empty. Android gives those instead of folders.
    To(std::fs::File),
}

pub struct Link {
    background: Background<LinkEvent>,
    commands: UnboundedSender<Command>,
    is_forgetting: Arc<AtomicBool>,
    outbox: Arc<Outbox>,
    known: Arc<Known>,
}

/// What the hub knows about the other device right now, for a call that has to say no at once.
#[derive(Default)]
struct Known {
    /// It's here, and it said that it closes notifications.
    closes_alerts: AtomicBool,
}

enum Command {
    Send(u64, Source),
    Clip(u64, String),
    Details(Details),
    Alert(AlertNews),
    /// `None` says no.
    Answer(u64, Option<Save>),
    Cancel(u64),
    Wake,
    AllowRemote(bool),
    SetTakesText(bool),
    EndRemote,
    SetAlertsOn(bool),
    Ask(Topic),
    Reply(Topic, bool),
    OpenRemote,
    CloseRemote,
    SetCan(Can),
    SetVolume(Option<(u8, bool)>),
    Picture(u64, Picture),
    OfferAddress(u64, WebAddress),
    AnswerAddress(u64, bool),
    Ring,
    StopRing,
    RingStopped,
}

/// What happened to a notification. The first two are news from the phone, the last one from the
/// computer.
enum AlertNews {
    Shown(Alert),
    /// The one with this key isn't on the phone any more.
    Gone(String),
    /// The one with this key was closed on the computer.
    Closed(String),
}

enum Source {
    Path(PathBuf),
    Open(FileToSend),
}

impl Link {
    /// Stays connected to `other`, whenever that's possible. `side` is what this device is.
    pub fn start(me: Identity, side: Side, other: &Device) -> io::Result<Self> {
        let places = Places {
            listen: (Ipv4Addr::UNSPECIFIED, side.port()).into(),
            other: SocketAddr::new(other.address, side.other().port()),
            ask: side.other().everyone(),
        };
        let (mine, paired) = (me.fingerprint(), other.fingerprint);
        let beacon = move |port| Beacon::for_paired(side, mine, paired, port);
        Self::start_at(places, me, side, other.fingerprint, beacon)
    }

    fn start_at(
        places: Places,
        me: Identity,
        side: Side,
        other: Fingerprint,
        beacon: impl FnOnce(u16) -> io::Result<Beacon> + Send + 'static,
    ) -> io::Result<Self> {
        let (commands, commanded) = unbounded_channel();
        let my_fingerprint = me.fingerprint();
        let is_forgetting = Arc::<AtomicBool>::default();
        let forgetting = is_forgetting.clone();
        let outbox = Arc::<Outbox>::default();
        let hub_outbox = outbox.clone();
        let known = Arc::<Known>::default();
        let hub_known = known.clone();
        let background = Background::start(
            "link",
            LinkEvent::Stopped,
            async move || {
                let node = open(places.listen, &me, other).await?;
                Ok(node.forgetting_when(forgetting))
            },
            async move |node, events, leaving| {
                let _beacon = beacon(node.address()?.port())?;
                let (notes, noted) = unbounded_channel();
                let hub = Hub {
                    side,
                    me: my_fingerprint,
                    other,
                    node,
                    places,
                    events,
                    notes,
                    lines: Vec::new(),
                    announced: None,
                    transfers: HashMap::new(),
                    calling: None,
                    is_over: false,
                    clips: Vec::new(),
                    alerts: VecDeque::new(),
                    is_sending_alert: false,
                    allows_remote: false,
                    takes: Arc::default(),
                    remote: None,
                    remotes: Visits::new(MAX_REMOTES, REMOTES_PER),
                    alerts_on: None,
                    topics: Default::default(),
                    details: None,
                    is_sending_details: false,
                    has_newer_details: false,
                    outbox: hub_outbox,
                    controlling: None,
                    can: Can::default(),
                    other_can: Can::default(),
                    known: hub_known,
                    address: AddressAsking::default(),
                    pictures: Visits::new(MAX_PICTURES, PICTURES_PER),
                    pictures_arriving: 0,
                    closes: Visits::new(MAX_CLOSES, CLOSES_PER),
                    ringing: None,
                    rung: None,
                    rings: Visits::new(MAX_RINGS, RINGS_PER),
                    volume: None,
                    volume_said: None,
                    volume_waits: false,
                };
                hub.run(commanded, noted, leaving).await
            },
        )?;
        Ok(Self {
            background,
            commands,
            is_forgetting,
            outbox,
            known,
        })
    }

    /// Ends the link because someone disconnects the two devices, and tells the other one if it's
    /// here. If it's away it isn't told, and nothing is kept to tell it later. Dropping a link
    /// tells it only that this device is away for now. Both take a moment, half a second at most.
    pub fn disconnect(self) {
        self.is_forgetting.store(true, Ordering::Relaxed);
        // Dropping it does the rest: the way it closes says why.
    }

    /// Everything that has happened since last time.
    pub fn events(&self) -> impl Iterator<Item = LinkEvent> + '_ {
        self.background.events()
    }

    /// Offers a file, or a folder with everything in it, to the other device. Events about it have
    /// the id that this returns. While the other device is away it fails right away, with
    /// `Error::Away`.
    pub fn send(&self, path: PathBuf) -> u64 {
        self.send_from(Source::Path(path))
    }

    /// Like `send`, for a file that's already open.
    pub fn send_open(&self, file: FileToSend) -> u64 {
        self.send_from(Source::Open(file))
    }

    fn send_from(&self, source: Source) -> u64 {
        let id = new_id();
        self.command(Command::Send(id, source));
        id
    }

    /// Sends copied text, for pasting on the other device. `ClipSent` or `ClipFailed` follows,
    /// with the id that this returns. While the other device is away it fails right away.
    pub fn send_clip(&self, text: String) -> u64 {
        let id = new_id();
        self.command(Command::Clip(id, text));
        id
    }

    /// Shows a notification from this phone on the computer. Nothing follows, and while the
    /// computer is away it's dropped: a notification that's hours old is no use there.
    pub fn send_alert(&self, alert: Alert) {
        self.command(Command::Alert(AlertNews::Shown(alert)));
    }

    /// Takes a notification away on the computer, because it's gone from this phone. `key` is what
    /// it was sent with. Nothing follows, and while the computer is away it's dropped. An older
    /// computer doesn't know this, and keeps the notification.
    pub fn send_alert_gone(&self, key: String) {
        self.command(Command::Alert(AlertNews::Gone(key)));
    }

    /// Tells the other device about this one. Nothing follows: if it doesn't arrive, the
    /// next time will do. Call it when the other device is here, and now and then after that. The
    /// link repeats the last one by itself when what may be done here changes.
    pub fn send_details(&self, details: Details) {
        self.command(Command::Details(details));
    }

    /// Says yes to a file that was offered.
    pub fn accept(&self, id: u64, save: Save) {
        self.command(Command::Answer(id, Some(save)));
    }

    /// Says no to a file that was offered. There are no more events about it.
    pub fn decline(&self, id: u64) {
        self.command(Command::Answer(id, None));
    }

    /// Stops one file, in either direction, and tells the other device. Events about it that were
    /// already on their way can still come in.
    pub fn cancel(&self, id: u64) {
        self.command(Command::Cancel(id));
    }

    /// Call this when the network changed or the device woke up. The link checks if the other
    /// device is still there, or calls it right now instead of waiting for the next try.
    pub fn wake(&self) {
        self.command(Command::Wake);
    }

    /// On the computer: whether the phone may control it. Off at first, for every new link.
    /// Switching it off ends a remote that's running.
    pub fn allow_remote(&self, is_allowed: bool) {
        self.command(Command::AllowRemote(is_allowed));
    }

    /// On the computer: whether it can type what the phone sends in the remote. Off at first, for
    /// every new link. The phone hears it with the details, and offers its keyboard only if it's
    /// on. While it's off, text that still comes is thrown away.
    pub fn set_takes_text(&self, takes_text: bool) {
        self.command(Command::SetTakesText(takes_text));
    }

    /// On the computer: someone said stop. It ends the remote that's running, if any, and the phone
    /// can't start another one until `allow_remote(true)`. Otherwise it could be back at once.
    pub fn end_remote(&self) {
        self.command(Command::EndRemote);
    }

    /// On the computer: replies to `RemoteEvent::Asked`. A yes only tells the phone. So call
    /// `allow_remote(true)` first, once the system lets this app move the pointer. Nothing happens
    /// if there's no question any more.
    pub fn answer_remote(&self, is_allowed: bool) {
        self.command(Command::Reply(Topic::Remote, is_allowed));
    }

    /// On the phone: asks the person at the computer to allow the remote. `RemoteEvent::Answered`
    /// follows, after 2 minutes at the latest. Asking again before that does nothing.
    pub fn ask_remote(&self) {
        self.command(Command::Ask(Topic::Remote));
    }

    /// On the computer: asks the person at the phone to show its notifications here.
    /// `AskEvent::Answered` follows, after 2 minutes at the latest. Asking again before that does
    /// nothing.
    pub fn ask_alerts(&self) {
        self.command(Command::Ask(Topic::Alerts));
    }

    /// On the phone: replies to `AskEvent::Asked`. Say yes once it really works, so after Android
    /// allowed it, and call `set_alerts_on(true)` first. Nothing happens if there's no question any
    /// more.
    pub fn answer_alerts(&self, is_on: bool) {
        self.command(Command::Reply(Topic::Alerts, is_on));
    }

    /// On the phone: whether its notifications are shown on the computer. The computer hears it
    /// with the next details, and again right away when it changes. While it's on, a question about
    /// it is answered with yes, and nobody is asked. Call it for every new link.
    pub fn set_alerts_on(&self, is_on: bool) {
        self.command(Command::SetAlertsOn(is_on));
    }

    /// On the phone: asks to control the computer. `RemoteEvent::Opened` or `Refused` follows. If
    /// one was open already, this one takes its place.
    pub fn open_remote(&self) {
        self.command(Command::OpenRemote);
    }

    /// On the phone: the remote screen is closed.
    pub fn close_remote(&self) {
        // At once: the link only hears of it a moment later, and nothing that's typed or pressed
        // in between may be taken as sent.
        self.outbox.close();
        self.command(Command::CloseRemote);
    }

    /// On the phone: passes on something the person did. Nothing happens unless the remote is open.
    /// Call it as often as you like, because movements are added up.
    pub fn remote_input(&self, input: RemoteInput) {
        self.outbox.add(input);
    }

    /// On the phone: types this on the computer, as the keyboard handed it over. A new line is
    /// Enter, and anything else that isn't text is left out. It's all or nothing, and false means
    /// nothing: the remote isn't open, the computer can't type, or it's more than 4096 bytes in a
    /// second. For longer text there's `send_clip`.
    pub fn remote_text(&self, text: &str) -> bool {
        self.outbox.add_text(text)
    }

    /// On the phone: presses a key that belongs to typing, this many times. False means the same.
    pub fn remote_typing(&self, key: TypingKey, times: u16) -> bool {
        self.outbox.add_key(key, times)
    }

    /// On the phone: a finger is still down, and there's nothing else to say. Call this every half
    /// second for as long as a button or key is held, from what the screen itself does. Without
    /// this or any input for a second and a half, everything is let go on the computer.
    pub fn remote_still_down(&self) {
        self.outbox.still_down();
    }

    /// What this device can do with the newer things: see `Can`. All off at first, for every new
    /// link. The other device hears it with the details, and again right away when it changes.
    /// What this device didn't say it can do never reaches its interface, and nothing is sent to
    /// a device that didn't say it can take it.
    pub fn set_can(&self, can: Can) {
        self.command(Command::SetCan(can));
    }

    /// On the computer: how loud it plays right now, from 0 to 100, and whether it's muted. `None`
    /// when it can't tell, which is how every new link starts. The phone hears it with the
    /// details, and again when it changes: at most four times a second, and always the last one.
    /// Only while this is known does the phone get a slider, and only then do
    /// `RemoteInput::Volume` and `RemoteInput::Mute` come out of the remote. Setting the real
    /// volume is up to the interface, and so is calling this again once it has changed.
    pub fn set_volume(&self, volume: Option<(u8, bool)>) {
        self.command(Command::SetVolume(volume));
    }

    /// Sends a copied picture, for pasting on the other device. `ClipSent` or `ClipFailed`
    /// follows, with the id that this returns. While the other device is away it fails right
    /// away, with `Error::Away`. For a device that didn't say it takes pictures it fails with
    /// `Error::Declined`, and nothing is sent. What's too big never gets this far: `Picture::new`
    /// refuses it.
    pub fn send_picture(&self, picture: Picture) -> u64 {
        let id = new_id();
        self.command(Command::Picture(id, picture));
        id
    }

    /// Offers a web address, to be opened on the other device if its person says yes.
    /// `AddressEvent::Answered` follows with the id that this returns, after 2 minutes at the
    /// latest: `Away` right away while the other device is away, and `TooOld` for one that didn't
    /// say it can open them. One offer waits at a time. A new one takes the place of the one
    /// before, which is answered with `NoAnswer`.
    pub fn offer_address(&self, address: WebAddress) -> u64 {
        let id = new_id();
        self.command(Command::OfferAddress(id, address));
        id
    }

    /// Replies to `AddressEvent::Asked`, with its id. A yes only tells the other device: opening
    /// the address is up to the interface. Nothing happens if that question is gone, so a yes
    /// never counts for an address that its person didn't see.
    pub fn answer_address(&self, id: u64, opens: bool) {
        self.command(Command::AnswerAddress(id, opens));
    }

    /// On the computer: its person closed a notification here, so the phone closes it too. `key`
    /// is what it came with. False means that nothing was sent and nothing is kept for later: the
    /// phone is away, or didn't say that it does this. Nothing else follows.
    pub fn close_alert(&self, key: String) -> bool {
        let is_possible = self.known.closes_alerts.load(Ordering::Relaxed);
        if is_possible {
            self.command(Command::Alert(AlertNews::Closed(key)));
        }
        is_possible
    }

    /// On the computer: makes the phone ring. `RingEvent::Ringing` or `Refused` follows, and
    /// `Over` when it rang and stopped. While it rings, or is about to, this does nothing.
    pub fn ring(&self) {
        self.command(Command::Ring);
    }

    /// On the computer: stops the phone ringing. `RingEvent::Over` follows if it rang.
    pub fn stop_ring(&self) {
        self.command(Command::StopRing);
    }

    /// On the phone: it stopped ringing here, because someone picked it up. The computer hears
    /// it. Nothing follows.
    pub fn ring_stopped(&self) {
        self.command(Command::RingStopped);
    }

    fn command(&self, command: Command) {
        // It only fails after `Stopped` or `Forgotten`, which the interface has heard about.
        let _ = self.commands.send(command);
    }
}

/// Opens the port. The link before this one can take a moment to let go of it.
async fn open(address: SocketAddr, me: &Identity, other: Fingerprint) -> Result<Node> {
    let start = Instant::now();
    loop {
        match Node::open(address, me, vec![other]) {
            Err(Error::Io(error))
                if error.kind() == io::ErrorKind::AddrInUse && start.elapsed() < PORT_PATIENCE =>
            {
                sleep(Duration::from_millis(100)).await;
            }
            result => return result,
        }
    }
}

#[derive(Clone, Copy)]
struct Places {
    listen: SocketAddr,
    /// Where the other device was last seen.
    other: SocketAddr,
    /// Where to ask if it has moved.
    ask: SocketAddr,
}

/// What a task tells the hub.
enum Note {
    /// Both devices agreed to use this connection.
    Ready(Connection, Caller),
    /// A line was lost.
    Ended(u64),
    /// The other device closed a line because it forgot us.
    Forgotten,
    /// Time to see if an extra line can go.
    CheckSpare(u64),
    Offered(u64, Offer),
    /// Text that the other device copied.
    Clip(String),
    /// What the computer said about itself.
    Details(Details),
    /// A notification from the phone.
    Alert(Alert),
    /// One that's gone from the phone, by its key.
    AlertGone(String),
    /// One that was closed on the computer, by its key.
    AlertClosed(AlertKey),
    /// A picture is on its way in. Nothing of it was read yet.
    PictureOffered(picture::Arriving),
    /// It's here, or it isn't one.
    PictureRead(Option<Picture>),
    /// The other device offers a web address to open here.
    AddressAsked(u64, WebAddress, Asker),
    /// Nobody waits for the answer to the offer with this id any more.
    AddressOver(u64),
    /// The computer wants this phone to ring.
    RingAsked(u64, ring::Asked),
    /// The ring with this id is over.
    RingOver(u64),
    /// Ready to send the next news about a notification.
    AlertSent,
    /// The phone wants to control this computer.
    RemoteAsked(u64, Ask),
    /// The other device would like something to be allowed here.
    Asked(u64, Topic, Asker),
    /// Nobody waits for the answer to the question with this id any more.
    QuestionOver(Topic, u64),
    /// Ready to send newer details.
    DetailsSent,
    /// Long enough since the computer last said how loud it is.
    VolumeDue,
    /// The remote with this id is over.
    RemoteOver(u64),
    /// A file is done, one way or the other.
    Over(u64),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Caller {
    Us,
    Them,
}

/// A connection that both devices agreed on.
struct Line {
    id: u64,
    connection: Connection,
    caller: Caller,
}

struct Transfer {
    line: u64,
    task: AbortHandle,
    /// Only while the file waits for a yes or no.
    answer: Option<oneshot::Sender<Option<Save>>>,
}

/// The phone that's controlling this computer.
struct Controlled {
    id: u64,
    line: u64,
    running: Running,
}

/// Everything about one thing that can be asked about.
#[derive(Default)]
struct Asking {
    /// What the person here is asked.
    question: Option<Question>,
    quiet: Quiet,
    /// The last question from here.
    sent: Option<Sent>,
}

/// A question to the other device's person.
struct Sent {
    line: u64,
    task: AbortHandle,
}

impl Sent {
    /// There's no answer yet.
    fn is_waiting(&self) -> bool {
        !self.task.is_finished()
    }
}

struct Question {
    id: u64,
    line: u64,
    answer: oneshot::Sender<Reply>,
}

/// Everything about web addresses that are offered, in both directions. It's `Asking` again, for
/// a question that has an id, because each one is about something else.
#[derive(Default)]
struct AddressAsking {
    /// What the person here is asked.
    question: Option<Question>,
    quiet: Quiet,
    /// The last offer from here, with its id.
    sent: Option<(u64, Sent)>,
}

/// On the computer: the ring that it asked for.
struct Ringer {
    line: u64,
    task: AbortHandle,
    /// Sending or dropping it says stop.
    stop: Option<oneshot::Sender<()>>,
    /// The phone said yes.
    has_started: Arc<AtomicBool>,
}

impl Ringer {
    /// It rings, or the phone hasn't answered yet.
    fn is_going(&self) -> bool {
        !self.task.is_finished()
    }
}

/// On the phone: the ring that's going on.
struct Rung {
    id: u64,
    line: u64,
    /// Dropping it ends the ring.
    _stop: oneshot::Sender<()>,
}

/// Stops the task when it's dropped.
struct Calling(AbortHandle);

impl Drop for Calling {
    fn drop(&mut self) {
        self.0.abort();
    }
}

struct Hub {
    side: Side,
    me: Fingerprint,
    other: Fingerprint,
    node: Arc<Node>,
    places: Places,
    events: mpsc::Sender<LinkEvent>,
    notes: UnboundedSender<Note>,
    /// The last one is in use. Others are left over, and close when nothing uses them.
    lines: Vec<Line>,
    /// What the interface knows: where the other device is, or `None` when it's away.
    announced: Option<IpAddr>,
    transfers: HashMap<u64, Transfer>,
    /// Only while the other device is away.
    calling: Option<Calling>,
    /// There's nobody to stay connected to any more.
    is_over: bool,
    /// Texts that are being sent, and some that were.
    clips: Vec<AbortHandle>,
    /// News about notifications, waiting for the one that's being sent.
    alerts: VecDeque<AlertNews>,
    is_sending_alert: bool,
    /// Only on the computer. Someone has to switch it on there.
    allows_remote: bool,
    takes: Arc<Takes>,
    remote: Option<Controlled>,
    remotes: Visits,
    /// Only on the phone. `None` until the app has said.
    alerts_on: Option<bool>,
    /// In the order of `Topic::ALL`.
    topics: [Asking; Topic::ALL.len()],
    /// What the interface said about this device last, since the other one is here.
    details: Option<Details>,
    is_sending_details: bool,
    has_newer_details: bool,
    /// Only on the phone.
    outbox: Arc<Outbox>,
    controlling: Option<AbortHandle>,
    /// What this device can do with the newer things, as its interface said.
    can: Can,
    /// What the other one said it can do, since it's here.
    other_can: Can,
    known: Arc<Known>,
    address: AddressAsking,
    /// Pictures that came in lately, and how many are being read.
    pictures: Visits,
    pictures_arriving: usize,
    /// Only on the phone: notifications that the computer closed lately.
    closes: Visits,
    /// Only on the computer.
    ringing: Option<Ringer>,
    /// Only on the phone.
    rung: Option<Rung>,
    rings: Visits,
    /// Only on the computer: how loud it plays and whether it's muted, if its interface can tell.
    volume: Option<(u8, bool)>,
    /// When that last went to the phone because it changed, and whether a change waits its turn.
    volume_said: Option<Instant>,
    volume_waits: bool,
}

impl Hub {
    async fn run(
        mut self,
        mut commands: UnboundedReceiver<Command>,
        mut notes: UnboundedReceiver<Note>,
        mut leaving: oneshot::Receiver<()>,
    ) -> Result<()> {
        self.call(Duration::ZERO);
        let node = self.node.clone();
        let mut result = Ok(());
        while !self.is_over {
            tokio::select! {
                _ = &mut leaving => {
                    // First, so that a held button isn't stuck while saying goodbye.
                    self.end_remote();
                    self.end_ring();
                    self.make_room().await;
                    break;
                }
                Some(command) = commands.recv() => self.obey(command),
                Some(note) = notes.recv() => self.read(note),
                connection = node.accept() => {
                    let Some(connection) = connection else {
                        result = Err(Error::Connection("stopped".into()));
                        break;
                    };
                    let (side, notes) = (self.side, self.notes.clone());
                    tokio::spawn(async move {
                        if agree(side, &connection).await.is_ok() {
                            let _ = notes.send(Note::Ready(connection, Caller::Them));
                        }
                    });
                }
            }
        }
        // Nothing gets here any more to say that they're over.
        self.end_remote();
        self.end_ring();
        self.end_questions();
        result
    }

    /// Clears the way for the goodbye. While a file fills the connection, everything that's sent
    /// waits for its turn, and in quinn that goes for closing too. But a connection that's closing
    /// never gets a turn any more. So the other device wouldn't hear it, however long we waited.
    async fn make_room(&mut self) {
        let transfers = self.transfers.values().map(|transfer| &transfer.task);
        for task in transfers.chain(&self.clips) {
            task.abort();
        }
        // The tasks stop here, which throws away what they hadn't sent yet.
        yield_now().await;
        // An answer means that there was room for the question, and so for all that came before it.
        let mut asked = JoinSet::new();
        for line in &self.lines {
            let connection = line.connection.clone();
            asked.spawn(async move { is_there(&connection).await });
        }
        let _ = timeout(MAKE_ROOM, asked.join_all()).await;
    }

    fn obey(&mut self, command: Command) {
        match command {
            Command::Send(id, source) => self.send(id, source),
            Command::Clip(id, text) => self.send_clip(id, text),
            Command::Details(details) => self.send_details(details),
            Command::Alert(news) => self.send_alert(news),
            Command::Answer(id, save) => {
                let transfer = self.transfers.get_mut(&id);
                if let Some(answer) = transfer.and_then(|transfer| transfer.answer.take()) {
                    let _ = answer.send(save);
                }
            }
            Command::Cancel(id) => {
                if let Some(transfer) = self.transfers.remove(&id) {
                    transfer.task.abort();
                }
            }
            Command::AllowRemote(is_allowed) => {
                self.set_allows_remote(is_allowed);
                if !is_allowed {
                    self.end_remote();
                }
            }
            Command::SetTakesText(takes_text) => {
                if self.takes.text.swap(takes_text, Ordering::Relaxed) != takes_text {
                    self.details_changed();
                }
            }
            Command::SetCan(can) => {
                let can = can.of(self.side);
                if self.can != can {
                    self.can = can;
                    self.takes.media.store(can.media_keys, Ordering::Relaxed);
                    self.takes.spot.store(can.spot, Ordering::Relaxed);
                    self.details_changed();
                }
            }
            Command::SetVolume(volume) => {
                // Only a computer has a volume that the phone can set.
                let volume = volume
                    .filter(|_| self.side == Side::Computer)
                    .map(|(level, is_muted)| (level.min(100), is_muted));
                if self.volume != volume {
                    self.volume = volume;
                    let takes = &self.takes.volume;
                    takes.store(volume.is_some(), Ordering::Relaxed);
                    self.volume_changed();
                }
            }
            Command::Picture(id, picture) => self.send_picture(id, picture),
            Command::OfferAddress(id, address) => self.offer_address(id, address),
            Command::AnswerAddress(id, opens) => self.answer_address(id, opens),
            Command::Ring => self.ring(),
            Command::StopRing => {
                // The ring's own task says `Over`, once the phone has heard.
                if let Some(ringer) = &mut self.ringing {
                    ringer.stop.take();
                }
            }
            // Dropping it ends the ring, and that's how the computer hears. The phone's
            // interface knows already.
            Command::RingStopped => self.rung = None,
            Command::EndRemote => {
                self.set_allows_remote(false);
                self.end_remote();
            }
            Command::SetAlertsOn(is_on) => {
                let is_new = self.alerts_on.replace(is_on) != Some(is_on);
                if is_new {
                    self.details_changed();
                }
            }
            Command::Ask(topic) => self.ask(topic),
            Command::Reply(topic, is_yes) => self.reply(topic, is_yes),
            Command::OpenRemote => self.open_remote(),
            Command::CloseRemote => self.outbox.close(),
            Command::Wake if self.lines.is_empty() => self.call(Duration::ZERO),
            Command::Wake => {
                self.announce();
                for line in &self.lines {
                    let connection = line.connection.clone();
                    tokio::spawn(async move {
                        if !is_there(&connection).await {
                            connection.0.close(GOODBYE.into(), b"no answer");
                        }
                    });
                }
            }
        }
    }

    fn read(&mut self, note: Note) {
        match note {
            Note::Ready(connection, caller) => self.add_line(connection, caller),
            Note::Ended(id) => self.remove_line(id),
            Note::Forgotten => {
                self.end_remote();
                self.end_ring();
                // The interface forgets the other device next, so this comes before.
                self.end_questions();
                // All of them: the other device closed any others along with this one.
                self.lines.clear();
                self.other_left();
                self.announce();
                self.event(LinkEvent::Forgotten);
                self.is_over = true;
            }
            Note::CheckSpare(id) => self.check_spare(id),
            Note::Offered(line, offer) => self.offered(line, offer),
            Note::Clip(text) => self.event(LinkEvent::Clip { text }),
            Note::Details(mut details) => {
                details.can = details.can.of(self.side.other());
                self.other_can = details.can;
                let closes = &self.known.closes_alerts;
                closes.store(details.can.close_alerts, Ordering::Relaxed);
                // A phone has no volume that anyone could set from here.
                details.volume = details.volume.filter(|_| self.side == Side::Phone);
                let (text, can) = (details.takes_text == Some(true), details.can);
                let volume = details.volume.is_some();
                self.outbox
                    .set_takes(text, can.media_keys, can.spot, volume);
                self.event(LinkEvent::Details { details });
                // These come every minute. So if the other device moved, that's noticed soon.
                self.announce();
            }
            Note::Alert(alert) => self.event(LinkEvent::Alert { alert }),
            Note::AlertGone(key) => self.event(LinkEvent::AlertGone { key }),
            Note::AlertClosed(key) => {
                // Only a phone that said it does this, and no more than a person closes.
                if self.can.close_alerts && self.closes.pause().is_none() {
                    self.closes.count();
                    self.event(LinkEvent::AlertClosed { key });
                }
            }
            Note::PictureOffered(arriving) => self.picture_offered(arriving),
            Note::PictureRead(picture) => {
                self.pictures_arriving -= 1;
                if let Some(picture) = picture {
                    self.event(LinkEvent::ClipPicture { picture });
                }
            }
            Note::AddressAsked(line, address, asker) => self.address_asked(line, address, asker),
            Note::AddressOver(id) => {
                let question = &mut self.address.question;
                if question.take_if(|question| question.id == id).is_some() {
                    self.event(LinkEvent::Address(AddressEvent::AskOver { id }));
                }
            }
            Note::RingAsked(line, asked) => self.ring_asked(line, asked),
            Note::RingOver(id) => {
                if self.rung.take_if(|rung| rung.id == id).is_some() {
                    self.event(LinkEvent::Ring(RingEvent::Stop));
                }
            }
            Note::AlertSent => {
                self.is_sending_alert = false;
                self.send_next_alert();
            }
            Note::RemoteAsked(line, ask) => self.remote_asked(line, ask),
            Note::Asked(line, topic, asker) => self.asked(line, topic, asker),
            Note::QuestionOver(topic, id) => {
                let question = &mut self.topics[topic as usize].question;
                if question.take_if(|question| question.id == id).is_some() {
                    self.ask_event(topic, AskEvent::AskOver);
                }
            }
            Note::VolumeDue => {
                self.volume_waits = false;
                self.volume_said = Some(Instant::now());
                self.details_changed();
            }
            Note::DetailsSent => {
                self.is_sending_details = false;
                if std::mem::take(&mut self.has_newer_details) {
                    self.details_changed();
                }
            }
            Note::RemoteOver(id) => {
                if self.remote.take_if(|remote| remote.id == id).is_some() {
                    self.event(LinkEvent::Remote(RemoteEvent::Ended));
                }
            }
            Note::Over(id) => {
                self.transfers.remove(&id);
            }
        }
    }

    fn event(&self, event: LinkEvent) {
        let _ = self.events.send(event);
    }

    /// Calls the other device until one of the calls works.
    fn call(&mut self, first_pause: Duration) {
        let dialer = Dialer {
            side: self.side,
            me: self.me,
            other: self.other,
            node: self.node.clone(),
            places: self.places,
        };
        let notes = self.notes.clone();
        let task = tokio::spawn(async move {
            sleep(first_pause).await;
            let mut pause = FIRST_PAUSE;
            loop {
                if let Some(connection) = dialer.try_once().await {
                    let _ = notes.send(Note::Ready(connection, Caller::Us));
                    return;
                }
                sleep(pause).await;
                pause = (pause * 2).min(LONGEST_PAUSE);
            }
        });
        // This also stops the previous one.
        self.calling = Some(Calling(task.abort_handle()));
    }

    fn add_line(&mut self, connection: Connection, caller: Caller) {
        let id = new_id();
        let line = Line {
            id,
            connection: connection.clone(),
            caller,
        };
        // Both calls worked. The phone's is kept, whichever came first. The phone doesn't have to
        // decide anything: it follows what the computer picked last.
        let keep_current = self.side == Side::Computer
            && caller == Caller::Us
            && self
                .lines
                .last()
                .is_some_and(|line| line.caller == Caller::Them);
        if keep_current {
            self.lines.insert(self.lines.len() - 1, line);
        } else {
            self.lines.push(line);
        }
        self.calling = None;

        let notes = self.notes.clone();
        tokio::spawn(async move {
            serve(id, &connection, &notes).await;
            // Only connections that both devices agreed on get here, so a stranger never does.
            let _ = notes.send(if connection.was_forgotten() {
                Note::Forgotten
            } else {
                Note::Ended(id)
            });
        });
        if self.side == Side::Computer {
            let spares = &self.lines[..self.lines.len() - 1];
            for spare in spares {
                self.check_spare_later(spare.id);
            }
        }
        self.announce();
    }

    fn remove_line(&mut self, id: u64) {
        if self.remote.as_ref().is_some_and(|remote| remote.line == id) {
            self.end_remote();
        }
        if let Some(index) = self.lines.iter().position(|line| line.id == id) {
            let line = self.lines.remove(index);
            // It can move without losing the connection, so this may be newer than what we had.
            self.places.other = line.connection.address();
        }
        if self.lines.is_empty() {
            // They'd be old by the time the other device is back.
            self.details = None;
            self.other_left();
        }
        if self.lines.is_empty() && self.calling.is_none() {
            self.call(BREATH);
        }
        self.announce();
    }

    /// Forgets what the other device said it can do. It may be another version when it comes back.
    fn other_left(&mut self) {
        self.other_can = Can::default();
        self.known.closes_alerts.store(false, Ordering::Relaxed);
        self.outbox.set_takes(false, false, false, false);
    }

    /// The computer plays louder or quieter, or can tell at last. The phone hears it with the
    /// details, but not more often than every quarter of a second: what waits meanwhile is
    /// replaced by what's newer, so the last one always goes.
    fn volume_changed(&mut self) {
        if self.volume_waits {
            return;
        }
        let since = self.volume_said.map(|said| said.elapsed());
        match since.filter(|since| *since < VOLUME_EVERY) {
            Some(since) => {
                self.volume_waits = true;
                let notes = self.notes.clone();
                tokio::spawn(async move {
                    sleep(VOLUME_EVERY - since).await;
                    let _ = notes.send(Note::VolumeDue);
                });
            }
            None => {
                self.volume_said = Some(Instant::now());
                self.details_changed();
            }
        }
    }

    /// Tells the interface, if something changed for it. The other device can get another address
    /// while the connection goes on, and nothing says so when it happens. So this is also called
    /// now and then, just to look.
    fn announce(&mut self) {
        let address = self.lines.last().map(|line| line.connection.address());
        if let Some(address) = address {
            self.places.other = address;
        }
        let now = address.map(|address| address.ip());
        if now != self.announced {
            self.announced = now;
            self.event(match now {
                Some(address) => LinkEvent::Here { address },
                None => LinkEvent::Away,
            });
        }
    }

    fn check_spare_later(&self, id: u64) {
        let notes = self.notes.clone();
        tokio::spawn(async move {
            sleep(SPARE_LASTS).await;
            let _ = notes.send(Note::CheckSpare(id));
        });
    }

    fn check_spare(&mut self, id: u64) {
        self.announce();
        let Some(index) = self.lines.iter().position(|line| line.id == id) else {
            return;
        };
        if index == self.lines.len() - 1 {
            // The better one was lost, so this one is in use after all.
        } else if self.transfers.values().any(|transfer| transfer.line == id)
            || self.remote.as_ref().is_some_and(|remote| remote.line == id)
            || self.topics.iter().any(|asking| {
                // In both directions. A person takes longer to answer than a connection is spare.
                let (question, sent) = (asking.question.as_ref(), asking.sent.as_ref());
                question.is_some_and(|question| question.line == id)
                    || sent.is_some_and(|sent| sent.line == id && sent.is_waiting())
            })
            || self.uses_for_newer_things(id)
        {
            self.check_spare_later(id);
        } else {
            let line = &self.lines[index].connection;
            line.0.close(GOODBYE.into(), b"not needed");
        }
    }

    /// Whether an offered address or a ring is on this line. Like a question, each of them takes
    /// longer than a connection is spare.
    fn uses_for_newer_things(&self, id: u64) -> bool {
        let (question, sent) = (self.address.question.as_ref(), self.address.sent.as_ref());
        question.is_some_and(|question| question.line == id)
            || sent.is_some_and(|(_, sent)| sent.line == id && sent.is_waiting())
            || self
                .ringing
                .as_ref()
                .is_some_and(|ringer| ringer.line == id && ringer.is_going())
            || self.rung.as_ref().is_some_and(|rung| rung.line == id)
    }

    fn send(&mut self, id: u64, source: Source) {
        let Some(line) = self.lines.last() else {
            let error = Error::Away;
            return self.event(LinkEvent::Failed { id, error });
        };
        let (line, connection) = (line.id, line.connection.clone());
        let (events, notes) = (self.events.clone(), self.notes.clone());
        let task = tokio::spawn(async move {
            let send = async {
                let file = match source {
                    Source::Path(path) if tokio::fs::metadata(&path).await?.is_dir() => {
                        let folder = FolderToSend::open(&path).await?;
                        let progress = report_progress(id, folder.size(), events.clone());
                        return connection.send_folder(folder, progress).await;
                    }
                    Source::Path(path) => FileToSend::open(&path).await?,
                    Source::Open(file) => file,
                };
                let progress = report_progress(id, file.size(), events.clone());
                connection.send(file, progress).await
            };
            let _ = events.send(match send.await {
                Ok(()) => LinkEvent::Sent { id },
                Err(error) => LinkEvent::Failed { id, error },
            });
            let _ = notes.send(Note::Over(id));
        });
        let transfer = Transfer {
            line,
            task: task.abort_handle(),
            answer: None,
        };
        self.transfers.insert(id, transfer);
    }

    /// A clip is small and quick, so unlike a file nobody can stop it halfway.
    fn send_clip(&mut self, id: u64, text: String) {
        let Some(line) = self.lines.last() else {
            let error = Error::Away;
            return self.event(LinkEvent::ClipFailed { id, error });
        };
        let (connection, events) = (line.connection.clone(), self.events.clone());
        let task = tokio::spawn(async move {
            let sent = timeout(ROUND, connection.send_clip(&text)).await;
            let _ = events.send(match sent.unwrap_or(Err(Error::NoAnswer)) {
                Ok(()) => LinkEvent::ClipSent { id },
                Err(error) => LinkEvent::ClipFailed { id, error },
            });
        });
        self.clips.retain(|task| !task.is_finished());
        self.clips.push(task.abort_handle());
    }

    /// Nobody waits for this one, so nothing is said if it doesn't arrive.
    fn send_details(&mut self, details: Details) {
        if !self.lines.is_empty() {
            self.details = Some(details);
            self.details_changed();
        }
    }

    fn set_allows_remote(&mut self, is_allowed: bool) {
        if self.allows_remote != is_allowed {
            self.allows_remote = is_allowed;
            self.details_changed();
        }
    }

    /// Sends the last details again, with what may be done here as it is now. All of them, because
    /// the other device takes what's missing for unknown. Before the interface has said anything,
    /// this waits for that.
    ///
    /// One at a time, and then only the newest: streams can overtake each other, and what arrives
    /// last is what the other device believes.
    fn details_changed(&mut self) {
        let (Some(line), Some(details)) = (self.lines.last(), &self.details) else {
            return;
        };
        if self.is_sending_details {
            self.has_newer_details = true;
            return;
        }
        self.is_sending_details = true;
        let mut details = details.clone();
        match self.side {
            Side::Phone => details.alerts_on = self.alerts_on,
            Side::Computer => {
                details.allows_remote = Some(self.allows_remote);
                details.takes_text = Some(self.takes.text.load(Ordering::Relaxed));
                details.volume = self.volume;
            }
        }
        details.can = self.can;
        let (connection, notes) = (line.connection.clone(), self.notes.clone());
        tokio::spawn(async move {
            let _ = timeout(ROUND, connection.send_details(&details)).await;
            let _ = notes.send(Note::DetailsSent);
        });
    }

    /// Nobody waits for this one either, except for the next one. Streams can overtake each other,
    /// and a notification that arrives after the news that it's gone would stay for good.
    fn send_alert(&mut self, news: AlertNews) {
        if self.lines.is_empty() {
            return;
        }
        // Only a phone that said it closes them hears that one was closed.
        if matches!(news, AlertNews::Closed(_)) && !self.other_can.close_alerts {
            return;
        }
        add_alert(&mut self.alerts, news);
        self.send_next_alert();
    }

    fn send_next_alert(&mut self) {
        if self.is_sending_alert {
            return;
        }
        let Some(line) = self.lines.last() else {
            // Nothing is kept for later.
            self.alerts.clear();
            return;
        };
        let Some(news) = self.alerts.pop_front() else {
            return;
        };
        self.is_sending_alert = true;
        let (connection, notes) = (line.connection.clone(), self.notes.clone());
        tokio::spawn(async move {
            let send = async {
                match news {
                    AlertNews::Shown(alert) => connection.send_alert(&alert).await,
                    AlertNews::Gone(key) => connection.send_alert_gone(&key).await,
                    AlertNews::Closed(key) => connection.send_alert_close(&key).await,
                }
            };
            let _ = timeout(ROUND, send).await;
            let _ = notes.send(Note::AlertSent);
        });
    }

    fn remote_asked(&mut self, line: u64, ask: Ask) {
        // Only a computer can be controlled, and only when someone allowed it there.
        let is_fine = self.side == Side::Computer && self.allows_remote;
        if !is_fine || self.remotes.pause().is_some() {
            tokio::spawn(ask.refuse());
            return;
        }
        self.remotes.count();
        // There's one at a time, and the newest counts. The one before may be left over from a
        // connection that nobody has noticed is gone.
        self.end_remote();
        let id = new_id();
        let (remote, running, work) = ask.accept(self.takes.clone());
        let notes = self.notes.clone();
        tokio::spawn(async move {
            work.await;
            let _ = notes.send(Note::RemoteOver(id));
        });
        self.remote = Some(Controlled { id, line, running });
        self.event(LinkEvent::Remote(RemoteEvent::Started { remote }));
    }

    /// The other device would like something to be allowed here.
    fn asked(&mut self, line: u64, topic: Topic, asker: Asker) {
        let is_allowed = match topic {
            Topic::Remote => self.allows_remote,
            Topic::Alerts => self.alerts_on == Some(true),
        };
        let asking = &mut self.topics[topic as usize];
        let wait = asking.quiet.wait(tokio::time::Instant::now());
        // While a question is open, asking again is the same question. The other device may have
        // come back over another connection, so the answer goes to the newest one.
        let is_open = asking.question.is_some();
        let reply = if self.side != topic.decided_by() {
            Some(Err(Duration::ZERO))
        } else if is_allowed {
            Some(Ok(()))
        } else if !is_open && !wait.is_zero() {
            Some(Err(wait))
        } else {
            None
        };
        if let Some(reply) = reply {
            tokio::spawn(asker.reply(reply));
            return;
        }
        let id = new_id();
        let (answer, answered) = oneshot::channel();
        let notes = self.notes.clone();
        tokio::spawn(async move {
            asker.wait(answered).await;
            let _ = notes.send(Note::QuestionOver(topic, id));
        });
        asking.question = Some(Question { id, line, answer });
        if !is_open {
            asking.quiet.asked();
            self.ask_event(topic, AskEvent::Asked);
        }
    }

    /// The person here has answered.
    fn reply(&mut self, topic: Topic, is_yes: bool) {
        let asking = &mut self.topics[topic as usize];
        if let Some(question) = asking.question.take() {
            let now = tokio::time::Instant::now();
            let reply = if is_yes {
                Ok(())
            } else {
                asking.quiet.refused(now);
                Err(asking.quiet.wait(now))
            };
            let _ = question.answer.send(reply);
        }
    }

    /// Asks the other device's person.
    fn ask(&mut self, topic: Topic) {
        let sent = &mut self.topics[topic as usize].sent;
        // One at a time. The answer to the first is the answer to all of them.
        if sent.as_ref().is_some_and(Sent::is_waiting) {
            return;
        }
        let Some(line) = self.lines.last() else {
            let (answer, wait) = (Answer::Away, Duration::ZERO);
            return self.ask_event(topic, AskEvent::Answered { answer, wait });
        };
        let (line, connection) = (line.id, line.connection.clone());
        let events = self.events.clone();
        let asking = tokio::spawn(async move {
            let (answer, wait) = question::ask(&connection, topic, ANSWER_PATIENCE).await;
            let _ = events.send(about(topic, AskEvent::Answered { answer, wait }));
        });
        let task = asking.abort_handle();
        *sent = Some(Sent { line, task });
    }

    /// The link is over, so nobody waits for an answer any more, on either side.
    fn end_questions(&mut self) {
        for topic in Topic::ALL {
            let asking = &mut self.topics[topic as usize];
            let was_asked = asking.question.take().is_some();
            let sent = asking.sent.take().filter(Sent::is_waiting);
            if was_asked {
                self.ask_event(topic, AskEvent::AskOver);
            }
            if let Some(sent) = sent {
                // It would say the same, but it might not get the time for that.
                sent.task.abort();
                let (answer, wait) = (Answer::Away, Duration::ZERO);
                self.ask_event(topic, AskEvent::Answered { answer, wait });
            }
        }
        // The same for an address that was offered, in either direction.
        if let Some(question) = self.address.question.take() {
            let id = question.id;
            self.event(LinkEvent::Address(AddressEvent::AskOver { id }));
        }
        let sent = self.address.sent.take();
        if let Some((id, sent)) = sent.filter(|(_, sent)| sent.is_waiting()) {
            sent.task.abort();
            let (answer, wait) = (Answer::Away, Duration::ZERO);
            self.event(LinkEvent::Address(AddressEvent::Answered {
                id,
                answer,
                wait,
            }));
        }
    }

    // ---- A web address that opens on the other device

    /// Offers it to the other device's person.
    fn offer_address(&mut self, id: u64, address: WebAddress) {
        let answered = |id, answer| {
            let wait = Duration::ZERO;
            LinkEvent::Address(AddressEvent::Answered { id, answer, wait })
        };
        let Some(line) = self.lines.last() else {
            return self.event(answered(id, Answer::Away));
        };
        // An older version would only refuse it. So would one whose interface can't open them.
        if !self.other_can.open_links {
            return self.event(answered(id, Answer::TooOld));
        }
        let (line, connection) = (line.id, line.connection.clone());
        // One at a time. The one before is taken back, which takes its question away over there.
        let before = self.address.sent.take();
        if let Some((before, sent)) = before.filter(|(_, sent)| sent.is_waiting()) {
            sent.task.abort();
            self.event(answered(before, Answer::NoAnswer));
        }
        let events = self.events.clone();
        let offering = tokio::spawn(async move {
            let (answer, wait) = connection.offer_address(&address, ANSWER_PATIENCE).await;
            let event = AddressEvent::Answered { id, answer, wait };
            let _ = events.send(LinkEvent::Address(event));
        });
        let task = offering.abort_handle();
        self.address.sent = Some((id, Sent { line, task }));
    }

    /// The other device offers an address. It was checked when it arrived.
    fn address_asked(&mut self, line: u64, address: WebAddress, asker: Asker) {
        if !self.can.open_links {
            // The other device knew better a moment ago.
            tokio::spawn(asker.let_go());
            return;
        }
        let asking = &mut self.address;
        // Unlike the questions about a switch, every offer is a new question. So a no, or too
        // many of them, counts against the next one whether or not one is open.
        let wait = asking.quiet.wait(tokio::time::Instant::now());
        if !wait.is_zero() {
            tokio::spawn(asker.reply(Err(wait)));
            return;
        }
        // One at a time, and the newest counts. Dropping the one before takes back its stream,
        // so whoever offered it hears that nobody answered.
        if let Some(before) = asking.question.take() {
            let id = before.id;
            self.event(LinkEvent::Address(AddressEvent::AskOver { id }));
        }
        let id = new_id();
        let (answer, answered) = oneshot::channel();
        let notes = self.notes.clone();
        tokio::spawn(async move {
            asker.wait(answered).await;
            let _ = notes.send(Note::AddressOver(id));
        });
        self.address.question = Some(Question { id, line, answer });
        self.address.quiet.asked();
        self.event(LinkEvent::Address(AddressEvent::Asked { id, address }));
    }

    /// The person here has answered the question with this id.
    fn answer_address(&mut self, id: u64, opens: bool) {
        let asking = &mut self.address;
        if let Some(question) = asking.question.take_if(|question| question.id == id) {
            let now = tokio::time::Instant::now();
            let reply = if opens {
                Ok(())
            } else {
                asking.quiet.refused(now);
                Err(asking.quiet.wait(now))
            };
            let _ = question.answer.send(reply);
        }
    }

    // ---- A picture on the clipboard

    /// Like a text clip, but bigger, so it gets more time.
    fn send_picture(&mut self, id: u64, picture: Picture) {
        let failed = |error| LinkEvent::ClipFailed { id, error };
        let Some(line) = self.lines.last() else {
            return self.event(failed(Error::Away));
        };
        // An older version only knows text, and would refuse this.
        if !self.other_can.take_pictures {
            return self.event(failed(Error::Declined));
        }
        let (connection, events) = (line.connection.clone(), self.events.clone());
        let task = tokio::spawn(async move {
            let sent = timeout(PICTURE_PATIENCE, connection.send_picture(&picture)).await;
            let _ = events.send(match sent.unwrap_or(Err(Error::NoAnswer)) {
                Ok(()) => LinkEvent::ClipSent { id },
                Err(error) => LinkEvent::ClipFailed { id, error },
            });
        });
        self.clips.retain(|task| !task.is_finished());
        self.clips.push(task.abort_handle());
    }

    /// A picture wants in. Whether there's room is decided before any of it is read.
    fn picture_offered(&mut self, arriving: picture::Arriving) {
        let has_room = self.pictures_arriving < MAX_ARRIVING && self.pictures.pause().is_none();
        if !self.can.take_pictures || !has_room {
            tokio::spawn(arriving.refuse());
            return;
        }
        self.pictures.count();
        self.pictures_arriving += 1;
        let notes = self.notes.clone();
        tokio::spawn(async move {
            let read = timeout(PICTURE_PATIENCE, arriving.read()).await;
            let _ = notes.send(Note::PictureRead(read.ok().and_then(Result::ok)));
        });
    }

    // ---- Ring my phone

    /// On the computer: asks the phone to ring.
    fn ring(&mut self) {
        // One at a time.
        if self.ringing.as_ref().is_some_and(Ringer::is_going) {
            return;
        }
        let refused = |why| {
            let wait = Duration::ZERO;
            LinkEvent::Ring(RingEvent::Refused { why, wait })
        };
        let Some(line) = self.lines.last() else {
            return self.event(refused(RingRefusal::Away));
        };
        // That also keeps a phone from asking a computer to ring: it never says that it can.
        if !self.other_can.ring {
            return self.event(refused(RingRefusal::TooOld));
        }
        let (line, connection) = (line.id, line.connection.clone());
        let events = self.events.clone();
        let (stop, stopped) = oneshot::channel();
        let has_started = Arc::<AtomicBool>::default();
        let started = has_started.clone();
        let task = tokio::spawn(async move {
            let tell = |event| {
                if event == RingEvent::Ringing {
                    started.store(true, Ordering::Relaxed);
                }
                let _ = events.send(LinkEvent::Ring(event));
            };
            ring::ring(&connection, stopped, tell).await;
        });
        self.ringing = Some(Ringer {
            line,
            task: task.abort_handle(),
            stop: Some(stop),
            has_started,
        });
    }

    /// On the phone: the computer asks for a ring.
    fn ring_asked(&mut self, line: u64, asked: ring::Asked) {
        // Only a phone ever says that it can, so a computer never rings.
        if !self.can.ring {
            tokio::spawn(asked.let_go());
            return;
        }
        if let Some(wait) = self.rings.pause() {
            tokio::spawn(asked.refuse(wait));
            return;
        }
        self.rings.count();
        // There's one at a time, and the newest counts. The one before may be left over from a
        // connection that nobody has noticed is gone. The phone just goes on ringing then.
        let was_ringing = self.rung.take().is_some();
        let id = new_id();
        let (stop, stopped) = oneshot::channel();
        let notes = self.notes.clone();
        tokio::spawn(async move {
            asked.ring(stopped, RING_LASTS).await;
            let _ = notes.send(Note::RingOver(id));
        });
        let _stop = stop;
        self.rung = Some(Rung { id, line, _stop });
        if !was_ringing {
            self.event(LinkEvent::Ring(RingEvent::Start));
        }
    }

    /// The link is over, or about to be. Nothing gets here any more to say that a ring ended.
    fn end_ring(&mut self) {
        if let Some(ringer) = self.ringing.take().filter(Ringer::is_going) {
            // That takes back its stream, which stops the phone.
            ringer.task.abort();
            let event = if ringer.has_started.load(Ordering::Relaxed) {
                RingEvent::Over { by_phone: false }
            } else {
                let (why, wait) = (RingRefusal::Away, Duration::ZERO);
                RingEvent::Refused { why, wait }
            };
            self.event(LinkEvent::Ring(event));
        }
        if self.rung.take().is_some() {
            self.event(LinkEvent::Ring(RingEvent::Stop));
        }
    }

    fn ask_event(&self, topic: Topic, event: AskEvent) {
        self.event(about(topic, event));
    }

    fn end_remote(&mut self) {
        if let Some(remote) = self.remote.take() {
            remote.running.end();
            self.event(LinkEvent::Remote(RemoteEvent::Ended));
        }
    }

    fn open_remote(&mut self) {
        if let Some(before) = self.controlling.take() {
            before.abort();
        }
        let Some(line) = self.lines.last() else {
            let why = RemoteRefusal::Away;
            return self.event(LinkEvent::Remote(RemoteEvent::Refused { why }));
        };
        let (connection, events) = (line.connection.clone(), self.events.clone());
        self.outbox.reset();
        let outbox = self.outbox.clone();
        let task = tokio::spawn(async move { outbox.run(connection, events).await });
        self.controlling = Some(task.abort_handle());
    }

    fn offered(&mut self, line: u64, mut offer: Offer) {
        let id = new_id();
        let (name, size, folder) = (offer.name.clone(), offer.size, offer.folder);
        let (answer, answered) = oneshot::channel();
        let (events, notes) = (self.events.clone(), self.notes.clone());
        let task = tokio::spawn(async move {
            let answer = tokio::select! {
                answer = answered => Ok(answer.unwrap_or(None)),
                error = offer.withdrawn() => Err(error),
            };
            let progress = report_progress(id, size, events.clone());
            let saved = match answer {
                Ok(Some(Save::In(folder))) => offer.accept(&folder, progress).await.map(Some),
                Ok(Some(Save::To(file))) => offer.accept_into(file, progress).await.map(|()| None),
                Ok(None) => {
                    let _ = offer.decline().await;
                    let _ = notes.send(Note::Over(id));
                    return;
                }
                Err(error) => Err(error),
            };
            let _ = events.send(match saved {
                Ok(path) => LinkEvent::Saved { id, path },
                Err(error) => LinkEvent::Failed { id, error },
            });
            let _ = notes.send(Note::Over(id));
        });
        let transfer = Transfer {
            line,
            task: task.abort_handle(),
            answer: Some(answer),
        };
        self.transfers.insert(id, transfer);
        self.event(LinkEvent::Offered {
            id,
            name,
            size,
            folder,
        });
    }
}

/// Puts news about a notification in line, and keeps the line short when the other device is
/// slow.
fn add_alert(line: &mut VecDeque<AlertNews>, news: AlertNews) {
    use AlertNews::{Closed, Gone, Shown};

    // What waits here about the same one is out of date, and the computer never heard of it. But
    // one that's gone and then shown again is two things: the second could still be dropped.
    line.retain(|waiting| match (waiting, &news) {
        (Shown(old), Shown(new)) => old.key != new.key,
        (Shown(Alert { key, .. }) | Gone(key), Gone(gone)) => key != gone,
        (Gone(_), Shown(_)) => true,
        // From the computer, where the other two never are. Saying it twice is saying it once.
        (Closed(old), Closed(new)) => old != new,
        (Closed(_), _) | (_, Closed(_)) => true,
    });
    let kind = std::mem::discriminant(&news);
    let is_same = |news: &AlertNews| std::mem::discriminant(news) == kind;
    // Each kind has a limit of its own, so notifications never push out the news that one is gone.
    let most = if matches!(news, Shown(_)) {
        MAX_ALERTS
    } else {
        MAX_GONE
    };
    line.push_back(news);
    if line.iter().filter(|news| is_same(news)).count() > most
        && let Some(oldest) = line.iter().position(is_same)
    {
        line.remove(oldest);
    }
}

/// What the interface hears about a question.
fn about(topic: Topic, event: AskEvent) -> LinkEvent {
    match topic {
        Topic::Alerts => LinkEvent::AlertsAsk(event),
        Topic::Remote => LinkEvent::Remote(match event {
            AskEvent::Asked => RemoteEvent::Asked,
            AskEvent::AskOver => RemoteEvent::AskOver,
            AskEvent::Answered { answer, wait } => RemoteEvent::Answered { answer, wait },
        }),
    }
}

/// Everything it takes to call the other device.
struct Dialer {
    side: Side,
    me: Fingerprint,
    other: Fingerprint,
    node: Arc<Node>,
    places: Places,
}

impl Dialer {
    /// Tries the last address, and meanwhile asks the network for a newer one.
    async fn try_once(&self) -> Option<Connection> {
        let (found, mut addresses) = unbounded_channel();
        let _asking = AskPaired::start(self.places.ask, self.me, self.other, move |address| {
            let _ = found.send(address);
        });

        let mut tried = HashSet::from([self.places.other]);
        let mut tries = JoinSet::new();
        tries.spawn(dial(self.node.clone(), self.side, self.places.other));
        let round = async {
            loop {
                tokio::select! {
                    Some(address) = addresses.recv() => {
                        if tried.len() < MAX_TRIES && tried.insert(address) {
                            tries.spawn(dial(self.node.clone(), self.side, address));
                        }
                    }
                    Some(result) = tries.join_next() => {
                        if let Ok(Ok(connection)) = result {
                            return connection;
                        }
                    }
                    // Nobody left to hear from. Wait for the end of the round.
                    else => std::future::pending().await,
                }
            }
        };
        timeout(ROUND, round).await.ok()
    }
}

async fn dial(node: Arc<Node>, side: Side, address: SocketAddr) -> Result<Connection> {
    let connection = node.connect(address).await?;
    agree(side, &connection).await?;
    Ok(connection)
}

/// Makes sure that both devices want this connection. Until then it proves little: when we call,
/// the other device can still refuse us after we think we're connected.
async fn agree(side: Side, connection: &Connection) -> Result<()> {
    let talk = async {
        match side {
            Side::Computer => {
                let (mut to, mut from) = connection.0.open_bi().await?;
                protocol::write_about(&mut to, About::Picked).await?;
                if !protocol::read_answer(&mut from).await? {
                    return Err(Error::Declined);
                }
            }
            Side::Phone => {
                let (mut to, mut from) = connection.0.accept_bi().await?;
                if protocol::read_about(&mut from).await? != About::Picked {
                    return Err(Error::BadMessage);
                }
                protocol::write_answer(&mut to, true).await?;
            }
        }
        Ok(())
    };
    timeout(ROUND, talk).await.map_err(|_| Error::NoAnswer)?
}

/// Handles everything the other device starts, until the connection ends.
async fn serve(line: u64, connection: &Connection, notes: &UnboundedSender<Note>) {
    while let Ok((mut to, mut from)) = connection.0.accept_bi().await {
        let notes = notes.clone();
        // On its own, so a slow start can't hold up the next one.
        tokio::spawn(async move {
            match protocol::read_about(&mut from).await? {
                About::File => {
                    let offer = Offer::read(to, from).await?;
                    let _ = notes.send(Note::Offered(line, offer));
                }
                About::Folder => {
                    let offer = Offer::read_folder(to, from).await?;
                    let _ = notes.send(Note::Offered(line, offer));
                }
                About::Clip => {
                    let text = clip::receive(to, from).await?;
                    let _ = notes.send(Note::Clip(text));
                }
                About::Alert => {
                    let tell = |alert| drop(notes.send(Note::Alert(alert)));
                    alert::receive(to, from, tell).await?;
                }
                About::AlertGone => {
                    let tell = |key| drop(notes.send(Note::AlertGone(key)));
                    alert::receive_gone(to, from, tell).await?;
                }
                About::Details => {
                    let tell = |details| drop(notes.send(Note::Details(details)));
                    details::receive(to, from, tell).await?;
                }
                About::Remote => {
                    let _ = notes.send(Note::RemoteAsked(line, Ask::new(to, from)));
                }
                About::RemoteAsk => {
                    let _ = notes.send(Note::Asked(line, Topic::Remote, Asker::new(to, from)));
                }
                About::AlertsAsk => {
                    let _ = notes.send(Note::Asked(line, Topic::Alerts, Asker::new(to, from)));
                }
                About::Address => {
                    // Checked here, before the hub or anyone else sees it.
                    let address = address::read(&mut from).await?;
                    let _ = notes.send(Note::AddressAsked(line, address, Asker::new(to, from)));
                }
                About::Picture => {
                    // Nothing of it is read until the hub has said that there's room.
                    let _ = notes.send(Note::PictureOffered(picture::Arriving::new(to, from)));
                }
                About::AlertClose => {
                    let tell = |key| drop(notes.send(Note::AlertClosed(key)));
                    alert::receive_close(to, from, tell).await?;
                }
                About::Ring => {
                    let _ = notes.send(Note::RingAsked(line, ring::Asked::new(to, from)));
                }
                About::Ping => protocol::write_answer(&mut to, true).await?,
                About::Picked => return Err(Error::BadMessage),
            }
            Ok(())
        });
    }
}

async fn is_there(connection: &Connection) -> bool {
    let ping = async {
        let (to, mut from) = connection.0.open_bi().await?;
        let mut to = Outgoing::new(to);
        protocol::write_about(&mut to, About::Ping).await?;
        let answer = protocol::read_answer(&mut from).await;
        to.finish().await;
        answer
    };
    matches!(timeout(PING_PATIENCE, ping).await, Ok(Ok(true)))
}

/// Not for every little piece, because nobody can look that fast.
fn report_progress(id: u64, size: u64, events: mpsc::Sender<LinkEvent>) -> impl FnMut(u64) {
    let mut last: Option<Instant> = None;
    move |bytes_done| {
        if bytes_done == size || last.is_none_or(|last| last.elapsed() >= PROGRESS_EVERY) {
            last = Some(Instant::now());
            let _ = events.send(LinkEvent::Progress {
                id,
                bytes_done,
                size,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use std::net::{Ipv6Addr, UdpSocket};
    use std::{fs, thread};

    use super::super::nearby::reply_to_paired;
    use super::super::node::tests::HERE;
    use super::super::picture::tests::{jpeg, png};
    use super::super::remote::{MediaKey, Remote, RemoteButton, RemoteKey};
    use super::*;

    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str) -> Self {
            let name = format!("syncbridge-link-{name}-{}", std::process::id());
            let path = std::env::temp_dir().join(name);
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }

        fn file(&self, name: &str, size: usize) -> PathBuf {
            let path = self.0.join(name);
            fs::write(&path, vec![7; size]).unwrap();
            path
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    /// A phone or computer that only exists in a test, on this computer.
    struct TestDevice {
        side: Side,
        folder: PathBuf,
        /// Where it waits for connections.
        address: SocketAddr,
        questions: UdpSocket,
    }

    impl TestDevice {
        fn pair(folder: &Folder) -> (Self, Self) {
            let new = |side, name: &str| Self {
                side,
                folder: folder.0.join(name),
                address: free_address(),
                questions: UdpSocket::bind(HERE).unwrap(),
            };
            (new(Side::Computer, "computer"), new(Side::Phone, "phone"))
        }

        fn identity(&self) -> Identity {
            Identity::load_or_create(&self.folder.join("identity")).unwrap()
        }

        fn inbox(&self) -> PathBuf {
            self.folder.join("inbox")
        }

        /// How many files it received, whole or not.
        fn received(&self) -> usize {
            fs::read_dir(self.inbox()).map_or(0, Iterator::count)
        }

        /// Starts a link that thinks `other` is at `address`.
        fn link(&self, other: &TestDevice, address: SocketAddr) -> Link {
            let places = Places {
                listen: self.address,
                other: address,
                ask: other.questions.local_addr().unwrap(),
            };
            let me = self.identity();
            let (mine, theirs) = (me.fingerprint(), other.identity().fingerprint());
            let questions = self.questions.try_clone().unwrap();
            Link::start_at(places, me, self.side, theirs, move |port| {
                Beacon::on(questions, reply_to_paired(mine, theirs, port))
            })
            .unwrap()
        }

        fn save(&self) -> Save {
            Save::In(self.inbox())
        }
    }

    /// A free port. Something else could take it, but that's very unlikely during a test.
    fn free_address() -> SocketAddr {
        UdpSocket::bind(HERE).unwrap().local_addr().unwrap()
    }

    fn wait_for<T>(link: &Link, mut wanted: impl FnMut(LinkEvent) -> Option<T>) -> T {
        let start = Instant::now();
        loop {
            if let Some(found) = link.events().find_map(&mut wanted) {
                return found;
            }
            assert!(start.elapsed() < Duration::from_secs(20), "waited too long");
            thread::sleep(Duration::from_millis(5));
        }
    }

    /// Nothing in these tests is a reason to forget anyone, except where it says so.
    fn here(link: &Link) {
        wait_for(link, |event| match event {
            LinkEvent::Here { .. } => Some(()),
            LinkEvent::Forgotten => panic!("forgotten by mistake"),
            _ => None,
        });
    }

    fn away(link: &Link) {
        wait_for(link, |event| match event {
            LinkEvent::Away => Some(()),
            LinkEvent::Forgotten => panic!("forgotten by mistake"),
            _ => None,
        });
    }

    fn offered(link: &Link) -> u64 {
        wait_for(link, |event| match event {
            LinkEvent::Offered { id, .. } => Some(id),
            _ => None,
        })
    }

    fn failed(link: &Link, wanted: u64) -> Error {
        wait_for(link, |event| match event {
            LinkEvent::Failed { id, error } if id == wanted => Some(error),
            _ => None,
        })
    }

    /// Sends one small file, to see if it works.
    fn try_out(from: &Link, to: &Link, receiver: &TestDevice, file: PathBuf) {
        let sent = from.send(file);
        to.accept(offered(to), receiver.save());
        wait_for(from, |event| match event {
            LinkEvent::Sent { id } => (id == sent).then_some(()),
            LinkEvent::Failed { error, .. } => panic!("{error}"),
            _ => None,
        });
    }

    #[test]
    fn files_go_both_ways_at_once() {
        const SIZE: usize = 3_000_000;
        let folder = Folder::new("both-ways");
        let (computer, phone) = TestDevice::pair(&folder);
        let links = [
            (computer.link(&phone, phone.address), &computer),
            (phone.link(&computer, computer.address), &phone),
        ];
        for (link, device) in &links {
            here(link);
            for name in ["a", "b", "c"] {
                let name = format!("{name} from {:?}", device.side);
                link.send(folder.file(&name, SIZE));
            }
        }
        // Nobody says yes until everything was offered, so all six are waiting together.
        let mut done = [(0, 0), (0, 0)];
        let offers = links
            .each_ref()
            .map(|(link, _)| [offered(link), offered(link), offered(link)]);
        for ((link, device), offers) in links.iter().zip(offers) {
            for id in offers {
                link.accept(id, device.save());
            }
        }
        let start = Instant::now();
        while done != [(3, 3), (3, 3)] {
            assert!(start.elapsed() < Duration::from_secs(20), "{done:?}");
            for ((link, _), done) in links.iter().zip(&mut done) {
                for event in link.events() {
                    match event {
                        LinkEvent::Sent { .. } => done.0 += 1,
                        LinkEvent::Saved { path, .. } => {
                            assert!(fs::read(path.unwrap()).unwrap() == vec![7; SIZE]);
                            done.1 += 1;
                        }
                        LinkEvent::Progress { .. } => {}
                        other => panic!("{other:?}"),
                    }
                }
            }
            thread::sleep(Duration::from_millis(5));
        }
    }

    #[test]
    fn copied_text_goes_both_ways() {
        let folder = Folder::new("clips");
        let (computer, phone) = TestDevice::pair(&folder);
        let at_computer = computer.link(&phone, phone.address);
        let at_phone = phone.link(&computer, computer.address);
        here(&at_computer);
        here(&at_phone);

        for (from, to, text) in [
            (&at_computer, &at_phone, "Dinner at 7"),
            (&at_phone, &at_computer, "See you at six"),
        ] {
            let sent = from.send_clip(text.into());
            let arrived = wait_for(to, |event| match event {
                LinkEvent::Clip { text } => Some(text),
                _ => None,
            });
            assert_eq!(arrived, text);
            wait_for(from, |event| match event {
                LinkEvent::ClipSent { id } => (id == sent).then_some(()),
                LinkEvent::ClipFailed { error, .. } => panic!("{error}"),
                _ => None,
            });
        }

        // Nothing is kept for later: with the phone gone, it fails right away.
        drop(at_phone);
        away(&at_computer);
        let sent = at_computer.send_clip("Too late".into());
        let error = wait_for(&at_computer, |event| match event {
            LinkEvent::ClipFailed { id, error } if id == sent => Some(error),
            _ => None,
        });
        assert!(matches!(error, Error::Away), "{error:?}");
    }

    fn notification(key: &str) -> Alert {
        Alert {
            key: key.into(),
            app: "Messages".into(),
            title: "Zoë".into(),
            text: "See you at six?".into(),
        }
    }

    #[test]
    fn notifications_come_and_go_in_order() {
        let folder = Folder::new("alerts");
        let (computer, phone) = TestDevice::pair(&folder);
        let at_phone = phone.link(&computer, computer.address);
        // Nobody is there yet, so this one is dropped and never comes.
        at_phone.send_alert(notification("too early"));
        at_phone.send_alert_gone("too early".into());
        let at_computer = computer.link(&phone, phone.address);
        here(&at_phone);
        here(&at_computer);

        // Each one is taken away right after it was sent.
        let keys: Vec<String> = (0..50).map(|number| format!("chat|{number}")).collect();
        for key in &keys {
            at_phone.send_alert(notification(key));
            at_phone.send_alert_gone(key.clone());
        }
        for expected in &keys {
            let gone = wait_for(&at_computer, |event| match event {
                // Most are gone before it was their turn, so they never come. If one does, it's
                // before the news that it's gone.
                LinkEvent::Alert { alert } => {
                    assert_eq!(&alert.key, expected);
                    None
                }
                LinkEvent::AlertGone { key } => Some(key),
                _ => None,
            });
            assert_eq!(&gone, expected);
        }
    }

    /// Plays a computer by hand, up to the point where both agreed on a connection.
    async fn computer_by_hand(
        computer: &TestDevice,
        phone: &TestDevice,
    ) -> (Node, Link, Connection) {
        let trusted = vec![phone.identity().fingerprint()];
        let node = Node::open(computer.address, &computer.identity(), trusted).unwrap();
        let link = phone.link(computer, computer.address);
        let connection = node.accept().await.unwrap();
        agree(Side::Computer, &connection).await.unwrap();
        while !link
            .events()
            .any(|event| matches!(event, LinkEvent::Here { .. }))
        {
            sleep(Duration::from_millis(5)).await;
        }
        (node, link, connection)
    }

    #[tokio::test]
    async fn news_about_a_notification_waits_for_the_one_before() {
        let folder = Folder::new("alerts-wait");
        let (computer, phone) = TestDevice::pair(&folder);
        let (_node, link, connection) = computer_by_hand(&computer, &phone).await;
        link.send_alert(notification("chat|42"));
        link.send_alert_gone("chat|42".into());

        // As long as the computer hasn't said that it has the first one, the second doesn't come.
        let (to, mut from) = connection.0.accept_bi().await.unwrap();
        assert_eq!(protocol::read_about(&mut from).await.unwrap(), About::Alert);
        let next = timeout(Duration::from_millis(300), connection.0.accept_bi()).await;
        assert!(next.is_err(), "it overtook the first one");
        alert::receive(to, from, |_| ()).await.unwrap();
        let (_to, mut from) = connection.0.accept_bi().await.unwrap();
        let about = protocol::read_about(&mut from).await.unwrap();
        assert_eq!(about, About::AlertGone);
    }

    #[tokio::test]
    async fn a_slow_computer_misses_old_notifications_but_no_goodbyes() {
        let folder = Folder::new("alerts-many");
        let (computer, phone) = TestDevice::pair(&folder);
        let (_node, link, connection) = computer_by_hand(&computer, &phone).await;
        // This one arrives, and the computer takes its time to say so.
        link.send_alert(notification("first"));
        let (to, mut from) = connection.0.accept_bi().await.unwrap();
        assert_eq!(protocol::read_about(&mut from).await.unwrap(), About::Alert);

        // Of three times too many, the oldest are dropped. All that's gone is still said once.
        const MANY: usize = 3 * MAX_ALERTS;
        for number in 0..MANY {
            link.send_alert(notification(&format!("new {number}")));
            link.send_alert_gone(format!("old {number}"));
            link.send_alert_gone(format!("old {number}"));
        }
        link.send_alert(notification("first"));
        link.send_alert_gone("first".into());
        alert::receive(to, from, |_| ()).await.unwrap();
        let (mut shown, mut gone) = (Vec::new(), Vec::new());
        while gone.last().is_none_or(|key| key != "first") {
            let (to, mut from) = connection.0.accept_bi().await.unwrap();
            match protocol::read_about(&mut from).await.unwrap() {
                About::Alert => alert::receive(to, from, |alert| shown.push(alert.key)).await,
                _ => alert::receive_gone(to, from, |key| gone.push(key)).await,
            }
            .unwrap();
        }
        // "first" was in line for a moment, and pushed one more out.
        let expected: Vec<_> = (MANY - MAX_ALERTS + 1..MANY)
            .map(|number| format!("new {number}"))
            .collect();
        assert_eq!(shown, expected);
        assert_eq!(gone.len(), MANY + 1);
    }

    #[tokio::test]
    async fn an_older_computer_refuses_what_it_does_not_know() {
        let folder = Folder::new("older-alerts");
        let (computer, phone) = TestDevice::pair(&folder);
        let (_node, link, connection) = computer_by_hand(&computer, &phone).await;
        link.send_alert_gone("chat|42".into());
        let sent = link.send_clip("Dinner at 7".into());
        for _ in 0..2 {
            let (to, mut from) = connection.0.accept_bi().await.unwrap();
            let mut about = [0];
            from.read_exact(&mut about).await.unwrap();
            // The highest number it knows is 7. For any other it drops the stream, like here.
            if about[0] <= 7 {
                assert_eq!(clip::receive(to, from).await.unwrap(), "Dinner at 7");
            }
        }
        sleep(Duration::from_millis(200)).await;
        let events: Vec<_> = link.events().collect();
        assert!(
            matches!(events[..], [LinkEvent::ClipSent { id }] if id == sent),
            "{events:?}"
        );
        assert!(connection.0.close_reason().is_none());
    }

    fn button(is_down: bool) -> RemoteInput {
        let button = RemoteButton::Left;
        RemoteInput::Button { button, is_down }
    }

    fn started(link: &Link) -> Remote {
        wait_for(link, |event| match event {
            LinkEvent::Remote(RemoteEvent::Started { remote }) => Some(remote),
            _ => None,
        })
    }

    fn opened(link: &Link) {
        wait_for(link, |event| match event {
            LinkEvent::Remote(RemoteEvent::Opened) => Some(()),
            LinkEvent::Remote(other) => panic!("{other:?}"),
            _ => None,
        });
    }

    fn refused(link: &Link) -> RemoteRefusal {
        wait_for(link, |event| match event {
            LinkEvent::Remote(RemoteEvent::Refused { why }) => Some(why),
            LinkEvent::Remote(other) => panic!("{other:?}"),
            _ => None,
        })
    }

    fn closed_by_computer(link: &Link) -> bool {
        wait_for(link, |event| match event {
            LinkEvent::Remote(RemoteEvent::Closed { by_computer }) => Some(by_computer),
            _ => None,
        })
    }

    fn ended(link: &Link) {
        wait_for(link, |event| {
            matches!(event, LinkEvent::Remote(RemoteEvent::Ended)).then_some(())
        });
    }

    #[test]
    fn the_phone_controls_the_computer_if_allowed() {
        let folder = Folder::new("remote");
        let (computer, phone) = TestDevice::pair(&folder);
        let at_phone = phone.link(&computer, computer.address);
        at_phone.open_remote();
        assert_eq!(refused(&at_phone), RemoteRefusal::Away);
        let at_computer = computer.link(&phone, phone.address);
        here(&at_phone);
        here(&at_computer);
        // Nobody allowed it yet, and after switching it off nobody does any more.
        at_phone.open_remote();
        assert_eq!(refused(&at_phone), RemoteRefusal::NotAllowed);
        at_computer.allow_remote(true);
        at_computer.allow_remote(false);
        thread::sleep(Duration::from_millis(20));
        at_phone.open_remote();
        assert_eq!(refused(&at_phone), RemoteRefusal::NotAllowed);

        at_computer.allow_remote(true);
        thread::sleep(Duration::from_millis(20));
        at_phone.remote_input(button(true));
        at_phone.open_remote();
        let remote = started(&at_computer);
        opened(&at_phone);
        // The press from before it was open isn't here.
        let key = |key, is_down| RemoteInput::Key { key, is_down };
        let inputs = [
            RemoteInput::Move { dx: 12.5, dy: -3. },
            button(true),
            RemoteInput::Move { dx: 1., dy: 0. },
            button(false),
            RemoteInput::Scroll { dx: 0., dy: 40. },
            key(RemoteKey::Next, true),
            key(RemoteKey::Next, false),
            key(RemoteKey::Back, true),
            key(RemoteKey::Back, false),
        ];
        for input in &inputs {
            at_phone.remote_input(input.clone());
        }
        // Closing right away loses nothing of what was done.
        at_phone.close_remote();
        assert_eq!(
            std::iter::from_fn(|| remote.next_soon()).collect::<Vec<_>>(),
            inputs
        );
        assert_eq!(remote.next_soon(), None);
        ended(&at_computer);
        assert!(!closed_by_computer(&at_phone));

        // The other way round there's nothing to control.
        at_phone.allow_remote(true);
        at_computer.open_remote();
        assert_eq!(refused(&at_computer), RemoteRefusal::NotAllowed);

        // A new link starts with a no again.
        drop(at_computer);
        away(&at_phone);
        let at_computer = computer.link(&phone, phone.address);
        here(&at_phone);
        here(&at_computer);
        at_phone.open_remote();
        assert_eq!(refused(&at_phone), RemoteRefusal::NotAllowed);
    }

    /// A button is held down, and then something happens. The computer always hears that it's over,
    /// and hears it soon.
    #[test]
    fn the_remote_ends_on_every_way_out() {
        type Act = fn(&mut Option<Link>, &mut Option<Link>, &mut Option<Remote>);
        let ways: [(&str, Act, Option<bool>); 7] = [
            (
                "the phone closes it",
                |_, phone, _| phone.as_ref().unwrap().close_remote(),
                Some(false),
            ),
            (
                "the phone opens it again",
                |_, phone, _| phone.as_ref().unwrap().open_remote(),
                None,
            ),
            ("the phone's app quits", |_, phone, _| *phone = None, None),
            (
                "the computer's app quits",
                |computer, _, _| *computer = None,
                Some(true),
            ),
            (
                "it's switched off",
                |computer, _, _| computer.as_ref().unwrap().allow_remote(false),
                Some(true),
            ),
            (
                "Escape",
                |computer, _, _| computer.as_ref().unwrap().end_remote(),
                Some(true),
            ),
            (
                "nobody reads any more",
                |_, _, remote| *remote = None,
                Some(true),
            ),
        ];
        for (way, act, closed) in ways {
            let folder = Folder::new("remote-ends");
            let (computer, phone) = TestDevice::pair(&folder);
            let mut at_computer = Some(computer.link(&phone, phone.address));
            let mut at_phone = Some(phone.link(&computer, computer.address));
            here(at_computer.as_ref().unwrap());
            here(at_phone.as_ref().unwrap());
            at_computer.as_ref().unwrap().allow_remote(true);
            thread::sleep(Duration::from_millis(20));
            at_phone.as_ref().unwrap().open_remote();
            let mut remote = Some(started(at_computer.as_ref().unwrap()));
            opened(at_phone.as_ref().unwrap());
            at_phone.as_ref().unwrap().remote_input(button(true));
            assert_eq!(remote.as_ref().unwrap().next_soon(), Some(button(true)));

            let start = Instant::now();
            act(&mut at_computer, &mut at_phone, &mut remote);
            if let Some(remote) = &remote {
                assert_eq!(remote.next_soon(), None, "{way}");
            }
            if let Some(at_computer) = &at_computer {
                ended(at_computer);
            }
            if let Some(by_computer) = closed {
                assert_eq!(
                    closed_by_computer(at_phone.as_ref().unwrap()),
                    by_computer,
                    "{way}"
                );
            }
            assert!(start.elapsed() < Duration::from_secs(1), "{way}");
        }
    }

    /// Both connected, and the phone controls the computer.
    fn controlled(folder: &Folder) -> (Link, Link, Remote) {
        let (computer, phone) = TestDevice::pair(folder);
        let at_computer = computer.link(&phone, phone.address);
        let at_phone = phone.link(&computer, computer.address);
        here(&at_computer);
        here(&at_phone);
        at_computer.allow_remote(true);
        thread::sleep(Duration::from_millis(20));
        at_phone.open_remote();
        let remote = started(&at_computer);
        opened(&at_phone);
        (at_computer, at_phone, remote)
    }

    /// Everything that's read until it's over, with text as it is.
    fn typed(remote: &Remote) -> Vec<String> {
        std::iter::from_fn(|| remote.next_soon())
            .map(|input| match input {
                RemoteInput::Text(text) => text.as_str().to_owned(),
                other => format!("{other:?}"),
            })
            .collect()
    }

    fn details_from_computer(at_computer: &Link, at_phone: &Link) {
        at_computer.send_details(Details::default());
        wait_for(at_phone, |event| {
            matches!(event, LinkEvent::Details { .. }).then_some(())
        });
    }

    #[test]
    fn what_is_typed_arrives_in_order() {
        let folder = Folder::new("remote-typing");
        let (at_computer, at_phone, remote) = controlled(&folder);
        // A computer that hasn't said it can type, like an older one. Nothing is sent, and that
        // doesn't end the remote either.
        details_from_computer(&at_computer, &at_phone);
        assert!(!at_phone.remote_text("too early"));
        assert!(!at_phone.remote_typing(TypingKey::Enter, 1));
        at_phone.remote_input(RemoteInput::Move { dx: 1., dy: 0. });
        assert!(matches!(remote.next_soon(), Some(RemoteInput::Move { .. })));

        at_computer.set_takes_text(true);
        details_from_computer(&at_computer, &at_phone);
        at_phone.remote_input(button(true));
        at_phone.remote_input(button(false));
        assert!(at_phone.remote_text("Zoë’s 📷"));
        assert!(at_phone.remote_typing(TypingKey::Backspace, 3));
        assert!(at_phone.remote_text("photo\n"));
        at_phone.remote_input(RemoteInput::Move { dx: 1., dy: 0. });
        assert!(at_phone.remote_text("bye"));
        at_phone.close_remote();
        assert!(!at_phone.remote_text("too late"));
        assert_eq!(
            typed(&remote),
            [
                "Button { button: Left, is_down: true }",
                "Button { button: Left, is_down: false }",
                "Zoë’s 📷",
                "Typing { key: Backspace, times: 3 }",
                "photo",
                "Typing { key: Enter, times: 1 }",
                "Move { dx: 1.0, dy: 0.0 }",
                "bye",
            ]
        );
        // It's over, and what's typed now goes nowhere, also not into the next one.
        assert!(!closed_by_computer(&at_phone));
        assert!(!at_phone.remote_text("too late"));
        at_phone.open_remote();
        let remote = started(&at_computer);
        opened(&at_phone);
        assert!(at_phone.remote_text("new"));
        at_computer.end_remote();
        assert!(typed(&remote).iter().all(|text| text == "new"));
        closed_by_computer(&at_phone);
        assert!(!at_phone.remote_text("stopped"));
    }

    #[test]
    fn a_stop_at_the_computer_holds() {
        let folder = Folder::new("remote-stop");
        let (at_computer, at_phone, remote) = controlled(&folder);
        // Also when it's over already, because the two can cross.
        for _ in 0..2 {
            at_computer.end_remote();
            assert_eq!(remote.next_soon(), None);
            for _ in 0..3 {
                at_phone.open_remote();
                let why = wait_for(&at_phone, |event| match event {
                    LinkEvent::Remote(RemoteEvent::Refused { why }) => Some(why),
                    LinkEvent::Remote(RemoteEvent::Opened) => panic!("it's back"),
                    _ => None,
                });
                assert_eq!(why, RemoteRefusal::NotAllowed);
            }
        }
        at_computer.allow_remote(true);
        thread::sleep(Duration::from_millis(20));
        at_phone.open_remote();
        started(&at_computer);
        opened(&at_phone);
    }

    #[test]
    fn a_finger_that_rests_keeps_the_button_down() {
        let folder = Folder::new("remote-rest");
        let (_at_computer, at_phone, remote) = controlled(&folder);
        at_phone.remote_input(button(true));
        assert_eq!(remote.next_soon(), Some(button(true)));
        // Longer than the computer waits for a sign of life. The finger trembles by less than one
        // step, or doesn't move at all, and the screen reports both.
        let start = Instant::now();
        let mut dx = 0.01;
        while start.elapsed() < Duration::from_millis(3500) {
            at_phone.remote_input(RemoteInput::Move { dx, dy: 0. });
            at_phone.remote_input(RemoteInput::Move { dx: 0., dy: 0. });
            dx = -dx;
            assert_eq!(remote.look(), None, "after {:?}", start.elapsed());
            thread::sleep(Duration::from_millis(8));
        }
    }

    #[test]
    fn an_app_that_froze_lets_go() {
        let folder = Folder::new("remote-frozen");
        let (_at_computer, at_phone, remote) = controlled(&folder);
        at_phone.remote_input(button(true));
        assert_eq!(remote.next_soon(), Some(button(true)));
        // As often as the app has to say it.
        for _ in 0..4 {
            thread::sleep(Duration::from_millis(500));
            at_phone.remote_still_down();
            assert_eq!(remote.look(), None);
        }
        let start = Instant::now();
        assert_eq!(remote.next_soon(), Some(button(false)));
        let took = start.elapsed();
        assert!(took > Duration::from_millis(1300), "{took:?}");
        assert!(took < Duration::from_millis(2500), "{took:?}");
        // It thaws, and the remote still works. The late "up" is no news.
        at_phone.remote_input(button(false));
        let step = RemoteInput::Move { dx: 1., dy: 0. };
        at_phone.remote_input(step);
        let next = remote.next_soon();
        assert_eq!(next, Some(RemoteInput::Move { dx: 1., dy: 0. }));
    }

    fn answered(link: &Link) -> Answer {
        wait_for(link, |event| match event {
            LinkEvent::Remote(RemoteEvent::Answered { answer, .. }) => Some(answer),
            LinkEvent::Remote(other) => panic!("{other:?}"),
            _ => None,
        })
    }

    /// Only questions, and whether they go away.
    fn asked(link: &Link) -> bool {
        wait_for(link, |event| match event {
            LinkEvent::Remote(RemoteEvent::Asked) => Some(true),
            LinkEvent::Remote(RemoteEvent::AskOver) => Some(false),
            LinkEvent::Remote(other) => panic!("{other:?}"),
            _ => None,
        })
    }

    #[test]
    fn the_phone_asks_to_control_the_computer() {
        let folder = Folder::new("remote-ask");
        let (computer, phone) = TestDevice::pair(&folder);
        let at_phone = phone.link(&computer, computer.address);
        at_phone.ask_remote();
        assert_eq!(answered(&at_phone), Answer::Away);
        let at_computer = computer.link(&phone, phone.address);
        here(&at_phone);
        here(&at_computer);

        // Impatience brings up one question, and gets one answer.
        for _ in 0..5 {
            at_phone.ask_remote();
        }
        assert!(asked(&at_computer));
        thread::sleep(Duration::from_millis(200));
        assert_eq!(at_computer.events().count() + at_phone.events().count(), 0);
        // A yes doesn't allow anything by itself: that's a step of its own.
        at_computer.answer_remote(true);
        assert_eq!(answered(&at_phone), Answer::Yes);
        at_phone.open_remote();
        assert_eq!(refused(&at_phone), RemoteRefusal::NotAllowed);

        // After a no, asking again is a no, and nobody at the computer is bothered.
        at_phone.ask_remote();
        assert!(asked(&at_computer));
        at_computer.answer_remote(false);
        assert_eq!(answered(&at_phone), Answer::No);
        for _ in 0..3 {
            at_phone.ask_remote();
            assert_eq!(answered(&at_phone), Answer::No);
        }
        // Neither is anyone when it's allowed already. An answer without a question does nothing.
        at_computer.answer_remote(false);
        at_computer.allow_remote(true);
        thread::sleep(Duration::from_millis(20));
        at_phone.ask_remote();
        assert_eq!(answered(&at_phone), Answer::Yes);
        assert_eq!(at_computer.events().count(), 0);

        // A computer can't ask a phone for this.
        at_computer.ask_remote();
        assert_eq!(answered(&at_computer), Answer::No);
        assert_eq!(at_phone.events().count(), 0);
    }

    fn alerts_ask(link: &Link) -> AskEvent {
        wait_for(link, |event| match event {
            LinkEvent::AlertsAsk(event) => Some(event),
            _ => None,
        })
    }

    #[test]
    fn the_computer_asks_for_the_phones_notifications() {
        let folder = Folder::new("alerts-ask");
        let (computer, phone) = TestDevice::pair(&folder);
        let at_computer = computer.link(&phone, phone.address);
        let answered = |answer| AskEvent::Answered {
            answer,
            wait: Duration::ZERO,
        };
        at_computer.ask_alerts();
        assert_eq!(alerts_ask(&at_computer), answered(Answer::Away));
        let at_phone = phone.link(&computer, computer.address);
        here(&at_phone);
        here(&at_computer);

        // The two questions don't know of each other: one is open on each side.
        for _ in 0..3 {
            at_computer.ask_alerts();
            at_phone.ask_remote();
        }
        assert_eq!(alerts_ask(&at_phone), AskEvent::Asked);
        assert!(asked(&at_computer));
        // An answer to the wrong one does nothing.
        at_phone.answer_remote(true);
        at_computer.answer_alerts(true);
        thread::sleep(Duration::from_millis(200));
        assert_eq!(at_computer.events().count() + at_phone.events().count(), 0);

        // A no says how long it lasts, and asking before that gets the rest of it.
        at_phone.answer_alerts(false);
        let mut last = Duration::from_secs(31);
        for _ in 0..2 {
            let AskEvent::Answered { answer, wait } = alerts_ask(&at_computer) else {
                panic!("that's no answer");
            };
            assert_eq!(answer, Answer::No);
            assert!(wait < last && wait > Duration::from_secs(25), "{wait:?}");
            last = wait;
            thread::sleep(Duration::from_millis(1100));
            at_computer.ask_alerts();
        }
        alerts_ask(&at_computer);
        assert_eq!(at_phone.events().count(), 0);

        // Once it's on, nobody has to be asked.
        at_phone.set_alerts_on(true);
        thread::sleep(Duration::from_millis(20));
        at_computer.ask_alerts();
        assert_eq!(alerts_ask(&at_computer), answered(Answer::Yes));
        // A phone can't ask a computer for its notifications.
        at_phone.ask_alerts();
        assert_eq!(alerts_ask(&at_phone), answered(Answer::No));

        // The question about the remote is still there, until the phone is gone.
        drop(at_phone);
        assert!(!asked(&at_computer));
    }

    #[test]
    fn each_side_knows_what_is_allowed_on_the_other() {
        let folder = Folder::new("standing");
        let (computer, phone) = TestDevice::pair(&folder);
        let at_computer = computer.link(&phone, phone.address);
        let at_phone = phone.link(&computer, computer.address);
        // Said before the other one is here, like an app that starts.
        at_phone.set_alerts_on(false);
        here(&at_phone);
        here(&at_computer);
        let next = |link: &Link| {
            wait_for(link, |event| match event {
                LinkEvent::Details { details } => Some(details),
                _ => None,
            })
        };
        let about = |os: &str| Details {
            os: Some(os.into()),
            battery: Some((82, false)),
            ..Details::default()
        };

        // Nothing goes out before there's something to say about the device itself.
        at_phone.set_alerts_on(true);
        at_phone.set_alerts_on(false);
        at_computer.allow_remote(false);
        thread::sleep(Duration::from_millis(100));
        assert_eq!(at_computer.events().count() + at_phone.events().count(), 0);
        at_phone.send_details(about("Android 16"));
        at_computer.send_details(about("macOS 27.3"));
        let mut from_phone = about("Android 16");
        from_phone.alerts_on = Some(false);
        let mut from_computer = about("macOS 27.3");
        from_computer.allows_remote = Some(false);
        from_computer.takes_text = Some(false);
        assert_eq!(next(&at_computer), from_phone);
        assert_eq!(next(&at_phone), from_computer);

        // A change is told right away, along with everything else.
        at_phone.set_alerts_on(true);
        from_phone.alerts_on = Some(true);
        assert_eq!(next(&at_computer), from_phone);
        at_computer.allow_remote(true);
        from_computer.allows_remote = Some(true);
        assert_eq!(next(&at_phone), from_computer);
        at_computer.set_takes_text(true);
        from_computer.takes_text = Some(true);
        assert_eq!(next(&at_phone), from_computer);
        // Stopping the remote is a change too.
        at_computer.end_remote();
        from_computer.allows_remote = Some(false);
        assert_eq!(next(&at_phone), from_computer);

        // The same again is no news. And after many changes, the last one is what counts.
        at_phone.set_alerts_on(true);
        thread::sleep(Duration::from_millis(100));
        assert_eq!(at_computer.events().count(), 0);
        for number in 0..100 {
            at_phone.set_alerts_on(number % 2 == 1);
        }
        thread::sleep(Duration::from_millis(300));
        let heard: Vec<_> = at_computer.events().collect();
        assert!(
            matches!(heard.last(), Some(LinkEvent::Details { details }) if details.alerts_on == Some(true)),
            "{heard:?}"
        );
    }

    #[test]
    fn questions_are_over_before_a_device_is_forgotten() {
        let folder = Folder::new("ask-forgotten");
        // It depends on timing, so this needs a few tries, from both sides.
        for round in 0..12 {
            let (computer, phone) = TestDevice::pair(&folder);
            let at_computer = computer.link(&phone, phone.address);
            let at_phone = phone.link(&computer, computer.address);
            here(&at_phone);
            here(&at_computer);
            at_computer.ask_alerts();
            assert_eq!(alerts_ask(&at_phone), AskEvent::Asked);
            at_phone.ask_remote();
            assert!(asked(&at_computer));
            let (leaves, stays) = if round % 2 == 0 {
                (at_computer, at_phone)
            } else {
                (at_phone, at_computer)
            };
            leaves.disconnect();

            let mut news = Vec::new();
            wait_for(&stays, |event| {
                news.push(format!("{event:?}"));
                matches!(event, LinkEvent::Forgotten).then_some(())
            });
            // The question that's on the screen here, and the one that was sent from here.
            for expected in ["AskOver", "answer: Away"] {
                let times = news.iter().filter(|news| news.contains(expected)).count();
                assert_eq!(times, 1, "round {round}, {expected}: {news:?}");
            }
            assert_eq!(news.len(), 4, "{news:?}");
        }
    }

    #[tokio::test]
    async fn a_question_keeps_its_connection() {
        let folder = Folder::new("ask-spare");
        let (computer, phone) = TestDevice::pair(&folder);
        // Both questions are open on the computer's call when the phone's call takes its place.
        let (node, link, computers_call) = phone_by_hand(&computer, &phone).await;
        link.ask_alerts();
        let (mut to_asker, mut from_asker) = computers_call.0.accept_bi().await.unwrap();
        let about = protocol::read_about(&mut from_asker).await.unwrap();
        assert_eq!(about, About::AlertsAsk);
        let (mut to, mut from) = computers_call.0.open_bi().await.unwrap();
        protocol::write_about(&mut to, About::RemoteAsk)
            .await
            .unwrap();
        let phones_call = node.connect(computer.address).await.unwrap();
        agree(Side::Phone, &phones_call).await.unwrap();

        // Long after a spare connection would have been closed, both answers still get through. One
        // question is enough to keep it, so the phone's is answered first.
        sleep(SPARE_LASTS + Duration::from_millis(700)).await;
        link.answer_remote(true);
        assert!(protocol::read_answer(&mut from).await.unwrap());
        sleep(SPARE_LASTS).await;
        assert!(computers_call.0.close_reason().is_none());
        to_asker.write_all(&[1]).await.unwrap();
        to_asker.finish().unwrap();
        let start = Instant::now();
        let answer = loop {
            let heard = link.events().find_map(|event| match event {
                LinkEvent::AlertsAsk(AskEvent::Answered { answer, .. }) => Some(answer),
                _ => None,
            });
            if let Some(answer) = heard {
                break answer;
            }
            assert!(start.elapsed() < Duration::from_secs(5), "waited too long");
            sleep(Duration::from_millis(5)).await;
        };
        assert_eq!(answer, Answer::Yes);
        // Then it's a spare one like any other.
        timeout(SPARE_LASTS * 3, computers_call.closed())
            .await
            .expect("the extra connection stayed");
        assert!(phones_call.0.close_reason().is_none());
    }

    #[test]
    fn the_question_goes_away_with_the_connection() {
        let folder = Folder::new("remote-ask-lost");
        let (computer, phone) = TestDevice::pair(&folder);
        let at_computer = computer.link(&phone, phone.address);
        let at_phone = phone.link(&computer, computer.address);
        here(&at_phone);
        here(&at_computer);
        at_phone.ask_remote();
        assert!(asked(&at_computer));
        drop(at_phone);
        assert!(!asked(&at_computer));

        // The same the other way round: the phone doesn't wait for a computer that's gone.
        let at_phone = phone.link(&computer, computer.address);
        here(&at_phone);
        at_phone.ask_remote();
        assert!(asked(&at_computer));
        at_computer.ask_alerts();
        assert_eq!(alerts_ask(&at_phone), AskEvent::Asked);
        drop(at_computer);
        // Both hear it: the one who asked, and the one who was asked.
        let (mut answer, mut is_over) = (None, false);
        wait_for(&at_phone, |event| {
            match event {
                LinkEvent::Remote(RemoteEvent::Answered { answer: heard, .. }) => {
                    answer = Some(heard);
                }
                LinkEvent::AlertsAsk(event) => is_over = event == AskEvent::AskOver,
                _ => {}
            }
            (answer.is_some() && is_over).then_some(())
        });
        assert_eq!(answer, Some(Answer::Away));
    }

    #[tokio::test]
    async fn a_phone_cannot_flood_the_computer_with_questions() {
        let folder = Folder::new("remote-ask-flood");
        let (computer, phone) = TestDevice::pair(&folder);
        let (_node, link, connection) = phone_by_hand(&computer, &phone).await;
        let ask = async || {
            let (mut to, from) = connection.0.open_bi().await.unwrap();
            protocol::write_about(&mut to, About::RemoteAsk)
                .await
                .unwrap();
            (to, from)
        };
        // Many at once are one question. The newest gets the answer, and the others hear nothing.
        let mut open = Vec::new();
        for _ in 0..20 {
            open.push(ask().await);
            sleep(Duration::from_millis(5)).await;
        }
        let events: Vec<_> = link.events().collect();
        assert!(
            matches!(events[..], [LinkEvent::Remote(RemoteEvent::Asked)]),
            "{events:?}"
        );
        link.answer_remote(true);
        let (_to, mut newest) = open.pop().unwrap();
        assert!(protocol::read_answer(&mut newest).await.unwrap());
        for (_to, mut from) in open {
            assert!(protocol::read_answer(&mut from).await.is_err());
        }

        // Asking and taking it back, again and again.
        for _ in 0..30 {
            let (mut to, _from) = ask().await;
            sleep(Duration::from_millis(5)).await;
            let _ = to.reset(0u32.into());
            sleep(Duration::from_millis(5)).await;
        }
        let is_question =
            |event: &LinkEvent| matches!(event, LinkEvent::Remote(RemoteEvent::Asked));
        let questions = link.events().filter(is_question).count();
        assert!((1..=5).contains(&questions), "{questions}");
    }

    /// Opens a stream by hand and says what it's about, like a phone that asks for the remote.
    async fn ask_by_hand(connection: &Connection) -> (quinn::SendStream, quinn::RecvStream) {
        let (mut to, mut from) = connection.0.open_bi().await.unwrap();
        protocol::write_about(&mut to, About::Remote).await.unwrap();
        assert!(protocol::read_answer(&mut from).await.unwrap());
        (to, from)
    }

    #[tokio::test]
    async fn a_phone_gone_wrong_is_cut_off() {
        let folder = Folder::new("remote-wrong");
        let (computer, phone) = TestDevice::pair(&folder);
        let (_node, link, connection) = phone_by_hand(&computer, &phone).await;
        link.allow_remote(true);
        sleep(Duration::from_millis(20)).await;
        let next_remote = async || {
            let start = Instant::now();
            loop {
                let mut events = link.events();
                if let Some(remote) = events.find_map(|event| match event {
                    LinkEvent::Remote(RemoteEvent::Started { remote }) => Some(remote),
                    _ => None,
                }) {
                    return remote;
                }
                assert!(start.elapsed() < Duration::from_secs(5));
                sleep(Duration::from_millis(5)).await;
            }
        };
        let press = [[3, 0, 0, 0, 1], [3, 0, 0, 0, 0]].concat();
        // Something that isn't a frame, half a frame, a letter, far too many movements, far too
        // many clicks, and silence with a button held down.
        let wrongs = [
            vec![9; 5],
            vec![1, 0, 0],
            vec![4, 0, 65, 0, 1],
            [1, 0, 16, 0, 0].repeat(20_000),
            press.repeat(200),
            vec![3, 0, 0, 0, 1],
        ];
        for (number, wrong) in wrongs.into_iter().enumerate() {
            let (mut to, mut from) = ask_by_hand(&connection).await;
            let remote = next_remote().await;
            // It can be cut off before it has said everything.
            let _ = to.write_all(&wrong).await;
            // Half a frame only shows when it ends.
            if number == 1 {
                to.finish().unwrap();
            }
            let reading = tokio::task::spawn_blocking(move || {
                std::iter::from_fn(|| remote.next_soon()).count()
            });
            let heard = timeout(Duration::from_secs(5), reading).await;
            assert!(heard.is_ok(), "{number} is still going on");
            // The phone hears it, and the connection is still fine.
            assert!(from.read_exact(&mut [0]).await.is_err(), "{number}");
        }
        assert!(connection.0.close_reason().is_none());

        // The second one takes the place of the first.
        let (_to, mut from) = ask_by_hand(&connection).await;
        let first = next_remote().await;
        let (mut to, _from) = ask_by_hand(&connection).await;
        let second = next_remote().await;
        assert!(from.read_exact(&mut [0]).await.is_err());
        to.write_all(&press).await.unwrap();
        let reading = tokio::task::spawn_blocking(move || (first.next_soon(), second.next_soon()));
        assert_eq!(reading.await.unwrap(), (None, Some(button(true))));

        // Starting it all the time is refused after a while, so the interface isn't kept busy.
        let mut refusals = 0;
        for _ in 0..=2 * MAX_REMOTES {
            let (mut to, mut from) = connection.0.open_bi().await.unwrap();
            protocol::write_about(&mut to, About::Remote).await.unwrap();
            refusals += usize::from(!protocol::read_answer(&mut from).await.unwrap());
        }
        assert!(refusals > 0);
    }

    /// The version before this one knows the remote and its question, and nothing about waiting or
    /// notifications.
    #[tokio::test]
    async fn the_version_before_gets_along() {
        let folder = Folder::new("ask-older");
        let answer = async |link: Link, ask: fn(&Link)| {
            let heard = tokio::task::spawn_blocking(move || {
                ask(&link);
                let answer = wait_for(&link, |event| match event {
                    LinkEvent::Remote(RemoteEvent::Answered { answer, wait })
                    | LinkEvent::AlertsAsk(AskEvent::Answered { answer, wait }) => {
                        Some((answer, wait))
                    }
                    _ => None,
                });
                (answer, link)
            });
            heard.await.unwrap()
        };

        // Its computer says no with a single byte.
        let (computer, phone) = TestDevice::pair(&folder);
        let (_node, link, connection) = computer_by_hand(&computer, &phone).await;
        let old_computer = async {
            let (mut to, mut from) = connection.0.accept_bi().await.unwrap();
            let mut about = [0];
            from.read_exact(&mut about).await.unwrap();
            assert_eq!(about, [10]);
            to.write_all(&[0]).await.unwrap();
            to.finish().unwrap();
            let _ = to.stopped().await;
        };
        let ((heard, _link), ()) = tokio::join!(answer(link, Link::ask_remote), old_computer);
        assert_eq!(heard, (Answer::No, Duration::from_secs(30)));

        // Its phone doesn't know the question about notifications.
        let (computer, phone) = TestDevice::pair(&folder);
        let (_node, link, connection) = phone_by_hand(&computer, &phone).await;
        let old_phone = async {
            let (to, mut from) = connection.0.accept_bi().await.unwrap();
            let mut about = [0];
            from.read_exact(&mut about).await.unwrap();
            assert_eq!(about, [11]);
            drop((to, from));
        };
        let ((heard, link), ()) = tokio::join!(answer(link, Link::ask_alerts), old_phone);
        assert_eq!(heard, (Answer::TooOld, Duration::ZERO));

        // And it reads one byte of an answer, and lets go of the rest.
        let (mut to, mut from) = connection.0.open_bi().await.unwrap();
        to.write_all(&[10]).await.unwrap();
        let start = Instant::now();
        while !link
            .events()
            .any(|event| matches!(event, LinkEvent::Remote(RemoteEvent::Asked)))
        {
            assert!(start.elapsed() < Duration::from_secs(5), "waited too long");
            sleep(Duration::from_millis(5)).await;
        }
        link.answer_remote(false);
        assert!(!protocol::read_answer(&mut from).await.unwrap());
        drop((to, from));
        assert!(connection.0.close_reason().is_none());
    }

    /// Text from a phone that doesn't keep to the rules. Each of these ends the remote, and nothing
    /// of it is typed. What came before still is.
    #[tokio::test]
    async fn broken_text_ends_the_remote() {
        let folder = Folder::new("remote-broken-text");
        let (computer, phone) = TestDevice::pair(&folder);
        let (_node, link, connection) = phone_by_hand(&computer, &phone).await;
        link.allow_remote(true);
        sleep(Duration::from_millis(20)).await;
        let text = |length: u16, text: &[u8]| {
            let [a, b] = length.to_be_bytes();
            [&[5, a, b, 0, 0], text].concat()
        };
        // A computer that can't type throws good text away, and goes on with what comes after it.
        let (mut to, _from) = ask_by_hand(&connection).await;
        to.write_all(&text(2, b"no")).await.unwrap();
        to.write_all(&[6, 0, 0, 0, 1, 1, 0, 16, 0, 0])
            .await
            .unwrap();
        let read = tokio::task::spawn_blocking(move || (started(&link).next_soon(), link));
        let (first, link) = read.await.unwrap();
        assert_eq!(first, Some(RemoteInput::Move { dx: 1., dy: 0. }));

        link.set_takes_text(true);
        sleep(Duration::from_millis(20)).await;
        let mut link = link;
        for (number, broken) in [
            // Longer than a piece may be, and as long as it can say.
            text(257, &[b'x'; 257]),
            text(u16::MAX, b"x"),
            text(0, b""),
            // Not UTF-8, cut in the middle of a letter, and a key in disguise.
            text(3, &[0xff, 0xfe, b'x']),
            text(1, &"é".as_bytes()[..1]),
            text(1, &[3]),
            // More than anyone types in a second.
            text(256, &[b'x'; 256]).repeat(100),
        ]
        .into_iter()
        .enumerate()
        {
            let (mut to, mut from) = ask_by_hand(&connection).await;
            to.write_all(&text(2, b"ok")).await.unwrap();
            let read = tokio::task::spawn_blocking(move || {
                let remote = started(&link);
                let first = match remote.next_soon() {
                    Some(RemoteInput::Text(text)) => text.as_str().to_owned(),
                    other => panic!("{other:?}"),
                };
                (first, remote, link)
            });
            let (first, remote, back) = read.await.unwrap();
            link = back;
            assert_eq!(first, "ok");
            let _ = to.write_all(&broken).await;
            let rest = tokio::task::spawn_blocking(move || typed(&remote));
            let rest = rest.await.unwrap();
            assert!(
                rest.is_empty() || number == 6 && rest.concat().len() <= 16 * 1024,
                "{number}"
            );
            assert!(from.read_exact(&mut [0]).await.is_err(), "{number}");
        }
        assert!(connection.0.close_reason().is_none());
    }

    #[tokio::test]
    async fn an_older_computer_does_not_know_the_remote() {
        let folder = Folder::new("remote-older");
        let (computer, phone) = TestDevice::pair(&folder);
        let (_node, link, connection) = computer_by_hand(&computer, &phone).await;
        link.open_remote();
        let (to, mut from) = connection.0.accept_bi().await.unwrap();
        let mut about = [0];
        from.read_exact(&mut about).await.unwrap();
        assert_eq!(about, [9]);
        // What it does with a number it doesn't know.
        drop((to, from));
        let why = tokio::task::spawn_blocking(move || (refused(&link), link));
        let (why, link) = why.await.unwrap();
        assert_eq!(why, RemoteRefusal::TooOld);
        link.ask_remote();
        let (to, mut from) = connection.0.accept_bi().await.unwrap();
        from.read_exact(&mut about).await.unwrap();
        assert_eq!(about, [10]);
        drop((to, from));
        let answer = tokio::task::spawn_blocking(move || (answered(&link), link));
        assert_eq!(answer.await.unwrap().0, Answer::TooOld);
        assert!(connection.0.close_reason().is_none());
    }

    #[test]
    fn movements_arrive_while_a_file_is_moving() {
        let folder = Folder::new("remote-busy");
        let (computer, phone) = TestDevice::pair(&folder);
        let at_computer = computer.link(&phone, phone.address);
        let at_phone = phone.link(&computer, computer.address);
        here(&at_computer);
        here(&at_phone);
        at_computer.allow_remote(true);
        thread::sleep(Duration::from_millis(20));
        at_phone.open_remote();
        let remote = started(&at_computer);
        opened(&at_phone);

        let big = folder.0.join("big");
        fs::File::create(&big).unwrap().set_len(1 << 40).unwrap();
        at_phone.send(big);
        let offer = offered(&at_computer);
        at_computer.accept(offer, computer.save());
        wait_for(&at_computer, |event| {
            matches!(event, LinkEvent::Progress { .. }).then_some(())
        });
        let mut took: Vec<_> = (0..40)
            .map(|_| {
                thread::sleep(Duration::from_millis(8));
                let start = Instant::now();
                at_phone.remote_input(RemoteInput::Move { dx: 1., dy: 0. });
                assert_eq!(
                    remote.next_soon(),
                    Some(RemoteInput::Move { dx: 1., dy: 0. })
                );
                start.elapsed()
            })
            .collect();
        took.sort();
        println!("half within {:?}, all within {:?}", took[20], took[39]);
        assert!(took[20] < Duration::from_millis(50), "{took:?}");
    }

    #[test]
    fn a_folder_arrives_as_a_folder() {
        let folder = Folder::new("a-folder");
        let (computer, phone) = TestDevice::pair(&folder);
        let at_computer = computer.link(&phone, phone.address);
        let at_phone = phone.link(&computer, computer.address);
        here(&at_computer);
        here(&at_phone);
        let album = folder.0.join("Album");
        fs::create_dir_all(album.join("Day 1")).unwrap();
        fs::write(album.join("cover.jpg"), vec![7; 200_000]).unwrap();
        fs::write(album.join("Day 1/first.jpg"), vec![8; 300_000]).unwrap();

        // The same call as for a file. The phone hears about one thing, not two.
        let sent = at_computer.send(album);
        let (id, name, size, files) = wait_for(&at_phone, |event| match event {
            LinkEvent::Offered {
                id,
                name,
                size,
                folder,
            } => Some((id, name, size, folder)),
            _ => None,
        });
        assert_eq!((&*name, size, files), ("Album", 500_000, Some(2)));
        at_phone.accept(id, phone.save());
        let saved = wait_for(&at_phone, |event| match event {
            LinkEvent::Saved { path, .. } => path,
            LinkEvent::Failed { error, .. } => panic!("{error}"),
            _ => None,
        });
        assert_eq!(saved.file_name().unwrap(), "Album");
        assert!(fs::read(saved.join("Day 1/first.jpg")).unwrap() == vec![8; 300_000]);
        wait_for(&at_computer, |event| match event {
            LinkEvent::Sent { id } => (id == sent).then_some(()),
            LinkEvent::Failed { error, .. } => panic!("{error}"),
            _ => None,
        });

        // A folder with nothing to send fails here, before the phone is asked anything.
        let nothing = folder.0.join("Nothing");
        fs::create_dir_all(nothing.join("Still nothing")).unwrap();
        let sent = at_computer.send(nothing);
        assert!(matches!(failed(&at_computer, sent), Error::Io(_)));
    }

    #[test]
    fn saying_no_and_stopping_halfway() {
        let folder = Folder::new("stopping");
        let (computer, phone) = TestDevice::pair(&folder);
        let at_computer = computer.link(&phone, phone.address);
        let at_phone = phone.link(&computer, computer.address);
        here(&at_computer);
        here(&at_phone);
        let small = folder.file("small", 10);
        let big = folder.0.join("big");
        fs::File::create(&big).unwrap().set_len(1 << 40).unwrap();

        // The receiver says no.
        let sent = at_phone.send(small.clone());
        at_computer.decline(offered(&at_computer));
        assert!(matches!(failed(&at_phone, sent), Error::Declined));

        // The sender changes its mind before there's an answer.
        let sent = at_phone.send(small.clone());
        let offer = offered(&at_computer);
        at_phone.cancel(sent);
        assert!(matches!(failed(&at_computer, offer), Error::Cancelled));

        // Either side stops halfway.
        for receiver_stops in [true, false] {
            let sent = at_phone.send(big.clone());
            let offer = offered(&at_computer);
            at_computer.accept(offer, computer.save());
            wait_for(&at_computer, |event| {
                matches!(event, LinkEvent::Progress { .. }).then_some(())
            });
            let error = if receiver_stops {
                at_computer.cancel(offer);
                failed(&at_phone, sent)
            } else {
                at_phone.cancel(sent);
                failed(&at_computer, offer)
            };
            assert!(matches!(error, Error::Cancelled), "{error:?}");
        }

        // A file that isn't there.
        let sent = at_phone.send(folder.0.join("missing"));
        assert!(matches!(failed(&at_phone, sent), Error::Io(_)));

        // The connection survived all of that, and no half files are left.
        try_out(&at_phone, &at_computer, &computer, small);
        assert_eq!(computer.received(), 1);
    }

    #[test]
    fn files_that_are_already_open() {
        let folder = Folder::new("open");
        let (computer, phone) = TestDevice::pair(&folder);
        let at_computer = computer.link(&phone, phone.address);
        let at_phone = phone.link(&computer, computer.address);
        here(&at_phone);

        let file = fs::File::open(folder.file("source", 100_000)).unwrap();
        at_phone.send_open(FileToSend::new(file, "Photo.jpg".into(), 100_000));
        let (id, name) = wait_for(&at_computer, |event| match event {
            LinkEvent::Offered { id, name, .. } => Some((id, name)),
            _ => None,
        });
        assert_eq!(name, "Photo.jpg");
        let target = folder.0.join("target");
        at_computer.accept(id, Save::To(fs::File::create(&target).unwrap()));
        let path = wait_for(&at_computer, |event| match event {
            LinkEvent::Saved { path, .. } => Some(path),
            _ => None,
        });
        assert_eq!(path, None);
        assert_eq!(fs::read(target).unwrap(), vec![7; 100_000]);
    }

    #[test]
    fn reconnects_after_the_other_device_left() {
        let folder = Folder::new("left");
        let (computer, phone) = TestDevice::pair(&folder);
        let at_computer = computer.link(&phone, phone.address);
        let at_phone = phone.link(&computer, computer.address);
        here(&at_computer);
        here(&at_phone);

        // It leaves in the middle of a file.
        let sent = at_computer.send(folder.file("lost", 10));
        offered(&at_phone);
        drop(at_phone);
        assert!(matches!(
            failed(&at_computer, sent),
            Error::Connection(_) | Error::Cancelled
        ));
        away(&at_computer);

        let at_phone = phone.link(&computer, computer.address);
        here(&at_computer);
        here(&at_phone);
        try_out(&at_computer, &at_phone, &phone, folder.file("found", 10));
        assert_eq!(phone.received(), 1);
    }

    #[test]
    fn disconnecting_tells_the_other_device() {
        let folder = Folder::new("disconnecting");
        for computer_disconnects in [true, false] {
            let (computer, phone) = TestDevice::pair(&folder);
            let at_computer = computer.link(&phone, phone.address);
            let at_phone = phone.link(&computer, computer.address);
            here(&at_computer);
            here(&at_phone);
            let (leaves, stays, who_left, who_stays) = if computer_disconnects {
                (at_computer, at_phone, &computer, &phone)
            } else {
                (at_phone, at_computer, &phone, &computer)
            };

            leaves.disconnect();
            let mut events = Vec::new();
            let start = Instant::now();
            while !matches!(events.last(), Some(LinkEvent::Forgotten)) {
                assert!(start.elapsed() < Duration::from_secs(5), "{events:?}");
                events.extend(stays.events());
                thread::sleep(Duration::from_millis(5));
            }
            assert!(
                matches!(events[..], [LinkEvent::Away, LinkEvent::Forgotten]),
                "{events:?}"
            );

            // It stopped calling, and isn't listening either, even if the other one is back.
            stays.wake();
            let back = who_left.link(who_stays, who_stays.address);
            thread::sleep(FIRST_PAUSE + Duration::from_millis(500));
            assert_eq!(back.events().count() + stays.events().count(), 0);
        }
    }

    /// A file that fills the connection must not keep the other device from hearing the goodbye.
    #[test]
    fn disconnecting_is_heard_while_files_move() {
        let folder = Folder::new("disconnect-busy");
        let big = folder.0.join("big");
        fs::File::create(&big).unwrap().set_len(1 << 40).unwrap();
        let is_heard = |leaver_sends: bool, leaver_receives: bool| {
            let pair = Folder::new(&format!("busy-{}", new_id()));
            let (computer, phone) = TestDevice::pair(&pair);
            let at_computer = computer.link(&phone, phone.address);
            let at_phone = phone.link(&computer, computer.address);
            here(&at_computer);
            here(&at_phone);
            let start = |from: &Link, to: &Link, receiver: &TestDevice| {
                from.send(big.clone());
                let id = offered(to);
                to.accept(id, receiver.save());
                wait_for(to, |event| match event {
                    LinkEvent::Progress { id: moving, .. } => (moving == id).then_some(()),
                    _ => None,
                });
            };
            if leaver_sends {
                start(&at_phone, &at_computer, &computer);
            }
            if leaver_receives {
                start(&at_computer, &at_phone, &phone);
            }
            thread::sleep(Duration::from_millis(50));
            let start = Instant::now();
            at_phone.disconnect();
            // As long as before, and a little more because the computer is busy.
            assert!(start.elapsed() < Duration::from_millis(800));
            while start.elapsed() < Duration::from_secs(3) {
                if at_computer
                    .events()
                    .any(|event| matches!(event, LinkEvent::Forgotten))
                {
                    return true;
                }
                thread::sleep(Duration::from_millis(5));
            }
            false
        };
        for (sends, receives) in [(true, false), (false, true), (true, true)] {
            let heard = thread::scope(|scope| {
                let threads = [(); 4]
                    .map(|()| scope.spawn(|| (0..5).filter(|_| is_heard(sends, receives)).count()));
                threads
                    .map(|thread| thread.join().unwrap())
                    .iter()
                    .sum::<usize>()
            });
            assert_eq!(heard, 20, "sends: {sends}, receives: {receives}");
        }
    }

    #[test]
    fn quitting_and_coming_back_forgets_nobody() {
        let folder = Folder::new("quitting");
        let (computer, phone) = TestDevice::pair(&folder);
        let mut at_computer = computer.link(&phone, phone.address);
        let mut at_phone = phone.link(&computer, computer.address);
        for phone_restarts in [true, false, true] {
            here(&at_computer);
            here(&at_phone);
            // Both of these panic if anyone feels forgotten.
            if phone_restarts {
                drop(at_phone);
                away(&at_computer);
                at_phone = phone.link(&computer, computer.address);
            } else {
                drop(at_computer);
                away(&at_phone);
                at_computer = computer.link(&phone, phone.address);
            }
        }
        here(&at_computer);
        here(&at_phone);
    }

    #[test]
    fn both_disconnecting_at_once_is_fine() {
        let folder = Folder::new("both-disconnect");
        for _ in 0..5 {
            let (computer, phone) = TestDevice::pair(&folder);
            let at_computer = computer.link(&phone, phone.address);
            let at_phone = phone.link(&computer, computer.address);
            here(&at_computer);
            here(&at_phone);
            let start = Instant::now();
            let other = thread::spawn(move || at_phone.disconnect());
            at_computer.disconnect();
            other.join().unwrap();
            assert!(start.elapsed() < Duration::from_secs(2));
        }
        // Nobody there to tell.
        let (computer, phone) = TestDevice::pair(&folder);
        computer.link(&phone, phone.address).disconnect();
    }

    /// Plays a phone by hand, up to the point where both agreed on a connection.
    async fn phone_by_hand(computer: &TestDevice, phone: &TestDevice) -> (Node, Link, Connection) {
        let trusted = vec![computer.identity().fingerprint()];
        let node = Node::open(phone.address, &phone.identity(), trusted).unwrap();
        let link = computer.link(phone, phone.address);
        let connection = node.accept().await.unwrap();
        agree(Side::Phone, &connection).await.unwrap();
        let start = Instant::now();
        while !link
            .events()
            .any(|event| matches!(event, LinkEvent::Here { .. }))
        {
            assert!(start.elapsed() < Duration::from_secs(5), "waited too long");
            sleep(Duration::from_millis(5)).await;
        }
        (node, link, connection)
    }

    #[tokio::test]
    async fn an_older_version_only_says_goodbye() {
        let folder = Folder::new("older-goodbye");
        let (computer, phone) = TestDevice::pair(&folder);
        let (node, link, connection) = phone_by_hand(&computer, &phone).await;

        // It closes like it always did. The link calls again, so it hasn't given up.
        connection.0.close(0u32.into(), b"closed");
        let again = timeout(Duration::from_secs(5), node.accept()).await;
        let again = again.expect("nobody called").unwrap();
        // This one says it forgot us before there was a yes. That's no reason to believe it.
        again.0.close(1u32.into(), b"closed");
        let again = timeout(Duration::from_secs(10), node.accept()).await;
        let again = again.expect("nobody called").unwrap();
        agree(Side::Phone, &again).await.unwrap();
        sleep(Duration::from_millis(200)).await;
        let events: Vec<_> = link.events().collect();
        assert!(
            matches!(events[..], [LinkEvent::Away, LinkEvent::Here { .. }]),
            "{events:?}"
        );

        // The other way round, it hears an ordinary goodbye and doesn't look at the number.
        let disconnecting = thread::spawn(move || link.disconnect());
        let heard = Error::from(again.0.closed().await);
        assert!(
            matches!(&heard, Error::Connection(why) if why == "the other device left"),
            "{heard:?}"
        );
        assert!(again.was_forgotten());
        disconnecting.join().unwrap();
    }

    /// Passes everything on between two addresses, until it's cut. Nobody is told about that.
    struct Relay {
        /// Leads to the computer.
        address: SocketAddr,
        is_cut: Arc<AtomicBool>,
        stop: Arc<AtomicBool>,
    }

    impl Relay {
        fn start(phone: SocketAddr, computer: SocketAddr) -> Self {
            let sockets = [(); 2].map(|()| {
                let socket = UdpSocket::bind(HERE).unwrap();
                socket
                    .set_read_timeout(Some(Duration::from_millis(50)))
                    .unwrap();
                socket
            });
            let relay = Self {
                address: sockets[0].local_addr().unwrap(),
                is_cut: Arc::default(),
                stop: Arc::default(),
            };
            for (from, to, target) in [(0, 1, computer), (1, 0, phone)] {
                let (from, to) = (&sockets[from], &sockets[to]);
                let (from, to) = (from.try_clone().unwrap(), to.try_clone().unwrap());
                let (is_cut, stop) = (relay.is_cut.clone(), relay.stop.clone());
                thread::spawn(move || {
                    let mut buffer = [0; 65536];
                    while !stop.load(Ordering::Relaxed) {
                        if let Ok((length, _)) = from.recv_from(&mut buffer)
                            && !is_cut.load(Ordering::Relaxed)
                        {
                            let _ = to.send_to(&buffer[..length], target);
                        }
                    }
                });
            }
            relay
        }
    }

    impl Drop for Relay {
        fn drop(&mut self) {
            self.stop.store(true, Ordering::Relaxed);
        }
    }

    #[test]
    fn notices_a_silent_network_and_recovers() {
        let folder = Folder::new("silent");
        let (computer, phone) = TestDevice::pair(&folder);
        let relay = Relay::start(phone.address, computer.address);
        // They only know each other through the relay. Nobody answers questions at that address.
        let nowhere = TestDevice {
            side: Side::Phone,
            folder: phone.folder.clone(),
            address: phone.address,
            questions: UdpSocket::bind(HERE).unwrap(),
        };
        let no_computer = TestDevice {
            side: Side::Computer,
            folder: computer.folder.clone(),
            address: computer.address,
            questions: UdpSocket::bind(HERE).unwrap(),
        };
        let at_computer = computer.link(&nowhere, free_address());
        let at_phone = phone.link(&no_computer, relay.address);
        here(&at_computer);
        here(&at_phone);

        // Waking up while everything works changes nothing.
        at_computer.wake();
        thread::sleep(Duration::from_millis(300));
        assert_eq!(at_computer.events().count(), 0);

        relay.is_cut.store(true, Ordering::Relaxed);
        let start = Instant::now();
        at_computer.wake();
        at_phone.wake();
        away(&at_computer);
        away(&at_phone);
        // Sooner than the connection would have noticed by itself.
        assert!(start.elapsed() < Duration::from_secs(8));

        relay.is_cut.store(false, Ordering::Relaxed);
        at_phone.wake();
        here(&at_computer);
        here(&at_phone);
        try_out(&at_phone, &at_computer, &computer, folder.file("a", 10));
    }

    #[test]
    fn finds_a_device_that_moved() {
        let folder = Folder::new("moved");
        // Each of them has to be able to find the other.
        for computer_searches in [true, false] {
            let (computer, phone) = TestDevice::pair(&folder);
            let (searching, moved) = if computer_searches {
                (&computer, &phone)
            } else {
                (&phone, &computer)
            };
            // The one that moved has no idea where the other one is, and nobody will tell it.
            let nobody = TestDevice {
                side: searching.side,
                folder: searching.folder.clone(),
                address: free_address(),
                questions: UdpSocket::bind(HERE).unwrap(),
            };
            let at_moved = moved.link(&nobody, free_address());
            let old_address = free_address();
            let at_searching = searching.link(moved, old_address);
            let address = wait_for(&at_searching, |event| match event {
                LinkEvent::Here { address } => Some(address),
                _ => None,
            });
            assert_eq!(address, moved.address.ip());
            here(&at_moved);
        }
    }

    #[test]
    fn says_so_when_the_other_device_moved_without_leaving() {
        let folder = Folder::new("moved-along");
        let (computer, phone) = TestDevice::pair(&folder);
        // The computer can be reached in two ways, "127.0.0.1" and "::1". The phone goes through
        // this relay, which first uses one and then the other. To the computer it's a phone that
        // got another address.
        let to_phone = UdpSocket::bind(HERE).unwrap();
        let relay = to_phone.local_addr().unwrap();
        let has_moved = Arc::<AtomicBool>::default();
        let stop = Arc::<AtomicBool>::default();
        let port = computer.address.port();
        let ways: [(UdpSocket, SocketAddr); 2] = [
            (
                UdpSocket::bind(HERE).unwrap(),
                (Ipv4Addr::LOCALHOST, port).into(),
            ),
            (
                UdpSocket::bind((Ipv6Addr::LOCALHOST, 0)).unwrap(),
                (Ipv6Addr::LOCALHOST, port).into(),
            ),
        ];
        let mut threads = Vec::new();
        for (way, _) in &ways {
            let (way, to_phone) = (way.try_clone().unwrap(), to_phone.try_clone().unwrap());
            let (stop, phone) = (stop.clone(), phone.address);
            way.set_read_timeout(Some(Duration::from_millis(50)))
                .unwrap();
            threads.push(thread::spawn(move || {
                let mut buffer = [0; 65536];
                while !stop.load(Ordering::Relaxed) {
                    if let Ok((length, _)) = way.recv_from(&mut buffer) {
                        let _ = to_phone.send_to(&buffer[..length], phone);
                    }
                }
            }));
        }
        to_phone
            .set_read_timeout(Some(Duration::from_millis(50)))
            .unwrap();
        let (moved, stopped) = (has_moved.clone(), stop.clone());
        threads.push(thread::spawn(move || {
            let mut buffer = [0; 65536];
            while !stopped.load(Ordering::Relaxed) {
                if let Ok((length, _)) = to_phone.recv_from(&mut buffer) {
                    let (way, target) = &ways[usize::from(moved.load(Ordering::Relaxed))];
                    let _ = way.send_to(&buffer[..length], target);
                }
            }
        }));

        // Only the phone knows where to call, and nobody answers questions.
        let nowhere = || UdpSocket::bind(HERE).unwrap();
        let (no_questions, unused) = (nowhere(), nowhere());
        let start = |device: &TestDevice, listen, other: &TestDevice, address| {
            let places = Places {
                listen,
                other: address,
                ask: no_questions.local_addr().unwrap(),
            };
            let theirs = other.identity().fingerprint();
            let questions = nowhere();
            Link::start_at(places, device.identity(), device.side, theirs, move |_| {
                Beacon::on(questions, |_| None)
            })
            .unwrap()
        };
        let everywhere = (Ipv6Addr::UNSPECIFIED, port).into();
        let unused = unused.local_addr().unwrap();
        let at_computer = start(&computer, everywhere, &phone, unused);
        let at_phone = start(&phone, phone.address, &computer, relay);
        let address = |event| match event {
            LinkEvent::Here { address } => Some(address.to_canonical()),
            LinkEvent::Away => panic!("the connection was lost"),
            _ => None,
        };
        assert_eq!(wait_for(&at_computer, address), Ipv4Addr::LOCALHOST);
        here(&at_phone);

        for (moves_to, is_wake) in [(1, true), (0, false)] {
            has_moved.store(moves_to == 1, Ordering::Relaxed);
            if is_wake {
                // The phone says something, so the computer can see where that comes from.
                at_phone.wake();
                thread::sleep(Duration::from_millis(500));
                at_computer.wake();
            } else {
                at_phone.send_details(Details {
                    os: Some("Android 16".into()),
                    ..Details::default()
                });
            }
            let expected: IpAddr = if is_wake {
                Ipv6Addr::LOCALHOST.into()
            } else {
                Ipv4Addr::LOCALHOST.into()
            };
            assert_eq!(wait_for(&at_computer, address), expected);
        }

        drop((at_computer, at_phone));
        stop.store(true, Ordering::Relaxed);
        for thread in threads {
            thread.join().unwrap();
        }
    }

    #[test]
    fn both_calling_at_once_ends_in_one_connection() {
        let folder = Folder::new("both-call");
        for round in 0..8 {
            let (computer, phone) = TestDevice::pair(&folder);
            let at_computer = computer.link(&phone, phone.address);
            let at_phone = phone.link(&computer, computer.address);
            here(&at_computer);
            here(&at_phone);
            let file = folder.file(&format!("{round}"), 10);
            try_out(&at_phone, &at_computer, &computer, file.clone());
            try_out(&at_computer, &at_phone, &phone, file);
            if round == 0 {
                // Long enough for the extra connection to go. The interface never hears about it.
                thread::sleep(SPARE_LASTS + Duration::from_secs(1));
                try_out(&at_phone, &at_computer, &computer, folder.file("late", 10));
            }
            for link in [&at_computer, &at_phone] {
                for event in link.events() {
                    assert!(
                        !matches!(
                            event,
                            LinkEvent::Away | LinkEvent::Here { .. } | LinkEvent::Forgotten
                        ),
                        "{event:?}"
                    );
                }
            }
        }
    }

    #[tokio::test]
    async fn the_phones_call_wins() {
        let folder = Folder::new("phone-wins");
        let (computer, phone) = TestDevice::pair(&folder);
        // A phone that's played by hand, so that both calls surely succeed.
        let trusted = vec![computer.identity().fingerprint()];
        let node = Node::open(phone.address, &phone.identity(), trusted).unwrap();
        let link = computer.link(&phone, phone.address);
        let next_stream = async |connection: &Connection| {
            let (to, mut from) = connection.0.accept_bi().await.unwrap();
            let about = protocol::read_about(&mut from).await.unwrap();
            assert_eq!(about, About::File);
            Offer::read(to, from).await.unwrap()
        };

        let computers_call = node.accept().await.unwrap();
        agree(Side::Phone, &computers_call).await.unwrap();
        let early = folder.file("early", 100_000);
        // Until the link has heard our yes, it's still away.
        while !link
            .events()
            .any(|event| matches!(event, LinkEvent::Here { .. }))
        {
            sleep(Duration::from_millis(5)).await;
        }
        link.send(early);
        let early = next_stream(&computers_call).await;

        let phones_call = node.connect(computer.address).await.unwrap();
        agree(Side::Phone, &phones_call).await.unwrap();
        sleep(Duration::from_millis(200)).await;
        link.send(folder.file("late", 10));
        let late = next_stream(&phones_call).await;
        assert_eq!(late.name, "late");
        late.accept(&phone.inbox(), |_| {}).await.unwrap();

        // The extra connection waits for its file, even if that takes longer than usual.
        sleep(SPARE_LASTS + Duration::from_millis(500)).await;
        early.accept(&phone.inbox(), |_| {}).await.unwrap();
        timeout(SPARE_LASTS * 3, computers_call.closed())
            .await
            .expect("the extra connection stayed");
        assert!(phones_call.0.close_reason().is_none());
        assert_eq!(phone.received(), 2);
    }

    #[tokio::test]
    async fn strangers_are_refused() {
        let folder = Folder::new("strangers");
        let (computer, phone) = TestDevice::pair(&folder);
        let stranger = Identity::create().unwrap();
        let trusted = vec![computer.identity().fingerprint()];

        // One waits at the phone's address, and calls the computer too.
        let node = Node::open(phone.address, &stranger, trusted).unwrap();
        let link = computer.link(&phone, phone.address);
        let call = async {
            let connection = node.connect(computer.address).await?;
            agree(Side::Phone, &connection).await
        };
        let refused = call.await;
        assert!(matches!(refused, Err(Error::NotTrusted)), "{refused:?}");
        sleep(Duration::from_secs(2)).await;
        assert_eq!(link.events().count(), 0);

        // The real phone still gets in.
        drop(node);
        sleep(Duration::from_millis(100)).await;
        let trusted = vec![computer.identity().fingerprint()];
        let node = Node::open(HERE, &phone.identity(), trusted).unwrap();
        let connection = node.connect(computer.address).await.unwrap();
        agree(Side::Phone, &connection).await.unwrap();
    }

    #[test]
    fn sending_while_away_fails_and_is_not_kept() {
        let folder = Folder::new("away");
        let (computer, phone) = TestDevice::pair(&folder);
        let at_computer = computer.link(&phone, phone.address);
        let start = Instant::now();
        let ids = [(); 2].map(|()| at_computer.send(folder.file("a", 10)));
        for id in ids {
            assert!(matches!(failed(&at_computer, id), Error::Away));
        }
        assert!(start.elapsed() < Duration::from_secs(1));

        // It doesn't arrive after all once the phone is back.
        let at_phone = phone.link(&computer, computer.address);
        here(&at_phone);
        thread::sleep(Duration::from_millis(300));
        assert_eq!(at_phone.events().count(), 0);
    }

    #[test]
    fn a_new_link_uses_new_ids() {
        let folder = Folder::new("ids");
        let (computer, phone) = TestDevice::pair(&folder);
        let mut ids = HashSet::new();
        for _ in 0..3 {
            let link = computer.link(&phone, phone.address);
            assert!(ids.insert(link.send(folder.file("a", 10))));
            assert!(ids.insert(link.send_clip("Dinner at 7".into())));
        }
    }

    #[test]
    fn says_so_when_the_port_is_taken() {
        let folder = Folder::new("port");
        let (computer, phone) = TestDevice::pair(&folder);
        let _taken = UdpSocket::bind(computer.address).unwrap();
        let link = computer.link(&phone, phone.address);
        wait_for(&link, |event| {
            matches!(event, LinkEvent::Stopped(Error::Io(_))).then_some(())
        });
    }

    // ---- The newer things: an address that opens over there, media keys and the spot, pictures,
    // closing a notification, and ringing the phone

    const EVERYTHING: Can = Can {
        open_links: true,
        take_pictures: true,
        media_keys: true,
        spot: true,
        close_alerts: true,
        ring: true,
    };

    /// Tells `to` about `from`, like an interface that says something about its device. What the
    /// device can do goes along.
    fn tell_details(from: &Link, to: &Link) {
        from.send_details(Details {
            os: Some("Test 1".into()),
            ..Details::default()
        });
        wait_for(to, |event| {
            matches!(event, LinkEvent::Details { .. }).then_some(())
        });
    }

    /// Two links that are connected, where each can do everything and has heard so of the other.
    fn able(computer: &TestDevice, phone: &TestDevice) -> (Link, Link) {
        let at_computer = computer.link(phone, phone.address);
        let at_phone = phone.link(computer, computer.address);
        here(&at_computer);
        here(&at_phone);
        at_computer.set_can(EVERYTHING);
        at_phone.set_can(EVERYTHING);
        tell_details(&at_computer, &at_phone);
        tell_details(&at_phone, &at_computer);
        (at_computer, at_phone)
    }

    /// Like `wait_for`, for a test that plays the other device itself, and so can't stand still.
    async fn soon<T>(link: &Link, mut wanted: impl FnMut(LinkEvent) -> Option<T>) -> T {
        let start = Instant::now();
        loop {
            if let Some(found) = link.events().find_map(&mut wanted) {
                return found;
            }
            assert!(start.elapsed() < Duration::from_secs(5), "waited too long");
            sleep(Duration::from_millis(5)).await;
        }
    }

    /// What a version from before all this says about itself: nothing about what it can do.
    fn older_details(side: Side) -> Details {
        match side {
            Side::Computer => Details {
                os: Some("macOS 14".into()),
                allows_remote: Some(true),
                takes_text: Some(true),
                ..Details::default()
            },
            Side::Phone => Details {
                os: Some("Android 14".into()),
                alerts_on: Some(true),
                ..Details::default()
            },
        }
    }

    /// One device played by hand, and the link of the other one. `side` is the one by hand.
    async fn by_hand(
        side: Side,
        computer: &TestDevice,
        phone: &TestDevice,
    ) -> (Node, Link, Connection) {
        match side {
            Side::Computer => computer_by_hand(computer, phone).await,
            Side::Phone => phone_by_hand(computer, phone).await,
        }
    }

    /// True if the link starts nothing for a moment.
    async fn nothing_arrives(connection: &Connection) -> bool {
        let moment = Duration::from_millis(300);
        timeout(moment, connection.0.accept_bi()).await.is_err()
    }

    /// Whether the other device let go of a stream without a word, like one that doesn't know it.
    async fn was_let_go(from: &mut quinn::RecvStream) -> bool {
        let read = timeout(Duration::from_secs(5), from.read_exact(&mut [0])).await;
        matches!(read, Ok(Err(quinn::ReadExactError::FinishedEarly(0))))
    }

    fn address(text: &str) -> WebAddress {
        WebAddress::new(text).unwrap()
    }

    fn address_event(link: &Link) -> AddressEvent {
        wait_for(link, |event| match event {
            LinkEvent::Address(event) => Some(event),
            _ => None,
        })
    }

    /// The question that came up: its id, and what it's about.
    fn address_asked(link: &Link) -> (u64, String) {
        match address_event(link) {
            AddressEvent::Asked { id, address } => (id, address.as_str().to_owned()),
            other => panic!("{other:?}"),
        }
    }

    fn address_answered(id: u64, answer: Answer) -> AddressEvent {
        let wait = Duration::ZERO;
        AddressEvent::Answered { id, answer, wait }
    }

    /// Opens a stream by hand and offers an address on it, like a device would.
    async fn offer_by_hand(
        connection: &Connection,
        text: &str,
    ) -> (quinn::SendStream, quinn::RecvStream) {
        let (mut to, from) = connection.0.open_bi().await.unwrap();
        protocol::write_about(&mut to, About::Address)
            .await
            .unwrap();
        let length = (text.len() as u16).to_be_bytes();
        to.write_all(&[&length[..], text.as_bytes()].concat())
            .await
            .unwrap();
        (to, from)
    }

    #[test]
    fn a_web_address_opens_on_the_other_device_after_a_yes() {
        let folder = Folder::new("address");
        let (computer, phone) = TestDevice::pair(&folder);
        // Nobody is there yet, and nothing is kept for later.
        let at_phone = phone.link(&computer, computer.address);
        let offered = at_phone.offer_address(address("https://museu.example"));
        let away = address_answered(offered, Answer::Away);
        assert_eq!(address_event(&at_phone), away);
        drop(at_phone);

        let (at_computer, at_phone) = able(&computer, &phone);
        for (from, to) in [(&at_phone, &at_computer), (&at_computer, &at_phone)] {
            let offered = from.offer_address(address(" HTTPS://museu.example/visit?a=b \n"));
            let (id, arrived) = address_asked(to);
            assert_eq!(arrived, "https://museu.example/visit?a=b");
            // An answer to another question does nothing, and neither does one from the device
            // that offered.
            to.answer_address(id + 1, true);
            from.answer_address(id, true);
            thread::sleep(Duration::from_millis(200));
            assert_eq!(from.events().count() + to.events().count(), 0);
            to.answer_address(id, true);
            let yes = address_answered(offered, Answer::Yes);
            assert_eq!(address_event(from), yes);
        }

        // After a no, the next offer gets the same no, and nobody is asked again for a while.
        let first = at_phone.offer_address(address("https://museu.example/1"));
        let (id, _) = address_asked(&at_computer);
        at_computer.answer_address(id, false);
        let mut last = Duration::from_secs(31);
        let mut offered = first;
        for _ in 0..2 {
            let AddressEvent::Answered { id, answer, wait } = address_event(&at_phone) else {
                panic!("that's no answer");
            };
            assert_eq!((id, answer), (offered, Answer::No));
            assert!(wait < last && wait > Duration::from_secs(20), "{wait:?}");
            last = wait;
            thread::sleep(Duration::from_millis(1100));
            offered = at_phone.offer_address(address("https://museu.example/2"));
        }
        address_event(&at_phone);
        assert_eq!(at_computer.events().count(), 0);
        // That was about what the computer's person is asked. The phone's still can be.
        at_computer.offer_address(address("https://museu.example/3"));
        assert_eq!(address_asked(&at_phone).1, "https://museu.example/3");
    }

    #[test]
    fn a_newer_address_takes_the_place_of_the_one_before() {
        let folder = Folder::new("address-newer");
        let (computer, phone) = TestDevice::pair(&folder);
        let (at_computer, at_phone) = able(&computer, &phone);
        let first = at_phone.offer_address(address("https://first.example"));
        let (first_asked, _) = address_asked(&at_computer);
        let second = at_phone.offer_address(address("https://second.example"));
        // Whoever offered hears that nobody answered the first one.
        let nobody = address_answered(first, Answer::NoAnswer);
        assert_eq!(address_event(&at_phone), nobody);
        // On the other device the first question goes away before the second comes up, so there's
        // never more than one.
        let over = AddressEvent::AskOver { id: first_asked };
        assert_eq!(address_event(&at_computer), over);
        let (second_asked, arrived) = address_asked(&at_computer);
        assert_eq!(arrived, "https://second.example");
        // A yes for the first one counts for nothing: it's not what's on the screen any more.
        at_computer.answer_address(first_asked, true);
        thread::sleep(Duration::from_millis(200));
        assert_eq!(at_phone.events().count(), 0);
        at_computer.answer_address(second_asked, true);
        let yes = address_answered(second, Answer::Yes);
        assert_eq!(address_event(&at_phone), yes);
        thread::sleep(Duration::from_millis(200));
        assert_eq!(at_computer.events().count() + at_phone.events().count(), 0);
    }

    #[test]
    fn an_offered_address_goes_away_with_the_connection() {
        let folder = Folder::new("address-lost");
        let (computer, phone) = TestDevice::pair(&folder);
        let (at_computer, at_phone) = able(&computer, &phone);
        // The one who offered leaves: the question is taken away, and a late yes does nothing.
        at_phone.offer_address(address("https://museu.example"));
        let (id, _) = address_asked(&at_computer);
        drop(at_phone);
        assert_eq!(address_event(&at_computer), AddressEvent::AskOver { id });
        at_computer.answer_address(id, true);

        // The one who was asked leaves: whoever offered hears that it's away, and the question
        // that was on the screen here is over too.
        let at_phone = phone.link(&computer, computer.address);
        here(&at_computer);
        here(&at_phone);
        at_phone.set_can(EVERYTHING);
        tell_details(&at_computer, &at_phone);
        tell_details(&at_phone, &at_computer);
        let offered = at_phone.offer_address(address("https://museu.example"));
        address_asked(&at_computer);
        at_computer.offer_address(address("https://other.example"));
        let (asked, _) = address_asked(&at_phone);
        drop(at_computer);
        let mut heard = Vec::new();
        wait_for(&at_phone, |event| {
            if let LinkEvent::Address(event) = event {
                heard.push(event);
            }
            (heard.len() == 2).then_some(())
        });
        let away = address_answered(offered, Answer::Away);
        let over = AddressEvent::AskOver { id: asked };
        assert!(heard.contains(&away) && heard.contains(&over), "{heard:?}");
    }

    /// Everything new, towards a version from before it, in both directions. None of it leaves:
    /// the call says so at once.
    #[tokio::test]
    async fn an_older_device_is_sent_nothing_it_does_not_know() {
        let folder = Folder::new("newer-to-older");
        for older in [Side::Computer, Side::Phone] {
            let (computer, phone) = TestDevice::pair(&folder);
            let (_node, link, connection) = by_hand(older, &computer, &phone).await;
            link.set_can(EVERYTHING);
            let about = older_details(older);
            connection.send_details(&about).await.unwrap();
            let heard = soon(&link, |event| match event {
                LinkEvent::Details { details } => Some(details),
                _ => None,
            });
            assert_eq!(heard.await.can, Can::default());

            let offered = link.offer_address(address("https://museu.example"));
            let sent = link.send_picture(Picture::new(png(1000)).unwrap());
            assert!(!link.close_alert("chat|42".into()));
            link.ring();
            let mut events = Vec::new();
            soon(&link, |event| {
                events.push(event);
                (events.len() == 3).then_some(())
            })
            .await;
            assert!(
                matches!(
                    &events[..],
                    [
                        LinkEvent::Address(AddressEvent::Answered { id, answer: Answer::TooOld, .. }),
                        LinkEvent::ClipFailed { id: picture, error: Error::Declined },
                        LinkEvent::Ring(RingEvent::Refused { why: RingRefusal::TooOld, .. }),
                    ] if *id == offered && *picture == sent
                ),
                "{older:?}: {events:?}"
            );
            assert!(nothing_arrives(&connection).await, "{older:?}");

            // Text goes exactly as it always did.
            let sent = link.send_clip("Dinner at 7".into());
            let (mut to, mut from) = connection.0.accept_bi().await.unwrap();
            let mut said = [0; 16];
            from.read_exact(&mut said).await.unwrap();
            assert_eq!(said[..5], [5, 0, 0, 0, 11]);
            assert_eq!(&said[5..], b"Dinner at 7");
            protocol::write_answer(&mut to, true).await.unwrap();
            let arrived = soon(&link, |event| match event {
                LinkEvent::ClipSent { id } => Some(id),
                _ => None,
            });
            assert_eq!(arrived.await, sent);
            assert!(connection.0.close_reason().is_none());
        }
    }

    /// The other way round: a device gone wrong sends what this one never said it can do.
    #[tokio::test]
    async fn what_a_device_did_not_say_it_can_do_never_reaches_its_interface() {
        let folder = Folder::new("not-able");
        let small = Picture::new(png(1000)).unwrap();
        for wrong in [Side::Computer, Side::Phone] {
            let (computer, phone) = TestDevice::pair(&folder);
            let (_node, link, connection) = by_hand(wrong, &computer, &phone).await;
            // Its interface never called `set_can`, like one that was written before all this.
            let (_to, mut from) = offer_by_hand(&connection, "https://museu.example").await;
            assert!(was_let_go(&mut from).await, "{wrong:?}");
            let sent = connection.send_picture(&small).await;
            assert!(
                matches!(sent, Err(Error::Declined | Error::Cancelled)),
                "{sent:?}"
            );
            // It hears that a notification was closed, and does nothing about it.
            connection.send_alert_close("chat|42").await.unwrap();
            let (mut to, mut from) = connection.0.open_bi().await.unwrap();
            protocol::write_about(&mut to, About::Ring).await.unwrap();
            assert!(was_let_go(&mut from).await, "{wrong:?}");
            sleep(Duration::from_millis(200)).await;
            assert_eq!(link.events().count(), 0, "{wrong:?}");

            // A computer never rings and never closes a notification, whatever it was told that
            // it can do.
            link.set_can(EVERYTHING);
            sleep(Duration::from_millis(20)).await;
            if wrong == Side::Phone {
                connection.send_alert_close("chat|42").await.unwrap();
                let (mut to, mut from) = connection.0.open_bi().await.unwrap();
                protocol::write_about(&mut to, About::Ring).await.unwrap();
                assert!(was_let_go(&mut from).await);
                sleep(Duration::from_millis(200)).await;
                assert_eq!(link.events().count(), 0);
            }
            assert!(connection.0.close_reason().is_none());
        }
    }

    #[tokio::test]
    async fn a_device_cannot_flood_the_other_with_addresses() {
        let folder = Folder::new("address-flood");
        let (computer, phone) = TestDevice::pair(&folder);
        let (_node, link, connection) = phone_by_hand(&computer, &phone).await;
        link.set_can(EVERYTHING);
        sleep(Duration::from_millis(20)).await;
        // Twenty in a row. Each one that comes up takes the place of the one before, and after
        // six in a minute no more come up.
        let mut open = Vec::new();
        for number in 0..20 {
            let text = format!("https://museu.example/{number}");
            open.push(offer_by_hand(&connection, &text).await);
            sleep(Duration::from_millis(10)).await;
        }
        let mut asked = Vec::new();
        let mut over = Vec::new();
        for event in link.events() {
            match event {
                LinkEvent::Address(AddressEvent::Asked { id, address }) => {
                    // There's never more than one on the screen.
                    assert_eq!(asked.len(), over.len());
                    asked.push((id, address.as_str().to_owned()));
                }
                LinkEvent::Address(AddressEvent::AskOver { id }) => over.push(id),
                other => panic!("{other:?}"),
            }
        }
        assert_eq!((asked.len(), over.len()), (6, 5));
        let (id, last) = asked.pop().unwrap();
        assert_eq!(last, "https://museu.example/5");

        // The one that's open gets the answer. Those before it were taken back, and those after
        // it got a no at once that says how long it lasts.
        link.answer_address(id, true);
        let mut open = open.into_iter();
        for _ in 0..5 {
            let (_to, mut from) = open.next().unwrap();
            assert!(protocol::read_answer(&mut from).await.is_err());
        }
        let (_to, mut from) = open.next().unwrap();
        assert!(protocol::read_answer(&mut from).await.unwrap());
        for (_to, mut from) in open {
            assert!(!protocol::read_answer(&mut from).await.unwrap());
            let mut seconds = [0; 2];
            from.read_exact(&mut seconds).await.unwrap();
            assert!((1..=60).contains(&u16::from_be_bytes(seconds)));
        }
        assert!(connection.0.close_reason().is_none());
    }

    fn media(key: MediaKey, is_down: bool) -> RemoteInput {
        RemoteInput::Media { key, is_down }
    }

    fn spot(is_on: bool) -> RemoteInput {
        RemoteInput::Spot { is_on }
    }

    #[test]
    fn media_keys_and_the_spot_arrive_if_the_computer_takes_them() {
        let folder = Folder::new("remote-media");
        let (computer, phone) = TestDevice::pair(&folder);
        let (at_computer, at_phone) = able(&computer, &phone);
        at_computer.allow_remote(true);
        thread::sleep(Duration::from_millis(20));
        at_phone.open_remote();
        let remote = started(&at_computer);
        opened(&at_phone);
        // The spot comes in order with the movements, so the ring is drawn where it was meant.
        let inputs = [
            spot(true),
            RemoteInput::Move { dx: 3., dy: 0. },
            media(MediaKey::PlayPause, true),
            media(MediaKey::PlayPause, false),
            media(MediaKey::VolumeUp, true),
            media(MediaKey::VolumeUp, false),
            RemoteInput::Move { dx: 0., dy: 2. },
            spot(false),
            media(MediaKey::Previous, true),
            media(MediaKey::Previous, false),
        ];
        for input in &inputs {
            at_phone.remote_input(input.clone());
        }
        at_phone.close_remote();
        assert_eq!(
            std::iter::from_fn(|| remote.next_soon()).collect::<Vec<_>>(),
            inputs
        );
        ended(&at_computer);

        // A computer that stops taking them says so, and from then on the phone leaves them out.
        at_computer.set_can(Can {
            open_links: true,
            ..Can::default()
        });
        // An earlier word from the computer may still be unread, from when the remote was allowed.
        let can = wait_for(&at_phone, |event| match event {
            LinkEvent::Details { details } if !details.can.media_keys => Some(details.can),
            _ => None,
        });
        assert!(!can.spot && can.open_links);
        at_phone.open_remote();
        let remote = started(&at_computer);
        opened(&at_phone);
        for input in [
            spot(true),
            media(MediaKey::Next, true),
            media(MediaKey::Next, false),
            RemoteInput::Move { dx: 1., dy: 0. },
        ] {
            at_phone.remote_input(input);
        }
        at_phone.close_remote();
        assert_eq!(
            std::iter::from_fn(|| remote.next_soon()).collect::<Vec<_>>(),
            [RemoteInput::Move { dx: 1., dy: 0. }]
        );
    }

    #[tokio::test]
    async fn an_older_computer_never_gets_a_frame_it_does_not_know() {
        let folder = Folder::new("remote-media-older");
        let (computer, phone) = TestDevice::pair(&folder);
        let (_node, link, connection) = computer_by_hand(&computer, &phone).await;
        let about = older_details(Side::Computer);
        connection.send_details(&about).await.unwrap();
        link.open_remote();
        let (mut to, mut from) = connection.0.accept_bi().await.unwrap();
        let about = protocol::read_about(&mut from).await.unwrap();
        assert_eq!(about, About::Remote);
        protocol::write_answer(&mut to, true).await.unwrap();
        soon(&link, |event| {
            matches!(event, LinkEvent::Remote(RemoteEvent::Opened)).then_some(())
        })
        .await;
        // It would end the remote at the first of these. So they don't leave the phone, and the
        // click around them does.
        for input in [
            spot(true),
            media(MediaKey::PlayPause, true),
            RemoteInput::Volume { level: 40 },
            button(true),
            media(MediaKey::PlayPause, false),
            RemoteInput::Mute { is_muted: true },
            spot(false),
            button(false),
        ] {
            link.remote_input(input);
        }
        link.close_remote();
        let frames = from.read_to_end(1000).await.unwrap();
        assert_eq!(frames, [[3, 0, 0, 0, 1], [3, 0, 0, 0, 0]].concat());
    }

    #[tokio::test]
    async fn a_computer_throws_away_what_it_does_not_take() {
        let folder = Folder::new("remote-media-wrong");
        let (computer, phone) = TestDevice::pair(&folder);
        let (_node, link, connection) = phone_by_hand(&computer, &phone).await;
        link.allow_remote(true);
        sleep(Duration::from_millis(20)).await;
        // It never said that it presses media keys or draws a spot. A phone that sends them
        // anyway is ignored, and the remote goes on with what comes after.
        let (mut to, _from) = ask_by_hand(&connection).await;
        let frames = [
            [7, 0, 0, 0, 1],
            [7, 0, 0, 0, 0],
            [8, 0, 1, 0, 0],
            [1, 0, 16, 0, 0],
        ];
        to.write_all(&frames.concat()).await.unwrap();
        let read = tokio::task::spawn_blocking(move || (started(&link).next_soon(), link));
        let (first, link) = read.await.unwrap();
        assert_eq!(first, Some(RemoteInput::Move { dx: 1., dy: 0. }));

        // Once it takes them, they arrive. A seventh key, a key that's neither down nor up, and a
        // spot that says more than on or off each end the remote.
        link.set_can(EVERYTHING);
        sleep(Duration::from_millis(20)).await;
        let mut link = link;
        let wrongs = [
            [7, 0, 6, 0, 1],
            [7, 0, 0, 0, 2],
            [8, 0, 2, 0, 0],
            [8, 0, 1, 0, 1],
        ];
        for (number, wrong) in wrongs.into_iter().enumerate() {
            let (mut to, mut from) = ask_by_hand(&connection).await;
            let fine = [[8, 0, 1, 0, 0], [7, 0, 3, 0, 1], [7, 0, 3, 0, 0]];
            to.write_all(&fine.concat()).await.unwrap();
            let read = tokio::task::spawn_blocking(move || {
                let remote = started(&link);
                let first: Vec<_> = (0..3).map(|_| remote.next_soon()).collect();
                (first, remote, link)
            });
            let (first, remote, back) = read.await.unwrap();
            link = back;
            let expected = [
                spot(true),
                media(MediaKey::VolumeUp, true),
                media(MediaKey::VolumeUp, false),
            ];
            assert_eq!(first, expected.map(Some), "{number}");
            let _ = to.write_all(&wrong).await;
            let rest = tokio::task::spawn_blocking(move || {
                std::iter::from_fn(|| remote.next_soon()).count()
            });
            assert_eq!(rest.await.unwrap(), 0, "{number}");
            assert!(from.read_exact(&mut [0]).await.is_err(), "{number}");
        }
        assert!(connection.0.close_reason().is_none());
    }

    fn volume_heard(link: &Link) -> Option<(u8, bool)> {
        wait_for(link, |event| match event {
            LinkEvent::Details { details } => Some(details.volume),
            _ => None,
        })
    }

    #[test]
    fn the_phone_sets_how_loud_the_computer_plays() {
        let folder = Folder::new("remote-volume");
        let (computer, phone) = TestDevice::pair(&folder);
        let (at_computer, at_phone) = able(&computer, &phone);
        let volume = |level| RemoteInput::Volume { level };
        let mute = |is_muted| RemoteInput::Mute { is_muted };
        // The computer says how loud it is, and the phone hears it at once.
        at_computer.set_volume(Some((40, false)));
        assert_eq!(volume_heard(&at_phone), Some((40, false)));
        // A knob that's turned says so all the time. The phone hears where it ended up, and not
        // every step on the way: the next word comes a quarter of a second after the first.
        let start = Instant::now();
        for level in 0..=90 {
            at_computer.set_volume(Some((level, level % 2 == 0)));
        }
        assert_eq!(volume_heard(&at_phone), Some((90, true)));
        assert!(start.elapsed() >= Duration::from_millis(200));
        thread::sleep(Duration::from_millis(600));
        assert_eq!(at_phone.events().count(), 0);
        // The same again is no news, and more than all of it is all of it.
        at_computer.set_volume(Some((90, true)));
        thread::sleep(Duration::from_millis(400));
        assert_eq!(at_phone.events().count(), 0);
        at_computer.set_volume(Some((250, false)));
        assert_eq!(volume_heard(&at_phone), Some((100, false)));

        // A slider is dragged from one end to the other, and then the sound goes off.
        at_computer.allow_remote(true);
        volume_heard(&at_phone);
        at_phone.open_remote();
        let remote = started(&at_computer);
        opened(&at_phone);
        for level in 0..=100 {
            at_phone.remote_input(volume(level));
        }
        at_phone.remote_input(mute(true));
        at_phone.close_remote();
        let heard: Vec<_> = std::iter::from_fn(|| remote.next_soon()).collect();
        // Some of the levels were added up on the way, and that's fine: they come in order, the
        // last one is where the slider stopped, and the mute comes after it.
        let (last, levels) = heard.split_last().unwrap();
        assert_eq!(last, &mute(true));
        let levels: Vec<u8> = levels
            .iter()
            .map(|input| match input {
                RemoteInput::Volume { level } => *level,
                other => panic!("{other:?}"),
            })
            .collect();
        assert!(
            levels.is_sorted() && levels.last() == Some(&100),
            "{levels:?}"
        );

        // A computer that can't tell any more says so, and then the phone sends no level.
        at_computer.set_volume(None);
        assert_eq!(volume_heard(&at_phone), None);
        at_phone.open_remote();
        let remote = started(&at_computer);
        opened(&at_phone);
        for input in [
            volume(40),
            mute(false),
            RemoteInput::Move { dx: 1., dy: 0. },
        ] {
            at_phone.remote_input(input);
        }
        at_phone.close_remote();
        assert_eq!(
            std::iter::from_fn(|| remote.next_soon()).collect::<Vec<_>>(),
            [RemoteInput::Move { dx: 1., dy: 0. }]
        );

        // A phone has no volume that a computer could set, whatever it says.
        at_phone.set_volume(Some((10, false)));
        at_phone.set_alerts_on(true);
        assert_eq!(volume_heard(&at_computer), None);
    }

    #[tokio::test]
    async fn a_level_that_is_no_level_ends_the_remote() {
        let folder = Folder::new("remote-volume-wrong");
        let (computer, phone) = TestDevice::pair(&folder);
        let (_node, link, connection) = phone_by_hand(&computer, &phone).await;
        link.allow_remote(true);
        sleep(Duration::from_millis(20)).await;
        // It never said how loud it is. A phone that sends a level anyway is ignored, and the
        // remote goes on with what comes after.
        let (mut to, _from) = ask_by_hand(&connection).await;
        let frames = [[9, 0, 40, 0, 0], [10, 0, 1, 0, 0], [1, 0, 16, 0, 0]];
        to.write_all(&frames.concat()).await.unwrap();
        let read = tokio::task::spawn_blocking(move || (started(&link).next_soon(), link));
        let (first, link) = read.await.unwrap();
        assert_eq!(first, Some(RemoteInput::Move { dx: 1., dy: 0. }));

        // Once it has said so, they arrive, from nothing to all of it. More than all of it, less
        // than nothing, and sound that's neither off nor on each end the remote.
        link.set_volume(Some((40, false)));
        sleep(Duration::from_millis(20)).await;
        let mut link = link;
        let wrongs = [
            [9, 0, 101, 0, 0],
            [9, 1, 0, 0, 0],
            [9, 0xff, 0xff, 0, 0],
            [9, 0, 40, 0, 1],
            [10, 0, 2, 0, 0],
        ];
        for (number, wrong) in wrongs.into_iter().enumerate() {
            let (mut to, mut from) = ask_by_hand(&connection).await;
            let fine = [[9, 0, 0, 0, 0], [10, 0, 1, 0, 0], [9, 0, 100, 0, 0]];
            to.write_all(&fine.concat()).await.unwrap();
            let read = tokio::task::spawn_blocking(move || {
                let remote = started(&link);
                let first: Vec<_> = (0..3).map(|_| remote.next_soon()).collect();
                (first, remote, link)
            });
            let (first, remote, back) = read.await.unwrap();
            link = back;
            let expected = [
                RemoteInput::Volume { level: 0 },
                RemoteInput::Mute { is_muted: true },
                RemoteInput::Volume { level: 100 },
            ];
            assert_eq!(first, expected.map(Some), "{number}");
            let _ = to.write_all(&wrong).await;
            let rest = tokio::task::spawn_blocking(move || {
                std::iter::from_fn(|| remote.next_soon()).count()
            });
            assert_eq!(rest.await.unwrap(), 0, "{number}");
            assert!(from.read_exact(&mut [0]).await.is_err(), "{number}");
        }
        assert!(connection.0.close_reason().is_none());
    }

    #[test]
    fn a_copied_picture_goes_both_ways() {
        let folder = Folder::new("pictures");
        let (computer, phone) = TestDevice::pair(&folder);
        let (at_computer, at_phone) = able(&computer, &phone);
        let failed = |link: &Link, wanted: u64| {
            wait_for(link, |event| match event {
                LinkEvent::ClipFailed { id, error } if id == wanted => Some(error),
                LinkEvent::ClipSent { .. } => panic!("it arrived"),
                _ => None,
            })
        };
        for (from, to, bytes) in [
            (&at_computer, &at_phone, png(300_000)),
            (&at_phone, &at_computer, jpeg(picture::MAX_PICTURE)),
        ] {
            let picture = Picture::new(bytes).unwrap();
            let sent = from.send_picture(picture.clone());
            let arrived = wait_for(to, |event| match event {
                LinkEvent::ClipPicture { picture } => Some(picture),
                _ => None,
            });
            assert!(arrived == picture);
            wait_for(from, |event| match event {
                LinkEvent::ClipSent { id } => (id == sent).then_some(()),
                LinkEvent::ClipFailed { error, .. } => panic!("{error}"),
                _ => None,
            });
        }
        // Text is still text.
        at_phone.send_clip("Dinner at 7".into());
        let text = wait_for(&at_computer, |event| match event {
            LinkEvent::Clip { text } => Some(text),
            _ => None,
        });
        assert_eq!(text, "Dinner at 7");

        // A phone that stops taking pictures says so, and then none is sent to it.
        at_phone.set_can(Can {
            take_pictures: false,
            ..EVERYTHING
        });
        wait_for(&at_computer, |event| {
            matches!(event, LinkEvent::Details { .. }).then_some(())
        });
        let small = Picture::new(png(1000)).unwrap();
        let sent = at_computer.send_picture(small.clone());
        let error = failed(&at_computer, sent);
        assert!(matches!(error, Error::Declined), "{error:?}");
        thread::sleep(Duration::from_millis(200));
        let news: Vec<_> = at_phone.events().collect();
        assert!(matches!(news[..], [LinkEvent::ClipSent { .. }]), "{news:?}");

        // Nothing is kept for later: with the phone gone, it fails right away.
        drop(at_phone);
        away(&at_computer);
        let sent = at_computer.send_picture(small);
        let error = failed(&at_computer, sent);
        assert!(matches!(error, Error::Away), "{error:?}");
    }

    /// Starts a picture by hand that says it's as big as one can be, and sends the first of it.
    async fn begin_picture(connection: &Connection) -> (quinn::SendStream, quinn::RecvStream) {
        let (mut to, from) = connection.0.open_bi().await.unwrap();
        protocol::write_about(&mut to, About::Picture)
            .await
            .unwrap();
        let length = (picture::MAX_PICTURE as u32).to_be_bytes();
        let start = [&length[..], &png(1000)].concat();
        to.write_all(&start).await.unwrap();
        sleep(Duration::from_millis(20)).await;
        (to, from)
    }

    fn pictures(link: &Link) -> usize {
        let is_picture = |event: &LinkEvent| matches!(event, LinkEvent::ClipPicture { .. });
        link.events().filter(is_picture).count()
    }

    #[tokio::test]
    async fn pictures_cannot_fill_the_memory() {
        let folder = Folder::new("picture-flood");
        let (computer, phone) = TestDevice::pair(&folder);
        let (_node, link, connection) = phone_by_hand(&computer, &phone).await;
        link.set_can(EVERYTHING);
        sleep(Duration::from_millis(20)).await;
        // Two can be on their way at once. A third is refused before any of it is read.
        let first = begin_picture(&connection).await;
        let second = begin_picture(&connection).await;
        let (_to, mut from) = begin_picture(&connection).await;
        assert!(!protocol::read_answer(&mut from).await.unwrap());
        // When one has arrived, or was given up, there's room again.
        let (mut to, mut from) = first;
        let rest = vec![7; picture::MAX_PICTURE - 1000];
        to.write_all(&rest).await.unwrap();
        assert!(protocol::read_answer(&mut from).await.unwrap());
        drop(second);
        sleep(Duration::from_millis(200)).await;
        assert_eq!(pictures(&link), 1);

        // Then small ones, one after the other. Eight get in within ten seconds, and the two
        // from before count.
        let small = Picture::new(jpeg(1000)).unwrap();
        let mut arrived = Vec::new();
        for _ in 0..2 * MAX_PICTURES {
            arrived.push(connection.send_picture(&small).await.is_ok());
        }
        let expected: Vec<bool> = (0..2 * MAX_PICTURES)
            .map(|number| number < MAX_PICTURES - 2)
            .collect();
        assert_eq!(arrived, expected);
        sleep(Duration::from_millis(200)).await;
        assert_eq!(pictures(&link), MAX_PICTURES - 2);
        assert!(connection.0.close_reason().is_none());
    }

    #[tokio::test]
    async fn half_a_picture_is_no_picture() {
        let folder = Folder::new("picture-lost");
        let (computer, phone) = TestDevice::pair(&folder);
        let (node, link, connection) = phone_by_hand(&computer, &phone).await;
        link.set_can(EVERYTHING);
        sleep(Duration::from_millis(20)).await;
        // The phone leaves in the middle of one.
        let _streams = begin_picture(&connection).await;
        node.close().await;
        let mut news = Vec::new();
        soon(&link, |event| {
            let is_away = matches!(event, LinkEvent::Away);
            news.push(event);
            is_away.then_some(())
        })
        .await;
        sleep(Duration::from_millis(200)).await;
        news.extend(link.events());
        assert!(matches!(news[..], [LinkEvent::Away]), "{news:?}");
    }

    fn closed(link: &Link) -> String {
        wait_for(link, |event| match event {
            LinkEvent::AlertClosed { key } => Some(key.as_str().to_owned()),
            _ => None,
        })
    }

    #[test]
    fn a_notification_closed_on_the_computer_is_named_to_the_phone() {
        let folder = Folder::new("alert-close");
        let (computer, phone) = TestDevice::pair(&folder);
        // Nobody is there, so the call says no, and nothing is kept for later.
        let at_computer = computer.link(&phone, phone.address);
        assert!(!at_computer.close_alert("chat|42".into()));
        drop(at_computer);

        let (at_computer, at_phone) = able(&computer, &phone);
        at_phone.send_alert(notification(" chat|42\n"));
        let key = wait_for(&at_computer, |event| match event {
            LinkEvent::Alert { alert } => Some(alert.key),
            _ => None,
        });
        // The key comes back as it went.
        assert!(at_computer.close_alert(key));
        assert_eq!(closed(&at_phone), "chat|42");
        // Many at once arrive one by one, and saying one twice is saying it twice: the phone's
        // app decides what a key means.
        for number in 0..50 {
            assert!(at_computer.close_alert(format!("chat|{number}")));
        }
        for number in 0..50 {
            assert_eq!(closed(&at_phone), format!("chat|{number}"));
        }
        // A phone can't close anything on a computer.
        assert!(!at_phone.close_alert("chat|42".into()));
        thread::sleep(Duration::from_millis(200));
        assert_eq!(at_computer.events().count(), 0);

        // A phone that can't do it any more says so, and then the call says no.
        at_phone.set_can(Can {
            close_alerts: false,
            ..EVERYTHING
        });
        wait_for(&at_computer, |event| {
            matches!(event, LinkEvent::Details { .. }).then_some(())
        });
        assert!(!at_computer.close_alert("chat|42".into()));
        at_phone.set_can(EVERYTHING);
        wait_for(&at_computer, |event| {
            matches!(event, LinkEvent::Details { .. }).then_some(())
        });
        assert!(at_computer.close_alert("chat|43".into()));
        assert_eq!(closed(&at_phone), "chat|43");

        // And when the phone is gone, it says no again.
        drop(at_phone);
        away(&at_computer);
        assert!(!at_computer.close_alert("chat|42".into()));
    }

    #[tokio::test]
    async fn a_computer_cannot_flood_the_phone_with_closed_notifications() {
        let folder = Folder::new("alert-close-flood");
        let (computer, phone) = TestDevice::pair(&folder);
        let (_node, link, connection) = computer_by_hand(&computer, &phone).await;
        link.set_can(EVERYTHING);
        sleep(Duration::from_millis(20)).await;
        // More than a person closes in ten seconds. The first two hundred arrive, the rest is
        // dropped, and the computer is thanked for each.
        for number in 0..MAX_CLOSES + 50 {
            let key = format!("chat|{number}");
            connection.send_alert_close(&key).await.unwrap();
        }
        sleep(Duration::from_millis(200)).await;
        let keys: Vec<String> = link
            .events()
            .map(|event| match event {
                LinkEvent::AlertClosed { key } => key.as_str().to_owned(),
                other => panic!("{other:?}"),
            })
            .collect();
        assert_eq!(keys.len(), MAX_CLOSES);
        assert_eq!(keys[0], "chat|0");
        assert_eq!(keys[MAX_CLOSES - 1], format!("chat|{}", MAX_CLOSES - 1));
        assert!(connection.0.close_reason().is_none());
    }

    #[test]
    fn news_that_one_was_closed_waits_in_a_line_of_its_own() {
        let mut line = VecDeque::new();
        let keys = |line: &VecDeque<AlertNews>| -> Vec<String> {
            line.iter()
                .map(|news| match news {
                    AlertNews::Shown(alert) => format!("shown {}", alert.key),
                    AlertNews::Gone(key) => format!("gone {key}"),
                    AlertNews::Closed(key) => format!("closed {key}"),
                })
                .collect()
        };
        // Saying it twice while it waits is saying it once.
        for key in ["a", "b", "a", "a"] {
            add_alert(&mut line, AlertNews::Closed(key.into()));
        }
        assert_eq!(keys(&line), ["closed b", "closed a"]);
        // It has nothing to do with the phone's own news, in either direction: none of them
        // takes another out of the line.
        add_alert(&mut line, AlertNews::Shown(notification("a")));
        add_alert(&mut line, AlertNews::Gone("b".into()));
        add_alert(&mut line, AlertNews::Closed("c".into()));
        let expected = ["closed b", "closed a", "shown a", "gone b", "closed c"];
        assert_eq!(keys(&line), expected);
        // The line has an end, and the oldest of its kind falls off it.
        let mut line = VecDeque::new();
        add_alert(&mut line, AlertNews::Gone("stays".into()));
        for number in 0..MAX_GONE + 5 {
            add_alert(&mut line, AlertNews::Closed(format!("{number}")));
        }
        assert_eq!(line.len(), MAX_GONE + 1);
        assert_eq!(keys(&line)[..2], ["gone stays", "closed 5"]);
    }

    fn ring_event(link: &Link) -> RingEvent {
        wait_for(link, |event| match event {
            LinkEvent::Ring(event) => Some(event),
            _ => None,
        })
    }

    /// Starts a ring from the computer, and waits until both know that it rings.
    fn start_ring(at_computer: &Link, at_phone: &Link) {
        at_computer.ring();
        assert_eq!(ring_event(at_phone), RingEvent::Start);
        assert_eq!(ring_event(at_computer), RingEvent::Ringing);
    }

    #[test]
    fn the_computer_rings_the_phone_and_either_can_stop_it() {
        let folder = Folder::new("ring");
        let (computer, phone) = TestDevice::pair(&folder);
        let (at_computer, at_phone) = able(&computer, &phone);
        // Impatience is one ring.
        at_computer.ring();
        at_computer.ring();
        start_ring(&at_computer, &at_phone);
        thread::sleep(Duration::from_millis(200));
        assert_eq!(at_computer.events().count() + at_phone.events().count(), 0);
        // The computer stops it.
        at_computer.stop_ring();
        assert_eq!(ring_event(&at_phone), RingEvent::Stop);
        let over = |by_phone| RingEvent::Over { by_phone };
        assert_eq!(ring_event(&at_computer), over(false));
        // Stopping what doesn't ring does nothing.
        at_computer.stop_ring();
        at_phone.ring_stopped();

        // Someone picks the phone up. The computer hears it, and the phone isn't told what it
        // just said itself.
        start_ring(&at_computer, &at_phone);
        at_phone.ring_stopped();
        assert_eq!(ring_event(&at_computer), over(true));
        thread::sleep(Duration::from_millis(200));
        assert_eq!(at_computer.events().count() + at_phone.events().count(), 0);

        // A phone can't make a computer ring.
        at_phone.ring();
        let refused = |why| {
            let wait = Duration::ZERO;
            RingEvent::Refused { why, wait }
        };
        assert_eq!(ring_event(&at_phone), refused(RingRefusal::TooOld));

        // After four rings in five minutes the phone says no, and for how long.
        for _ in 2..MAX_RINGS {
            start_ring(&at_computer, &at_phone);
            at_computer.stop_ring();
            assert_eq!(ring_event(&at_phone), RingEvent::Stop);
            assert_eq!(ring_event(&at_computer), over(false));
        }
        at_computer.ring();
        let RingEvent::Refused { why, wait } = ring_event(&at_computer) else {
            panic!("it rang again");
        };
        assert_eq!(why, RingRefusal::TooOften);
        let minutes = |minutes: u64| Duration::from_secs(60 * minutes);
        assert!(wait > minutes(4) && wait <= minutes(5), "{wait:?}");
        thread::sleep(Duration::from_millis(200));
        assert_eq!(at_phone.events().count(), 0);

        // A phone that can't ring any more says so, and then it isn't even asked.
        at_phone.set_can(Can {
            ring: false,
            ..EVERYTHING
        });
        wait_for(&at_computer, |event| {
            matches!(event, LinkEvent::Details { .. }).then_some(())
        });
        at_computer.ring();
        assert_eq!(ring_event(&at_computer), refused(RingRefusal::TooOld));
    }

    #[test]
    fn a_ring_ends_when_either_device_leaves() {
        let folder = Folder::new("ring-lost");
        let (computer, phone) = TestDevice::pair(&folder);
        // Nobody is there to ring.
        let at_computer = computer.link(&phone, phone.address);
        at_computer.ring();
        let (why, wait) = (RingRefusal::Away, Duration::ZERO);
        assert_eq!(ring_event(&at_computer), RingEvent::Refused { why, wait });
        drop(at_computer);

        // The computer's app quits: the phone stops ringing, and soon.
        let (at_computer, at_phone) = able(&computer, &phone);
        start_ring(&at_computer, &at_phone);
        let start = Instant::now();
        drop(at_computer);
        assert_eq!(ring_event(&at_phone), RingEvent::Stop);
        assert!(start.elapsed() < Duration::from_secs(3));

        // The phone's app quits: the computer hears that it's over.
        let again = || {
            let at_computer = computer.link(&phone, phone.address);
            let at_phone = phone.link(&computer, computer.address);
            here(&at_computer);
            here(&at_phone);
            at_computer.set_can(EVERYTHING);
            at_phone.set_can(EVERYTHING);
            tell_details(&at_phone, &at_computer);
            (at_computer, at_phone)
        };
        drop(at_phone);
        let (at_computer, at_phone) = again();
        start_ring(&at_computer, &at_phone);
        drop(at_phone);
        let over = ring_event(&at_computer);
        assert!(matches!(over, RingEvent::Over { .. }), "{over:?}");
        // And nothing is left of it: with the phone back, it can ring again.
        let at_phone = phone.link(&computer, computer.address);
        here(&at_computer);
        here(&at_phone);
        at_phone.set_can(EVERYTHING);
        tell_details(&at_phone, &at_computer);
        start_ring(&at_computer, &at_phone);

        // Someone disconnects the two while it rings: the phone is told to stop before it's told
        // that it was forgotten.
        at_computer.disconnect();
        let mut news = Vec::new();
        wait_for(&at_phone, |event| {
            let is_forgotten = matches!(event, LinkEvent::Forgotten);
            news.push(format!("{event:?}"));
            is_forgotten.then_some(())
        });
        let stops = news.iter().filter(|news| *news == "Ring(Stop)").count();
        assert_eq!(stops, 1, "{news:?}");
    }

    #[tokio::test]
    async fn a_computer_cannot_make_the_phone_ring_over_and_over() {
        let folder = Folder::new("ring-flood");
        let (computer, phone) = TestDevice::pair(&folder);
        let (_node, link, connection) = computer_by_hand(&computer, &phone).await;
        link.set_can(EVERYTHING);
        sleep(Duration::from_millis(20)).await;
        let ask = async || {
            let (mut to, mut from) = connection.0.open_bi().await.unwrap();
            protocol::write_about(&mut to, About::Ring).await.unwrap();
            let mut answer = [0];
            from.read_exact(&mut answer).await.unwrap();
            (to, from, answer[0])
        };
        // Asking again while it rings is the same ring to whoever hears it, but it counts.
        let mut rings = Vec::new();
        for _ in 0..MAX_RINGS {
            let (to, from, answer) = ask().await;
            assert_eq!(answer, 1);
            rings.push((to, from));
        }
        let events: Vec<_> = link.events().collect();
        assert!(
            matches!(events[..], [LinkEvent::Ring(RingEvent::Start)]),
            "{events:?}"
        );
        // The phone ended each one when the next took its place.
        let (last, _from) = rings.pop().unwrap();
        for (_to, mut from) in rings {
            assert!(was_let_go(&mut from).await);
        }
        // One more is refused, and the no says for how long.
        let (_to, mut from, answer) = ask().await;
        assert_eq!(answer, 0);
        let mut seconds = [0; 2];
        from.read_exact(&mut seconds).await.unwrap();
        let wait = u16::from_be_bytes(seconds);
        assert!((240..=300).contains(&wait), "{wait}");
        // The phone still rings, until the computer ends the one that counts.
        sleep(Duration::from_millis(200)).await;
        assert_eq!(link.events().count(), 0);
        let mut last = last;
        last.finish().unwrap();
        let stop = soon(&link, |event| match event {
            LinkEvent::Ring(event) => Some(event),
            _ => None,
        });
        assert_eq!(stop.await, RingEvent::Stop);
        assert!(connection.0.close_reason().is_none());
    }
}
