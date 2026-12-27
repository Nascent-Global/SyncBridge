//! The panel under the menu bar icon: what people need day to day, without the big window. The
//! phone on top with "Ring my phone", a row of four icons for Files, Clipboard, Alerts and Remote,
//! the chosen part, and "Open SyncBridge", "Settings" and "Quit" at the bottom.
//!
//! It's the bubble that already hangs from the icon, grown. Unlike the bubble it takes the
//! keyboard, because someone opened it: it closes on Esc and on a click anywhere else, and the
//! keyboard is then back where it was, because SyncBridge never came to the front for it.
//!
//! Nothing here decides anything about files, copies, alerts or the remote. Every control calls
//! what the big window's same control calls, on the same screens, which live outside any window.
//! So the two can't come apart.
//!
//! A question from the phone sits above the row of icons while the panel is open. While it's
//! closed, the bubble asks as before. A question pushes down what's under it, and takes it back
//! up when it leaves. So whenever that changes, the whole panel takes no press for half a second:
//! see `takes_presses`. Nothing looks different for it. What's under the pointer still lights up,
//! and half a second is too short to dim anything for.
//!
//! On Windows the icon is beside the clock at the bottom, so the same panel opens upwards from
//! it, as what Windows calls a flyout: no tail, corners of 8, 12 from the edges, and the same
//! rules for the keyboard and for a click anywhere else. It grows upwards when a question comes.
//!
//! Where nothing can hang from an icon, as on Linux, the same panel is a small window of its own,
//! with a bar that the app draws. That one stays until it's closed, and a question that's in it
//! then waits there and on the Files screen: closing it is someone's answer for now.

use std::time::{Duration, Instant, SystemTime};

use gpui::{
    AnyWindowHandle, App, Bounds, Context, DispatchPhase, Div, Entity, ExternalPaths, FocusHandle,
    Focusable, KeyDownEvent, MouseDownEvent, Role, SharedString, Subscription, Task, Window,
    WindowBackgroundAppearance, WindowBounds, WindowDecorations, WindowId, WindowKind,
    WindowOptions, canvas, div, point, prelude::*, px, relative, size,
};
use syncbridge_core::{Clip, Direction, Phone, Status, Transfer, format};

use super::bubble::{PADDING, TAIL, count_lines, hangs, plain_window, under};
use super::{ROW, file_row, how_far, wide};
use crate::alerts::{battery_says, is_low};
use crate::app::{SyncBridge, wake_pointer};
use crate::background;
use crate::permissions::Known;
use crate::remote;
use crate::screens::permissions::{Says, does_button};
use crate::screens::{
    ALERTS_SWITCH, ClipboardScreen, FilesScreen, NotificationsScreen, Question, READABLE_AFTER,
    RingButton, Screen, TRUST_FIRST, Whereabouts, control_switch, control_title, file_art,
    how_much, macos_says, may_it_control, may_it_open, readable, saved_in, show_file,
    system_stands, waiting_text,
};
use crate::theme::{self, Theme};
use crate::tray::{IconPlace, TrayPlace};
use crate::ui::{
    artwork, button, drawn_battery, focus_of, follow_reduce_motion, follow_tab, follow_window,
    icon, laptop_showing, on, primary_button, progress_line, ring_inside, round_button, round_word,
    row_button, stands, switch_in, window_drag_area,
};

/// How wide it is under the icon, like the bubble, and as a window of its own.
const WIDTH: f32 = 320.;
const OWN_WIDTH: f32 = 348.;
/// The bar that the app draws on a window of its own, with the line under it.
const BAR: f32 = 36. + 1.;
/// The phone on top, the row of icons, the chosen part, and what's at the bottom, each with the
/// room above it. Every part is as high as the others, so nothing moves when the part changes.
const HEAD: f32 = 44.;
const ROW_OF_PARTS: f32 = 12. + 48.;
const PART: f32 = 232.;
const FOOT: f32 = 12. + 1. + 12. + 28.;
/// Without a phone: the button that leads to the code, with the room above it.
const CONNECT: f32 = 14. + 32.;
/// How many files, copies and alerts a part has room for.
const MOST: usize = 3;
/// A click on the icon this soon after a click outside closed the panel was that same click.
const SAME_CLICK: Duration = Duration::from_millis(300);
/// How often to look whether the mouse button was let go, and to follow the remote's pointer.
const LOOK_EVERY: Duration = Duration::from_millis(33);

/// Who opens the panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpenedBy {
    /// Someone clicked the icon, or chose "Open the panel". It has the keyboard.
    Person,
    /// A question from the phone, where no bubble can ask. Whatever someone is typing goes on
    /// where it was.
    Question,
}

/// Where the panel opens.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PanelPlace {
    /// Hanging from the icon in the menu bar, with its tail at the icon.
    Under(IconPlace),
    /// Upwards from the icon beside the clock on Windows, without a tail.
    Above(TrayPlace),
    /// A small window of its own, wherever the desktop puts it.
    Window,
}

impl PanelPlace {
    /// Whether it belongs to the icon: it closes on a click anywhere else, and a click on the
    /// icon closes it too. A window of its own stays.
    fn is_at_icon(self) -> bool {
        !matches!(self, PanelPlace::Window)
    }
}

/// How far the panel on Windows stays from the taskbar and from the edge of the screen.
const FROM_TASKBAR: f32 = 12.;

/// Where the panel goes on Windows, as left, top, right and bottom in pixels of the whole
/// desktop: `width` and `height` points big, on a screen where a point is `scale` pixels. It's
/// against the taskbar, in line with the icon, and never off the part of the screen that the
/// taskbar leaves free. Where nothing says on which side the taskbar is, as when it hides
/// itself, it counts as the bottom, where Windows puts it.
fn above(tray: TrayPlace, scale: f32, width: f32, height: f32) -> Option<[i32; 4]> {
    if !(scale.is_finite() && scale > 0.) {
        return None;
    }
    let pixels = |points: f32| (points * scale).round() as i32;
    let (wide, tall, away) = (pixels(width), pixels(height), pixels(FROM_TASKBAR));
    let [left, top, right, bottom] = tray.free;
    let (left, top, right, bottom) = (left + away, top + away, right - away, bottom - away);
    // In line with the icon, as far as there's room.
    let along = |icon_from: i32, icon_to: i32, size: i32, from: i32, to: i32| {
        let middle = icon_from.saturating_add(icon_to) / 2;
        (middle - size / 2).min(to - size).max(from)
    };
    let [whole_left, whole_top, whole_right, _] = tray.whole;
    let (x, y) = if tray.free[1] > whole_top {
        // The taskbar is at the top.
        (along(tray.icon[0], tray.icon[2], wide, left, right), top)
    } else if tray.free[0] > whole_left {
        (left, along(tray.icon[1], tray.icon[3], tall, top, bottom))
    } else if tray.free[2] < whole_right {
        (
            right - wide,
            along(tray.icon[1], tray.icon[3], tall, top, bottom),
        )
    } else {
        let x = along(tray.icon[0], tray.icon[2], wide, left, right);
        (x, (bottom - tall).max(top))
    };
    Some([x, y, x + wide, y + tall])
}

/// The four parts, in the order of the sidebar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Part {
    Files,
    Clipboard,
    Alerts,
    Remote,
}

impl Part {
    const ALL: [Part; 4] = [Part::Files, Part::Clipboard, Part::Alerts, Part::Remote];

    /// The screen of the big window that this is a part of. Its name and icon are that one's.
    fn screen(self) -> Screen {
        match self {
            Part::Files => Screen::Files,
            Part::Clipboard => Screen::Clipboard,
            Part::Alerts => Screen::Notifications,
            Part::Remote => Screen::Remote,
        }
    }

    /// Where an arrow key, Home or End leads from here. The row doesn't go round: at its ends
    /// the arrows stop, so it's plain where it ends.
    fn after(self, key: &str) -> Option<Part> {
        let place = Self::ALL.iter().position(|part| *part == self)?;
        match key {
            "left" => Self::ALL.get(place.checked_sub(1)?).copied(),
            "right" => Self::ALL.get(place + 1).copied(),
            "home" => Some(Self::ALL[0]),
            "end" => Self::ALL.last().copied(),
            _ => None,
        }
    }
}

/// What happens when the panel loses the keyboard, which is how a click anywhere else shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Lost {
    /// It's a window of its own, which stays like any other.
    Stay,
    /// Nothing is pressed: another app came to the front. It closes.
    Close,
    /// A mouse button is down somewhere else. That's a click, or files picked up to be dropped
    /// here: which of them shows when the button is let go.
    WaitForRelease,
}

