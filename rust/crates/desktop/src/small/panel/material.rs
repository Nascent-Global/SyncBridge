//! The compact panel, as round 17 drew it (`design/desktop/round17.py`): the phone on one line
//! with "Disconnect" as a small button and "Ring my phone" as a round one, the four parts as
//! icons in one container, the chosen part's name once on the first line of its pane with
//! "Clear" and the part's switch, the pane as tall as what it holds, and two equal buttons at
//! the bottom. It's the panel of the Material look. What each thing does is in `panel.rs`, which
//! both looks share.
//!
//! Every page has one place that scrolls (`Panel::region`). What's above and below it keeps
//! its height, so the panel is as tall as that plus what the place holds, 240 at most for a
//! part. That's counted for the moment the panel opens (`pane_tall`, `with_phone`), and
//! measured once it's drawn, because words can wrap: see `Panel::wants`.

use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    AnyElement, App, Context, Div, FontWeight, Hsla, KeyDownEvent, Role, SharedString, Stateful,
    Window, canvas, div, prelude::*, px,
};
use syncbridge_core::Phone;

use super::{HeadSays, Panel, Part, Shows, cannot_ring, cover_says, head_says, more_wait};
use crate::alerts::battery_says;
use crate::app::YOUR_PHONE;
use crate::app::before_disconnecting;
use crate::background;
use crate::material::Roles;
use crate::screens::permissions::{
    FirstLook, OnPressed, Pressed, allowed_of, first_lines, first_rows,
};
use crate::screens::{
    ALERTS_SWITCH, ForPanel, Nothing, Question, RingButton, Whereabouts, control_line,
    control_switch, file_art, how_much, may_it_control, may_it_open, permission_line, readable,
    screen_with_pointer,
};
use crate::sidebar::shape_of_phone;
use crate::theme::{HOVERED, PRESSED, Theme, role};
use crate::ui::{
    Follows, RowKind, Shape, Type, artwork, button, control, drawn_battery, empty_shelf,
    flat_handset, focus_of, icon, icon_button, in_groups, motion_is_reduced, on, primary_button,
    primary_button_with_icon, ring, ring_inside, shaped, small_alert, small_devices, small_note,
    spinning, switch_in, text_button, turning, with_tip,
};

/// Phosphor's bell-ringing isn't in `assets/icons` yet: the file is awaited. Until it's there,
/// "Ring my phone" has the bell the app has. Then it's one line in `assets.rs` and its name
/// here.
const RING_ICON: &str = "notifications";
/// Phosphor's power and arrow-square-out are awaited too. Until they're there, "Quit" and
/// "Open" carry their word alone. Then it's one line each in `assets.rs` and its name here.
const QUIT_ICON: Option<&str> = None;
const OPEN_ICON: Option<&str> = None;

/// The phone on top, and its shape with the phone in it.
const HEAD: f32 = 40.;
const SHAPE: (f32, f32) = (36., 20.);
/// The row of icons with the room above it, and the first line of the pane with its own.
const ICONS: (f32, f32) = (10., 40.);
const TITLE: (f32, f32) = (6., 32.);
/// The pane: the room above it, how tall a row is, and the room between two rows.
const ABOVE_PANE: f32 = 4.;
const ROW: f32 = 44.;
const BETWEEN: f32 = 4.;
/// A pane with nothing in it, so that all four parts are as tall while they're empty, and
/// the most a pane gets before it scrolls inside.
const EMPTY: f32 = 132.;
pub(super) const PANE_MOST: f32 = 240.;
/// How tall Settings and Permissions get inside the panel before they scroll.
pub(super) const PAGE_MOST: f32 = 340.;
/// Everything to press: Material's extra small size. And the bottom row with the room above it.
const BUTTON: f32 = 32.;
const FOOT: (f32, f32) = (10., BUTTON);
/// This computer's screen in Remote, and the pointer in it.
const SCREEN: f32 = 132.;
const POINTER: f32 = 16.;

/// How tall a part's pane is with so many rows in it, when each takes one row's height. A
/// part with nothing in it is as tall as the others are then.
pub(super) fn pane_tall(part: Part, rows: usize) -> f32 {
    let many = rows as f32;
    let tall = match (part, rows) {
        // The row to send with is always there. Under it the shelf, or the files.
        (Part::Files, 0) => ROW + BETWEEN + 84.,
        (Part::Files, _) => ROW + many * (BETWEEN + ROW),
        (Part::Remote, _) | (_, 0) => EMPTY,
        _ => many * ROW + (many - 1.) * BETWEEN,
    };
    tall.min(PANE_MOST)
}

/// How tall everything in the panel is with a phone, when its pane is this tall.
pub(super) fn with_phone(pane: f32) -> f32 {
    HEAD + ICONS.0 + ICONS.1 + TITLE.0 + TITLE.1 + ABOVE_PANE + pane + FOOT.0 + FOOT.1
}

/// How tall the window would have to be for the place that scrolls to show all it holds, up
/// to `most`: as tall as it is, less the room that the place has too much, or more by what it
/// lacks. That's only true while the page is laid out for the window as it is, so everything
/// around the place fills the window (`super::card_tall`).
pub(super) fn window_for(window: f32, place: f32, holds: f32, most: f32) -> f32 {
    window - (place - holds.min(most))
}

/// A second line: 12 on 16, and not heavier than what it's about.
fn second(theme: &Theme) -> Div {
    Type::LabelMedium
        .on(div())
        .font_weight(FontWeight::NORMAL)
        .text_color(theme.muted)
}

/// A button of the panel: 32 high, with its words whole.
fn small(button: Stateful<Div>) -> Stateful<Div> {
    button.h(px(BUTTON)).px(px(12.))
}

/// Something round to press that only shows an icon: 32 across, with its name in a tooltip
/// and for a screen reader. `looks` are its ground at rest, under the pointer and pressed.
fn round(
    theme: &Theme,
    id: &'static str,
    icon_name: &'static str,
    name: impl Into<SharedString>,
    looks: [Hsla; 3],
    ink: Hsla,
) -> Stateful<Div> {
    let name = name.into();
    let button = control(id, name.clone())
        .flex_none()
        .size(px(BUTTON))
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .bg(looks[0])
        .hover(|button| button.bg(looks[1]))
        .active(|button| button.bg(looks[2]))
        .focus_visible(|button| button.shadow(ring(theme.accent, theme.raised)))
        .child(icon(icon_name, ink).size(px(18.)));
    with_tip(theme, button, name)
}

