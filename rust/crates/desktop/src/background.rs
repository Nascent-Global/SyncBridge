//! Keeps SyncBridge running when its window is closed, and brings the window back.

use gpui::{
    App, Bounds, Entity, Global, KeyBinding, Menu, MenuItem, QuitMode, TitlebarOptions,
    WindowBounds, WindowDecorations, WindowOptions, actions, point, prelude::*, px, size,
};

use crate::app::{PhoneStatus, SyncBridge};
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

/// Lives as long as the app, unlike its window.
struct Running {
    app: Entity<SyncBridge>,
    /// `None` where there's no icon to bring the window back with.
    tray: Option<Tray>,
}

impl Global for Running {}

pub fn start(cx: &mut App) {
    let app = cx.new(SyncBridge::new);

    let (choices, mut picked) = futures_channel::mpsc::unbounded();
    let tray = Tray::new(choices);
    set_can_hide(tray.is_some(), cx);
    cx.spawn(async move |cx| {
        while let Ok(choice) = picked.recv().await {
            cx.update(|cx| match choice {
                Choice::Open => open_window(cx),
                Choice::Quit => cx.quit(),
                Choice::IconIsBack => set_can_hide(true, cx),
                Choice::IconIsGone => {
                    set_can_hide(false, cx);
                    // Otherwise there's no way back to it.
                    if cx.windows().is_empty() {
                        open_window(cx);
                    }
                }
            });
        }
    })
    .detach();
    cx.set_global(Running { app, tray });
    update_tray(cx);
    cx.subscribe(
        &cx.global::<Running>().app.clone(),
        |_, _: &PhoneStatus, cx| update_tray(cx),
    )
    .detach();

    set_shortcuts(cx);
    cx.on_window_closed(|cx, _| {
        let app = cx.global::<Running>().app.clone();
        app.update(cx, |app, cx| app.window_closed(cx));
    })
    .detach();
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
        if cx.windows().is_empty() {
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
            for window in cx.windows() {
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
    cx.activate(true);
    if let Some(window) = cx.windows().first() {
        let _ = window.update(cx, |_, window, _| window.activate_window());
        return;
    }

    let app = cx.global::<Running>().app.clone();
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