fn after_losing_keyboard(hangs_from_icon: bool, mouse_is_down: bool) -> Lost {
    match (hangs_from_icon, mouse_is_down) {
        (false, _) => Lost::Stay,
        (true, false) => Lost::Close,
        (true, true) => Lost::WaitForRelease,
    }
}

/// The part that shows when the panel comes up. A question brings it up unasked, with other
/// people maybe looking on, so it never comes up on what was copied or on the phone's
/// notifications then.
fn part_on_opening(by: OpenedBy, last: Part) -> Part {
    match by {
        OpenedBy::Person => last,
        OpenedBy::Question => Part::Files,
    }
}

/// What a click on the icon, or "Open the panel" in a plain menu, does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Asked {
    Open,
    /// Only under the icon, where it's in front of everything and plain to see.
    Close,
    /// It's a window of its own, which may be behind others.
    ComeForward,
    /// The click that closed it a moment ago.
    Nothing,
}

/// `hangs` is whether the open panel hangs from the icon. `None` if it isn't open.
pub fn when_asked_for(hangs: Option<bool>, closed_ago: Option<Duration>) -> Asked {
    match hangs {
        Some(true) => Asked::Close,
        Some(false) => Asked::ComeForward,
        None if may_open(closed_ago) => Asked::Open,
        None => Asked::Nothing,
    }
}

/// What decides where everything under the phone's line is: the question above the row of
/// icons, and how tall all of it is.
type Shape = (Option<Question>, f32);

/// Whether what's in the panel has just moved under the pointer. `before` is `None` when it's
/// drawn for the first time: then only a question counts, because that may have opened it.
fn has_moved(before: Option<Shape>, now: Shape) -> bool {
    match before {
        Some(before) => before != now,
        None => now.0.is_some(),
    }
}

/// Whether a press counts, this long after what's in the panel last moved. A question that
/// comes, leaves, makes room for the next one or grows by a line moves everything under it, so
/// a press right then was meant for what was there before: the second click of a double click
/// on "No thanks" would otherwise flip the switch that came up under it. `None`: nothing has
/// moved since it opened.
fn takes_presses(since_moved: Option<Duration>) -> bool {
    since_moved.is_none_or(|since| since >= READABLE_AFTER)
}

/// Whether an answer counts: only for the question that's there, and only once it has stood
/// still. The keyboard gets here too, which the panel's own guard doesn't see.
fn may_answer(is_asked: bool, since_moved: Option<Duration>) -> bool {
    is_asked && takes_presses(since_moved)
}

/// Where the keyboard goes when the panel closes: back to the window of SyncBridge that had it,
/// if someone closed the panel by hand. After a click somewhere else it's already where that
/// click put it.
fn keyboard_goes_to<T>(closed_by_hand: bool, had_it: Option<T>) -> Option<T> {
    had_it.filter(|_| closed_by_hand)
}

/// Whether a click on the icon opens the panel. Not when that same click just closed it.
fn may_open(closed_ago: Option<Duration>) -> bool {
    closed_ago.is_none_or(|ago| ago >= SAME_CLICK)
}

/// The line under a question that says how many more wait.
fn more_wait(more: usize) -> Option<String> {
    match more {
        0 => None,
        1 => Some("1 more is waiting for its answer".into()),
        more => Some(format!("{more} more are waiting for their answers")),
    }
}

/// How tall everything in the panel is, without what's around it. `question` is how tall the
/// question is, if there's one.
fn height_inside(has_phone: bool, question: Option<f32>) -> f32 {
    if has_phone {
        HEAD + question.unwrap_or(0.) + ROW_OF_PARTS + PART + FOOT
    } else {
        HEAD + CONNECT + FOOT
    }
}

/// What a file's row says under its name, in the bubble's words, and whether that's something
/// that went wrong.
fn about_file(file: &Transfer) -> (String, bool) {
    match &file.status {
        Status::Failed { reason } => (reason.clone(), true),
        Status::Active { .. } => (how_far(file).unwrap_or_default(), false),
        Status::Finished { .. } if file.direction == Direction::FromPhone => {
            (saved_in(file), false)
        }
        Status::Finished { .. } => ("It arrived".into(), false),
        Status::Waiting | Status::Asking => (waiting_text(file).unwrap_or_default().into(), false),
    }
}

pub struct Panel {
    app: Entity<SyncBridge>,
    files: Entity<FilesScreen>,
    clipboard: Entity<ClipboardScreen>,
    notifications: Entity<NotificationsScreen>,
    known: Entity<Known>,
    part: Part,
    /// From when it was asked to open, also while the window isn't there yet.
    place: Option<PanelPlace>,
    window: Option<AnyWindowHandle>,
    /// How tall the window is. That changes with a question.
    height: f32,
    /// Where the tail points, from the left of the window.
    tail: f32,
    /// On Windows: how many pixels a point is on the screen that the panel is on.
    scale: f32,
    /// When a click outside last closed it.
    closed: Option<Instant>,
    /// Waiting for the mouse button to be let go, after it went down somewhere else.
    releasing: Option<Task<()>>,
    /// Follows the remote's pointer while the phone moves it.
    following: Option<Task<()>>,
    /// How it was last drawn, and when that last changed: see `takes_presses`.
    shape: Option<Shape>,
    moved: Option<Instant>,
    /// The window of SyncBridge that had the keyboard when the panel opened, and whether
    /// someone closed the panel by hand.
    came_from: Option<AnyWindowHandle>,
    closed_by_hand: bool,
    /// The window's own, and the row of icons, which is one stop for Tab.
    focus: FocusHandle,
    row: FocusHandle,
    _watching: Vec<Subscription>,
}

impl Focusable for Panel {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Panel {
    pub fn new(app: Entity<SyncBridge>, cx: &mut Context<Self>) -> Self {
        let read = app.read(cx);
        let (files, clipboard) = (read.files.clone(), read.clipboard.clone());
        let (notifications, known) = (read.notifications.clone(), read.known());
        // It shows what the screens know, so it's drawn again whenever one of them changes.
        let watching = vec![
            cx.observe(&app, |_, _, cx| cx.notify()),
            cx.observe(&files, |this, _, cx| this.follow(cx)),
            cx.observe(&clipboard, |_, _, cx| cx.notify()),
            cx.observe(&notifications, |_, _, cx| cx.notify()),
            cx.observe(&known, |_, _, cx| cx.notify()),
        ];
        Self {
            app,
            files,
            clipboard,
            notifications,
            known,
            part: Part::Files,
            place: None,
            window: None,
            height: 0.,
            tail: 0.,
            scale: 1.,
            closed: None,
            releasing: None,
            following: None,
            shape: None,
            moved: None,
            came_from: None,
            closed_by_hand: false,
            focus: cx.focus_handle(),
            row: cx.focus_handle(),
            _watching: watching,
        }
    }

    pub fn is_open(&self) -> bool {
        self.place.is_some()
    }

    /// What a click on the icon, or "Open the panel", does right now. A click on the icon
    /// doesn't open it when that same click just closed it: the click took the keyboard away
    /// first, which is a click somewhere else.
    pub fn when_asked_for(&self) -> Asked {
        let hangs = self.place.map(PanelPlace::is_at_icon);
        when_asked_for(hangs, self.closed.map(|closed| closed.elapsed()))
    }

