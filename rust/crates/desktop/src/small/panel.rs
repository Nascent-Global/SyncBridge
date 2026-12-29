//! The panel under the menu bar icon: everything the app does, without the big window. With a
//! phone: the phone on top with "Ring my phone" and "Disconnect", a row of four icons for Files,
//! Clipboard, Alerts and Remote, the chosen part, and "Open SyncBridge", "Settings" and "Quit" at
//! the bottom. Without one: the code to scan, and the number to compare when a phone asks
//! (`panel/pairing.rs`). And Settings are a page inside it (`panel/pages.rs`). `shows` says which of these it is.
//!
//! Where SyncBridge never ran, none of that comes yet. The first start is in the window, and
//! the panel only says so, with the button that opens the window (`Shows::SetUp`).
//!
//! Each part is its screen's whole list, made by that screen for this narrower place, and it
//! scrolls inside the part (`panel/parts.rs`). So nothing is only in the window.
//!
//! In Material it's the compact panel of round 17 (`panel/material.rs`): 330 wide, the phone on
//! one line with "Disconnect" as a small button and "Ring my phone" as a round one, the four
//! parts as icons, the chosen part's name once on the first line of its pane, and "Settings"
//! and "Quit" as two equal buttons. Its pane is as tall as what it holds, so the window
//! follows what was measured, and the bottom row takes no press for half a second after that
//! moved it. "Open SyncBridge" is the first line of its Settings. What a page does is here,
//! once, for both looks.
//!
//! It's the bubble that already hangs from the icon, grown. Unlike the bubble it takes the
//! keyboard, because someone opened it: it closes on Esc and on a click anywhere else, and the
//! keyboard is then back where it was, because SyncBridge never came to the front for it.
//!
//! Nothing here decides anything about files, copies, alerts, the remote, pairing or the
//! choices. Every control calls what the big window's same control calls, on the same screens,
//! which live outside any window. So the two can't come apart.
//!
//! While the phone is away, the row and the part are greyed and aren't there for the pointer,
//! the keyboard or a screen reader: words over them say that it's away, with "Try again". What
//! doesn't need the phone stays: "Disconnect", "Open SyncBridge", "Settings" and "Quit".
//!
//! "Disconnect" only asks. The question takes the place of the row and the part, with the
//! keyboard on "Stay connected", and Esc means that too.
//!
//! A question from the phone sits above the row of icons while the panel is open. While it's
//! closed, the bubble asks as before. A question pushes down what's under it, and takes it back
//! up when it leaves. So whenever that changes, or the page does, the whole panel takes no press
//! for half a second: see `takes_presses`. Nothing looks different for it. What's under the
//! pointer still lights up, and half a second is too short to dim anything for.
//!
//! On Windows the icon is beside the clock at the bottom, so the same panel opens upwards from
//! it, as what Windows calls a flyout: no tail, corners of 8, 12 from the edges, and the same
//! rules for the keyboard and for a click anywhere else. It grows upwards when a question comes.
//!
//! Where nothing can hang from an icon, as on Linux, the same panel is a small window of its own,
//! with a bar that the app draws. That one stays until it's closed, and a question that's in it
//! then waits there and on the Files screen: closing it is someone's answer for now.

mod material;
mod pages;
mod pairing;
mod parts;

use std::time::{Duration, Instant};

use gpui::{
    AnyWindowHandle, App, Bounds, Context, DispatchPhase, Div, Entity, ExternalPaths, FocusHandle,
    Focusable, KeyDownEvent, MouseDownEvent, Role, SharedString, Subscription, Task, Window,
    WindowBackgroundAppearance, WindowBounds, WindowDecorations, WindowId, WindowKind,
    WindowOptions, canvas, div, point, prelude::*, px, size,
};
use syncbridge_core::Phone;

use super::bubble::{
    TAIL, corners_now, count_lines, hangs_with, plain_window_this_wide, under_this_wide,
};
use super::{ROW, file_row, wide};
use crate::alerts::{battery_says, is_low};
use crate::app::{First, PRESS_AGAIN, SyncBridge, before_disconnecting, wake_pointer};
use crate::background;
use crate::permissions::Known;
use crate::screens::{
    CANNOT_RECEIVE, ClipboardScreen, ConnectScreen, FilesScreen, GoToPart, NOTHING_KEPT,
    NotificationsScreen, Question, READABLE_AFTER, RingButton, Screen, SettingsScreen, Whereabouts,
    how_much, may_it_control, may_it_open, readable,
};
use crate::theme::{self, COVER, Theme};
use crate::tray::{IconPlace, TrayPlace};
use crate::ui::Type;
use crate::ui::{
    Follows, Glide, Motion, artwork, button, danger_button, drawn_battery, focus_of,
    follow_reduce_motion, follow_tab, follow_window, icon, on, primary_button, ring_inside,
    row_button, switch_in, window_drag_area,
};

/// How wide it is under the icon, and as a window of its own.
const WIDTH: f32 = 330.;
const OWN_WIDTH: f32 = 348.;
/// The room inside it all round.
const PADDING: f32 = 12.;
/// How long the panel takes to get to another height, and what's in its pane to fade in under
/// "Reduce motion", where the height changes at once.
const GROWING: Duration = Duration::from_millis(200);
/// The narrowest it counts itself as, however narrow a tiling window manager makes it.
const NARROWEST: f32 = 200.;
/// The lowest its window is ever asked to be, and how far it stays from the bottom of the
/// screen that it hangs on.
const LOWEST: f32 = 96.;
const FROM_BOTTOM: f32 = 12.;
/// The bar that the app draws on a window of its own, with the line under it.
const BAR: f32 = 36. + 1.;
/// The phone on top, the row of icons, the chosen part, and what's at the bottom, each with the
/// room above it. Every part is as high as the others, so nothing moves when the part changes.
const HEAD: f32 = 44.;
/// What's done with the phone itself, under its name: "Ring my phone" and "Disconnect".
const ACTIONS: f32 = 12. + 32.;
const ROW_OF_PARTS: f32 = 12. + 48.;
const PART: f32 = 232.;
const FOOT: f32 = 12. + 1. + 12. + 28.;
/// How much of the row of parts still shows while the phone is away.
const GHOST: f32 = 0.28;

/// How tall the pieces of Classic's panel are. Material's is the compact one, which is as
/// tall as what it holds: `panel/material.rs`.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Sizes {
    /// "Ring my phone" and "Disconnect", with the room above them.
    actions: f32,
    /// The row of parts with the room above it, and that room.
    row_of_parts: f32,
    above_parts: f32,
    /// The bottom row with the room above it.
    foot: f32,
    /// A button.
    button: f32,
}

impl Sizes {
    const CLASSIC: Self = Self {
        actions: ACTIONS,
        row_of_parts: ROW_OF_PARTS,
        above_parts: ROW_OF_PARTS - 48.,
        foot: FOOT,
        button: 32.,
    };
    /// Everything above the bottom row with a phone. A page of Settings is as tall, so the
    /// bottom stays where it is when someone goes there and back.
    fn body(self) -> f32 {
        HEAD + self.actions + self.row_of_parts + PART
    }

    /// Everything in the panel with a phone. `question` is how tall the phone's question is.
    fn with_phone(self, question: Option<f32>) -> f32 {
        self.body() + question.unwrap_or(0.) + self.foot
    }
}

/// What the line under the phone's name says, the most pressing first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum HeadSays {
    /// A few words: that it connects by itself, or how ringing it goes.
    Words(&'static str),
    Away,
    /// The phone controls this computer.
    InUse,
    /// How full its battery is, if that's known, and whether that's low.
    Battery(Option<(u8, bool)>, bool),
}

fn head_says(
    whereabouts: Whereabouts,
    about_ring: Option<&'static str>,
    is_used: bool,
    battery: Option<(u8, bool)>,
) -> HeadSays {
    match (whereabouts, about_ring) {
        (Whereabouts::Looking, _) => HeadSays::Words("It connects by itself"),
        (Whereabouts::Away, _) => HeadSays::Away,
        (_, Some(about_ring)) => HeadSays::Words(about_ring),
        _ if is_used => HeadSays::InUse,
        _ => HeadSays::Battery(battery, battery.is_some_and(is_low)),
    }
}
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

    /// The part that's this screen's. Settings have none: they're a page of their own.
    fn of(screen: Screen) -> Option<Part> {
        Self::ALL.into_iter().find(|part| part.screen() == screen)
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

/// What someone chose to look at. What the panel shows also depends on the phone: see `shows`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Page {
    /// The phone and its parts, or the code without a phone.
    Parts,
    Settings,
}

/// What the panel shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shows {
    /// No phone: the code to scan.
    Code,
    /// No phone, and one is being connected: the number to compare.
    Number,
    /// The phone, the row of parts, and the chosen part.
    Parts,
    /// The same with the row and the part out of reach, because the phone is away.
    Away,
    /// "Disconnect (phone)?"
    Leaving,
    /// Settings, or the page of permissions that they lead to.
    Settings,
    /// What this computer doesn't allow yet, once, for someone who had SyncBridge before
    /// there was a first start.
    FirstPermissions,
    /// SyncBridge never ran here. Its first start is in the window, and the panel says so.
    SetUp,
}

