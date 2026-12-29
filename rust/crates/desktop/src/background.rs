//! Keeps SyncBridge running when its window is closed, and brings the window back. It also
//! decides where things show up when they come from outside: a file from the phone, and files
//! handed over by the Finder.

use std::path::PathBuf;
use std::time::Duration;

use gpui::{
    Action, ActivationPolicy, AnyWindowHandle, App, Bounds, Entity, Global, KeyBinding, Menu,
    MenuItem, PathPromptOptions, QuitMode, Task, TitlebarOptions, WindowBounds, WindowDecorations,
    WindowOptions, actions, point, prelude::*, px, size,
};

use crate::app::{PhoneStatus, SyncBridge, controls};
use crate::outside::{Arrivals, Handed, Service};
use crate::screens::connect;
use crate::screens::{
    FileOffered, LinkAsked, NoteChanged, PermissionMissing, Question, RemoteAsked, RemoteChanged,
    Ring, Screen, Whereabouts, show_file,
};
use crate::settings::Settings;
use crate::small::{
    About, Asked, Bubble, Hint, OpenedBy, Panel, PanelPlace, Sending, Spot, raise_window_called,
};
use crate::startup;
use crate::theme;
use crate::tray::{Choice, IconPlace, RingLine, Tray, TrayPlace};
use crate::ui::{follow_reduce_motion, set_tab_keys};
use syncbridge_core::Direction;

actions!(
    syncbridge,
    [
        /// Quits when pressed twice, so a slip of the finger doesn't.
        Quit,
        QuitNow,
        CloseWindow,
        ShowFiles,
        ShowClipboard,
        ShowAlerts,
        ShowRemote,
        ShowSettings,
        /// What a line of the menu does while it can't do anything. Nobody listens for it, and
        /// that's what makes macOS draw the line grey: it asks whether anyone does, whatever
        /// `MenuItem::disabled` says.
        NotNow,
    ]
);

/// How long macOS gets to put the icon in the menu bar before anyone asks whether it's there.
const ICON_APPEARS: Duration = Duration::from_secs(2);

/// What the big window is called. No other window of the app is.
const TITLE: &str = "SyncBridge";

/// The screens that the menus lead to.
const IN_MENU: [Screen; 5] = [
    Screen::Settings,
    Screen::Files,
    Screen::Clipboard,
    Screen::Notifications,
    Screen::Remote,
];

/// Which lines of the menus can be picked right now.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
struct CanPick {
    /// In the order of `IN_MENU`.
    screens: [bool; IN_MENU.len()],
    /// There's a window to close. In the Dock the app can go on without one.
    close: bool,
}

/// How soon the second press of the quit shortcut has to come.
const QUIT_AGAIN: Duration = Duration::from_secs(2);

/// Lives as long as the app, unlike its windows.
struct Running {
    app: Entity<SyncBridge>,
    /// The big window was asked for, and isn't there yet.
    is_opening: bool,
    /// `None` where there's no icon to bring the window back with.
    tray: Option<Tray>,
    /// The small windows. Like the app, they're there whether they're open or not.
    bubble: Entity<Bubble>,
    sending: Entity<Sending>,
    /// The spot around the pointer, while the phone shows slides.
    spot: Entity<Spot>,
    /// The panel under the icon, for what's done day to day without the big window.
    panel: Entity<Panel>,
    /// What the icon's menu was last told, so that it's only told what's new.
    tray_says: Option<TraySays>,
    /// Waiting for a second press of the quit shortcut, which this window asks for. It gives up by
    /// itself.
    quitting: Option<(Asks, Task<()>)>,
    /// Closing the window leaves the icon, which brings it back.
    can_hide: bool,
    menu: CanPick,
    /// "Send to phone" in the Finder's right-click menu. `None` where there's no such thing.
    _service: Option<Service>,
}

impl Global for Running {}

