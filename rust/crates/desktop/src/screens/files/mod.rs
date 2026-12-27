//! Files moving between this computer and the phone.
//!
//! The screen is one living picture: Send and Receive share it, with a slanted edge between them.
//! Whichever side something happens on grows, and the other makes room.

mod also;
mod item;
mod material;
mod presence;
mod receive;
mod remote;
mod send;
mod small;
mod surroundings;
mod transfers;

use std::collections::HashMap;
use std::io;
use std::net::IpAddr;
use std::ops::Range;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use gpui::{
    Bounds, Context, Corners, EventEmitter, PathBuilder, PathPromptOptions, Pixels, Task, Window,
    canvas, div, fill, point, prelude::*, px, size,
};
use syncbridge_core::net::{Alert, Answer, Details, Device, FolderToSend, Link};
use syncbridge_core::{Direction, Status, Transfer};

use crate::screens::problem::{self, During};
use crate::settings::{Allowed, Settings};
use crate::theme::{self, Theme};
use crate::ui::{Follows, Spring, room};
use presence::Presence;
use surroundings::Surroundings;

#[cfg(test)]
pub use also::Why;
pub use also::{
    AddressAnswered, LinkAsked, Note, NoteChanged, PictureArrived, ReachChanged, Ring, RingButton,
    RingChanged, host_of, may_it_open, opens_there, readable,
};
pub use item::{file_art, how_much, saved_in, show_file};
pub use presence::Whereabouts;
pub use receive::CANNOT_RECEIVE;
pub use remote::{Question, READABLE_AFTER, may_it_control};
pub use send::{NOTHING_KEPT, waiting_text};

/// How far the edge leans to each side of its middle.
const LEAN: f32 = 34.;
const ROUND: f32 = 12.;
/// How long it says why something can't be sent.
const PROBLEM_STAYS: Duration = Duration::from_secs(6);

/// The phone wants to send something, and someone has to say yes.
pub struct FileOffered;

/// The phone copied this text, and offers it for pasting here.
pub struct ClipArrived {
    pub text: String,
    /// The phone was in control of this computer when it came.
    pub is_controlled: bool,
}

/// The phone has the text that `FilesScreen::send_clip` sent and gave this id.
pub struct ClipReached(pub u64);

/// The phone doesn't have the text with this id, and why.
pub struct ClipNotSent {
    pub id: u64,
    pub reason: String,
}

/// A notification showed up on the phone.
pub struct AlertArrived(pub Alert);

/// The notification with this key isn't on the phone any more.
pub struct AlertGone(pub String);

/// What became of the question that `FilesScreen::ask_alerts` sent. Asking again only works after
/// `wait`.
pub struct AlertsAnswered {
    pub answer: Answer,
    pub wait: Duration,
}

/// Someone disconnected this computer on the phone. It's about the link with this number, and
/// `FilesScreen::is_link` says whether that's still the one there is.
pub struct PhoneForgot(pub usize);

/// The phone said this about itself, like how full its battery is.
pub struct PhoneDetails(pub Details);

/// The phone is connected at this address.
pub struct PhoneSeen(pub IpAddr);

/// The phone's person would like to control this computer, and someone has to say yes.
pub struct RemoteAsked;

/// Someone said yes to that, and macOS has to allow it first.
pub struct PermissionMissing;

/// The phone took control of this computer, or let go: see `FilesScreen::is_controlled`.
pub struct RemoteChanged;

/// `FilesScreen::whereabouts` says something else now.
pub struct WhereaboutsChanged;

pub struct FilesScreen {
    /// Newest first.
    transfers: Vec<Transfer>,
    next_id: u64,
    phone: Option<Device>,

    /// The connection to the phone. It's there as long as one is paired, also without a window.
    link: Option<Link>,
    /// How many links there were. That's the number of the last one.
    links: usize,
    /// Whether what the phone sends is taken without a question. It belongs to the phone it was
    /// switched on for.
    takes_without_asking: bool,
    controlled: remote::Controlled,
    /// What else goes over the link: pictures, web addresses, the ring, how loud it is.
    also: also::Also,
    /// Whether the phone is here. Files wait while nobody knows.
    presence: Presence,
    surroundings: Surroundings,
    /// One file at a time.
    sending: Option<Moving>,
    /// Files that are arriving, or waiting for a yes. Oldest first.
    arriving: Vec<Moving>,
    /// Folders that are still being looked through, to find out how much is in them.
    looking: HashMap<u64, Task<()>>,
    checking: Option<Task<()>>,
    /// When something last happened that may bring the phone back in a moment.
    expected: Option<Instant>,
    /// Why the last thing that was added can't be sent. It goes away by itself.
    send_problem: Option<String>,
    problem_fades: Option<Task<()>>,
    receive_problem: Option<String>,