    /// Opens it at this place, with the keyboard on the row of icons. If it's open already, it
    /// comes to the front.
    pub fn open(&mut self, place: PanelPlace, by: OpenedBy, cx: &mut Context<Self>) {
        if self.window.is_some() {
            return self.come_forward(by, cx);
        }
        if self.is_open() {
            return;
        }
        self.part = part_on_opening(by, self.part);
        // Whoever has the keyboard in SyncBridge gets it back when this is closed by hand.
        let in_front = cx.active_window();
        self.came_from = in_front.filter(|window| {
            let has_keyboard = window.update(cx, |_, window, _| window.is_window_active());
            has_keyboard.unwrap_or(false)
        });
        self.closed_by_hand = false;
        let takes_keyboard = by == OpenedBy::Person;
        follow_reduce_motion(cx);
        // On Windows it opens above the icon, on the screen that the icon is on. If that
        // screen is gone, or nothing sensible comes of what Windows said, it's a window of
        // its own instead.
        let on_windows = match place {
            PanelPlace::Above(tray) => self.above_tray(tray, cx),
            _ => None,
        };
        let place = match (place, on_windows) {
            (PanelPlace::Above(_), None) => PanelPlace::Window,
            (place, _) => place,
        };
        self.height = self.height_around(place, height_inside(true, None));
        let (bounds, display, kind) = match place {
            PanelPlace::Above(_) => {
                let Some((bounds, screen)) = on_windows else {
                    return;
                };
                (bounds, Some(screen), WindowKind::PopUp)
            }
            PanelPlace::Under(icon) => {
                let mut screens = cx.displays().into_iter();
                let on_it = screens.find(|screen| u64::from(screen.id()) == u64::from(icon.screen));
                let Some(screen) = on_it else {
                    // The icon is on a screen that's gone. The big window is always there.
                    return background::open_window(cx);
                };
                let (left, tail) = under(icon.middle, screen.bounds().size.width / px(1.));
                self.tail = tail;
                let corner = point(px(left), px(icon.bottom + 2.));
                let bounds = Bounds::new(corner, size(px(WIDTH), px(self.height)));
                (bounds, Some(screen.id()), WindowKind::PopUp)
            }
            PanelPlace::Window => {
                let size = size(px(OWN_WIDTH), px(self.height));
                (Bounds::centered(None, size, cx), None, WindowKind::Normal)
            }
        };
        self.place = Some(place);
        let hangs = place.is_at_icon();
        let has_tail = matches!(place, PanelPlace::Under(_));
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: None,
            // When someone opened it, it has the keyboard.
            focus: takes_keyboard,
            kind,
            is_movable: !hangs,
            is_resizable: false,
            is_minimizable: false,
            display_id: display,
            // Only the panel's own shape is drawn.
            window_background: WindowBackgroundAppearance::Transparent,
            // A window of its own has a bar that the app draws, because not every desktop
            // draws one.
            window_decorations: (!hangs).then_some(WindowDecorations::Client),
            app_id: Some("com.nascent.syncbridge".into()),
            ..Default::default()
        };
        let panel = cx.entity();
        let opening = cx.open_window(options, move |window, cx| {
            if has_tail {
                plain_window();
            }
            panel.update(cx, |panel, cx| {
                panel.window = Some(window.window_handle());
                follow_window(panel, window, cx);
                // The keyboard starts on the row of icons, and never on an answer.
                window.focus(&panel.row, cx);
                cx.observe_window_activation(window, |panel, window, cx| {
                    if window.is_window_active() {
                        panel.releasing = None;
                    } else {
                        panel.lost_keyboard(cx);
                    }
                })
                .detach();
                panel.follow(cx);
            });
            panel
        });
        cx.spawn(async move |this, cx| {
            if opening.await.is_err() {
                let _ = this.update(cx, |this, _| this.forget());
                cx.update(background::open_window);
            }
        })
        .detach();
    }

    /// It's open already, and is asked for again. Under the icon it's in front of everything.
    /// As a window of its own it may be behind others, and comes to the front. All that can be
    /// done for that is to make it the window that has the keyboard.
    fn come_forward(&mut self, by: OpenedBy, cx: &mut Context<Self>) {
        let Some(window) = self.window else { return };
        let is_in_front = window.update(cx, |_, window, _| window.is_window_active());
        if is_in_front.unwrap_or(false) {
            return;
        }
        self.part = part_on_opening(by, self.part);
        cx.notify();
        let _ = window.update(cx, |_, window, _| window.activate_window());
    }

    /// A question from the phone came while it's open. It's above the row of icons by itself.
    /// A window of its own that's behind others comes forward for it.
    pub fn question_came(&mut self, cx: &mut Context<Self>) {
        if matches!(self.place, Some(PanelPlace::Window)) {
            self.come_forward(OpenedBy::Question, cx);
        }
    }

    /// macOS doesn't let the phone control this computer yet. The line that says so, with its
    /// button, is on Remote.
    pub fn show_remote(&mut self, cx: &mut Context<Self>) {
        self.choose(Part::Remote, cx);
    }

    /// The window is gone, whoever closed it.
    /// True if it was the panel's.
    pub fn window_closed(&mut self, closed: WindowId, cx: &mut Context<Self>) -> bool {
        let was_this = self.window.map(|window| window.window_id()) == Some(closed);
        if was_this {
            let back = keyboard_goes_to(self.closed_by_hand, self.came_from);
            self.forget();
            // If that window is gone too, there's nothing to give it back to.
            if let Some(back) = back {
                let _ = back.update(cx, |_, window, _| window.activate_window());
            }
        }
        was_this
    }

    /// Someone answered the question above the row of icons. It goes where the bubble's answers
    /// go, with the Files screen's own guard for a yes.
    fn answer(&mut self, to: Question, accept: bool, cx: &mut Context<Self>) {
        let is_asked = self.shape.is_some_and(|(asked, _)| asked == Some(to));
        if may_answer(is_asked, self.moved.map(|moved| moved.elapsed())) {
            self.files
                .update(cx, |files, cx| files.answer(to, accept, cx));
        }
    }

    /// Nothing is left of the last time it was open: the next time starts from the beginning,
    /// also for a question that was in it.
    fn forget(&mut self) {
        self.place = None;
        self.window = None;
        self.releasing = None;
        self.following = None;
        self.shape = None;
        self.moved = None;
        self.came_from = None;
        self.closed_by_hand = false;
    }

    pub fn close(&mut self, cx: &mut Context<Self>) {
        self.releasing = None;
        // While it's still opening there's nothing to close yet.
        if let Some(window) = self.window {
            super::close(window, cx);
        }
    }

    /// Esc, or the cross of its own window. The keyboard goes back to where it was.
    fn close_by_hand(&mut self, cx: &mut Context<Self>) {
        self.closed_by_hand = true;
        self.close(cx);
    }

    /// Something else has the keyboard now.
    fn lost_keyboard(&mut self, cx: &mut Context<Self>) {
        let hangs = self.place.is_some_and(PanelPlace::is_at_icon);
        match after_losing_keyboard(hangs, super::mouse_is_down()) {
            Lost::Stay => {}
            Lost::Close => self.close_from_outside(cx),
            Lost::WaitForRelease => {
                self.releasing = Some(cx.spawn(async move |this, cx| {
                    while super::mouse_is_down() {
                        cx.background_executor().timer(LOOK_EVERY).await;
                    }
                    let _ = this.update(cx, |this, cx| this.released(cx));
                }));
            }
        }
    }

    /// The mouse button was let go. Over the panel, that was something dropped on it, and the
    /// panel is back as it was. Anywhere else, it was a click somewhere else.
    fn released(&mut self, cx: &mut Context<Self>) {
        self.releasing = None;
        if !super::pointer_is_over(WIDTH) {
            return self.close_from_outside(cx);
        }
        if let Some(window) = self.window {
            let _ = window.update(cx, |_, window, _| window.activate_window());
        }
    }

    fn close_from_outside(&mut self, cx: &mut Context<Self>) {
        self.closed = Some(Instant::now());
        self.close(cx);
    }

    /// Catches up with the Files screen: while the phone moves the pointer, the drawing on
    /// Remote follows it.
    fn follow(&mut self, cx: &mut Context<Self>) {
        cx.notify();
        let moves = self.is_open() && self.files.read(cx).is_controlled();
        if !moves {
            self.following = None;
        } else if self.following.is_none() {
            self.following = Some(cx.spawn(async move |this, cx| {
                loop {
                    cx.background_executor().timer(LOOK_EVERY).await;
                    if this.update(cx, |_, cx| cx.notify()).is_err() {
                        return;
                    }
                }
            }));
        }
    }

    fn choose(&mut self, part: Part, cx: &mut Context<Self>) {
        self.part = part;
        cx.notify();
    }

    /// How tall the window is for this much inside it.
    fn height_around(&self, place: PanelPlace, inside: f32) -> f32 {
        let around = inside + PADDING * 2. + 2.;
        match place {
            PanelPlace::Under(_) => TAIL.1 + around,
            PanelPlace::Above(_) => around,
            PanelPlace::Window => BAR + around,
        }
    }