/// Starts everything, and opens the window. Two things keep the window closed: files that are
/// handed over along with starting the app, which get a small window of their own, and the
/// computer starting the app by itself (`quietly`), when nobody asked to see it.
pub fn start(cx: &mut App, handed: Handed, mut arrivals: Arrivals, quietly: bool) {
    // The name on notifications. Linux and Windows need it: GPUI does nothing with it on a Mac,
    // where the app bundle says who's talking.
    cx.set_app_identity("com.nascent.syncbridge", "SyncBridge");
    // Before anything is drawn, and before anything else keeps a choice or pairs a phone.
    theme::start(connect::was_paired());
    startup::catch_up();
    follow_reduce_motion(cx);
    let app = cx.new(SyncBridge::new);
    let files = app.read(cx).files.clone();
    let bubble = cx.new(|cx| Bubble::new(files.clone(), cx));
    let sending = cx.new(|cx| Sending::new(files.clone(), cx));
    let spot = cx.new(|_| Spot::new(files.clone()));
    let panel = cx.new(|cx| Panel::new(app.clone(), cx));
    cx.subscribe(&files, |_, _: &FileOffered, cx| something_came(cx))
        .detach();
    cx.subscribe(&files, |_, _: &RemoteAsked, cx| something_came(cx))
        .detach();
    cx.subscribe(&files, |_, _: &LinkAsked, cx| something_came(cx))
        .detach();
    cx.subscribe(&files, |_, _: &NoteChanged, cx| note_changed(cx))
        .detach();
    cx.subscribe(&files, |_, _: &RemoteChanged, cx| remote_changed(cx))
        .detach();
    cx.subscribe(&files, |_, _: &PermissionMissing, cx| {
        permission_missing(cx)
    })
    .detach();

    // What came along with starting the app is already there.
    let mut came_along = Vec::new();
    while let Ok(paths) = arrivals.try_recv() {
        came_along.push(paths);
    }
    let came_with_files = !came_along.is_empty();
    cx.spawn(async move |cx| {
        while let Ok(paths) = arrivals.recv().await {
            cx.update(|cx| send(paths, cx));
        }
    })
    .detach();

    let (choices, mut picked) = futures_channel::mpsc::unbounded();
    let tray = Tray::new(choices);
    // Linux may have nowhere to show the icon yet, and says so right away. When a panel shows up
    // later, `IconIsBack` follows.
    let has_panel = !matches!(picked.try_recv(), Ok(Choice::IconIsGone));
    let has_icon = tray.is_some() && has_panel;
    set_can_hide(has_icon, cx);
    cx.spawn(async move |cx| {
        while let Ok(choice) = picked.recv().await {
            cx.update(|cx| match choice {
                Choice::Open => open_window(cx),
                Choice::SendFiles => choose_files(cx),
                Choice::Quit => cx.quit(),
                Choice::Panel => panel_asked_for(cx),
                Choice::Settings => show(Screen::Settings, cx),
                Choice::ShowFile(id) => show_file_from_phone(id, cx),
                Choice::SyncClipboard(on) => {
                    let clipboard = cx.global::<Running>().app.read(cx).clipboard.clone();
                    clipboard.update(cx, |clips, cx| clips.sync(on, cx));
                }
                Choice::ShowAlerts(on) => {
                    let alerts = cx.global::<Running>().app.read(cx).notifications.clone();
                    alerts.update(cx, |list, cx| list.show(on, cx));
                }
                Choice::StopRemote => stop_remote(cx),
                Choice::Ring => with_files(cx, |files, cx| files.ring(true, cx)),
                Choice::StopRing => with_files(cx, |files, _| files.stop_ring()),
                Choice::MenuOpened => with_files(cx, |files, cx| files.menu_opened(cx)),
                Choice::OpenOnPhone(address) => with_files(cx, |files, cx| {
                    files.offer_address(address, true, cx);
                }),
                Choice::IconIsBack => set_can_hide(true, cx),
                Choice::IconIsGone => {
                    set_can_hide(false, cx);
                    // Otherwise there's no way back to it.
                    if !is_window_open(cx) {
                        open_window(cx);
                    }
                }
            });
        }
    })
    .detach();
    cx.set_global(Running {
        app,
        is_opening: false,
        tray,
        bubble,
        sending,
        spot,
        panel,
        tray_says: None,
        quitting: None,
        can_hide: has_icon,
        menu: CanPick::default(),
        _service: Service::start(handed),
    });
    update_tray(cx);
    cx.subscribe(
        &cx.global::<Running>().app.clone(),
        |_, _: &PhoneStatus, cx| update_tray(cx),
    )
    .detach();

    set_shortcuts(cx);
    draw_menus(cx);
    let running = cx.global::<Running>();
    let (app, sending) = (running.app.clone(), running.sending.clone());
    // What the icon's menu lists changes with the files and the two switches.
    let read = app.read(cx);
    let (files, alerts) = (read.files.clone(), read.notifications.clone());
    cx.observe(&files, |_, cx| update_tray(cx)).detach();
    cx.observe(&alerts, |_, cx| update_tray(cx)).detach();
    cx.observe(&app, |_, cx| update_menus(cx)).detach();
    cx.observe(&sending, |_, cx| update_menus(cx)).detach();
    let_go_when_quitting(cx);
    cx.on_window_closed(|cx, closed| {
        let running = cx.global::<Running>();
        let (app, bubble, sending) = (
            running.app.clone(),
            running.bubble.clone(),
            running.sending.clone(),
        );
        let (spot, panel) = (running.spot.clone(), running.panel.clone());
        let was_open = is_window_open(cx);
        // Each of them knows whether it was theirs.
        let was_panel = panel.update(cx, |panel, cx| panel.window_closed(closed, cx));
        app.update(cx, |app, cx| app.window_closed(closed, cx));
        bubble.update(cx, |bubble, _| bubble.window_closed(closed));
        spot.update(cx, |spot, _| spot.window_closed(closed));
        sending.update(cx, |sending, cx| sending.window_closed(closed, cx));
        // Nobody can see the question any more, so the next press is the first one again.
        let asks = cx
            .global::<Running>()
            .quitting
            .as_ref()
            .map(|(asks, _)| *asks);
        if asks.is_some_and(|asks| window_of(asks, cx).is_none()) {
            cx.global_mut::<Running>().quitting = None;
        }
        update_menus(cx);
        if !is_window_open(cx) {
            show_in_dock(false, cx);
        }
        // A question that was in the panel still waits for its answer, so the bubble asks.
        if was_panel {
            cx.defer(panel_closed);
        }
        // The big window was closed, and SyncBridge goes on under its icon. That's said once.
        if was_open && !is_window_open(cx) {
            cx.defer(|cx| say_once(Hint::StillRunning, cx));
        }
    })
    .detach();

    // Files from the Finder's right-click menu arrive a moment after the app has started.
    let are_files_coming = came_with_files || Service::started_the_app();
    for paths in came_along.drain(..) {
        send(paths, cx);
    }
    // Someone who started it in a terminal reads there where it is.
    if cfg!(target_os = "linux") && quietly && std::io::IsTerminal::is_terminal(&std::io::stdout())
    {
        let app = cx.global::<Running>().app.read(cx);
        let phone = app.phone.as_ref().map(|phone| phone.name.as_str());
        for line in in_a_terminal(has_icon, phone) {
            println!("{line}");
        }
    }
    // Without an icon, the window is the only way to reach the app.
    if !(are_files_coming || quietly && has_icon) {
        open_window(cx);
    } else {
        // It started out of the Dock (`main.rs`), and stays out if the icon shows up.
        cx.spawn(async move |cx| {
            cx.background_executor().timer(ICON_APPEARS).await;
            cx.update(|cx| {
                if !is_window_open(cx) {
                    show_in_dock(false, cx);
                    // The computer started it, and no window came. That's said once.
                    if quietly {
                        say_once(Hint::Started, cx);
                    }
                }
            });
        })
        .detach();
    }
}

/// What someone reads who started SyncBridge without a window in a terminal. `has_icon` says
/// that the desktop has a place for its icon, and `phone` is the one it's connected with.
fn in_a_terminal(has_icon: bool, phone: Option<&str>) -> Vec<String> {
    if !has_icon {
        return vec![
            "This desktop has no place for SyncBridge’s icon,".into(),
            "so its window is open instead.".into(),
        ];
    }
    let mut lines = vec!["SyncBridge is running without a window.".to_owned()];
    lines.extend(phone.map(|phone| format!("Looking for {phone} on this network.")));
    lines.push("Its icon is beside the clock. Quit from there, or with Ctrl+C here.".into());
    lines
}