    /// How much of the width belongs to Send.
    share: Spring,
    /// How far the papers on Send are spread out.
    fan: Spring,
    /// How far the paper sticks out of the slot on Receive.
    peek: Spring,
    /// 0 with nothing below the picture, 1 with files there.
    send_busy: Spring,
    receive_busy: Spring,
    is_send_hovered: bool,
    is_receive_hovered: bool,
    /// The two lists of files.
    sent_list: Follows,
    received_list: Follows,
    /// Files older than this one were there when the screen was opened, so they don't slide in.
    first_new: u64,

    #[cfg(debug_assertions)]
    pretend: Option<crate::pretend::Pretend>,
}

/// A file on its way, to work out how long it still takes.
struct Moving {
    id: u64,
    /// What the link calls it.
    link_id: u64,
    since: Option<Instant>,
}

impl EventEmitter<FileOffered> for FilesScreen {}
impl EventEmitter<PhoneSeen> for FilesScreen {}
impl EventEmitter<WhereaboutsChanged> for FilesScreen {}
impl EventEmitter<ClipArrived> for FilesScreen {}
impl EventEmitter<ClipReached> for FilesScreen {}
impl EventEmitter<ClipNotSent> for FilesScreen {}
impl EventEmitter<AlertArrived> for FilesScreen {}
impl EventEmitter<AlertGone> for FilesScreen {}
impl EventEmitter<AlertsAnswered> for FilesScreen {}
impl EventEmitter<RemoteChanged> for FilesScreen {}
impl EventEmitter<RemoteAsked> for FilesScreen {}
impl EventEmitter<PermissionMissing> for FilesScreen {}
impl EventEmitter<PhoneForgot> for FilesScreen {}
impl EventEmitter<PhoneDetails> for FilesScreen {}
impl EventEmitter<PictureArrived> for FilesScreen {}
impl EventEmitter<LinkAsked> for FilesScreen {}
impl EventEmitter<AddressAnswered> for FilesScreen {}
impl EventEmitter<RingChanged> for FilesScreen {}
impl EventEmitter<ReachChanged> for FilesScreen {}
impl EventEmitter<NoteChanged> for FilesScreen {}

impl FilesScreen {
    pub fn new() -> Self {
        Self {
            transfers: Vec::new(),
            next_id: 0,
            phone: None,
            link: None,
            links: 0,
            takes_without_asking: false,
            controlled: remote::Controlled::off(),
            also: also::Also::new(),
            presence: Presence::looking(Instant::now()),
            surroundings: Surroundings::now(),
            sending: None,
            arriving: Vec::new(),
            looking: HashMap::new(),
            checking: None,
            expected: None,
            send_problem: None,
            problem_fades: None,
            receive_problem: None,
            share: Spring::new(0.5),
            fan: Spring::new(0.),
            peek: Spring::new(0.),
            send_busy: Spring::new(0.),
            receive_busy: Spring::new(0.),
            is_send_hovered: false,
            is_receive_hovered: false,
            sent_list: Follows::default(),
            received_list: Follows::default(),
            first_new: 0,
            #[cfg(debug_assertions)]
            pretend: None,
        }
    }

    /// Someone opened this screen. What's on it already moves with the screen, not by itself.
    pub fn opened(&mut self) {
        self.first_new = self.next_id;
    }

    /// Queues files and folders to send. A folder goes as one thing, with everything in it.
    pub fn add(&mut self, paths: &[PathBuf], cx: &mut Context<Self>) {
        self.forget_send_problem();
        for path in paths {
            let (Ok(about), Some(name)) = (std::fs::metadata(path), path.file_name()) else {
                self.cannot_send("That can’t be sent", cx);
                continue;
            };
            let name = name.to_string_lossy().into_owned();
            // How much is in a folder is found out later, because that can take a while.
            let (size, files) = if about.is_dir() {
                (0, Some(0))
            } else {
                (about.len(), None)
            };
            let id = self.insert(
                name,
                size,
                files,
                Direction::ToPhone,
                Status::Waiting,
                Some(path.clone()),
            );
            if about.is_dir() {
                self.look_through(id, path.clone(), cx);
            }
        }
        self.send_now(cx);
        cx.notify();
    }

