use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui::{
    AnyWindowHandle, App, BoxShadow, Context, DispatchPhase, Div, DragMoveEvent, Entity,
    EventEmitter, ExternalPaths, FocusHandle, Focusable, KeyDownEvent, MouseDownEvent,
    PlatformInput, Role, Task, Window, WindowId, canvas, div, point, prelude::*, px,
};
use syncbridge_core::net::Answer;
use syncbridge_core::{Phone, user};

use crate::about;
use crate::alerts::{self, LowBattery};
use crate::permissions::{Known, Permission, Seen, TryPorts};
use crate::screens::permissions::{
    FirstLook, OnPressed, Pressed, allowed_of, first_lines, first_rows, has_page, known_missing,
    next_line,
};
use crate::screens::{
    AddressAnswered, Again, AlertArrived, AlertGone, AlertsAnswered, AskForAlerts, AskToDisconnect,
    CARD, CARD_MIDDLE, CONTENT, ClipArrived, ClipCopied, ClipNotSent, ClipReached, ClipboardScreen,
    CloseAlert, ConnectScreen, FilesScreen, GoTo, NotSaved, NotificationsScreen, OpenOnPhone,
    PhoneChanged, PhoneDetails, PhoneForgot, PhoneSeen, PictureArrived, PictureCopied,
    READABLE_AFTER, ReachChanged, RemoteChanged, RemoteScreen, RingChanged, Screen, SendAsFile,
    SettingsScreen, Stage, SyncChanged, Whereabouts, WhereaboutsChanged,
};
use crate::settings::Settings;
use crate::sidebar::{Highlight, TURNING, row_top};
use crate::theme::{self, EXPANDED, Theme};
use crate::ui::{
    Follows, Motion, NextControl, PreviousControl, Spring, Type, between, button, card_to_phone,
    danger_button, during, follow_reduce_motion, follow_tab, follow_window, on, primary_button,
    room, stay_inside, title_bar,
};

/// The hint after pressing the quit shortcut once.
pub const PRESS_AGAIN: &str = if cfg!(target_os = "macos") {
    "Press ⌘Q again to quit"
} else {
    "Press Ctrl+Q again to quit"
};
/// How to end the remote, which works in any app. Where no program can see Esc, as on Linux
/// under Wayland, it's SyncBridge's own switch.
fn stop_it() -> &'static str {
    if crate::remote::esc_stops() {
        "Press Esc twice to stop"
    } else {
        "Switch it off in SyncBridge to stop"
    }
}
/// How long there is to read that the phone took over.
const REMOTE_STAYS: Duration = Duration::from_secs(6);
/// How long there is to read what went wrong.
const PROBLEM_STAYS: Duration = Duration::from_secs(10);

/// How long the QR code takes to become the phone in the sidebar.
const CONNECTING: Duration = Duration::from_millis(900);
const FADE: Duration = Duration::from_millis(220);
/// How often the phone hears about this computer again.
const TELL_AGAIN: Duration = Duration::from_secs(60);

/// The phone in `SyncBridge::phone` changed, or whether it's here.
pub struct PhoneStatus;

/// The whole app: what's open, and how the sidebar looks. It outlives its window.
pub struct SyncBridge {
    pub screen: Screen,
    /// Where the screens are while one takes the place of another.
    pub stage: Stage,
    /// Where the highlight in the sidebar is, from the top of the window.
    highlight: Spring,
    pub connect: Entity<ConnectScreen>,
    pub files: Entity<FilesScreen>,
    pub clipboard: Entity<ClipboardScreen>,
    pub notifications: Entity<NotificationsScreen>,
    pub remote: Entity<RemoteScreen>,
    pub settings: Entity<SettingsScreen>,
    /// How each permission stands.
    known: Entity<Known>,
    /// How full the phone's battery is, from 0 to 100, and whether it's charging. `None` until
    /// the phone says, and while it's away.
    pub phone_battery: Option<(u8, bool)>,
    /// Whether it was said already that the phone's battery is low.
    low_battery: LowBattery,
    /// The big window, while it's open.
    window: Option<AnyWindowHandle>,
    /// Whether the panel under the icon is open. Then someone is looking too, without the window.
    panel_is_open: bool,
    /// The connected phone. Without one, there's only the screen to connect it.
    pub phone: Option<Phone>,
    /// Also after disconnecting, so that its name can fade out.
    pub last_phone: Option<Phone>,
    /// The phone that disconnected this computer, by name, until another one is connected.
    pub left: Option<String>,
    connected: Motion,
    /// Settings, over the screen to connect a phone.
    alone: Motion,
    /// The phone is paired, but it can't be reached.
    away: Motion,
    /// The same for the phone's shape in Material's sidebar, which turns into another one.
    turned: Motion,
    /// The question before disconnecting.
    question: Motion,
    /// What isn't allowed yet, over the window, once: for someone who had SyncBridge before
    /// the first start.
    welcome: Motion,
    /// The first start, while it's due: see `First`.
    first: Option<First>,
    /// The switch on its page for starting with the computer. It's on, and only applied with
    /// "Done": someone who switches it off first never has anything registered.
    first_starts: bool,
    /// Whether SyncBridge may use the network. Not before "Continue" on the local network's
    /// line or "Done" at the first start, so that the system's own question never comes
    /// before anything was said.
    uses_network: bool,
    /// The drawing of the first start: which line it's about, and since when it plays.
    first_scene: Option<(Option<Permission>, Instant)>,
    /// For someone who had SyncBridge before: what was known not to be allowed when every
    /// answer of the system's had come. The page lists exactly these until "Done", so a line
    /// that's allowed since stays with its tick, and nothing leaves under the pointer.
    first_settled: Option<Vec<Permission>>,
    /// The lines whose button was pressed on the page. They count as answered.
    first_asked: Vec<Permission>,
    /// Since when the page of the first start is up in the window, and whether it was when
    /// the window was last drawn. It takes no press right after it appeared or came back.
    first_since: Option<Instant>,
    first_was_up: bool,
    quit_hint: Motion,
    /// A few words over the bottom of the window, for a moment: what went wrong with remembering
    /// the phone, or that it controls this computer.
    said: String,
    said_shown: Motion,
    said_fades: Option<Task<()>>,
    /// Those words are about the remote, so they go when it's over.
    is_saying_who_controls: bool,
    /// The window's own. It has the focus while no control has it.
    focus: FocusHandle,
    /// The two answers to the question before disconnecting.
    disconnects: FocusHandle,
    stays: FocusHandle,
    /// Everything on the Permissions that are over the window.
    welcoming: FocusHandle,
    welcome_list: Follows,
}

impl EventEmitter<PhoneStatus> for SyncBridge {}

