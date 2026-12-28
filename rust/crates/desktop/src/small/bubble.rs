//! A bubble under the menu bar icon, when the phone sends a file. It asks, shows the file
//! arriving, and says where it went. It also asks whether the phone may control this computer, and
//! whether to open a web address that the phone offers. After a choice from the icon's menu it
//! says how that went: the phone rings, or was asked to open an address. The big window stays as
//! it is.

use std::time::Duration;

use gpui::{
    AnyWindowHandle, App, Bounds, Context, Div, Entity, FocusHandle, Focusable, SharedString,
    Subscription, Task, Window, WindowBackgroundAppearance, WindowBounds, WindowId, WindowKind,
    WindowOptions, div, point, prelude::*, px, size, svg,
};
use syncbridge_core::{Status, Transfer};

use super::{ROW, ROW_WITH_LINE, file_row, how_far, wide};
use crate::app::PRESS_AGAIN;
use crate::background;
use crate::screens::{
    FilesScreen, Note, Question, how_much, may_it_control, may_it_open, readable, saved_in,
    show_file,
};
use crate::theme::{self, Theme};
use crate::tray::IconPlace;
use crate::ui::{
    Shape, artwork, button, follow_reduce_motion, follow_tab, follow_window, on, primary_button,
    row_button, shaped,
};

pub(super) const WIDTH: f32 = 320.;
/// Room for the drawing beside the words, and for the cross or "Show" after them.
const BESIDE: f32 = 30. + BETWEEN;
const BETWEEN: f32 = 10.;
const CROSS: f32 = 26.;
const SHOW: f32 = 56.;
/// The lines about a file, and how many of them there are at most when it failed.
const LINE: f32 = 18.;
/// A line of a web address under its question.
const ADDRESS_LINE: f32 = 17.;
const MOST_LINES: usize = 3;
/// And how many its name can have. With one, half of a long name and its kind were missing, and
/// that's what someone decides by.
const NAME_LINES: usize = 2;
/// The point at the top, which shows what the bubble belongs to.
pub(super) const TAIL: (f32, f32) = (18., 8.);
const ROUND: f32 = 16.;
/// In Material, what hangs from the icon has rounder corners.
const ROUND_IN_MATERIAL: f32 = 24.;
/// A small round button in a row here. These windows are as tall as what's measured to be in
/// them, so it keeps this size in both looks.
const SMALL: f32 = 26.;
pub(super) const PADDING: f32 = 14.;
/// How close it comes to the sides of the screen.
const FROM_EDGE: f32 = 12.;
/// How long it stays once there's nothing left to do.
const STAYS: Duration = Duration::from_secs(4);

pub struct Bubble {
    files: Entity<FilesScreen>,
    /// The file it's about. `None` while it's closed.
    file: Option<u64>,
    /// It asks about the remote, or about a web address. The file, if there is one, comes back
    /// after that.
    asks: Option<Question>,
    /// What it says after a choice from the icon's menu, while nothing from the phone is there
    /// to show.
    note: Option<Note>,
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
    /// What it says once about living under the icon, while nothing from the phone is there.
    hint: Option<Hint>,
    /// Looks for a click somewhere else while the hint is there.
    clicks: Option<Task<()>>,
    /// The panel opened in its place before its own window was there.
    makes_room: bool,
    /// The window's own. No answer has the focus by itself, so no key says yes to a question that
    /// just showed up.
    focus: FocusHandle,
    _watching: Subscription,
}

/// Why the bubble is asked to open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum About {
    /// The phone offers a file or asks something, or a file is arriving.
    Phone,
    /// Something was chosen in the icon's menu, and there may be no window that says how it goes.
    Note,
}

/// What to do about the bubble, from what there is to show: a question that isn't about a file,
/// what it says about its file, and what it says after a choice from the menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Next {
    Stay,
    /// In a few seconds, unless something new comes.
    CloseSoon,
    Close,
}

