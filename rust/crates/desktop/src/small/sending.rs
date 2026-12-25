//! A small window for files handed in from outside the app: from the Finder's right-click menu,
//! "Open With", the Dock icon or the command line. It shows them on their way to the phone, and
//! closes by itself once they're all there. The big window stays as it is.

use std::path::PathBuf;
use std::time::Duration;

use gpui::{
    AnyWindowHandle, Bounds, Context, Div, Entity, Subscription, Task, TitlebarOptions, Window,
    WindowBounds, WindowDecorations, WindowId, WindowOptions, div, prelude::*, px, size,
};
use syncbridge_core::{Status, Transfer};

use super::{ROW_WITH_LINE, file_row, how_far, wide};
use crate::screens::{FilesScreen, how_much, waiting_text};
use crate::theme;
use crate::ui::{artwork, button, window_drag_area};

const WIDTH: f32 = 340.;
/// More files than this scroll.
const MOST_ROWS: usize = 4;
const BETWEEN_ROWS: f32 = 10.;
/// How long it stays once everything has arrived.
const STAYS: Duration = Duration::from_millis(1500);

pub struct Sending {
    files: Entity<FilesScreen>,
    /// What was handed in since the window opened, by what the Files screen calls it. Oldest
    /// first.
    handed: Vec<u64>,
    /// Handed in before the phone was heard from, as right after starting. They go once it's
    /// here, and fail like any other once it's clearly away.
    held: Vec<PathBuf>,
    /// From when it was asked to open, also while the window isn't there yet.
    is_open: bool,
    window: Option<AnyWindowHandle>,
    /// How tall the window is. That changes with how many files it shows.
    height: f32,
    /// Waiting to close. It gives up when more is handed in.
    closing: Option<Task<()>>,
    _watching: Subscription,
}

impl Sending {
    pub fn new(files: Entity<FilesScreen>, cx: &mut Context<Self>) -> Self {
        Self {
            _watching: cx.observe(&files, |this, _, cx| this.follow(cx)),
            files,
            handed: Vec::new(),
            held: Vec::new(),
            is_open: false,
            window: None,
            height: 0.,
            closing: None,
        }
    }

    /// Sends files and folders, and shows them in the small window.
    pub fn send(&mut self, paths: Vec<PathBuf>, cx: &mut Context<Self>) {
        if !self.is_open {
            // What the last window showed is done with.
            self.handed.clear();
            self.held.clear();
        }
        self.held.extend(paths);
        self.closing = None;
        // First, so that the window opens at the size it needs.
        self.release(cx);
        self.open(cx);
        cx.notify();
    }

    /// Queues what was held back, once the phone is here or clearly away.
    fn release(&mut self, cx: &mut Context<Self>) {
        let files = self.files.read(cx);
        // Right after starting, the phone hasn't had time to connect, and sending now would
        // fail right away.
        let is_connecting = files.has_phone() && !files.is_phone_here() && !files.is_phone_away();
        if is_connecting || self.held.is_empty() {
            return;
        }
        let held = std::mem::take(&mut self.held);
        let queued = self
            .files
            .update(cx, |files, cx| files.add_from_outside(&held, cx));
        self.handed.extend(queued);
    }