impl Focusable for SyncBridge {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl SyncBridge {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let first_name = user::first_name();
        let first_name = first_name.as_deref();
        let known = cx.new(|_| Known::new());
        let connect = cx.new(|_| ConnectScreen::new(first_name, known.clone()));
        cx.observe(&connect, |this, connect, cx| {
            // A phone asks to connect, and that can only be answered there.
            if this.is_settings_alone() && connect.read(cx).is_asking() {
                this.open(Screen::Files, cx);
            }
            // `is_asking` changes with it, and the menus follow that.
            cx.notify();
        })
        .detach();
        cx.subscribe(&connect, |this, _, why: &PhoneChanged, cx| {
            this.update_phone(*why, cx);
        })
        .detach();
        cx.subscribe(&connect, |this, _, problem: &NotSaved, cx| {
            this.is_saying_who_controls = false;
            this.say(problem.0.clone(), PROBLEM_STAYS, cx)
        })
        .detach();
        let files = cx.new(|_| FilesScreen::new());
        cx.subscribe(&files, |this, _, seen: &PhoneSeen, cx| {
            this.phone_seen(seen, cx)
        })
        .detach();
        cx.subscribe(&files, |this, _, forgot: &PhoneForgot, cx| {
            this.phone_forgot(forgot, cx)
        })
        .detach();
        cx.subscribe(&files, |this, _, _: &RemoteChanged, cx| {
            this.remote_changed(cx)
        })
        .detach();
        cx.subscribe(&files, |this, _, _: &WhereaboutsChanged, cx| {
            this.whereabouts_changed(cx)
        })
        .detach();
        let clipboard = cx.new(|cx| ClipboardScreen::new(first_name, cx));
        cx.subscribe(&files, |this, _, arrived: &ClipArrived, cx| {
            let text = arrived.text.clone();
            // Or by now: the phone may have taken over right after sending it.
            let is_controlled = arrived.is_controlled || this.files.read(cx).is_controlled();
            this.clipboard
                .update(cx, |clips, cx| clips.arrived(text, is_controlled, cx));
        })
        .detach();
        cx.subscribe(&files, |this, _, reached: &ClipReached, cx| {
            this.clipboard
                .update(cx, |clips, cx| clips.reached(reached.0, cx));
        })
        .detach();
        cx.subscribe(&files, |this, _, missed: &ClipNotSent, cx| {
            this.clipboard.update(cx, |clips, cx| {
                clips.not_sent(missed.id, missed.reason.clone(), cx)
            });
        })
        .detach();
        cx.subscribe(&files, |this, _, arrived: &PictureArrived, cx| {
            let picture = arrived.picture.clone();
            // Or by now: the phone may have taken over right after sending it.
            let is_controlled = arrived.is_controlled || this.files.read(cx).is_controlled();
            this.clipboard
                .update(cx, |clips, _| clips.picture_arrived(picture, is_controlled));
        })
        .detach();
        cx.subscribe(&files, |this, _, answered: &AddressAnswered, cx| {
            let (id, answer) = (answered.id, answered.answer);
            this.clipboard
                .update(cx, |clips, cx| clips.address_answered(id, answer, cx));
        })
        .detach();
        // The button under the phone, and the lines of the icon's menu.
        cx.subscribe(&files, |_, _, _: &RingChanged, cx| {
            cx.emit(PhoneStatus);
            cx.notify();
        })
        .detach();
        // What needs the phone at this moment can only be pressed while there's a connection.
        cx.subscribe(&files, |this, _, _: &ReachChanged, cx| {
            let is_reached = this.files.read(cx).is_connected();
            this.notifications
                .update(cx, |list, cx| list.phone_is_reached(is_reached, cx));
            cx.emit(PhoneStatus);
            cx.notify();
        })
        .detach();
        let notifications = cx.new(|cx| NotificationsScreen::new(known.clone(), cx));
        cx.subscribe(&files, |this, _, arrived: &AlertArrived, cx| {
            let alert = arrived.0.clone();
            let is_looking = this.window.is_some() && this.screen == Screen::Notifications;
            this.notifications
                .update(cx, |list, cx| list.arrived(alert, is_looking, cx));
        })
        .detach();
        cx.subscribe(&files, |this, _, gone: &AlertGone, cx| {
            this.notifications
                .update(cx, |list, cx| list.gone(&gone.0, cx));
        })
        .detach();
        // The number beside its name in the sidebar.
        cx.observe(&notifications, |_, _, cx| cx.notify()).detach();
        cx.subscribe(&files, |this, _, details: &PhoneDetails, cx| {
            this.phone_battery = details.0.battery;
            this.say_if_battery_is_low(cx);
            let (shows, can) = (details.0.alerts_on, details.0.can);
            this.notifications.update(cx, |list, cx| {
                list.phone_says(shows, cx);
                list.phone_closes(can.close_alerts, cx);
            });
            this.clipboard
                .update(cx, |clips, cx| clips.phone_can(can, cx));
            // The icon's menu goes by what the phone can do.
            cx.emit(PhoneStatus);
            cx.notify();
        })
        .detach();
        cx.subscribe(&notifications, |this, _, close: &CloseAlert, cx| {
            let key = close.0.clone();
            let was_told = this.files.read(cx).close_alert(key.clone());
            this.notifications
                .update(cx, |list, cx| list.closed(&key, was_told, cx));
        })
        .detach();
        cx.subscribe(&notifications, |this, _, _: &AskForAlerts, cx| {
            if !this.files.read(cx).ask_alerts() {
                this.notifications.update(cx, |list, cx| {
                    list.answered(Answer::Away, Duration::ZERO, cx);
                });
            }
        })
        .detach();
        cx.subscribe(&files, |this, _, answered: &AlertsAnswered, cx| {
            this.notifications.update(cx, |list, cx| {
                list.answered(answered.answer, answered.wait, cx);
            });
        })
        .detach();
        let remote = cx.new(|cx| RemoteScreen::new(files.clone(), known.clone(), cx));
        let settings = cx.new(|cx| {
            let (clipboard, notifications) = (clipboard.clone(), notifications.clone());
            SettingsScreen::new(clipboard, notifications, files.clone(), known.clone(), cx)
        });
        cx.subscribe(&settings, |this, _, go: &GoTo, cx| this.open(go.0, cx))
            .detach();
        // Permissions over the window follow what's known.
        cx.observe(&known, |this, _, cx| {
            // The system answered: for someone who had SyncBridge before, that decides
            // whether there's anything to show, whoever is looking, the panel too.
            this.settle_first(cx);
            cx.notify();
        })
        .detach();
        // "Try again" where another program had one of SyncBridge's ports.
        cx.subscribe(&known, |this, _, _: &TryPorts, cx| {
            this.connect
                .update(cx, |connect, cx| connect.take_ports_again(cx));
        })
        .detach();
        cx.subscribe(&settings, |this, _, _: &AskToDisconnect, cx| {
            this.ask_to_disconnect(true, cx)
        })
        .detach();
        cx.subscribe(&clipboard, |this, _, copied: &ClipCopied, cx| {
            let text = copied.0.clone();
            // It's only listed if it could be sent. While the phone is away, nothing is.
            let sent_as = this.files.read(cx).send_clip(text.clone());
            this.clipboard.update(cx, |clips, cx| match sent_as {
                Some(sent_as) => clips.sent(text, sent_as, cx),
                None => clips.missed(&text, cx),
            });
        })
        .detach();
        cx.subscribe(&clipboard, |this, _, copied: &PictureCopied, cx| {
            let sent_as = this.files.read(cx).send_picture(copied.picture.clone());
            let clip = copied.clip;
            this.clipboard
                .update(cx, |clips, cx| clips.picture_went(clip, sent_as, cx));
        })
        .detach();
        cx.subscribe(&clipboard, |this, _, open: &OpenOnPhone, cx| {
            let (clip, address) = (open.clip, open.address.clone());
            let files = this.files.clone();
            let id = files.update(cx, |files, cx| files.offer_address(address, false, cx));
            this.clipboard
                .update(cx, |clips, cx| clips.address_offered(clip, id, cx));
        })
        .detach();
        // The icon's menu only looks at what's copied while that's synced.
        cx.subscribe(&clipboard, |_, _, _: &SyncChanged, cx| cx.emit(PhoneStatus))
            .detach();
        // It goes the way files go, and Files is where to see how.
        cx.subscribe(&clipboard, |this, _, file: &SendAsFile, cx| {
            let file = file.0.clone();
            this.files.update(cx, |files, cx| files.add(&[file], cx));
        })
        .detach();
        let chosen = Settings::load();
        let had_before = crate::screens::connect::was_paired() || chosen.saw_permissions;
        let first = first_due(chosen.saw_first_start, had_before, has_page());
        let mut this = Self {
            screen: Screen::Files,
            stage: Stage::showing(Screen::Files),
            highlight: Spring::new(row_top(Screen::Files, 0., false)),
            connect,
            files,
            clipboard,
            notifications,
            remote,
            settings,
            known,
            phone_battery: None,
            low_battery: LowBattery::default(),
            window: None,
            panel_is_open: false,
            phone: None,
            last_phone: None,
            left: None,
            connected: Motion::new(false, CONNECTING),
            alone: Motion::new(false, FADE),
            away: Motion::new(false, FADE),
            turned: Motion::new(false, TURNING),
            question: Motion::new(false, FADE),
            welcome: Motion::new(false, FADE),
            first,
            first_starts: true,
            uses_network: first != Some(First::Whole),
            first_scene: None,
            first_settled: None,
            first_asked: Vec::new(),
            first_since: None,
            first_was_up: false,
            quit_hint: Motion::new(false, FADE),
            said: String::new(),
            said_shown: Motion::new(false, FADE),
            said_fades: None,
            is_saying_who_controls: false,
            focus: cx.focus_handle(),
            disconnects: cx.focus_handle(),
            stays: cx.focus_handle(),
            welcoming: cx.focus_handle(),
            welcome_list: Follows::default(),
        };
        this.update_phone(PhoneChanged::Connected, cx);
        Self::keep_telling_about_this_computer(cx);
        // Nothing to see yet, so nothing to move.
        this.connected.jump(this.phone.is_some());
        this
    }