    /// Where the panel opens on Windows, and on which screen: above the icon, as tall as it's
    /// drawn right now. `None` if the icon's screen is gone, or nothing sensible comes of what
    /// Windows said about it.
    fn above_tray(
        &mut self,
        tray: TrayPlace,
        cx: &mut Context<Self>,
    ) -> Option<(Bounds<gpui::Pixels>, gpui::DisplayId)> {
        let mut screens = cx.displays().into_iter();
        let screen = screens.find(|screen| u64::from(screen.id()) == tray.screen)?;
        // GPUI counts a screen in points, and Windows in pixels.
        let pixels = tray.whole[2].saturating_sub(tray.whole[0]) as f32;
        self.scale = pixels / (screen.bounds().size.width / px(1.));
        let height = self.height_around(PanelPlace::Above(tray), height_inside(true, None));
        let [left, top, _, _] = above(tray, self.scale, WIDTH, height)?;
        let corner = point(px(left as f32 / self.scale), px(top as f32 / self.scale));
        Some((
            Bounds::new(corner, size(px(WIDTH), px(height))),
            screen.id(),
        ))
    }

    fn fit(&mut self, inside: f32, window: &mut Window) {
        let Some(place) = self.place else { return };
        let height = self.height_around(place, inside);
        if height != self.height {
            self.height = height;
            let width = match place {
                PanelPlace::Under(_) | PanelPlace::Above(_) => WIDTH,
                PanelPlace::Window => OWN_WIDTH,
            };
            // Above the icon it keeps its bottom, which GPUI can't do: Windows is asked
            // itself. If that doesn't work, it grows downwards like the others.
            if let PanelPlace::Above(tray) = place
                && let Some(to) = above(tray, self.scale, width, height)
                && move_window(width, to)
            {
                return;
            }
            // It keeps its top, so it stays under the icon.
            window.resize(size(px(width), px(height)));
        }
    }

    /// Opens the big window on a screen, and makes room for it.
    fn go_to(&mut self, screen: Option<Screen>, cx: &mut Context<Self>) {
        self.close(cx);
        cx.defer(move |cx| match screen {
            Some(screen) => background::show(screen, cx),
            None => background::connect_a_phone(cx),
        });
    }
}

impl Render for Panel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = theme::of(window);
        let phone = self.app.read(cx).phone.clone();
        let (inside, height, asked) = match &phone {
            Some(phone) => {
                let question = self.question(theme, window, cx);
                let asked = self
                    .files
                    .read(cx)
                    .question()
                    .filter(|_| question.is_some());
                let (question, tall) = question.unzip();
                let inside = div()
                    .child(self.head(theme, phone, cx))
                    .children(question)
                    .child(self.parts(theme, window, cx))
                    .child(self.chosen_part(theme, window, cx));
                (inside, height_inside(true, tall), asked)
            }
            None => (self.no_phone(theme, cx), height_inside(false, None), None),
        };
        let inside = inside.child(self.foot(theme, cx));
        if has_moved(self.shape, (asked, height)) {
            self.moved = Some(Instant::now());
        }
        self.shape = Some((asked, height));
        // It's the first to hear of a mouse button going down, before anything in the panel.
        let moved = self.moved;
        let guard = canvas(
            |_, _, _| (),
            move |_, (), window, _| {
                window.on_mouse_event(move |_: &MouseDownEvent, phase, _, cx| {
                    let since_moved = moved.map(|moved| moved.elapsed());
                    if phase == DispatchPhase::Capture && !takes_presses(since_moved) {
                        cx.stop_propagation();
                    }
                });
            },
        )
        .absolute()
        .size_0();
        self.fit(height, window);
        let around = height + PADDING * 2. + 2.;
        let is_hanging = matches!(self.place, Some(PanelPlace::Under(_)) | None);
        let is_above = matches!(self.place, Some(PanelPlace::Above(_)));

        follow_tab(div(), &self.focus)
            .id("panel")
            .size_full()
            .text_size(px(13.))
            .text_color(theme.text)
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                if event.keystroke.key == "escape" {
                    this.close_by_hand(cx);
                }
            }))
            .child(guard)
            // Files can be dropped anywhere on it, and go like files dropped on the big window.
            .on_drag_move(wake_pointer)
            .on_drop(cx.listener(|this, paths: &ExternalPaths, _, cx| {
                this.part = Part::Files;
                let paths = paths.paths().to_vec();
                this.files.update(cx, |files, cx| files.add(&paths, cx));
                cx.notify();
            }))
            .map(|panel| {
                if is_above {
                    panel.child(flyout(theme, inside))
                } else if is_hanging {
                    panel.child(hangs(theme, inside, around, self.tail))
                } else {
                    panel.child(self.own_window(theme, inside, cx))
                }
            })
    }
}

/// Puts the app's window that's this wide somewhere else on Windows. False elsewhere, and where
/// Windows doesn't do it.
#[cfg(windows)]
fn move_window(width: f32, to: [i32; 4]) -> bool {
    crate::windows::flyout::put(width, to)
}

#[cfg(not(windows))]
fn move_window(_: f32, _: [i32; 4]) -> bool {
    false
}

/// The panel above the icon on Windows: the same card, without a tail, with the corners that
/// Windows gives what opens from its taskbar.
fn flyout(theme: &Theme, inside: Div) -> Div {
    div()
        .size_full()
        .rounded(px(8.))
        .border_1()
        .border_color(theme.line)
        .bg(theme.raised)
        .overflow_hidden()
        .child(inside.p(px(PADDING)))
}

impl Panel {
    /// The panel as a window of its own: a bar on top with the app's name and a cross, which
    /// the window is moved by.
    fn own_window(&self, theme: &Theme, inside: Div, cx: &mut Context<Self>) -> Div {
        let bar = window_drag_area()
            .flex_none()
            .h(px(BAR - 1.))
            .px(px(12.))
            .flex()
            .items_center()
            .gap(px(8.))
            .border_b_1()
            .border_color(theme.line)
            .text_size(px(12.))
            .line_height(px(16.))
            .child(div().flex_1().child("SyncBridge"))
            .child(
                row_button("close panel", "close", "Close", theme.text)
                    .on_click(cx.listener(|this, _, _, cx| this.close_by_hand(cx))),
            );
        div()
            .size_full()
            .flex()
            .flex_col()
            .rounded(px(12.))
            .border_1()
            .border_color(theme.line)
            .bg(theme.raised)
            .overflow_hidden()
            .child(bar)
            .child(inside.p(px(PADDING)))
    }

