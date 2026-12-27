//! The choices about how SyncBridge lives on this computer and with the phone, in groups.
//!
//! Most of them belong to another screen, which also keeps them: the clipboard switch to
//! Clipboard, the alerts switch to Alerts, taking files without asking to Files.
//! They're gathered here so there's one place to look. "Start with this computer" isn't
//! kept anywhere: the system's own entry for it is what counts (`startup.rs`). The Dock isn't a
//! choice: the icon is there while the window is open.
//!
//! "Check for updates" is under "About". What it asks and how is in `updates.rs`. It asks when
//! its button is pressed and at no other time, and what it found stays until Settings is left.
//!
//! "How it looks" has the two looks to choose from, and under Material its four sets of colours.
//! Both are this computer's, whichever phone is connected, and a choice shows at once in every
//! window (`theme.rs`). Classic has no colours to choose, so the line for them isn't there.
//!
//! Without a phone, what's about the phone isn't here: its choices, and "Disconnect". The rest is
//! about this computer, and can be reached before anyone connects a phone (`app.rs`).

mod abilities;

use gpui::{
    AnyElement, Context, Entity, EventEmitter, FocusHandle, SharedString, Task, Window, div,
    prelude::*, px,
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
use crate::theme::{self, Colour, Look, Theme};
use crate::ui::{
    Follows, button, choices, colour_choice, danger_button, fit, focus_of, group, line, list,
    switch_in, way_to,
};
use crate::updates::{self, Check, Press, Version};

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
    /// How "Check for updates" stands. Nothing of it is remembered.
    check: Check,
    /// Waits for GitHub's answer. It's kept until the next check takes its place.
    checking: Option<Task<()>>,
    /// The line itself and the button it ends in. The button isn't always there, and then the
    /// keyboard waits on the line, so that Tab goes on from where it was.
    updates_line: FocusHandle,
    updates_button: FocusHandle,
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
            check: Check::Before,
            checking: None,
            updates_line: cx.focus_handle(),
            updates_button: cx.focus_handle().tab_index(0).tab_stop(true),
        }
    }

    /// Someone opened this screen, so it starts at the beginning. What a check for updates found
    /// was for the last visit. One that's still asking goes on, so there's never a second.
    pub fn opened(&mut self, cx: &mut Context<Self>) {
        self.check = std::mem::replace(&mut self.check, Check::Before).when_opened();
        self.turn_to(Page::Choices, cx);
    }

    /// The button of "Check for updates" was pressed.
    fn press_for_updates(&mut self, press: Press, window: &mut Window, cx: &mut Context<Self>) {
        match (press, &self.check) {
            (Press::Open, Check::Out(release)) => cx.open_url(&release.page),
            (Press::Open, _) => {}
            (Press::Check | Press::Again, _) => self.check_for_updates(window, cx),
        }
    }

    /// Asks GitHub for the newest release, away from the screen. This is the only way it's
    /// ever asked.
    fn check_for_updates(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // Its button is gone while it asks. This is for a press that was already on its way.
        if !self.check.can_ask() {
            return;
        }
        self.check = Check::Asking;
        // The button leaves, and the keyboard was on it.
        if self.updates_button.is_focused(window) {
            window.focus(&self.updates_line, cx);
        }
        let asking = cx.background_executor().spawn(async { updates::ask() });
        self.checking = Some(cx.spawn(async move |this, cx| {
            let asked = asking.await;
            let _ = this.update(cx, |this, cx| {
                this.check = Check::after(asked, Version::THIS);
                cx.notify();
            });
        }));
        cx.notify();
    }

    /// The line for it under "About": how it stands in words, and a button when there's
    /// something to press.
    fn updates_line(
        &self,
        theme: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let says = updates::says(&self.check, !cfg!(windows));
        // The answer came while the keyboard waited on the line, and brought a button.
        if says.press.is_some() && self.updates_line.is_focused(window) {
            window.focus(&self.updates_button, cx);
        }
        let spoken = says.spoken();
        let button = says.press.zip(spoken).map(|(press, spoken)| {
            button(theme, press.name())
                .aria_label(spoken)
                .track_focus(&self.updates_button)
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.press_for_updates(press, window, cx);
                }))
        });
        fit(line(theme, says.title, says.detail.map(Into::into)))
            .track_focus(&self.updates_line)
            .children(button)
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
        let sentence = permissions::AT_START_MEANS;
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

        looks(theme, &mut lines, window, cx);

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
        let updates = self.updates_line(theme, window, cx);
        lines.add_with(updates, &self.updates_line, window, cx);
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

/// How wide the choices of "How it looks" are in Material, where they fill their place.
const CHOICES: f32 = 340.;

/// "How it looks": the look, and under Material the colours it's in.
fn looks(theme: &Theme, lines: &mut Lines, window: &mut Window, cx: &mut gpui::App) {
    lines.add(fit(group(theme, "How it looks")));
    let (look, colour) = theme::chosen();
    // In Material each has the same room at the end of its line. In Classic it's as wide as its
    // words, like the buttons there.
    let place = |choice: gpui::Stateful<gpui::Div>| {
        if theme.is_material() {
            div().w(px(CHOICES)).child(choice)
        } else {
            div().flex_none().child(choice)
        }
    };

    let focus = focus_of("the look", window, cx);
    let names = Look::ALL.map(Look::name);
    let choice = choices(
        theme,
        "Theme",
        &names,
        look as usize,
        theme.pane,
        |place, _, cx| theme::choose_look(Look::ALL[*place], cx),
    );
    let row = fit(line(theme, "Theme", None))
        .track_focus(&focus)
        .child(place(choice));
    lines.add_with(row, &focus, window, cx);

    if let Some(roles) = theme.material {
        let focus = focus_of("the colours", window, cx);
        let choice = colour_choice(theme, roles, colour, |place, _, cx| {
            theme::choose_colour(Colour::ALL[*place], cx);
        });
        let row = fit(line(theme, "Colour", None))
            .track_focus(&focus)
            .child(place(choice));
        lines.add_with(row, &focus, window, cx);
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