    pub fn window_opened(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.window = Some(window.window_handle());
        if self.screen == Screen::Notifications {
            self.notifications.update(cx, |list, cx| list.seen(cx));
        }
        if self.screen == Screen::Settings {
            self.settings.update(cx, |settings, cx| settings.opened(cx));
        }
        follow_window(self, window, cx);
        // The choice may have changed while the person was in the system's settings.
        follow_reduce_motion(cx);
        cx.observe_window_activation(window, |this, window, cx| {
            if window.is_window_active() {
                follow_reduce_motion(cx);
                this.known.update(cx, |known, cx| known.keep_looking(cx));
            }
        })
        .detach();
        self.known.update(cx, |known, cx| known.keep_looking(cx));
        self.start_connecting(cx);
        self.files.update(cx, |files, cx| {
            files.opened();
            files.expect_phone(cx);
        });
        cx.notify();
    }

    /// The big window, if it's open. The small ones don't count.
    pub fn window(&self) -> Option<AnyWindowHandle> {
        self.window
    }

    /// A window closed. If it was the big one and the panel isn't open either, nobody is
    /// looking, so there's no need to search for phones.
    pub fn window_closed(&mut self, closed: WindowId, cx: &mut Context<Self>) {
        if self.window.map(|window| window.window_id()) != Some(closed) {
            return;
        }
        self.window = None;
        self.quit_hint.jump(false);
        self.question.jump(false);
        self.welcome.jump(false);
        // The page of the first start isn't up in a window that's gone.
        (self.first_was_up, self.first_since) = (false, None);
        self.connected.jump(self.phone.is_some());
        self.nobody_looks_or_not(cx);
        cx.notify();
    }

    /// The panel under the icon opened, or closed. While it's open it does what the window does
    /// for whoever looks at it: without a phone it shows the code and looks for phones, and with
    /// one it shows at once how the phone and the permissions stand.
    pub fn panel_opened(&mut self, is_open: bool, cx: &mut Context<Self>) {
        self.panel_is_open = is_open;
        if !is_open {
            return self.nobody_looks_or_not(cx);
        }
        self.known.update(cx, |known, cx| known.keep_looking(cx));
        self.start_connecting(cx);
        self.files.update(cx, |files, cx| files.expect_phone(cx));
    }

    /// Shows the code, lets this computer be found and listens for phones, as whenever someone
    /// looks at the window or the panel. Not at the first start before someone said "Continue"
    /// on the local network's line or "Done": until then SyncBridge doesn't touch the network.
    fn start_connecting(&mut self, cx: &mut Context<Self>) {
        if self.uses_network {
            self.connect.update(cx, |connect, cx| connect.start(cx));
        }
    }

    /// Whether someone has the window or the panel open.
    fn is_looked_at(&self) -> bool {
        looks(self.window.is_some(), self.panel_is_open)
    }

    /// Once neither the window nor the panel is open, this computer stops looking for phones
    /// and can't be found by them, and nothing asks the system how the permissions stand.
    fn nobody_looks_or_not(&mut self, cx: &mut Context<Self>) {
        if !self.is_looked_at() {
            self.known.update(cx, |known, _| known.stop_looking());
            self.connect.update(cx, |connect, cx| connect.stop(cx));
        }
    }

    /// Asks for a second press of the quit shortcut, or stops asking (`background.rs`).
    pub fn hint_at_quitting(&mut self, show: bool, cx: &mut Context<Self>) {
        self.quit_hint.set(show);
        cx.notify();
    }

