//! The first start, as round 17 drew it (`design/desktop/round17.py`, sections 9 and 10): one
//! page with everything this computer has to allow, before the code to scan. On the left the
//! one drawing of the page: the phone and this computer, and between them the thing the next
//! line is about. On the right the lines (`permissions::first_rows`), and "Done" under them,
//! which is there from the first moment.
//!
//! Nothing on the page asks by itself. SyncBridge doesn't touch the network before "Continue" on
//! the local network's line or "Done" (`SyncBridge::start_connecting`), because the system asks
//! about the local network the moment an app first uses it. "Start with this Mac" is a switch
//! that's on, and only applied with "Done" (`SyncBridge::welcomed`).
//!
//! The panel under the icon shows the same page, smaller (`small/panel/material.rs`), with the
//! same drawing in a strip.

use std::f32::consts::PI;

use gpui::{Context, Div, Hsla, Rgba, Role, Window, div, prelude::*, px, svg};

use super::permissions::{FirstLook, Stood, allowed_of, first_lines, first_rows, next_line};
use crate::app::{SyncBridge, YOUR_PHONE};
use crate::material::Roles;
use crate::permissions::Permission;
use crate::sidebar::header;
use crate::theme::{Theme, role};
use crate::ui::{
    Shape, Type, between, button, flat_handset, flat_laptop, icon, on, primary_button, room, shaped,
};

/// A window narrower than this has no room for the drawing beside the lines: it makes way,
/// the title goes on top, and the lines scroll under it.
const NARROW: f32 = 640.;

/// What the one drawing of the page shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scene {
    /// A paper leaves the phone and lands on this computer's screen.
    Network,
    /// A notification leaves the phone and settles in the corner of this computer's screen.
    Alerts,
    /// A finger moves on the phone, and the pointer on this computer moves the same way.
    Remote,
    /// A paper on this computer, the Share menu with SyncBridge's line, and the paper is on
    /// the phone.
    ShareMenu,
    /// The screen lights, and SyncBridge's mark is in its corner with no window.
    Start,
    /// Everything is allowed: the phone and this computer, lit.
    Done,
}

/// The drawing for the line that's next. With none left to ask about it's the two devices,
/// and where the system has nothing to allow, what the one switch on the page is for.
pub fn scene_for(next: Option<Permission>, has_lines: bool) -> Scene {
    match next {
        Some(Permission::LocalNetwork) => Scene::Network,
        Some(Permission::Accessibility) => Scene::Remote,
        Some(Permission::ShareMenu) => Scene::ShareMenu,
        Some(Permission::Notifications | Permission::Banners | Permission::OpenAtLogin) => {
            Scene::Alerts
        }
        None if has_lines => Scene::Done,
        None => Scene::Start,
    }
}

/// How big the drawing is: its stage across and down, the phone's height and the computer's
/// width.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SceneSize {
    pub width: f32,
    pub height: f32,
    pub phone: f32,
    pub computer: f32,
}

impl SceneSize {
    /// In the window, inside its shape.
    pub const WINDOW: Self = Self {
        width: 152.,
        height: 72.,
        phone: 52.,
        computer: 80.,
    };
    /// In the strip on top of the panel.
    pub const PANEL: Self = Self {
        width: 170.,
        height: 52.,
        phone: 44.,
        computer: 64.,
    };
}

/// A paper small enough to cross the stage.
fn small_paper(theme: &Theme, ink: Hsla) -> Div {
    let line = |width: f32| {
        div()
            .w(px(width))
            .h(px(2.))
            .rounded_full()
            .bg(ink.opacity(0.45))
    };
    div()
        .flex_none()
        .w(px(20.))
        .h(px(26.))
        .px(px(4.))
        .pb(px(5.))
        .flex()
        .flex_col()
        .justify_end()
        .gap(px(3.))
        .rounded(px(4.))
        .border_1()
        .border_color(ink)
        .bg(theme.pane)
        .child(line(10.))
        .child(line(7.))
}

