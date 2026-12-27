//! The choices about how SyncBridge lives on this computer and with the phone, in groups.
//!
//! Most of them belong to another screen, which also keeps them: the clipboard switch to
//! Clipboard, the alerts switch to Alerts, taking files without asking to Files.
//! They're gathered here so there's one place to look. "Open when the computer starts" isn't
//! kept anywhere: the system's own entry for it is what counts (`startup.rs`). The Dock isn't a
//! choice: the icon is there while the window is open.
//!
//! Without a phone, what's about the phone isn't here: its choices, and "Disconnect". The rest is
//! about this computer, and can be reached before anyone connects a phone (`app.rs`).

mod abilities;

use gpui::{
    AnyElement, Context, Entity, EventEmitter, FocusHandle, SharedString, Window, div, prelude::*,
    px,
};
use syncbridge_core::{folders, user};

use super::permissions::Says;
use super::remote::{control_line, permission_line};
use super::{
    ClipboardScreen, FilesScreen, NotificationsScreen, Screen, notifications, page_header,
    pane_header, permissions, show_file,
};
use crate::background;
use crate::permissions::Known;
use crate::theme::{self, Theme};
use crate::ui::{
    Follows, button, danger_button, fit, focus_of, group, line, list, switch_in, way_to,
};

/// Someone wants to disconnect the phone. The app asks whether they're sure.
pub struct AskToDisconnect;

/// Someone wants to see another screen.
pub struct GoTo(pub Screen);

/// Settings, or one of the pages it leads to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Page {
    Choices,
    Permissions,
    Abilities,
}

pub struct SettingsScreen {
    clipboard: Entity<ClipboardScreen>,
    notifications: Entity<NotificationsScreen>,
    files: Entity<FilesScreen>,
    known: Entity<Known>,
    page: Page,
    /// What this computer is called. The system has to be asked for it, so that's done once.
    computer: String,
    list: Follows,
}

impl EventEmitter<AskToDisconnect> for SettingsScreen {}
impl EventEmitter<GoTo> for SettingsScreen {}

/// The lines of a page from the top, and which of them the keyboard is in.
#[derive(Default)]
struct Lines {
    all: Vec<AnyElement>,
    focused: Option<usize>,
}

impl Lines {
    fn add(&mut self, line: impl IntoElement) {
        self.all.push(line.into_any_element());
    }

    /// One that can be reached with the keyboard.
    fn add_with(
        &mut self,
        line: impl IntoElement,
        focus: &FocusHandle,
        window: &Window,
        cx: &gpui::App,
    ) {
        if focus.contains_focused(window, cx) {
            self.focused = Some(self.all.len());
        }
        self.add(line);
    }
}

impl SettingsScreen {
    pub fn new(
        clipboard: Entity<ClipboardScreen>,
        notifications: Entity<NotificationsScreen>,
        files: Entity<FilesScreen>,
        known: Entity<Known>,
        cx: &mut Context<Self>,
    ) -> Self {
        // Their switches can also be flipped on their own screens.
        cx.observe(&clipboard, |_, _, cx| cx.notify()).detach();
        cx.observe(&notifications, |_, _, cx| cx.notify()).detach();
        cx.observe(&files, |_, _, cx| cx.notify()).detach();
        cx.observe(&known, |_, _, cx| cx.notify()).detach();
        Self {
            clipboard,
            notifications,
            files,
            known,
            page: Page::Choices,
            computer: user::computer_name(),
            list: Follows::default(),
        }
    }

    /// Someone opened this screen, so it starts at the beginning.
    pub fn opened(&mut self, cx: &mut Context<Self>) {
        self.turn_to(Page::Choices, cx);
    }

    fn turn_to(&mut self, page: Page, cx: &mut Context<Self>) {
        if self.page != page {
            self.page = page;
            // At its top, and not where the other one was.
            self.list = Follows::default();
        }
        cx.notify();
    }