    fn say(&mut self, words: String, stays: Duration, cx: &mut Context<Self>) {
        self.said = words;
        self.said_shown.set(true);
        self.said_fades = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(stays).await;
            let _ = this.update(cx, |this, cx| {
                this.said_shown.set(false);
                cx.notify();
            });
        }));
        cx.notify();
    }

    /// The phone took control of this computer, or let go. That has to be plain, whatever someone
    /// is doing: over the window if it's in front, and otherwise as one of the system's own
    /// notifications. The tray says so all the time.
    fn remote_changed(&mut self, cx: &mut Context<Self>) {
        cx.emit(PhoneStatus);
        let is_controlled = self.files.read(cx).is_controlled();
        self.clipboard
            .update(cx, |clips, _| clips.controlled(is_controlled));
        let phone = self.phone.as_ref();
        let Some(phone) = phone.filter(|_| self.files.read(cx).is_controlled()) else {
            alerts::remote_is_over(cx);
            if self.is_saying_who_controls {
                self.is_saying_who_controls = false;
                self.said_shown.set(false);
                cx.notify();
            }
            return;
        };
        let who = controls(&phone.name);
        let is_in_front = self.window.is_some_and(|window| {
            let is_active = window.update(cx, |_, window, _| window.is_window_active());
            is_active.unwrap_or(false)
        });
        if is_in_front {
            self.is_saying_who_controls = true;
            self.say(format!("{who}. {}", stop_it()), REMOTE_STAYS, cx);
        } else {
            alerts::remote_started(who, stop_it(), cx);
        }
    }

    pub fn open(&mut self, screen: Screen, cx: &mut Context<Self>) {
        if screen != self.screen {
            self.stage.change(self.screen, screen);
            self.screen = screen;
            if screen == Screen::Files {
                self.files.update(cx, |files, _| files.opened());
            }
        }
        if screen == Screen::Notifications && self.window.is_some() {
            self.notifications.update(cx, |list, cx| list.seen(cx));
        }
        if screen == Screen::Settings {
            self.settings.update(cx, |settings, cx| settings.opened(cx));
        }
        self.alone.set(self.is_settings_alone());
        cx.notify();
    }

    /// Whether Settings are open without a phone. They're about this computer too, and then
    /// they're over the only other screen there is.
    fn is_settings_alone(&self) -> bool {
        self.phone.is_none() && self.screen == Screen::Settings
    }

    /// The first start, if it's due and has something to show right now. The whole page is
    /// due until "Done", whatever happens in between. For someone who had SyncBridge before,
    /// it's only there once it's settled what isn't allowed: see `settle_first`.
    pub fn first(&self, _: &App) -> Option<First> {
        match self.first? {
            First::Whole => Some(First::Whole),
            First::Missing => self.first_settled.as_ref().map(|_| First::Missing),
        }
    }

    /// For someone who had SyncBridge before the first start: decides once what the page
    /// lists, as soon as every question to the system has come back. Before that, what
    /// isn't known yet would look like something that isn't allowed. With nothing missing
    /// there's nothing to show, and that's remembered, so the page never comes for a moment.
    fn settle_first(&mut self, cx: &mut Context<Self>) {
        if self.first != Some(First::Missing) || self.first_settled.is_some() {
            return;
        }
        let known = self.known.read(cx);
        if !known.has_answers() {
            return;
        }
        match settled(known_missing(known)) {
            Some(missing) => self.first_settled = Some(missing),
            None => self.first_seen(),
        }
    }

    /// The first start is over, and that's remembered. It's in Settings from now on.
    fn first_seen(&mut self) {
        self.first = None;
        self.first_settled = None;
        self.welcome.set(false);
        let mut settings = Settings::load();
        (settings.saw_first_start, settings.saw_permissions) = (true, true);
        // If it can't be saved, it comes up once more after the next start.
        let _ = settings.save();
    }

    /// The lines that the page for someone who had SyncBridge before lists, and the lines
    /// whose button was pressed on the page, which count as answered.
    pub fn first_only(&self) -> Option<Vec<Permission>> {
        let is_whole = self.first == Some(First::Whole);
        self.first_settled.clone().filter(|_| !is_whole)
    }

    pub fn first_asked(&self) -> &[Permission] {
        &self.first_asked
    }

    /// Whether the page of the first start takes a press: not in the first half second
    /// after it appeared or came back in the window.
    fn first_takes_presses(&self) -> bool {
        page_takes_presses(self.first_since.map(|since| since.elapsed()))
    }

    /// Whether SyncBridge uses the network yet: see `start_connecting`.
    pub fn uses_network(&self) -> bool {
        self.uses_network
    }

    /// How the switch for starting with the computer stands on the page of the first start.
    pub fn first_starts(&self) -> bool {
        self.first_starts
    }

    /// Something was pressed on a line of the first start, in the window or in the panel.
    pub fn first_pressed(&mut self, pressed: Pressed, cx: &mut Context<Self>) {
        match pressed {
            // The drawing plays once more.
            Pressed::Pointed => self.first_scene = None,
            // Only the panel folds its lines, and it keeps that itself.
            Pressed::Open(_) => {}
            // The keyboard gets here too, which the window's own guard doesn't see.
            _ if !self.first_takes_presses() => {}
            // From now on SyncBridge uses the network, and the system asks about it.
            Pressed::UseNetwork => self.use_network(cx),
            Pressed::Starts(on) => self.first_starts = on,
            Pressed::Asked(line) => {
                if !self.first_asked.contains(&line) {
                    self.first_asked.push(line);
                }
            }
        }
        cx.notify();
    }

    fn use_network(&mut self, cx: &mut Context<Self>) {
        self.uses_network = true;
        if self.is_looked_at() {
            self.start_connecting(cx);
        }
    }

    /// What the lines of the first start call when something on them is pressed.
    pub fn on_first_pressed(cx: &mut Context<Self>) -> OnPressed {
        let app = cx.weak_entity();
        Rc::new(move |pressed, _, cx| {
            let _ = app.update(cx, |app, cx| app.first_pressed(pressed, cx));
        })
    }

    /// How far the drawing of the first start has played, from 0 to 1, and how clear it is.
    /// It plays once when another line becomes the next one, and then rests. Under "Reduce
    /// motion" it's at its end at once, and fades in.
    pub fn first_scene(&mut self, next: Option<Permission>, window: &Window) -> (f32, f32) {
        let started = match self.first_scene {
            Some((line, started)) if line == next => started,
            _ => {
                let now = Instant::now();
                self.first_scene = Some((next, now));
                now
            }
        };
        let (played, clear) = scene_plays(started.elapsed(), crate::ui::motion_is_reduced());
        if played < 1. || clear < 1. {
            window.request_animation_frame();
        }
        (played, clear)
    }

    /// A few words about something that went wrong with remembering the phone, while they're
    /// said. The window has them over its bottom, and the panel has no other way to hear them.
    pub fn problem_said(&self) -> Option<&str> {
        let is_said = self.said_shown.is_on() && !self.is_saying_who_controls;
        is_said.then_some(self.said.as_str())
    }

    /// "Done" on the first start. It's in Settings from now on. On the whole page, the
    /// switch for starting with the computer is applied now, if it's still on, and from now
    /// on SyncBridge uses the network: the code comes next.
    pub fn welcomed(&mut self, cx: &mut Context<Self>) {
        // A click or a key that was on its way to something else when the page came up.
        if !self.first_takes_presses() {
            return;
        }
        let was = self.first;
        self.first_seen();
        // A build that's being worked on registers nothing, as `startup::catch_up` leaves
        // the entry alone there: trying the page must not make the system start a debug
        // binary with the computer.
        if applies_start(was, self.first_starts, cfg!(debug_assertions)) {
            self.known
                .update(cx, |known, cx| known.open_at_start(true, cx));
        }
        self.use_network(cx);
        cx.notify();
    }

    fn update_phone(&mut self, why: PhoneChanged, cx: &mut Context<Self>) {
        let device = self.connect.read(cx).phone.clone();
        self.files
            .update(cx, |files, cx| files.set_phone(device.clone(), why, cx));
        let name = device.as_ref().map(|phone| phone.name.clone());
        self.clipboard
            .update(cx, |clips, cx| clips.phone_changed(name.clone(), cx));
        self.notifications
            .update(cx, |list, cx| list.phone_changed(name, cx));
        let left = self.phone.as_ref().map(|phone| phone.name.clone());
        self.left = left.filter(|_| why == PhoneChanged::Forgotten);
        self.phone = device.map(|phone| Phone {
            name: phone.name.clone(),
            model: phone.model.clone(),
        });
        if self.phone.is_some() {
            self.last_phone = self.phone.clone();
        }
        // The first thing to see with a phone is its card turning into it, and then Files.
        if self.phone.is_some() && self.alone.is_on() {
            self.screen = Screen::Files;
            self.stage = Stage::showing(Screen::Files);
            self.alone.jump(false);
        }
        // How full the last one's was says nothing about this one.
        self.phone_battery = None;
        self.low_battery = LowBattery::default();
        self.connected.set(self.phone.is_some());
        self.away.set(false);
        self.turned.set(false);
        self.whereabouts_changed(cx);
    }

    fn phone_seen(&mut self, seen: &PhoneSeen, cx: &mut Context<Self>) {
        self.connect
            .update(cx, |connect, _| connect.phone_moved(seen.0));
        // The pretend phone is on this computer, which proves nothing about the network.
        if !seen.0.is_loopback() {
            self.known
                .update(cx, |known, cx| known.network(Seen::connected(), cx));
        }
        // It may have been asleep when something was copied here. If it got it after all, that
        // does no harm: the phone shows the same thing only once.
        let again = self.clipboard.read(cx).to_send_again();
        let files = self.files.read(cx);
        let sent_as = again.and_then(|again| match again {
            Again::Text(text) => files.send_clip(text),
            Again::Picture(picture) => files.send_picture(picture),
        });
        if let Some(sent_as) = sent_as {
            self.clipboard
                .update(cx, |clips, _| clips.sent_again(sent_as));
        }
        self.tell_about_this_computer(cx);
    }

    /// The phone arrived, left, or is being looked for.
    fn whereabouts_changed(&mut self, cx: &mut Context<Self>) {
        let whereabouts = self.files.read(cx).whereabouts();
        // While it's being looked for, it keeps the look it had.
        if whereabouts != Whereabouts::Looking {
            self.away.set(whereabouts == Whereabouts::Away);
            self.turned.set(whereabouts == Whereabouts::Away);
        }
        if whereabouts == Whereabouts::Away {
            // It may be flat by the time it's back.
            self.phone_battery = None;
        }
        self.clipboard
            .update(cx, |clips, cx| clips.phone_is(whereabouts, cx));
        self.notifications
            .update(cx, |list, cx| list.phone_is(whereabouts, cx));
        cx.emit(PhoneStatus);
        cx.notify();
    }

    /// How far the phone's shape has turned into the one it has while it's away, from 0 to 1,
    /// for whoever else draws the phone in Material. Asks for another frame while it turns.
    pub fn phone_turned(&self, window: &Window, cx: &App) -> f32 {
        self.turned.follow(window, cx)
    }

    /// How each permission stands, for whoever else shows it.
    pub fn known(&self) -> Entity<Known> {
        self.known.clone()
    }

    /// Whether "Ring my phone" is under the phone: for one that said that it rings. It stays
    /// there while the phone is away, dimmed.
    pub fn has_ring_button(&self, cx: &App) -> bool {
        self.phone.is_some() && self.files.read(cx).phone_can().ring
    }

    /// One notification of this computer's own when the phone's battery gets low: once each time
    /// it falls to 15% without charging, and not again before it was above that.
    fn say_if_battery_is_low(&mut self, cx: &mut Context<Self>) {
        if self.low_battery.hears(self.phone_battery)
            && let (Some(phone), Some((percent, _))) = (&self.phone, self.phone_battery)
        {
            alerts::low_battery(&phone.name, percent, cx);
        }
    }

    /// The first line about the phone, in the sidebar and in the tray. Only its name while it's
    /// here.
    pub fn about_phone(&self, phone: &Phone, cx: &App) -> String {
        match self.files.read(cx).whereabouts() {
            // After disconnecting, its name is still there to fade out.
            _ if self.phone.is_none() => phone.name.clone(),
            Whereabouts::Here => phone.name.clone(),
            Whereabouts::Looking => format!("Looking for {}", phone.name),
            Whereabouts::Away => format!("{} is away", phone.name),
        }
    }

    /// Sends the phone what its Home screen shows about this computer. Finding it out takes a
    /// moment, so that happens away from the screen.
    fn tell_about_this_computer(&self, cx: &mut Context<Self>) {
        let files = self.files.clone();
        cx.spawn(async move |_, cx| {
            let details = cx
                .background_executor()
                .spawn(async { about::this_computer() });
            let details = details.await;
            files.update(cx, |files, _| files.send_details(details));
        })
        .detach();
    }

    /// The memory, the battery and the rest change, so the phone hears again now and then. While
    /// it isn't connected, nothing is found out for it.
    fn keep_telling_about_this_computer(cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(TELL_AGAIN).await;
                let told = this.update(cx, |this, cx| {
                    if this.phone.is_some() && this.files.read(cx).is_connected() {
                        this.tell_about_this_computer(cx);
                    }
                });
                if told.is_err() {
                    return;
                }
            }
        })
        .detach();
    }

    /// The keyboard starts on "Stay connected", so Enter does no harm, and neither does Escape.
    pub fn ask_to_disconnect(&mut self, ask: bool, cx: &mut Context<Self>) {
        self.question.set(ask);
        let focus = if ask { &self.stays } else { &self.focus };
        if let Some(window) = self.window {
            let focus = focus.clone();
            // Later, because the window is still busy with the click or the key.
            cx.defer(move |cx| {
                let _ = window.update(cx, |_, window, cx| window.focus(&focus, cx));
            });
        }
        cx.notify();
    }

    /// Whether something is over the window that has to be answered first.
    pub fn is_covered(&self) -> bool {
        self.question.is_on() || self.welcome.is_on()
    }

    /// Whether someone has to answer something first, also about connecting a phone. Until then no
    /// screen can be opened from the menus. They're drawn again whenever the app notifies
    /// (`background::update_menus`), so everything this depends on has to make it do that.
    pub fn is_asking(&self, cx: &App) -> bool {
        self.is_covered() || self.phone.is_none() && self.connect.read(cx).is_asking()
    }

    /// While something is over the window, Tab stays inside it.
    fn next_answer(&mut self, forward: bool, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.question.is_on() {
            let other = if self.stays.is_focused(window) {
                &self.disconnects
            } else {
                &self.stays
            };
            window.focus(other, cx);
        } else if self.welcome.is_on() {
            stay_inside(&self.welcoming, forward, window, cx);
        }
        self.is_covered()
    }

    /// Someone said "Disconnect" to the question, in the window or in the panel under the icon.
    pub fn disconnect(&mut self, cx: &mut Context<Self>) {
        self.ask_to_disconnect(false, cx);
        self.open(Screen::Files, cx);
        self.connect
            .update(cx, |connect, cx| connect.disconnect(cx));
    }

    /// Someone disconnected this computer on the phone. The same happens as with the button here,
    /// except that the phone isn't told: it knows. Without a window nothing opens.
    fn phone_forgot(&mut self, forgot: &PhoneForgot, cx: &mut Context<Self>) {
        // A phone that was paired since has nothing to do with it.
        if !self.files.read(cx).is_link(forgot.0) {
            return;
        }
        if self.question.is_on() {
            self.ask_to_disconnect(false, cx);
        }
        self.open(Screen::Files, cx);
        let is_looked_at = self.is_looked_at();
        self.connect.update(cx, |connect, cx| {
            connect.forgotten(cx);
            if is_looked_at {
                connect.start(cx);
            }
        });
    }

    fn drop_files(&mut self, paths: &ExternalPaths, cx: &mut Context<Self>) {
        self.files
            .update(cx, |files, cx| files.add(paths.paths(), cx));
        self.open(Screen::Files, cx);
    }
}