/// Says once, from the icon, that SyncBridge is there without its window. Only where the icon
/// can say it, in a bubble under it or by itself, and only if it's really said: then it's
/// remembered, and never comes again. Windows may hold back what its icon says while someone
/// doesn't want to be disturbed, and doesn't tell: there it counts as said once it's handed over.
fn say_once(hint: Hint, cx: &mut App) {
    let settings = Settings::load();
    let was_said = match hint {
        Hint::Started => settings.saw_start_hint,
        Hint::StillRunning => settings.saw_close_hint,
    };
    let running = cx.global::<Running>();
    let (bubble, panel) = (running.bubble.clone(), running.panel.clone());
    let is_due = says_hint(was_said, panel.read(cx).is_open());
    let icon = running.tray.as_ref().and_then(Tray::icon_place);
    // On a Mac the bubble under the icon says it. On Windows nothing hangs under the icon,
    // and the icon says it itself, the way Windows lets an icon speak.
    let was_said_now = match icon.filter(|_| is_due) {
        Some(icon) => bubble.update(cx, |bubble, cx| bubble.hint(icon, hint, cx)),
        None => {
            let (title, words) = hint.words();
            let tray = running.tray.as_ref().filter(|_| is_due && running.can_hide);
            tray.is_some_and(|tray| tray.say(title, words))
        }
    };
    if was_said_now {
        let mut settings = settings;
        match hint {
            Hint::Started => settings.saw_start_hint = true,
            Hint::StillRunning => settings.saw_close_hint = true,
        }
        // If it can't be saved, it's said once more the next time.
        let _ = settings.save();
    }
}

/// Whether the hint is due: it wasn't said before, and the panel isn't open, which already shows
/// where SyncBridge is.
fn says_hint(was_said: bool, is_panel_open: bool) -> bool {
    !was_said && !is_panel_open
}

/// Opens the panel at this place, with the keyboard in it. This is what a tray on any system
/// calls: under the icon on a Mac, a small window of its own where nothing can hang from an
/// icon. Whatever the bubble said is in the panel too, so the bubble makes room.
pub fn open_panel(place: PanelPlace, cx: &mut App) {
    open_panel_for(place, OpenedBy::Person, cx);
}

fn open_panel_for(place: PanelPlace, by: OpenedBy, cx: &mut App) {
    let running = cx.global::<Running>();
    let (bubble, panel) = (running.bubble.clone(), running.panel.clone());
    bubble.update(cx, |bubble, cx| bubble.make_room(cx));
    panel.update(cx, |panel, cx| panel.open(place, by, cx));
}

/// The icon was clicked, or "Open the panel" was chosen in a plain menu. Under the icon the
/// panel opens, or closes if it's open. Where nobody says where the icon is, it's a small window
/// of its own, which may be behind others: that one never closes for this, it comes forward.
fn panel_asked_for(cx: &mut App) {
    let running = cx.global::<Running>();
    let panel = running.panel.clone();
    let tray = running.tray.as_ref();
    let place = panel_place(
        tray.and_then(Tray::icon_place),
        tray.and_then(Tray::above_place),
    );
    match panel.read(cx).when_asked_for() {
        Asked::Open | Asked::ComeForward => open_panel(place, cx),
        Asked::Close => panel.update(cx, |panel, cx| panel.close(cx)),
        Asked::Nothing => {}
    }
}

/// Where the panel opens: under the icon on a Mac, upwards from it on Windows, and as a window
/// of its own where the system doesn't say where the icon is.
fn panel_place(under: Option<IconPlace>, above: Option<TrayPlace>) -> PanelPlace {
    match (under, above) {
        (Some(icon), _) => PanelPlace::Under(icon),
        (None, Some(tray)) => PanelPlace::Above(tray),
        (None, None) => PanelPlace::Window,
    }
}

/// macOS doesn't let the phone control this computer yet. The line that says so, with the
/// button that makes macOS ask, is on Remote: in the panel if that's what someone is using, and
/// in the big window otherwise. Nobody is sent from the one to the other.
fn permission_missing(cx: &mut App) {
    if is_panel_open(cx) {
        let panel = cx.global::<Running>().panel.clone();
        panel.update(cx, |panel, cx| panel.show_remote(cx));
    } else {
        show(Screen::Remote, cx);
    }
}

fn is_panel_open(cx: &App) -> bool {
    cx.global::<Running>().panel.read(cx).is_open()
}

/// "Latest files" in a plain menu: shows the file with this number in its folder.
fn show_file_from_phone(id: u64, cx: &mut App) {
    let files = cx.global::<Running>().app.read(cx).files.read(cx);
    let path = files.transfer(id).and_then(|file| file.path.clone());
    show_file(path.as_deref(), cx);
}

fn stop_remote(cx: &mut App) {
    with_files(cx, |files, cx| files.stop_remote(cx));
}

/// Does something with what has the link to the phone.
fn with_files(
    cx: &mut App,
    act: impl FnOnce(&mut crate::screens::FilesScreen, &mut gpui::Context<crate::screens::FilesScreen>),
) {
    let files = cx.global::<Running>().app.read(cx).files.clone();
    files.update(cx, act);
}

/// A button that the phone holds down would stay down after the program is gone. So quitting waits
/// the few milliseconds it takes to let go. GPUI gives it 200 at most.
fn let_go_when_quitting(cx: &mut App) {
    const LOOK_EVERY: Duration = Duration::from_millis(5);
    cx.on_app_quit(|cx| {
        // Windows leaves an icon beside the clock when its program just ends, until the pointer
        // passes over it. So it's taken away first.
        if cfg!(windows) {
            cx.global_mut::<Running>().tray = None;
        }
        let files = cx.global::<Running>().app.read(cx).files.clone();
        let control = files.update(cx, |files, _| files.let_go_of_remote());
        let executor = cx.background_executor().clone();
        async move {
            while control
                .as_ref()
                .is_some_and(|control| !control.has_let_go())
            {
                executor.timer(LOOK_EVERY).await;
            }
        }
    })
    .detach();
}

