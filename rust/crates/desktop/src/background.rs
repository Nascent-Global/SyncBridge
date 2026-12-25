//! Keeps SyncBridge running when its window is closed, and brings the window back. It also
//! decides where things show up when they come from outside: a file from the phone, and files
//! handed over by the Finder.

use std::path::PathBuf;

use gpui::{
    ActivationPolicy, App, Bounds, Entity, Global, KeyBinding, Menu, MenuItem, QuitMode,
    TitlebarOptions, WindowBounds, WindowDecorations, WindowOptions, actions, point, prelude::*,
    px, size,
};

use crate::app::{PhoneStatus, SyncBridge};
use crate::outside::{Arrivals, Handed, Service};
use crate::screens::{FileOffered, Screen};
use crate::small::{Bubble, Sending};
use crate::tray::{Choice, Tray};

actions!(
    syncbridge,
    [
        /// Quits when pressed twice, so a slip of the finger doesn't.
        Quit,
        QuitNow,
        CloseWindow,
    ]
);

/// Lives as long as the app, unlike its windows.
struct Running {
    app: Entity<SyncBridge>,
    /// `None` where there's no icon to bring the window back with.
    tray: Option<Tray>,
    /// The small windows. Like the app, they're there whether they're open or not.
    bubble: Entity<Bubble>,
    sending: Entity<Sending>,
    /// "Send to phone" in the Finder's right-click menu. `None` where there's no such thing.
    _service: Option<Service>,
}

impl Global for Running {}