/// The phone and this computer, and the one thing the line is about, as far along as `played`
/// says, from 0 to 1. At rest it's the last frame.
pub fn scene(theme: &Theme, roles: &Roles, kind: Scene, played: f32, stage: SceneSize) -> Div {
    let played = played.clamp(0., 1.);
    let (wide, tall) = (stage.width, stage.height);
    let (phone_wide, computer_tall) = (stage.phone * 44. / 84., stage.computer * 80. / 120.);
    let (phone_top, computer_top) = ((tall - stage.phone) / 2., (tall - computer_tall) / 2.);
    let computer_left = wide - stage.computer;
    let go = |from: f32, to: f32| between(from, to, played);
    let at = |x: f32, y: f32, what: Div| div().absolute().left(px(x)).top(px(y)).child(what);
    let body = role(roles.on_primary_container);
    let (lit, on_lit) = (theme.accent, theme.on_accent);
    let phone = |x: f32| at(x, phone_top, flat_handset(stage.phone, body, lit));
    let computer = |sign| {
        at(
            computer_left,
            computer_top,
            flat_laptop(stage.computer, body, lit, sign),
        )
    };
    let box_of = div().relative().flex_none().w(px(wide)).h(px(tall));
    match kind {
        Scene::Network => {
            // It rises a little on its way over.
            let x = go(
                phone_wide / 2. - 10.,
                computer_left + stage.computer / 2. - 10.,
            );
            let y = go(phone_top + 12., computer_top + 6.) - (PI * played).sin() * 14.;
            box_of
                .child(phone(0.))
                .child(computer(None))
                .child(at(x, y, small_paper(theme, body)))
        }
        Scene::Alerts => {
            let ink = role(roles.on_tertiary_container);
            let chip = div()
                .flex_none()
                .h(px(18.))
                .pl(px(4.))
                .pr(px(7.))
                .flex()
                .items_center()
                .gap(px(4.))
                .rounded_full()
                .bg(role(roles.tertiary_container))
                .child(icon("notifications", ink).size(px(12.)))
                .child(
                    div()
                        .w(px(14.))
                        .h(px(3.))
                        .rounded_full()
                        .bg(ink.opacity(0.5)),
                );
            let x = go(phone_wide - 8., computer_left + stage.computer * 0.82 - 44.);
            let y = go(phone_top + 2., computer_top + computer_tall * 0.16);
            box_of
                .child(phone(0.))
                .child(computer(None))
                .child(at(x, y, chip))
        }
        Scene::Remote => {
            let finger = div()
                .size(px(12.))
                .rounded_full()
                .border_2()
                .border_color(on_lit);
            let finger_at = (
                go(6., phone_wide - 18.),
                go(phone_top + stage.phone - 24., phone_top + 12.),
            );
            let pointer_at = (
                go(
                    computer_left + stage.computer * 0.26,
                    computer_left + stage.computer * 0.62,
                ),
                go(
                    computer_top + computer_tall * 0.42,
                    computer_top + computer_tall * 0.18,
                ),
            );
            let pointer = div().child(icon("trackpad", on_lit).size(px(15.)));
            box_of
                .child(phone(0.))
                .child(computer(None))
                .child(at(finger_at.0, finger_at.1, finger))
                .child(at(pointer_at.0, pointer_at.1, pointer))
        }
        Scene::ShareMenu => {
            // The menu comes up in the first half, and then the paper goes to the phone.
            let opened = (played * 2.).min(1.);
            let moved = ((played - 0.5) * 2.).clamp(0., 1.);
            let line = |is_ours: bool| {
                let bar = div().flex_1().h(px(3.)).rounded_full();
                let row = div()
                    .h(px(11.))
                    .px(px(4.))
                    .flex()
                    .items_center()
                    .gap(px(3.))
                    .rounded(px(3.));
                if is_ours {
                    let mark = svg()
                        .path("windows/mark.svg")
                        .size(px(9.))
                        .flex_none()
                        .text_color(on_lit);
                    row.bg(lit).child(mark).child(bar.bg(on_lit))
                } else {
                    row.child(bar.bg(theme.off.opacity(0.6)))
                }
            };
            let menu = div()
                .w(px(52.))
                .p(px(4.))
                .flex()
                .flex_col()
                .gap(px(2.))
                .rounded(px(7.))
                .border_1()
                .border_color(theme.line)
                .bg(theme.pane)
                .opacity(opened)
                .child(line(false))
                .child(line(true))
                .child(line(false));
            let phone_left = wide - phone_wide;
            let paper_at = (
                between(8., phone_left + phone_wide / 2. - 10., moved),
                between((tall - 26.) / 2., phone_top + 13., moved),
            );
            box_of
                .child(phone(phone_left))
                .child(at(between(38., 14., moved), (tall - 46.) / 2., menu))
                .child(at(paper_at.0, paper_at.1, small_paper(theme, body)))
        }
        Scene::Start => {
            // Dark, and then lit, with the mark in the corner of its screen once it is.
            let across = stage.computer.max(104.).min(wide);
            let by = across / 120.;
            let (x, y) = ((wide - across) / 2., (tall - across * 80. / 120.) / 2.);
            let dark = Rgba::from(theme.off);
            let over = Rgba {
                a: played,
                ..Rgba::from(lit)
            };
            let screen: Hsla = dark.blend(over).into();
            let mark = svg()
                .path("windows/mark.svg")
                .size(px(12.))
                .flex_none()
                .text_color(on_lit);
            let shows = ((played - 0.6) / 0.4).clamp(0., 1.);
            box_of
                .child(at(x, y, flat_laptop(across, body, screen, None)))
                .child(at(
                    x + 98. * by - 15.,
                    y + 10. * by + 3.,
                    div().opacity(shows).child(mark),
                ))
        }
        Scene::Done => box_of.child(phone(0.)).child(computer(Some(on_lit))),
    }
}