/// SyncBridge is in the Dock while its big window is open, and only in the menu bar once that's
/// closed. When macOS isn't showing the icon there, as when the menu bar is full, SyncBridge stays
/// in the Dock, or there'd be no way back to it. Only a Mac has a Dock.
fn show_in_dock(show: bool, cx: &mut App) {
    let tray = cx.global::<Running>().tray.as_ref();
    let is_icon_there = tray.and_then(Tray::icon_place).is_some();
    cx.set_activation_policy(if show || !is_icon_there {
        ActivationPolicy::Regular
    } else {
        ActivationPolicy::Accessory
    });
}

/// Where something that the phone offers shows up, besides the Files screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shows {
    /// In the bubble under the icon. The window stays as it is.
    InBubble,
    /// In the big window, which opens for it.
    InWindow,
}

/// `None` if there's nothing to do: it's already there to see, or there's no bubble and nothing to
/// ask, because files are taken without asking.
fn where_it_shows(is_in_front: bool, has_icon: bool, is_asking: bool) -> Option<Shows> {
    if is_in_front {
        None
    } else if has_icon {
        Some(Shows::InBubble)
    } else {
        is_asking.then_some(Shows::InWindow)
    }
}

/// There's something to see from the phone: it wants to send something or to control this computer,
/// or it's already sending because nobody has to be asked.
fn something_came(cx: &mut App) {
    let running = cx.global::<Running>();
    let (app, bubble, panel) = (
        running.app.clone(),
        running.bubble.clone(),
        running.panel.clone(),
    );
    let icon = running.tray.as_ref().and_then(Tray::icon_place);

    let is_in_front = is_showing_files(cx);
    let files = app.read(cx).files.read(cx);
    let waits = files.offer().is_some() || files.asked_address().is_some();
    if files.is_controlled() && waits {
        // It's asked about once the phone lets go: see `remote_changed`.
        return;
    }
    let is_asking = files.question().is_some();
    // The open panel has the question above its row of icons, and the file in its list. As a
    // window of its own it may be behind others, where nobody sees the question.
    if is_panel_open(cx) {
        if is_asking {
            panel.update(cx, |panel, cx| panel.question_came(cx));
        }
        return;
    }
    match where_it_shows(is_in_front, icon.is_some(), is_asking) {
        Some(Shows::InBubble) => {
            if let Some(icon) = icon {
                bubble.update(cx, |bubble, cx| bubble.show(icon, About::Phone, cx));
            }
        }
        Some(Shows::InWindow) => ask_in_window(cx),
        None => {}
    }
}

/// The panel was closed with a question still in it. Under the icon the bubble asks it, as it
/// does whenever the panel is closed. Where there's no bubble, nothing opens: someone closed the
/// panel, and it stays closed. The question waits in it and on the Files screen, until they open
/// one of them or the phone asks something new.
fn panel_closed(cx: &mut App) {
    let running = cx.global::<Running>();
    let (app, bubble) = (running.app.clone(), running.bubble.clone());
    let icon = running.tray.as_ref().and_then(Tray::icon_place);
    let is_in_front = is_showing_files(cx);
    let files = app.read(cx).files.read(cx);
    let waits = files.offer().is_some() || files.asked_address().is_some();
    // While the phone has the pointer, that's asked about once it lets go: see `remote_changed`.
    let is_asking = files.question().is_some() && !(files.is_controlled() && waits);
    let shows = after_panel_closed(is_in_front, icon.is_some(), is_asking);
    if let (Some(Shows::InBubble), Some(icon)) = (shows, icon) {
        bubble.update(cx, |bubble, cx| bubble.show(icon, About::Phone, cx));
    }
}

/// Where a question that was in the panel shows once the panel is closed. Never in a window
/// that opens by itself.
fn after_panel_closed(is_in_front: bool, has_icon: bool, is_asking: bool) -> Option<Shows> {
    let shows = where_it_shows(is_in_front, has_icon, is_asking);
    shows.filter(|shows| is_asking && *shows == Shows::InBubble)
}

/// The phone let go of this computer, so what waited for that is asked now. Or it took over,
/// and may want the spot around the pointer.
fn remote_changed(cx: &mut App) {
    let spot = cx.global::<Running>().spot.clone();
    spot.update(cx, |spot, cx| spot.remote_changed(cx));
    let files = cx.global::<Running>().app.read(cx).files.read(cx);
    if files.question().is_some() {
        something_came(cx);
    }
}

/// Something was chosen in the icon's menu, and how that goes is something else now. The bubble
/// under the icon says it, because there may be no window. Where nothing says where the icon is,
/// the menu's own lines say it.
fn note_changed(cx: &mut App) {
    let running = cx.global::<Running>();
    let (app, bubble) = (running.app.clone(), running.bubble.clone());
    let icon = running.tray.as_ref().and_then(Tray::icon_place);
    // The open panel hangs in the same place, and says how the phone stands itself.
    let has_note = app.read(cx).files.read(cx).note().is_some() && !is_panel_open(cx);
    if let Some(icon) = icon.filter(|_| has_note) {
        bubble.update(cx, |bubble, cx| bubble.show(icon, About::Note, cx));
    }
}

/// Whether someone is looking at the Files screen: the big window is in front, and shows it.
pub fn is_showing_files(cx: &mut App) -> bool {
    let app = cx.global::<Running>().app.clone();
    let window = app.read(cx).window();
    let is_in_front = window.is_some_and(|window| {
        let is_in_front = window.update(cx, |_, window, _| window.is_window_active());
        is_in_front.unwrap_or(false)
    });
    is_in_front && app.read(cx).screen == Screen::Files
}