/// A question goes first, because the phone is waiting. Then the file, and then the note.
/// Nothing goes away under the pointer.
fn next(asks: bool, file: Option<Says>, note: Option<&Note>, is_hovered: bool) -> Next {
    let leaves = match (asks, file, note) {
        (true, ..) => return Next::Stay,
        (false, Some(says), _) => says.leaves(is_hovered),
        (false, None, Some(note)) => note.leaves() && !is_hovered,
        (false, None, None) => return Next::Close,
    };
    if leaves { Next::CloseSoon } else { Next::Stay }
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

    /// How tall the bubble is, without its tail. Why something failed says what to do too, so that
    /// may take a few `lines`. A long name takes `name` of them.
    fn height(self, name: usize, lines: usize) -> f32 {
        let inside = match self {
            // The two buttons are under the file.
            Says::Asking => ROW + 12. + 32.,
            Says::Arriving => ROW_WITH_LINE,
            Says::Saved => ROW,
            Says::Failed => ROW + LINE * (lines.clamp(1, MOST_LINES) - 1) as f32,
        };
        let longer_name = LINE * (name.clamp(1, NAME_LINES) - 1) as f32;
        // And the line around it.
        inside + longer_name + PADDING * 2. + 2.
    }

    /// How wide the words beside the drawing can be.
    fn room(self) -> f32 {
        let after = match self {
            Says::Asking => 0.,
            Says::Arriving | Says::Failed => BETWEEN + CROSS,
            Says::Saved => BETWEEN + SHOW,
        };
        WIDTH - 2. - PADDING * 2. - BESIDE - after
    }

    /// The line under the file's name.
    fn detail(self, file: &Transfer, phone: &str) -> String {
        match (self, &file.status) {
            (Says::Asking, _) => format!("{} from {phone}", how_much(file)),
            (Says::Arriving, _) => how_far(file).unwrap_or_default(),
            (Says::Saved, _) => saved_in(file),
            (Says::Failed, Status::Failed { reason }) => reason.clone(),
            (Says::Failed, _) => String::new(),
        }
    }
}

impl Focusable for Bubble {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Bubble {
    pub fn new(files: Entity<FilesScreen>, cx: &mut Context<Self>) -> Self {
        Self {
            _watching: cx.observe(&files, |this, _, cx| this.follow(cx)),
            files,
            file: None,
            asks: None,
            note: None,
            is_open: false,
            window: None,
            height: 0.,
            tail: 0.,
            is_hovered: false,
            asks_to_quit: false,
            closing: None,
            hint: None,
            clicks: None,
            makes_room: false,
            focus: cx.focus_handle(),
        }
    }

    /// Opens under the icon to ask about the file that the phone offers, or to show it arriving
    /// when files are taken without asking. If it's already open, a question takes the place of
    /// what it said, and anything new takes the place of a file that's over. With `About::Note`
    /// it opens for what a choice from the icon's menu led to.
    pub fn show(&mut self, icon: IconPlace, about: About, cx: &mut Context<Self>) {
        let files = self.files.read(cx);
        let asks = files.question().filter(not_about_a_file);
        let note = files.note();
        // An older file from the phone is no news when it's about the menu. Nor is one that's
        // over when the phone asks something else: it would be back for a moment after the answer.
        let is_news = |file: &&Transfer| is_news(about, asks.is_some(), file.is_over());
        let news = files.news().filter(is_news).cloned();
        if news.is_none() && asks.is_none() && note.is_none() {
            return;
        }
        if self.is_open {
            let shown = self.file.and_then(|id| files.transfer(id));
            if shown.is_none_or(Transfer::is_over) && about == About::Phone {
                self.file = news.map(|news| news.id);
            }
            return self.follow(cx);
        }
        self.asks = asks;
        self.note = note;
        // Drawing it makes this right, whatever it turns out to need.
        let says = news.as_ref().map_or(Says::Asking, Says::about);
        self.file = news.map(|news| news.id);
        if !self.open_under(icon, says.height(1, 1), cx) {
            // Asked in the big window instead, as it is without a bubble.
            self.forget();
            background::ask_in_window(cx);
        }
    }

