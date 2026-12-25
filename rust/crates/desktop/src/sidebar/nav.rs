use gpui::{Context, Div, Hsla, Stateful, div, prelude::*, px};

use crate::app::SyncBridge;
use crate::screens::Screen;
use crate::theme;
use crate::ui::icon;

impl SyncBridge {
    /// Opens a screen.
    pub(super) fn nav_row(&self, screen: Screen, cx: &mut Context<Self>) -> Stateful<Div> {
        let theme = theme::light();
        let selected = self.screen == screen;
        let color = if selected {
            theme.accent
        } else {
            theme.frame_text
        };

        // How many notifications came from the phone since someone last looked.
        let unseen = match screen {
            Screen::Notifications if !self.collapsed => self.notifications.read(cx).unseen(),
            _ => 0,
        };
        self.row(screen.icon(), screen.title(), color)
            .when(unseen > 0, |row| {
                row.child(div().flex_1()).child(
                    div()
                        .mr(px(12.))
                        .text_size(px(12.))
                        .text_color(theme.frame_text)
                        .child(unseen.to_string()),
                )
            })
            // The highlight behind the selected one is drawn by the sidebar.
            .when(!selected, |row| row.hover(|row| row.bg(theme.hover)))
            .on_click(cx.listener(move |this, _, _, cx| this.open(screen, cx)))
    }

    /// Collapses or opens the sidebar. Not shown for now. To bring it back, add it under Settings
    /// in `sidebar`.
    #[expect(dead_code, reason = "collapsing is switched off for now")]
    pub(super) fn collapse_row(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let theme = theme::light();

        self.row("panel", "Collapse", theme.frame_text)
            .hover(|row| row.bg(theme.hover))
            .on_click(cx.listener(|this, _, _, cx| this.toggle_sidebar(cx)))
    }

    fn row(&self, icon_name: &str, label: &'static str, color: Hsla) -> Stateful<Div> {
        div()
            .id(label)
            .h(px(super::ROW))
            .flex_none()
            .flex()
            .items_center()
            // Centres the icon when collapsed. Used in both states, so icons never move.
            .pl(px(20.))
            .gap(px(12.))
            .rounded(px(9.))
            .overflow_hidden()
            .child(icon(icon_name, color))
            .when(!self.collapsed, |row| row.child(label))
    }
}