    /// Opens the window, or brings it forward if it's already open.
    fn open(&mut self, cx: &mut Context<Self>) {
        cx.activate(true);
        if let Some(window) = self.window {
            return cx.defer(move |cx| {
                let _ = window.update(cx, |_, window, _| window.activate_window());
            });
        }
        if self.is_open {
            return;
        }
        self.is_open = true;
        self.height = height(self.handed.len());
        let bounds = Bounds::centered(None, size(px(WIDTH), px(self.height)), cx);
        // A Mac's window has no bar of its own here: it's moved by its top and closed with its
        // button. Elsewhere the desktop draws one.
        let titlebar = (!cfg!(target_os = "macos")).then(|| TitlebarOptions {
            title: Some("Send to phone".into()),
            ..Default::default()
        });
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar,
            app_owns_titlebar_drag: true,
            is_resizable: false,
            is_minimizable: false,
            window_decorations: Some(WindowDecorations::Server),
            app_id: Some("com.nascent.syncbridge".into()),
            ..Default::default()
        };
        let sending = cx.entity();
        let opening = cx.open_window(options, move |window, cx| {
            sending.update(cx, |sending, cx| {
                sending.window = Some(window.window_handle());
                cx.notify();
            });
            sending
        });
        cx.spawn(async move |this, cx| {
            if opening.await.is_err() {
                // The files are sent anyway, and the big window shows them.
                let _ = this.update(cx, |this, _| this.forget());
            }
        })
        .detach();
    }

    /// The window is gone, whoever closed it. What's still on its way keeps going.
    pub fn window_closed(&mut self, closed: WindowId) {
        if self.window.map(|window| window.window_id()) == Some(closed) {
            self.forget();
        }
    }

    fn forget(&mut self) {
        self.handed.clear();
        self.held.clear();
        self.is_open = false;
        self.window = None;
        self.closing = None;
    }

    /// Catches up with the Files screen: what can go now, and whether it's time to close.
    fn follow(&mut self, cx: &mut Context<Self>) {
        if !self.is_open {
            return;
        }
        self.release(cx);
        let files = self.files.read(cx);
        let had_files = !self.handed.is_empty();
        // What was taken off the list in the big window is gone here too.
        self.handed.retain(|id| files.transfer(*id).is_some());
        let mut shown = self.handed.iter().filter_map(|id| files.transfer(*id));
        let all_there = had_files && self.held.is_empty() && shown.all(Transfer::is_finished);
        if had_files && self.handed.is_empty() {
            self.close(cx);
        } else if all_there {
            self.close_soon(cx);
        } else {
            self.closing = None;
        }
        cx.notify();
    }

    fn close(&mut self, cx: &mut Context<Self>) {
        self.closing = None;
        if let Some(window) = self.window {
            super::close(window, cx);
        }
    }

    /// Leaves "it's there" up for a moment.
    fn close_soon(&mut self, cx: &mut Context<Self>) {
        if self.closing.is_some() {
            return;
        }
        self.closing = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(STAYS).await;
            let _ = this.update(cx, |this, cx| this.close(cx));
        }));
    }

    /// Stops what hasn't arrived yet, and closes. What's already there stays there.
    fn stop(&mut self, cx: &mut Context<Self>) {
        self.held.clear();
        let handed = std::mem::take(&mut self.handed);
        self.files.update(cx, |files, cx| {
            // Newest first, so that stopping one doesn't start the next.
            for id in handed.into_iter().rev() {
                if files.transfer(id).is_some_and(|file| !file.is_over()) {
                    files.remove(id, cx);
                }
            }
        });
        self.close(cx);
    }
}

impl Render for Sending {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = theme::light();
        let files = self.files.read(cx);
        let handed: Vec<_> = self
            .handed
            .iter()
            .filter_map(|id| files.transfer(*id))
            .collect();
        let phone = if files.has_phone() {
            files.phone_name()
        } else {
            "No phone yet".into()
        };
        let state = if self.held.is_empty() {
            let problem = files.send_problem();
            state(&handed, files.has_phone(), files.is_phone_here(), problem)
        } else {
            "Looking for it".into()
        };
        let is_moving = !self.held.is_empty() || handed.iter().any(|file| !file.is_over());

        // The window is as tall as what's in it.
        let height = height(handed.len());
        if height != self.height {
            self.height = height;
            window.resize(size(px(WIDTH), px(height)));
        }