    /// Says once where SyncBridge is, from the icon. False if the bubble is busy with something
    /// else, or can't open: then it wasn't said.
    pub fn hint(&mut self, icon: IconPlace, hint: Hint, cx: &mut Context<Self>) -> bool {
        if self.is_open {
            return false;
        }
        self.hint = Some(hint);
        if !self.open_under(icon, ROW + 12. + 32. + PADDING * 2. + 2., cx) {
            self.forget();
            return false;
        }
        // "Got it" or a click anywhere else takes it away.
        self.clicks = Some(cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(LOOK_FOR_CLICKS).await;
                let clicked_elsewhere = super::mouse_is_down() && !super::pointer_is_over(WIDTH);
                let goes_on = this.update(cx, |this, cx| {
                    if clicked_elsewhere && this.hint.is_some() {
                        this.got_it(cx);
                    }
                    this.hint.is_some()
                });
                if !matches!(goes_on, Ok(true)) {
                    return;
                }
            }
        }));
        true
    }

    fn got_it(&mut self, cx: &mut Context<Self>) {
        self.hint = None;
        self.clicks = None;
        self.follow(cx);
    }

    /// The panel opens where the bubble hangs, and has everything the bubble would say.
    pub fn make_room(&mut self, cx: &mut Context<Self>) {
        if !self.is_open {
            return;
        }
        self.hint = None;
        self.makes_room = self.window.is_none();
        self.close(cx);
    }

    /// Opens the window under the icon, `height` tall without its tail. False if the icon is on
    /// a screen that isn't there.
    fn open_under(&mut self, icon: IconPlace, height: f32, cx: &mut Context<Self>) -> bool {
        let mut screens = cx.displays().into_iter();
        let screen = screens.find(|screen| u64::from(screen.id()) == u64::from(icon.screen));
        let Some(screen) = screen else {
            return false;
        };

        follow_reduce_motion(cx);
        let wide = screen.bounds().size.width / px(1.);
        let (left, tail) = under_with(icon.middle, wide, corners_now());
        self.height = TAIL.1 + height;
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
                follow_window(bubble, window, cx);
                if std::mem::take(&mut bubble.makes_room) {
                    bubble.close(cx);
                }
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
        true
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
        self.asks = None;
        self.note = None;
        self.is_open = false;
        self.window = None;
        self.is_hovered = false;
        self.asks_to_quit = false;
        self.closing = None;
        self.hint = None;
        self.clicks = None;
    }

    /// Catches up with the Files screen: which file to show, and whether it's time to go.
    fn follow(&mut self, cx: &mut Context<Self>) {
        if !self.is_open {
            return;
        }
        let files = self.files.read(cx);
        let shown = |file: Option<u64>| file.and_then(|id| files.transfer(id));
        // A question goes first, because the phone is waiting. Otherwise the bubble stays with
        // its file to the end, and after that with one that's still arriving. A file that isn't
        // asked about right now (`FilesScreen::question`) isn't shown either.
        let question = files.question();
        let can_stay = |file: &&Transfer| Says::about(file) != Says::Asking;
        if let Some(Question::File(id)) = question {
            self.file = Some(id);
        } else if shown(self.file).filter(can_stay).is_none() {
            self.file = files.arriving().filter(can_stay).map(|file| file.id);
        }
        self.asks = question.filter(not_about_a_file);
        self.note = files.note();
        let about_file = shown(self.file).map(Says::about);
        let has_more = self.asks.is_some() || about_file.is_some() || self.note.is_some();
        if has_more {
            // Something from the phone matters more than where the icon is.
            self.hint = None;
            self.clicks = None;
        }
        let next = next(
            self.asks.is_some(),
            about_file,
            self.note.as_ref(),
            self.is_hovered,
        );
        match with_hint(next, self.hint.is_some()) {
            Next::Stay => self.closing = None,
            Next::CloseSoon => self.close_soon(cx),
            // Declined, stopped or read, and nothing else is coming.
            Next::Close => self.close(cx),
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

    /// Done with this file, or with what the menu led to if there's no file. Another file may
    /// still be arriving.
    fn done(&mut self, cx: &mut Context<Self>) {
        if self.file.take().is_none() {
            self.files.update(cx, |files, cx| files.dismiss_note(cx));
        }
        self.follow(cx);
    }

    fn hover(&mut self, is_hovered: bool, cx: &mut Context<Self>) {
        self.is_hovered = is_hovered;
        self.follow(cx);
    }

    fn answer(&mut self, to: Question, accept: bool, cx: &mut Context<Self>) {
        self.files
            .update(cx, |files, cx| files.answer(to, accept, cx));
    }

    /// The two answers to a question. They belong to this one, so the keyboard doesn't stay at a
    /// yes when the next one is asked.
    fn answers(theme: &Theme, to: Question, yes: &'static str, cx: &mut Context<Self>) -> Div {
        let id = |answer: &str| SharedString::from(format!("{answer} {to:?}"));
        div()
            .mt(px(12.))
            .flex()
            .gap(px(8.))
            .child(
                wide(on(theme.raised, theme, button(theme, "No thanks")))
                    .id(id("no"))
                    .on_click(cx.listener(move |this, _, _, cx| this.answer(to, false, cx))),
            )
            .child(
                wide(on(theme.raised, theme, primary_button(theme, yes)))
                    .id(id("yes"))
                    .on_click(cx.listener(move |this, _, _, cx| this.answer(to, true, cx))),
            )
    }

    /// The question about the remote, and how tall that is.
    fn remote_question(
        &self,
        theme: &Theme,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> (Div, f32) {
        // Someone wants to quit, and has to see that first.
        let asks = if self.asks_to_quit {
            PRESS_AGAIN.into()
        } else {
            may_it_control(&self.files.read(cx).phone_name())
        };
        let lines = count_lines(&asks, 14., WIDTH - 2. - PADDING * 2. - BESIDE, window);
        let words = ROW.max(LINE * lines.min(MOST_LINES) as f32);
        let row = div()
            .h(px(words))
            .flex()
            .items_center()
            .gap(px(BETWEEN))
            .child(artwork("device-mobile", 30., theme.accent))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_size(px(14.))
                    .line_height(px(LINE))
                    .line_clamp(MOST_LINES)
                    .child(asks),
            );
        let height = words + 12. + 32. + PADDING * 2. + 2.;
        let card = div().child(row).when(!self.asks_to_quit, |card| {
            card.child(Self::answers(theme, Question::Remote, "Allow", cx))
        });
        (card, height)
    }

    /// The question about a web address from the phone, and how tall that is. The site is in the
    /// question and the whole address under it, on as many lines as they take: nothing of the
    /// host is ever out of sight. `None` if the question is gone.
    fn link_question(
        &self,
        theme: &Theme,
        to: Question,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<(Div, f32)> {
        let files = self.files.read(cx);
        let address = files.asked_address()?;
        // Someone wants to quit, and has to see that first.
        let (asks, under) = if self.asks_to_quit {
            (PRESS_AGAIN.to_string(), None)
        } else {
            let asks = may_it_open(address, &files.phone_name());
            (asks, Some(readable(address)))
        };
        let room = WIDTH - 2. - PADDING * 2. - BESIDE;
        let lines = count_lines(&asks, 14., room, window) as f32;
        let under_lines = under
            .as_ref()
            .map_or(0, |under| count_lines(under, 12., room, window));
        let below = if under_lines > 0 {
            2. + ADDRESS_LINE * under_lines as f32
        } else {
            0.
        };
        let words = ROW.max(LINE * lines + below);
        let row = div()
            .h(px(words))
            .flex()
            .items_center()
            .gap(px(BETWEEN))
            .child(artwork("link", 30., theme.accent))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(div().text_size(px(14.)).line_height(px(LINE)).child(asks))
                    .children(under.map(|under| {
                        div()
                            .mt(px(2.))
                            .text_size(px(12.))
                            .line_height(px(ADDRESS_LINE))
                            .text_color(theme.muted)
                            .child(under)
                    })),
            );
        let height = words + 12. + 32. + PADDING * 2. + 2.;
        let card = div().child(row).when(!self.asks_to_quit, |card| {
            card.child(Self::answers(theme, to, "Open", cx))
        });
        Some((card, height))
    }

    /// Where SyncBridge went, said once: the app's mark, a headline, what the icon is for, and
    /// "Got it".
    fn hint_card(
        &self,
        theme: &Theme,
        hint: Hint,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> (Div, f32) {
        let room = WIDTH - 2. - PADDING * 2. - BESIDE;
        let title = hint.title();
        let lines = count_lines(title, 14., room, window) as f32;
        let under = count_lines(UNDER_ITS_ICON, 12., room, window) as f32;
        let words = ROW.max(LINE * lines + 16. * under);
        // The app's own mark, white on its violet. In Material it's on a soft square.
        let tile = if theme.is_material() {
            shaped(Shape::Square, 30., theme.fill)
        } else {
            div()
                .flex_none()
                .size(px(30.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(8.))
                .bg(theme.fill)
        };
        let mark = tile
            .child(
                svg()
                    .data(br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100" fill="none" stroke="black" stroke-width="13"><path d="M78 26H44L30 40L50 60M22 74H56L70 60L50 40"/></svg>"#)
                    .size(px(21.))
                    .text_color(theme.on_accent),
            );
        let row = div()
            .h(px(words))
            .flex()
            .items_center()
            .gap(px(BETWEEN))
            .child(mark)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(div().text_size(px(14.)).line_height(px(LINE)).child(title))
                    .child(
                        div()
                            .text_size(px(12.))
                            .line_height(px(16.))
                            .text_color(theme.muted)
                            .child(UNDER_ITS_ICON),
                    ),
            );
        let got_it = wide(on(theme.raised, theme, button(theme, "Got it")))
            .on_click(cx.listener(|this, _, _, cx| this.got_it(cx)));
        let card = div()
            .child(row)
            .child(div().mt(px(12.)).flex().child(got_it));
        (card, words + 12. + 32. + PADDING * 2. + 2.)
    }

    /// What a choice from the icon's menu led to, and how tall that is: the drawing, a headline
    /// and a line under it. What went wrong has a cross, and a ringing phone has "Stop ringing".
    fn note_card(
        &self,
        theme: &Theme,
        note: &Note,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> (Div, f32) {
        let (title, detail) = note.words(&self.files.read(cx).phone_name());
        let detail = if self.asks_to_quit {
            PRESS_AGAIN.to_string()
        } else {
            detail
        };
        let has_cross = note.stays_until_closed();
        let after = if has_cross { BETWEEN + CROSS } else { 0. };
        let room = WIDTH - 2. - PADDING * 2. - BESIDE - after;
        let lines =
            count_lines(&title, 14., room, window) + count_lines(&detail, 12., room, window);
        let words = ROW.max(LINE * lines as f32);
        let drawing = match note {
            Note::Link { .. } => "link",
            Note::Ringing | Note::CouldNotRing(_) => "device-mobile",
        };
        let row = div()
            .h(px(words))
            .flex()
            .items_center()
            .gap(px(BETWEEN))
            .child(artwork(drawing, 30., theme.accent))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .line_height(px(LINE))
                    .child(div().text_size(px(14.)).child(title))
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(theme.muted)
                            .child(detail),
                    ),
            )
            .when(has_cross, |row| {
                row.child(
                    row_button("dismiss", "close", "Close", theme.text)
                        .size(px(SMALL))
                        .on_click(cx.listener(|this, _, _, cx| this.done(cx))),
                )
            });
        let stops = *note == Note::Ringing;
        let card = div().child(row).when(stops, |card| {
            let stop = wide(on(
                theme.raised,
                theme,
                primary_button(theme, "Stop ringing"),
            ))
            .on_click(cx.listener(|this, _, _, cx| {
                this.files.update(cx, |files, _| files.stop_ring());
            }));
            card.child(div().mt(px(12.)).flex().child(stop))
        });
        let below = if stops { 12. + 32. } else { 0. };
        (card, words + below + PADDING * 2. + 2.)
    }

    /// The shape of the bubble around what it says, with its point at the top.
    fn around(&self, theme: &Theme, inside: Div, height: f32) -> Div {
        hangs(theme, inside, height, self.tail)
    }

    fn fit(&mut self, height: f32, window: &mut Window) {
        // The window is as tall as what's in it. It keeps its top, so it stays under the icon.
        let height = TAIL.1 + height;
        if height != self.height {
            self.height = height;
            window.resize(size(px(WIDTH), px(height)));
        }
    }

    fn stop(&mut self, id: u64, cx: &mut Context<Self>) {
        self.files.update(cx, |files, cx| files.remove(id, cx));
    }
}

impl Render for Bubble {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = theme::of(window);
        let bubble = follow_tab(div(), &self.focus)
            .id("bubble")
            .size_full()
            .text_size(px(13.))
            .text_color(theme.text)
            .on_hover(cx.listener(|this, hovered, _, cx| this.hover(*hovered, cx)));
        let asks = match self.asks {
            Some(Question::Remote) => Some(self.remote_question(theme, window, cx)),
            Some(to @ Question::Link(_)) => self.link_question(theme, to, window, cx),
            Some(Question::File(_)) | None => None,
        };
        if let Some((inside, height)) = asks {
            self.fit(height, window);
            return bubble.child(self.around(theme, inside, height));
        }
        let files = self.files.read(cx);
        let Some(file) = self.file.and_then(|id| files.transfer(id)).cloned() else {
            let Some(note) = self.note.clone() else {
                // Between something going away and the window closing, there's nothing to say.
                let Some(hint) = self.hint else {
                    return bubble;
                };
                let (inside, height) = self.hint_card(theme, hint, window, cx);
                self.fit(height, window);
                return bubble.child(self.around(theme, inside, height));
            };
            let (inside, height) = self.note_card(theme, &note, window, cx);
            self.fit(height, window);
            return bubble.child(self.around(theme, inside, height));
        };
        let says = Says::about(&file);
        let detail = if self.asks_to_quit {
            PRESS_AGAIN.into()
        } else {
            says.detail(&file, &files.phone_name())
        };

        let lines = match says {
            Says::Failed => count_lines(&detail, 12., says.room(), window),
            _ => 1,
        };
        let name = count_lines(&file.name, 14., says.room(), window);
        let height = says.height(name, lines);
        self.fit(height, window);

        let progress = (says == Says::Arriving).then(|| file.progress());
        let detail = match says {
            Says::Failed => div().line_clamp(MOST_LINES).child(detail),
            _ => div().truncate().child(detail),
        };
        let row = file_row(theme, &file, NAME_LINES, detail, progress).gap(px(BETWEEN));
        let card = div();
        let card = match says {
            Says::Asking => {
                let to = Question::File(file.id);
                card.child(row)
                    .child(Self::answers(theme, to, "Take it", cx))
            }
            Says::Arriving => {
                let id = file.id;
                card.child(
                    row.child(
                        row_button("stop", "close", "Stop", theme.text)
                            .size(px(SMALL))
                            .on_click(cx.listener(move |this, _, _, cx| this.stop(id, cx))),
                    ),
                )
            }
            Says::Saved => card.child(row.children(file.path.clone().map(|path| {
                // A little narrower, or the line beside it wouldn't fit.
                button(theme, "Show")
                    .w(px(SHOW))
                    .h(px(28.))
                    .px(px(10.))
                    .justify_center()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        show_file(Some(&path), cx);
                        this.close(cx);
                    }))
            }))),
            // It stays until it's dismissed, so there's a cross to do that with.
            Says::Failed => card.child(
                row.child(
                    row_button("dismiss", "close", "Close", theme.text)
                        .size(px(SMALL))
                        .on_click(cx.listener(|this, _, _, cx| this.done(cx))),
                ),
            ),
        };

        bubble.child(self.around(theme, card, height))
    }
}

