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

        self.row(screen.icon(), screen.title(), color)
            .map(|row| {
                if selected {
                    row.bg(theme.selected)
                } else {
                    row.hover(|row| row.bg(theme.hover))
                }
            })
            .on_click(cx.listener(move |this, _, _, cx| this.open(screen, cx)))
    }

    /// Collapses or opens the sidebar. It's at the bottom so it stays under the pointer.
    pub(super) fn collapse_row(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let theme = theme::light();

        self.row("panel", "Collapse", theme.frame_text)
            .hover(|row| row.bg(theme.hover))
            .on_click(cx.listener(|this, _, _, cx| this.toggle_sidebar(cx)))
    }

    fn row(&self, icon_name: &str, label: &'static str, color: Hsla) -> Stateful<Div> {
        div()
            .id(label)
            .h(px(40.))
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
