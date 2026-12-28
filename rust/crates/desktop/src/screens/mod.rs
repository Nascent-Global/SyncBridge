//! One screen per feature, shown in the pane beside the sidebar.

mod clipboard;
pub(crate) mod connect;
mod files;
mod first;
mod notifications;
pub(crate) mod permissions;
pub(crate) mod problem;
mod remote;
mod settings;

use std::time::Duration;

use gpui::{AnyElement, App, ClickEvent, Div, Window, div, prelude::*, px};

use crate::app::SyncBridge;
use crate::sidebar::header;
use crate::theme::Theme;
use crate::ui::{Glide, Type, icon_button, window_drag_area};

#[cfg(target_os = "macos")]
pub use clipboard::is_secret as copy_is_secret;
pub use clipboard::{
    Again, ClipCopied, ClipboardScreen, OpenOnPhone, PictureCopied, SendAsFile, SyncChanged,
};
pub use connect::{CARD, CARD_MIDDLE, CONTENT, ConnectScreen, NotSaved, PhoneChanged};
#[cfg(test)]
pub use files::Why;
pub use files::{
    AddressAnswered, AlertArrived, AlertGone, AlertsAnswered, CANNOT_RECEIVE, ClipArrived,
    ClipNotSent, ClipReached, FileOffered, FilesScreen, LinkAsked, NOTHING_KEPT, Note, NoteChanged,
    PermissionMissing, PhoneDetails, PhoneForgot, PhoneSeen, PictureArrived, Question,
    READABLE_AFTER, ReachChanged, RemoteAsked, RemoteChanged, Ring, RingButton, RingChanged,
    Whereabouts, WhereaboutsChanged, file_art, host_of, how_much, may_it_control, may_it_open,
    opens_there, readable, saved_in, show_file, waiting_text,
};
pub use first::{SceneSize, first_title, scene};
pub use notifications::{AskForAlerts, CloseAlert, NotificationsScreen, SWITCH as ALERTS_SWITCH};
pub use remote::{
    RemoteScreen, control_line, control_switch, permission_line, screen_with_pointer,
};
pub use settings::{AskToDisconnect, GoTo, GoToPart, SettingsScreen, short};

/// What a screen gives the panel under the icon for its part: the rows of its own list, made
/// by the code that makes them for the window, for a narrower place. So whatever a row can do
/// there it can do here, and nothing is decided twice.
pub struct ForPanel {
    /// From the top. With nothing to list, what the screen says then is the only row.
    pub rows: Vec<AnyElement>,
    /// Which of them the keyboard is in.
    pub focused: Option<usize>,
    /// Whether there's something for "Clear" to take away.
    pub can_clear: bool,
    /// In Material's compact panel a part with nothing to list has a drawing, not a sentence:
    /// which one. Then no row says so.
    pub nothing: Option<Nothing>,
}

/// Why a part of the panel has nothing to list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Nothing {
    /// Nothing has come or gone yet.
    Yet,
    /// The part is switched off.
    SwitchedOff,
}

/// What a part of the panel says while it has nothing to list: the words of the window's empty
/// screen, in the room there is.
pub fn nothing_here(theme: &Theme, title: String, sentence: String) -> Div {
    div()
        .flex_none()
        .py(px(20.))
        .px(px(8.))
        .flex()
        .flex_col()
        .items_center()
        .text_center()
        .child(div().text_size(px(15.)).line_height(px(20.)).child(title))
        .children((!sentence.is_empty()).then(|| {
            div()
                .mt(px(4.))
                .text_size(px(12.))
                .line_height(px(16.))
                .text_color(theme.muted)
                .child(sentence)
        }))
}

/// How long one screen takes to make room for another, and how far they move for it.
const SWITCHING: Duration = Duration::from_millis(180);
/// How far the pane is from what's above it. On Windows that's the app's own bar, which is room
/// enough.
pub const PANE_TOP: f32 = if cfg!(windows) { 0. } else { 8. };
const DISTANCE: f32 = 10.;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Screen {
    Files,
    Clipboard,
    Notifications,
    Remote,
    Settings,
}

impl Screen {
    pub const FEATURES: [Screen; 4] = [
        Screen::Files,
        Screen::Clipboard,
        Screen::Notifications,
        Screen::Remote,
    ];

