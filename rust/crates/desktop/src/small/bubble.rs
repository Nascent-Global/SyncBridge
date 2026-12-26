//! A bubble under the menu bar icon, when the phone sends a file. It asks, shows the file
//! arriving, and says where it went. The big window stays as it is.

use std::time::Duration;

use gpui::{
    AnyWindowHandle, Bounds, Context, Div, Entity, Stateful, Subscription, Task, Window,
    WindowBackgroundAppearance, WindowBounds, WindowId, WindowKind, WindowOptions, div, point,
    prelude::*, px, size, svg,
};
use syncbridge_core::{Status, Transfer};

use super::{ROW, ROW_WITH_LINE, file_row, how_far, wide};
use crate::app::PRESS_AGAIN;
use crate::screens::{FilesScreen, how_much, short};
use crate::tray::IconPlace;
use crate::ui::{button, follow_reduce_motion, icon, primary_button};
use crate::{background, theme};

const WIDTH: f32 = 300.;
/// The point at the top, which shows what the bubble belongs to.
const TAIL: (f32, f32) = (18., 8.);
const ROUND: f32 = 18.;
const PADDING: f32 = 14.;
/// How close it comes to the sides of the screen.
const FROM_EDGE: f32 = 12.;
/// How long it stays once there's nothing left to do.
const STAYS: Duration = Duration::from_secs(4);

pub struct Bubble {
    files: Entity<FilesScreen>,
    /// The file it's about. `None` while it's closed.
    file: Option<u64>,
    /// From when it was asked to open, also while the window isn't there yet.
    is_open: bool,
    window: Option<AnyWindowHandle>,
    /// How tall the window is. That changes with what the bubble says.
    height: f32,
    /// Where the tail points, from the left of the window.
    tail: f32,
    /// The pointer is on it, so someone may be reading or about to click.
    is_hovered: bool,
    /// The quit shortcut was pressed once, and has to be pressed again.
    asks_to_quit: bool,
    /// Waiting to close. It gives up when there's something new to say.
    closing: Option<Task<()>>,
    _watching: Subscription,
}

/// What the bubble says about a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Says {
    /// The phone is waiting for an answer.
    Asking,
    Arriving,
    Saved,
    Failed,
}

impl Says {
    fn about(file: &Transfer) -> Self {
        match file.status {
            Status::Waiting | Status::Asking => Says::Asking,
            Status::Active { .. } => Says::Arriving,
            Status::Finished { .. } => Says::Saved,
            Status::Failed { .. } => Says::Failed,
        }
    }

    /// Whether the bubble goes away by itself. Something that went wrong stays until someone has
    /// seen it, and nothing goes away under the pointer.
    fn leaves(self, is_hovered: bool) -> bool {
        self == Says::Saved && !is_hovered
    }

    /// How tall the bubble is, without its tail.
    fn height(self) -> f32 {
        let inside = match self {
            // The two buttons are under the file.
            Says::Asking => ROW + 12. + 32.,
            Says::Arriving => ROW_WITH_LINE,
            Says::Saved | Says::Failed => ROW,
        };
        // And the line around it.
        inside + PADDING * 2. + 2.
    }

    /// The line under the file's name.
    fn detail(self, file: &Transfer, phone: &str) -> String {
        match (self, &file.status) {
            (Says::Asking, _) => format!("{} from {phone}", how_much(file)),
            (Says::Arriving, _) => how_far(file).unwrap_or_default(),
            (Says::Saved, _) => {
                let folder = file.path.as_ref().and_then(|path| path.parent());
                match folder {
                    Some(folder) => format!("Saved in {}", short(folder)),
                    None => "Saved".into(),
                }
            }
            (Says::Failed, Status::Failed { reason }) => reason.clone(),
            (Says::Failed, _) => String::new(),
        }
    }
}

impl Bubble {
    pub fn new(files: Entity<FilesScreen>, cx: &mut Context<Self>) -> Self {
        Self {
            _watching: cx.observe(&files, |this, _, cx| this.follow(cx)),
            files,
            file: None,
            is_open: false,
            window: None,
            height: 0.,
            tail: 0.,
            is_hovered: false,
            asks_to_quit: false,
            closing: None,
        }
    }

