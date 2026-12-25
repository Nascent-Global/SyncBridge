//! A few choices about how SyncBridge lives on this computer.
//!
//! "Show in the Dock" is kept in the settings file (`settings.rs`). "Open when the computer
//! starts" isn't kept anywhere: the system's own entry for it is what counts (`startup.rs`).

use gpui::{Context, Div, Stateful, Window, div, prelude::*, px};

use super::pane_header;
use crate::settings::Settings;
use crate::ui::toggle;
use crate::{background, startup, theme};

pub struct SettingsScreen {
    settings: Settings,
    /// Why the last choice couldn't be kept, if it couldn't.
    problem: Option<String>,
}

impl SettingsScreen {
    pub fn new() -> Self {
        Self {
            settings: Settings::load(),
            problem: None,
        }
    }

    fn show_in_dock(&mut self, show: bool, cx: &mut Context<Self>) {
        self.settings.show_in_dock = show;
        // It still changes for now if it can't be saved, and says so.
        self.problem = self.settings.save().err().map(|error| error.to_string());
        background::show_in_dock(show, cx);
        cx.notify();
    }

    fn open_at_start(&mut self, on: bool, cx: &mut Context<Self>) {
        self.problem = startup::set(on).err().map(|error| error.to_string());
        cx.notify();
    }
}

impl Render for SettingsScreen {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = theme::light();
        let in_dock = self.settings.show_in_dock;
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
                    // Only a Mac has a Dock to leave.
                    .when(cfg!(target_os = "macos"), |choices| {
                        choices.child(
                            choice(
                                "Show in the Dock",
                                "Off: only the icon in the menu bar",
                                in_dock,
                            )
                            .on_click(
                                cx.listener(move |this, _, _, cx| this.show_in_dock(!in_dock, cx)),
                            ),
                        )
                    })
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