impl Render for SyncBridge {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = theme::of(window);
        // 0 is the screen to connect a phone, 1 is everything else.
        let connected = self.connected.follow(window, cx);
        let alone = self.alone.follow(window, cx);
        let away = self.away.follow(window, cx);
        // Under "Reduce motion" the shape is the other one at once.
        let turned = self.turned.follow(window, cx);
        let question = self.question.follow(window, cx);
        // The first start. Without a phone the whole page is in the place of the code. It
        // makes way for a phone that asks, which can happen once the network is used, and
        // comes back after that, over the window once there's a phone, with its lines, its
        // switch and "Done". For someone who had SyncBridge before, what isn't allowed yet
        // comes up over the window.
        let first = self.first(cx);
        let (has_phone, is_asked) = (self.phone.is_some(), self.connect.read(cx).is_asking());
        let (shows_first, is_over) = first_is(first, has_phone, is_asked);
        self.welcome.set(is_over);
        // It takes no press right after it appeared or came back: a click meant for "Yes,
        // they match" or "No" can't land on "Done".
        let is_up = shows_first || is_over;
        if is_up && !self.first_was_up {
            self.first_since = Some(Instant::now());
        }
        self.first_was_up = is_up;
        let since = self.first_since;
        let guard = is_up.then(|| {
            canvas(
                |_, _, _| (),
                move |_, (), window, _| {
                    window.on_mouse_event(move |_: &MouseDownEvent, phase, _, cx| {
                        let shown = since.map(|since| since.elapsed());
                        if phase == DispatchPhase::Capture && !page_takes_presses(shown) {
                            cx.stop_propagation();
                        }
                    });
                },
            )
            .absolute()
            .size_0()
        });
        let welcome = self.welcome.follow(window, cx);
        let quit_hint = self.quit_hint.follow(window, cx);
        let said = self.said_shown.follow(window, cx);
        let has_ring = self.has_ring_button(cx);
        let row = row_top(self.screen, room(window).height / px(1.), has_ring);
        let highlight = Highlight {
            top: self.highlight.pull(row, window, cx),
            speed: self.highlight.speed(),
        };

        let content = follow_tab(div(), &self.focus)
            .capture_action(cx.listener(|this, _: &NextControl, window, cx| {
                if this.next_answer(true, window, cx) {
                    cx.stop_propagation();
                }
            }))
            .capture_action(cx.listener(|this, _: &PreviousControl, window, cx| {
                if this.next_answer(false, window, cx) {
                    cx.stop_propagation();
                }
            }))
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                if event.keystroke.key != "escape" {
                    return;
                }
                // Esc on what isn't allowed yet means "Done", which only marks it as seen. On
                // the whole first start "Done" registers and uses the network, so there Esc
                // is nothing.
                if escape_is_done(this.welcome.is_on(), this.question.is_on(), this.first) {
                    this.welcomed(cx);
                }
                this.ask_to_disconnect(false, cx);
            }))
            .relative()
            .size_full()
            .overflow_hidden()
            .bg(theme.frame)
            .text_color(theme.text)
            .map(|window| {
                // Material's own size for ordinary words.
                if theme.is_material() {
                    Type::BodyMedium.on(window)
                } else {
                    window.text_size(px(13.))
                }
            })
            .when(connected > 0., |parent| {
                parent.child(self.main(connected, (away, turned), highlight, window, cx))
            })
            // Nothing behind Settings can be reached with Tab, because it isn't there.
            .when(connected < 1. && alone < 1., |parent| {
                parent.children(self.connecting(connected, window, cx))
            })
            .children(guard)
            .when_some(theme.material.filter(|_| shows_first), |parent, roles| {
                parent.child(self.first_page(theme, roles, window, cx))
            })
            .when(alone > 0., |parent| {
                parent.child(self.settings_alone(theme, alone))
            })
            .when(welcome > 0., |parent| {
                parent.child(self.first_permissions(theme, welcome, window, cx))
            })
            .when(question > 0., |window| {
                window.child(self.disconnect_question(theme, question, cx))
            })
            // One at a time, because they'd be in the same place.
            .when(said > 0. && quit_hint == 0., |window| {
                window.child(draw_hint(theme, self.said.clone(), said))
            })
            .when(quit_hint > 0., |window| {
                window.child(draw_hint(theme, PRESS_AGAIN.into(), quit_hint))
            });
        // On Windows the app draws the bar on top of its window itself, and everything else is
        // under it. Elsewhere the system does, and nothing changes.
        let Some(bar) = title_bar(theme, window) else {
            return content.into_any_element();
        };
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(theme.frame)
            .child(bar)
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .child(div().absolute().size_full().child(content)),
            )
            .into_any_element()
    }
}