    /// Opens under the icon to ask about the file that the phone offers, or to show it arriving
    /// when files are taken without asking. If it's already open, a question takes the place of
    /// what it said, and anything new takes the place of a file that's over.
    pub fn show(&mut self, icon: IconPlace, cx: &mut Context<Self>) {
        let files = self.files.read(cx);
        let Some(news) = files.news().cloned() else {
            return;
        };
        if self.is_open {
            let shown = self.file.and_then(|id| files.transfer(id));
            if shown.is_none_or(Transfer::is_over) {
                self.file = Some(news.id);
            }
            return self.follow(cx);
        }
        let mut screens = cx.displays().into_iter();
        let screen = screens.find(|screen| u64::from(screen.id()) == u64::from(icon.screen));
        let Some(screen) = screen else {
            // Asked in the big window instead, as it is without a bubble.
            return background::ask_in_window(cx);
        };

        follow_reduce_motion(cx);
        let (left, tail) = under(icon.middle, screen.bounds().size.width / px(1.));
        self.file = Some(news.id);
        self.height = TAIL.1 + Says::about(&news).height();
        self.tail = tail;
        self.is_open = true;
        let bounds = Bounds::new(
            point(px(left), px(icon.bottom + 2.)),
            size(px(WIDTH), px(self.height)),
        );
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: None,
            // Whatever the person is doing, they can go on with it.
            focus: false,
            kind: WindowKind::PopUp,
            is_movable: false,
            is_resizable: false,
            is_minimizable: false,
            display_id: Some(screen.id()),
            // Only the bubble's own shape is drawn.
            window_background: WindowBackgroundAppearance::Transparent,
            app_id: Some("com.nascent.syncbridge".into()),
            ..Default::default()
        };
        let bubble = cx.entity();
        let opening = cx.open_window(options, move |window, cx| {
            plain_window();
            bubble.update(cx, |bubble, cx| {
                bubble.window = Some(window.window_handle());
                // The file may have gone away in the meantime.
                bubble.follow(cx);
            });
            bubble
        });
        cx.spawn(async move |this, cx| {
            if opening.await.is_err() {
                let _ = this.update(cx, |this, _| this.forget());
                cx.update(background::ask_in_window);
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

    /// The window is gone, whoever closed it.
    pub fn window_closed(&mut self, closed: WindowId) {
        if self.window.map(|window| window.window_id()) == Some(closed) {
            self.forget();
        }
    }

    fn forget(&mut self) {
        self.file = None;
        self.is_open = false;
        self.window = None;
        self.is_hovered = false;
        self.asks_to_quit = false;
        self.closing = None;
    }

    /// Catches up with the Files screen: which file to show, and whether it's time to go.
    fn follow(&mut self, cx: &mut Context<Self>) {
        if !self.is_open {
            return;
        }
        let files = self.files.read(cx);
        let shown = |file: Option<u64>| file.and_then(|id| files.transfer(id));
        // A question goes first, because the phone is waiting. Otherwise the bubble stays with
        // its file to the end, and after that with one that's still arriving.
        if let Some(offer) = files.offer() {
            self.file = Some(offer.id);
        } else if shown(self.file).is_none() {
            self.file = files.arriving().map(|file| file.id);
        }
        match shown(self.file).map(Says::about) {
            // Declined or stopped, and nothing else is coming.
            None => self.close(cx),
            Some(says) if says.leaves(self.is_hovered) => self.close_soon(cx),
            Some(_) => self.closing = None,
        }
        cx.notify();
    }

    fn close(&mut self, cx: &mut Context<Self>) {
        self.closing = None;
        // While it's still opening there's nothing to close. `follow` runs again once it's there.
        if let Some(window) = self.window {
            super::close(window, cx);
        }
    }

    /// Leaves what it says up for a few seconds.
    fn close_soon(&mut self, cx: &mut Context<Self>) {
        if self.closing.is_some() {
            return;
        }
        self.closing = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(STAYS).await;
            let _ = this.update(cx, |this, cx| {
                this.closing = None;
                this.done(cx);
            });
        }));
    }

    /// Done with this file. Another one may still be arriving.
    fn done(&mut self, cx: &mut Context<Self>) {
        self.file = None;
        self.follow(cx);
    }

