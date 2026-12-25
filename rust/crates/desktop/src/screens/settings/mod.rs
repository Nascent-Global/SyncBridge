//! A few choices about how SyncBridge lives on this computer.
//!
//! "Open when the computer starts" isn't kept anywhere: the system's own entry for it is what
//! counts (`startup.rs`). The Dock isn't a choice: the icon is there while the window is open.

use gpui::{Context, Div, Stateful, Window, div, prelude::*, px};

use super::pane_header;
use crate::ui::toggle;
use crate::{startup, theme};

pub struct SettingsScreen {
    /// Why the last choice couldn't be kept, if it couldn't.
    problem: Option<String>,
}

impl SettingsScreen {
    pub fn new() -> Self {
        Self { problem: None }
    }

    fn open_at_start(&mut self, on: bool, cx: &mut Context<Self>) {
        self.problem = startup::set(on).err().map(|error| error.to_string());
        cx.notify();
    }
}

impl Render for SettingsScreen {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = theme::light();
        // Asked every time, so it's never out of step with what the system will do.
        let at_start = startup::is_on();
        let at_start_title = if cfg!(target_os = "macos") {
            "Open when the Mac starts"
        } else {
            "Open when the computer starts"
        };

        div()
            .size_full()
            .flex()
            .flex_col()
            .child(pane_header("Settings"))
            .child(
                div()
                    .id("choices")
                    .flex_1()
                    .min_h_0()
                    .max_w(px(560.))
                    .px(px(24.))
                    .py(px(8.))
                    .overflow_y_scroll()
                    .child(
                        choice(
                            at_start_title,
                            "So your phone finds it without you",
                            at_start,
                        )
                        .on_click(
                            cx.listener(move |this, _, _, cx| this.open_at_start(!at_start, cx)),
                        ),
                    )
                    .children(self.problem.clone().map(|problem| {
                        div()
                            .mt(px(12.))
                            .text_size(px(12.))
                            .text_color(theme.muted)
                            .child(format!("That didn’t work: {problem}"))
                    })),
            )
    }
}

/// One choice: what it is, a line about it, and its switch. Clicking anywhere on it works.
fn choice(title: &'static str, detail: &'static str, on: bool) -> Stateful<Div> {
    let theme = theme::light();

    div()
        .id(title)
        .h(px(64.))
        .flex()
        .items_center()
        .gap(px(16.))
        .border_b_1()
        .border_color(theme.line)
        .cursor_pointer()
        .child(
            div()
                .flex_1()
                .min_w_0()
                .line_height(px(19.))
                .child(div().truncate().text_size(px(14.)).child(title))
                .child(
                    div()
                        .truncate()
                        .text_size(px(12.))
                        .text_color(theme.muted)
                        .child(detail),
                ),
        )
        .child(toggle(on))
}