impl Shows {
    /// Whether the row of parts and the chosen part are there to be used: for the pointer, the
    /// keyboard and a screen reader alike. While the phone is away there's only a picture of
    /// the row, which is none of these.
    fn offers_parts(self) -> bool {
        self == Shows::Parts
    }
}

/// Which page it is. `page` is what someone chose, `is_number_asked` says that a phone is being
/// connected by comparing a number, `is_leaving` that someone pressed "Disconnect", and
/// `first` which first start is still due. The whole one is done in the window, so the panel
/// only says where: nothing of the panel's own comes before it but Settings and "Quit".
fn shows(
    page: Page,
    has_phone: bool,
    is_number_asked: bool,
    whereabouts: Whereabouts,
    is_leaving: bool,
    first: Option<First>,
) -> Shows {
    if !has_phone {
        return match (is_number_asked, page, first) {
            // A phone that asks can only be answered there, so that comes before Settings.
            (true, _, _) => Shows::Number,
            (false, Page::Settings, _) => Shows::Settings,
            // The first start comes before the code.
            (false, Page::Parts, Some(First::Whole)) => Shows::SetUp,
            (false, Page::Parts, Some(First::Missing)) => Shows::FirstPermissions,
            (false, Page::Parts, None) => Shows::Code,
        };
    }
    if is_leaving {
        return Shows::Leaving;
    }
    match first {
        Some(First::Whole) => return Shows::SetUp,
        Some(First::Missing) => return Shows::FirstPermissions,
        None => {}
    }
    match (page, whereabouts) {
        (Page::Settings, _) => Shows::Settings,
        (Page::Parts, Whereabouts::Away) => Shows::Away,
        // While it's still being looked for, nothing is taken away yet: it takes seconds.
        (Page::Parts, Whereabouts::Here | Whereabouts::Looking) => Shows::Parts,
    }
}

/// Where the keyboard is put when the page changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Keyboard {
    /// The answer that changes nothing, so Enter does no harm.
    StayConnected,
    /// The button under the phone's name that asked.
    Disconnect,
}

/// `None` leaves the keyboard where it is. If what had it is gone, the panel itself has it
/// (`ui::follow_window`), and never an answer: not to the phone's question, not to the number,
/// and not "Disconnect".
fn keyboard_after(before: Option<Shows>, now: Shows) -> Option<Keyboard> {
    match (before, now) {
        (Some(Shows::Leaving), Shows::Leaving) => None,
        (_, Shows::Leaving) => Some(Keyboard::StayConnected),
        // "Stay connected", or Esc.
        (Some(Shows::Leaving), Shows::Parts | Shows::Away) => Some(Keyboard::Disconnect),
        _ => None,
    }
}

/// What Esc does. Only on the phone's parts, the code or the number is there nothing to go
/// back from, so there it closes the panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Escape {
    Close,
    /// "Stay connected".
    Stay,
    /// A page back.
    Back,
    /// "Done".
    Done,
}

/// The page for someone who had SyncBridge before only lists what isn't allowed yet: "Done"
/// there marks it as seen and nothing else, and Esc means that. Where the panel says that
/// the first start is in the window, Esc puts the panel away and changes nothing.
fn on_escape(shows: Option<Shows>) -> Escape {
    match shows {
        Some(Shows::Leaving) => Escape::Stay,
        Some(Shows::Settings) => Escape::Back,
        Some(Shows::FirstPermissions) => Escape::Done,
        _ => Escape::Close,
    }
}

/// What the panel says while SyncBridge never ran here: what to do first, and why there.
/// The first start has every permission with its sentence and its drawing, which the window
/// has room for.
fn set_up_says() -> (&'static str, &'static str) {
    let means = if cfg!(target_os = "macos") {
        "Open SyncBridge once and allow what it needs on this Mac. After that, everything is here."
    } else {
        "Open SyncBridge once and allow what it needs on this computer. After that, everything is here."
    };
    ("Set up SyncBridge first", means)
}

/// What stands over the parts while the phone can't be reached: that it's away, and that
/// nothing is kept for later. If the link to it couldn't even be started, that and why, in the
/// Files screen's words, because then "Try again" is about that.
fn cover_says(phone: &str, problem: Option<String>) -> (String, String) {
    match problem {
        Some(problem) => (CANNOT_RECEIVE.into(), problem),
        None => (format!("{phone} is away"), NOTHING_KEPT.into()),
    }
}

/// What "Ring my phone" is called for a screen reader while it can't be pressed.
fn cannot_ring(name: &str, phone: &str, is_away: bool) -> String {
    if is_away {
        format!("{name}. It can’t be pressed while {phone} is away")
    } else {
        format!("{name}. It can’t be pressed right now")
    }
}

