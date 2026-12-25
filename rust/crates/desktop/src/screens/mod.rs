//! One screen per feature, shown in the pane beside the sidebar.

mod clipboard;
pub(crate) mod connect;
mod files;
mod settings;

use gpui::{AnyElement, Div, div, prelude::*, px};

use crate::app::SyncBridge;
use crate::theme;
use crate::ui::{between, during, window_drag_area};

pub use clipboard::{ClipCopied, ClipboardScreen};
pub use connect::{CARD, CARD_MIDDLE, CONTENT, ConnectScreen, PhoneChanged};
pub use files::{
    AlertArrived, ClipArrived, FileOffered, FilesScreen, PhoneSeen, file_art, how_much,
    waiting_text,
};
pub use settings::SettingsScreen;

#[derive(Clone, Copy, PartialEq)]
pub enum Screen {
    Files,
    Clipboard,
    Notifications,
    Trackpad,
    Slides,
    Settings,
}

impl Screen {
    pub const FEATURES: [Screen; 5] = [
        Screen::Files,
        Screen::Clipboard,
        Screen::Notifications,
        Screen::Trackpad,
        Screen::Slides,
    ];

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
            Screen::Notifications => "Notifications",
            Screen::Trackpad => "Trackpad",
            Screen::Slides => "Slides",
            Screen::Settings => "Settings",
        }
    }

    /// The file name in `assets/icons`, without `.svg`.
    pub fn icon(self) -> &'static str {
        match self {
            Screen::Files => "files",
            Screen::Clipboard => "clipboard",
            Screen::Notifications => "notifications",
            Screen::Trackpad => "trackpad",
            Screen::Slides => "slides",
            Screen::Settings => "settings",
        }
    }
}

impl SyncBridge {
    /// `switched` goes from 0, the previous screen, to 1, the current one.
    pub fn pane(&self, switched: f32) -> Div {
        // Both move the way you're going: down the list means up the screen.
        let way = if self.screen.position() > self.previous.position() {
            1.
        } else {
            -1.
        };
        let leaving = during(switched, 0., 0.55);
        let coming = during(switched, 0.15, 1.);
        let layer = |screen, offset: f32, opacity: f32| {
            div()
                .absolute()
                .size_full()
                .top(px(offset))
                .opacity(opacity)
                .child(self.content(screen))
        };

        div()
            .relative()
            .flex_1()
            .min_w_0()
            .my(px(8.))
            .mr(px(8.))
            .rounded(px(11.))
            .bg(theme::light().pane)
            .overflow_hidden()
            .when(leaving < 1., |pane| {
                pane.child(layer(self.previous, -way * 36. * leaving, 1. - leaving))
            })
            .child(layer(self.screen, between(way * 56., 0., coming), coming))
    }

    fn content(&self, screen: Screen) -> AnyElement {
        match screen {
            Screen::Files => self.files.clone().into_any_element(),
            Screen::Clipboard => self.clipboard.clone().into_any_element(),
            Screen::Settings => self.settings.clone().into_any_element(),
            other => coming_soon(other).into_any_element(),
        }
    }
}

/// The top of every screen. Add the screen's own controls as children.
pub fn pane_header(title: &'static str) -> Div {
    window_drag_area()
        .flex_none()
        .h(px(48.))
        .px(px(16.))
        .flex()
        .items_center()
        .gap(px(12.))
        .border_b_1()
        .border_color(theme::light().line)
        .child(div().flex_1().text_size(px(14.)).child(title))
}

fn coming_soon(screen: Screen) -> impl IntoElement {
    div().child(pane_header(screen.title())).child(
        div()
            .p(px(16.))
            .text_color(theme::light().muted)
            .child(format!("{} goes here", screen.title())),
    )
}