/// Asks in the big window, where there's no bubble to ask in: on Linux, and when macOS isn't showing
/// the icon. Without a question, nothing opens.
pub fn ask_in_window(cx: &mut App) {
    let app = cx.global::<Running>().app.clone();
    let question = app.read(cx).files.read(cx).question();
    let Some(question) = question else {
        return;
    };
    // Where nothing hangs from an icon, the panel is a small window, and that's where a question
    // goes. It doesn't take the keyboard for it.
    if !cfg!(target_os = "macos") && leaves_an_icon(cx) && !is_window_open(cx) {
        return open_panel_for(PanelPlace::Window, OpenedBy::Question, cx);
    }
    app.update(cx, |app, cx| app.open(Screen::Files, cx));
    match question {
        // It shows up in front, and whoever is typing goes on typing where they were.
        Question::Remote | Question::Link(_) => open_quietly(cx),
        // The app may be running without a window, and the phone is waiting for an answer.
        Question::File(_) if !is_window_open(cx) => open_window(cx),
        Question::File(_) => {}
    }
}

/// Sends what was handed in from outside, and shows it in a small window. The big one stays as
/// it is.
fn send(paths: Vec<PathBuf>, cx: &mut App) {
    let sending = cx.global::<Running>().sending.clone();
    sending.update(cx, |sending, cx| sending.send(paths, cx));
}

/// "Send files…" in the icon's menu. What's picked goes the same way as files from the Finder, so the
/// small window shows how it's going. The big one stays as it is.
pub fn choose_files(cx: &mut App) {
    // The menu belongs to an app that isn't in front, and its picker would be behind the others.
    cx.activate(true);
    // The pickers of Windows and of Linux can't offer files and folders together. Asked for
    // both, they only offer folders, so there it's files, and a folder is dropped on the window.
    let choice = cx.prompt_for_paths(PathPromptOptions {
        files: true,
        directories: cx.can_select_mixed_files_and_dirs(),
        multiple: true,
        prompt: Some("Send".into()),
    });
    cx.spawn(async move |cx| {
        let choice = choice.await;
        cx.update(|cx| match choice {
            Ok(Ok(Some(paths))) => send(paths, cx),
            // Files can be dropped there.
            Ok(Err(_)) => show(Screen::Files, cx),
            // Cancelled.
            _ => {}
        });
    })
    .detach();
}

/// Whether the big window is open. The small ones don't count.
fn is_window_open(cx: &App) -> bool {
    cx.global::<Running>().app.read(cx).window().is_some()
}

/// Without an icon, closing the window quits the app on Linux, so that it never runs where nobody
/// can find it. On a Mac there's always the Dock.
fn set_can_hide(can_hide: bool, cx: &mut App) {
    if cx.has_global::<Running>() {
        let running = cx.global_mut::<Running>();
        running.can_hide = can_hide;
        // "What you can do" says what closing the window does.
        running.app.clone().update(cx, |_, cx| cx.notify());
    }
    cx.set_quit_mode(if can_hide {
        QuitMode::Explicit
    } else {
        QuitMode::Default
    });
}

/// Whether SyncBridge's icon is there to see, and stays when the window is closed.
pub fn leaves_an_icon(cx: &App) -> bool {
    let running = cx.global::<Running>();
    let Some(tray) = &running.tray else {
        return false;
    };
    // macOS says where it is, and nothing if it's hidden. Linux says it when there's no panel.
    if cfg!(target_os = "macos") {
        tray.icon_place().is_some()
    } else {
        running.can_hide
    }
}

fn set_shortcuts(cx: &mut App) {
    // The screens are in the order of the sidebar.
    let [quit, close, files, clipboard, alerts, remote, settings] = if cfg!(target_os = "macos") {
        [
            "cmd-q", "cmd-w", "cmd-1", "cmd-2", "cmd-3", "cmd-4", "cmd-,",
        ]
    } else {
        [
            "ctrl-q", "ctrl-w", "ctrl-1", "ctrl-2", "ctrl-3", "ctrl-4", "ctrl-,",
        ]
    };
    cx.bind_keys([
        KeyBinding::new(quit, Quit, None),
        KeyBinding::new(close, CloseWindow, None),
        KeyBinding::new(files, ShowFiles, None),
        KeyBinding::new(clipboard, ShowClipboard, None),
        KeyBinding::new(alerts, ShowAlerts, None),
        KeyBinding::new(remote, ShowRemote, None),
        KeyBinding::new(settings, ShowSettings, None),
    ]);
    set_tab_keys(cx);

    cx.on_action(|_: &ShowFiles, cx| cx.defer(|cx| show(Screen::Files, cx)));
    cx.on_action(|_: &ShowClipboard, cx| cx.defer(|cx| show(Screen::Clipboard, cx)));
    cx.on_action(|_: &ShowAlerts, cx| cx.defer(|cx| show(Screen::Notifications, cx)));
    cx.on_action(|_: &ShowRemote, cx| cx.defer(|cx| show(Screen::Remote, cx)));
    cx.on_action(|_: &ShowSettings, cx| cx.defer(|cx| show(Screen::Settings, cx)));

    // Later, because the window is still busy with the key press.
    cx.on_action(|_: &Quit, cx| cx.defer(press_quit));
    cx.on_action(|_: &QuitNow, cx| cx.quit());
    cx.on_action(|_: &CloseWindow, cx| {
        // Later, because the window is still busy with the key press.
        cx.defer(|cx| {
            // The one in front. If the system can't say which that is, the big one.
            let big = cx.global::<Running>().app.read(cx).window();
            if let Some(window) = cx.active_window().or(big) {
                let _ = window.update(cx, |_, window, _| window.remove_window());
            }
        });
    });
}

fn draw_menus(cx: &mut App) {
    let can_pick = can_pick(cx);
    cx.global_mut::<Running>().menu = can_pick;
    let [settings, files, clipboard, alerts, remote] = can_pick.screens;
    fn line(name: &'static str, action: impl Action, can_pick: bool) -> MenuItem {
        if can_pick {
            MenuItem::action(name, action)
        } else {
            MenuItem::action(name, NotNow).disabled(true)
        }
    }
    // Choosing it from the menu is no accident, so that quits right away.
    cx.set_menus([
        Menu::new("SyncBridge").items([
            line("Settings…", ShowSettings, settings),
            MenuItem::separator(),
            MenuItem::action("Quit SyncBridge", QuitNow),
        ]),
        Menu::new("View").items([
            line(Screen::Files.title(), ShowFiles, files),
            line(Screen::Clipboard.title(), ShowClipboard, clipboard),
            line(Screen::Notifications.title(), ShowAlerts, alerts),
            line(Screen::Remote.title(), ShowRemote, remote),
        ]),
        Menu::new("Window").items([line("Close Window", CloseWindow, can_pick.close)]),
    ]);
}

