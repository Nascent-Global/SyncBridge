use gpui::{div, prelude::*, px, white};

use crate::app::SyncBridge;
use crate::theme;
use crate::ui::vertical_label;

/// The same in both states, so what follows doesn't move when the sidebar collapses.
const HEIGHT: f32 = 256.;

impl SyncBridge {
    /// The connected phone, or a colour bar with its name when collapsed.
    /// With no phone, the same shapes as empty outlines.
    pub(super) fn device(&self) -> impl IntoElement {
        let theme = theme::light();
        let area = div()
            .flex_none()
            .w_full()
            .h(px(HEIGHT))
            .flex()
            .flex_col()
            .items_center();
        let (name, model) = match &self.phone {
            Some(phone) => (phone.name.clone(), phone.model.clone()),
            None => ("No phone yet".to_owned(), String::new()),
        };
        let shape = div().relative().map(|shape| {
            if self.phone.is_some() {
                shape.bg(theme.device)
            } else {
                shape
                    .border_2()
                    .border_dashed()
                    .border_color(theme.frame_text.opacity(0.4))
            }
        });

        if self.collapsed {
            let color = if self.phone.is_some() {
                white()
            } else {
                theme.frame_text
            };
            area.child(
                shape
                    .w(px(40.))
                    .h(px(HEIGHT))
                    .rounded(px(11.))
                    // Placed from the outer edge, so the outline doesn't push it aside.
                    .child(
                        div()
                            .absolute()
                            .inset_0()
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(vertical_label(&name, &model, HEIGHT, color).flex_none()),
                    ),
            )
        } else {
            // A plain block until the real phone drawing.
            area.child(shape.w(px(98.)).h(px(204.)).rounded(px(15.)))
                .child(div().mt(px(8.)).text_size(px(15.)).child(name))
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(theme.frame_text)
                        .child(model),
                )
        }
    }
}