    fn choices(&self, theme: &Theme, window: &mut Window, cx: &mut Context<Self>) -> Lines {
        let has_phone = self.files.read(cx).has_phone();
        let mut lines = Lines::default();

        lines.add(fit(group(theme, "This computer")));
        let sentence = "So your phone finds it without you";
        for (row, focus) in
            permissions::at_start(theme, &self.known, sentence, theme.pane, window, cx)
        {
            lines.add_with(row, &focus, window, cx);
        }
        // Nothing has to be allowed on Linux.
        if permissions::has_page() {
            let focus = focus_of("to permissions", window, cx);
            let count = permissions::how_many(self.known.read(cx));
            let way = way_to(theme, "permissions", "Permissions", count.map(Into::into))
                .on_click(cx.listener(|this, _, _, cx| this.turn_to(Page::Permissions, cx)));
            lines.add_with(
                fit(div()).track_focus(&focus).child(way),
                &focus,
                window,
                cx,
            );
        }

        if has_phone {
            self.with_phone(theme, &mut lines, window, cx);
        }
        if let Ok(folder) = folders::received() {
            lines.add(fit(group(theme, "Files")));
            let focus = focus_of("where files are", window, cx);
            let row = fit(line(theme, format!("Saved in {}", short(&folder)), None))
                .track_focus(&focus)
                .child(
                    button(theme, "Show").on_click(cx.listener(move |_, _, _, cx| {
                        // It's only made when the first file arrives.
                        let _ = std::fs::create_dir_all(&folder);
                        show_file(Some(&folder), cx);
                    })),
                );
            lines.add_with(row, &focus, window, cx);
        }

        lines.add(fit(group(theme, "About")));
        let version = concat!("SyncBridge ", env!("CARGO_PKG_VERSION"));
        let shows_as = format!("This computer shows as {}", self.computer);
        lines.add(fit(line(theme, version, Some(shows_as.into()))));
        let focus = focus_of("to abilities", window, cx);
        let way = way_to(theme, "abilities", "What you can do", None)
            .on_click(cx.listener(|this, _, _, cx| this.turn_to(Page::Abilities, cx)));
        lines.add_with(
            fit(div()).track_focus(&focus).child(way),
            &focus,
            window,
            cx,
        );

        if has_phone {
            let focus = focus_of("disconnecting", window, cx);
            let disconnect = danger_button(theme, "Disconnect")
                .on_click(cx.listener(|_, _, _, cx| cx.emit(AskToDisconnect)));
            let row = fit(div()).mt(px(16.)).flex().child(disconnect);
            lines.add_with(row.track_focus(&focus), &focus, window, cx);
        }
        lines
    }

    /// The choices that are about the phone.
    fn with_phone(
        &self,
        theme: &Theme,
        lines: &mut Lines,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        type Set = fn(&mut SettingsScreen, bool, &mut Context<SettingsScreen>);
        let phone = self.files.read(cx).phone_name();
        lines.add(fit(group(theme, format!("With {phone}"))));
        let choice = |title: &'static str,
                      detail: SharedString,
                      on,
                      set: Set,
                      window: &mut Window,
                      cx: &mut Context<Self>| {
            let focus = focus_of(title, window, cx);
            let row = fit(line(theme, title, Some(detail)));
            let set = cx.listener(move |this, on: &bool, _, cx| set(this, *on, cx));
            (switch_in(theme, row, title, on, &focus, window, set), focus)
        };
        let syncs = self.clipboard.read(cx).is_syncing();
        let means = "What you copy here goes to the phone, and back".into();
        let set: Set = |this, on, cx| {
            this.clipboard
                .update(cx, |clipboard, cx| clipboard.sync(on, cx));
        };
        let (row, focus) = choice("Sync the clipboard", means, syncs, set, window, cx);
        lines.add_with(row, &focus, window, cx);

        let shows = self.notifications.read(cx).shows();
        let means = "The phone’s notifications, as if they were this computer’s".into();
        let set: Set = |this, on, cx| {
            this.notifications
                .update(cx, |notifications, cx| notifications.show(on, cx));
        };
        let (row, focus) = choice(notifications::SWITCH, means, shows, set, window, cx);
        lines.add_with(row, &focus, window, cx);

        let (row, focus) = control_line(theme, &self.files, true, window, cx);
        lines.add_with(row, &focus, window, cx);
        // Only when something is missing: Permissions says the rest.
        if let Some((says, (row, focus))) =
            permission_line(theme, &self.files, &self.known, window, cx)
            && says != Says::Allowed
        {
            lines.add_with(row, &focus, window, cx);
        }

        let takes = self.files.read(cx).takes_without_asking();
        let means = format!("Only from {phone}").into();
        let set: Set = |this, on, cx| {
            this.files
                .update(cx, |files, cx| files.take_without_asking(on, cx));
        };
        let (row, focus) = choice("Take files without asking", means, takes, set, window, cx);
        lines.add_with(row, &focus, window, cx);
    }

