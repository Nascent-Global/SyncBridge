mod app;
mod assets;
mod screens;
mod sidebar;
mod theme;
mod ui;

use gpui::{
    App, Bounds, TitlebarOptions, WindowBounds, WindowDecorations, WindowOptions, point,
    prelude::*, px, size,
};

use app::SyncBridge;
use assets::Assets;

fn main() {
    gpui_platform::application()
        .with_assets(Assets)
        .run(|cx: &mut App| {
            app::bind_keys(cx);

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

            let window = cx.open_window(options, |window, cx| {
                cx.new(|cx| SyncBridge::new(window, cx))
            });
            cx.spawn(async move |cx| {
                window.await.expect("failed to open window");
                cx.update(|cx| cx.activate(true));
            })
            .detach();
        });
}