/// Starts everything, and opens the window. Two things keep the window closed: files that are
/// handed over along with starting the app, which get a small window of their own, and the
/// computer starting the app by itself (`quietly`), when nobody asked to see it.
pub fn start(cx: &mut App, handed: Handed, mut arrivals: Arrivals, quietly: bool) {
    let app = cx.new(SyncBridge::new);
    let files = app.read(cx).files.clone();
    let bubble = cx.new(|cx| Bubble::new(files.clone(), cx));
    let sending = cx.new(|cx| Sending::new(files.clone(), cx));
    cx.subscribe(&files, |_, _: &FileOffered, cx| file_offered(cx))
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
    let has_icon = tray.is_some();
    set_can_hide(has_icon, cx);
    cx.spawn(async move |cx| {
        while let Ok(choice) = picked.recv().await {
            cx.update(|cx| match choice {
                Choice::Open => open_window(cx),
                Choice::Quit => cx.quit(),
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
        tray,
        bubble,
        sending,
        _service: Service::start(handed),
    });
    update_tray(cx);
    cx.subscribe(
        &cx.global::<Running>().app.clone(),
        |_, _: &PhoneStatus, cx| update_tray(cx),
    )
    .detach();

    set_shortcuts(cx);
    cx.on_window_closed(|cx, closed| {
        let running = cx.global::<Running>();
        let (app, bubble, sending) = (
            running.app.clone(),
            running.bubble.clone(),
            running.sending.clone(),
        );
        // Each of them knows whether it was theirs.
        app.update(cx, |app, cx| app.window_closed(closed, cx));
        bubble.update(cx, |bubble, _| bubble.window_closed(closed));
        sending.update(cx, |sending, _| sending.window_closed(closed));
        if !is_window_open(cx) {
            show_in_dock(false, cx);
        }
    })
    .detach();

    // Files from the Finder's right-click menu arrive a moment after the app has started.
    let are_files_coming = came_with_files || Service::started_the_app();
    for paths in came_along.drain(..) {
        send(paths, cx);
    }
    // Without an icon, the window is the only way to reach the app.
    if !(are_files_coming || quietly && has_icon) {
        open_window(cx);
    } else {
        show_in_dock(false, cx);
    }
}

/// SyncBridge is in the Dock while its big window is open, and only in the menu bar once that's
/// closed. Without an icon in the menu bar it stays in the Dock, or there'd be no way back to it.
/// Only a Mac has a Dock.
fn show_in_dock(show: bool, cx: &mut App) {
    let has_icon = cx.global::<Running>().tray.is_some();
    cx.set_activation_policy(if show || !has_icon {
        ActivationPolicy::Regular
    } else {
        ActivationPolicy::Accessory
    });
}

/// The phone wants to send something. If the window is in front and showing files, the question
/// is already there to see. Otherwise it goes in a bubble under the icon, and the window stays
/// as it is.
fn file_offered(cx: &mut App) {
    let running = cx.global::<Running>();
    let (app, bubble) = (running.app.clone(), running.bubble.clone());
    let icon = running.tray.as_ref().and_then(Tray::icon_place);

    let window = app.read(cx).window();
    let is_in_front = window.is_some_and(|window| {
        let is_in_front = window.update(cx, |_, window, _| window.is_window_active());
        is_in_front.unwrap_or(false)
    });
    if is_in_front && app.read(cx).screen == Screen::Files {
        return;
    }
    // Taken without asking, there's no question that needs somewhere to be asked.
    let is_asking = app.read(cx).files.read(cx).offer().is_some();
    match icon {
        Some(icon) => bubble.update(cx, |bubble, cx| bubble.show(icon, cx)),
        None if is_asking => ask_in_window(cx),
        None => {}
    }
}

/// Asks about the phone's file in the big window, where there's no bubble to ask in: on Linux,
/// and when macOS isn't showing the icon.
pub fn ask_in_window(cx: &mut App) {
    let app = cx.global::<Running>().app.clone();
    app.update(cx, |app, cx| app.open(Screen::Files, cx));
    // The app may be running without a window, and the phone is waiting for an answer.
    if !is_window_open(cx) {
        open_window(cx);
    }
}

/// Sends what was handed in from outside, and shows it in a small window. The big one stays as
/// it is.
fn send(paths: Vec<PathBuf>, cx: &mut App) {
    let sending = cx.global::<Running>().sending.clone();
    sending.update(cx, |sending, cx| sending.send(paths, cx));
}

/// Whether the big window is open. The small ones don't count.
fn is_window_open(cx: &App) -> bool {
    cx.global::<Running>().app.read(cx).window().is_some()
}

/// Without an icon, closing the window quits the app on Linux, so that it never runs where nobody
/// can find it. On a Mac there's always the Dock.
fn set_can_hide(can_hide: bool, cx: &mut App) {
    cx.set_quit_mode(if can_hide {
        QuitMode::Explicit
    } else {
        QuitMode::Default
    });
}

fn set_shortcuts(cx: &mut App) {
    let keys = if cfg!(target_os = "macos") {
        ["cmd-q", "cmd-w"]
    } else {
        ["ctrl-q", "ctrl-w"]
    };
    cx.bind_keys([
        KeyBinding::new(keys[0], Quit, None),
        KeyBinding::new(keys[1], CloseWindow, None),
    ]);

    cx.on_action(|_: &Quit, cx| {
        if !is_window_open(cx) {
            // Nowhere to ask for a second press.
            return cx.quit();
        }
        let app = cx.global::<Running>().app.clone();
        app.update(cx, |app, cx| app.press_quit(cx));
    });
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

    // Choosing it from the menu is no accident, so that quits right away.
    cx.set_menus([
        Menu::new("SyncBridge").items([MenuItem::action("Quit SyncBridge", QuitNow)]),
        Menu::new("Window").items([MenuItem::action("Close Window", CloseWindow)]),
    ]);
}

/// Opens the window, or brings it forward if it's already open.
pub fn open_window(cx: &mut App) {
    // First, so that it comes to the front as an app that has a Dock icon and menus.
    show_in_dock(true, cx);
    cx.activate(true);
    let app = cx.global::<Running>().app.clone();
    if let Some(window) = app.read(cx).window() {
        let _ = window.update(cx, |_, window, _| window.activate_window());
        return;
    }

    let bounds = Bounds::centered(None, size(px(900.), px(680.)), cx);
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        window_min_size: Some(size(px(760.), px(640.))),
        titlebar: Some(TitlebarOptions {
            title: Some("SyncBridge".into()),
            appears_transparent: cfg!(target_os = "macos"),
            traffic_light_position: Some(point(px(10.), px(12.))),
        }),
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
    cx.spawn(async move |_| window.await.expect("failed to open window"))
        .detach();
}

fn update_tray(cx: &mut App) {
    let running = cx.global::<Running>();
    if let Some(tray) = &running.tray {
        let app = running.app.read(cx);
        tray.set_status(&match &app.phone {
            Some(phone) if app.is_away => format!("{} is away", phone.name),
            Some(phone) => format!("Connected to {}", phone.name),
            None => "No phone yet".into(),
        });
    }
}