    /// Which phone, and how things stand with it, in the sidebar's words. "Ring my phone" is
    /// with the phone, as in the big window.
    fn head(&self, theme: &Theme, phone: &Phone, cx: &mut Context<Self>) -> Div {
        let app = self.app.read(cx);
        let files = self.files.read(cx);
        let (name, battery) = (app.about_phone(phone, cx), app.phone_battery);
        let whereabouts = files.whereabouts();
        let is_here = whereabouts == Whereabouts::Here;
        let (about_ring, ring_button) = (files.ring_state().says(), files.ring_button());
        let has_ring = app.has_ring_button(cx);
        let is_used = files.is_controlled();

        let line = div()
            .flex_1()
            .min_w_0()
            .flex()
            .items_center()
            .gap(px(6.))
            .overflow_hidden()
            .whitespace_nowrap()
            .text_size(px(12.))
            .line_height(px(16.))
            .text_color(theme.muted);
        // What there is to say about the phone, the most pressing first.
        let line = match (whereabouts, about_ring) {
            (Whereabouts::Looking, _) => line.child("It connects by itself"),
            (Whereabouts::Away, _) => line.child("Nothing is kept for later"),
            (_, Some(about_ring)) => line.child(about_ring),
            _ if is_used => line
                .text_color(theme.accent)
                .child(icon("trackpad", theme.accent).size(px(14.)))
                .child("In use"),
            _ => {
                let color = match battery {
                    Some(battery) if is_low(battery) => theme.danger,
                    _ => theme.muted,
                };
                line.text_color(color)
                    .children(battery.map(|(percent, _)| drawn_battery(color, percent)))
                    .children(battery.map(battery_says))
            }
        };
        // The sidebar's button, which does what that one does.
        let ring_button = has_ring.then(|| {
            let name = ring_button.name();
            let looks = match ring_button {
                RingButton::Stop => on(theme.raised, theme, primary_button(theme, name)),
                RingButton::Ring { can_press: true } => {
                    on(theme.raised, theme, button(theme, name))
                }
                RingButton::Ring { can_press: false } => return cannot_press(theme, name),
            };
            looks.on_click(cx.listener(|this, _, _, cx| {
                this.files
                    .update(cx, |files, cx| files.press_ring_button(cx));
            }))
        });

        div()
            .flex_none()
            .h(px(HEAD))
            .flex()
            .items_center()
            .gap(px(12.))
            .child(small_phone(theme, is_here))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .truncate()
                            .text_size(px(15.))
                            .line_height(px(20.))
                            .text_color(if is_here { theme.text } else { theme.muted })
                            .child(name),
                    )
                    .child(
                        div()
                            .mt(px(2.))
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .child(line)
                            .children(ring_button),
                    ),
            )
    }

    /// Without a phone there's nothing behind the four parts, so they aren't there. One button
    /// leads to the window with the code.
    fn no_phone(&self, theme: &Theme, cx: &mut Context<Self>) -> Div {
        let outline = div()
            .flex_none()
            .w(px(24.))
            .h(px(44.))
            .rounded(px(8.))
            .border_2()
            .border_dashed()
            .border_color(theme.frame_text)
            .opacity(0.6);
        let words = div()
            .flex_1()
            .min_w_0()
            .child(
                div()
                    .text_size(px(15.))
                    .line_height(px(20.))
                    .child("No phone yet"),
            )
            .child(
                div()
                    .mt(px(2.))
                    .text_size(px(12.))
                    .line_height(px(16.))
                    .text_color(theme.muted)
                    .child("Connecting one takes the code, and the window shows it."),
            );
        let connect = wide(on(
            theme.raised,
            theme,
            primary_button(theme, "Connect a phone"),
        ))
        .on_click(cx.listener(|this, _, _, cx| this.go_to(None, cx)));
        div()
            .child(
                div()
                    .h(px(HEAD))
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .child(outline)
                    .child(words),
            )
            .child(div().mt(px(CONNECT - 32.)).flex().child(connect))
    }

    /// The row that switches between the parts: the sidebar's four, with its icons and names.
    /// It's one stop for Tab, and the arrow keys move along it and choose as they go.
    fn parts(&self, theme: &Theme, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let has_keyboard = self.row.is_focused(window) && window.last_input_was_keyboard();
        let tabs = Part::ALL.into_iter().enumerate().map(|(place, part)| {
            let is_chosen = part == self.part;
            let screen = part.screen();
            let color = if is_chosen { theme.accent } else { theme.muted };
            div()
                .id(("part", place))
                .role(Role::Tab)
                .aria_label(screen.title())
                .aria_selected(is_chosen)
                .aria_position_in_set(place + 1)
                .aria_size_of_set(Part::ALL.len())
                .cursor_pointer()
                .flex_1()
                .h(px(48.))
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(2.))
                .rounded(px(8.))
                .when(is_chosen, |tab| tab.bg(theme.accent.opacity(0.12)))
                .when(!is_chosen, |tab| tab.hover(|tab| tab.bg(theme.control)))
                .when(is_chosen && has_keyboard, |tab| {
                    tab.shadow(ring_inside(theme.accent))
                })
                .on_click(cx.listener(move |this, _, _, cx| this.choose(part, cx)))
                .child(icon(screen.icon(), color))
                .child(
                    div()
                        .text_size(px(12.))
                        .line_height(px(15.))
                        .text_color(if is_chosen { theme.text } else { theme.muted })
                        .child(screen.title()),
                )
        });
        div()
            .id("parts")
            .role(Role::TabList)
            .aria_label("Parts")
            .track_focus(&self.row)
            .tab_index(0)
            .flex_none()
            .mt(px(ROW_OF_PARTS - 48.))
            .flex()
            .gap(px(4.))
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                if let Some(part) = this.part.after(&event.keystroke.key) {
                    this.choose(part, cx);
                    cx.stop_propagation();
                }
            }))
            .children(tabs)
    }

    fn chosen_part(&self, theme: &Theme, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let part = match self.part {
            Part::Files => self.files_part(theme, cx),
            Part::Clipboard => self.clipboard_part(theme, window, cx),
            Part::Alerts => self.alerts_part(theme, window, cx),
            Part::Remote => self.remote_part(theme, window, cx),
        };
        part.flex_none()
            .h(px(PART))
            .pt(px(12.))
            .flex()
            .flex_col()
            .overflow_hidden()
    }

    /// "Open SyncBridge" opens the big window on the part that's chosen.
    fn foot(&self, theme: &Theme, cx: &mut Context<Self>) -> Div {
        let screen = self.part.screen();
        let quiet = |label: &'static str| on(theme.raised, theme, button(theme, label));
        div()
            .flex_none()
            .mt(px(12.))
            .pt(px(12.))
            .border_t_1()
            .border_color(theme.line)
            .flex()
            .gap(px(8.))
            .child(
                quiet("Open SyncBridge")
                    .flex_1()
                    .justify_center()
                    .on_click(cx.listener(move |this, _, _, cx| this.go_to(Some(screen), cx))),
            )
            .child(quiet("Settings").on_click(cx.listener(|this, _, _, cx| {
                this.go_to(Some(Screen::Settings), cx);
            })))
            // Choosing it is no accident, so that quits right away, as from the menu.
            .child(quiet("Quit").on_click(|_, _, cx| cx.quit()))
    }

    /// A frame to drop onto, "Choose files" for the same without dragging, and the last three
    /// that moved.
    fn files_part(&self, theme: &Theme, cx: &mut Context<Self>) -> Div {
        let files = self.files.read(cx);
        let can_send = files.whereabouts() != Whereabouts::Away;
        let is_held = cx.has_active_drag();
        let words = if is_held {
            "Let go to send"
        } else if can_send {
            "Drop files here"
        } else {
            "Can’t send right now"
        };
        let edge = if is_held || can_send {
            theme.accent
        } else {
            theme.accent.opacity(0.3)
        };
        let choose = (!is_held).then(|| {
            if can_send {
                on(theme.raised, theme, button(theme, "Choose files"))
                    // What's picked goes like files from the icon's menu.
                    .on_click(|_, _, cx| cx.defer(background::choose_files))
            } else {
                cannot_press(theme, "Choose files")
            }
        });
        let frame = div()
            .flex_none()
            .h(px(48.))
            .pl(px(12.))
            .pr(px(8.))
            .flex()
            .items_center()
            .gap(px(12.))
            .rounded(px(12.))
            .border_2()
            .border_dashed()
            .border_color(edge)
            .when(is_held, |frame| frame.bg(theme.accent.opacity(0.12)))
            .child(
                div()
                    .flex_1()
                    .text_color(if can_send { theme.text } else { theme.muted })
                    .child(words),
            )
            .children(choose);
        let latest = files.latest(MOST);
        let rows: Vec<_> = latest
            .iter()
            .map(|file| self.moved(theme, file, cx))
            .collect();
        div().child(frame).child(
            div()
                .mt(px(12.))
                .flex()
                .flex_col()
                .gap(px(8.))
                .children(rows),
        )
    }

    /// A file that moved or is moving, as the bubble lists one.
    fn moved(&self, theme: &Theme, file: &Transfer, cx: &mut Context<Self>) -> Div {
        let id = file.id;
        let (about, went_wrong) = about_file(file);
        let is_moving = matches!(file.status, Status::Active { .. });
        let about = div()
            .text_size(px(12.))
            .line_height(px(15.))
            .text_color(if went_wrong {
                theme.danger
            } else {
                theme.muted
            })
            .child(about);
        // Why it failed also says what to do, so that gets a second line.
        let about = if went_wrong {
            about.line_clamp(2)
        } else {
            about.truncate()
        };
        let end = match &file.status {
            Status::Finished { .. } if file.direction == Direction::FromPhone => {
                let path = file.path.clone();
                Some(
                    on(theme.raised, theme, button(theme, "Show"))
                        .id(("show", id))
                        .px(px(10.))
                        .on_click(move |_, _, cx| show_file(path.as_deref(), cx))
                        .into_any_element(),
                )
            }
            Status::Finished { .. } => Some(
                div()
                    .id(("arrived", id))
                    .role(Role::Image)
                    .aria_label("It arrived")
                    .w(px(28.))
                    .flex()
                    .justify_center()
                    .child(icon("check", theme.accent).size(px(16.)))
                    .into_any_element(),
            ),
            Status::Failed { .. } => None,
            Status::Active { .. } | Status::Waiting | Status::Asking => Some(
                row_button(("stop", id), "close", "Stop", theme.text)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.files.update(cx, |files, cx| files.remove(id, cx));
                    }))
                    .into_any_element(),
            ),
        };
        div()
            .flex_none()
            .min_h(px(40.))
            .flex()
            .items_center()
            .gap(px(8.))
            .child(artwork(file_art(file), 26., theme.accent))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .truncate()
                            .line_height(px(16.))
                            .child(file.name.clone()),
                    )
                    .child(about)
                    .children(is_moving.then(|| progress_line(theme, file.progress()).mt(px(5.)))),
            )
            .children(end)
    }

    /// The switch, and the last three things that were copied, each on one line with the device
    /// it's from.
    fn clipboard_part(&self, theme: &Theme, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let clipboard = self.clipboard.clone();
        let set = move |on: &bool, _: &mut Window, cx: &mut App| {
            clipboard.update(cx, |clips, cx| clips.sync(*on, cx));
        };
        let clips = self.clipboard.read(cx);
        let is_on = clips.is_syncing();
        let latest: Vec<_> = clips
            .latest_text(MOST)
            .into_iter()
            .map(|clip| (clips.opens(&clip), clips.button_of(&clip), clip))
            .collect();
        let cards: Vec<_> = latest
            .into_iter()
            .map(|(opens, does, clip)| self.copied(theme, &clip, opens, does, cx))
            .collect();
        div()
            .child(switch_line(
                theme,
                "Sync the clipboard",
                is_on,
                window,
                cx,
                set,
            ))
            .child(
                div()
                    .mt(px(8.))
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .children(cards),
            )
    }

    /// A card of Clipboard on one line: the darker one is this computer's.
    fn copied(
        &self,
        theme: &Theme,
        clip: &Clip,
        opens: Option<String>,
        (picture, does, can_press): (&'static str, &'static str, bool),
        cx: &mut Context<Self>,
    ) -> Div {
        let id = clip.id;
        let is_from_phone = clip.direction == Direction::FromPhone;
        let (back, from) = if is_from_phone {
            (theme.from_phone, "From your phone")
        } else {
            (theme.from_here, "From this computer")
        };
        let open = opens.map(|address| {
            round_word(theme, ("open", id), "Open", back)
                .on_click(move |_, _, cx| cx.open_url(&address))
        });
        let does = round_button(theme, ("do", id), picture, does, back, can_press).when(
            can_press,
            |button| {
                button.on_click(cx.listener(move |this, _, _, cx| {
                    this.clipboard.update(cx, |clips, cx| clips.press(id, cx));
                }))
            },
        );
        // All of it is on the Clipboard screen. Here it's one line.
        let words: String = clip.text.split_whitespace().collect::<Vec<_>>().join(" ");
        div()
            .flex_none()
            .py(px(7.))
            .pl(px(12.))
            .pr(px(8.))
            .flex()
            .items_center()
            .gap(px(8.))
            .rounded(px(10.))
            .bg(back)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(div().truncate().line_height(px(16.)).child(words))
                    .child(
                        div()
                            .truncate()
                            .text_size(px(12.))
                            .line_height(px(15.))
                            .text_color(theme.muted)
                            .child(from),
                    ),
            )
            .children(open)
            .child(does)
    }

    /// The switch, and the last three notifications, each with the cross that closes it here and
    /// on the phone.
    fn alerts_part(&self, theme: &Theme, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let notifications = self.notifications.clone();
        let set = move |on: &bool, _: &mut Window, cx: &mut App| {
            notifications.update(cx, |list, cx| list.show(*on, cx));
        };
        let list = self.notifications.read(cx);
        let is_on = list.shows();
        let cross = list.cross_stands();
        let phone = self.files.read(cx).phone_name();
        let away = list.is_away().then(|| {
            div()
                .mt(px(4.))
                .text_size(px(12.))
                .line_height(px(15.))
                .text_color(theme.muted)
                .child(format!("{phone} is away. Nothing new arrives"))
        });
        let now = SystemTime::now();
        let rows: Vec<_> = list
            .latest(MOST)
            .into_iter()
            .map(|(id, app, headline, text, at)| {
                let letter: String = app.chars().take(1).collect();
                let when = format::ago(at, now).to_lowercase();
                let when = when.trim_end_matches(" ago").to_string();
                let cross = cross.clone().map(|(can_press, name)| {
                    if !can_press {
                        return div()
                            .id(("close", id))
                            .role(Role::Button)
                            .aria_label(name)
                            .flex_none()
                            .size(px(26.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(icon("close", theme.disabled).size(px(14.)))
                            .into_any_element();
                    }
                    row_button(("close", id), "close", name, theme.text)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.notifications
                                .update(cx, |list, cx| list.press_cross(id, cx));
                        }))
                        .into_any_element()
                });
                div()
                    .flex_none()
                    .min_h(px(40.))
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .child(
                        div()
                            .size(px(30.))
                            .flex_none()
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded_full()
                            .bg(theme.control)
                            .text_color(theme.muted)
                            .child(letter.to_uppercase()),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(div().truncate().line_height(px(16.)).child(headline))
                            .child(
                                div()
                                    .truncate()
                                    .text_size(px(12.))
                                    .line_height(px(15.))
                                    .text_color(theme.muted)
                                    .child(text.replace('\n', " ")),
                            ),
                    )
                    .child(
                        div()
                            .flex_none()
                            .text_size(px(12.))
                            .line_height(px(15.))
                            .text_color(theme.muted)
                            .child(when),
                    )
                    .children(cross)
            })
            .collect();
        div()
            .child(switch_line(theme, ALERTS_SWITCH, is_on, window, cx, set))
            .children(away)
            .child(
                div()
                    .mt(px(8.))
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .children(rows),
            )
    }

    /// The switch, how macOS stands, and this computer's screen with its pointer. While the
    /// phone is in control, the way to stop it.
    fn remote_part(&self, theme: &Theme, window: &mut Window, cx: &mut Context<Self>) -> Div {
        if !remote::WORKS_HERE {
            return div().child(
                div()
                    .line_height(px(16.))
                    .text_color(theme.muted)
                    .child(remote::NOT_HERE),
            );
        }
        let files = self.files.read(cx);
        let is_used = files.is_controlled();
        let is_away = files.whereabouts() == Whereabouts::Away;
        let place = files.pointer().unwrap_or((0.5, 0.5));
        let says = macos_says(&self.files, &self.known, cx);

        // The Remote screen's switch and its line about macOS, on rows that fit here.
        let row = switch_row(control_title(&files.phone_name()));
        let focus = focus_of("panel remote", window, cx);
        let switch = control_switch(theme, row, &self.files, !is_away, &focus, window, cx);
        let stands = says.filter(|_| !is_used).map(|(says, does)| {
            let line = div()
                .flex_none()
                .mt(px(4.))
                .flex()
                .items_center()
                .gap(px(12.));
            let (icon_name, stands_how) = system_stands(says);
            let stands_how = stands(theme, Some(icon_name), stands_how);
            if says == Says::Allowed {
                return line.child(stands_how);
            }
            let words = div().flex_1().min_w_0().child(stands_how).child(
                div()
                    .mt(px(2.))
                    .text_size(px(12.))
                    .line_height(px(15.))
                    .text_color(theme.muted)
                    .child(TRUST_FIRST),
            );
            let does = does
                .map(|does| does_button(theme, does, "the remote", theme.raised, &self.known, ""));
            line.child(words).children(does)
        });
        let color = if is_used {
            theme.accent
        } else {
            theme.frame_text
        };
        let pointer = icon("trackpad", color)
            .absolute()
            .left(relative(place.0))
            .top(relative(place.1))
            .ml(px(-10.))
            .mt(px(-10.));
        let drawing = div()
            .flex_1()
            .min_h_0()
            .flex()
            .items_center()
            .justify_center()
            .when(is_away, |drawing| drawing.opacity(0.4))
            .child(laptop_showing(theme, 132., is_used, Some(pointer)));
        let stop = is_used.then(|| {
            div()
                .flex_none()
                .mt(px(4.))
                .flex()
                .items_center()
                .gap(px(12.))
                .child(
                    div()
                        .flex_1()
                        .text_size(px(12.))
                        .line_height(px(15.))
                        .text_color(theme.muted)
                        .child("Or press Esc twice"),
                )
                .child(
                    on(
                        theme.raised,
                        theme,
                        primary_button(theme, "Stop the remote"),
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.files.update(cx, |files, cx| files.stop_remote(cx));
                    })),
                )
        });
        div()
            .child(switch)
            .children(stands)
            .child(drawing)
            .children(stop)
    }

    /// A question from the phone, on the phone's own card colour, before the row of icons, and
    /// how tall it is with the room above it. It's the question that the Files screen has, the
    /// one that came first, and the answers go where the bubble's go.
    fn question(
        &self,
        theme: &Theme,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<(Div, f32)> {
        let files = self.files.read(cx);
        let to = files.question()?;
        let phone = files.phone_name();
        // The card has 12 around what's in it, inside the panel's own 14.
        let width = match self.place {
            Some(PanelPlace::Window) => OWN_WIDTH,
            _ => WIDTH,
        };
        let room = width - 2. - PADDING * 2. - 24. - 30. - 10.;
        let lines = |words: &str, size: f32| count_lines(words, size, room, window) as f32;
        let asked = |drawing: &'static str, asks: String, under: Option<String>| {
            let under_tall = under
                .as_ref()
                .map_or(0., |under| 2. + 17. * lines(under, 12.));
            let tall = ROW.max(18. * lines(&asks, 14.) + under_tall);
            let row = div()
                .min_h(px(ROW))
                .flex()
                .items_center()
                .gap(px(10.))
                .child(artwork(drawing, 30., theme.accent))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(div().text_size(px(14.)).line_height(px(18.)).child(asks))
                        .children(under.map(|under| {
                            div()
                                .mt(px(2.))
                                .text_size(px(12.))
                                .line_height(px(17.))
                                .text_color(theme.muted)
                                .child(under)
                        })),
                );
            (row, tall)
        };
        let (row, tall, yes) = match to {
            Question::File(id) => {
                let file = files.transfer(id)?.clone();
                let name_lines = lines(&file.name, 14.).clamp(1., 2.);
                let detail = format!("{} from {phone}", how_much(&file));
                let row = file_row(theme, &file, 2, div().truncate().child(detail), None);
                (row.gap(px(10.)), ROW + 18. * (name_lines - 1.), "Take it")
            }
            Question::Remote => {
                let (row, tall) = asked("device-mobile", may_it_control(&phone), None);
                (row, tall, "Allow")
            }
            Question::Link(_) => {
                let address = files.asked_address()?;
                let under = Some(readable(address));
                let (row, tall) = asked("link", may_it_open(address, &phone), under);
                (row, tall, "Open")
            }
        };
        let more = more_wait(files.more_questions());
        let more_tall = more.as_ref().map_or(0., |_| 8. + 15.);
        let id = |answer: &str| SharedString::from(format!("panel {answer} {to:?}"));
        // On a card the quiet answer has the card's round fill, as "Open" has.
        let no = wide(on(theme.from_phone, theme, button(theme, "No thanks")))
            .id(id("no"))
            .bg(theme.round)
            .on_click(cx.listener(move |this, _, _, cx| this.answer(to, false, cx)));
        let yes = wide(on(theme.from_phone, theme, primary_button(theme, yes)))
            .id(id("yes"))
            .on_click(cx.listener(move |this, _, _, cx| this.answer(to, true, cx)));
        let card = div()
            .flex_none()
            .mt(px(12.))
            .p(px(12.))
            .rounded(px(12.))
            .bg(theme.from_phone)
            .child(row)
            .child(div().mt(px(12.)).flex().gap(px(8.)).child(no).child(yes))
            .children(more.map(|more| {
                div()
                    .mt(px(8.))
                    .text_center()
                    .text_size(px(12.))
                    .line_height(px(15.))
                    .text_color(theme.muted)
                    .child(more)
            }));
        Some((card, 12. + 24. + tall + 12. + 32. + more_tall))
    }
}