impl SyncBridge {
    /// The lines of the first start with what the page needs to know about them: which
    /// drawing goes with them, how far it has played and how clear it is, and whether
    /// everything is allowed, which makes "Done" the one filled button.
    pub fn first_now(
        &mut self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> (Scene, f32, f32, bool) {
        let uses_network = self.uses_network();
        let lines = first_lines(self.known().read(cx), YOUR_PHONE, uses_network);
        let next = next_line(&lines);
        let (allowed, all) = allowed_of(&lines);
        let kind = scene_for(next, all > 0);
        let (played, clear) = self.first_scene(next, window);
        (kind, played, clear, all_allowed(allowed, all, &lines))
    }

    /// The first start in the window: every line, before the code to scan.
    pub fn first_page(
        &mut self,
        theme: &'static Theme,
        roles: &'static Roles,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let (kind, played, clear, is_done) = self.first_now(window, cx);
        let look = FirstLook {
            is_compact: false,
            only_missing: false,
            uses_network: self.uses_network(),
            opened: None,
            starts: Some(self.first_starts()),
        };
        let pressed = Self::on_first_pressed(cx);
        let known = self.known();
        let lines = first_rows(theme, roles, &known, YOUR_PHONE, look, pressed, window, cx);
        let lines = lines.into_iter().map(|(line, _)| line);

        let title = Type::HeadlineSmall.of(first_title());
        let means = Type::BodyMedium
            .of("Everything is on from the start. You can go on without any of these.")
            .mt(px(6.))
            .text_color(theme.muted);
        // The filled button is the next line's. Once everything is allowed, it's this one.
        let done = if is_done {
            primary_button(theme, "Done")
        } else {
            button(theme, "Done")
        };
        let done = on(theme.pane, theme, done)
            .min_w(px(96.))
            .on_click(cx.listener(|this, _, _, cx| this.welcomed(cx)));
        let under = div()
            .flex_none()
            .mt(px(14.))
            .pl(px(16.))
            .flex()
            .items_center()
            .gap(px(12.))
            .child(
                Type::BodyMedium
                    .of("You’ll find this in Settings")
                    .flex_1()
                    .min_w_0()
                    .text_color(theme.muted),
            )
            .child(done);
        // In a narrow window the lines take what's left under the title and scroll, and
        // "Done" stays in sight at the bottom.
        let list = |lines: Div| {
            div().flex_1().min_h_0().child(
                div()
                    .id("first start")
                    .size_full()
                    .overflow_y_scroll()
                    .flex()
                    .flex_col()
                    .child(lines.flex_none()),
            )
        };
        // It's set into the window like every other screen, 8 from its edges.
        let page = div()
            .id("the first start")
            .role(Role::Group)
            .aria_label(first_title())
            .absolute()
            .inset(px(8.))
            .rounded(px(24.))
            .overflow_hidden()
            .bg(theme.pane)
            // Nothing behind it can be pressed.
            .occlude()
            .px(px(24.))
            .pb(px(24.))
            .flex()
            .flex_col()
            .child(header());
        if room(window).width / px(1.) < NARROW {
            // The drawing makes way, and each button goes under its sentence by itself.
            let lines = div().child(title).child(means.mb(px(14.))).children(lines);
            return div()
                .absolute()
                .inset_0()
                .child(page.child(list(lines)).child(under));
        }
        let drawing = shaped(Shape::Cookie12, 212., role(roles.primary_container))
            .child(scene(theme, roles, kind, played, SceneSize::WINDOW).opacity(clear));
        let left = div()
            .flex_none()
            .w(px(212.))
            .flex()
            .flex_col()
            .justify_center()
            .child(drawing)
            .child(title.mt(px(20.)))
            .child(means);
        // The lines and "Done" are in the middle together. Where the window is too low for
        // them, the lines give way and scroll, and "Done" stays in sight.
        let right = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .justify_center()
            .child(
                div()
                    .id("first start")
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .overflow_y_scroll()
                    .child(div().flex_none().children(lines)),
            )
            .child(under);
        let both = div()
            .flex_1()
            .min_h_0()
            .flex()
            .gap(px(28.))
            .child(left)
            .child(right);
        div().absolute().inset_0().child(page.child(both))
    }
}

/// What the first start is called.
pub fn first_title() -> &'static str {
    if cfg!(target_os = "macos") {
        "Let SyncBridge work on this Mac"
    } else {
        "Let SyncBridge work on this computer"
    }
}