impl SyncBridge {
    /// Everything there is with a phone. It comes in while the card turns into the phone.
    fn main(
        &self,
        connected: f32,
        away: (f32, f32),
        highlight: Highlight,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let theme = theme::of(window);
        let sidebar = during(connected, 0.35, 0.9);
        let pane = during(connected, 0.45, 1.);
        // At rest, the drawing itself is in the sidebar.
        let phone_is_there = connected == 1.;

        div()
            .size_full()
            .flex()
            .child(
                div()
                    .relative()
                    .flex_none()
                    .h_full()
                    .left(px(between(-36., 0., sidebar)))
                    .opacity(sidebar)
                    .child(self.sidebar(theme, phone_is_there, away, highlight, cx)),
            )
            .child(
                self.pane(theme, window, cx)
                    .relative()
                    .top(px(between(36., 0., pane)))
                    .opacity(pane),
            )
            // Covers the whole window, so files can be dropped anywhere. Clicks pass through it.
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .drag_over::<ExternalPaths>(move |area, _, _, _| area.bg(theme.drop_anywhere))
                    .on_drag_move(wake_pointer)
                    .on_drop(cx.listener(|this, paths, _, cx| this.drop_files(paths, cx))),
            )
    }

    /// The signal, and the card on its way to becoming the phone.
    fn connecting(&self, connected: f32, window: &Window, cx: &mut Context<Self>) -> [Div; 2] {
        let theme = theme::of(window);
        if theme.is_material() {
            // In Material the code is on the Connect screen itself, which is a pane set into
            // the window like every other screen. It fades as the phone's screens come.
            let pane = div()
                .absolute()
                .inset(px(8.))
                .opacity(1. - during(connected, 0., 0.35))
                .rounded(px(24.))
                .overflow_hidden()
                .bg(theme.pane)
                .child(self.connect.clone());
            return [pane, div()];
        }
        let size = room(window);
        // In the middle of a big window, at the top of a small one.
        let top = ((size.height / px(1.) - CONTENT) / 2.).max(0.);
        let middle = (
            between(size.width / px(1.) / 2., EXPANDED / 2., connected),
            between(top + CARD_MIDDLE, 38. + 102., connected),
        );
        let (width, height) = (
            between(CARD, 98., connected),
            between(CARD, 204., connected),
        );

        let signal = div()
            .absolute()
            .top(px(top))
            .left_0()
            .right_0()
            .bottom_0()
            .opacity(1. - during(connected, 0., 0.35))
            .child(self.connect.clone());
        let card = card_to_phone(theme, CARD, connected)
            .absolute()
            .left(px(middle.0 - width / 2.))
            .top(px(middle.1 - height / 2.))
            .shadow(vec![BoxShadow {
                color: theme.shade.opacity(0.5 * (1. - connected)),
                offset: point(px(0.), px(8.)),
                blur_radius: px(28.),
                spread_radius: px(0.),
                inset: false,
            }])
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .overflow_hidden()
                    .opacity(1. - during(connected, 0., 0.25))
                    .children(self.connect.read(cx).qr()),
            );
        [signal, card]
    }

    fn disconnect_question(
        &self,
        theme: &Theme,
        progress: f32,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let name = self.last_phone.as_ref().map(|phone| phone.name.clone());
        let (title, means) = before_disconnecting(&name.unwrap_or("this phone".into()));
        // In a window too narrow for both, one answer goes under the other.
        let answers = div()
            .mt(px(20.))
            .flex()
            .flex_wrap()
            .justify_end()
            .gap(px(8.))
            .child(
                on(theme.raised, theme, danger_button(theme, "Disconnect"))
                    .bg(theme.danger_raised)
                    .track_focus(&self.disconnects)
                    .on_click(cx.listener(|this, _, _, cx| this.disconnect(cx))),
            )
            .child(
                on(theme.raised, theme, primary_button(theme, "Stay connected"))
                    .track_focus(&self.stays)
                    .on_click(cx.listener(|this, _, _, cx| this.ask_to_disconnect(false, cx))),
            );
        over_window(
            theme,
            progress,
            question_card(theme, progress, 360.)
                .id("question")
                .role(Role::AlertDialog)
                .aria_label(title.clone())
                .p(px(24.))
                .child(headline(theme).child(title))
                .child(
                    div()
                        .mt(px(4.))
                        .line_height(px(16.))
                        .text_color(theme.muted)
                        .child(means),
                )
                .child(answers),
        )
    }

    /// The first start over whatever the window shows. For someone who had SyncBridge before,
    /// it's what this computer didn't allow when the page came up. And it's the whole page
    /// once there's a phone: a phone can ask while the page is up, and after it was
    /// connected the page is back with its lines, its switch and "Done". Nothing on it asks
    /// by itself, and "Done" is there from the first moment.
    fn first_permissions(
        &mut self,
        theme: &Theme,
        progress: f32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let is_whole = self.first == Some(First::Whole);
        let title = if is_whole {
            crate::screens::first_title()
        } else {
            "Permissions"
        };
        let roles = theme.material.unwrap_or(&crate::material::SETS[1][0]);
        let phone = self.files.read(cx).phone_in_text();
        let look = FirstLook {
            is_compact: false,
            only: self.first_only(),
            pressed: self.first_asked.clone(),
            uses_network: self.uses_network,
            opened: None,
            starts: is_whole.then_some(self.first_starts),
        };
        let pressed = Self::on_first_pressed(cx);
        let lines = first_rows(theme, roles, &self.known, &phone, look, pressed, window, cx);
        let focused = lines
            .iter()
            .position(|(_, focus)| focus.contains_focused(window, cx));
        self.welcome_list.keep_in_sight(focused, window);
        let lines = lines.into_iter().map(|(line, _)| line);
        let all = first_lines(self.known.read(cx), &phone, self.uses_network);
        let under_title = if is_whole {
            "Everything is on from the start. You can go on without any of these.".to_owned()
        } else {
            let (allowed, all) = allowed_of(&all);
            format!("{allowed} of {all} allowed")
        };
        // On the whole page the filled button is the next line's, and this one once no
        // line is left that nobody answered.
        let is_done = is_whole && next_line(&all, &self.first_asked).is_none();
        let tallest = room(window).height - px(32.);
        let done = if is_done {
            primary_button(theme, "Done")
        } else {
            button(theme, "Done")
        };
        let done = on(theme.raised, theme, done)
            .min_w(px(96.))
            .on_click(cx.listener(|this, _, _, cx| this.welcomed(cx)));
        over_window(
            theme,
            progress,
            question_card(theme, progress, 520.)
                .id("first permissions")
                .role(Role::Dialog)
                .aria_label(title)
                .track_focus(&self.welcoming)
                .max_h(tallest)
                .px(px(24.))
                .pt(px(24.))
                .pb(px(20.))
                .flex()
                .flex_col()
                .child(headline(theme).flex_none().child(title))
                .child(
                    div()
                        .flex_none()
                        .pb(px(12.))
                        .text_color(theme.muted)
                        .child(under_title),
                )
                .child(
                    div()
                        .id("first lines")
                        .track_scroll(&self.welcome_list.scroll)
                        // Or the list shrinks them, and nothing is there to scroll to.
                        .flex()
                        .flex_col()
                        .min_h_0()
                        .overflow_y_scroll()
                        .children(lines),
                )
                .child(
                    div()
                        .flex_none()
                        .mt(px(14.))
                        .flex()
                        .items_center()
                        .gap(px(12.))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .text_color(theme.muted)
                                .child("You’ll find this in Settings"),
                        )
                        .child(done),
                ),
        )
    }
}

/// What the sentences of the first start call the phone, because there's none yet.
pub const YOUR_PHONE: &str = "your phone";

/// The first start: what this computer has to allow, asked for up front, once.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum First {
    /// SyncBridge never ran here: every line, before the code to scan, and nothing uses the
    /// network before someone said so.
    Whole,
    /// It ran here before there was a first start: only what isn't allowed yet.
    Missing,
}

/// Which first start is due when the app starts. `has_seen` says that "Done" was pressed on
/// it once, and `had_before` that SyncBridge was used here before it existed: a phone was
/// paired, or the old page of permissions was seen. `has_page` is false where the system has
/// nothing to allow, so there's nothing to show to someone who updates.
fn first_due(has_seen: bool, had_before: bool, has_page: bool) -> Option<First> {
    match (has_seen, had_before) {
        (true, _) => None,
        (false, false) => Some(First::Whole),
        (false, true) => has_page.then_some(First::Missing),
    }
}

/// Whether "Done" registers SyncBridge to start with the computer: on the whole page, with
/// its switch still on. Someone who switched it off first, or who only saw what wasn't
/// allowed yet, has nothing registered. Neither has a build that's being worked on, which
/// is no program to start with the computer.
fn applies_start(was: Option<First>, switch_is_on: bool, is_debug: bool) -> bool {
    was == Some(First::Whole) && switch_is_on && !is_debug
}

/// Whether Esc in the window means "Done" on the first start: only on the page for someone
/// who had SyncBridge before, which is over the window, and not while the question before
/// disconnecting is over that. "Done" on the whole page registers SyncBridge to start with
/// the computer and lets it use the network, which Esc must never do.
fn escape_is_done(page_is_over: bool, is_asked_to_disconnect: bool, first: Option<First>) -> bool {
    page_is_over && !is_asked_to_disconnect && first == Some(First::Missing)
}

/// Where the first start shows in the window: as a page in the place of the code, or over
/// whatever the window shows. The whole page is in the place of the code while there's no
/// phone, makes way for a phone that asks, and is over the window once a phone is
/// connected. What isn't allowed yet, for someone who had SyncBridge before, is always
/// over the window.
fn first_is(first: Option<First>, has_phone: bool, is_asked: bool) -> (bool, bool) {
    match first {
        Some(First::Whole) if has_phone => (false, true),
        Some(First::Whole) => (!is_asked, false),
        Some(First::Missing) => (false, !is_asked || has_phone),
        None => (false, false),
    }
}

/// What the page for someone who had SyncBridge before lists: what's missing, if anything
/// is. With nothing missing there's no page.
fn settled(missing: Vec<Permission>) -> Option<Vec<Permission>> {
    Some(missing).filter(|missing| !missing.is_empty())
}

/// Whether the page of the first start takes a press, this long after it appeared or came
/// back in the window. A press right then was meant for what was there before, like the
/// answers about a phone's number. `None`: it isn't up in the window.
fn page_takes_presses(since_shown: Option<Duration>) -> bool {
    since_shown.is_none_or(|since| since >= READABLE_AFTER)
}

