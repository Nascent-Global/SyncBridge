// Without this, Windows opens a black window for text beside the app.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod about;
mod alerts;
mod app;
mod assets;
mod background;
// Material's sets of colours have more roles than the app has places for. Ten of them aren't
// used anywhere: secondary, on_secondary, tertiary, on_tertiary, on_error, error_container,
// on_error_container, surface_dim, lowest and inverse_on_surface. They stay in the table,
// which a script writes whole, and this keeps the build quiet about them.
#[allow(dead_code)]
mod material;
mod outside;
mod permissions;
#[cfg(debug_assertions)]
mod pretend;
mod remote;
mod screens;
mod settings;
mod sidebar;
mod small;
mod startup;
#[cfg(test)]
mod testing;
mod theme;
mod tray;
mod ui;
mod updates;
// What's written for Windows is also built for the tests elsewhere, against something that stands
// in for Windows, so that it's compiled and tried on the computers it's written on.
#[cfg(any(windows, test))]
mod windows;

use assets::Assets;

fn main() {
    let (handed, arrivals) = outside::channel();
    // A file manager's "Open With" names the files when it starts the app.
    let named = outside::from_arguments(std::env::args_os().skip(1));
    if !named.is_empty() {
        let _ = handed.unbounded_send(named);
    }
    // The system adds this when it starts the app by itself.
    let quietly = std::env::args_os().any(|argument| argument == startup::QUIETLY);

    // Over a remote shell, or anywhere else without a desktop, nothing could be shown or asked.
    #[cfg(target_os = "linux")]
    {
        let is_named = |place: &str| std::env::var_os(place).is_some_and(|name| !name.is_empty());
        if !startup::has_desktop(is_named("WAYLAND_DISPLAY"), is_named("DISPLAY")) {
            for line in startup::NO_DESKTOP {
                eprintln!("{line}");
            }
            std::process::exit(1);
        }
    }

    let app = gpui_platform::application().with_assets(Assets);
    // Out of the Dock at first: the icon is only there while the window is open, and opening the
    // window puts it there (`background::open_window`). GPUI calls an app without one headless,
    // but on a Mac it can still open windows.
    #[cfg(target_os = "macos")]
    let app = app.with_windowing(gpui::WindowingRequest::Headless);
    // Clicking the Dock icon.
    app.on_reopen(background::open_window);
    // "Open With" in the Finder, files dropped on the Dock icon, and the Share menu.
    let opened = handed.clone();
    app.on_open_urls(move |urls| {
        let files = outside::from_urls(&urls);
        if urls.iter().any(|url| outside::is_shared(url)) {
            permissions::share_menu_works();
        }
        // When nothing that was shared may be sent, the small window says so.
        if !files.is_empty() || urls.iter().any(|url| outside::is_shared(url)) {
            let _ = opened.unbounded_send(files);
        }
    });
    app.run(move |cx| background::start(cx, handed, arrivals, quietly));
}