    fn hover(&mut self, is_hovered: bool, cx: &mut Context<Self>) {
        self.is_hovered = is_hovered;
        self.follow(cx);
    }

    fn answer(&mut self, accept: bool, cx: &mut Context<Self>) {
        self.files.update(cx, |files, cx| files.answer(accept, cx));
    }

    fn stop(&mut self, id: u64, cx: &mut Context<Self>) {
        self.files.update(cx, |files, cx| files.remove(id, cx));
    }
}

impl Render for Bubble {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = theme::light();
        let files = self.files.read(cx);
        let bubble = div()
            .id("bubble")
            .size_full()
            .text_size(px(13.))
            .text_color(theme.text)
            .on_hover(cx.listener(|this, hovered, _, cx| this.hover(*hovered, cx)));
        // Between a file going away and the window closing, there's nothing to say.
        let Some(file) = self.file.and_then(|id| files.transfer(id)).cloned() else {
            return bubble;
        };
        let says = Says::about(&file);
        let detail = if self.asks_to_quit {
            PRESS_AGAIN.into()
        } else {
            says.detail(&file, &files.phone_name())
        };

        // The window is as tall as what's in it. It keeps its top, so it stays under the icon.
        let height = TAIL.1 + says.height();
        if height != self.height {
            self.height = height;
            window.resize(size(px(WIDTH), px(height)));
        }

        let progress = (says == Says::Arriving).then(|| file.progress());
        let row = file_row(&file, detail, progress);
        // The line around it keeps it apart from a white window behind it.
        let card = div()
            .h(px(says.height()))
            .p(px(PADDING))
            .rounded(px(ROUND))
            .border_1()
            .border_color(theme.line)
            .bg(theme.pane);
        let card = match says {
            Says::Asking => card.child(row).child(
                div()
                    .mt(px(12.))
                    .flex()
                    .gap(px(8.))
                    .child(
                        wide(button("No thanks"))
                            .on_click(cx.listener(|this, _, _, cx| this.answer(false, cx))),
                    )
                    .child(
                        wide(primary_button("Take it"))
                            .on_click(cx.listener(|this, _, _, cx| this.answer(true, cx))),
                    ),
            ),
            Says::Arriving => {
                let id = file.id;
                card.child(row.child(
                    stop_button().on_click(cx.listener(move |this, _, _, cx| this.stop(id, cx))),
                ))
            }
            Says::Saved => card.child(row.children(file.path.clone().map(|path| {
                button("Show").on_click(cx.listener(move |this, _, _, cx| {
                    cx.reveal_path(&path);
                    this.close(cx);
                }))
            }))),
            // It stays until it's dismissed, so there's a cross to do that with.
            Says::Failed => card.child(
                row.child(stop_button().on_click(cx.listener(|this, _, _, cx| this.done(cx)))),
            ),
        };

        bubble
            .relative()
            .pt(px(TAIL.1))
            .child(card)
            // After the card and a little into it, so the card's line doesn't cut it off.
            .child(
                svg()
                    .data(br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 18 8"><path d="M0 8L7.2 1.1Q9-.6 10.8 1.1L18 8Z"/></svg>"#)
                    .absolute()
                    .top(px(1.5))
                    .left(px(self.tail - TAIL.0 / 2.))
                    .w(px(TAIL.0))
                    .h(px(TAIL.1))
                    .text_color(theme.pane),
            )
    }
}

/// macOS draws a shadow and a faint edge around the whole window. For the bubble that includes
/// the empty strip beside the tail, where it shows as a see-through frame. The bubble has a line
/// of its own around it, so the system's is turned off.
#[cfg(target_os = "macos")]
fn plain_window() {
    use objc2::runtime::AnyObject;
    use objc2_foundation::NSRect;

    // SAFETY: `sharedApplication`, `windows` and `count` take nothing. `objectAtIndex:` gets an
    // index below `count`. `frame` returns a rectangle, and `setHasShadow:` takes yes or no.
    unsafe {
        let app: *mut AnyObject = objc2::msg_send![objc2::class!(NSApplication), sharedApplication];
        let windows: *mut AnyObject = objc2::msg_send![app, windows];
        if windows.is_null() {
            return;
        }
        let count: usize = objc2::msg_send![windows, count];
        for index in 0..count {
            let window: *mut AnyObject = objc2::msg_send![windows, objectAtIndex: index];
            let frame: NSRect = objc2::msg_send![window, frame];
            // No other window of the app is this wide.
            if (frame.size.width - f64::from(WIDTH)).abs() < 0.5 {
                let _: () = objc2::msg_send![window, setHasShadow: false];
            }
        }
    }
}