    const ALL: [Screen; 5] = [
        Screen::Files,
        Screen::Clipboard,
        Screen::Notifications,
        Screen::Remote,
        Screen::Settings,
    ];

    /// Everything but Settings is about the phone, and isn't there without one.
    pub fn needs_phone(self) -> bool {
        self != Screen::Settings
    }

    /// Where it is in the sidebar, from the top.
    pub fn position(self) -> usize {
        let features = Self::FEATURES.iter().position(|screen| *screen == self);
        // Settings comes last.
        features.unwrap_or(Self::FEATURES.len())
    }

    pub fn title(self) -> &'static str {
        match self {
            Screen::Files => "Files",
            Screen::Clipboard => "Clipboard",
            // They're notifications, and the feature is called Alerts, as on the phone.
            Screen::Notifications => "Alerts",
            Screen::Remote => "Remote",
            Screen::Settings => "Settings",
        }
    }

    /// The file name in `assets/icons`, without `.svg`.
    pub fn icon(self) -> &'static str {
        match self {
            Screen::Files => "files",
            Screen::Clipboard => "clipboard",
            Screen::Notifications => "notifications",
            Screen::Remote => "trackpad",
            Screen::Settings => "settings",
        }
    }
}

/// The screens while one takes the place of another. Both move the way you're going: down the list
/// means up the window. Someone who changes their mind halfway sees them go on from where they are.
pub struct Stage {
    /// In the order of `Screen::ALL`.
    places: [Place; 5],
}

struct Place {
    /// How far below its own place it is.
    offset: Glide,
    /// From 0, gone, to 1.
    opacity: Glide,
}

impl Stage {
    pub fn showing(screen: Screen) -> Self {
        Self {
            places: Screen::ALL.map(|one| Place {
                offset: Glide::new(0., SWITCHING),
                opacity: Glide::new(if one == screen { 1. } else { 0. }, SWITCHING),
            }),
        }
    }

    pub fn change(&mut self, from: Screen, to: Screen) {
        let way = if to.position() > from.position() {
            DISTANCE
        } else {
            -DISTANCE
        };
        let leaving = self.place(from);
        leaving.offset.go(-way);
        leaving.opacity.go(0.);
        let coming = self.place(to);
        if coming.opacity.position() == 0. {
            coming.offset.jump(way);
        }
        coming.offset.go(0.);
        coming.opacity.go(1.);
    }

    fn place(&mut self, screen: Screen) -> &mut Place {
        let index = Screen::ALL.iter().position(|one| *one == screen);
        &mut self.places[index.unwrap_or_default()]
    }

    /// What can be seen of the screens: which one, how far below its place, and how clear.
    fn seen(&self) -> impl Iterator<Item = (Screen, f32, f32)> {
        let places = Screen::ALL.into_iter().zip(&self.places);
        places
            .map(|(screen, place)| (screen, place.offset.position(), place.opacity.position()))
            .filter(|(_, _, opacity)| *opacity > 0.)
    }

    fn is_moving(&self) -> bool {
        let mut places = self.places.iter();
        places.any(|place| !place.offset.is_there() || !place.opacity.is_there())
    }
}

