//! How each permission stands right now, for every screen that shows it. While the big window is
//! open the system is asked again and again, away from the screen, because it tells nobody when
//! someone changes something in System Settings.

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use gpui::{Context, EventEmitter, Task};

use super::firewall::{self, Asked as AskedFirewall, Found, Kind, Outcome, Stands};
use super::{Permission, Seen, State, local_network};
use crate::alerts;
use crate::screens::problem::{self, During};
use crate::settings::Settings;
use crate::startup;

const LOOK_EVERY: Duration = Duration::from_secs(2);
/// The Share menu is asked about every so many looks, because that starts a program each time. It's
/// also asked about whenever the window comes to the front, as after System Settings.
const SHARE_MENU_EVERY: usize = 5;
/// The same for the firewall on Linux, and it's looked at right after it was asked.
const FIREWALL_EVERY: usize = 5;

/// Something came from the Share menu. If macOS can't say whether the extension is switched on, then
/// it surely was.
static SHARE_MENU_WORKS: AtomicBool = AtomicBool::new(false);

pub fn share_menu_works() {
    SHARE_MENU_WORKS.store(true, Ordering::Relaxed);
}

pub struct Known {
    asked: Asked,
    /// What macOS says about the Share menu.
    share_menu: State,
    /// What the search for phones saw, and whether one was heard.
    seen: Seen,
    /// SyncBridge opens when the computer starts, as far as its own entry goes.
    opens_at_start: bool,
    /// Why that couldn't be changed the last time.
    problem: Option<String>,
    /// The system has answered at least once. Before that nothing is known, which isn't the
    /// same as "not allowed". The Share menu is asked by itself, because that takes longer.
    has_looked: bool,
    share_menu_looked: bool,
    /// macOS showed its question about controlling this computer.
    has_asked_for_control: bool,
    /// "Show me one" was pressed, about the phone with this name, and macOS hasn't let anything
    /// through yet.
    example: Option<String>,
    /// On Linux: which firewall is on and whether it lets SyncBridge in, and how asking it went.
    firewall: Found,
    firewall_asked: AskedFirewall,
    /// ufw said that it let SyncBridge through. It tells nobody what it lets in, so that's kept.
    firewall_said_yes: bool,
    /// Pairing had to move to another port, because another program has SyncBridge's own.
    port_taken: bool,
    /// The command for the firewall was copied, since the line last changed.
    has_copied: bool,
    looking: Option<Task<()>>,
}

/// "Try again" was pressed where another program is in SyncBridge's way: whoever shows the code
/// asks for the usual ports once more.
pub struct TryPorts;

impl EventEmitter<TryPorts> for Known {}

/// What the system answers. All of it can take a moment.
#[derive(Clone, Copy, PartialEq)]
struct Asked {
    notifications: State,
    banners: State,
    accessibility: State,
    login: State,
}

impl Asked {
    fn nothing() -> Self {
        Self {
            notifications: State::Unknown,
            banners: State::Unknown,
            accessibility: State::Unknown,
            login: State::Unknown,
        }
    }

    #[cfg(target_os = "macos")]
    fn now() -> Self {
        Self {
            notifications: Permission::Notifications.state(),
            banners: Permission::Banners.state(),
            accessibility: Permission::Accessibility.state(),
            login: Permission::OpenAtLogin.state(),
        }
    }

    /// Nothing has to be allowed on Linux.
    #[cfg(not(any(target_os = "macos", windows)))]
    fn now() -> Self {
        Self::nothing()
    }

    #[cfg(windows)]
    fn now() -> Self {
        Self::on_windows()
    }

    /// Windows only says whether someone switched off opening SyncBridge when it starts. It's also
    /// built for the tests elsewhere: see `crate::windows`.
    #[cfg(any(windows, test))]
    fn on_windows() -> Self {
        use crate::windows::run_key;

        Self {
            login: super::login_on_windows(run_key::is_on(), run_key::is_switched_off()),
            ..Self::nothing()
        }
    }
}

/// What becomes of the example that someone asked to see.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Example {
    Waits,
    Shows,
    IsOver,
}

/// What macOS says counts, because the extension can be switched off after it was used.
fn share_menu(says: State, has_worked: bool) -> State {
    match says {
        State::Unknown if has_worked => State::Granted,
        says => says,
    }
}

/// Whether ufw is to be taken at its word from now on: it was asked, and it said yes.
/// firewalld says by itself how it stands, every time.
fn says_yes(kind: Kind, outcome: Outcome) -> bool {
    kind == Kind::Ufw && outcome == Outcome::Done
}

fn example(notifications: State) -> Example {
    match notifications {
        State::Granted => Example::Shows,
        State::Refused | State::NotGranted => Example::IsOver,
        State::NotAsked | State::Unknown => Example::Waits,
    }
}