#[cfg(not(target_os = "macos"))]
fn plain_window() {}

/// Where the bubble goes on a screen that's `screen` wide, for an icon whose middle is at
/// `icon`: its left edge, and where its tail points, from that edge. The bubble hangs in the
/// middle under the icon, unless that would push it off the screen.
fn under(icon: f32, screen: f32) -> (f32, f32) {
    let left = (icon - WIDTH / 2.)
        .min(screen - WIDTH - FROM_EDGE)
        .max(FROM_EDGE);
    // Not into the round corners.
    let reach = ROUND + TAIL.0 / 2.;
    (left, (icon - left).clamp(reach, WIDTH - reach))
}

/// The small cross that stops a file, or takes away what went wrong with it.
fn stop_button() -> Stateful<Div> {
    let theme = theme::light();

    div()
        .id("stop")
        .flex_none()
        .size(px(26.))
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .cursor_pointer()
        .hover(|button| button.bg(theme.control))
        .child(icon("close", theme.text).size(px(14.)))
}

#[cfg(test)]
mod tests {
    use std::time::SystemTime;

    use syncbridge_core::Direction;

    use super::*;

    fn file(files: Option<u32>, status: Status) -> Transfer {
        Transfer {
            id: 0,
            name: "Beach.jpg".into(),
            size: 3_800_000,
            files,
            direction: Direction::FromPhone,
            status,
            path: Some("/Users/zoe/Downloads/SyncBridge/Beach.jpg".into()),
        }
    }

    #[test]
    fn says_what_is_happening_to_the_file() {
        let says = |file: &Transfer| {
            let says = Says::about(file);
            (says, says.detail(file, "Zoë’s phone"))
        };
        let asking = |text: &str| (Says::Asking, text.to_owned());
        assert_eq!(
            says(&file(None, Status::Asking)),
            asking("3.8 MB from Zoë’s phone")
        );
        assert_eq!(
            says(&file(Some(3), Status::Asking)),
            asking("3 files, 3.8 MB from Zoë’s phone")
        );

        let arriving = Status::Active {
            bytes_done: 2_400_000,
            seconds_left: None,
        };
        assert_eq!(
            says(&file(None, arriving)),
            (Says::Arriving, "2.4 MB of 3.8 MB".into())
        );

        let saved = Status::Finished {
            at: SystemTime::now(),
        };
        assert_eq!(
            says(&file(None, saved.clone())),
            (Says::Saved, "Saved in Downloads/SyncBridge".into())
        );
        let nowhere = Transfer {
            path: None,
            ..file(None, saved)
        };
        assert_eq!(says(&nowhere), (Says::Saved, "Saved".into()));

        let failed = Status::Failed {
            reason: "Zoë’s phone stopped it".into(),
        };
        assert_eq!(
            says(&file(None, failed)),
            (Says::Failed, "Zoë’s phone stopped it".into())
        );
    }

    #[test]
    fn only_goes_away_when_nobody_needs_it() {
        assert!(Says::Saved.leaves(false));
        // The pointer is on it.
        assert!(!Says::Saved.leaves(true));
        // Someone has to see what went wrong, and the phone waits for an answer.
        for says in [Says::Failed, Says::Asking, Says::Arriving] {
            assert!(!says.leaves(false) && !says.leaves(true), "{says:?}");
        }
    }

    #[test]
    fn hangs_under_the_icon_and_stays_on_the_screen() {
        // With room on both sides, its middle is under the icon's.
        assert_eq!(under(700., 1512.), (550., 150.));
        // Near the right edge it stops short, and the tail still points at the icon.
        assert_eq!(under(1400., 1512.), (1200., 200.));
        // The tail stays clear of the corners.
        assert_eq!(under(1505., 1512.), (1200., 273.));
        assert_eq!(under(5., 1512.), (12., 27.));
    }
}