/// The line above the bottom of the panel, and whether it's about something that went wrong.
/// Asking for the second press of the quit shortcut comes first, because it only stands for
/// two seconds. Otherwise what went wrong with remembering the phone, while the app says it.
fn said_above_foot(asks_to_quit: bool, problem: Option<&str>) -> Option<(String, bool)> {
    if asks_to_quit {
        Some((PRESS_AGAIN.into(), false))
    } else {
        problem.map(|problem| (problem.to_owned(), true))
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

/// The page, and the number that's compared on it, as they were last drawn.
type Showed = (Shows, Option<String>);

/// Whether the page changed under the pointer, or the number that's asked about. When it's
/// drawn for the first time only a number counts, which someone has to read before answering.
fn has_turned(before: Option<&Showed>, now: &Showed) -> bool {
    match before {
        Some(before) => before != now,
        None => now.0 == Shows::Number,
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

/// How wide the panel counts itself as a window of its own, in a window that's really this
/// wide. Never so narrow that no word has room: then it's counted as that wide, and what's
/// in it is cut at its end.
fn own_width(window: f32) -> f32 {
    window.max(NARROWEST)
}

/// How tall the panel's window is at this place for this much inside it: the room inside it
/// all round and its line, and the tail under the icon or the bar of a window of its own.
fn height_of_window(place: PanelPlace, inside: f32) -> f32 {
    let around = inside + PADDING * 2. + 2.;
    match place {
        PanelPlace::Under(_) => TAIL.1 + around,
        PanelPlace::Above(_) => around,
        PanelPlace::Window => BAR + around,
    }
}

/// How tall the panel's window may get under the icon: from 2 under the menu bar down to
/// a little above the bottom of that screen. What doesn't fit then scrolls inside it.
fn room_under(screen_tall: f32, icon_bottom: f32) -> f32 {
    screen_tall - (icon_bottom + 2.) - FROM_BOTTOM
}

/// The height that the window is asked to have, for what was counted or measured: never
/// under `LOWEST`, and never more than there's `room` for on its screen. `None` for what's
/// no height at all. macOS answers a height under nothing by putting the window in the
/// bottom left corner of the screen, where it then stays, and one that's no number by
/// ending the app. So nothing but this decides what the window is asked.
fn asked_tall(wanted: f32, room: Option<f32>) -> Option<f32> {
    if !wanted.is_finite() {
        return None;
    }
    let most = room.filter(|room| room.is_finite()).unwrap_or(f32::MAX);
    Some(wanted.min(most).max(LOWEST))
}

/// How tall the card under the icon is: what the window has under its tail. It's the
/// window's own height that counts, and not the one the panel is on its way to: the window
/// follows a frame later, and the place that scrolls measures itself against the window
/// (`material::window_for`). A card that's drawn for another height than the window's gets
/// an answer there that's off by the difference, and the height goes after it.
fn card_tall(window: f32) -> f32 {
    (window - TAIL.1).max(0.)
}

/// Whether the bottom row has moved: the compact panel was measured to want another height
/// than the one it had. `before` is `None` the first time a page is measured, which is no
/// change that anyone saw.
fn moves_the_bottom(before: Option<f32>, now: f32) -> bool {
    before.is_some_and(|before| before != now)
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

/// How tall everything in the panel is with a phone, without what's around it. `question` is
/// how tall the phone's question is, if there's one. These are Classic's own measures, which
/// the tests hold `Sizes::CLASSIC` to.
#[cfg(test)]
fn height_with_phone(question: Option<f32>) -> f32 {
    HEAD + ACTIONS + question.unwrap_or(0.) + ROW_OF_PARTS + PART + FOOT
}

pub struct Panel {
    app: Entity<SyncBridge>,
    files: Entity<FilesScreen>,
    clipboard: Entity<ClipboardScreen>,
    notifications: Entity<NotificationsScreen>,
    connect: Entity<ConnectScreen>,
    settings: Entity<SettingsScreen>,
    known: Entity<Known>,
    part: Part,
    /// What someone chose to look at, and whether they pressed "Disconnect".
    page: Page,
    is_leaving: bool,
    /// The quit shortcut was pressed once, and the panel asks for the second press.
    quit_hint: bool,
    /// From when it was asked to open, also while the window isn't there yet.
    place: Option<PanelPlace>,
    window: Option<AnyWindowHandle>,
    /// How tall the window is. That changes with a question.
    height: f32,
    /// Under the icon: how tall it may get on that screen.
    room: Option<f32>,
    /// Where the tail points, from the left of the window.
    tail: f32,
    /// How wide it really is as a window of its own. It asks for `OWN_WIDTH`, and a tiling
    /// window manager gives it whatever it likes.
    own_width: f32,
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
    showed: Option<Showed>,
    moved: Option<Instant>,
    /// The compact panel: how tall its window is on its way to being, how tall the page
    /// that's drawn was measured to want it, and when that last moved the bottom row.
    tall: Glide,
    measured: Option<f32>,
    foot_moved: Option<Instant>,
    /// Another part was chosen: what's in the pane fades in under "Reduce motion".
    changed: Motion,
    /// On Windows: the page it opened on or turned to, and how tall the window is for it. It
    /// keeps that until the page turns or it closes.
    kept: Option<(Shows, f32)>,
    /// The line of the first start that someone opened by clicking it.
    opened_line: Option<crate::permissions::Permission>,
    /// The window of SyncBridge that had the keyboard when the panel opened, and whether
    /// someone closed the panel by hand.
    came_from: Option<AnyWindowHandle>,
    closed_by_hand: bool,
    /// The window's own, and the row of icons, which is one stop for Tab.
    focus: FocusHandle,
    row: FocusHandle,
    /// "Disconnect" under the phone's name, and "Stay connected" in the question it asks.
    leaves: FocusHandle,
    stays: FocusHandle,
    /// The lines of a page of Settings, which scroll, and the page they were last drawn for.
    list: Follows,
    listed: &'static str,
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
        let (connect, settings) = (read.connect.clone(), read.settings.clone());
        // It shows what the screens know, so it's drawn again whenever one of them changes.
        let watching = vec![
            cx.observe(&app, |_, _, cx| cx.notify()),
            cx.observe(&files, |this, _, cx| this.follow(cx)),
            cx.observe(&clipboard, |_, _, cx| cx.notify()),
            cx.observe(&notifications, |_, _, cx| cx.notify()),
            cx.observe(&connect, |_, _, cx| cx.notify()),
            cx.observe(&settings, |_, _, cx| cx.notify()),
            // A line of "What you can do" was pressed in the panel's Settings.
            cx.subscribe(&settings, |this, _, go: &GoToPart, cx| {
                this.go_to_part(go.0, cx);
            }),
            cx.observe(&known, |_, _, cx| cx.notify()),
        ];
        let stop = |cx: &mut Context<Self>| cx.focus_handle().tab_index(0).tab_stop(true);
        Self {
            app,
            files,
            clipboard,
            notifications,
            connect,
            settings,
            known,
            part: Part::Files,
            page: Page::Parts,
            is_leaving: false,
            quit_hint: false,
            place: None,
            window: None,
            height: 0.,
            room: None,
            own_width: OWN_WIDTH,
            tail: 0.,
            scale: 1.,
            closed: None,
            releasing: None,
            following: None,
            shape: None,
            showed: None,
            moved: None,
            tall: Glide::new(0., GROWING),
            measured: None,
            foot_moved: None,
            changed: Motion::new(true, GROWING),
            kept: None,
            opened_line: None,
            came_from: None,
            closed_by_hand: false,
            focus: cx.focus_handle(),
            row: cx.focus_handle(),
            leaves: stop(cx),
            stays: stop(cx),
            list: Follows::default(),
            listed: "",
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
        self.room = None;
        self.height = self.height_around(place, self.opens_tall(place, cx));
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
                let on_screen = screen.bounds().size;
                let wide = on_screen.width / px(1.);
                let (left, tail) = under_this_wide(icon.middle, wide, corners_now(), WIDTH);
                self.tail = tail;
                // Not taller than the screen has room for under the icon.
                self.room = Some(room_under(on_screen.height / px(1.), icon.bottom));
                self.height = asked_tall(self.height, self.room).unwrap_or(self.height);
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
        // Someone is looking: without a phone the code is made and phones are looked for, as
        // when the window opens.
        self.app.update(cx, |app, cx| app.panel_opened(true, cx));
        self.looked_at(cx);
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
                plain_window_this_wide(WIDTH);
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
                let _ = this.update(cx, |this, cx| this.forget(cx));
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
            self.forget(cx);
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
        if may_answer(is_asked, self.since_moved()) {
            self.files
                .update(cx, |files, cx| files.answer(to, accept, cx));
        }
    }

    /// Nothing is left of the last time it was open: the next time starts from the beginning,
    /// also for a question that was in it, and with the phone and not with Settings. Nobody is
    /// looking any more, so unless the window is open, this computer stops looking for phones.
    fn forget(&mut self, cx: &mut Context<Self>) {
        self.place = None;
        self.window = None;
        self.room = None;
        self.releasing = None;
        self.following = None;
        self.shape = None;
        self.showed = None;
        self.moved = None;
        self.measured = None;
        self.foot_moved = None;
        self.kept = None;
        self.opened_line = None;
        self.came_from = None;
        self.closed_by_hand = false;
        self.page = Page::Parts;
        self.is_leaving = false;
        self.quit_hint = false;
        self.app.update(cx, |app, cx| app.panel_opened(false, cx));
    }

    /// How long ago what's in the panel last moved under the pointer.
    fn since_moved(&self) -> Option<Duration> {
        self.moved.map(|moved| moved.elapsed())
    }

    /// Whether this is the page that's drawn right now, and has stood still long enough for
    /// an answer on it to count. The keyboard gets here too.
    fn may_answer_on(&self, page: Shows) -> bool {
        let is_shown = self
            .showed
            .as_ref()
            .is_some_and(|(shows, _)| *shows == page);
        may_answer(is_shown, self.since_moved())
    }

    /// "Disconnect" under the phone's name only asks, and "Stay connected" takes that back.
    fn leave(&mut self, asks: bool, cx: &mut Context<Self>) {
        self.is_leaving = asks;
        cx.notify();
    }

    /// "Disconnect" in the question. It goes the way the window's goes.
    fn disconnect(&mut self, cx: &mut Context<Self>) {
        if self.may_answer_on(Shows::Leaving) {
            self.is_leaving = false;
            self.app.update(cx, |app, cx| app.disconnect(cx));
            cx.notify();
        }
    }

    /// "Try again", while the phone is away.
    fn look_again(&mut self, cx: &mut Context<Self>) {
        self.files.update(cx, |files, cx| files.look_again(cx));
    }

    /// An answer about the number. `seen` is the number that was there when the button was
    /// drawn. It goes where the window's answers go, which only take it for the number that's
    /// asked about by then.
    fn answer_number(&mut self, agrees: bool, seen: Option<String>, cx: &mut Context<Self>) {
        let is_asked = self.showed.as_ref() == Some(&(Shows::Number, seen.clone()));
        if !may_answer(is_asked, self.since_moved()) {
            return;
        }
        self.connect
            .update(cx, |connect, cx| match (agrees, &seen) {
                (true, Some(number)) => connect.agree(number, cx),
                (false, Some(number)) => connect.refuse(number, cx),
                // No number is on the panel, so there's nothing to answer.
                (_, None) => {}
            });
    }

    /// "Settings" at the bottom: the page inside the panel, from its top.
    fn open_settings(&mut self, cx: &mut Context<Self>) {
        self.page = Page::Settings;
        self.settings.update(cx, |settings, cx| settings.opened(cx));
        cx.notify();
    }

    /// The way back: from Permissions to Settings, and from Settings to the phone.
    fn back(&mut self, cx: &mut Context<Self>) {
        let was_inside = self.settings.update(cx, |settings, cx| settings.back(cx));
        if !was_inside {
            self.page = Page::Parts;
        }
        cx.notify();
    }

    /// "Done" under the permissions that came up after the first pairing. It's the window's.
    fn done_with_permissions(&mut self, cx: &mut Context<Self>) {
        self.app.update(cx, |app, cx| app.welcomed(cx));
        cx.notify();
    }

    fn escape(&mut self, cx: &mut Context<Self>) {
        match on_escape(self.showed.as_ref().map(|(shows, _)| *shows)) {
            Escape::Close => self.close_by_hand(cx),
            Escape::Stay => self.leave(false, cx),
            Escape::Back => self.back(cx),
            Escape::Done => self.done_with_permissions(cx),
        }
    }

    /// Whether it's a window of its own, which a tiling window manager can make any size.
    fn is_own_window(&self) -> bool {
        matches!(self.place, Some(PanelPlace::Window))
    }

    /// How much room there is across for what's in it.
    fn room(&self) -> f32 {
        let width = match self.place {
            Some(PanelPlace::Window) => self.own_width,
            _ => WIDTH,
        };
        width - 2. - PADDING * 2.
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
        if self.part != part {
            self.changed.jump(false);
            self.changed.set(true);
        }
        self.part = part;
        self.looked_at(cx);
        cx.notify();
    }

    /// "What you can do" leads to one of the parts: that part, and not Settings any more.
    fn go_to_part(&mut self, screen: Screen, cx: &mut Context<Self>) {
        if let Some(part) = Part::of(screen) {
            self.page = Page::Parts;
            self.choose(part, cx);
        }
    }

    /// Someone has the phone's notifications in front of them, so none of them is new any
    /// more: the number beside Alerts in the window's sidebar goes by that.
    fn looked_at(&mut self, cx: &mut Context<Self>) {
        if self.is_open() && self.part == Part::Alerts {
            self.notifications.update(cx, |list, cx| list.seen(cx));
        }
    }

    /// The window that the panel is, while it's open.
    pub fn window(&self) -> Option<AnyWindowHandle> {
        self.window
    }

    /// Asks for a second press of the quit shortcut, or stops asking (`background.rs`). The
    /// panel asks itself, so that no window has to open for it.
    pub fn hint_at_quitting(&mut self, show: bool, cx: &mut Context<Self>) {
        self.quit_hint = show;
        cx.notify();
    }

    /// How tall the window is for this much inside it.
    fn height_around(&self, place: PanelPlace, inside: f32) -> f32 {
        height_of_window(place, inside)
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
        let place = PanelPlace::Above(tray);
        let height = self.height_around(place, self.opens_tall(place, cx));
        let [left, top, _, _] = above(tray, self.scale, WIDTH, height)?;
        let corner = point(px(left as f32 / self.scale), px(top as f32 / self.scale));
        Some((
            Bounds::new(corner, size(px(WIDTH), px(height))),
            screen.id(),
        ))
    }

    /// How tall everything in the panel is when it opens at this place, before anything was
    /// drawn. Classic's is as tall with a phone whatever it shows. The compact one counts
    /// what it will show, and is measured once it's drawn.
    fn opens_tall(&self, place: PanelPlace, cx: &App) -> f32 {
        if theme::chosen().0 == theme::Look::Classic {
            return Sizes::CLASSIC.with_phone(None);
        }
        let app = self.app.read(cx);
        let shows = shows(
            self.page,
            app.phone.is_some(),
            self.connect.read(cx).is_asking(),
            self.files.read(cx).whereabouts(),
            false,
            app.first(cx),
        );
        self.counted(shows, matches!(place, PanelPlace::Above(_)), cx)
    }

    /// The compact panel was drawn, and for everything on its page to show, its window would
    /// have to be this tall. It goes there over 200 ms, or at once under "Reduce motion" and
    /// the first time a page is measured, which is no change that anyone saw. On Windows it
    /// keeps the height it opened with, so the row of icons never moves from under the
    /// pointer.
    pub(super) fn wants(&mut self, window_tall: f32, cx: &mut Context<Self>) {
        let Some(place) = self.place else { return };
        if matches!(place, PanelPlace::Above(_)) {
            return;
        }
        let window_tall = window_tall.round();
        if self.measured == Some(window_tall) {
            return;
        }
        let before = self.measured.replace(window_tall);
        if material::jumps(before.is_none()) {
            self.tall.jump(window_tall);
        } else {
            self.tall.go(window_tall);
        }
        // The bottom row moves with it, so a press on its way there doesn't count.
        if moves_the_bottom(before, window_tall) {
            self.foot_moved = Some(Instant::now());
        }
        cx.notify();
    }

    /// Whether "Settings" and "Quit" take a press: not in the half second after a change of
    /// the pane's height moved them.
    pub(super) fn foot_takes_presses(&self) -> bool {
        takes_presses(self.foot_moved.map(|moved| moved.elapsed()))
    }

    /// How clear what's in the pane is: it fades in after another part was chosen, under
    /// "Reduce motion" only, where the height changes at once.
    pub(super) fn pane_shows(&self, window: &Window) -> f32 {
        if crate::ui::motion_is_reduced() {
            self.changed.fade(window)
        } else {
            1.
        }
    }

    /// How tall the compact panel's window is right now, for what it shows. When the page
    /// turned it starts from what's counted, and then follows what's measured.
    fn compact_tall(&mut self, shows: Shows, window: &mut Window, cx: &mut Context<Self>) -> f32 {
        let Some(place) = self.place else {
            return self.height;
        };
        let is_above = matches!(place, PanelPlace::Above(_));
        if is_above {
            // On Windows it opens upwards, so a height that followed the part would move the
            // row of icons from under the pointer. It has the height of its fullest part
            // from when it opened or the page turned, and keeps it.
            let kept = self.kept.filter(|(page, _)| *page == shows);
            let (_, tall) = *self.kept.insert(kept.unwrap_or_else(|| {
                (
                    shows,
                    self.height_around(place, self.counted(shows, true, cx)),
                )
            }));
            return tall;
        }
        let counted = self.height_around(place, self.counted(shows, false, cx));
        let before = self.showed.as_ref().map(|(shows, _)| *shows);
        if before != Some(shows) {
            self.measured = None;
            self.tall.jump(counted);
        }
        if !self.tall.is_there() {
            window.request_animation_frame();
        }
        self.tall.position()
    }

    fn fit(&mut self, inside: f32, window: &mut Window) {
        let Some(place) = self.place else { return };
        let height = self.height_around(place, inside);
        self.fit_window(height, window);
    }

    /// Makes the window this tall, if it isn't, within what a window can be asked
    /// (`asked_tall`).
    fn fit_window(&mut self, height: f32, window: &mut Window) {
        let Some(place) = self.place else { return };
        let Some(height) = asked_tall(height, self.room) else {
            return;
        };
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
        // Words are counted in lines for the width the window really has, or they'd be cut
        // where a tiling window manager made it narrower than it asked to be.
        if self.is_own_window() {
            self.own_width = own_width(window.viewport_size().width / px(1.));
        }
        let app = self.app.read(cx);
        let (phone, first) = (app.phone.clone(), app.first(cx));
        let said = said_above_foot(self.quit_hint, app.problem_said());
        let whereabouts = self.files.read(cx).whereabouts();
        let is_number_asked = self.connect.read(cx).is_asking();
        // Nobody is left to disconnect, and a phone that asks is answered before Settings.
        self.is_leaving &= phone.is_some();
        if phone.is_none() && is_number_asked {
            self.page = Page::Parts;
        }
        let shows = shows(
            self.page,
            phone.is_some(),
            is_number_asked,
            whereabouts,
            self.is_leaving,
            first,
        );
        if let Some(roles) = theme.material {
            return self
                .render_compact(theme, roles, shows, phone.as_ref(), said, window, cx)
                .into_any_element();
        }
        let (mut asked, mut number) = (None, None);
        let sizes = Sizes::CLASSIC;
        let (inside, height) = match (shows, &phone) {
            (Shows::Leaving, Some(phone)) => {
                let head = self.head(theme, phone, cx);
                let (question, tall) = self.leaving(theme, &phone.name, window, cx);
                let inside = div().child(head).child(question);
                (inside, HEAD + sizes.actions + tall + sizes.foot)
            }
            (Shows::Parts | Shows::Away, Some(phone)) => {
                let question = self.question(theme, window, cx);
                let files = self.files.read(cx);
                asked = files.question().filter(|_| question.is_some());
                let (question, tall) = question.unzip();
                let head = self.head(theme, phone, cx);
                let inside = div().child(head).children(question);
                let inside = if shows.offers_parts() {
                    let part = self.chosen_part(theme, window, cx);
                    inside.child(self.parts(theme, window, cx)).child(part)
                } else {
                    inside.child(self.away(theme, &phone.name, cx))
                };
                (inside, sizes.with_phone(tall))
            }
            (Shows::Settings, _) => {
                let page = self.settings_page(theme, sizes, window, cx);
                (page, sizes.body() + sizes.foot)
            }
            (Shows::FirstPermissions, _) => {
                let page = self.first_permissions(theme, sizes, window, cx);
                (div().child(page), sizes.body() + sizes.foot)
            }
            // As tall as the others, with what it says in the middle.
            (Shows::SetUp, _) => {
                let page = div()
                    .h(px(sizes.body()))
                    .flex()
                    .flex_col()
                    .justify_center()
                    .child(self.set_up(theme, cx));
                (div().child(page), sizes.body() + sizes.foot)
            }
            // Without a phone: the code, or the number.
            _ => {
                let (page, tall, seen) = self.pairing(theme, window, cx);
                number = seen;
                (div().child(page), tall + sizes.foot)
            }
        };
        // What went wrong with remembering the phone, which the window says over its bottom.
        let (said, said_tall) = said
            .map(|(said, went_wrong)| {
                let lines = count_lines(&said, 12., self.room(), window) as f32;
                let color = if went_wrong { theme.danger } else { theme.text };
                let said = div()
                    .flex_none()
                    .mt(px(12.))
                    .text_size(px(12.))
                    .line_height(px(16.))
                    .text_color(color)
                    .child(said);
                (said, 12. + 16. * lines)
            })
            .unzip();
        let height = height + said_tall.unwrap_or(0.);
        let inside = inside.children(said).child(self.foot(theme, shows, cx));

        let now = (shows, number);
        let before = self.showed.as_ref().map(|(shows, _)| *shows);
        if has_moved(self.shape, (asked, height)) || has_turned(self.showed.as_ref(), &now) {
            self.moved = Some(Instant::now());
        }
        match keyboard_after(before, shows) {
            Some(Keyboard::StayConnected) => window.focus(&self.stays, cx),
            Some(Keyboard::Disconnect) => window.focus(&self.leaves, cx),
            None => {}
        }
        self.shape = Some((asked, height));
        self.showed = Some(now);
        let moved = self.moved;
        self.fit(height, window);
        let around = height + PADDING * 2. + 2.;
        self.shell(theme, inside, around, moved, false, cx)
            .into_any_element()
    }
}

impl Panel {
    /// The compact panel: what it shows, as tall as that wants to be.
    fn render_compact(
        &mut self,
        theme: &'static Theme,
        roles: &'static crate::material::Roles,
        shows: Shows,
        phone: Option<&Phone>,
        said: Option<(String, bool)>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<Div> {
        let (inside, asked, number) = self.compact(theme, roles, shows, phone, said, window, cx);
        let tall = self.compact_tall(shows, window, cx);
        // A question that came, left or made room for the next one moves what's under it,
        // and so does another page: then nothing takes a press for a moment.
        let waiting = self.files.read(cx).more_questions() as f32;
        let now = (shows, number);
        let before = self.showed.as_ref().map(|(shows, _)| *shows);
        if has_moved(self.shape, (asked, waiting)) || has_turned(self.showed.as_ref(), &now) {
            self.moved = Some(Instant::now());
        }
        match keyboard_after(before, shows) {
            Some(Keyboard::StayConnected) => window.focus(&self.stays, cx),
            Some(Keyboard::Disconnect) => window.focus(&self.leaves, cx),
            None => {}
        }
        self.shape = Some((asked, waiting));
        self.showed = Some(now);
        self.fit_window(tall, window);
        // Under the icon the card fills the window as it is right now, as the flyout and a
        // window of its own do. The window gets to `tall` a frame later, and what's in the
        // card is measured against the window.
        let around = card_tall(window.viewport_size().height / px(1.));
        self.shell(theme, inside, around, self.moved, true, cx)
    }

    /// What's around everything in the panel, in both looks: the keys, the guard that takes
    /// no press right after something moved, files dropped on it, and its shape for where it
    /// is. `fills` says that what's inside fills the window, as the compact panel does.
    fn shell(
        &mut self,
        theme: &'static Theme,
        inside: Div,
        around: f32,
        moved: Option<Instant>,
        fills: bool,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<Div> {
        // It's the first to hear of a mouse button going down, before anything in the panel.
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
        let is_hanging = matches!(self.place, Some(PanelPlace::Under(_)) | None);
        let is_above = matches!(self.place, Some(PanelPlace::Above(_)));

        follow_tab(div(), &self.focus)
            .id("panel")
            .size_full()
            .map(|panel| {
                // Material's own size for ordinary words.
                if theme.is_material() {
                    Type::BodyMedium.on(panel)
                } else {
                    panel.text_size(px(13.))
                }
            })
            .text_color(theme.text)
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                if event.keystroke.key == "escape" {
                    this.escape(cx);
                }
            }))
            .child(guard)
            // Files can be dropped anywhere on it, and go like files dropped on the big window.
            // Not while the parts are out of reach, or there's no phone to send them to.
            .on_drag_move(wake_pointer)
            .on_drop(cx.listener(|this, paths: &ExternalPaths, _, cx| {
                let offers_parts = |(shows, _): &Showed| shows.offers_parts();
                if !this.showed.as_ref().is_some_and(offers_parts) {
                    return;
                }
                this.part = Part::Files;
                let paths = paths.paths().to_vec();
                this.files.update(cx, |files, cx| files.add(&paths, cx));
                cx.notify();
            }))
            .map(|panel| {
                if is_above {
                    panel.child(flyout(theme, inside, fills))
                } else if is_hanging {
                    panel.child(hangs_with(theme, inside, around, self.tail, PADDING))
                } else {
                    panel.child(self.own_window(theme, inside, fills, cx))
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
fn flyout(theme: &Theme, inside: Div, fills: bool) -> Div {
    div()
        .size_full()
        // Windows' own corners for what opens from its taskbar.
        .rounded(px(8.))
        .border_1()
        .border_color(theme.line)
        .bg(theme.raised)
        .overflow_hidden()
        .child(
            inside
                .when(fills, |inside| inside.size_full())
                .p(px(PADDING)),
        )
}

impl Panel {
    /// The panel as a window of its own: a bar on top with the app's name and a cross, which
    /// the window is moved by.
    fn own_window(&self, theme: &Theme, inside: Div, fills: bool, cx: &mut Context<Self>) -> Div {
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
                    // As big in both looks, because the bar is.
                    .size(px(26.))
                    .on_click(cx.listener(|this, _, _, cx| this.close_by_hand(cx))),
            );
        div()
            .size_full()
            .flex()
            .flex_col()
            .rounded(px(if theme.is_material() { 16. } else { 12. }))
            .border_1()
            .border_color(theme.line)
            .bg(theme.raised)
            .overflow_hidden()
            .child(bar)
            // The window asks for the height it needs, and a tiling window manager may give
            // it any other. The compact panel fills what it's given: its list takes what's
            // left and scrolls, and the bottom row stays at the bottom. Classic's is as tall
            // as it is, so there all of it scrolls, down to "Settings" and "Quit".
            .map(|window| {
                if fills {
                    let inside = inside.size_full().p(px(PADDING));
                    return window.child(div().flex_1().min_h_0().child(inside));
                }
                window.child(
                    div()
                        .id("panel in its window")
                        .flex_1()
                        .min_h_0()
                        .overflow_y_scroll()
                        .child(inside.p(px(PADDING))),
                )
            })
    }

    /// Which phone, and how things stand with it, in the sidebar's words. Under that, what's
    /// done with the phone itself: "Ring my phone" and "Disconnect", as in the big window.
    /// "Disconnect" only asks, and it's there while the phone is away too: a phone that's gone
    /// for good could never be taken off otherwise.
    fn head(&self, theme: &Theme, phone: &Phone, cx: &mut Context<Self>) -> Div {
        let app = self.app.read(cx);
        let files = self.files.read(cx);
        let battery = app.phone_battery;
        let whereabouts = files.whereabouts();
        let is_here = whereabouts == Whereabouts::Here;
        let is_away = whereabouts == Whereabouts::Away;
        // While it's away, the words over the parts say so, and here it's the name and a word.
        let name = if is_away {
            phone.name.clone()
        } else {
            app.about_phone(phone, cx)
        };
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
        let line = match head_says(whereabouts, about_ring, is_used, battery) {
            HeadSays::Words(words) => line.child(words),
            HeadSays::Away => line.child("Away"),
            HeadSays::InUse => line
                .text_color(theme.accent)
                .child(icon("trackpad", theme.accent).size(px(14.)))
                .child("In use"),
            HeadSays::Battery(battery, is_low) => {
                let color = if is_low { theme.danger } else { theme.muted };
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
                RingButton::Ring { can_press: false } => {
                    let says = cannot_ring(name, &phone.name, is_away);
                    return wide(cannot_press(theme, name)).aria_label(says);
                }
            };
            wide(looks).on_click(cx.listener(|this, _, _, cx| {
                this.files
                    .update(cx, |files, cx| files.press_ring_button(cx));
            }))
        });
        let leave = wide(on(theme.raised, theme, danger_button(theme, "Disconnect")))
            .track_focus(&self.leaves)
            .on_click(cx.listener(|this, _, _, cx| this.leave(true, cx)));

        let about = div()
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
                    .child(div().mt(px(2.)).flex().items_center().child(line)),
            );
        div().flex_none().child(about).child(
            div()
                .mt(px(ACTIONS - 32.))
                .flex()
                .gap(px(8.))
                .children(ring_button)
                .child(leave),
        )
    }

    /// The row and the part while the phone is away: a faint picture of the row, which nothing
    /// can press, reach with Tab or read out, and over it what happened and what to do. It
    /// lifts by itself when the phone is back.
    fn away(&self, theme: &Theme, phone: &str, cx: &mut Context<Self>) -> Div {
        let ghost = Part::ALL.map(|part| {
            let screen = part.screen();
            div()
                .flex_1()
                .h(px(48.))
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(2.))
                .child(icon(screen.icon(), theme.muted))
                .child(
                    div()
                        .text_size(px(12.))
                        .line_height(px(15.))
                        .text_color(theme.muted)
                        .child(screen.title()),
                )
        });
        let problem = self.files.read(cx).receive_problem().map(str::to_owned);
        let (is_away, means) = cover_says(phone, problem);
        let again = on(theme.grey, theme, primary_button(theme, "Try again"))
            .on_click(cx.listener(|this, _, _, cx| this.look_again(cx)));
        let cover = div()
            .id("away")
            .role(Role::Group)
            .aria_label(format!("{is_away}. {means}"))
            .absolute()
            .top(px(-6.))
            .left(px(-6.))
            .right(px(-6.))
            .bottom(px(-6.))
            .p(px(16.))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .rounded(px(12.))
            .bg(theme.grey.opacity(COVER))
            .text_color(theme.grey_text)
            // Nothing behind it is there to be pressed, and nothing should pass through it.
            .occlude()
            .child(
                div()
                    .max_w_full()
                    .text_center()
                    .text_size(px(15.))
                    .line_height(px(20.))
                    .child(is_away),
            )
            .child(
                div()
                    .mt(px(2.))
                    .max_w_full()
                    .text_center()
                    .text_size(px(12.))
                    .line_height(px(16.))
                    .child(means),
            )
            .child(div().mt(px(14.)).child(again));
        div()
            .relative()
            .flex_none()
            .mt(px(ROW_OF_PARTS - 48.))
            .h(px(48. + PART))
            .child(div().flex().gap(px(4.)).opacity(GHOST).children(ghost))
            .child(cover)
    }

    /// "Disconnect (phone)?", in the place of the row and the part, and how tall it is. The
    /// words are the window's. "Stay connected" is the main answer and has the keyboard.
    fn leaving(
        &self,
        theme: &Theme,
        phone: &str,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> (gpui::Stateful<Div>, f32) {
        let (title, means) = before_disconnecting(phone);
        let lines = |words: &str, size: f32| count_lines(words, size, self.room(), window) as f32;
        let tall = 14. + 20. * lines(&title, 15.) + 4. + 16. * lines(&means, 13.) + 16. + 32.;
        let stay = wide(on(
            theme.raised,
            theme,
            primary_button(theme, "Stay connected"),
        ))
        .track_focus(&self.stays)
        .on_click(cx.listener(|this, _, _, cx| this.leave(false, cx)));
        // Not the same button as the one under the phone's name, though it says the same.
        let leave = wide(on(theme.raised, theme, danger_button(theme, "Disconnect")))
            .id("disconnect for good")
            .bg(theme.danger_raised)
            .on_click(cx.listener(|this, _, _, cx| this.disconnect(cx)));
        let question = div()
            .id("leaving")
            .role(Role::AlertDialog)
            .aria_label(title.clone())
            .flex_none()
            .mt(px(14.))
            .child(div().text_size(px(15.)).line_height(px(20.)).child(title))
            .child(
                div()
                    .mt(px(4.))
                    .line_height(px(16.))
                    .text_color(theme.muted)
                    .child(means),
            )
            .child(
                div()
                    .mt(px(16.))
                    .flex()
                    .gap(px(8.))
                    .child(stay)
                    .child(leave),
            );
        (question, tall)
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

    /// "Open SyncBridge" opens the big window on what's shown here: the chosen part, Settings,
    /// or without a phone the code. "Settings" is the page inside the panel.
    fn foot(&self, theme: &Theme, shows: Shows, cx: &mut Context<Self>) -> Div {
        let screen = match shows {
            Shows::Code | Shows::Number | Shows::SetUp => None,
            Shows::Settings | Shows::FirstPermissions => Some(Screen::Settings),
            Shows::Parts | Shows::Away | Shows::Leaving => Some(self.part.screen()),
        };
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
                    .on_click(cx.listener(move |this, _, _, cx| this.go_to(screen, cx))),
            )
            .child(quiet("Settings").on_click(cx.listener(|this, _, _, cx| this.open_settings(cx))))
            // Choosing it is no accident, so that quits right away, as from the menu.
            .child(quiet("Quit").on_click(|_, _, cx| cx.quit()))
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
        let room = self.room() - 24. - 30. - 10.;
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
        // In Material the card is on the colour of a group, with its corners, and the quiet
        // answer is the ordinary button as it is.
        let (ground, round) = if theme.is_material() {
            (theme.frame, 20.)
        } else {
            (theme.from_phone, 12.)
        };
        let no = wide(on(ground, theme, button(theme, "No thanks")))
            .id(id("no"))
            .when(!theme.is_material(), |no| no.bg(theme.round))
            .on_click(cx.listener(move |this, _, _, cx| this.answer(to, false, cx)));
        let yes = wide(on(ground, theme, primary_button(theme, yes)))
            .id(id("yes"))
            .on_click(cx.listener(move |this, _, _, cx| this.answer(to, true, cx)));
        let card = div()
            .flex_none()
            .mt(px(12.))
            .p(px(12.))
            .rounded(px(round))
            .bg(ground)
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
        let plain = height_with_phone(None);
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
        // The phone is gone, and the code is there with the bottom somewhere else.
        let code = pairing::code_height(1., pairing::Under::OtherWay, 1.) + FOOT;
        assert!(code != plain);
        assert!(has_moved(Some((None, plain)), (None, code)));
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
    fn in_classic_nothing_moves_when_the_part_changes_and_a_question_makes_room() {
        // The phone with its two buttons, the row, the part and the bottom are always as tall,
        // whatever is chosen.
        let plain = height_with_phone(None);
        assert_eq!(plain, 44. + 44. + 60. + 232. + 53.);
        assert_eq!(height_with_phone(Some(116.)), plain + 116.);
        // A page of Settings is as tall, so the bottom stays where it is on the way there and
        // back. So are the parts while the phone is away, with the words over them.
        assert_eq!(Sizes::CLASSIC.body() + FOOT, plain);
        // In Classic the sizes are the ones it always had.
        assert_eq!(Sizes::CLASSIC.with_phone(None), plain);
        assert_eq!(Sizes::CLASSIC.with_phone(Some(116.)), plain + 116.);
    }

    #[test]
    fn the_compact_panel_is_as_tall_as_what_its_part_holds() {
        use material::{PANE_MOST, pane_tall, with_phone};
        // Round 17's panel, 330 wide with 12 of room inside all round.
        assert_eq!((WIDTH, PADDING), (330., 12.));
        // With nothing in the part it's 306 inside, where Classic's is 474 whatever it holds,
        // and all four parts are as tall then, so the bottom row stays where it is.
        let empty = Part::ALL.map(|part| with_phone(pane_tall(part, 0)));
        assert_eq!(empty, [306.; 4]);
        assert!(empty[0] < height_with_phone(None));
        // Three files: the row to send with, and each file 44 with 4 above it.
        assert_eq!(with_phone(pane_tall(Part::Files, 3)), 306. + 56.);
        // More than fit: the pane stops at 240 and scrolls inside, so the panel never gets
        // taller than this without a question.
        let most = with_phone(PANE_MOST);
        assert_eq!(most, 414.);
        for rows in [6, 20, 500] {
            assert_eq!(with_phone(pane_tall(Part::Files, rows)), most, "{rows}");
            assert_eq!(with_phone(pane_tall(Part::Alerts, rows)), most, "{rows}");
        }
        // Under the icon the window has the tail, the room inside and its line around that.
        let icon = IconPlace {
            screen: 1,
            middle: 1217.,
            bottom: 33.,
        };
        let around = |place| height_of_window(place, 306.) - 306.;
        assert_eq!(around(PanelPlace::Under(icon)), 8. + 24. + 2.);
        assert_eq!(around(PanelPlace::Above(TRAY)), 24. + 2.);
        assert_eq!(around(PanelPlace::Window), 37. + 24. + 2.);
    }

    #[test]
    fn the_window_is_never_asked_for_a_height_that_moves_it() {
        // A MacBook's screen, 982 high, with the icon in a menu bar of 33.
        let room = room_under(982., 33.);
        assert_eq!(room, 982. - 35. - 12.);
        // What a page wants is what's asked, while that's sensible.
        assert_eq!(asked_tall(340., Some(room)), Some(340.));
        assert_eq!(asked_tall(384.5, None), Some(384.5));
        // Under nothing: macOS would put the window in the bottom left corner. Nothing at
        // all, or next to it, is no panel either.
        for wanted in [-2000., -200., -0.5, 0., 40.] {
            assert_eq!(asked_tall(wanted, Some(room)), Some(LOWEST), "{wanted}");
            assert_eq!(asked_tall(wanted, None), Some(LOWEST), "{wanted}");
        }
        // No number: macOS would end the app. The window stays as it is.
        for wanted in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            assert_eq!(asked_tall(wanted, Some(room)), None, "{wanted}");
        }
        // More than the screen has room for under the icon: it stops there, and scrolls.
        assert_eq!(asked_tall(1500., Some(room)), Some(room));
        // A window of its own has no such end, and a screen that says nonsense counts as none.
        assert_eq!(asked_tall(1500., None), Some(1500.));
        assert_eq!(asked_tall(340., Some(f32::NAN)), Some(340.));
        // On a screen with hardly any room it's still the lowest.
        assert_eq!(asked_tall(340., Some(50.)), Some(LOWEST));
    }

    /// The window is always a frame behind the height the panel is on its way to, and the
    /// place that scrolls measures itself against the window. So the card is as tall as the
    /// window, and what's measured stays the same all the way. Here are the frames of a part
    /// that gets taller.
    #[test]
    fn what_a_page_wants_does_not_depend_on_how_tall_the_window_is_right_now() {
        use material::{PANE_MOST, window_for};
        // Everything around the pane with a phone, with the tail, and a pane that holds 132.
        let around = material::with_phone(0.) + PADDING * 2. + 2. + TAIL.1;
        let (holds, right) = (132., around + 132.);
        // The page as it's laid out in a card that fills a window this tall: the pane gets
        // what's left, and nothing if there isn't any.
        let pane_in = |window: f32| (card_tall(window) - (around - TAIL.1)).max(0.);
        let wants = |window: f32| window_for(window, pane_in(window), holds, PANE_MOST);
        // The window as tall as the page, too tall, too low: always the same answer.
        for window in [right, right + 200., right - 100., around + 1.] {
            assert_eq!(wants(window), right, "{window}");
        }
        // On its way from a part that held 44: every frame says the same, so the way there is
        // one glide that's never sent somewhere else.
        let mut glide = Glide::new(right - 88., Duration::from_millis(200));
        let mut window = glide.position();
        glide.go(wants(window));
        for _ in 0..20 {
            glide.pass(Duration::from_millis(16));
            let drawn = window;
            window = asked_tall(glide.position(), None).unwrap();
            let wanted = wants(drawn);
            assert!(
                (wanted - right).abs() < 0.01,
                "{wanted} in a window {drawn} tall"
            );
        }
        assert_eq!((glide.position(), glide.is_there()), (right, true));
        // A card drawn for where the glide is, measured against a window that's still
        // lower, would want less than the page needs, and the other way round: off by as
        // much as the window is behind, in every frame.
        let (card_for, behind) = (right, right - 122.);
        let pane = card_tall(card_for) - (around - TAIL.1);
        assert_eq!(window_for(behind, pane, holds, PANE_MOST), right - 122.);
        // More than the pane may hold: it wants 240 for it and scrolls inside.
        let full = |window: f32| window_for(window, pane_in(window), 900., PANE_MOST);
        assert_eq!(full(right), around + PANE_MOST);
        // A window that's too low even for what's around the pane wants more, and gets
        // there in a step or two.
        let low = wants(100.);
        assert!(low > 100. && low < right, "{low}");
        assert_eq!(wants(wants(low)), right);
    }

    #[test]
    fn settings_and_quit_take_no_press_right_after_the_pane_moved_them() {
        // The first time a page is measured nothing moved that anyone saw.
        assert!(!moves_the_bottom(None, 340.));
        // Another part was chosen, or a file came: the pane is taller or lower, and the
        // bottom row with it.
        assert!(moves_the_bottom(Some(340.), 396.));
        assert!(moves_the_bottom(Some(396.), 340.));
        // Measured again, and as tall: they're where they were.
        assert!(!moves_the_bottom(Some(340.), 340.));
        // For half a second after that, a press on them doesn't count.
        let millis = Duration::from_millis;
        for since in [0, 120, 499] {
            assert!(!takes_presses(Some(millis(since))), "{since}");
        }
        assert!(takes_presses(Some(READABLE_AFTER)) && takes_presses(None));
    }

    #[test]
    fn every_state_has_its_page() {
        use Whereabouts::{Away, Here, Looking};
        let with_phone = |page, whereabouts| shows(page, true, false, whereabouts, false, None);

        // No phone: the code, and the number once a phone is being connected.
        for whereabouts in [Here, Looking, Away] {
            let alone = |page, asks| shows(page, false, asks, whereabouts, false, None);
            assert_eq!(alone(Page::Parts, false), Shows::Code);
            assert_eq!(alone(Page::Parts, true), Shows::Number);
            // Settings are about this computer too. A phone that asks comes before them,
            // because that can only be answered there.
            assert_eq!(alone(Page::Settings, false), Shows::Settings);
            assert_eq!(alone(Page::Settings, true), Shows::Number);
            // Nobody is there to disconnect, whatever was pressed before.
            let pressed = shows(Page::Parts, false, false, whereabouts, true, None);
            assert_eq!(pressed, Shows::Code);
            // SyncBridge never ran here: the panel says that the first start is in the
            // window, and shows none of it. Settings can still be opened, and "Quit" is
            // under every page.
            let never =
                |page, asks| shows(page, false, asks, whereabouts, false, Some(First::Whole));
            assert_eq!(never(Page::Parts, false), Shows::SetUp);
            assert_eq!(never(Page::Settings, false), Shows::Settings);
            // What isn't allowed yet, for someone who had it before, comes before the code.
            // A phone that asks comes before that, which can happen once the network is used.
            let first =
                |page, asks| shows(page, false, asks, whereabouts, false, Some(First::Missing));
            assert_eq!(first(Page::Parts, false), Shows::FirstPermissions);
            assert_eq!(first(Page::Parts, true), Shows::Number);
            assert_eq!(first(Page::Settings, false), Shows::Settings);
        }

        // The phone is here, or still being looked for: nothing is taken away for that.
        assert_eq!(with_phone(Page::Parts, Here), Shows::Parts);
        assert_eq!(with_phone(Page::Parts, Looking), Shows::Parts);
        // It's away: the parts are out of reach.
        assert_eq!(with_phone(Page::Parts, Away), Shows::Away);
        // Settings don't need the phone.
        for whereabouts in [Here, Looking, Away] {
            assert_eq!(with_phone(Page::Settings, whereabouts), Shows::Settings);
        }

        // "Disconnect" was pressed: the question, also while the phone is away, when it's the
        // only way to take a phone off that's gone for good.
        for whereabouts in [Here, Looking, Away] {
            for page in [Page::Parts, Page::Settings] {
                for first in [None, Some(First::Missing), Some(First::Whole)] {
                    let asks = shows(page, true, false, whereabouts, true, first);
                    assert_eq!(asks, Shows::Leaving);
                }
            }
        }

        // Someone had SyncBridge before the first start: what this computer doesn't allow
        // yet, once, in the place of the row and the part.
        for whereabouts in [Here, Looking, Away] {
            for page in [Page::Parts, Page::Settings] {
                let first = shows(page, true, false, whereabouts, false, Some(First::Missing));
                assert_eq!(first, Shows::FirstPermissions);
                // The whole first start stays until "Done" in the window, also when a phone
                // pairs meanwhile: the panel goes on saying where it is.
                let never = shows(page, true, false, whereabouts, false, Some(First::Whole));
                assert_eq!(never, Shows::SetUp);
            }
        }
    }

    #[test]
    fn the_panel_says_where_the_first_start_is() {
        let (title, means) = set_up_says();
        assert_eq!(title, "Set up SyncBridge first");
        // What to do, in the words of the button under it, and what comes of it.
        assert!(means.starts_with("Open SyncBridge once and allow what it needs on this "));
        assert!(means.ends_with("After that, everything is here."));
        // Nothing on that page can be dropped onto, and it's no part.
        assert!(!Shows::SetUp.offers_parts());
    }

    #[test]
    fn the_parts_take_nothing_while_the_phone_is_away() {
        // Only with the phone here are the row and the part there for the pointer, the keyboard
        // and a screen reader. Away, there's a picture of the row, and files dropped on the
        // panel go nowhere.
        assert!(Shows::Parts.offers_parts());
        let others = [
            Shows::Away,
            Shows::Leaving,
            Shows::Code,
            Shows::Number,
            Shows::Settings,
            Shows::FirstPermissions,
            Shows::SetUp,
        ];
        for shows in others {
            assert!(!shows.offers_parts(), "{shows:?}");
        }
        // And "Ring my phone" says why it can't be pressed.
        assert_eq!(
            cannot_ring("Ring my phone", "Zoë’s phone", true),
            "Ring my phone. It can’t be pressed while Zoë’s phone is away"
        );
        assert_eq!(
            cannot_ring("Ring my phone", "Zoë’s phone", false),
            "Ring my phone. It can’t be pressed right now"
        );
    }

    #[test]
    fn the_keyboard_goes_to_the_answer_that_changes_nothing() {
        let all = [
            Shows::Code,
            Shows::Number,
            Shows::Parts,
            Shows::Away,
            Shows::Leaving,
            Shows::Settings,
            Shows::FirstPermissions,
            Shows::SetUp,
        ];
        // "Disconnect" was pressed: "Stay connected" has the keyboard, wherever it was pressed.
        for before in [Shows::Parts, Shows::Away] {
            assert_eq!(
                keyboard_after(Some(before), Shows::Leaving),
                Some(Keyboard::StayConnected)
            );
        }
        // While the question stands, it stays where someone put it.
        assert_eq!(keyboard_after(Some(Shows::Leaving), Shows::Leaving), None);
        // "Stay connected", or Esc: back on the button that asked.
        for after in [Shows::Parts, Shows::Away] {
            assert_eq!(
                keyboard_after(Some(Shows::Leaving), after),
                Some(Keyboard::Disconnect)
            );
        }
        // "Disconnect": the code comes, and nothing on it has the keyboard.
        assert_eq!(keyboard_after(Some(Shows::Leaving), Shows::Code), None);
        // A number to compare never gets the keyboard by itself, and neither does the page of
        // permissions, the cover while the phone is away, or anything it opens on.
        for before in all.map(Some).into_iter().chain([None]) {
            for now in all {
                if now != Shows::Leaving && before != Some(Shows::Leaving) {
                    assert_eq!(keyboard_after(before, now), None, "{before:?} {now:?}");
                }
            }
        }
    }

    #[test]
    fn the_line_under_the_phones_name_says_the_most_pressing_thing() {
        use Whereabouts::{Away, Here, Looking};
        let full = Some((82, true));
        // Looking and away come before anything else there is to say.
        let looking = head_says(Looking, Some("Ringing"), true, full);
        assert_eq!(looking, HeadSays::Words("It connects by itself"));
        assert_eq!(head_says(Away, Some("Ringing"), true, full), HeadSays::Away);
        // Then how ringing it goes, then that it controls this computer.
        let ringing = head_says(Here, Some("Ringing"), true, full);
        assert_eq!(ringing, HeadSays::Words("Ringing"));
        assert_eq!(head_says(Here, None, true, full), HeadSays::InUse);
        // Otherwise the battery, in red once it's low and not charging.
        assert_eq!(
            head_says(Here, None, false, full),
            HeadSays::Battery(full, false)
        );
        let low = Some((12, false));
        assert_eq!(
            head_says(Here, None, false, low),
            HeadSays::Battery(low, true)
        );
        // A phone that hasn't said has no line, and nothing is made up.
        assert_eq!(
            head_says(Here, None, false, None),
            HeadSays::Battery(None, false)
        );
    }

    #[test]
    fn materials_pages_without_a_phone_are_as_tall_as_what_is_on_them() {
        use pairing::{Under, material_code_height, material_number_height};
        // The compact panel's measures. A build for trying things out has its button under
        // everything, 10 under the rest and 32 high.
        let pretend = if cfg!(debug_assertions) { 42. } else { 0. };
        // The title, the code on its card 8 under it, "Copy link" 8 under that, and the line
        // that says how a phone connects without scanning, with the shape that turns. No
        // phones are listed, and no sentence repeats what that line says.
        let plain = material_code_height(0., Under::OtherWay, 1.);
        assert_eq!(plain, 24. + 8. + 188. + 8. + 32. + 8. + 20. + pretend);
        // A long name for this computer takes the line onto a second one.
        assert_eq!(material_code_height(0., Under::OtherWay, 2.), plain + 20.);
        // Something has to be said, like that this computer isn't on a network: it's under
        // the title, and there's no line about a way that doesn't work then, and no gap.
        assert_eq!(
            material_code_height(1., Under::Nothing, 0.),
            plain - 28. + 22.
        );
        // The local network isn't allowed: that sentence is the title, on two lines, and the
        // one button opens the settings.
        assert_eq!(
            material_code_height(2., Under::OpenSettings, 0.),
            40. + 8. + 188. + 8. + 32. + pretend
        );

        // A phone asks: the phone beside the number, the question, one line under it, and
        // the answers.
        let comparing = material_number_height(1., 1.);
        assert_eq!(comparing, 44. + 10. + 24. + 16. + 12. + 32.);
        // A name of 40 letters takes the question onto more lines, and nothing else moves.
        assert_eq!(material_number_height(3., 1.), comparing + 48.);
        // After the yes there's as much: "Waiting for (name)" takes the place of the line.
        assert_eq!(material_number_height(1., 1.), comparing);
    }

    #[test]
    fn the_cover_says_why_the_phone_cannot_be_reached() {
        // Away: the app's words for it.
        let (title, means) = cover_says("Zoë’s phone", None);
        assert_eq!(title, "Zoë’s phone is away");
        assert_eq!(means, "Nothing is kept for later");
        // The link couldn't even be started: what the Files screen says then, with its reason,
        // because that says what to do, and "Try again" is about that.
        let problem = "Another program is using SyncBridge’s port. Quit it, then try again";
        let (title, means) = cover_says("Zoë’s phone", Some(problem.into()));
        assert_eq!(title, "Can’t receive right now");
        assert_eq!(means, problem);
    }

    #[test]
    fn what_you_can_do_leads_to_the_panels_own_parts() {
        for part in Part::ALL {
            assert_eq!(Part::of(part.screen()), Some(part));
        }
        // Settings are a page of the panel, and no part.
        assert_eq!(Part::of(Screen::Settings), None);
    }

    #[test]
    fn the_line_above_the_bottom_asks_for_the_second_press_first() {
        let problem = "Zoë’s phone is still connected";
        assert_eq!(said_above_foot(false, None), None);
        assert_eq!(
            said_above_foot(false, Some(problem)),
            Some((problem.into(), true))
        );
        // It only stands for two seconds, and isn't about something that went wrong.
        let asks = Some((PRESS_AGAIN.into(), false));
        assert_eq!(said_above_foot(true, None), asks);
        assert_eq!(said_above_foot(true, Some(problem)), asks);
    }

    #[test]
    fn a_window_of_its_own_counts_lines_for_the_width_it_really_has() {
        // As wide as it asked to be.
        assert_eq!(own_width(OWN_WIDTH), OWN_WIDTH);
        // A tiling window manager made it narrower, or wider: words wrap for that width.
        assert_eq!(own_width(236.), 236.);
        assert_eq!(own_width(620.), 620.);
        // Never for less room than a word needs.
        assert_eq!(own_width(40.), NARROWEST);
        assert_eq!(own_width(0.), NARROWEST);
    }

    #[test]
    fn esc_goes_back_before_it_closes() {
        let esc = on_escape;
        assert_eq!(esc(Some(Shows::Leaving)), Escape::Stay);
        assert_eq!(esc(Some(Shows::Settings)), Escape::Back);
        // Never "No" to a number, and never an answer to the phone: there it closes the
        // panel, and the question waits.
        for shows in [Shows::Code, Shows::Number, Shows::Parts, Shows::Away] {
            assert_eq!(esc(Some(shows)), Escape::Close, "{shows:?}");
        }
        assert_eq!(esc(None), Escape::Close);
        // SyncBridge never ran here: "Done" on its first start registers it to start with
        // the computer and lets it use the network. That's in the window only, and Esc in
        // the panel is never that: it puts the panel away and changes nothing.
        assert_eq!(esc(Some(Shows::SetUp)), Escape::Close);
        // For someone who had SyncBridge before, "Done" only marks the page as seen, and
        // Esc means that.
        assert_eq!(esc(Some(Shows::FirstPermissions)), Escape::Done);
    }

    #[test]
    fn nothing_can_be_pressed_right_after_the_page_changed() {
        let page = |shows: Shows, number: Option<&str>| (shows, number.map(str::to_owned));
        let turned = |before: &Showed, now: &Showed| has_turned(Some(before), now);
        let (code, parts) = (page(Shows::Code, None), page(Shows::Parts, None));
        let asks = page(Shows::Number, Some("123 456"));

        // A phone asks, and its answers come up where "Copy link" was.
        assert!(turned(&code, &asks));
        // Another number, which nobody has compared yet.
        assert!(turned(&asks, &page(Shows::Number, Some("654 321"))));
        // "Disconnect" under the phone's name was pressed, and the question came up under it:
        // a double click doesn't answer it.
        assert!(turned(&parts, &page(Shows::Leaving, None)));
        // The phone went away, or came back, and what's under the pointer is something else.
        assert!(turned(&parts, &page(Shows::Away, None)));
        assert!(turned(&page(Shows::Away, None), &parts));
        // Paired: the phone's parts are where the answers were.
        assert!(turned(&asks, &parts));
        // Nothing changed.
        assert!(!turned(&asks, &asks.clone()) && !turned(&parts, &parts.clone()));
        // It opened. Only a number may already be asked about then.
        assert!(!has_turned(None, &code) && !has_turned(None, &parts));
        assert!(has_turned(None, &asks));
    }

    #[test]
    fn the_page_without_a_phone_is_as_tall_as_what_is_on_it() {
        use pairing::{Under, code_height, number_height, under};
        // What's under the code: the way to the settings before anything else.
        assert_eq!(under(true, true), Under::OpenSettings);
        assert_eq!(under(true, false), Under::OpenSettings);
        assert_eq!(under(false, true), Under::OtherWay);
        // No network, or too many asked: the sentence says it, and no phone can ask.
        assert_eq!(under(false, false), Under::Nothing);

        // In a build that isn't for trying things out, without the button of those that are.
        let pretend = if cfg!(debug_assertions) { 38. } else { 0. };
        // The mark that turns, beside the line that says how a phone connects without
        // scanning. No phones are listed, so nothing else is under it.
        let plain = code_height(1., Under::OtherWay, 1.);
        assert_eq!(
            plain,
            20. + 2. + 16. + 12. + 192. + 10. + 28. + 28. + pretend
        );
        // A long name for this computer takes the line onto a second one.
        assert_eq!(code_height(1., Under::OtherWay, 2.), plain + 16.);
        // A longer sentence, and the button to the settings in place of the line.
        let blocked = code_height(3., Under::OpenSettings, 0.);
        assert_eq!(blocked, plain + 2. * 16. - 28. + 40.);
        // No network, or too many asked: no line, and no gap where it was.
        assert_eq!(code_height(1., Under::Nothing, 0.), plain - 28.);

        // A phone asks: the phone, the number, the question, one line, and the answers.
        let comparing = number_height(1., 1.);
        assert_eq!(comparing, 44. + 52. + 12. + 20. + 2. + 16. + 16. + 32.);
        // Waiting for the phone's yes has a line more.
        assert_eq!(number_height(1., 2.), comparing + 16.);
    }
}
