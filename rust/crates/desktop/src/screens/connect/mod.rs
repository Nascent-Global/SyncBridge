//! The first screen: looking for a phone.
//! Only the interface for now. `phones` stays empty until searching is built.

mod radar;

use gpui::{Context, Window, div, prelude::*, px};
use syncbridge_core::Phone;

use super::pane_header;
use crate::theme;

pub struct ConnectScreen {
    title: String,
    phones: Vec<Phone>,
}

impl ConnectScreen {
    pub fn new(first_name: Option<&str>) -> Self {
        Self {
            title: match first_name {
                Some(name) => format!("Looking for your phone, {name}"),
                None => "Looking for your phone".into(),
            },
            phones: Vec::new(),
        }
    }

    fn message(&self) -> (String, &'static str) {
        match &self.phones[..] {
            [] => (
                self.title.clone(),
                "Open SyncBridge on your phone, on the same Wi-Fi",
            ),
            [phone] => (format!("Found {}", phone.name), "Still looking for others"),
            many => (
                format!("Found {} phones", many.len()),
                "Still looking for others",
            ),
        }
    }
}

impl Render for ConnectScreen {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let (title, caption) = self.message();

        div()
            .size_full()
            .flex()
            .flex_col()
            .child(pane_header("Connect"))
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .child(radar::radar(&self.phones))
                    .child(div().mt(px(20.)).text_size(px(20.)).child(title))
                    .child(
                        div()
                            .mt(px(4.))
                            .text_color(theme::light().muted)
                            .child(caption),
                    ),
            )
    }
}