/// Something about the app changed, and maybe what can be opened.
fn update_menus(cx: &mut App) {
    if can_pick(cx) != cx.global::<Running>().menu {
        draw_menus(cx);
    }
}

fn can_pick(cx: &App) -> CanPick {
    CanPick {
        screens: IN_MENU.map(|screen| can_open_now(screen, cx)),
        close: [Asks::Big, Asks::Sending]
            .iter()
            .any(|asks| window_of(*asks, cx).is_some()),
    }
}

fn can_open_now(screen: Screen, cx: &App) -> bool {
    let app = cx.global::<Running>().app.read(cx);
    can_open(screen, app.phone.is_some(), app.is_asking(cx))
}

/// Whether the menus and the shortcuts can open this screen. Settings are about this computer too.
/// Everything else is about the phone. A question that's there has to be answered first.
fn can_open(screen: Screen, has_phone: bool, is_asking: bool) -> bool {
    !is_asking && (has_phone || !screen.needs_phone())
}

/// Opens the window where a phone can be connected.
pub fn connect_a_phone(cx: &mut App) {
    let app = cx.global::<Running>().app.clone();
    app.update(cx, |app, cx| {
        // Without a phone, that's what's there unless Settings are over it.
        if app.phone.is_none() {
            app.open(Screen::Files, cx);
        }
    });
    open_window(cx);
}

/// Shows a screen in the big window, which opens if it isn't. If the screen can't be opened now, the
/// window shows why: the question, or the code to connect a phone with.
pub fn show(screen: Screen, cx: &mut App) {
    if can_open_now(screen, cx) {
        let app = cx.global::<Running>().app.clone();
        app.update(cx, |app, cx| app.open(screen, cx));
    }
    open_window(cx);
}

/// Opens Settings on its page of permissions, in the big window. On Linux that's where the
/// firewall is asked, and where the page with the code leads while the phone is kept out.
pub fn show_permissions(cx: &mut App) {
    show(Screen::Settings, cx);
    let settings = cx.global::<Running>().app.read(cx).settings.clone();
    settings.update(cx, |settings, cx| settings.show_permissions(cx));
}

/// The windows that can ask for a second press of the quit shortcut.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Asks {
    Big,
    Sending,
    Bubble,
    /// The panel under the icon, so that no window has to open to ask.
    Panel,
}

/// Where to ask for a second press: in the window in front, or in the first one that's open.
/// `None` quits right away, because there's nothing to lose and the big window isn't open.
/// `open` has the big window first.
fn where_to_ask(in_front: Option<Asks>, open: &[Asks], is_moving: bool) -> Option<Asks> {
    let is_big_open = open.contains(&Asks::Big);
    if !is_big_open && !is_moving {
        return None;
    }
    // With nothing open at all, the big window opens to ask.
    in_front.or(open.first().copied()).or(Some(Asks::Big))
}

fn window_of(asks: Asks, cx: &App) -> Option<AnyWindowHandle> {
    let running = cx.global::<Running>();
    match asks {
        Asks::Big => running.app.read(cx).window(),
        Asks::Sending => running.sending.read(cx).window(),
        Asks::Bubble => running.bubble.read(cx).window(),
        Asks::Panel => running.panel.read(cx).window(),
    }
}

/// Quits on the second press. Holding the keys counts too.
fn press_quit(cx: &mut App) {
    if cx.global::<Running>().quitting.is_some() {
        return cx.quit();
    }
    let mut open = vec![Asks::Big, Asks::Sending, Asks::Bubble, Asks::Panel];
    open.retain(|asks| window_of(*asks, cx).is_some());
    let front = cx.active_window().map(|window| window.window_id());
    let is_in_front = |asks: &Asks| window_of(*asks, cx).map(|window| window.window_id()) == front;
    let in_front = open.iter().copied().find(is_in_front);
    let is_moving = cx
        .global::<Running>()
        .app
        .read(cx)
        .files
        .read(cx)
        .is_moving();

    let Some(asks) = where_to_ask(in_front, &open, is_moving) else {
        return cx.quit();
    };
    if open.is_empty() {
        open_window(cx);
    }
    hint_at_quitting(asks, true, cx);
    let gives_up = cx.spawn(async move |cx| {
        cx.background_executor().timer(QUIT_AGAIN).await;
        cx.update(|cx| {
            hint_at_quitting(asks, false, cx);
            cx.global_mut::<Running>().quitting = None;
        });
    });
    cx.global_mut::<Running>().quitting = Some((asks, gives_up));
}

fn hint_at_quitting(asks: Asks, show: bool, cx: &mut App) {
    let running = cx.global::<Running>();
    let (app, bubble, sending) = (
        running.app.clone(),
        running.bubble.clone(),
        running.sending.clone(),
    );
    let panel = running.panel.clone();
    match asks {
        Asks::Big => app.update(cx, |app, cx| app.hint_at_quitting(show, cx)),
        Asks::Sending => sending.update(cx, |sending, cx| sending.hint_at_quitting(show, cx)),
        Asks::Bubble => bubble.update(cx, |bubble, cx| bubble.hint_at_quitting(show, cx)),
        Asks::Panel => panel.update(cx, |panel, cx| panel.hint_at_quitting(show, cx)),
    }
}

/// Opens the window, or brings it forward if it's already open.
pub fn open_window(cx: &mut App) {
    // First, so that it comes to the front as an app that has a Dock icon and menus.
    show_in_dock(true, cx);
    cx.activate(true);
    if let Some(window) = cx.global::<Running>().app.read(cx).window() {
        let _ = window.update(cx, |_, window, _| window.activate_window());
        return;
    }
    make_window(true, cx);
}