/// The phone from the sidebar, small. Lit while it's here, dim while it isn't.
fn small_phone(theme: &Theme, is_here: bool) -> Div {
    div()
        .flex_none()
        .w(px(24.))
        .h(px(44.))
        .p(px(2.))
        .rounded(px(8.))
        .border_2()
        .border_color(theme.frame_text)
        .when(!is_here, |phone| phone.opacity(0.4))
        .child(div().size_full().rounded(px(4.)).bg(theme.device))
}

/// A quiet button that can't be pressed right now: it stays in its place, dimmed, and the
/// keyboard passes it by.
fn cannot_press(theme: &Theme, label: &'static str) -> gpui::Stateful<Div> {
    div()
        .id(label)
        .role(Role::Button)
        .aria_label(label)
        .flex_none()
        .h(px(28.))
        .px(px(12.))
        .flex()
        .items_center()
        .rounded(px(8.))
        .bg(theme.control)
        .text_color(theme.disabled)
        .child(label)
}

/// The words of a switch, with room for the switch at their end.
fn switch_row(words: impl Into<SharedString>) -> Div {
    div()
        .flex_none()
        .min_h(px(32.))
        .flex()
        .items_center()
        .gap(px(12.))
        .child(div().flex_1().min_w_0().child(words.into()))
}

