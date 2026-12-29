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
//! The panel under the icon has Settings too, so that the window is never needed for them:
//! `in_panel` gives it the same lines, made by the same code, for its narrower place. There the
//! switches come first, the groups have no names, and "Disconnect" isn't among them: it's under
//! the phone's name there. "What you can do" leads to the panel's own parts (`GoToPart`), and
//! says what's true in the panel (`abilities.rs`).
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
    Follows, RowKind, Type, button, choices, colour_choice, compact_line, compact_way_to,
    danger_button, fit, focus_of, group, in_groups, line, line_with, list, on, switch_in, way_to,
};
use crate::updates::{self, Check, Press, Version};

/// Someone wants to disconnect the phone. The app asks whether they're sure.
pub struct AskToDisconnect;

/// Someone wants to see another screen.
pub struct GoTo(pub Screen);

/// The same, asked in the panel under the icon: there it's the panel's part of that screen.
pub struct GoToPart(pub Screen);

/// Settings, or one of the pages it leads to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Page {
    Choices,
    Permissions,
    Abilities,
}

/// Where Settings are shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Place {
    Window,
    /// The panel under the icon, which is much narrower and has no room for a sidebar.
    Panel,
}

impl Place {
    /// Whether the lines are the short ones: in the panel, in Material.
    fn is_short(self, theme: &Theme) -> bool {
        self == Place::Panel && theme.is_material()
    }

    /// The colour that the lines are on there.
    fn behind(self, theme: &Theme) -> gpui::Hsla {
        match self {
            Place::Window => theme.pane,
            Place::Panel => theme.raised,
        }
    }
}

/// What the first page is made of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Piece {
    /// "Start with this Mac".
    Start,
    /// The line that leads to Permissions.
    Permissions,
    /// "Colour", and above it "Theme" while there's more than one look to choose from.
    Looks,
    /// The four choices about the phone.
    WithPhone,
    /// Where files are saved.
    Saved,
    Version,
    Updates,
    /// The line that leads to "What you can do".
    Abilities,
    Disconnect,
}

/// The pieces of the first page from the top. The window has them in groups. The panel has what
/// someone flips day to day first, and leaves out what's elsewhere in it.
fn pieces(place: Place, has_phone: bool, has_permissions: bool) -> Vec<Piece> {
    use Piece::*;
    let all = match place {
        Place::Window => vec![
            Start,
            Permissions,
            Looks,
            WithPhone,
            Saved,
            Version,
            Updates,
            Abilities,
            Disconnect,
        ],
        Place::Panel => vec![
            Start,
            WithPhone,
            Looks,
            Permissions,
            Saved,
            Updates,
            Version,
            Abilities,
        ],
    };
    let is_there = |piece: &Piece| match piece {
        WithPhone | Disconnect => has_phone,
        // Nothing has to be allowed on Linux.
        Permissions => has_permissions,
        _ => true,
    };
    all.into_iter().filter(is_there).collect()
}

/// One page of Settings as the panel under the icon shows it.
pub struct InPanel {
    pub title: &'static str,
    /// It's a page that Settings leads to, so the way back leads to Settings.
    pub is_inside: bool,
    pub lines: Vec<AnyElement>,
    /// Which of the lines the keyboard is in.
    pub focused: Option<usize>,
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
impl EventEmitter<GoToPart> for SettingsScreen {}

/// The lines of a page from the top, and which of them the keyboard is in.
#[derive(Default)]
struct Lines {
    all: Vec<AnyElement>,
    /// What each of them is, for the groups that Material puts rows in.
    kinds: Vec<RowKind>,
    focused: Option<usize>,
    /// The lines are the short ones of Material's panel under the icon, which stand by
    /// themselves and are no rows of a group.
    are_short: bool,
}

impl Lines {
    /// A row of a group, or a short line by itself.
    fn add(&mut self, line: impl IntoElement) {
        let kind = if self.are_short {
            RowKind::Loose
        } else {
            RowKind::Row
        };
        self.add_as(kind, line);
    }

    fn add_as(&mut self, kind: RowKind, line: impl IntoElement) {
        self.all.push(line.into_any_element());
        self.kinds.push(kind);
    }

