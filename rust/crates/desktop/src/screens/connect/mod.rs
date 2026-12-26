//! The only screen until a phone is connected: a QR code to scan, and phones on this network.

mod code;
mod nearby;
mod radar;

use std::io;
use std::net::IpAddr;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use gpui::{Context, EventEmitter, MouseButton, Task, Window, div, prelude::*, px};
use syncbridge_core::net::{
    Device, Error, Event, Found, Identity, Me, Paired, Search, Session, Side,
};
use syncbridge_core::{folders, user};

use super::problem::{self, During};
use crate::theme;
use crate::ui::window_drag_area;
use code::{Drawing, Showing};

/// How often to look for news from the background.
const CHECK_EVERY: Duration = Duration::from_millis(150);

/// How often to see if this computer is still on the same network.
const CHECK_NETWORK_EVERY: Duration = Duration::from_secs(2);

/// When the network can't be searched. On a Mac that's a permission, and `nearby.rs` has a button
/// for it. Linux has no such permission, so nobody knows why.
const BLOCKED: &str = if cfg!(target_os = "macos") {
    "SyncBridge isn’t allowed to use the local network yet"
} else {
    "SyncBridge can’t look for phones on this network. Scanning the code may still work"
};

/// The white card behind the QR code. It becomes the phone, so the window draws it.
pub const CARD: f32 = 224.;
/// From the top of this screen to the middle of the card.
pub const CARD_MIDDLE: f32 = 258.;
/// How tall everything on this screen is together.
pub const CONTENT: f32 = 640.;

/// A phone was connected or disconnected.
pub struct PhoneChanged;

/// Whether the phone is remembered couldn't be changed on the disk, and this is what to say about
/// it. This screen isn't there with a phone, so the window says it.
pub struct NotSaved(pub String);

pub struct ConnectScreen {
    title: String,
    /// Only while the window is open and no phone is connected.
    search: Option<Search>,
    found: Vec<Found>,
    /// Lets phones find this computer, just as long.
    findable: Option<Session>,
    /// The network can't be searched.
    is_blocked: bool,
    asking: Option<Asking>,
    showing: Option<Showing>,
    drawing: Option<Drawing>,
    has_network: bool,
    network_checked: Instant,
    /// What went wrong last time.
    problem: Option<String>,
    pub phone: Option<Device>,
    checking: Option<Task<()>>,
}

/// Pairing with a phone by comparing a number.
struct Asking {
    name: String,
    /// `None` when the phone found us and asked. Then `ConnectScreen::findable` does the talking.
    session: Option<Session>,
    /// To compare with the phone.
    number: Option<String>,
    /// We said yes, and now it's up to the phone.
    we_agree: bool,
}

impl EventEmitter<PhoneChanged> for ConnectScreen {}
impl EventEmitter<NotSaved> for ConnectScreen {}