/// What the panel shows where a part has nothing to list: the app's own drawing, and words
/// for a screen reader only.
fn nothing_here(theme: &Theme, roles: &Roles, part: Part, why: Nothing, alone: bool) -> Div {
    let drawing = match (part, why) {
        (Part::Files, _) => empty_shelf(theme, 80.),
        (_, Nothing::SwitchedOff) => small_devices(theme, None, false),
        (Part::Alerts, _) => small_devices(theme, Some(small_alert(roles)), true),
        _ => small_devices(theme, Some(small_note(roles)), true),
    };
    let says = match why {
        Nothing::Yet => "Nothing here yet",
        Nothing::SwitchedOff => "Switched off",
    };
    let place = div()
        .id("nothing here")
        .role(Role::Group)
        .aria_label(format!("{}. {says}", part.screen().title()))
        .flex()
        .items_center()
        .justify_center()
        .child(drawing);
    let tall = match (part, alone) {
        (Part::Files, _) => 84.,
        (_, true) => EMPTY,
        (_, false) => 84.,
    };
    div()
        .flex_none()
        .min_h(px(tall))
        .flex()
        .flex_col()
        .justify_center()
        .child(place)
}

impl Panel {
    /// How tall the panel is with a phone when it opens, before anything was measured: with
    /// the chosen part's pane, or on Windows with the pane of the fullest part, which it keeps
    /// until it closes so that the row of icons never moves from under the pointer.
    pub(super) fn opens_with_phone(&self, fullest: bool, cx: &App) -> f32 {
        let rows = |part: Part| match part {
            Part::Files => self.files.read(cx).latest(usize::MAX).len(),
            Part::Clipboard => self.clipboard.read(cx).listed(),
            Part::Alerts => self.notifications.read(cx).listed(),
            Part::Remote => 0,
        };
        let pane = |part: Part| pane_tall(part, rows(part));
        let tall = if fullest {
            Part::ALL.map(pane).into_iter().fold(0., f32::max)
        } else {
            pane(self.part)
        };
        with_phone(tall)
    }