    /// The lines as the list has them: in Material, the rows in their groups.
    fn grouped(self, theme: &Theme) -> Vec<AnyElement> {
        in_groups(theme, self.all.into_iter().zip(self.kinds).collect())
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

    /// Straight to the page of permissions, for what leads there from outside Settings.
    pub fn show_permissions(&mut self, cx: &mut Context<Self>) {
        self.turn_to(Page::Permissions, cx);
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

    /// The page for the panel under the icon, which draws it in its own, narrower place.
    pub fn in_panel(
        &mut self,
        theme: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> InPanel {
        let place = Place::Panel;
        let (title, lines) = match self.page {
            Page::Choices => ("Settings", self.choices(theme, place, window, cx)),
            Page::Permissions => ("Permissions", self.permissions(theme, place, window, cx)),
            Page::Abilities => ("What you can do", self.abilities(theme, place, window, cx)),
        };
        let focused = lines.focused;
        InPanel {
            title,
            is_inside: self.page != Page::Choices,
            lines: lines.grouped(theme),
            focused,
        }
    }

    /// One page back, towards Settings itself. False if that's where it is.
    pub fn back(&mut self, cx: &mut Context<Self>) -> bool {
        let was_inside = self.page != Page::Choices;
        self.turn_to(Page::Choices, cx);
        was_inside
    }

    fn choices(
        &self,
        theme: &Theme,
        place: Place,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Lines {
        let has_phone = self.files.read(cx).has_phone();
        // Only the window has room for the names of the groups.
        let names_groups = place == Place::Window;
        let behind = place.behind(theme);
        // In Material the panel has short lines, as it was drawn: what a line is, and its
        // switch or where it leads. The sentences are in the window.
        let is_short = place.is_short(theme);
        let mut lines = Lines {
            are_short: is_short,
            ..Lines::default()
        };
        let name = |lines: &mut Lines, name: SharedString| {
            if names_groups {
                lines.add_as(RowKind::Label, fit(group(theme, name)));
            }
        };

        for piece in pieces(place, has_phone, permissions::has_page()) {
            match piece {
                Piece::Start => {
                    name(&mut lines, "This computer".into());
                    let sentence = (!is_short).then_some(permissions::AT_START_MEANS);
                    let rows =
                        permissions::at_start(theme, &self.known, sentence, behind, window, cx);
                    for (row, focus) in rows {
                        lines.add_with(row, &focus, window, cx);
                    }
                }
                Piece::Permissions => {
                    let focus = focus_of("to permissions", window, cx);
                    let count = permissions::how_many(self.known.read(cx));
                    let count = count.map(Into::into);
                    let way = if is_short {
                        compact_way_to(theme, "permissions", "Permissions", count)
                    } else {
                        way_to(theme, "permissions", "Permissions", count)
                    };
                    let way = way.on_click(
                        cx.listener(|this, _, _, cx| this.turn_to(Page::Permissions, cx)),
                    );
                    lines.add_with(
                        fit(div()).track_focus(&focus).child(way),
                        &focus,
                        window,
                        cx,
                    );
                }
                Piece::Looks => {
                    name(&mut lines, "How it looks".into());
                    looks(theme, place, &mut lines, window, cx);
                }
                Piece::WithPhone => {
                    let phone = self.files.read(cx).phone_name();
                    name(&mut lines, format!("With {phone}").into());
                    self.with_phone(theme, is_short, &mut lines, window, cx);
                }
                Piece::Saved => {
                    let Ok(folder) = folders::received() else {
                        continue;
                    };
                    name(&mut lines, "Files".into());
                    let focus = focus_of("where files are", window, cx);
                    let saved_in = format!("Saved in {}", short(&folder));
                    let show = on(behind, theme, button(theme, "Show")).on_click(cx.listener(
                        move |_, _, _, cx| {
                            // It's only made when the first file arrives.
                            let _ = std::fs::create_dir_all(&folder);
                            show_file(Some(&folder), cx);
                        },
                    ));
                    let row = if is_short {
                        fit(compact_line(saved_in))
                    } else {
                        fit(line(theme, saved_in, None))
                    };
                    let row = row.track_focus(&focus).child(show);
                    lines.add_with(row, &focus, window, cx);
                }
                Piece::Version => {
                    name(&mut lines, "About".into());
                    let version = concat!("SyncBridge ", env!("CARGO_PKG_VERSION"));
                    let shows_as = format!("This computer shows as {}", self.computer);
                    lines.add(fit(line(theme, version, Some(shows_as.into()))));
                }
                Piece::Updates => {
                    let updates = self.updates_line(theme, window, cx);
                    lines.add_with(updates, &self.updates_line, window, cx);
                }
                Piece::Abilities => {
                    let focus = focus_of("to abilities", window, cx);
                    let way = if is_short {
                        compact_way_to(theme, "abilities", "What you can do", None)
                    } else {
                        way_to(theme, "abilities", "What you can do", None)
                    };
                    let way = way
                        .on_click(cx.listener(|this, _, _, cx| this.turn_to(Page::Abilities, cx)));
                    lines.add_with(
                        fit(div()).track_focus(&focus).child(way),
                        &focus,
                        window,
                        cx,
                    );
                }
                Piece::Disconnect => {
                    let focus = focus_of("disconnecting", window, cx);
                    let disconnect = danger_button(theme, "Disconnect")
                        .on_click(cx.listener(|_, _, _, cx| cx.emit(AskToDisconnect)));
                    let row = fit(div()).mt(px(16.)).flex().child(disconnect);
                    // By itself under everything, and no row of a group.
                    if focus.contains_focused(window, cx) {
                        lines.focused = Some(lines.all.len());
                    }
                    lines.add_as(RowKind::Loose, row.track_focus(&focus));
                }
            }
        }
        lines
    }

    /// The choices that are about the phone.
    fn with_phone(
        &self,
        theme: &Theme,
        is_short: bool,
        lines: &mut Lines,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        type Set = fn(&mut SettingsScreen, bool, &mut Context<SettingsScreen>);
        let phone = self.files.read(cx).phone_name();
        let choice = |title: &'static str,
                      detail: SharedString,
                      on,
                      set: Set,
                      window: &mut Window,
                      cx: &mut Context<Self>| {
            let focus = focus_of(title, window, cx);
            let row = if is_short {
                fit(compact_line(title))
            } else {
                fit(line(theme, title, Some(detail)))
            };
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

        let (row, focus) = control_line(theme, &self.files, true, is_short, window, cx);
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

    fn permissions(
        &self,
        theme: &Theme,
        place: Place,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Lines {
        let phone = self.files.read(cx).phone_in_text();
        let behind = place.behind(theme);
        let rows = permissions::lines(theme, &self.known, &phone, behind, window, cx);
        let mut lines = Lines::default();
        for (row, focus) in rows {
            lines.add_with(row, &focus, window, cx);
        }
        lines
    }

    fn abilities(
        &self,
        theme: &Theme,
        place: Place,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Lines {
        let mut lines = Lines::default();
        let has_phone = self.files.read(cx).has_phone();
        let (in_finder, has_icon) = (is_in_finder(), background::leaves_an_icon(cx));
        let in_panel = place == Place::Panel;
        for ability in abilities::all(in_finder, has_icon, has_phone, in_panel) {
            let Some(screen) = ability.leads_to(has_phone) else {
                lines.add(fit(line(theme, ability.name, Some(ability.how.into()))));
                continue;
            };
            let focus = focus_of(ability.name, window, cx);
            let way = way_to(theme, ability.name, ability.name, Some(ability.how.into())).on_click(
                cx.listener(move |this, _, _, cx| {
                    if screen == Screen::Settings {
                        this.turn_to(Page::Choices, cx);
                    } else if in_panel {
                        cx.emit(GoToPart(screen));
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

/// Whether there's a "Theme" to choose: only between more looks than one.
fn has_theme_choice(offered: &[Look]) -> bool {
    offered.len() > 1
}

/// "Theme", while there's more than one look to choose from, and under Material "Colour": the
/// look, and the colours it's in.
fn looks(theme: &Theme, place: Place, lines: &mut Lines, window: &mut Window, cx: &mut gpui::App) {
    let (look, colour) = theme::chosen();
    // In the window the choice is at the end of its line: in Material with the same room for
    // each, in Classic as wide as its words, like the buttons there. The panel is too narrow
    // for that, so there the choice is under its name.
    let row = |name: &'static str, choice: gpui::Stateful<gpui::Div>| match place {
        // Short lines: the name, and the choice under it across the panel.
        Place::Panel if place.is_short(theme) => fit(div())
            .py(px(8.))
            .child(Type::BodyMedium.of(name))
            .child(div().mt(px(8.)).flex().child(choice.flex_1())),
        Place::Panel => {
            let under = div().mt(px(8.)).flex().child(choice.flex_1());
            fit(line_with(theme, name, None, Some(under)))
        }
        // In a pane too narrow for the name and the choice side by side, the choice goes
        // under its name, and is never wider than the line.
        Place::Window if theme.is_material() => fit(line(theme, name, None))
            .flex_wrap()
            .child(div().w(px(CHOICES)).max_w_full().child(choice)),
        Place::Window => fit(line(theme, name, None)).child(div().flex_none().child(choice)),
    };

    let offered = theme::looks_offered(theme::CLASSIC_IS_OFFERED);
    if has_theme_choice(offered) {
        let focus = focus_of("the look", window, cx);
        let names: Vec<_> = offered.iter().map(|look| look.name()).collect();
        let place_of_look = offered.iter().position(|one| *one == look);
        let choice = choices(
            theme,
            "Theme",
            &names,
            place_of_look.unwrap_or(0),
            place.behind(theme),
            |place, _, cx| theme::choose_look(offered[*place], cx),
        );
        lines.add_with(row("Theme", choice).track_focus(&focus), &focus, window, cx);
    }

    if let Some(roles) = theme.material {
        let focus = focus_of("the colours", window, cx);
        let choice = colour_choice(theme, roles, colour, |place, _, cx| {
            theme::choose_colour(Colour::ALL[*place], cx);
        });
        lines.add_with(
            row("Colour", choice).track_focus(&focus),
            &focus,
            window,
            cx,
        );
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
                self.choices(theme, Place::Window, window, cx),
            ),
            Page::Permissions => (
                page_header(theme, "Permissions", BACK, back),
                self.permissions(theme, Place::Window, window, cx),
            ),
            Page::Abilities => (
                page_header(theme, "What you can do", BACK, back),
                self.abilities(theme, Place::Window, window, cx),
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
                .children(lines.grouped(theme)),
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
    fn the_panel_has_the_same_choices_in_its_own_order() {
        use Piece::*;
        let window = pieces(Place::Window, true, true);
        let panel = pieces(Place::Panel, true, true);
        assert_eq!(
            window,
            [
                Start,
                Permissions,
                Looks,
                WithPhone,
                Saved,
                Version,
                Updates,
                Abilities,
                Disconnect
            ]
        );
        // What's flipped day to day comes first, as it was drawn.
        assert_eq!(
            panel,
            [
                Start,
                WithPhone,
                Looks,
                Permissions,
                Saved,
                Updates,
                Version,
                Abilities
            ]
        );
        // Everything in the panel is in the window too. What the panel leaves out is under the
        // phone's name there.
        assert!(panel.iter().all(|piece| window.contains(piece)));
        let only_window: Vec<_> = window
            .iter()
            .filter(|piece| !panel.contains(piece))
            .collect();
        assert_eq!(only_window, [&Disconnect]);

        // Without a phone, nothing about one. On Linux, no line that leads to Permissions.
        for place in [Place::Window, Place::Panel] {
            let alone = pieces(place, false, true);
            assert!(!alone.contains(&WithPhone) && !alone.contains(&Disconnect));
            assert!(alone.contains(&Looks) && alone.contains(&Start) && alone.contains(&Updates));
            assert!(!pieces(place, true, false).contains(&Permissions));
        }
    }

    #[test]
    fn there_is_no_theme_to_choose_while_classic_is_not_offered() {
        // One look: "How it looks" only has "Colour".
        assert!(!has_theme_choice(theme::looks_offered(false)));
        assert!(!has_theme_choice(theme::looks_offered(
            theme::CLASSIC_IS_OFFERED
        )));
        // Offered again, "Theme" is back above it.
        assert!(has_theme_choice(theme::looks_offered(true)));
    }

    #[test]
    fn shortens_the_folder() {
        let folder = std::path::Path::new("/Users/zoe/Downloads/SyncBridge");
        assert_eq!(short(folder), "Downloads/SyncBridge");
        assert_eq!(short(std::path::Path::new("SyncBridge")), "SyncBridge");
    }
}