/// Whether everything the system has to allow is allowed. Where it has nothing to allow,
/// there's nothing left to do either.
fn all_allowed(allowed: usize, all: usize, lines: &[super::permissions::FirstLine]) -> bool {
    allowed == all && lines.iter().all(|line| line.stood == Stood::Allowed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_drawing_is_about_the_line_that_is_next() {
        assert_eq!(
            scene_for(Some(Permission::LocalNetwork), true),
            Scene::Network
        );
        assert_eq!(
            scene_for(Some(Permission::Notifications), true),
            Scene::Alerts
        );
        assert_eq!(
            scene_for(Some(Permission::Accessibility), true),
            Scene::Remote
        );
        assert_eq!(
            scene_for(Some(Permission::ShareMenu), true),
            Scene::ShareMenu
        );
        // Nothing is left to ask about: the two devices, lit.
        assert_eq!(scene_for(None, true), Scene::Done);
        // The system has nothing to allow, so the page is the switch alone, and the drawing
        // shows what that's for.
        assert_eq!(scene_for(None, false), Scene::Start);
    }

    #[test]
    fn the_page_is_called_after_the_computer_it_is_on() {
        let title = first_title();
        assert!(title.starts_with("Let SyncBridge work on this "));
        assert_eq!(title.ends_with("Mac"), cfg!(target_os = "macos"));
    }
}
