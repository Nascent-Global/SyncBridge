use gpui::{Context, Div, Hsla, Stateful, div, prelude::*, px};

use crate::app::SyncBridge;
use crate::screens::Screen;
use crate::theme::{Theme, role};
use crate::ui::{Type, control, icon, ring_inside};

impl SyncBridge {
    /// Opens a screen.
    pub(super) fn nav_row(
        &self,
        theme: &Theme,
        screen: Screen,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let selected = self.screen == screen;
        if let Some(roles) = theme.material {
            // The chosen one has a fully round ground, and its words and icon in the colour
            // that goes on it. It's where you already are, so it doesn't answer to the pointer.
            let ink = if selected {
                role(roles.on_secondary_container)
            } else {
                theme.muted
            };
            let unseen = match screen {
                Screen::Notifications => self.notifications.read(cx).unseen(),
                _ => 0,
            };
            let count = (unseen > 0).then(|| Type::LabelLarge.of(unseen.to_string()));
            return control(screen.title(), screen.title())
                .h(px(48.))
                .flex_none()
                .px(px(16.))
                .flex()
                .items_center()
                .gap(px(12.))
                .rounded_full()
                .text_color(ink)
                .child(icon(screen.icon(), ink).size(px(22.)))
                .child(Type::LabelLarge.of(screen.title()).flex_1())
                .children(count)
                .aria_selected(selected)
                .focus_visible(|row| row.shadow(ring_inside(theme.accent)))
                .when(selected, |row| row.bg(theme.selected))
                .when(!selected, |row| {
                    row.hover(|row| row.bg(theme.hover))
                        .active(|row| row.bg(theme.selected_pressed))
                })
                .on_click(cx.listener(move |this, _, _, cx| this.open(screen, cx)));
        }
        let color = if selected {
            theme.accent
        } else {
            theme.frame_text
        };

        // How many notifications came from the phone since someone last looked.
        let unseen = match screen {
            Screen::Notifications => self.notifications.read(cx).unseen(),
            _ => 0,
        };
        row(screen.icon(), screen.title(), color)
            .when(unseen > 0, |row| {
                row.child(div().flex_1()).child(
                    div()
                        .mr(px(12.))
                        .text_size(px(12.))
                        .text_color(theme.frame_text)
                        .child(unseen.to_string()),
                )
            })
            .aria_selected(selected)
            .focus_visible(|row| row.shadow(ring_inside(theme.accent)))
            // The highlight behind the selected one is drawn by the sidebar. It's where you
            // already are, so it doesn't answer to the pointer.
            .when(!selected, |row| {
                row.hover(|row| row.bg(theme.hover))
                    .active(|row| row.bg(theme.selected_pressed))
            })
            .on_click(cx.listener(move |this, _, _, cx| this.open(screen, cx)))
    }
}

fn row(icon_name: &str, label: &'static str, color: Hsla) -> Stateful<Div> {
    control(label, label)
        .h(px(super::ROW))
        .flex_none()
        .flex()
        .items_center()
        .pl(px(20.))
        .gap(px(12.))
        .rounded(px(8.))
        .overflow_hidden()
        .child(icon(icon_name, color))
        .child(label)
}