/// How long the drawing of the first start plays, and how long it fades in under "Reduce
/// motion".
const SCENE: Duration = Duration::from_millis(400);
const SCENE_FADE: Duration = Duration::from_millis(150);

/// How far the drawing has played this long after it started, from 0 to 1, and how clear it
/// is. Under "Reduce motion" nothing moves: it's the last frame, faded in.
fn scene_plays(since: Duration, is_still: bool) -> (f32, f32) {
    let share = |of: Duration| (since.as_secs_f32() / of.as_secs_f32()).min(1.);
    if is_still {
        (1., share(SCENE_FADE))
    } else {
        (share(SCENE), 1.)
    }
}

/// Something in the middle of the window that has to be answered before anything else.
fn over_window(theme: &Theme, progress: f32, card: impl IntoElement) -> Div {
    div()
        .absolute()
        .inset_0()
        // The card keeps this far from the window's edges, also in a window narrower than it.
        .p(px(16.))
        .flex()
        .items_center()
        .justify_center()
        .bg(theme.shade.opacity(progress))
        // Clicks on it shouldn't reach what's behind it.
        .occlude()
        .child(card)
}

/// The headline of something over the window.
fn headline(theme: &Theme) -> Div {
    if theme.is_material() {
        Type::HeadlineSmall.on(div()).pb(px(4.))
    } else {
        div().text_size(px(17.)).line_height(px(22.))
    }
}

/// Comes up a little while it fades in.
fn question_card(theme: &Theme, progress: f32, width: f32) -> Div {
    div()
        .relative()
        .top(px(between(14., 0., progress)))
        .opacity(progress)
        .w(px(width))
        // In a window narrower than that it's as wide as the window lets it be, and its words
        // go onto more lines.
        .max_w_full()
        .rounded(px(if theme.is_material() { 28. } else { 16. }))
        .bg(theme.raised)
        .shadow_xl()
}

/// The question before a phone is disconnected, and what disconnecting means, wherever it's
/// asked: over the window, and in the panel under the icon.
pub fn before_disconnecting(name: &str) -> (String, String) {
    let means = format!(
        "{name} is told if it’s here now. If it’s away, disconnect there too. Files you’ve \
         received stay where they are."
    );
    (format!("Disconnect {name}?"), means)
}

/// Whether someone is looking at the app: its window is open, or the panel under its icon. Only
/// then does this computer look for phones, and can it be found by them.
fn looks(has_window: bool, panel_is_open: bool) -> bool {
    has_window || panel_is_open
}

/// What everyone is told while the phone controls this computer.
pub fn controls(phone: &str) -> String {
    format!("{phone} is controlling this computer")
}

/// A few words that float over the bottom of the window for a moment.
fn draw_hint(theme: &Theme, words: String, progress: f32) -> impl IntoElement + use<> {
    div()
        .absolute()
        .bottom(px(between(16., 28., progress)))
        .w_full()
        // A long sentence goes onto more lines inside the window. It ran out at both sides.
        .px(px(16.))
        .flex()
        .justify_center()
        .opacity(progress)
        .child(
            div()
                .min_w_0()
                .px(px(18.))
                .py(px(9.))
                .rounded_full()
                .bg(theme.text)
                .text_color(theme.pane)
                .shadow_lg()
                .child(words),
        )
}

/// After a key press, GPUI treats nothing as hovered until the pointer moves, and files dragged in
/// from another app don't count as movement. Without this, dropping them would do nothing.
pub fn wake_pointer(event: &DragMoveEvent<ExternalPaths>, window: &mut Window, cx: &mut App) {
    if window.last_input_was_keyboard() {
        let moved = PlatformInput::MouseMove(event.event.clone());
        window.defer(cx, move |window, cx| {
            window.dispatch_event(moved, cx);
        });
    }
}

#[cfg(test)]
pub mod tests {
    use std::cell::Cell;
    use std::rc::Rc;

    use syncbridge_core::folders;
    use syncbridge_core::net::{Device, Fingerprint};

    use super::*;
    use crate::testing::in_app;

    #[test]
    fn phones_are_only_looked_for_while_someone_looks() {
        // The window is open, or the panel under the icon, or both.
        assert!(looks(true, false) && looks(false, true) && looks(true, true));
        // Neither: this computer doesn't search, and can't be found.
        assert!(!looks(false, false));
    }

    #[test]
    fn the_question_before_disconnecting_says_the_same_everywhere() {
        let (title, means) = before_disconnecting("Zoë’s phone");
        assert_eq!(title, "Disconnect Zoë’s phone?");
        assert_eq!(
            means,
            "Zoë’s phone is told if it’s here now. If it’s away, disconnect there too. Files \
             you’ve received stay where they are."
        );
    }

    fn device(letters: &str) -> Device {
        Device {
            fingerprint: fingerprint(letters),
            address: [127, 0, 0, 1].into(),
            name: "Zoë’s phone".into(),
            model: "Test".into(),
        }
    }

    fn fingerprint(letters: &str) -> Fingerprint {
        letters.repeat(32).parse().unwrap()
    }

    fn allowed(app: &Entity<SyncBridge>, cx: &App) -> (bool, bool) {
        let files = app.read(cx).files.read(cx);
        (files.takes_without_asking(), files.lets_phone_control())
    }

    fn pair(app: &Entity<SyncBridge>, letters: &str, cx: &mut App) {
        let connect = app.read(cx).connect.clone();
        connect.update(cx, |connect, cx| connect.set_phone(device(letters), cx));
    }

    fn allow_both(app: &Entity<SyncBridge>, cx: &mut App) {
        switch_both(app, true, cx);
    }

    /// Both switches, for the phone that's connected: taking its files without asking, and
    /// the remote.
    fn switch_both(app: &Entity<SyncBridge>, on: bool, cx: &mut App) {
        let files = app.read(cx).files.clone();
        files.update(cx, |files, cx| {
            files.take_without_asking(on, cx);
            files.let_phone_control(on, cx);
        });
    }

    #[test]
    fn a_phone_never_gets_what_another_was_allowed() {
        in_app("a_phone_never_gets_what_another_was_allowed");
    }

    pub fn a_phone_never_gets_what_another_was_allowed_inside(cx: &mut App) {
        let start = |cx: &mut App| cx.new(SyncBridge::new);
        // Both were switched on, and the phone they were for isn't on the list any more: the
        // list was damaged, or it was the pretend phone. As earlier versions wrote it, too.
        let old = "take-without-asking yes\nlet-phone-control yes\n".to_owned();
        let (ab, cd) = (fingerprint("ab"), fingerprint("cd"));
        let named = format!("take-without-asking {cd}\nlet-phone-control {cd}\n");
        let now = format!("allowed {cd} take-without-asking let-phone-control\n");
        // Someone switched things off for that other phone.
        let asks = format!("allowed {cd}\n");
        let off = format!("allowed {cd} phone-control-off\n");
        let file = folders::data().unwrap().join("settings");
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        // What every phone starts with: its files are taken, and it may use the remote.
        let at_first = (true, true);
        for saved in [old, named, now, asks, off] {
            std::fs::write(&file, &saved).unwrap();
            let app = start(cx);
            assert_eq!(allowed(&app, cx), (false, false), "{saved}");
            pair(&app, "ab", cx);
            assert_eq!(allowed(&app, cx), at_first, "{saved}");
            // And not after the next start either.
            assert_eq!(allowed(&start(cx), cx), at_first, "{saved}");
            disconnect(&app, cx);
        }

        // Allowed for this one, and then another one comes, with the same name.
        let app = start(cx);
        pair(&app, "ab", cx);
        allow_both(&app, cx);
        disconnect(&app, cx);
        pair(&app, "ef", cx);
        assert_eq!(allowed(&app, cx), at_first);
        // What was switched off for one isn't off for the next either.
        switch_both(&app, false, cx);
        assert_eq!(allowed(&app, cx), (false, false));
        disconnect(&app, cx);
        pair(&app, "0a", cx);
        assert_eq!(allowed(&app, cx), at_first);
        // Someone else's phone is on the list, and the file still knows the first.
        disconnect(&app, cx);
        pair(&app, "ab", cx);
        let paired = folders::data().unwrap().join("paired");
        let list = std::fs::read_to_string(&paired).unwrap();
        std::fs::write(&paired, list.replace(&ab.to_string(), &cd.to_string())).unwrap();
        std::fs::write(&file, format!("allowed {ab} phone-control-off\n")).unwrap();
        assert_eq!(allowed(&start(cx), cx), at_first);

        // Without a phone there's nobody to allow anything.
        disconnect(&app, cx);
        allow_both(&app, cx);
        assert_eq!(allowed(&app, cx), (false, false));
    }

