//! Files moving between this computer and the phone.

mod empty;
mod row;

use std::path::PathBuf;

use gpui::{Context, Entity, PathPromptOptions, Window, div, prelude::*, px, uniform_list};
use syncbridge_core::{Direction, Status, Transfer};

use super::pane_header;
use crate::theme;
use crate::ui::{icon, primary_button, segmented};
use empty::{ChooseFiles, Empty};

const DROP_HINT: &str = "Drop files anywhere in the window to send them";

#[derive(Clone, Copy, PartialEq)]
enum Filter {
    All,
    Sent,
    Received,
}

impl Filter {
    fn allows(self, transfer: &Transfer) -> bool {
        match self {
            Filter::All => true,
            Filter::Sent => transfer.direction == Direction::ToPhone,
            Filter::Received => transfer.direction == Direction::FromPhone,
        }
    }

    fn empty_message(self) -> &'static str {
        match self {
            Filter::All => "Nothing here",
            Filter::Sent => "You haven’t sent anything yet",
            Filter::Received => "Nothing from your phone yet",
        }
    }
}

pub struct FilesScreen {
    /// Newest first.
    transfers: Vec<Transfer>,
    filter: Filter,
    next_id: u64,
    /// Something went wrong. Shown in place of the drop hint.
    problem: Option<&'static str>,
    empty: Entity<Empty>,
}

impl FilesScreen {
    pub fn new(first_name: Option<&str>, cx: &mut Context<Self>) -> Self {
        let empty = cx.new(|_| Empty::new(first_name));
        cx.subscribe(&empty, |this, _, _: &ChooseFiles, cx| this.choose(cx))
            .detach();
        Self {
            transfers: Vec::new(),
            next_id: 0,
            filter: Filter::All,
            problem: None,
            empty,
        }
    }

    /// Queues files to send. They stay "Waiting" until sending is built.
    pub fn add(&mut self, paths: &[PathBuf], cx: &mut Context<Self>) {
        self.problem = None;
        for path in paths {
            let file = std::fs::metadata(path).ok().filter(|file| file.is_file());
            let (Some(file), Some(name)) = (file, path.file_name()) else {
                self.problem = Some("Only files can be sent for now, not folders");
                continue;
            };
            self.transfers.insert(
                0,
                Transfer {
                    id: self.next_id,
                    name: name.to_string_lossy().into_owned(),
                    size: file.len(),
                    direction: Direction::ToPhone,
                    status: Status::Waiting,
                },
            );
            self.next_id += 1;
            // Make sure the new file is visible.
            if self.filter == Filter::Received {
                self.filter = Filter::All;
            }
        }
        cx.notify();
    }

    fn choose(&mut self, cx: &mut Context<Self>) {
        let choice = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: Some("Send".into()),
        });
        cx.spawn(async move |this, cx| {
            let choice = choice.await;
            this.update(cx, |this, cx| match choice {
                Ok(Ok(Some(paths))) => this.add(&paths, cx),
                Ok(Err(_)) => {
                    this.problem = Some("Couldn’t open the file picker. Drop files here instead");
                    cx.notify();
                }
                // Cancelled.
                _ => {}
            })
            .ok();
        })
        .detach();
    }

    fn cancel(&mut self, id: u64, cx: &mut Context<Self>) {
        self.transfers.retain(|transfer| transfer.id != id);
        cx.notify();
    }

    fn shown(&self, finished: bool) -> Vec<&Transfer> {
        self.transfers
            .iter()
            .filter(|transfer| transfer.is_finished() == finished && self.filter.allows(transfer))
            .collect()
    }

    fn header(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let pick = cx.listener(|this, filter: &Filter, _, cx| {
            this.filter = *filter;
            cx.notify();
        });

        pane_header("Files")
            .child(segmented(
                [
                    (Filter::All, "All"),
                    (Filter::Sent, "Sent"),
                    (Filter::Received, "Received"),
                ],
                self.filter,
                move |filter, window, cx| pick(&filter, window, cx),
            ))
            .child(
                primary_button("Choose files…")
                    .on_click(cx.listener(|this, _, _, cx| this.choose(cx))),
            )
    }

    fn footer(&self) -> impl IntoElement {
        let theme = theme::light();

        div()
            .flex_none()
            .h(px(38.))
            .px(px(16.))
            .flex()
            .items_center()
            .gap(px(8.))
            .border_t_1()
            .border_color(theme.line)
            .text_size(px(12.))
            .text_color(theme.muted)
            .child(icon("plus", theme.muted).size(px(16.)))
            .child(self.problem.unwrap_or(DROP_HINT))
    }
}

impl Render for FilesScreen {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = theme::light();
        if self.transfers.is_empty() {
            return div()
                .size_full()
                .flex()
                .flex_col()
                .child(pane_header("Files"))
                .child(div().flex_1().min_h_0().child(self.empty.clone()))
                .when(self.problem.is_some(), |screen| screen.child(self.footer()));
        }

        let current: Vec<_> = self
            .shown(false)
            .into_iter()
            .map(|transfer| row::current(transfer, cx))
            .collect();
        let finished_count = self.shown(true).len();
        let current_count = current.len();

        div()
            .size_full()
            .flex()
            .flex_col()
            .child(self.header(cx))
            .when(!current.is_empty(), |screen| {
                screen.child(
                    div()
                        .id("current")
                        .flex_none()
                        // Three rows, then it scrolls.
                        .max_h(px(3. * row::CURRENT_HEIGHT))
                        .overflow_y_scroll()
                        .border_b_1()
                        .border_color(theme.line)
                        .children(current),
                )
            })
            .when(finished_count > 0, |screen| {
                screen.child(row::column_titles()).child(
                    uniform_list(
                        "finished",
                        finished_count,
                        cx.processor(|this, range: std::ops::Range<usize>, _, _| {
                            this.shown(true)[range]
                                .iter()
                                .map(|transfer| row::finished(transfer))
                                .collect()
                        }),
                    )
                    .flex_1()
                    .min_h_0(),
                )
            })
            .when(finished_count == 0, |screen| {
                screen.child(
                    div()
                        .flex_1()
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_color(theme.muted)
                        .when(current_count == 0, |space| {
                            space.child(self.filter.empty_message())
                        }),
                )
            })
            .child(self.footer())
    }
}