/// A switch with its words, as in the header of a screen. `set` is what that screen's own
/// switch calls.
fn switch_line(
    theme: &Theme,
    words: &'static str,
    is_on: bool,
    window: &mut Window,
    cx: &mut App,
    set: impl Fn(&bool, &mut Window, &mut App) + 'static,
) -> gpui::Stateful<Div> {
    let focus = focus_of(SharedString::from(format!("panel {words}")), window, cx);
    switch_in(theme, switch_row(words), words, is_on, &focus, window, set)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A screen 1920 by 1080 with the taskbar at its bottom, 48 high, and the icon beside the
    /// clock.
    const TRAY: TrayPlace = TrayPlace {
        screen: 0x7000,
        icon: [1800, 1040, 1824, 1064],
        whole: [0, 0, 1920, 1080],
        free: [0, 0, 1920, 1032],
    };

    #[test]
    fn on_windows_the_panel_opens_upwards_from_the_icon() {
        // In the corner, 12 from the taskbar and from the edge of the screen.
        assert_eq!(above(TRAY, 1., 320., 600.), Some([1588, 420, 1908, 1020]));
        // A question makes it taller: its bottom stays, and its top goes up.
        assert_eq!(above(TRAY, 1., 320., 700.), Some([1588, 320, 1908, 1020]));
        // An icon further from the edge has the panel in line with it.
        let further = TrayPlace {
            icon: [900, 1040, 924, 1064],
            ..TRAY
        };
        assert_eq!(above(further, 1., 320., 600.), Some([752, 420, 1072, 1020]));
        // Everything enlarged by half: more pixels for the same points.
        assert_eq!(above(TRAY, 1.5, 320., 600.), Some([1422, 114, 1902, 1014]));
        // Taller than there's room for: its top stays on the screen.
        assert_eq!(above(TRAY, 1., 320., 2000.).map(|place| place[1]), Some(12));
    }

    #[test]
    fn the_panel_stays_on_the_icon_s_screen_wherever_the_taskbar_is() {
        let with_free = |free| TrayPlace { free, ..TRAY };
        // At the top, at the left and at the right.
        let top = with_free([0, 48, 1920, 1080]);
        assert_eq!(above(top, 1., 320., 600.), Some([1588, 60, 1908, 660]));
        let left = TrayPlace {
            icon: [12, 1000, 36, 1024],
            ..with_free([48, 0, 1920, 1080])
        };
        assert_eq!(above(left, 1., 320., 600.), Some([60, 468, 380, 1068]));
        let right = TrayPlace {
            icon: [1884, 1000, 1908, 1024],
            ..with_free([0, 0, 1872, 1080])
        };
        assert_eq!(above(right, 1., 320., 600.), Some([1540, 468, 1860, 1068]));
        // A taskbar that hides itself leaves the whole screen free: the bottom, as Windows has it.
        let hidden = with_free([0, 0, 1920, 1080]);
        assert_eq!(above(hidden, 1., 320., 600.), Some([1588, 468, 1908, 1068]));
        // A second screen to the left of the first, where Windows counts below nothing.
        let second = TrayPlace {
            screen: 0x7001,
            icon: [-200, 1040, -176, 1064],
            whole: [-1920, 0, 0, 1080],
            free: [-1920, 0, 0, 1032],
        };
        assert_eq!(above(second, 1., 320., 600.), Some([-348, 420, -28, 1020]));
        // For every one of them the panel is inside what the taskbar leaves free.
        for tray in [TRAY, top, left, right, hidden, second] {
            let [x, y, to_x, to_y] = above(tray, 1., 320., 600.).unwrap();
            let [free_x, free_y, free_to_x, free_to_y] = tray.free;
            assert!(free_x <= x && to_x <= free_to_x, "{tray:?}");
            assert!(free_y <= y && to_y <= free_to_y, "{tray:?}");
        }
        // Nothing sensible about how big a point is.
        assert_eq!(above(TRAY, 0., 320., 600.), None);
        assert_eq!(above(TRAY, f32::NAN, 320., 600.), None);
    }

    #[test]
    fn a_panel_at_the_icon_closes_for_a_click_elsewhere_and_a_window_stays() {
        let icon = IconPlace {
            screen: 1,
            middle: 1217.,
            bottom: 33.,
        };
        assert!(PanelPlace::Under(icon).is_at_icon());
        assert!(PanelPlace::Above(TRAY).is_at_icon());
        assert!(!PanelPlace::Window.is_at_icon());
    }

    #[test]
    fn the_arrows_walk_the_row_and_stop_at_its_ends() {
        use Part::{Alerts, Clipboard, Files, Remote};
        assert_eq!(Files.after("right"), Some(Clipboard));
        assert_eq!(Clipboard.after("right"), Some(Alerts));
        assert_eq!(Alerts.after("right"), Some(Remote));
        assert_eq!(Remote.after("right"), None);
        assert_eq!(Remote.after("left"), Some(Alerts));
        assert_eq!(Files.after("left"), None);
        for part in Part::ALL {
            assert_eq!(part.after("home"), Some(Files));
            assert_eq!(part.after("end"), Some(Remote));
            // Tab, Space and letters are none of the row's business: Tab goes on into the part.
            for other in ["tab", "space", "enter", "a", "up", "down", "escape"] {
                assert_eq!(part.after(other), None, "{other}");
            }
        }
        // They're the sidebar's four, in its order, with its names.
        let names = Part::ALL.map(|part| part.screen().title());
        assert_eq!(names, ["Files", "Clipboard", "Alerts", "Remote"]);
        assert_eq!(Part::ALL.map(Part::screen), Screen::FEATURES);
    }

    #[test]
    fn a_click_anywhere_else_closes_it_and_a_drop_on_it_does_not() {
        // Another app came to the front without a click.
        assert_eq!(after_losing_keyboard(true, false), Lost::Close);
        // A button went down somewhere else: a click, or files on their way here.
        assert_eq!(after_losing_keyboard(true, true), Lost::WaitForRelease);
        // A window of its own stays like any other.
        for mouse_is_down in [true, false] {
            assert_eq!(after_losing_keyboard(false, mouse_is_down), Lost::Stay);
        }
    }

    #[test]
    fn the_click_that_closed_it_does_not_open_it_again() {
        let millis = Duration::from_millis;
        assert!(may_open(None));
        // The click on the icon took the keyboard away, which closed it, and then it's the
        // icon's click.
        assert!(!may_open(Some(millis(0))) && !may_open(Some(millis(120))));
        assert!(may_open(Some(SAME_CLICK)) && may_open(Some(millis(5000))));
    }

    #[test]
    fn nothing_can_be_pressed_right_after_what_is_asked_changed() {
        let millis = Duration::from_millis;
        let plain = height_inside(true, None);
        let (file, remote) = (Some(Question::File(7)), Some(Question::Remote));

        // A question came and pushed the row of icons down under the pointer.
        assert!(has_moved(Some((None, plain)), (remote, plain + 116.)));
        // It left, by an answer or because the phone took it back, and the chosen part's switch
        // came up to where "No thanks" was.
        assert!(has_moved(Some((remote, plain + 116.)), (None, plain)));
        // The next one took its place, as tall or not.
        assert!(has_moved(
            Some((file, plain + 116.)),
            (remote, plain + 116.)
        ));
        // The same one grew by the line that says another waits.
        assert!(has_moved(Some((file, plain + 116.)), (file, plain + 139.)));
        // The phone is gone, and the bottom came up.
        assert!(has_moved(
            Some((None, plain)),
            (None, height_inside(false, None))
        ));
        // Nothing moved: another part was chosen, a file went on, a copy arrived.
        assert!(!has_moved(Some((None, plain)), (None, plain)));
        assert!(!has_moved(Some((file, plain + 116.)), (file, plain + 116.)));
        // It opened. Only a question can have opened it unasked, under the pointer.
        assert!(!has_moved(None, (None, plain)));
        assert!(has_moved(None, (file, plain + 116.)));

        // For half a second after that, no press counts, wherever it lands: on an answer, a
        // switch, a cross, "Show", "Stop" or "Quit".
        for since in [0, 1, 120, 300, 499] {
            assert!(!takes_presses(Some(millis(since))), "{since}");
        }
        assert!(takes_presses(Some(READABLE_AFTER)) && takes_presses(Some(millis(9000))));
        // Nothing has moved since it opened.
        assert!(takes_presses(None));
    }

    #[test]
    fn an_answer_only_counts_for_the_question_that_stands_there() {
        let millis = Duration::from_millis;
        // It just appeared.
        assert!(!may_answer(true, Some(millis(0))) && !may_answer(true, Some(millis(300))));
        assert!(may_answer(true, Some(millis(500))) && may_answer(true, Some(millis(9000))));
        // Another question is there by now, or none.
        assert!(!may_answer(false, Some(millis(9000))) && !may_answer(false, None));
    }

    #[test]
    fn a_question_opens_it_on_files() {
        for last in Part::ALL {
            // What was copied and what the phone was told don't show unasked.
            assert_eq!(part_on_opening(OpenedBy::Question, last), Part::Files);
            assert_eq!(part_on_opening(OpenedBy::Person, last), last);
        }
    }

    #[test]
    fn asking_for_a_window_of_its_own_never_closes_it() {
        let millis = Duration::from_millis;
        // Under the icon a second click closes it.
        assert_eq!(when_asked_for(Some(true), None), Asked::Close);
        // "Open the panel" on Linux: it may be behind other windows.
        for closed_ago in [None, Some(millis(0)), Some(millis(5000))] {
            assert_eq!(when_asked_for(Some(false), closed_ago), Asked::ComeForward);
        }
        assert_eq!(when_asked_for(None, None), Asked::Open);
        assert_eq!(when_asked_for(None, Some(SAME_CLICK)), Asked::Open);
        // The click that closed it a moment ago.
        assert_eq!(when_asked_for(None, Some(millis(120))), Asked::Nothing);
    }

    #[test]
    fn closing_it_by_hand_gives_the_keyboard_back() {
        // Esc or its cross: the window of SyncBridge that had the keyboard has it again.
        assert_eq!(
            keyboard_goes_to(true, Some("the big window")),
            Some("the big window")
        );
        // Another app had it, and gets it back from the system: there's nothing to do.
        assert_eq!(keyboard_goes_to::<&str>(true, None), None);
        // A click somewhere else closed it. The keyboard is where that click put it.
        assert_eq!(keyboard_goes_to(false, Some("the big window")), None);
    }

    #[test]
    fn says_when_more_questions_wait() {
        assert_eq!(more_wait(0), None);
        assert_eq!(more_wait(1).unwrap(), "1 more is waiting for its answer");
        assert_eq!(
            more_wait(3).unwrap(),
            "3 more are waiting for their answers"
        );
    }

    #[test]
    fn nothing_moves_when_the_part_changes_and_a_question_makes_room() {
        // The row, the part and the bottom are always as tall, whatever is chosen.
        let plain = height_inside(true, None);
        assert_eq!(plain, 44. + 60. + 232. + 53.);
        assert_eq!(height_inside(true, Some(116.)), plain + 116.);
        // Without a phone there are no parts: the phone's place, one button, and the bottom.
        assert_eq!(height_inside(false, None), 44. + 46. + 53.);
        assert_eq!(height_inside(false, Some(116.)), height_inside(false, None));
    }

    fn file(direction: Direction, status: Status) -> Transfer {
        Transfer {
            id: 0,
            name: "Beach.jpg".into(),
            size: 3_800_000,
            files: None,
            direction,
            status,
            path: Some("/Users/zoe/Downloads/SyncBridge/Beach.jpg".into()),
        }
    }

    #[test]
    fn a_file_says_which_way_it_went_in_the_bubbles_words() {
        use Direction::{FromPhone, ToPhone};
        let says = |direction, status| about_file(&file(direction, status));
        let done = || Status::Finished {
            at: SystemTime::now(),
        };
        assert_eq!(says(ToPhone, done()), ("It arrived".into(), false));
        assert_eq!(
            says(FromPhone, done()),
            ("Saved in Downloads/SyncBridge".into(), false)
        );
        let moving = Status::Active {
            bytes_done: 2_400_000,
            seconds_left: None,
        };
        assert_eq!(says(FromPhone, moving), ("2.4 MB of 3.8 MB".into(), false));
        assert_eq!(says(ToPhone, Status::Waiting), ("Up next".into(), false));
        let failed = Status::Failed {
            reason: "Zoë’s phone is away".into(),
        };
        assert_eq!(says(ToPhone, failed), ("Zoë’s phone is away".into(), true));
    }
}