    #[test]
    fn the_same_phone_has_its_choices_again() {
        in_app("the_same_phone_has_its_choices_again");
    }

    pub fn the_same_phone_has_its_choices_again_inside(cx: &mut App) {
        let app = cx.new(SyncBridge::new);
        pair(&app, "ab", cx);
        // Everything is on from the start.
        assert_eq!(allowed(&app, cx), (true, true));
        // Someone wants to be asked before each of its files.
        let files = app.read(cx).files.clone();
        files.update(cx, |files, cx| files.take_without_asking(false, cx));
        // After a restart.
        let again = cx.new(SyncBridge::new);
        assert_eq!(allowed(&again, cx), (false, true));

        // After "Disconnect", with another phone in between that has a choice of its own.
        disconnect(&app, cx);
        assert_eq!(allowed(&app, cx), (false, false));
        pair(&app, "cd", cx);
        assert_eq!(allowed(&app, cx), (true, true));
        files.update(cx, |files, cx| files.let_phone_control(false, cx));
        disconnect(&app, cx);
        pair(&app, "ab", cx);
        assert_eq!(allowed(&app, cx), (false, true));

        // Also after the phone disconnected this computer, and what was taken back stays so.
        files.update(cx, |files, cx| files.let_phone_control(false, cx));
        let connect = app.read(cx).connect.clone();
        connect.update(cx, |connect, cx| connect.forgotten(cx));
        pair(&app, "ab", cx);
        assert_eq!(allowed(&app, cx), (false, false));
        disconnect(&app, cx);
        pair(&app, "cd", cx);
        assert_eq!(allowed(&app, cx), (true, false));
        // Switched back on, it's what every phone starts with, and that stays too.
        allow_both(&app, cx);
        disconnect(&app, cx);
        pair(&app, "cd", cx);
        assert_eq!(allowed(&app, cx), (true, true));
    }

    fn disconnect(app: &Entity<SyncBridge>, cx: &mut App) {
        let connect = app.read(cx).connect.clone();
        connect.update(cx, |connect, cx| connect.disconnect(cx));
    }

    #[test]
    fn the_first_start_comes_once_and_whole_only_where_syncbridge_never_ran() {
        // Never here: every line, before the code. Also where the system has nothing to
        // allow, because the page has the switch for starting with the computer.
        assert_eq!(first_due(false, false, true), Some(First::Whole));
        assert_eq!(first_due(false, false, false), Some(First::Whole));
        // A phone was paired here, or the old page of permissions was seen: only what isn't
        // allowed yet, and nothing where the system has nothing to allow.
        assert_eq!(first_due(false, true, true), Some(First::Missing));
        assert_eq!(first_due(false, true, false), None);
        // "Done" was pressed once: never again.
        for had_before in [false, true] {
            assert_eq!(first_due(true, had_before, true), None);
        }
    }

    #[test]
    fn starting_with_the_computer_is_only_registered_with_done_and_the_switch_on() {
        // The whole page, with its switch as it came: on.
        assert!(applies_start(Some(First::Whole), true, false));
        // Someone switched it off first: nothing is registered.
        assert!(!applies_start(Some(First::Whole), false, false));
        // Someone who had SyncBridge before keeps what they had, whatever that was.
        assert!(!applies_start(Some(First::Missing), true, false));
        assert!(!applies_start(None, true, false));
        // A build that's being worked on never registers itself.
        assert!(!applies_start(Some(First::Whole), true, true));
    }

    #[test]
    fn the_whole_page_stays_the_whole_page_until_done() {
        let whole = Some(First::Whole);
        // No phone: it's in the place of the code.
        assert_eq!(first_is(whole, false, false), (true, false));
        // A phone asks, once the network is used: the page makes way for the number.
        assert_eq!(first_is(whole, false, true), (false, false));
        // It was connected: the page is back, over the window, with its switch and "Done".
        assert_eq!(first_is(whole, true, false), (false, true));
        // Someone who had SyncBridge before: over the window, with or without a phone, and
        // not over a number that's asked about.
        let missing = Some(First::Missing);
        assert_eq!(first_is(missing, true, false), (false, true));
        assert_eq!(first_is(missing, false, false), (false, true));
        assert_eq!(first_is(missing, false, true), (false, false));
        // "Done" was pressed.
        for has_phone in [false, true] {
            assert_eq!(first_is(None, has_phone, false), (false, false));
        }
    }

    #[test]
    fn esc_in_the_window_is_never_done_on_the_whole_first_start() {
        // What isn't allowed yet, over the window: Esc puts it away, as "Done" does.
        assert!(escape_is_done(true, false, Some(First::Missing)));
        // The whole page over the window, once there's a phone: Esc is nothing.
        assert!(!escape_is_done(true, false, Some(First::Whole)));
        // The question before disconnecting is over it, and Esc is its "Stay connected".
        assert!(!escape_is_done(true, true, Some(First::Missing)));
        // Nothing is over the window.
        assert!(!escape_is_done(false, false, Some(First::Missing)));
        assert!(!escape_is_done(false, false, None));
    }

    #[test]
    fn someone_who_updated_sees_the_page_only_when_something_is_missing() {
        use Permission::{Accessibility, Notifications};
        // Everything that can be known is allowed: no page, and that's remembered.
        assert_eq!(settled(Vec::new()), None);
        // Otherwise the page lists what's missing, and keeps that list until "Done".
        let missing = vec![Notifications, Accessibility];
        assert_eq!(settled(missing.clone()), Some(missing));
    }

    #[test]
    fn the_first_start_takes_no_press_right_after_it_appeared() {
        let millis = Duration::from_millis;
        // It came up, or came back when a phone's question gave way to it: a click that
        // was on its way to "Yes, they match" or "No" can't land on "Done".
        for since in [0, 120, 499] {
            assert!(!page_takes_presses(Some(millis(since))), "{since}");
        }
        assert!(page_takes_presses(Some(READABLE_AFTER)));
        assert!(page_takes_presses(Some(millis(9000))));
        // It isn't up in the window: "Done" in the panel has the panel's own guard.
        assert!(page_takes_presses(None));
    }

    #[test]
    fn the_drawing_plays_once_and_rests() {
        let millis = Duration::from_millis;
        assert_eq!(scene_plays(millis(0), false), (0., 1.));
        assert_eq!(scene_plays(millis(200), false), (0.5, 1.));
        // It rests on its last frame, and nothing moves after that.
        assert_eq!(scene_plays(SCENE, false), (1., 1.));
        assert_eq!(scene_plays(millis(9000), false), (1., 1.));
        // Under "Reduce motion" it's the last frame at once, faded in over 150 ms.
        assert_eq!(scene_plays(millis(0), true), (1., 0.));
        assert_eq!(scene_plays(millis(75), true), (1., 0.5));
        assert_eq!(scene_plays(SCENE_FADE, true), (1., 1.));
    }

    #[test]
    fn the_menus_hear_about_every_question() {
        in_app("the_menus_hear_about_every_question");
    }

    pub fn the_menus_hear_about_every_question_inside(cx: &mut App) {
        let app = cx.new(SyncBridge::new);
        // What `background::update_menus` last saw.
        let drawn = Rc::new(Cell::new((false, false)));
        let look = |app: &Entity<SyncBridge>, cx: &App| {
            let app = app.read(cx);
            (app.phone.is_some(), app.is_asking(cx))
        };
        let seen = drawn.clone();
        cx.observe(&app, move |app, cx| seen.set(look(&app, cx)))
            .detach();
        let check = |now, cx: &App| {
            assert_eq!(look(&app, cx), now);
            assert_eq!(drawn.get(), now);
        };

        let connect = app.read(cx).connect.clone();
        for _ in 0..2 {
            // A phone asks to connect, and goes away again.
            connect.update(cx, |connect, cx| connect.is_asked("Zoë’s phone", cx));
            check((false, true), cx);
            connect.update(cx, |connect, cx| connect.refuse("123 456", cx));
            check((false, false), cx);
        }
        // The window closes with the question on it.
        connect.update(cx, |connect, cx| connect.is_asked("Zoë’s phone", cx));
        connect.update(cx, |connect, cx| connect.stop(cx));
        check((false, false), cx);

        pair(&app, "ab", cx);
        check((true, false), cx);
        for asks in [true, false] {
            app.update(cx, |app, cx| app.ask_to_disconnect(asks, cx));
            check((true, asks), cx);
        }
        connect.update(cx, |connect, cx| connect.disconnect(cx));
        check((false, false), cx);
    }
}