impl Known {
    pub fn new() -> Self {
        Self {
            asked: Asked::nothing(),
            share_menu: State::Unknown,
            seen: Seen::nothing(),
            opens_at_start: startup::is_on(),
            problem: None,
            has_looked: false,
            // Only macOS has one to ask about.
            share_menu_looked: !cfg!(target_os = "macos"),
            has_asked_for_control: Settings::load().asked_for_control,
            example: None,
            firewall: Found::NotYet,
            firewall_asked: AskedFirewall::NotYet,
            firewall_said_yes: Settings::load().firewall_lets_in,
            port_taken: false,
            has_copied: false,
            looking: None,
        }
    }

    pub fn state(&self, permission: Permission) -> State {
        match permission {
            Permission::LocalNetwork => local_network(self.seen),
            Permission::Notifications => self.asked.notifications,
            Permission::Banners => self.asked.banners,
            Permission::Accessibility => self.asked.accessibility,
            Permission::ShareMenu => {
                share_menu(self.share_menu, SHARE_MENU_WORKS.load(Ordering::Relaxed))
            }
            Permission::OpenAtLogin => self.asked.login,
        }
    }

    pub fn opens_at_start(&self) -> bool {
        self.opens_at_start
    }

    /// Whether every question to the system has come back at least once since the app
    /// started, the slower one about the Share menu too. Before that, what isn't known yet
    /// would look like something that isn't allowed.
    pub fn has_answers(&self) -> bool {
        let firewall_looked = !firewall::is_here() || self.firewall != Found::NotYet;
        self.has_looked && self.share_menu_looked && firewall_looked
    }

    pub fn problem(&self) -> Option<&str> {
        self.problem.as_deref()
    }

    pub fn has_asked_for_control(&self) -> bool {
        self.has_asked_for_control
    }

    /// Whether the local network can't be searched, for the Connect screen. Permissions says the
    /// same, from the same. On Linux it's whether a firewall is known to keep the phone out.
    pub fn is_blocked(&self) -> bool {
        if firewall::is_here() {
            return firewall::is_shut(self.firewall, self.firewall());
        }
        self.state(Permission::LocalNetwork) == State::NotGranted
    }

    /// How the firewall stands towards SyncBridge, on Linux. With ufw, which doesn't tell, it
    /// counts that it said yes once, or that a phone is heard.
    pub fn firewall(&self) -> Stands {
        let trusted = self.firewall_said_yes || self.seen.has_heard;
        firewall::stands(self.firewall, self.firewall_asked, trusted, self.port_taken)
    }

    /// Whether the command for the firewall was copied, so its button can say so.
    pub fn has_copied(&self) -> bool {
        self.has_copied
    }

    pub fn copied_command(&mut self, cx: &mut Context<Self>) {
        self.has_copied = true;
        cx.notify();
    }