        let rows: Vec<_> = handed.iter().map(|file| row(file)).collect();
        let last = if is_moving {
            button("Stop").on_click(cx.listener(|this, _, _, cx| this.stop(cx)))
        } else {
            button("Close").on_click(cx.listener(|this, _, _, cx| this.close(cx)))
        };

        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(theme.pane)
            .text_size(px(13.))
            .text_color(theme.text)
            .child(
                window_drag_area()
                    .flex_none()
                    .px(px(18.))
                    .pt(px(16.))
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .child(
                        div()
                            .flex_none()
                            .size(px(36.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded_full()
                            .bg(theme.accent.opacity(0.1))
                            .child(artwork("device-mobile", 22., theme.accent)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .line_height(px(18.))
                            .child(div().truncate().text_size(px(14.)).child(phone))
                            .child(
                                div()
                                    .truncate()
                                    .text_size(px(12.))
                                    .text_color(theme.muted)
                                    .child(state),
                            ),
                    ),
            )
            .when(!rows.is_empty(), |window| {
                window.child(
                    div()
                        .id("handed")
                        .flex_none()
                        .h(px(rows_height(rows.len())))
                        .mt(px(14.))
                        .px(px(18.))
                        .flex()
                        .flex_col()
                        .gap(px(BETWEEN_ROWS))
                        .overflow_y_scroll()
                        .children(rows),
                )
            })
            .child(
                div()
                    .flex_none()
                    .mt(px(14.))
                    .px(px(18.))
                    .flex()
                    .child(wide(last)),
            )
    }
}

/// One file with its progress.
fn row(file: &Transfer) -> Div {
    let detail = match &file.status {
        Status::Active { .. } => how_far(file).unwrap_or_default(),
        Status::Finished { .. } => format!("{}, sent", how_much(file)),
        Status::Failed { reason } => reason.clone(),
        _ => waiting_text(file).unwrap_or_default().into(),
    };
    let progress = matches!(file.status, Status::Active { .. }).then(|| file.progress());
    // As tall with a line as without, so the window keeps its size while a file goes.
    file_row(file, detail, progress).h(px(ROW_WITH_LINE))
}

/// The one line under the phone's name, about everything in the window together.
fn state(
    handed: &[&Transfer],
    has_phone: bool,
    is_phone_here: bool,
    problem: Option<&str>,
) -> String {
    let one = handed.len() == 1;
    let any = |wanted: fn(&Status) -> bool| handed.iter().any(|file| wanted(&file.status));
    let text = if handed.is_empty() {
        problem.unwrap_or("That can’t be sent")
    } else if handed.iter().all(|file| file.is_finished()) {
        if one {
            "It’s there"
        } else {
            "They’re all there"
        }
    } else if !has_phone {
        "Connect one in SyncBridge first"
    } else if !is_phone_here {
        // Whatever each file says, this is why.
        "Away right now. Nothing is kept for later"
    } else if any(|status| *status == Status::Asking) {
        "Say yes on your phone, then it goes"
    } else if any(|status| matches!(status, Status::Waiting | Status::Active { .. })) {
        "On its way"
    } else if any(|status| matches!(status, Status::Finished { .. })) {
        "Not everything went"
    } else if one {
        "It didn’t go"
    } else {
        "They didn’t go"
    };
    text.into()
}

/// How tall the window is with this many files in it.
fn height(files: usize) -> f32 {
    let rows = match files {
        0 => 0.,
        files => 14. + rows_height(files),
    };
    // The phone at the top, and the button under everything.
    16. + 36. + rows + 14. + 32. + 18.
}

fn rows_height(files: usize) -> f32 {
    let shown = files.clamp(1, MOST_ROWS) as f32;
    shown * ROW_WITH_LINE + (shown - 1.) * BETWEEN_ROWS
}

#[cfg(test)]
mod tests {
    use std::time::SystemTime;

    use syncbridge_core::Direction;

    use super::*;

    fn file(status: Status) -> Transfer {
        Transfer {
            id: 0,
            name: "Beach.jpg".into(),
            size: 3_800_000,
            files: None,
            direction: Direction::ToPhone,
            status,
            path: None,
        }
    }

    #[test]
    fn one_line_says_how_it_is_going() {
        let going = Status::Active {
            bytes_done: 2_400_000,
            seconds_left: None,
        };
        let there = Status::Finished {
            at: SystemTime::now(),
        };
        let failed = Status::Failed {
            reason: "Zoë’s phone is away".into(),
        };
        let says = |statuses: &[&Status], has_phone, is_here| {
            let files: Vec<_> = statuses
                .iter()
                .map(|status| file((*status).clone()))
                .collect();
            let files: Vec<_> = files.iter().collect();
            state(&files, has_phone, is_here, None)
        };

        assert_eq!(
            says(&[&there, &Status::Asking, &Status::Waiting], true, true),
            "Say yes on your phone, then it goes"
        );
        assert_eq!(
            says(&[&there, &going, &Status::Waiting], true, true),
            "On its way"
        );
        assert_eq!(says(&[&there], true, true), "It’s there");
        assert_eq!(says(&[&there, &there], true, true), "They’re all there");
        // Whatever each file says, it's the phone being away that matters most.
        let away = "Away right now. Nothing is kept for later";
        assert_eq!(says(&[&failed], true, false), away);
        assert_eq!(says(&[&there, &Status::Asking], true, false), away);
        assert_eq!(says(&[&there], true, false), "It’s there");
        assert_eq!(
            says(&[&failed], false, false),
            "Connect one in SyncBridge first"
        );
        assert_eq!(says(&[&there, &failed], true, true), "Not everything went");
        assert_eq!(says(&[&failed], true, true), "It didn’t go");
        assert_eq!(says(&[&failed, &failed], true, true), "They didn’t go");

        // Nothing could be queued at all.
        assert_eq!(state(&[], true, true, None), "That can’t be sent");
        assert_eq!(
            state(&[], true, true, Some("Trip: it’s empty")),
            "Trip: it’s empty"
        );
    }

    #[test]
    fn the_window_grows_with_the_files_up_to_a_point() {
        assert_eq!(height(0), 116.);
        assert_eq!(height(1), 176.);
        assert_eq!(height(2), 232.);
        // More than four scroll.
        assert_eq!(height(4), height(9));
    }
}
