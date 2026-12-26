//! The choices about how SyncBridge lives on this computer and with the phone, in groups.
//!
//! Most of them belong to another screen, which also keeps them: the clipboard switch to
//! Clipboard, the alerts switch to Alerts, taking files without asking to Files.
//! They're gathered here so there's one place to look. "Open when the computer starts" isn't
//! kept anywhere: the system's own entry for it is what counts (`startup.rs`). The Dock isn't a
//! choice: the icon is there while the window is open.

use gpui::{
    Context, Div, Entity, EventEmitter, FocusHandle, SharedString, Window, div, prelude::*, px,
};
use syncbridge_core::{folders, user};

use super::problem::{self, During};
use super::{ClipboardScreen, FilesScreen, NotificationsScreen, notifications, pane_header};
use crate::permissions::Permission;
use crate::remote;
use crate::startup;
use crate::theme::{self, Theme};
use crate::ui::{Follows, button, focus_of, switch_in, switch_out_of_reach};

/// The switch for the remote, and what it means.
const CONTROL: &str = "Let this phone control it";
const CONTROL_MEANS: &str =
    "It moves the pointer, clicks, scrolls, and turns slides. It can’t type";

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
    list: Follows,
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
            list: Follows::default(),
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
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = theme::of(window);
        let at_start = self.at_start;
        let at_start_title = if cfg!(target_os = "macos") {
            "Open when the Mac starts"
        } else {
            "Open when the computer starts"
        };
        let syncs = self.clipboard.read(cx).is_syncing();
        let shows = self.notifications.read(cx).shows();
        let takes = self.files.read(cx).takes_without_asking();
        let controls = self.files.read(cx).lets_phone_control();
        let lacks_permission = self.files.read(cx).lacks_permission();
        let phone = self.files.read(cx).phone_name();
        let folder = folders::received().ok();
        let version = concat!("SyncBridge ", env!("CARGO_PKG_VERSION"));

        // Each row knows whether the keyboard is in it. Where it is in the list counts the names
        // of the groups too.
        let saved = 8 + usize::from(lacks_permission);
        let mut focused = None;
        let mut row_focus = |id: &'static str, place: usize| {
            let focus = focus_of(id, window, cx);
            if focus.contains_focused(window, cx) {
                focused = Some(place);
            }
            focus
        };
        let at_start_focus = row_focus("row: at start", 1);
        let sync_focus = row_focus("row: sync", 3);
        let shows_focus = row_focus("row: alerts", 4);
        let takes_focus = row_focus("row: take", 5);
        let controls_focus = row_focus("row: control", 6);
        let permission_focus = row_focus("row: permission", 7);
        let saved_focus = row_focus("row: saved", saved);
        let about_focus = row_focus("row: about", saved + 1 + usize::from(folder.is_some()));
        self.list.keep_in_sight(focused, window);
        let choice = |title, detail: SharedString, on, focus: &FocusHandle| {
            switch_in(
                theme,
                line(theme, title, Some(detail)),
                title,
                on,
                focus,
                window,
            )
        };

        let control = if cfg!(target_os = "macos") {
            choice(CONTROL, CONTROL_MEANS.into(), controls, &controls_focus).on_click(cx.listener(
                move |this, _, _, cx| {
                    this.files
                        .update(cx, |files, cx| files.let_phone_control(!controls, cx));
                },
            ))
        } else {
            let row = line(theme, CONTROL, Some(remote::NOT_HERE.into()));
            switch_out_of_reach(theme, row, CONTROL)
        };
        let permission =
            lacks_permission.then(|| permission_line(theme).track_focus(&permission_focus));

        div()
            .size_full()
            .flex()
            .flex_col()
            .child(pane_header(theme, "Settings"))
            .child(
                div()
                    .id("choices")
                    .track_scroll(&self.list.scroll)
                    .flex_1()
                    .min_h_0()
                    .max_w(px(600.))
                    .px(px(24.))
                    .pb(px(16.))
                    .overflow_y_scroll()
                    .child(group(theme, "This computer"))
                    .child(
                        choice(
                            at_start_title,
                            "So your phone finds it without you".into(),
                            at_start,
                            &at_start_focus,
                        )
                        .on_click(
                            cx.listener(move |this, _, _, cx| this.open_at_start(!at_start, cx)),
                        ),
                    )
                    .child(group(theme, format!("With {phone}")))
                    .child(
                        choice(
                            "Sync the clipboard",
                            "What you copy here goes to the phone, and back".into(),
                            syncs,
                            &sync_focus,
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.clipboard
                                .update(cx, |clipboard, cx| clipboard.sync(!syncs, cx));
                        })),
                    )
                    .child(
                        choice(
                            notifications::SWITCH,
                            "The phone’s notifications, as if they were this computer’s".into(),
                            shows,
                            &shows_focus,
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.notifications
                                .update(cx, |notifications, cx| notifications.show(!shows, cx));
                        })),
                    )
                    .child(
                        choice(
                            "Take files without asking",
                            format!("Only from {phone}").into(),
                            takes,
                            &takes_focus,
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.files
                                .update(cx, |files, cx| files.take_without_asking(!takes, cx));
                        })),
                    )
                    .child(control)
                    .children(permission)
                    .child(group(theme, "Files"))
                    .children(folder.map(|folder| {
                        line(theme, format!("Saved in {}", short(&folder)), None)
                            .track_focus(&saved_focus)
                            .child(button(theme, "Show").on_click(cx.listener(
                                move |_, _, _, cx| {
                                    // It's only made when the first file arrives.
                                    let _ = std::fs::create_dir_all(&folder);
                                    cx.reveal_path(&folder);
                                },
                            )))
                    }))
                    .child(group(theme, "About"))
                    .child(
                        line(
                            theme,
                            version,
                            Some(format!("This computer shows as {}", self.computer).into()),
                        )
                        .track_focus(&about_focus)
                        .child(
                            button(theme, "Disconnect")
                                .bg(theme.pane)
                                .border_1()
                                .border_color(theme.line)
                                .text_color(theme.danger)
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

/// Under the switch while macOS doesn't allow it. It goes away by itself once it does.
fn permission_line(theme: &Theme) -> Div {
    div()
        .min_h(px(52.))
        .py(px(8.))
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
                .text_size(px(12.))
                .text_color(theme.muted)
                .child("macOS has to allow this, under Privacy & Security, Accessibility"),
        )
        .child(
            button(theme, "Open settings")
                .on_click(|_, _, cx| Permission::Accessibility.open_settings(cx)),
        )
}

/// The last two parts of where files are saved, like "Downloads/SyncBridge".
pub fn short(folder: &std::path::Path) -> String {
    let mut parts: Vec<_> = folder.iter().rev().take(2).collect();
    parts.reverse();
    let parts: Vec<_> = parts.iter().map(|part| part.to_string_lossy()).collect();
    parts.join("/")
}

/// The name of a group of choices, above them.
fn group(theme: &Theme, name: impl Into<SharedString>) -> Div {
    div()
        .mt(px(16.))
        .mb(px(2.))
        .text_size(px(12.))
        .text_color(theme.muted)
        .child(name.into())
}

/// One row: what it is and maybe a line about it. What it ends in is added as a child.
fn line(theme: &Theme, title: impl Into<SharedString>, detail: Option<SharedString>) -> Div {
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