impl SyncBridge {
    /// Settings by themselves, over the screen to connect a phone. They fill the window, except for
    /// the strip at the top where macOS has its buttons.
    pub fn settings_alone(&self, theme: &Theme, progress: f32) -> Div {
        div()
            .absolute()
            .inset_0()
            .occlude()
            .opacity(progress)
            .bg(theme.frame)
            .flex()
            .flex_col()
            .child(header())
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .mx(px(8.))
                    .mb(px(8.))
                    .rounded(px(pane_corners(theme)))
                    .overflow_hidden()
                    .bg(theme.pane)
                    .child(self.settings.clone()),
            )
    }

    pub fn pane(&self, theme: &Theme, window: &Window, cx: &App) -> Div {
        if self.stage.is_moving() {
            window.request_animation_frame();
        }
        // Under "Reduce motion" one still fades into the other, in the same place.
        let is_still = cx.reduce_motion();
        let layer = |(screen, offset, opacity): (Screen, f32, f32)| {
            div()
                .absolute()
                .size_full()
                .top(px(if is_still { 0. } else { offset }))
                .opacity(opacity)
                .child(self.content(screen))
        };
        // The one that's coming goes in front.
        let (coming, leaving): (Vec<_>, Vec<_>) = self
            .stage
            .seen()
            .partition(|(screen, ..)| *screen == self.screen);

        div()
            .relative()
            .flex_1()
            .min_w_0()
            .mt(px(PANE_TOP))
            .mb(px(8.))
            .mr(px(8.))
            .rounded(px(pane_corners(theme)))
            .bg(theme.pane)
            .overflow_hidden()
            .children(leaving.into_iter().chain(coming).map(layer))
    }

    fn content(&self, screen: Screen) -> AnyElement {
        match screen {
            Screen::Files => self.files.clone().into_any_element(),
            Screen::Clipboard => self.clipboard.clone().into_any_element(),
            Screen::Notifications => self.notifications.clone().into_any_element(),
            Screen::Remote => self.remote.clone().into_any_element(),
            Screen::Settings => self.settings.clone().into_any_element(),
        }
    }
}

/// How round the corners of the pane are that every screen is in.
fn pane_corners(theme: &Theme) -> f32 {
    if theme.is_material() { 24. } else { 12. }
}

/// What a screen is called, at its top: in Material in the size it has for a screen's title.
fn title_of(theme: &Theme, title: &'static str) -> Div {
    if theme.is_material() {
        // Never wider than the pane: in one that's narrower, the title goes onto two lines.
        Type::TitleLarge.of(title).flex_1().max_w_full()
    } else {
        div().flex_1().child(title)
    }
}

/// The top of every screen. Add the screen's own controls as children.
pub fn pane_header(theme: &Theme, title: &'static str) -> Div {
    bare_header(theme).child(title_of(theme, title))
}

/// The top of a page that's part of another screen, with the way back. `to` says where that is, for
/// a screen reader.
pub fn page_header(
    theme: &Theme,
    title: &'static str,
    to: &'static str,
    back: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Div {
    bare_header(theme)
        .child(icon_button(theme, "back", to).on_click(back))
        .child(title_of(theme, title))
}

fn bare_header(theme: &Theme) -> Div {
    if theme.is_material() {
        // Taller, and with nothing under it: the groups below keep themselves apart. In a
        // pane too narrow for the title and what's beside it, the switch and the button go
        // under the title, and the top is as much taller.
        return window_drag_area()
            .flex_none()
            .min_h(px(72.))
            .py(px(16.))
            .px(px(24.))
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(16.));
    }
    window_drag_area()
        .flex_none()
        .min_h(px(48.))
        .px(px(24.))
        .flex()
        .items_center()
        .gap(px(12.))
        .border_b_1()
        .border_color(theme.line)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seen(stage: &Stage) -> Vec<(Screen, f32, f32)> {
        stage.seen().collect()
    }

    fn pass(stage: &mut Stage, time: Duration) {
        for place in &mut stage.places {
            place.offset.pass(time);
            place.opacity.pass(time);
        }
    }

    #[test]
    fn screens_go_on_from_where_they_are() {
        let mut stage = Stage::showing(Screen::Files);
        assert_eq!(seen(&stage), [(Screen::Files, 0., 1.)]);
        assert!(!stage.is_moving());

        stage.change(Screen::Files, Screen::Clipboard);
        assert!(stage.is_moving());
        pass(&mut stage, SWITCHING / 3);
        let before = seen(&stage);
        // On to the next one before the first is there: neither of them jumps.
        stage.change(Screen::Clipboard, Screen::Notifications);
        for (screen, offset, opacity) in seen(&stage) {
            let old = before.iter().find(|(one, ..)| *one == screen);
            let (_, old_offset, old_opacity) = old.copied().unwrap_or((screen, DISTANCE, 0.));
            assert!((offset - old_offset).abs() < DISTANCE / 4., "{screen:?}");
            assert!((opacity - old_opacity).abs() < 0.25, "{screen:?}");
        }

        pass(&mut stage, SWITCHING);
        assert!(!stage.is_moving());
        assert_eq!(seen(&stage), [(Screen::Notifications, 0., 1.)]);
    }
}