/// What hangs from the icon: a raised card with a line around it, `height` tall, and its point at
/// the top, `tail` from the left. The panel under the icon has the same shape.
pub(super) fn hangs(theme: &Theme, inside: Div, height: f32, tail: f32) -> Div {
    hangs_with(theme, inside, height, tail, PADDING)
}

/// The same with this much room inside it all round: the panel's is its own.
pub(super) fn hangs_with(theme: &Theme, inside: Div, height: f32, tail: f32, room: f32) -> Div {
    // The line around it keeps it apart from a white window behind it.
    let round = if theme.is_material() {
        ROUND_IN_MATERIAL
    } else {
        ROUND
    };
    let card = inside
        .h(px(height))
        .p(px(room))
        .rounded(px(round))
        .border_1()
        .border_color(theme.line)
        .bg(theme.raised);
    div()
        .size_full()
        .relative()
        .pt(px(TAIL.1))
        .child(card)
        // After the card and a little into it, so the card's line doesn't cut it off.
        .child(
            svg()
                .data(br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 18 8"><path d="M0 8L7.2 1.1Q9-.6 10.8 1.1L18 8Z"/></svg>"#)
                .absolute()
                .top(px(1.5))
                .left(px(tail - TAIL.0 / 2.))
                .w(px(TAIL.0))
                .h(px(TAIL.1))
                .text_color(theme.raised),
        )
}

/// Said once from the icon, the first time SyncBridge is there without its window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hint {
    /// It started with the computer, and no window opened.
    Started,
    /// Its window was closed, and it's still there.
    StillRunning,
}

