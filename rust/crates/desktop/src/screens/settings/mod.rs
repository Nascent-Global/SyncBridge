//! The choices about how SyncBridge lives on this computer and with the phone, in groups.
//!
//! Most of them belong to another screen, which also keeps them: the clipboard switch to
//! Clipboard, the alerts switch to Alerts, taking files without asking to Files.
//! They're gathered here so there's one place to look. "Open when the computer starts" isn't
//! kept anywhere: the system's own entry for it is what counts (`startup.rs`). The Dock isn't a
//! choice: the icon is there while the window is open.

use gpui::{
    Context, Div, Entity, EventEmitter, SharedString, Stateful, Window, div, prelude::*, px, rgb,
};
use syncbridge_core::{folders, user};

use super::problem::{self, During};
use super::{ClipboardScreen, FilesScreen, NotificationsScreen, notifications, pane_header};
use crate::ui::{button, toggle};
use crate::{startup, theme};

/// Someone wants to disconnect the phone. The app asks whether they're sure.
pub struct AskToDisconnect;

pub struct SettingsScreen {
    clipboard: Entity<ClipboardScreen>,
    notifications: Entity<NotificationsScreen>,
    files: Entity<FilesScreen>,
    /// What this computer is called. The system has to be asked for it, so that's done once.
    computer: String,
    /// Whether the system opens SyncBridge by itself, when this screen was last opened.
    at_start: bool,
    /// Why the last choice couldn't be kept, if it couldn't.
    problem: Option<String>,
}

impl EventEmitter<AskToDisconnect> for SettingsScreen {}

impl SettingsScreen {
    pub fn new(
        clipboard: Entity<ClipboardScreen>,
        notifications: Entity<NotificationsScreen>,
        files: Entity<FilesScreen>,
        cx: &mut Context<Self>,
    ) -> Self {
        // Their switches can also be flipped on their own screens.
        cx.observe(&clipboard, |_, _, cx| cx.notify()).detach();
        cx.observe(&notifications, |_, _, cx| cx.notify()).detach();
        cx.observe(&files, |_, _, cx| cx.notify()).detach();
        Self {
            clipboard,
            notifications,
            files,
            computer: user::computer_name(),
            at_start: startup::is_on(),
            problem: None,
        }
    }

    /// Someone opened this screen. The system's own entry may have changed since last time.
    pub fn opened(&mut self, cx: &mut Context<Self>) {
        self.at_start = startup::is_on();
        cx.notify();
    }

    fn open_at_start(&mut self, on: bool, cx: &mut Context<Self>) {
        let phone = self.files.read(cx).phone_name();
        let problem = startup::set(on).err();
        self.problem = problem.map(|error| problem::words(error, During::Saving, &phone));
        // Not what was asked for, but what the system will do.
        self.at_start = startup::is_on();
        cx.notify();
    }
}

impl Render for SettingsScreen {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = theme::light();
        let at_start = self.at_start;
        let at_start_title = if cfg!(target_os = "macos") {
            "Open when the Mac starts"
        } else {
            "Open when the computer starts"
        };
        let syncs = self.clipboard.read(cx).is_syncing();
        let shows = self.notifications.read(cx).shows();
        let takes = self.files.read(cx).takes_without_asking();
        let phone = self.files.read(cx).phone_name();
        let folder = folders::received().ok();
        let version = concat!("SyncBridge ", env!("CARGO_PKG_VERSION"));

        div()
            .size_full()
            .flex()
            .flex_col()
            .child(pane_header("Settings"))
            .child(
                div()
                    .id("choices")
                    .flex_1()
                    .min_h_0()
                    .max_w(px(600.))
                    .px(px(24.))
                    .pb(px(16.))
                    .overflow_y_scroll()
                    .child(group("This computer"))
                    .child(
                        choice(
                            at_start_title,
                            "So your phone finds it without you",
                            at_start,
                        )
                        .on_click(
                            cx.listener(move |this, _, _, cx| this.open_at_start(!at_start, cx)),
                        ),
                    )
                    .child(group(format!("With {phone}")))
                    .child(
                        choice(
                            "Sync the clipboard",
                            "What you copy here goes to the phone, and back",
                            syncs,
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.clipboard
                                .update(cx, |clipboard, cx| clipboard.sync(!syncs, cx));
                        })),
                    )
                    .child(
                        choice(
                            notifications::SWITCH,
                            "The phone’s notifications, as if they were this computer’s",
                            shows,
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.notifications
                                .update(cx, |notifications, cx| notifications.show(!shows, cx));
                        })),
                    )
                    .child(
                        choice(
                            "Take files without asking",
                            format!("Only from {phone}"),
                            takes,
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.files
                                .update(cx, |files, cx| files.take_without_asking(!takes, cx));
                        })),
                    )
                    .child(group("Files"))
                    .children(folder.map(|folder| {
                        line(format!("Saved in {}", short(&folder)), None).child(
                            button("Show").on_click(cx.listener(move |_, _, _, cx| {
                                // It's only made when the first file arrives.
                                let _ = std::fs::create_dir_all(&folder);
                                cx.reveal_path(&folder);
                            })),
                        )
                    }))
                    .child(group("About"))
                    .child(
                        line(
                            version,
                            Some(format!("This computer shows as {}", self.computer).into()),
                        )
                        .child(
                            button("Disconnect")
                                .bg(theme.pane)
                                .border_1()
                                .border_color(theme.line)
                                .text_color(rgb(0xB3261E))
                                .on_click(cx.listener(|_, _, _, cx| cx.emit(AskToDisconnect))),
                        ),
                    )
                    .children(self.problem.clone().map(|problem| {
                        div()
                            .mt(px(12.))
                            .text_size(px(12.))
                            .text_color(theme.muted)
                            .child(problem)
                    })),
            )
    }
}

/// The last two parts of where files are saved, like "Downloads/SyncBridge".
pub fn short(folder: &std::path::Path) -> String {
    let mut parts: Vec<_> = folder.iter().rev().take(2).collect();
    parts.reverse();
    let parts: Vec<_> = parts.iter().map(|part| part.to_string_lossy()).collect();
    parts.join("/")
}

/// The name of a group of choices, above them.
fn group(name: impl Into<SharedString>) -> Div {
    div()
        .mt(px(16.))
        .mb(px(2.))
        .text_size(px(12.))
        .text_color(theme::light().muted)
        .child(name.into())
}

/// One row: what it is and maybe a line about it. What it ends in is added as a child.
fn line(title: impl Into<SharedString>, detail: Option<SharedString>) -> Div {
    let theme = theme::light();

    div()
        .h(px(52.))
        .flex()
        .items_center()
        .gap(px(16.))
        .border_b_1()
        .border_color(theme.line)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .line_height(px(18.))
                .child(div().truncate().child(title.into()))
                .children(detail.map(|detail| {
                    div()
                        .truncate()
                        .text_size(px(12.))
                        .text_color(theme.muted)
                        .child(detail)
                })),
        )
}

/// A row that ends in a switch. Clicking anywhere on it works.
fn choice(title: &'static str, detail: impl Into<SharedString>, on: bool) -> Stateful<Div> {
    line(title, Some(detail.into()))
        .id(title)
        .cursor_pointer()
        .child(toggle(on))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortens_the_folder() {
        let folder = std::path::Path::new("/Users/zoe/Downloads/SyncBridge");
        assert_eq!(short(folder), "Downloads/SyncBridge");
        assert_eq!(short(std::path::Path::new("SyncBridge")), "SyncBridge");
    }
}