    /// Everything in the compact panel for what it shows: the column that fills it, with the
    /// one place that scrolls, then what went wrong if something did, and the bottom row. Also
    /// the phone's question that's on it, and the number that's compared on it.
    pub(super) fn compact(
        &mut self,
        theme: &'static Theme,
        roles: &'static Roles,
        shows: Shows,
        phone: Option<&Phone>,
        said: Option<(String, bool)>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> (Div, Option<Question>, Option<String>) {
        let column = div().flex().flex_col();
        let (mut asked, mut number) = (None, None);
        // A page that isn't a list is as tall as what's on it.
        let whole = (0., f32::INFINITY);
        let column = match (shows, phone) {
            (Shows::Leaving, Some(phone)) => {
                let head = self.material_head(theme, roles, phone, window, cx);
                let card = self.material_leaving(theme, &phone.name, cx);
                let rows = vec![card.into_any_element()];
                column
                    .child(head)
                    .child(self.region("leaving", rows, None, whole, window, cx))
            }
            (Shows::Parts | Shows::Away, Some(phone)) => {
                let head = self.material_head(theme, roles, phone, window, cx);
                let (question, to) = self.material_question(theme, roles, cx).unzip();
                asked = to;
                let column = column.child(head).children(question);
                if shows.offers_parts() {
                    let row = self.material_parts(theme, roles, true, window, cx);
                    let (line, rows, focused) = self.material_part(theme, roles, window, cx);
                    let name = self.part.screen().title();
                    let pane = self
                        .region(name, rows, focused, (BETWEEN, PANE_MOST), window, cx)
                        .mt(px(ABOVE_PANE))
                        // Under "Reduce motion" the height changes at once, and what's in
                        // the pane fades in.
                        .opacity(self.pane_shows(window));
                    column.child(row).child(line).child(pane)
                } else {
                    let away = self.material_away(theme, roles, &phone.name, window, cx);
                    let rows = vec![away.into_any_element()];
                    column.child(self.region("away", rows, None, whole, window, cx))
                }
            }
            (Shows::Settings, _) => {
                let (top, title, lines, focused) =
                    self.material_settings(theme, phone.is_some(), window, cx);
                column.child(top).child(self.region(
                    title,
                    lines,
                    focused,
                    (0., PAGE_MOST),
                    window,
                    cx,
                ))
            }
            (Shows::FirstPermissions, _) => {
                column.child(self.material_first(theme, roles, phone, window, cx))
            }
            (Shows::SetUp, _) => {
                let rows = vec![self.set_up(theme, cx).into_any_element()];
                column.child(self.region("set up", rows, None, whole, window, cx))
            }
            // Without a phone: the code, or the number.
            _ => {
                let (page, _, seen) = self.pairing(theme, window, cx);
                number = seen;
                let rows = vec![page.into_any_element()];
                column.child(self.region("pairing", rows, None, whole, window, cx))
            }
        };
        // What went wrong with remembering the phone, or the second press that quitting asks
        // for, above the bottom row.
        let said = said.map(|(said, went_wrong)| {
            let color = if went_wrong { theme.danger } else { theme.text };
            second(theme)
                .flex_none()
                .mt(px(8.))
                .text_color(color)
                .child(said)
        });
        let column = column.children(said).child(self.material_foot(theme, cx));
        (column, asked, number)
    }

    /// How tall everything in the panel is counted to be for what it shows, before it was
    /// measured. With a phone it's exact while every row is one row high. `fullest` is for
    /// Windows, where the panel keeps the height of its fullest part.
    pub(super) fn counted(&self, shows: Shows, fullest: bool, cx: &App) -> f32 {
        let foot = FOOT.0 + FOOT.1;
        let question = match self.files.read(cx).question() {
            Some(_) => 10. + 20. + 40. + 8. + BUTTON,
            None => 0.,
        };
        match shows {
            Shows::Parts => self.opens_with_phone(fullest, cx) + question,
            // The picture of the row and the part, with the words over it.
            Shows::Away => {
                HEAD + ICONS.0 + ICONS.1 + TITLE.0 + TITLE.1 + ABOVE_PANE + ROW + foot + question
            }
            // The card with its headline, three lines of what it means, and its answers.
            Shows::Leaving => HEAD + 10. + 24. + 20. + 2. + 48. + 10. + BUTTON + foot,
            Shows::Settings => BUTTON + PAGE_MOST + foot,
            Shows::FirstPermissions => BUTTON + PAGE_MOST + 8. + BUTTON + foot,
            // The drawing, the headline, three lines of what to do, and the button.
            Shows::SetUp => 225. + foot,
            // The line about the other way has this computer's name in it, and takes two
            // lines with most names.
            Shows::Code => {
                super::pairing::material_code_height(0., super::pairing::Under::OtherWay, 2.) + foot
            }
            Shows::Number => super::pairing::material_number_height(1., 1.) + foot,
        }
    }

    /// The one place of a page that scrolls: its rows, `between` apart, in the room that's
    /// left between what's above and below it. After it's drawn it tells the panel how tall
    /// the window would have to be for it to show all of them, up to `most`. `page` names it,
    /// so that another one starts at its top.
    pub(super) fn region(
        &mut self,
        page: &'static str,
        rows: Vec<AnyElement>,
        focused: Option<usize>,
        (between, most): (f32, f32),
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Div {
        if self.listed != page {
            self.listed = page;
            self.list = Follows::default();
        }
        self.list.keep_in_sight(focused, window);
        let rows = rows.into_iter().enumerate().map(|(place, row)| {
            div()
                .flex_none()
                .when(place > 0, |row| row.mt(px(between)))
                .child(row)
        });
        // Where the rows end, from the top of the window. It's the last child, so the rows
        // keep their places for the keyboard.
        let end = Rc::new(Cell::new(0.));
        let (ends, ended) = (end.clone(), end);
        let mark = canvas(
            move |area, _, _| ends.set(area.origin.y / px(1.)),
            |_, (), _, _| {},
        )
        .flex_none()
        .w_full()
        .h_0();
        let scroll = self.list.scroll.clone();
        let panel = cx.weak_entity();
        let follows = canvas(
            move |area, window, cx| {
                // How far the rows reach under the top of this place, scrolled or not.
                let scrolled = scroll.offset().y / px(1.);
                let holds = ended.get() - area.origin.y / px(1.) - scrolled;
                let wanted = window_for(
                    window.viewport_size().height / px(1.),
                    area.size.height / px(1.),
                    holds,
                    most,
                );
                cx.defer(move |cx| {
                    let _ = panel.update(cx, |panel, cx| panel.wants(wanted, cx));
                });
            },
            |_, (), _, _| {},
        )
        // Over the whole place, from its top. Without a corner to start from, it would sit
        // where the next thing in the place would go: under the list.
        .absolute()
        .top_0()
        .left_0()
        .size_full();
        let list = div()
            .id(page)
            .track_scroll(&self.list.scroll)
            .size_full()
            // Or the place shrinks them, and nothing is there to scroll to.
            .flex()
            .flex_col()
            .overflow_y_scroll()
            .children(rows)
            .child(mark);
        div()
            .relative()
            .flex_1()
            .min_h_0()
            .child(list)
            .child(follows)
    }

    /// Which phone, in its shape, how things stand with it, and the two things that are about
    /// the phone itself, all on one line: "Ring my phone" as a round button with its name in a
    /// tooltip, and "Disconnect" as a small button with its word.
    pub(super) fn material_head(
        &self,
        theme: &Theme,
        roles: &'static Roles,
        phone: &Phone,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let app = self.app.read(cx);
        let files = self.files.read(cx);
        let whereabouts = files.whereabouts();
        let says = head_says(
            whereabouts,
            files.ring_state().says(),
            files.is_controlled(),
            app.phone_battery,
        );
        let is_away = says == HeadSays::Away;
        let is_looking = whereabouts == Whereabouts::Looking;
        let turned = app.phone_turned(window, cx);
        // Lit while it's here. Away, the phone in the drawing is as quiet as its shape.
        let (body, screen) = if turned > 0.5 {
            (theme.muted, theme.line)
        } else {
            (role(roles.on_primary_container), theme.accent)
        };
        // Its shape turns round while it's being looked for, and stands still otherwise.
        let shape = if is_looking {
            let ground = role(roles.primary_container);
            spinning(Shape::Cookie6, SHAPE.0, ground, window)
        } else {
            turning(
                shape_of_phone(false, roles),
                shape_of_phone(true, roles),
                turned,
                SHAPE.0,
            )
        }
        .child(flat_handset(SHAPE.1, body, screen));

        let line = second(theme).flex().items_center().gap(px(5.));
        let cut = |words: SharedString| div().min_w_0().truncate().child(words);
        let line = match says {
            // While it's looked for, the name's line says so, on two lines if it needs them.
            HeadSays::Words(_) if is_looking => None,
            HeadSays::Words(words) => Some(line.child(cut(words.into()))),
            HeadSays::Away => Some(line.child("Away")),
            HeadSays::InUse => Some(
                line.text_color(theme.accent)
                    .child(icon("trackpad", theme.accent).size(px(14.)))
                    .child("In use"),
            ),
            HeadSays::Battery(battery, is_low) => {
                let color = if is_low { theme.danger } else { theme.muted };
                battery.map(|battery| {
                    line.text_color(color)
                        .child(drawn_battery(color, battery.0))
                        .child(cut(battery_says(battery).into()))
                })
            }
        };
        // The whole name is in a tooltip, because the line cuts a long one at its end.
        let name = Type::LabelLarge.on(div()).id("phone’s name");
        let name = if is_looking {
            name.line_clamp(2)
                .text_ellipsis()
                .child(app.about_phone(phone, cx))
        } else {
            name.truncate().child(phone.name.clone())
        };
        let name = with_tip(theme, name, phone.name.clone());

        let ring_button = files.ring_button();
        let ring_name = ring_button.name();
        let bell = app.has_ring_button(cx).then(|| {
            let press = cx.listener(|this, _: &gpui::ClickEvent, _, cx| {
                this.files
                    .update(cx, |files, cx| files.press_ring_button(cx));
            });
            let tonal = [theme.control, theme.track, theme.control_pressed];
            let ink = role(roles.on_secondary_container);
            match ring_button {
                // Filled while it rings: a click stops it.
                RingButton::Stop => {
                    let filled = [theme.fill, theme.fill_hover, theme.fill_pressed];
                    round(theme, "ring", RING_ICON, ring_name, filled, theme.on_accent)
                        .on_click(press)
                }
                RingButton::Ring { can_press: true } => {
                    round(theme, "ring", RING_ICON, ring_name, tonal, ink).on_click(press)
                }
                // It stays in its place, dimmed, and the keyboard passes it by.
                RingButton::Ring { can_press: false } => {
                    let says = cannot_ring(ring_name, &phone.name, is_away);
                    let button = div()
                        .id("ring")
                        .role(Role::Button)
                        .aria_label(says.clone())
                        .flex_none()
                        .size(px(BUTTON))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded_full()
                        .bg(theme.control)
                        .opacity(0.38)
                        .child(icon(RING_ICON, ink).size(px(18.)));
                    with_tip(theme, button, says)
                }
            }
        });
        // It keeps its word, in the danger colour with a line around it, and never gives way.
        let leave = Type::LabelLarge
            .on(control("disconnect", "Disconnect"))
            .flex_none()
            .h(px(BUTTON))
            .px(px(12.))
            .flex()
            .items_center()
            .justify_center()
            .rounded_full()
            .whitespace_nowrap()
            .border_1()
            .border_color(theme.off)
            .text_color(theme.danger)
            .hover(|leave| leave.bg(theme.danger_hover))
            .active(|leave| leave.bg(theme.danger_pressed))
            .focus_visible(|leave| leave.shadow(ring(theme.accent, theme.raised)))
            .track_focus(&self.leaves)
            .on_click(cx.listener(|this, _, _, cx| this.leave(true, cx)))
            .child("Disconnect");

        // In a window of its own that's too narrow for all of it on one line, the two
        // buttons go under the name.
        let wraps = self.is_own_window();
        div()
            .flex_none()
            .min_h(px(HEAD))
            .flex()
            .when(wraps, |head| head.flex_wrap())
            .items_center()
            .gap(px(10.))
            .child(shape)
            .child(
                div()
                    .flex_1()
                    .min_w(px(if wraps { 96. } else { 0. }))
                    .child(name)
                    .children(line),
            )
            .child(
                div()
                    .flex_none()
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .children(bell)
                    .child(leave),
            )
    }

    /// The row that switches between the four parts: icons only, in one container, with the
    /// chosen one on a tinted ground and the number of new notifications beside the bell. Each
    /// has its name in a tooltip and for a screen reader. It's one stop for Tab, and the arrow
    /// keys move along it and choose as they go. `can_use` is false for the faint picture of
    /// the row while the phone is away.
    pub(super) fn material_parts(
        &self,
        theme: &Theme,
        roles: &'static Roles,
        can_use: bool,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let has_keyboard = self.row.is_focused(window) && window.last_input_was_keyboard();
        let unseen = self.notifications.read(cx).unseen();
        let cells = Part::ALL.into_iter().enumerate().map(|(place, part)| {
            let is_chosen = part == self.part;
            let title = part.screen().title();
            let ink = if is_chosen {
                role(roles.on_secondary_container)
            } else {
                theme.muted
            };
            let new = (part == Part::Alerts && unseen > 0 && can_use).then_some(unseen);
            let name = match new {
                Some(new) => format!("{title}, {new} new"),
                None => title.to_owned(),
            };
            let cell = div()
                .id(("part", place))
                .flex_1()
                .min_w_0()
                .h(px(32.))
                .flex()
                .items_center()
                .justify_center()
                .gap(px(4.))
                .rounded(px(10.))
                .when(is_chosen, |cell| cell.bg(theme.control))
                .child(icon(part.screen().icon(), ink))
                .children(new.map(|new| {
                    Type::LabelMedium
                        .of(new.to_string())
                        .flex_none()
                        .text_color(ink)
                }));
            if !can_use {
                return cell;
            }
            let cell = cell
                .role(Role::Tab)
                .aria_label(name)
                .aria_selected(is_chosen)
                .aria_position_in_set(place + 1)
                .aria_size_of_set(Part::ALL.len())
                .cursor_pointer()
                .when(!is_chosen, |cell| cell.hover(|cell| cell.bg(theme.grey)))
                .when(is_chosen && has_keyboard, |cell| {
                    cell.shadow(ring_inside(theme.accent))
                })
                .on_click(cx.listener(move |this, _, _, cx| this.choose(part, cx)));
            with_tip(theme, cell, title)
        });
        let row = div()
            .id("parts")
            .flex_none()
            .mt(px(ICONS.0))
            .h(px(ICONS.1))
            .p(px(4.))
            .flex()
            .gap(px(2.))
            .rounded(px(14.))
            .bg(theme.frame)
            .children(cells);
        if !can_use {
            return row;
        }
        row.role(Role::TabList)
            .aria_label("Parts")
            .track_focus(&self.row)
            .tab_index(0)
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                if let Some(part) = this.part.after(&event.keystroke.key) {
                    this.choose(part, cx);
                    cx.stop_propagation();
                }
            }))
    }

    /// The first line of the pane: the part's name, once, then "Clear" while there's
    /// something to clear, and the part's switch.
    fn title_line(
        theme: &Theme,
        title: &'static str,
        clear: Option<Stateful<Div>>,
        switch: Option<Stateful<Div>>,
    ) -> Div {
        div()
            .flex_none()
            .mt(px(TITLE.0))
            .h(px(TITLE.1))
            .pl(px(4.))
            .flex()
            .items_center()
            .gap(px(4.))
            .child(
                Type::LabelLarge
                    .of(title)
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_color(theme.accent),
            )
            .children(clear)
            .children(switch)
    }

    /// "Clear", as a word.
    fn clear_button(
        theme: &Theme,
        clear: impl Fn(&mut Panel, &mut Context<Panel>) + 'static,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        on(theme.raised, theme, text_button(theme, "Clear"))
            .h(px(BUTTON))
            .px(px(8.))
            .on_click(cx.listener(move |this, _, _, cx| clear(this, cx)))
    }

    /// A part's switch, alone at the end of the pane's first line. The line names the part,
    /// and the switch has its own full name in a tooltip and for a screen reader.
    fn part_switch(
        theme: &Theme,
        name: &'static str,
        is_on: bool,
        window: &mut Window,
        cx: &mut App,
        set: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Stateful<Div> {
        let focus = focus_of(SharedString::from(format!("panel {name}")), window, cx);
        let switch = switch_in(theme, div().flex_none(), name, is_on, &focus, window, set);
        with_tip(theme, switch, name)
    }

    /// The chosen part: its first line, and its rows for the place that scrolls, with which of
    /// them the keyboard is in.
    pub(super) fn material_part(
        &mut self,
        theme: &'static Theme,
        roles: &'static Roles,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> (Div, Vec<AnyElement>, Option<usize>) {
        let part = self.part;
        let title = part.screen().title();
        // What a part has when there's nothing to list: its drawing, after whatever lines
        // stand above it.
        let with_nothing = |mut list: ForPanel| {
            if let Some(why) = list.nothing {
                let alone = list.rows.is_empty();
                let drawing = nothing_here(theme, roles, part, why, alone);
                list.rows.push(drawing.into_any_element());
            }
            (list.rows, list.focused)
        };
        match part {
            Part::Files => {
                let files = self.files.clone();
                let list = files.update(cx, |files, cx| files.for_panel(theme, window, cx));
                let clear = list.can_clear.then(|| {
                    Self::clear_button(
                        theme,
                        |this, cx| this.files.update(cx, |files, cx| files.clear_all(cx)),
                        cx,
                    )
                });
                let (mut rows, focused) = with_nothing(list);
                rows.insert(0, self.drop_row(theme, cx).into_any_element());
                let line = Self::title_line(theme, title, clear, None);
                (line, rows, focused.map(|row| row + 1))
            }
            Part::Clipboard => {
                let clipboard = self.clipboard.clone();
                let list = clipboard.update(cx, |clips, cx| clips.for_panel(theme, window, cx));
                let is_on = clipboard.read(cx).is_syncing();
                let set = move |on: &bool, _: &mut Window, cx: &mut App| {
                    clipboard.update(cx, |clips, cx| clips.sync(*on, cx));
                };
                let switch = Self::part_switch(theme, "Sync the clipboard", is_on, window, cx, set);
                let clear = list.can_clear.then(|| {
                    Self::clear_button(
                        theme,
                        |this, cx| this.clipboard.update(cx, |clips, cx| clips.clear(cx)),
                        cx,
                    )
                });
                let (rows, focused) = with_nothing(list);
                let line = Self::title_line(theme, title, clear, Some(switch));
                (line, rows, focused)
            }
            Part::Alerts => {
                let notifications = self.notifications.clone();
                let list = notifications.update(cx, |list, cx| list.for_panel(theme, window, cx));
                let is_on = notifications.read(cx).shows();
                let set = move |on: &bool, _: &mut Window, cx: &mut App| {
                    notifications.update(cx, |list, cx| list.show(*on, cx));
                };
                let switch = Self::part_switch(theme, ALERTS_SWITCH, is_on, window, cx, set);
                let clear = list.can_clear.then(|| {
                    Self::clear_button(
                        theme,
                        |this, cx| this.notifications.update(cx, |list, cx| list.clear(cx)),
                        cx,
                    )
                });
                let (rows, focused) = with_nothing(list);
                let line = Self::title_line(theme, title, clear, Some(switch));
                (line, rows, focused)
            }
            Part::Remote => self.material_remote(theme, window, cx),
        }
    }

    /// Sending, in one row: a frame to drop onto, and "Choose files" for the same without
    /// dragging. It lights up while files are held over the panel.
    fn drop_row(&self, theme: &Theme, cx: &mut Context<Self>) -> Stateful<Div> {
        let is_held = cx.has_active_drag();
        let (words, ink, edge) = if is_held {
            ("Let go to send", theme.accent, theme.accent)
        } else {
            ("Drop files here", theme.muted, theme.off)
        };
        let choose = (!is_held).then(|| {
            small(on(theme.raised, theme, button(theme, "Choose files")))
                // What's picked goes like files from the icon's menu.
                .on_click(|_, _, cx| cx.defer(background::choose_files))
        });
        // In a window of its own that's too narrow for both, the button goes under the words.
        let wraps = self.is_own_window();
        div()
            .id("drop here")
            .flex_none()
            .min_h(px(ROW))
            .pl(px(12.))
            .pr(px(6.))
            .py(px(if wraps { 5. } else { 0. }))
            .flex()
            .when(wraps, |row| row.flex_wrap())
            .items_center()
            .gap(px(8.))
            .rounded(px(12.))
            .border_1()
            .border_dashed()
            .border_color(edge)
            .when(is_held, |row| row.bg(theme.accent.opacity(0.12)))
            .child(icon("up", ink).size(px(18.)))
            .child(
                Type::BodyMedium
                    .of(words)
                    .flex_1()
                    .min_w(px(if wraps { 96. } else { 0. })),
            )
            .children(choose)
    }

    /// Remote: its switch on the first line, how the system stands to it with the one button
    /// for that, the way to stop it while the phone is in control, and this computer's screen
    /// with the pointer where it really is. The line about the system is the Remote screen's
    /// own.
    fn material_remote(
        &mut self,
        theme: &'static Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> (Div, Vec<AnyElement>, Option<usize>) {
        let title = Part::Remote.screen().title();
        let files = self.files.read(cx);
        let is_used = files.is_controlled();
        let has_spot = is_used && files.shows_spot();
        let at = files.pointer().unwrap_or((0.5, 0.5));

        let mut rows: Vec<AnyElement> = Vec::new();
        let mut stops = Vec::new();
        let switch = if crate::remote::WORKS_HERE {
            let focus = focus_of("panel remote switch", window, cx);
            let switch = control_switch(
                theme,
                div().flex_none(),
                &self.files,
                true,
                &focus,
                window,
                cx,
            );
            Some(switch)
        } else {
            // Where the remote doesn't work, the Remote screen's own line says so.
            let (says, on_line) = control_line(theme, &self.files, true, false, window, cx);
            rows.push(says);
            stops.push(on_line);
            None
        };
        if let Some((_, (line, on_line))) =
            permission_line(theme, &self.files, &self.known, window, cx)
        {
            rows.extend(in_groups(theme, vec![(line, RowKind::Row)]));
            stops.push(on_line);
        }
        if is_used {
            let stop = small(on(
                theme.raised,
                theme,
                primary_button(theme, "Stop the remote"),
            ))
            .on_click(cx.listener(|this, _, _, cx| {
                this.files.update(cx, |files, cx| files.stop_remote(cx));
            }));
            let row = div()
                .flex_none()
                .min_h(px(36.))
                .pl(px(4.))
                .flex()
                .items_center()
                .gap(px(8.))
                .child(second(theme).flex_1().min_w_0().child("Or press Esc twice"))
                .child(stop);
            rows.push(row.into_any_element());
        }
        let focused = stops
            .iter()
            .position(|stop| stop.contains_focused(window, cx));
        let drawing = div()
            .flex_none()
            .min_h(px(if rows.is_empty() { EMPTY } else { 96. }))
            .flex()
            .items_center()
            .justify_center()
            .when(!crate::remote::WORKS_HERE, |drawing| drawing.opacity(0.4))
            .child(screen_with_pointer(
                theme, SCREEN, POINTER, at, is_used, has_spot,
            ));
        rows.push(drawing.into_any_element());
        let line = Self::title_line(theme, title, None, switch);
        (line, rows, focused)
    }

    /// A question from the phone, as a card under the phone and above the row of icons: what
    /// it's about on as many lines as it needs, and its two answers, of which the yes is the
    /// one filled button. It's the question that the Files screen has, the one that came
    /// first, and the answers go where the bubble's go.
    pub(super) fn material_question(
        &self,
        theme: &Theme,
        roles: &Roles,
        cx: &mut Context<Self>,
    ) -> Option<(Div, Question)> {
        let files = self.files.read(cx);
        let to = files.question()?;
        let phone = files.phone_name();
        let drawn = role(roles.on_secondary_container);
        let asks = |art: &'static str, words: String, under: String| {
            div()
                .min_h(px(40.))
                .flex()
                .items_center()
                .gap(px(8.))
                .child(shaped(Shape::Cookie4, 32., theme.control).child(artwork(art, 18., drawn)))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        // The whole of it, on as many lines as it needs, up to three.
                        .child(Type::BodyMedium.of(words).line_clamp(3).text_ellipsis())
                        .children((!under.is_empty()).then(|| second(theme).child(under))),
                )
        };
        let (row, yes) = match to {
            Question::File(id) => {
                let file = files.transfer(id)?.clone();
                let detail = format!("{} from {phone}", how_much(&file));
                (asks(file_art(&file), file.name.clone(), detail), "Take it")
            }
            Question::Remote => (
                asks("device-mobile", may_it_control(&phone), String::new()),
                "Allow",
            ),
            Question::Link(_) => {
                let address = files.asked_address()?;
                let row = asks("link", may_it_open(address, &phone), readable(address));
                (row, "Open")
            }
        };
        let more = more_wait(files.more_questions());
        let id = |answer: &str| SharedString::from(format!("panel {answer} {to:?}"));
        let no = small(on(theme.frame, theme, button(theme, "No thanks")))
            .id(id("no"))
            .flex_1()
            .min_w_0()
            .on_click(cx.listener(move |this, _, _, cx| this.answer(to, false, cx)));
        let yes = small(on(theme.frame, theme, primary_button(theme, yes)))
            .id(id("yes"))
            .flex_1()
            .min_w_0()
            .on_click(cx.listener(move |this, _, _, cx| this.answer(to, true, cx)));
        let card = div()
            .flex_none()
            .mt(px(10.))
            .p(px(10.))
            .rounded(px(16.))
            .bg(theme.frame)
            .child(row)
            .child(div().mt(px(8.)).flex().gap(px(8.)).child(no).child(yes))
            .children(more.map(|more| second(theme).mt(px(6.)).text_center().child(more)));
        Some((card, to))
    }

    /// The row and the part while the phone is away: a faint picture of them, which nothing
    /// can press, reach with Tab or read out, and over it what happened and what to do. It
    /// lifts by itself when the phone is back.
    pub(super) fn material_away(
        &self,
        theme: &Theme,
        roles: &'static Roles,
        phone: &str,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let problem = self.files.read(cx).receive_problem().map(str::to_owned);
        let (is_away, means) = cover_says(phone, problem);
        let again = small(on(
            theme.grey,
            theme,
            primary_button_with_icon(theme, "retry", "Try again"),
        ))
        .on_click(cx.listener(|this, _, _, cx| this.look_again(cx)));
        // The picture is behind, and the words over it are what the place is as tall as: a
        // reason that takes more lines makes it taller, and nothing runs out of it.
        let picture = ICONS.1 + TITLE.0 + TITLE.1 + ABOVE_PANE + ROW;
        let ghost = div()
            .absolute()
            .top_0()
            .left_0()
            .right_0()
            .opacity(0.28)
            .child(self.material_parts(theme, roles, false, window, cx).mt_0())
            .child(Self::title_line(
                theme,
                self.part.screen().title(),
                None,
                None,
            ))
            .child(
                div()
                    .mt(px(ABOVE_PANE))
                    .h(px(ROW))
                    .rounded(px(12.))
                    .border_1()
                    .border_dashed()
                    .border_color(theme.off),
            );
        let cover = div()
            .id("away")
            .role(Role::Group)
            .aria_label(format!("{is_away}. {means}"))
            .relative()
            .mx(px(-4.))
            .min_h(px(picture))
            .p(px(12.))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .text_center()
            .rounded(px(16.))
            .bg(theme.grey.opacity(0.8))
            // Nothing behind it is there to be pressed, and nothing should pass through it.
            .occlude()
            .child(Type::LabelLarge.of(is_away).max_w_full())
            .child(second(theme).max_w_full().child(means))
            .child(div().mt(px(10.)).child(again));
        div()
            .relative()
            .flex_none()
            .mt(px(ICONS.0))
            .child(ghost)
            .child(cover)
    }

    /// "Disconnect (phone)?" as a card in the place of the row and the part. "Stay connected"
    /// is the filled answer and has the keyboard.
    pub(super) fn material_leaving(
        &self,
        theme: &Theme,
        phone: &str,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let (title, means) = before_disconnecting(phone);
        let stay = small(on(
            theme.frame,
            theme,
            primary_button(theme, "Stay connected"),
        ))
        .flex_grow(1.3)
        .track_focus(&self.stays)
        .on_click(cx.listener(|this, _, _, cx| this.leave(false, cx)));
        // Not the same button as the one beside the phone's name, though it says the same.
        let leave = Type::LabelLarge
            .on(control("disconnect for good", "Disconnect"))
            .flex_grow(1.)
            .h(px(BUTTON))
            .px(px(12.))
            .flex()
            .items_center()
            .justify_center()
            .rounded_full()
            .whitespace_nowrap()
            .border_1()
            .border_color(theme.off)
            .text_color(theme.danger)
            .hover(|leave| leave.bg(theme.danger_hover))
            .active(|leave| leave.bg(theme.danger_pressed))
            .focus_visible(|leave| leave.shadow(ring(theme.accent, theme.frame)))
            .on_click(cx.listener(|this, _, _, cx| this.disconnect(cx)))
            .child("Disconnect");
        div()
            .id("leaving")
            .role(Role::AlertDialog)
            .aria_label(title.clone())
            .flex_none()
            .mt(px(10.))
            .p(px(12.))
            .rounded(px(16.))
            .bg(theme.frame)
            .child(Type::LabelLarge.of(title))
            .child(second(theme).mt(px(2.)).child(means))
            // One goes under the other where there isn't room for both.
            .child(
                div()
                    .mt(px(10.))
                    .flex()
                    .flex_wrap()
                    .gap(px(8.))
                    .child(stay)
                    .child(leave),
            )
    }

    /// The top of a page inside the panel: the way back, if there's one, and what the page is
    /// called.
    pub(super) fn page_top(title: &'static str, back: Option<Stateful<Div>>) -> Div {
        div()
            .flex_none()
            .min_h(px(BUTTON))
            .flex()
            .items_center()
            .gap(px(2.))
            .when(back.is_some(), |top| top.ml(px(-6.)))
            .children(back.map(|back| back.size(px(BUTTON))))
            .child(Type::LabelLarge.of(title).flex_1().min_w_0().truncate())
    }

    /// Settings inside the panel, or the page of permissions they lead to: the way back and
    /// what the page is called, and its lines for the place that scrolls. The first line of
    /// Settings is where "Open SyncBridge" lives: the window, for someone who wants more room.
    pub(super) fn material_settings(
        &mut self,
        theme: &'static Theme,
        has_phone: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> (Div, &'static str, Vec<AnyElement>, Option<usize>) {
        let settings = self.settings.clone();
        let page = settings.update(cx, |settings, cx| settings.in_panel(theme, window, cx));
        let to = if page.is_inside {
            "Back to Settings"
        } else {
            "Back"
        };
        let back =
            icon_button(theme, "back", to).on_click(cx.listener(|this, _, _, cx| this.back(cx)));
        let top = Self::page_top(page.title, Some(back));
        let (mut lines, mut focused) = (page.lines, page.focused);
        if !page.is_inside {
            // On what the panel was showing: the chosen part, or without a phone the code.
            let screen = has_phone.then(|| self.part.screen());
            let open = small(on(theme.raised, theme, button(theme, "Open")))
                .id("open syncbridge")
                .aria_label("Open SyncBridge")
                .gap(px(6.))
                .on_click(cx.listener(move |this, _, _, cx| this.go_to(screen, cx)));
            // The word is in front of what's added to it here, so the icon goes after.
            let open = open.children(OPEN_ICON.map(|name| {
                icon(name, role(theme_roles(theme).on_secondary_container)).size(px(18.))
            }));
            let line = div()
                .flex_none()
                .min_h(px(40.))
                .py(px(2.))
                .flex()
                .items_center()
                .gap(px(10.))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(Type::BodyMedium.of("Open SyncBridge"))
                        .child(second(theme).child("In a window, with more room")),
                )
                .child(open);
            lines.insert(0, line.into_any_element());
            focused = focused.map(|line| line + 1);
        }
        (top, page.title, lines, focused)
    }

    /// What the panel shows while SyncBridge never ran here: its first start is in the window,
    /// which has room for every permission with its sentence and its drawing. So here are the
    /// two devices, what to do first, and the one button that opens the window. Once "Done"
    /// was pressed there, the panel goes on with the code. Nothing here allows anything.
    pub(super) fn set_up(&self, theme: &Theme, cx: &mut Context<Self>) -> Stateful<Div> {
        let (title, means) = super::set_up_says();
        // The window opens on its first start, which is in the place of the code.
        let open = small(on(
            theme.raised,
            theme,
            primary_button(theme, "Open SyncBridge"),
        ))
        .id("open to set up")
        .on_click(cx.listener(|this, _, _, cx| this.go_to(None, cx)));
        div()
            .id("set up first")
            .role(Role::Group)
            .aria_label(format!("{title}. {means}"))
            .flex_none()
            .flex()
            .flex_col()
            .items_center()
            .text_center()
            .child(div().py(px(6.)).child(small_devices(theme, None, true)))
            .child(Type::TitleMedium.of(title).mt(px(8.)).max_w_full())
            .child(
                Type::BodyMedium
                    .of(means)
                    .mt(px(2.))
                    .max_w_full()
                    .text_color(theme.muted),
            )
            .child(div().mt(px(12.)).child(open))
    }

    /// What this computer doesn't allow yet, for someone who had SyncBridge before there was
    /// a first start: under the phone if there's one, with how many are allowed. There's room
    /// for one sentence at a time, so one line is open: the next to do, or the one that was
    /// clicked. Nothing on it asks by itself, and "Done" is there from the first moment. The
    /// whole first start, where SyncBridge never ran, is in the window only: see `set_up`.
    pub(super) fn material_first(
        &mut self,
        theme: &'static Theme,
        roles: &'static Roles,
        phone: Option<&Phone>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let app = self.app.clone();
        let look = {
            let app = app.read(cx);
            FirstLook {
                is_compact: true,
                only: app.first_only(),
                pressed: app.first_asked().to_vec(),
                uses_network: app.uses_network(),
                opened: self.opened_line,
                // Starting with the computer is on the whole first start, in the window.
                starts: None,
            }
        };
        // A line that's clicked opens here. Everything else is the app's to do.
        let panel = cx.weak_entity();
        let pressed: OnPressed = Rc::new(move |pressed, _, cx| match pressed {
            Pressed::Open(line) => {
                let _ = panel.update(cx, |panel, cx| {
                    panel.opened_line = Some(line);
                    cx.notify();
                });
            }
            pressed => app.update(cx, |app, cx| app.first_pressed(pressed, cx)),
        });
        let about = match phone {
            Some(_) => self.files.read(cx).phone_in_text(),
            None => YOUR_PHONE.to_owned(),
        };
        let rows = first_rows(theme, roles, &self.known, &about, look, pressed, window, cx);
        let focused = rows
            .iter()
            .position(|(_, focus)| focus.contains_focused(window, cx));
        let rows: Vec<AnyElement> = rows.into_iter().map(|(row, _)| row).collect();

        let title = "Permissions";
        let lines = first_lines(self.known.read(cx), &about, true);
        let (allowed, all) = allowed_of(&lines);
        let line = div()
            .flex_none()
            .mt(px(8.))
            .h(px(TITLE.1))
            .pl(px(4.))
            .flex()
            .items_center()
            .gap(px(4.))
            .child(
                Type::LabelLarge
                    .of(title)
                    .flex_1()
                    .min_w_0()
                    .text_color(theme.accent),
            )
            .child(second(theme).child(format!("{allowed} of {all} allowed")));
        let head = phone.map(|phone| self.material_head(theme, roles, phone, window, cx));
        let top = div().flex_none().children(head).child(line);
        // The filled button is the next line's.
        let done = small(on(theme.raised, theme, button(theme, "Done")))
            .min_w(px(80.))
            .on_click(cx.listener(|this, _, _, cx| this.done_with_permissions(cx)));
        let under = div()
            .flex_none()
            .mt(px(8.))
            .flex()
            .items_center()
            .gap(px(8.))
            .child(
                second(theme)
                    .flex_1()
                    .min_w_0()
                    .child("You’ll find this in Settings"),
            )
            .child(done);
        let lines = self.region("first", rows, focused, (0., PAGE_MOST), window, cx);
        div()
            .id("first permissions")
            .role(Role::Dialog)
            .aria_label(title)
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .child(top)
            .child(lines)
            .child(under)
    }

    /// The bottom row: "Settings" and "Quit", two equal buttons. They move when the pane
    /// under the row of icons changes its height, so for half a second after that they take
    /// no press: a click that was on its way can't land on "Quit".
    pub(super) fn material_foot(&self, theme: &Theme, cx: &mut Context<Self>) -> Div {
        let quiet = |id: &'static str, icon_name: Option<&'static str>, words: &'static str| {
            Type::LabelLarge
                .on(control(id, words))
                .flex_1()
                .h(px(BUTTON))
                .px(px(12.))
                .flex()
                .items_center()
                .justify_center()
                .gap(px(6.))
                .rounded_full()
                .whitespace_nowrap()
                .bg(theme.grey)
                .text_color(theme.text)
                .hover(|button| button.bg(theme.grey.blend(theme.text.opacity(HOVERED))))
                .active(|button| button.bg(theme.grey.blend(theme.text.opacity(PRESSED))))
                .focus_visible(|button| button.shadow(ring(theme.accent, theme.raised)))
                .children(icon_name.map(|name| icon(name, theme.text)))
                .child(words)
        };
        let settings = quiet("settings", Some("settings"), "Settings").on_click(cx.listener(
            |this, _, _, cx| {
                if this.foot_takes_presses() {
                    this.open_settings(cx);
                }
            },
        ));
        // Choosing it is no accident, so that quits right away, as from the menu.
        let quit = quiet("quit", QUIT_ICON, "Quit").on_click(cx.listener(|this, _, _, cx| {
            if this.foot_takes_presses() {
                cx.quit();
            }
        }));
        div()
            .flex_none()
            .mt(px(FOOT.0))
            .flex()
            // In a window of its own that's too narrow for both, one goes under the other.
            .when(self.is_own_window(), |foot| foot.flex_wrap())
            .gap(px(8.))
            .child(settings)
            .child(quit)
    }
}

