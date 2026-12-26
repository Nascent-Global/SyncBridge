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
use crate::app::PRESS_AGAIN;
use crate::screens::{FilesScreen, Whereabouts, how_much, waiting_text};
use crate::theme;
use crate::ui::{artwork, button, follow_reduce_motion, window_drag_area};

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
    /// From when it was asked to open, also while the window isn't there yet.
    is_open: bool,
    window: Option<AnyWindowHandle>,
    /// How tall the window is. That changes with how many files it shows.
    height: f32,
    /// The quit shortcut was pressed once, and has to be pressed again.
    asks_to_quit: bool,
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
            is_open: false,
            window: None,
            height: 0.,
            asks_to_quit: false,
            closing: None,
        }
    }

    /// Sends files and folders, and shows them in the small window. Right after starting, the Files
    /// screen lets them wait until it knows if the phone is here.
    pub fn send(&mut self, paths: Vec<PathBuf>, cx: &mut Context<Self>) {
        if !self.is_open {
            // What the last window showed is done with.
            self.handed.clear();
        }
        self.closing = None;
        // First, so that the window opens at the size it needs.
        let queued = self
            .files
            .update(cx, |files, cx| files.add_from_outside(&paths, cx));
        self.handed.extend(queued);
        self.open(cx);
        cx.notify();
    }

    /// Opens the window, or brings it forward if it's already open.
    fn open(&mut self, cx: &mut Context<Self>) {
        cx.activate(true);
        follow_reduce_motion(cx);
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

    pub fn window(&self) -> Option<AnyWindowHandle> {
        self.window
    }

    /// Asks for a second press of the quit shortcut, or stops asking (`background.rs`).
    pub fn hint_at_quitting(&mut self, show: bool, cx: &mut Context<Self>) {
        self.asks_to_quit = show;
        cx.notify();
    }

    /// The window is gone, whoever closed it. What's still on its way keeps going.
    pub fn window_closed(&mut self, closed: WindowId) {
        if self.window.map(|window| window.window_id()) == Some(closed) {
            self.forget();
        }
    }

    fn forget(&mut self) {
        self.handed.clear();
        self.is_open = false;
        self.window = None;
        self.asks_to_quit = false;
        self.closing = None;
    }

    /// Catches up with the Files screen, and closes once there's nothing left to show.
    fn follow(&mut self, cx: &mut Context<Self>) {
        if !self.is_open {
            return;
        }
        let files = self.files.read(cx);
        let had_files = !self.handed.is_empty();
        // What was taken off the list in the big window is gone here too.
        self.handed.retain(|id| files.transfer(*id).is_some());
        let mut shown = self.handed.iter().filter_map(|id| files.transfer(*id));
        let all_there = had_files && shown.all(Transfer::is_finished);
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
        let phone = files.has_phone().then(|| {
            // In here a short gap counts too, because it's what the files are waiting for.
            let whereabouts = if files.is_unsure() {
                Whereabouts::Looking
            } else {
                files.whereabouts()
            };
            (files.phone_name(), whereabouts)
        });
        let (title, state) = words(&handed, phone, files.send_problem());
        let state = if self.asks_to_quit {
            PRESS_AGAIN.into()
        } else {
            state
        };
        let is_moving = handed.iter().any(|file| !file.is_over());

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
                            .child(div().truncate().text_size(px(14.)).child(title))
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
        Status::Finished { .. } => format!("{}, it arrived", how_much(file)),
        Status::Failed { reason } => reason.clone(),
        _ => waiting_text(file).unwrap_or_default().into(),
    };
    let progress = matches!(file.status, Status::Active { .. }).then(|| file.progress());
    // As tall with a line as without, so the window keeps its size while a file goes.
    file_row(file, detail, progress).h(px(ROW_WITH_LINE))
}