    /// Finds out how much is in a folder, away from the screen. It isn't sent before that's
    /// known, and what was added after it waits too. When it's sent it's looked through again,
    /// because that can be much later.
    fn look_through(&mut self, id: u64, path: PathBuf, cx: &mut Context<Self>) {
        let look = async move { FolderToSend::look_through(&path) };
        let look = cx.background_executor().spawn(look);
        let looking = cx.spawn(async move |this, cx| {
            let found = look.await;
            let _ = this.update(cx, |this, cx| this.looked_through(id, found, cx));
        });
        self.looking.insert(id, looking);
    }

    fn looked_through(&mut self, id: u64, found: io::Result<FolderToSend>, cx: &mut Context<Self>) {
        self.looking.remove(&id);
        let name = self.phone_name();
        if let Some(transfer) = self.transfers.iter_mut().find(|transfer| transfer.id == id) {
            match found {
                Ok(folder) => {
                    transfer.size = folder.size();
                    transfer.files = Some(folder.files() as u32);
                }
                Err(error) => {
                    let reason = problem::words(error, During::Sending, &name);
                    transfer.status = Status::Failed { reason };
                }
            }
        }
        self.send_now(cx);
        cx.notify();
    }

    fn insert(
        &mut self,
        name: String,
        size: u64,
        files: Option<u32>,
        direction: Direction,
        status: Status,
        path: Option<PathBuf>,
    ) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        self.transfers.insert(
            0,
            Transfer {
                id,
                name,
                size,
                files,
                direction,
                status,
                path,
            },
        );
        id
    }

    /// "Choose files": the system's picker, and what's picked is sent.
    pub fn choose(&mut self, cx: &mut Context<Self>) {
        // The pickers of Windows and of Linux can't offer files and folders together. Asked for
        // both, they only offer folders, so there it's files, and a folder is dropped here.
        let choice = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: cx.can_select_mixed_files_and_dirs(),
            multiple: true,
            prompt: Some("Send".into()),
        });
        cx.spawn(async move |this, cx| {
            let choice = choice.await;
            this.update(cx, |this, cx| match choice {
                Ok(Ok(Some(paths))) => this.add(&paths, cx),
                Ok(Err(_)) => {
                    this.cannot_send("The file picker didn’t open. Drop files here", cx);
                }
                // Cancelled.
                _ => {}
            })
            .ok();
        })
        .detach();
    }

    /// Says why something can't be sent, for a few seconds.
    fn cannot_send(&mut self, why: &str, cx: &mut Context<Self>) {
        self.send_problem = Some(why.into());
        self.problem_fades = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(PROBLEM_STAYS).await;
            let _ = this.update(cx, |this, cx| {
                this.send_problem = None;
                cx.notify();
            });
        }));
        cx.notify();
    }

    fn forget_send_problem(&mut self) {
        self.send_problem = None;
        self.problem_fades = None;
    }

    fn all(&self, direction: Direction) -> impl Iterator<Item = &Transfer> {
        self.transfers
            .iter()
            .filter(move |transfer| transfer.direction == direction)
    }

    /// Removes what's done from one side.
    fn clear(&mut self, direction: Direction, cx: &mut Context<Self>) {
        self.transfers
            .retain(|transfer| transfer.direction != direction || !transfer.is_over());
        cx.notify();
    }

    /// Where the edge should be right now. Under "Reduce motion" (`is_still`) it doesn't follow the
    /// pointer.
    fn wanted_share(&self, is_dragging: bool, is_still: bool) -> f32 {
        let is_asking = self.question().is_some();
        if is_dragging {
            0.68
        } else if is_asking {
            0.36
        } else if !self.arriving.is_empty() && self.sending.is_none() {
            0.42
        } else if self.sending.is_some() && self.arriving.is_empty() {
            0.58
        } else if self.is_send_hovered && !is_still {
            0.54
        } else if self.is_receive_hovered && !is_still {
            0.46
        } else {
            0.5
        }
    }

    /// The first file that's on its way here, also while it waits for a yes.
    pub fn arriving(&self) -> Option<&Transfer> {
        let id = self.arriving.first()?.id;
        self.transfers.iter().find(|transfer| transfer.id == id)
    }

    /// The file that waits for a yes. If there are more, the oldest goes first.
    pub fn offer(&self) -> Option<&Transfer> {
        self.all(Direction::FromPhone)
            .filter(|transfer| transfer.status == Status::Asking)
            .last()
    }

    pub fn takes_without_asking(&self) -> bool {
        self.takes_without_asking
    }

    /// Writes down what the phone is allowed, with its fingerprint.
    fn remember_what_is_allowed(&self) {
        let Some(phone) = &self.phone else { return };
        let mut settings = Settings::load();
        let allowed = Allowed {
            take_without_asking: self.takes_without_asking,
            let_phone_control: self.lets_phone_control(),
        };
        settings.allow(phone.fingerprint, allowed);
        // If it can't be saved it still changes for now.
        let _ = settings.save();
    }

    /// The switch in Settings was clicked. It's remembered for this phone, for the next time it's
    /// connected.
    pub fn take_without_asking(&mut self, on: bool, cx: &mut Context<Self>) {
        // It's always about one phone, so without any it can't be on.
        self.takes_without_asking = on && self.has_phone();
        self.remember_what_is_allowed();
        cx.notify();
    }

    /// To start a sentence with.
    pub fn phone_name(&self) -> String {
        self.phone_or("Your phone")
    }

    /// The same for the middle of a sentence, where only a name has a capital.
    pub fn phone_in_text(&self) -> String {
        self.phone_or("your phone")
    }

    fn phone_or(&self, no_phone: &str) -> String {
        let phone = self.phone.as_ref();
        phone.map_or(no_phone.into(), |phone| phone.name.clone())
    }
}