/// The roles of the set of colours this theme is drawn in. Only Material's panel asks.
fn theme_roles(theme: &Theme) -> &'static Roles {
    theme.material.unwrap_or(&crate::material::SETS[1][0])
}

/// Whether the panel goes to a new height at once: when it's the first time this page was
/// measured, which is no change that anyone saw, and under "Reduce motion".
pub(super) fn jumps(is_first: bool) -> bool {
    is_first || motion_is_reduced()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pane_is_as_tall_as_what_it_holds_and_stops_at_240() {
        // Nothing yet: all four are as tall, so the bottom row doesn't move between them.
        for part in Part::ALL {
            assert_eq!(pane_tall(part, 0), 132., "{part:?}");
        }
        // Files always has the row to send with: 44, and each file 44 with 4 above it.
        assert_eq!(pane_tall(Part::Files, 1), 44. + 48.);
        assert_eq!(pane_tall(Part::Files, 3), 44. + 3. * 48.);
        // Three things copied, or three notifications: 44 each, 4 apart.
        assert_eq!(pane_tall(Part::Clipboard, 3), 3. * 44. + 2. * 4.);
        assert_eq!(pane_tall(Part::Alerts, 1), 44.);
        // More than fit: it stops there, and scrolls inside.
        assert_eq!(pane_tall(Part::Files, 6), 240.);
        assert_eq!(pane_tall(Part::Alerts, 40), 240.);
        // Remote is its line and this computer's screen, however many rows that is.
        assert_eq!(pane_tall(Part::Remote, 7), 132.);
    }

    #[test]
    fn the_panel_with_a_phone_is_the_phone_the_row_the_pane_and_the_bottom() {
        // The phone 40, the row of icons 10 under it and 40, the pane's first line 6 under
        // that and 32, the pane 4 under that, and the bottom row 10 under the pane and 32.
        assert_eq!(with_phone(0.), 40. + 50. + 38. + 4. + 42.);
        // With nothing in the part: 306 inside, where the panel was 474 whatever it held.
        assert_eq!(with_phone(pane_tall(Part::Files, 0)), 306.);
        assert_eq!(with_phone(pane_tall(Part::Files, 3)), 174. + 188.);
        // The tallest it gets without a question.
        assert_eq!(with_phone(PANE_MOST), 414.);
    }
}