/// The headline, which is about the phone, and the line under it, about everything in the window
/// together. `phone` is its name and whether it's here.
fn words(
    handed: &[&Transfer],
    phone: Option<(String, Whereabouts)>,
    problem: Option<&str>,
) -> (String, String) {
    let any = |wanted: fn(&Status) -> bool| handed.iter().any(|file| wanted(&file.status));
    let is_waiting = any(|status| *status == Status::Waiting);
    let is_done = handed.iter().all(|file| file.is_finished());
    let Some((name, whereabouts)) = phone else {
        let state = if handed.is_empty() {
            problem.unwrap_or("That can’t be sent")
        } else {
            "Connect one in SyncBridge first"
        };
        return ("No phone yet".into(), state.into());
    };
    let state = match (handed.len(), whereabouts) {
        (0, _) => problem.unwrap_or("That can’t be sent").into(),
        (1, _) if is_done => "It arrived".into(),
        (count, _) if is_done => format!("All {count} arrived"),
        // Whatever each file says, this is why.
        (_, Whereabouts::Away) => {
            return (
                format!("{name} is away"),
                "Nothing is kept for later".into(),
            );
        }
        (_, Whereabouts::Looking) if is_waiting => format!("Looking for {name}"),
        _ if any(|status| *status == Status::Asking) => {
            "Say yes on your phone, then it goes".into()
        }
        _ if is_waiting || any(|status| matches!(status, Status::Active { .. })) => {
            "On its way".into()
        }
        _ if any(|status| matches!(status, Status::Finished { .. })) => {
            "Not everything went".into()
        }
        (1, _) => "It didn’t go".into(),
        _ => "They didn’t go".into(),
    };
    (name, state)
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
        let name = || "Zoë’s phone".to_owned();
        let both = |statuses: &[&Status], phone: Option<Whereabouts>| {
            let files: Vec<_> = statuses
                .iter()
                .map(|status| file((*status).clone()))
                .collect();
            let files: Vec<_> = files.iter().collect();
            words(&files, phone.map(|phone| (name(), phone)), None)
        };
        let says = |statuses: &[&Status]| {
            let (title, state) = both(statuses, Some(Whereabouts::Here));
            assert_eq!(title, name());
            state
        };

        assert_eq!(
            says(&[&there, &Status::Asking, &Status::Waiting]),
            "Say yes on your phone, then it goes"
        );
        assert_eq!(says(&[&there, &going, &Status::Waiting]), "On its way");
        assert_eq!(says(&[&there]), "It arrived");
        assert_eq!(says(&[&there, &there]), "All 2 arrived");
        assert_eq!(says(&[&there, &failed]), "Not everything went");
        assert_eq!(says(&[&failed]), "It didn’t go");
        assert_eq!(says(&[&failed, &failed]), "They didn’t go");

        // Whatever each file says, it's the phone being away that matters most.
        let away = (
            "Zoë’s phone is away".to_owned(),
            "Nothing is kept for later".to_owned(),
        );
        let is_away = Some(Whereabouts::Away);
        assert_eq!(both(&[&failed], is_away), away);
        assert_eq!(both(&[&there, &Status::Asking], is_away), away);
        assert_eq!(both(&[&there], is_away), (name(), "It arrived".into()));

        // They wait until it's known whether the phone is here.
        let looking = Some(Whereabouts::Looking);
        assert_eq!(
            both(&[&Status::Waiting], looking).1,
            "Looking for Zoë’s phone"
        );
        assert_eq!(both(&[&failed], looking).1, "It didn’t go");

        let no_phone = both(&[&failed], None);
        assert_eq!(no_phone.0, "No phone yet");
        assert_eq!(no_phone.1, "Connect one in SyncBridge first");

        // Nothing could be queued at all.
        let nothing = |problem| words(&[], Some((name(), Whereabouts::Here)), problem).1;
        assert_eq!(nothing(None), "That can’t be sent");
        assert_eq!(nothing(Some("Trip: it’s empty")), "Trip: it’s empty");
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