/// The same, but whatever someone is doing keeps the keyboard.
fn open_quietly(cx: &mut App) {
    show_in_dock(true, cx);
    if is_window_open(cx) {
        // Later, when nothing is busy with the app: the system may answer right away.
        cx.spawn(async move |_| raise_window_called(TITLE)).detach();
    } else {
        make_window(false, cx);
    }
}

fn make_window(takes_focus: bool, cx: &mut App) {
    let app = cx.global::<Running>().app.clone();
    // Asked for twice before it's there, as with a double click on the icon, it's still one.
    if std::mem::replace(&mut cx.global_mut::<Running>().is_opening, true) {
        return;
    }

    let bounds = Bounds::centered(None, size(px(900.), px(680.)), cx);
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        window_min_size: Some(size(px(760.), px(640.))),
        titlebar: Some(TitlebarOptions {
            title: Some(TITLE.into()),
            // On a Mac the window buttons sit in the app's own colour. On Windows the app
            // draws the whole bar itself (`ui::title_bar`). Elsewhere the desktop draws it.
            appears_transparent: cfg!(any(target_os = "macos", windows)),
            traffic_light_position: Some(point(px(10.), px(12.))),
        }),
        focus: takes_focus,
        // We move the window ourselves (see `ui::window_drag_area`). Otherwise macOS
        // delays clicks on buttons near the top of the window.
        app_owns_titlebar_drag: true,
        window_decorations: Some(WindowDecorations::Server),
        app_id: Some("com.nascent.syncbridge".into()),
        ..Default::default()
    };
    let window = cx.open_window(options, move |window, cx| {
        app.update(cx, |app, cx| app.window_opened(window, cx));
        app
    });
    cx.spawn(async move |cx| {
        let opened = window.await;
        if !takes_focus {
            raise_window_called(TITLE);
        }
        cx.update(|cx| {
            cx.global_mut::<Running>().is_opening = false;
            if let Err(error) = opened {
                // Files still come and go, and the icon can try again.
                eprintln!("The window didn’t open: {error:#}");
                show_in_dock(false, cx);
            }
        });
    })
    .detach();
}

/// Everything the icon and its menu are told.
#[derive(Clone, Debug, PartialEq, Eq)]
struct TraySays {
    status: String,
    is_controlled: bool,
    has_phone: bool,
    ring: RingLine,
    /// `None` without a phone.
    offers_link: Option<bool>,
    /// The newest files that came from the phone: each one's number and name.
    latest: Vec<(u64, String)>,
    syncs: bool,
    shows_alerts: bool,
}

fn update_tray(cx: &mut App) {
    let running = cx.global::<Running>();
    let Some(tray) = &running.tray else {
        return;
    };
    let app = running.app.read(cx);
    let files = app.files.read(cx);
    let is_controlled = files.is_controlled();
    let has_phone = app.phone.is_some();
    let ring = files.ring_state();
    let opens_links = files.is_connected() && files.phone_can().open_links;
    // What's copied is only looked at while it's synced.
    let syncs = app.clipboard.read(cx).is_syncing();
    let status = match &app.phone {
        Some(phone) => status(
            &phone.name,
            files.whereabouts(),
            is_controlled,
            ring == Ring::Ringing,
            app.about_phone(phone, cx),
        ),
        None => without_phone(app.left.as_deref()),
    };
    let saved = files.latest(LATEST).into_iter();
    let saved = saved.filter(|file| file.direction == Direction::FromPhone && file.path.is_some());
    let says = TraySays {
        status,
        is_controlled,
        // Without one there's nobody to send anything to.
        has_phone,
        ring: ring_line(has_phone, ring, files.can_ring()),
        offers_link: has_phone.then_some(opens_links && syncs),
        latest: saved.map(|file| (file.id, file.name)).collect(),
        syncs,
        shows_alerts: app.notifications.read(cx).shows(),
    };
    // This runs whenever a file moves on, and the menu only has to hear what's new.
    if running.tray_says.as_ref() == Some(&says) {
        return;
    }
    tray.set_controlled(says.is_controlled);
    tray.set_can_send(says.has_phone);
    tray.set_ring(says.ring);
    tray.set_can_offer_link(says.offers_link);
    tray.set_latest(&says.latest);
    tray.set_switches(says.syncs, says.shows_alerts);
    tray.set_status(&says.status);
    cx.global_mut::<Running>().tray_says = Some(says);
}

/// How many of the newest files the menu looks through for ones to show.
const LATEST: usize = 8;

/// What the tray says about a connected phone. `about` is what the sidebar says.
fn status(
    name: &str,
    whereabouts: Whereabouts,
    is_controlled: bool,
    is_ringing: bool,
    about: String,
) -> String {
    match whereabouts {
        _ if is_controlled => controls(name),
        _ if is_ringing => format!("{name} is ringing"),
        Whereabouts::Here => format!("{name} is here"),
        _ => about,
    }
}

/// How the menu's line about ringing stands. Away, or with a phone that can't ring, it's dimmed
/// in its place: a menu keeps its lines where they are.
fn ring_line(has_phone: bool, ring: Ring, can_ring: bool) -> RingLine {
    match ring {
        _ if !has_phone => RingLine::Hidden,
        Ring::Ringing => RingLine::Ringing,
        Ring::Rest if can_ring => RingLine::CanRing,
        _ => RingLine::Dimmed,
    }
}