impl Hint {
    /// The headline and the sentence under it, for where something else than the bubble says
    /// it: on Windows the icon itself does.
    pub fn words(self) -> (&'static str, &'static str) {
        (self.title(), UNDER_ITS_ICON)
    }

    fn title(self) -> &'static str {
        match self {
            Hint::Started if cfg!(target_os = "macos") => "SyncBridge started with your Mac",
            Hint::Started => "SyncBridge started with your computer",
            Hint::StillRunning => "SyncBridge is still running",
        }
    }
}

/// Where SyncBridge went, and what the icon is for.
const UNDER_ITS_ICON: &str =
    "Click this icon for files, the clipboard, alerts and the remote. Quit is in there too.";
/// How often to look whether someone clicked somewhere else while the hint is there. The bubble
/// never has the keyboard, so that's the only way it hears of it.
const LOOK_FOR_CLICKS: Duration = Duration::from_millis(30);

/// What to do about the bubble when it also has the hint, which stays until someone has seen it.
fn with_hint(next: Next, has_hint: bool) -> Next {
    match next {
        Next::Close if has_hint => Next::Stay,
        next => next,
    }
}

/// Whether the newest file from the phone belongs in a bubble that's asked to open. `asks` says
/// that there's a question that isn't about a file.
fn is_news(about: About, asks: bool, is_over: bool) -> bool {
    about == About::Phone && !(asks && is_over)
}