    /// Asks the firewall to let SyncBridge through. The desktop shows its own password window,
    /// and the line says that it waits until that's answered.
    pub fn ask_firewall(&mut self, cx: &mut Context<Self>) {
        let Some(kind) = self.firewall.kind() else {
            return;
        };
        if self.firewall_asked == AskedFirewall::Waiting {
            return;
        }
        self.firewall_asked = AskedFirewall::Waiting;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let ask = async move { (firewall::ask(kind), firewall::look()) };
            let (outcome, found) = cx.background_executor().spawn(ask).await;
            let _ = this.update(cx, |this, cx| {
                this.firewall_answered(kind, outcome, found, cx)
            });
        })
        .detach();
    }

    fn firewall_answered(
        &mut self,
        kind: Kind,
        outcome: Outcome,
        found: Found,
        cx: &mut Context<Self>,
    ) {
        (self.firewall, self.firewall_asked) = (found, outcome.leaves());
        self.has_copied = false;
        if says_yes(kind, outcome) && !self.firewall_said_yes {
            self.firewall_said_yes = true;
            // A pretended yes is over when the app quits.
            if firewall::is_pretended() {
                return cx.notify();
            }
            let mut settings = Settings::load();
            settings.firewall_lets_in = true;
            // If it can't be saved, the line asks once more after the next start.
            let _ = settings.save();
        }
        cx.notify();
    }

    fn firewall_found(&mut self, found: Found, cx: &mut Context<Self>) {
        if self.firewall != found {
            self.firewall = found;
            self.has_copied = false;
            cx.notify();
        }
    }

    /// Whether pairing had to move to another port than SyncBridge's own.
    pub fn port_taken(&mut self, taken: bool, cx: &mut Context<Self>) {
        if self.port_taken != taken {
            self.port_taken = taken;
            cx.notify();
        }
    }

    /// "Try again" where another program is in the way. The line stays as it is until the
    /// usual port was got.
    pub fn try_ports(&mut self, cx: &mut Context<Self>) {
        cx.emit(TryPorts);
    }

    pub fn seen(&self) -> Seen {
        self.seen
    }

    /// Shows what an alert looks like. The first one makes macOS ask, and macOS throws it away,
    /// because it comes before the answer. So once someone says yes there, it's shown again.
    pub fn show_example(&mut self, phone: String, cx: &mut Context<Self>) {
        alerts::show_one(&phone, cx);
        self.example = Some(phone);
        self.keep_looking(cx);
        cx.notify();
    }

    fn go_on_with_example(&mut self, cx: &mut Context<Self>) {
        match example(self.asked.notifications) {
            Example::Waits => {}
            Example::Shows => {
                if let Some(phone) = self.example.take() {
                    alerts::show_one(&phone, cx);
                }
            }
            Example::IsOver => self.example = None,
        }
    }

    /// Looks right now, and from then on every other second.
    pub fn keep_looking(&mut self, cx: &mut Context<Self>) {
        self.looking = Some(cx.spawn(async move |this, cx| {
            for turn in 0.. {
                let look = cx.background_executor().spawn(async {
                    // The entry is a small file.
                    (Asked::now(), startup::is_on())
                });
                let (asked, opens_at_start) = look.await;
                let told = this.update(cx, |this, cx| {
                    let is_first = !std::mem::replace(&mut this.has_looked, true);
                    if is_first || (asked, opens_at_start) != (this.asked, this.opens_at_start) {
                        (this.asked, this.opens_at_start) = (asked, opens_at_start);
                        cx.notify();
                    }
                    this.go_on_with_example(cx);
                });
                if told.is_err() {
                    return;
                }
                // Only Linux has a firewall that asks nobody. Looking starts its tool.
                if firewall::is_here() && turn % FIREWALL_EVERY == 0 {
                    let found = cx.background_executor().spawn(async { firewall::look() });
                    let found = found.await;
                    let _ = this.update(cx, |this, cx| this.firewall_found(found, cx));
                }
                // By itself, because it takes longer than the others.
                #[cfg(target_os = "macos")]
                if turn % SHARE_MENU_EVERY == 0 {
                    let ask = async { Permission::ShareMenu.state() };
                    let says = cx.background_executor().spawn(ask).await;
                    let _ = this.update(cx, |this, cx| {
                        let is_first = !std::mem::replace(&mut this.share_menu_looked, true);
                        if is_first || this.share_menu != says {
                            this.share_menu = says;
                            cx.notify();
                        }
                    });
                }
                cx.background_executor().timer(LOOK_EVERY).await;
            }
        }));
    }

    /// Nobody is looking at the window.
    pub fn stop_looking(&mut self) {
        self.looking = None;
        self.example = None;
    }

    /// What happened on the network.
    pub fn network(&mut self, seen: Seen, cx: &mut Context<Self>) {
        if self.seen != seen {
            self.seen = seen;
            cx.notify();
        }
    }

    /// Makes macOS show its own question about controlling this computer. It does that once.
    pub fn ask_for_control(&mut self, cx: &mut Context<Self>) {
        #[cfg(target_os = "macos")]
        cx.background_executor()
            .spawn(async { super::accessibility::ask() })
            .detach();
        self.has_asked_for_control = true;
        let mut settings = Settings::load();
        settings.asked_for_control = true;
        // If it can't be saved, it's asked again after the next start.
        let _ = settings.save();
        cx.notify();
    }

    pub fn open_at_start(&mut self, on: bool, cx: &mut Context<Self>) {
        let problem = startup::set(on).err();
        self.problem = problem.map(|error| problem::words(error, During::Saving, "Your phone"));
        // Not what was asked for, but what the system will do.
        self.opens_at_start = startup::is_on();
        self.keep_looking(cx);
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_share_menu_says_what_macos_says() {
        assert_eq!(share_menu(State::Granted, false), State::Granted);
        assert_eq!(share_menu(State::NotGranted, true), State::NotGranted);
        // macOS couldn't say, but something came from it.
        assert_eq!(share_menu(State::Unknown, true), State::Granted);
        assert_eq!(share_menu(State::Unknown, false), State::Unknown);
    }

    /// With something that keeps values like the registry does in Windows' place.
    #[cfg(not(windows))]
    #[test]
    fn windows_is_only_asked_about_opening_at_the_start() {
        let asked = Asked::on_windows();
        // SyncBridge's own line isn't there, and the rest can't be known.
        assert!(asked.login == State::NotAsked);
        assert!(asked.notifications == State::Unknown && asked.accessibility == State::Unknown);
    }

    #[test]
    fn only_the_yes_of_ufw_is_kept() {
        // firewalld is asked how it stands every time.
        assert!(says_yes(Kind::Ufw, Outcome::Done));
        assert!(!says_yes(Kind::Ufw, Outcome::Refused));
        assert!(!says_yes(Kind::Firewalld, Outcome::Done));
    }

    #[test]
    fn the_example_comes_once_macos_lets_it() {
        // macOS's question is still open.
        assert_eq!(example(State::NotAsked), Example::Waits);
        assert_eq!(example(State::Granted), Example::Shows);
        // Nothing comes hours later, after someone changed their mind.
        assert_eq!(example(State::Refused), Example::IsOver);
    }
}