impl Render for FilesScreen {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Material has two cards where this has the slanted edge.
        let theme = theme::of(window);
        if let Some(roles) = theme.material {
            return self
                .in_material(theme, roles, window, cx)
                .into_any_element();
        }
        let is_dragging = cx.has_active_drag();
        let wanted = self.wanted_share(is_dragging, cx.reduce_motion());
        let share = self.share.pull(wanted, window, cx);

        // This screen fills the pane, which ends 8px from the edges of the window.
        let window_size = room(window);
        let width = window_size.width / px(1.) - theme::EXPANDED - 8.;
        let height = window_size.height / px(1.) - super::PANE_TOP - 8.;
        let edge = width * share;

        let theme = theme::of(window);
        let send = self.send_side(theme, edge - LEAN - 10., height, is_dragging, window, cx);
        let receive = self.receive_side(theme, width - edge - LEAN - 10., height, window, cx);

        div()
            .relative()
            .size_full()
            .child(backdrop(theme, edge))
            .child(send.absolute().left_0().top_0())
            .child(receive.absolute().right_0().top_0())
            .into_any_element()
    }
}

/// The violet half and its slanted edge, with a lighter stripe along it.
fn backdrop(theme: &Theme, edge: f32) -> impl IntoElement + use<> {
    let (violet, stripe) = (theme.fill, theme.stripe);

    canvas(
        |_, _, _| {},
        move |area, _, window, _| {
            // A plain rectangle up to where the edge starts to lean, with the corners of the pane.
            let straight = window.pixel_snap(px(edge - LEAN));
            let corners = Corners {
                top_left: px(ROUND),
                bottom_left: px(ROUND),
                ..Default::default()
            };
            let left = Bounds::new(area.origin, size(straight, area.size.height));
            window.paint_quad(fill(left, violet).corner_radii(corners));

            // Leaning like the lines in the logo.
            let mut slant = |bottom: Range<Pixels>, top: Range<Pixels>, color| {
                let at = |x: Pixels, y: Pixels| area.origin + point(x, y);
                let mut path = PathBuilder::fill();
                path.move_to(at(top.start, px(0.)));
                path.line_to(at(top.end, px(0.)));
                path.line_to(at(bottom.end, area.size.height));
                path.line_to(at(bottom.start, area.size.height));
                path.close();
                if let Ok(path) = path.build() {
                    window.paint_path(path, color);
                }
            };
            let (bottom, top) = (px(edge - LEAN), px(edge + LEAN));
            slant(straight..bottom, straight..top, violet);
            let (near, far) = (px(5.), px(11.));
            slant(bottom + near..bottom + far, top + near..top + far, stripe);
        },
    )
    .absolute()
    .size_full()
}