    fn permissions(&self, theme: &Theme, window: &mut Window, cx: &mut Context<Self>) -> Lines {
        let phone = self.files.read(cx).phone_in_text();
        let rows = permissions::lines(theme, &self.known, &phone, theme.pane, window, cx);
        let mut lines = Lines::default();
        for (row, focus) in rows {
            lines.add_with(row, &focus, window, cx);
        }
        lines
    }

    fn abilities(&self, theme: &Theme, window: &mut Window, cx: &mut Context<Self>) -> Lines {
        let mut lines = Lines::default();
        let has_phone = self.files.read(cx).has_phone();
        for ability in abilities::all(is_in_finder(), background::leaves_an_icon(cx), has_phone) {
            let Some(screen) = ability.leads_to(has_phone) else {
                lines.add(fit(line(theme, ability.name, Some(ability.how.into()))));
                continue;
            };
            let focus = focus_of(ability.name, window, cx);
            let way = way_to(theme, ability.name, ability.name, Some(ability.how.into())).on_click(
                cx.listener(move |this, _, _, cx| {
                    if screen == Screen::Settings {
                        this.turn_to(Page::Choices, cx);
                    } else {
                        cx.emit(GoTo(screen));
                    }
                }),
            );
            lines.add_with(
                fit(div()).track_focus(&focus).child(way),
                &focus,
                window,
                cx,
            );
        }
        lines
    }
}

/// Whether the Finder's menus have SyncBridge.
fn is_in_finder() -> bool {
    #[cfg(target_os = "macos")]
    return crate::permissions::is_in_bundle();
    #[cfg(not(target_os = "macos"))]
    false
}

impl Render for SettingsScreen {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = theme::of(window);
        let has_phone = self.files.read(cx).has_phone();
        let back = cx.listener(|this, _: &gpui::ClickEvent, _, cx| {
            this.turn_to(Page::Choices, cx);
        });
        const BACK: &str = "Back to Settings";
        let (header, lines) = match self.page {
            Page::Choices => (
                if has_phone {
                    pane_header(theme, "Settings")
                } else {
                    // There's no sidebar to go somewhere else with.
                    let leave = cx.listener(|_, _: &gpui::ClickEvent, _, cx| {
                        cx.emit(GoTo(Screen::Files));
                    });
                    page_header(theme, "Settings", "Back to connecting your phone", leave)
                },
                self.choices(theme, window, cx),
            ),
            Page::Permissions => (
                page_header(theme, "Permissions", BACK, back),
                self.permissions(theme, window, cx),
            ),
            Page::Abilities => (
                page_header(theme, "What you can do", BACK, back),
                self.abilities(theme, window, cx),
            ),
        };
        self.list.keep_in_sight(lines.focused, window);
        // Each page scrolls by itself.
        let id = match self.page {
            Page::Choices => "choices",
            Page::Permissions => "permissions",
            Page::Abilities => "abilities",
        };
        div().size_full().flex().flex_col().child(header).child(
            list(id)
                .track_scroll(&self.list.scroll)
                .pb(px(16.))
                .children(lines.all),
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