/// Whether a question is one that the bubble asks in words of its own, without a file.
fn not_about_a_file(question: &Question) -> bool {
    !matches!(question, Question::File(_))
}

/// macOS draws a shadow and a faint edge around the whole window. For the bubble that includes
/// the empty strip beside the tail, where it shows as a see-through frame. The bubble has a line
/// of its own around it, so the system's is turned off.
#[cfg(target_os = "macos")]
pub(super) fn plain_window() {
    plain_window_this_wide(WIDTH);
}

/// The same for the app's window that's this wide: the panel, which is wider than the bubble.
#[cfg(target_os = "macos")]
pub(super) fn plain_window_this_wide(width: f32) {
    super::with_native_windows(
        move |window| super::is_wide(window, width),
        |window| {
            // SAFETY: `setHasShadow:` takes yes or no.
            let _: () = unsafe { objc2::msg_send![window, setHasShadow: false] };
        },
    );
}

#[cfg(not(target_os = "macos"))]
pub(super) fn plain_window() {}

#[cfg(not(target_os = "macos"))]
pub(super) fn plain_window_this_wide(_: f32) {}

/// Where the bubble goes on a screen that's `screen` wide, for an icon whose middle is at
/// `icon`: its left edge, and where its tail points, from that edge. The bubble hangs in the
/// middle under the icon, unless that would push it off the screen.
#[cfg(test)]
pub(super) fn under(icon: f32, screen: f32) -> (f32, f32) {
    under_with(icon, screen, ROUND)
}

