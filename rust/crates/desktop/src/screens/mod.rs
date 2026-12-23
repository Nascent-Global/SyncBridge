//! One screen per feature, shown in the pane beside the sidebar.

mod clipboard;
mod connect;
mod files;

use gpui::{Div, div, prelude::*, px};

use crate::app::SyncBridge;
use crate::theme;
use crate::ui::window_drag_area;

pub use clipboard::ClipboardScreen;
pub use connect::ConnectScreen;
pub use files::FilesScreen;

#[derive(Clone, Copy, PartialEq)]
pub enum Screen {
    Connect,
    Files,
    Clipboard,
    Notifications,
    Trackpad,
    Slides,
    Settings,
}

impl Screen {
    pub const FEATURES: [Screen; 6] = [
        Screen::Connect,
        Screen::Files,
        Screen::Clipboard,
        Screen::Notifications,
        Screen::Trackpad,
        Screen::Slides,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Screen::Connect => "Connect",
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
            Screen::Connect => "connect",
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
    pub fn pane(&self) -> impl IntoElement {
        div()
            .flex_1()
            .min_w_0()
            .my(px(8.))
            .mr(px(8.))
            .rounded(px(11.))
            .bg(theme::light().pane)
            .overflow_hidden()
            .child(match self.screen {
                Screen::Connect => self.connect.clone().into_any_element(),
                Screen::Files => self.files.clone().into_any_element(),
                Screen::Clipboard => self.clipboard.clone().into_any_element(),
                other => coming_soon(other).into_any_element(),
            })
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