impl ConnectScreen {
    pub fn new(first_name: Option<&str>) -> Self {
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
                Some(name) => format!("Scan to connect your phone, {name}"),
                None => "Scan to connect your phone".into(),
            },
            search: None,
            found: Vec::new(),
            findable: None,
            is_blocked: false,
            asking: None,
            showing: None,
            drawing: None,
            has_network: true,
            network_checked: Instant::now(),
            problem,
            phone,
            checking: None,
        }
    }

    /// Shows a code and starts searching. Called when the window opens.
    pub fn start(&mut self, cx: &mut Context<Self>) {
        if self.phone.is_some() || self.search.is_some() {
            return;
        }
        match Search::start(Side::Phone) {
            Ok(search) => self.search = Some(search),
            Err(_) => self.is_blocked = true,
        }
        self.be_findable(cx);
        self.show_code(cx);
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

    /// Stops everything. Called when the window closes, or when a phone is connected.
    pub fn stop(&mut self, cx: &mut Context<Self>) {
        self.search = None;
        self.checking = None;
        self.found.clear();
        let asking = self.asking.take().and_then(|asking| asking.session);
        for session in asking.into_iter().chain(self.findable.take()) {
            drop_later(session, cx);
        }
        self.hide_code(cx);
    }

    /// Lets phones on this network find this computer. Also starts over if it already did.
    fn be_findable(&mut self, cx: &mut Context<Self>) {
        if let Some(old) = self.findable.take() {
            drop_later(old, cx);
        }
        // Any free port will do, because the answer says which one it is.
        let anywhere = ([0, 0, 0, 0], 0).into();
        let session = me().and_then(|me| Session::be_found(me, Side::Computer, anywhere, list()?));
        match session {
            Ok(session) => self.findable = Some(session),
            Err(error) => self.went_wrong(error, None),
        }
    }

    /// Says what went wrong, with the name of the phone if it's known.
    fn went_wrong(&mut self, error: impl Into<Error>, phone: Option<&str>) {
        self.problem = Some(in_words(error, phone));
    }

    /// Catches up with what happened in the background.
    fn check(&mut self, cx: &mut Context<Self>) {
        if let Some(search) = &self.search {
            let (found, is_blocked) = (search.devices(), search.is_blocked());
            if (&found, is_blocked) != (&self.found, self.is_blocked) {
                (self.found, self.is_blocked) = (found, is_blocked);
                cx.notify();
            }
        }
        if self.network_checked.elapsed() > CHECK_NETWORK_EVERY {
            self.network_checked = Instant::now();
            self.check_address(cx);
        }

        let asking = self
            .asking
            .iter()
            .filter_map(|asking| asking.session.as_ref())
            .flat_map(Session::events);
        let asking: Vec<_> = asking.collect();
        for event in asking {
            match event {
                Event::Number { number, .. } => {
                    if let Some(asking) = &mut self.asking {
                        asking.number = Some(number);
                    }
                }
                Event::Paired(phone) => self.set_phone(phone, cx),
                Event::Failed(error) => {
                    let name = self.asking.as_ref().map(|asking| asking.name.clone());
                    self.cancel(cx);
                    self.went_wrong(error, name.as_deref());
                }
                _ => {}
            }
            cx.notify();
        }

        let findable: Vec<_> = self.findable.iter().flat_map(Session::events).collect();
        for event in findable {
            let is_theirs = |asking: &Asking| asking.session.is_none();
            match event {
                Event::Number { number, name } => {
                    if self.asking.is_none() {
                        self.problem = None;
                        self.asking = Some(Asking {
                            name,
                            session: None,
                            number: Some(number),
                            we_agree: false,
                        });
                    } else if let Some(findable) = &self.findable {
                        // Busy with another phone.
                        findable.answer(false);
                    }
                }
                Event::Paired(phone) => self.set_phone(phone, cx),
                // Someone can knock and leave again before there was anything to see.
                Event::Failed(error) if self.asking.as_ref().is_some_and(is_theirs) => {
                    let name = self.asking.take().map(|asking| asking.name);
                    self.went_wrong(error, name.as_deref());
                }
                _ => continue,
            }
            cx.notify();
        }

        let showing = self
            .showing
            .iter()
            .flat_map(|showing| showing.session.events());
        let showing: Vec<_> = showing.collect();
        for event in showing {
            match event {
                Event::Code(code) => self.draw_code(code),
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
    }

    fn set_phone(&mut self, phone: Device, cx: &mut Context<Self>) {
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
        cx.emit(PhoneChanged);
    }

    fn ask(&mut self, phone: &Found, cx: &mut Context<Self>) {
        self.cancel(cx);
        self.problem = None;
        let session = me().and_then(|me| Session::ask(me, phone.clone(), list()?));
        match session {
            Ok(session) => {
                self.asking = Some(Asking {
                    name: phone.name.clone(),
                    session: Some(session),
                    number: None,
                    we_agree: false,
                });
            }
            Err(error) => self.went_wrong(error, Some(&phone.name)),
        }
        cx.notify();
    }

    fn agree(&mut self, cx: &mut Context<Self>) {
        if let Some(asking) = &mut self.asking {
            if let Some(session) = asking.session.as_ref().or(self.findable.as_ref()) {
                session.answer(true);
            }
            asking.we_agree = true;
            cx.notify();
        }
    }

    fn cancel(&mut self, cx: &mut Context<Self>) {
        match self.asking.take() {
            Some(Asking {
                session: Some(session),
                ..
            }) => drop_later(session, cx),
            // A yes can't be taken back, except by hanging up.
            Some(asking) if asking.we_agree => self.be_findable(cx),
            Some(_) => {
                if let Some(findable) = &self.findable {
                    findable.answer(false);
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
                self.problem = None;
                self.drawing = None;
                cx.emit(PhoneChanged);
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

    /// Connects a phone that doesn't exist, to try the interface without one. Nothing is saved, so
    /// it's gone after a restart.
    #[cfg(debug_assertions)]
    fn connect_pretend_phone(&mut self, cx: &mut Context<Self>) {
        match crate::pretend::device() {
            Ok(phone) => {
                self.stop(cx);
                self.phone = Some(phone);
                cx.emit(PhoneChanged);
            }
            Err(error) => self.went_wrong(error, None),
        }
    }

    /// Only in debug builds.
    #[cfg(debug_assertions)]
    fn pretend_button(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        div().absolute().left(px(14.)).bottom(px(10.)).child(
            crate::ui::button("Debug: connect a pretend phone")
                .on_click(cx.listener(|this, _, _, cx| this.connect_pretend_phone(cx))),
        )
    }

    /// Whether anything is being looked for right now. With a number on the screen, it was found.
    fn is_looking(&self) -> bool {
        let has_number = |asking: &Asking| asking.number.is_some();
        self.has_network && !self.is_blocked && !self.asking.as_ref().is_some_and(has_number)
    }

    fn text(&self) -> (String, String) {
        if let Some(phone) = &self.phone {
            return (format!("Connected to {}", phone.name), String::new());
        }
        if let Some(asking) = &self.asking {
            let name = &asking.name;
            return match &asking.number {
                None => (format!("Connecting to {name}"), String::new()),
                Some(number) if asking.we_agree => (
                    "Now say yes on your phone".into(),
                    format!("It should show {number}"),
                ),
                Some(number) => (
                    format!("Does {name} show {number}?"),
                    "If it shows another number, say no".into(),
                ),
            };
        }
        let caption = if !self.has_network {
            "Connect this computer to Wi-Fi first".into()
        } else if let Some(problem) = &self.problem {
            problem.clone()
        } else if self.is_blocked {
            BLOCKED.into()
        } else {
            "Open SyncBridge on your phone, on the same Wi-Fi".into()
        };
        (self.title.clone(), caption)
    }
}

impl Render for ConnectScreen {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = theme::light();
        let (title, caption) = self.text();
        let is_copied = self
            .drawing
            .as_ref()
            .is_some_and(|drawing| drawing.copied.is_some());

        let screen = window_drag_area();
        #[cfg(debug_assertions)]
        let screen = screen.when(self.phone.is_none(), |screen| {
            screen.child(self.pretend_button(cx))
        });

        screen
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .pt(px(CARD_MIDDLE - radar::REACH / 2.))
            .child(radar::radar(self.is_looking()))
            .child(div().mt(px(14.)).text_size(px(20.)).child(title))
            .child(div().h(px(21.)).text_color(theme.frame_text).child(caption))
            .child(self.below(cx))
            .when(self.showing.is_some() && self.drawing.is_some(), |screen| {
                screen.child(
                    div()
                        .id("copy-link")
                        .absolute()
                        .right(px(18.))
                        .bottom(px(14.))
                        .text_size(px(12.))
                        .text_color(theme.frame_text)
                        .hover(|link| link.text_color(theme.accent))
                        .cursor_pointer()
                        .child(if is_copied { "Copied" } else { "Copy link" })
                        // Keep a press here from dragging the window.
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .on_click(cx.listener(|this, _, _, cx| this.copy_link(cx))),
                )
            })
    }
}

/// What went wrong with connecting a phone. Whoever scanned the code has no name yet.
fn in_words(error: impl Into<Error>, phone: Option<&str>) -> String {
    problem::words(error, During::Pairing, phone.unwrap_or("Your phone"))
}

/// Saying goodbye to a phone can take a moment, so don't hold up the window for it.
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

/// Remembers this phone and no other.
fn remember(phone: Option<Device>) -> io::Result<()> {
    remember_in(&list()?, phone)
}

fn remember_in(path: &Path, phone: Option<Device>) -> io::Result<()> {
    load_or_put_aside(path)?.0.replace(phone)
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