/// What the tray says while no phone is connected. `left` is the one that disconnected this
/// computer. With no window open, this is the only place that says so.
fn without_phone(left: Option<&str>) -> String {
    left.map_or("No phone yet".into(), |name| format!("{name} disconnected"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn asks_twice_before_stopping_what_moves() {
        use Asks::{Big, Bubble, Sending};
        // As always with the big window, whether something moves or not.
        for is_moving in [true, false] {
            assert_eq!(where_to_ask(Some(Big), &[Big], is_moving), Some(Big));
            let both = [Big, Sending];
            assert_eq!(where_to_ask(Some(Sending), &both, is_moving), Some(Sending));
        }
        // Only a small window, with a file on its way or with nothing left to do.
        assert_eq!(where_to_ask(Some(Sending), &[Sending], true), Some(Sending));
        assert_eq!(where_to_ask(Some(Sending), &[Sending], false), None);
        // The bubble doesn't take the keyboard, so nothing may be in front.
        assert_eq!(where_to_ask(None, &[Bubble], true), Some(Bubble));
        assert_eq!(where_to_ask(None, &[], true), Some(Big));
        assert_eq!(where_to_ask(None, &[], false), None);
    }

    #[test]
    fn settings_open_without_a_phone_and_nothing_else_does() {
        let open =
            |has_phone, is_asking| IN_MENU.map(|screen| can_open(screen, has_phone, is_asking));
        assert_eq!(IN_MENU[0], Screen::Settings);
        assert_eq!(open(false, false), [true, false, false, false, false]);
        assert_eq!(open(true, false), [true; 5]);
        // "Disconnect?" is on the screen, or the number to compare.
        assert_eq!(open(true, true), [false; 5]);
        assert_eq!(open(false, true), [false; 5]);
    }

    #[test]
    fn the_tray_says_who_controls_this_computer() {
        use Whereabouts::{Away, Here};
        let says = |whereabouts, is_controlled| {
            let about = "Zoë’s phone is away".to_owned();
            status("Zoë’s phone", whereabouts, is_controlled, false, about)
        };
        assert_eq!(says(Here, false), "Zoë’s phone is here");
        assert_eq!(says(Away, false), "Zoë’s phone is away");
        assert_eq!(says(Here, true), "Zoë’s phone is controlling this computer");
        // While it rings, that's what there is to say, unless it's in control.
        let rings = |is_controlled| status("Zoë’s phone", Here, is_controlled, true, String::new());
        assert_eq!(rings(false), "Zoë’s phone is ringing");
        assert_eq!(rings(true), "Zoë’s phone is controlling this computer");
    }

    #[test]
    fn says_in_a_terminal_where_it_is() {
        assert_eq!(
            in_a_terminal(true, Some("Zoë’s phone")),
            [
                "SyncBridge is running without a window.",
                "Looking for Zoë’s phone on this network.",
                "Its icon is beside the clock. Quit from there, or with Ctrl+C here.",
            ]
        );
        // Without a phone there's none to look for.
        assert_eq!(in_a_terminal(true, None).len(), 2);
        // Where there's no tray, the window opens, and the terminal says why.
        for phone in [Some("Zoë’s phone"), None] {
            assert_eq!(
                in_a_terminal(false, phone),
                [
                    "This desktop has no place for SyncBridge’s icon,",
                    "so its window is open instead.",
                ]
            );
        }
    }

    #[test]
    fn the_hint_from_the_icon_is_said_once() {
        assert!(says_hint(false, false));
        assert!(!says_hint(true, false));
        // With the panel open, where SyncBridge is can be seen already.
        assert!(!says_hint(false, true));
    }

    #[test]
    fn the_menu_keeps_its_line_about_ringing_in_its_place() {
        use crate::screens::Why;

        assert_eq!(ring_line(true, Ring::Rest, true), RingLine::CanRing);
        // Away, or a phone that can't ring at all.
        assert_eq!(ring_line(true, Ring::Rest, false), RingLine::Dimmed);
        // It was just asked, or just said that it can't.
        assert_eq!(ring_line(true, Ring::Starting, false), RingLine::Dimmed);
        let cannot = Ring::Cannot(Why::NotNow);
        assert_eq!(ring_line(true, cannot, false), RingLine::Dimmed);
        // "Stop ringing" takes its place.
        assert_eq!(ring_line(true, Ring::Ringing, false), RingLine::Ringing);
        // Without a phone there's nothing to ring.
        for ring in [Ring::Rest, Ring::Ringing] {
            assert_eq!(ring_line(false, ring, true), RingLine::Hidden);
        }
    }

    #[test]
    fn the_tray_says_that_the_phone_disconnected() {
        assert_eq!(
            without_phone(Some("Zoë’s phone")),
            "Zoë’s phone disconnected"
        );
        assert_eq!(without_phone(None), "No phone yet");
    }

    #[test]
    fn the_panel_opens_where_the_system_says_the_icon_is() {
        let under = IconPlace {
            screen: 1,
            middle: 1217.,
            bottom: 33.,
        };
        let above = TrayPlace {
            screen: 0x7000,
            icon: [1800, 1040, 1824, 1064],
            whole: [0, 0, 1920, 1080],
            free: [0, 0, 1920, 1032],
        };
        // A Mac says where its icon hangs, and Windows where its icon sits.
        assert_eq!(panel_place(Some(under), None), PanelPlace::Under(under));
        assert_eq!(panel_place(None, Some(above)), PanelPlace::Above(above));
        // Linux never says, and Windows doesn't for an icon that it keeps behind the arrow.
        assert_eq!(panel_place(None, None), PanelPlace::Window);
    }

    #[test]
    fn the_window_only_opens_when_there_is_something_to_ask() {
        // The question is on the screen already, or the file is.
        for (has_icon, is_asking) in [(true, true), (true, false), (false, true), (false, false)] {
            assert_eq!(where_it_shows(true, has_icon, is_asking), None);
        }
        // The bubble asks, and also shows what's taken without asking.
        assert_eq!(where_it_shows(false, true, true), Some(Shows::InBubble));
        assert_eq!(where_it_shows(false, true, false), Some(Shows::InBubble));
        // Without an icon there's no bubble.
        assert_eq!(where_it_shows(false, false, true), Some(Shows::InWindow));
        assert_eq!(where_it_shows(false, false, false), None);
    }

    #[test]
    fn a_closed_panel_stays_closed_with_a_question_in_it() {
        // Under the icon the bubble takes the question over.
        assert_eq!(after_panel_closed(false, true, true), Some(Shows::InBubble));
        // Where there's no bubble, as on Linux, nothing opens by itself: the panel would be
        // back the moment it was closed.
        assert_eq!(after_panel_closed(false, false, true), None);
        // The Files screen is in front and has the question, or there's none.
        for has_icon in [true, false] {
            assert_eq!(after_panel_closed(true, has_icon, true), None);
            assert_eq!(after_panel_closed(false, has_icon, false), None);
        }
    }
}
