mod app;
mod assets;
mod background;
#[cfg(debug_assertions)]
mod pretend;
mod screens;
mod sidebar;
mod theme;
mod tray;
mod ui;

use assets::Assets;

fn main() {
    let app = gpui_platform::application().with_assets(Assets);
    // Clicking the Dock icon.
    app.on_reopen(background::open_window);
    app.run(|cx| {
        background::start(cx);
        background::open_window(cx);
    });
}