/// How round the corners are of what hangs from the icon, in the look that's chosen. Whoever
/// opens it has no window to ask yet.
pub(super) fn corners_now() -> f32 {
    match theme::chosen().0 {
        theme::Look::Classic => ROUND,
        theme::Look::Material => ROUND_IN_MATERIAL,
    }
}

/// The same for what has corners this round: the tail stays clear of them.
pub(super) fn under_with(icon: f32, screen: f32, round: f32) -> (f32, f32) {
    under_this_wide(icon, screen, round, WIDTH)
}

/// The same for what's this wide: the panel, which is wider than the bubble.
pub(super) fn under_this_wide(icon: f32, screen: f32, round: f32, width: f32) -> (f32, f32) {
    let left = (icon - width / 2.)
        .min(screen - width - FROM_EDGE)
        .max(FROM_EDGE);
    // Not into the round corners.
    let reach = round + TAIL.0 / 2.;
    (left, (icon - left).clamp(reach, width - reach))
}

/// How many lines this takes in so much room.
pub(super) fn count_lines(text: &str, size: f32, width: f32, window: &Window) -> usize {
    let run = window.text_style().to_run(text.len());
    let text = SharedString::from(text.to_string());
    let shaped = window
        .text_system()
        .shape_text(text, px(size), &[run], Some(px(width)), None);
    let lines = shaped.map(|lines| {
        let wrapped = lines.iter().map(|line| line.wrap_boundaries().len() + 1);
        wrapped.sum()
    });
    lines.unwrap_or(1)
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
    fn what_went_wrong_gets_the_room_it_needs() {
        let one = Says::Failed.height(1, 1);
        assert_eq!(one, Says::Saved.height(1, 1));
        assert_eq!(Says::Failed.height(1, 3), one + 2. * LINE);
        // More than that is cut off, and nothing at all still has a line.
        assert_eq!(Says::Failed.height(1, 9), one + 2. * LINE);
        assert_eq!(Says::Failed.height(1, 0), one);
        // Everything else has one line.
        assert_eq!(Says::Asking.height(1, 3), Says::Asking.height(1, 1));
    }

    #[test]
    fn a_long_name_gets_a_second_line_and_no_third() {
        for says in [Says::Asking, Says::Arriving, Says::Saved, Says::Failed] {
            let one = says.height(1, 1);
            assert_eq!(says.height(2, 1), one + LINE, "{says:?}");
            assert_eq!(says.height(7, 1), one + LINE, "{says:?}");
            assert_eq!(says.height(0, 1), one, "{says:?}");
        }
        // Next to the question there's nothing else in the row.
        assert!(Says::Asking.room() > Says::Failed.room());
        assert!(Says::Failed.room() > Says::Saved.room());
    }

    #[test]
    fn hangs_under_the_icon_and_stays_on_the_screen() {
        // With room on both sides, its middle is under the icon's.
        assert_eq!(under(700., 1512.), (540., 160.));
        // Near the right edge it stops short, and the tail still points at the icon.
        assert_eq!(under(1400., 1512.), (1180., 220.));
        // The tail stays clear of the corners.
        assert_eq!(under(1505., 1512.), (1180., 295.));
        assert_eq!(under(5., 1512.), (12., 25.));
        // In Material the corners are rounder, and the tail stays clear of those too.
        assert_eq!(under_with(700., 1512., ROUND_IN_MATERIAL), (540., 160.));
        assert_eq!(under_with(1505., 1512., ROUND_IN_MATERIAL), (1180., 287.));
        assert_eq!(under_with(5., 1512., ROUND_IN_MATERIAL), (12., 33.));
    }

    #[test]
    fn a_question_goes_first_then_the_file_then_what_the_menu_led_to() {
        use syncbridge_core::net::Answer;

        let link = |answer| Note::Link {
            host: "museu.example".into(),
            answer,
        };
        let (waits, opened, refused) =
            (link(None), link(Some(Answer::Yes)), link(Some(Answer::No)));
        // The phone is waiting, whatever else there is.
        for file in [None, Some(Says::Saved), Some(Says::Failed)] {
            for note in [None, Some(&opened), Some(&Note::Ringing)] {
                assert_eq!(next(true, file, note, false), Next::Stay);
            }
        }
        // A file is followed to its end, and a note waits behind it.
        assert_eq!(
            next(false, Some(Says::Arriving), Some(&opened), false),
            Next::Stay
        );
        assert_eq!(
            next(false, Some(Says::Saved), Some(&refused), false),
            Next::CloseSoon
        );
        assert_eq!(next(false, Some(Says::Saved), None, true), Next::Stay);

        // After the menu: waiting and ringing stay, "It opened" is read in a moment, and what
        // went wrong stays until its cross is clicked.
        assert_eq!(next(false, None, Some(&waits), false), Next::Stay);
        assert_eq!(next(false, None, Some(&Note::Ringing), false), Next::Stay);
        assert_eq!(next(false, None, Some(&opened), false), Next::CloseSoon);
        assert_eq!(next(false, None, Some(&opened), true), Next::Stay);
        assert_eq!(next(false, None, Some(&refused), false), Next::Stay);
        // Nothing left to say.
        assert_eq!(next(false, None, None, false), Next::Close);
        assert_eq!(next(false, None, None, true), Next::Close);

        // A file that's over is only shown when it's what the bubble opens for.
        assert!(is_news(About::Phone, false, true) && is_news(About::Phone, false, false));
        assert!(is_news(About::Phone, true, false) && !is_news(About::Phone, true, true));
        assert!(!is_news(About::Note, false, false) && !is_news(About::Note, true, true));

        assert!(not_about_a_file(&Question::Remote) && not_about_a_file(&Question::Link(7)));
        assert!(!not_about_a_file(&Question::File(7)));
    }

    #[test]
    fn the_hint_stays_until_someone_has_seen_it() {
        // Nothing else to say: without the hint the bubble closes, with it it stays.
        assert_eq!(with_hint(Next::Close, false), Next::Close);
        assert_eq!(with_hint(Next::Close, true), Next::Stay);
        // It never changes what a file or a question needs.
        for next in [Next::Stay, Next::CloseSoon] {
            for has_hint in [true, false] {
                assert_eq!(with_hint(next, has_hint), next);
            }
        }
        assert_eq!(Hint::StillRunning.title(), "SyncBridge is still running");
        assert!(
            Hint::Started
                .title()
                .starts_with("SyncBridge started with your")
        );
        assert!(UNDER_ITS_ICON.contains("Quit is in there too"));
    }
}
