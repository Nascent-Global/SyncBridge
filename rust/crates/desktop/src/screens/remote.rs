//! The phone as this computer's trackpad and slide clicker: the switch that allows it, what macOS
//! says about that, and a small drawing of this computer's screen. The pointer in it goes where the
//! phone moves the real one, so it's plain that it works and that it's happening.
//!
//! How the phone gets control is in `files/remote.rs`, because everything shares the one link.

use std::time::Duration;

use gpui::{
    App, Context, Div, Entity, FocusHandle, Stateful, Task, Window, div, prelude::*, px, relative,
};

use super::permissions::{Does, Row, Says, TRUST, about_control, does_button};
use super::{FilesScreen, Screen, Whereabouts, pane_header};
use crate::permissions::{Known, State};
use crate::remote::{self, Asks};
use crate::theme::{self, Theme};
use crate::ui::{
    RowKind, Type, bare_line, compact_line, fit, focus_of, icon, in_groups, laptop_showing, line,
    list, on, primary_button, stands, switch_in, switch_out_of_reach,
};

/// How often the drawing catches up with the pointer.
const FOLLOW_EVERY: Duration = Duration::from_millis(33);
const MIDDLE: (f32, f32) = (0.5, 0.5);

pub struct RemoteScreen {
    files: Entity<FilesScreen>,
    known: Entity<Known>,
    /// Where the pointer is on its screen, from 0 to 1 each way.
    pointer: (f32, f32),
    /// The phone has the spot around the pointer on.
    has_spot: bool,
    /// Only while the phone is in control.
    following: Option<Task<()>>,
}

/// The line under the switch: how macOS stands to it. Without a yes here there's nothing to say
/// about that yet.
fn permission(
    is_on: bool,
    is_allowed: Option<bool>,
    has_asked: bool,
) -> Option<(Says, Option<Does>)> {
    let state = match is_allowed.filter(|_| is_on)? {
        true => State::Granted,
        false => State::NotGranted,
    };
    Some(about_control(state, has_asked))
}

/// What the line says while the phone moves the pointer. With the spot on, it says so.
fn in_use(has_spot: bool) -> &'static str {
    if has_spot {
        "In use, with the pointer spot"
    } else {
        "In use"
    }
}

/// The switch for it, with what it means. It's the same one here and in Settings. `is_short`
/// leaves the sentence out, for the short lines of Material's panel under the icon. It shows what
/// someone chose, also while macOS doesn't go along with it yet: `permission_line` says that.
pub fn control_line(
    theme: &Theme,
    files: &Entity<FilesScreen>,
    can_flip: bool,
    is_short: bool,
    window: &mut Window,
    cx: &mut App,
) -> Row {
    let focus = focus_of("let the phone control", window, cx);
    let phone = files.read(cx).phone_name();
    let title = control_title(&phone);
    if !remote::WORKS_HERE {
        let row = fit(line(theme, title, Some(remote::NOT_HERE.into()))).track_focus(&focus);
        return (row.into_any_element(), focus);
    }
    let means = format!(
        "It can move the pointer, click, scroll, type and press the arrow keys. Only {phone}, and only \
         while it’s connected"
    );
    let row = if is_short {
        fit(compact_line(title))
    } else {
        fit(line(theme, title, Some(means.into())))
    };
    let row = control_switch(theme, row, files, can_flip, &focus, window, cx);
    (row.into_any_element(), focus)
}

/// What the switch is called, wherever it is.
pub fn control_title(phone: &str) -> String {
    format!("Let {phone} control this computer")
}

/// The switch itself, on a row that already has its words: in the big window with what it means
/// under them, in the panel under the icon on one line. This is the only place that flips it.
/// `can_flip` is false while the phone is away: it then shows how it stands, and can't be pressed.
pub fn control_switch(
    theme: &Theme,
    row: Div,
    files: &Entity<FilesScreen>,
    can_flip: bool,
    focus: &FocusHandle,
    window: &Window,
    cx: &App,
) -> Stateful<Div> {
    let read = files.read(cx);
    let (title, is_on) = (control_title(&read.phone_name()), read.lets_phone_control());
    if !can_flip {
        return switch_out_of_reach(theme, row, title, is_on);
    }
    let files = files.clone();
    let set = move |on: &bool, _: &mut Window, cx: &mut App| {
        files.update(cx, |files, cx| files.let_phone_control(*on, cx));
    };
    switch_in(theme, row, title, is_on, focus, window, set)
}

/// What Windows has in place of a permission, and what it keeps out of reach whatever anyone
/// allows.
const NOTHING_TO_ALLOW: &str = "Windows has nothing to allow for this";
const OUT_OF_REACH: &str =
    "It can’t reach a window that runs as administrator, or the sign-in screen.";

/// How macOS stands to it, as the icon and the words of that line.
fn macos_stands(says: Says) -> (&'static str, &'static str) {
    match says {
        Says::Allowed => ("check", "Allowed"),
        _ => ("close", "Not allowed on this Mac yet"),
    }
}

/// What Linux has in place of a permission: nothing where the desktop asks nobody, and the
/// desktop's own question where it has one.
const NOTHING_TO_ALLOW_HERE: &str = "Nothing to allow on this desktop";
const DESKTOP_ASKS: &str = "Your desktop asks you the first time";

/// The icon and the words for how the system stands to it, and what's under them. `is_windows`
/// tells the two systems apart that ask nobody.
fn standing(
    says: Says,
    asks: Asks,
    is_windows: bool,
) -> (&'static str, &'static str, Option<&'static str>) {
    match (says, asks) {
        (Says::Allowed, Asks::Nobody) if is_windows => {
            ("check", NOTHING_TO_ALLOW, Some(OUT_OF_REACH))
        }
        (Says::Allowed, Asks::Nobody) => ("check", NOTHING_TO_ALLOW_HERE, None),
        (Says::Allowed, Asks::Desktop) => ("check", DESKTOP_ASKS, None),
        _ => {
            let (icon, words) = macos_stands(says);
            (icon, words, (says != Says::Allowed).then_some(TRUST))
        }
    }
}

/// How the system stands to it, under the switch, with the button that asks or opens its page.
/// It's the same line here and in Settings.
pub fn permission_line(
    theme: &Theme,
    files: &Entity<FilesScreen>,
    known: &Entity<Known>,
    window: &mut Window,
    cx: &mut App,
) -> Option<(Says, Row)> {
    let focus = focus_of("macos and the remote", window, cx);
    let files = files.read(cx);
    let (says, does) = permission(
        files.lets_phone_control(),
        files.is_control_allowed(),
        known.read(cx).has_asked_for_control(),
    )?;
    let (icon_name, words, why) = standing(says, remote::asks(), cfg!(windows));
    // The words of this line are a state, so the icon belongs in front of them.
    let line = fit(bare_line(theme))
        .track_focus(&focus)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .line_height(px(16.))
                .child(stands(theme, Some(icon_name), words))
                .children(why.map(|why| div().mt(px(2.)).text_color(theme.muted).child(why))),
        )
        .when(files.is_controlled(), |line| {
            line.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .text_color(theme.accent)
                    .child(icon("trackpad", theme.accent).size(px(16.)))
                    .child(in_use(files.shows_spot())),
            )
        })
        .children(does.map(|does| does_button(theme, does, "the remote", theme.pane, known, "")));
    Some((says, (line.into_any_element(), focus)))
}

impl RemoteScreen {
    pub fn new(files: Entity<FilesScreen>, known: Entity<Known>, cx: &mut Context<Self>) -> Self {
        cx.observe(&files, |this, _, cx| this.follow(cx)).detach();
        cx.observe(&known, |_, _, cx| cx.notify()).detach();
        Self {
            files,
            known,
            pointer: MIDDLE,
            has_spot: false,
            following: None,
        }
    }

    /// Keeps up with the pointer for as long as the phone moves it.
    fn follow(&mut self, cx: &mut Context<Self>) {
        cx.notify();
        if !self.files.read(cx).is_controlled() {
            self.following = None;
            self.pointer = MIDDLE;
            self.has_spot = false;
        } else if self.following.is_none() {
            self.following = Some(cx.spawn(async move |this, cx| {
                loop {
                    let looked = this.update(cx, |this, cx| {
                        let files = this.files.read(cx);
                        let pointer = files.pointer().unwrap_or(MIDDLE);
                        let has_spot = files.shows_spot();
                        if (pointer, has_spot) != (this.pointer, this.has_spot) {
                            (this.pointer, this.has_spot) = (pointer, has_spot);
                            cx.notify();
                        }
                    });
                    if looked.is_err() {
                        return;
                    }
                    cx.background_executor().timer(FOLLOW_EVERY).await;
                }
            }));
        }
    }

    /// This computer's screen, with the pointer in it.
    fn drawing(&self, theme: &Theme, is_used: bool, is_faint: bool) -> impl IntoElement + use<> {
        let spot = is_used && self.has_spot;
        div()
            .flex_1()
            .min_h(px(200.))
            .flex()
            .items_center()
            .justify_center()
            .when(is_faint, |drawing| drawing.opacity(0.4))
            .child(screen_with_pointer(
                theme,
                if theme.is_material() { 380. } else { 280. },
                POINTER,
                self.pointer,
                is_used,
                spot,
            ))
    }
}

/// How big the pointer is in the drawing on this screen, and the ring around it when the phone
/// has the spot on: 40 across and 3 thick, as the one around the real pointer.
const POINTER: f32 = 26.;
const SPOT: (f32, f32) = (40., 3.);

/// This computer's screen, `width` wide, with a pointer of `pointer` across where the real one
/// is, from 0 to 1 each way. Lit while the phone is in control (`is_used`), and with the ring
/// around the pointer while it has the spot on. It's the same drawing here and in the panel
/// under the icon, where it's smaller, and the ring with it.
pub fn screen_with_pointer(
    theme: &Theme,
    width: f32,
    pointer: f32,
    at: (f32, f32),
    is_used: bool,
    has_spot: bool,
) -> Div {
    let color = if is_used {
        theme.accent
    } else {
        theme.frame_text
    };
    let (across, thick) = ring_for(pointer);
    let color = if theme.is_material() && !is_used {
        theme.muted
    } else {
        color
    };
    let arrow = icon("trackpad", color)
        .size(px(pointer))
        .absolute()
        .left(relative(at.0))
        .top(relative(at.1))
        .ml(px(-pointer / 2.))
        .mt(px(-pointer / 2.));
    let spot = has_spot.then(|| {
        div()
            .absolute()
            .left(relative(at.0))
            .top(relative(at.1))
            .ml(px(-across / 2.))
            .mt(px(-across / 2.))
            .size(px(across))
            .rounded_full()
            .border(px(thick))
            .border_color(theme.accent)
    });
    let shows = div().size_full().children(spot).child(arrow);
    if theme.is_material() {
        // Flat: the screen with a thick edge, and the base under it.
        let by = width / 380.;
        let screen = div()
            .relative()
            .w(px(320. * by))
            .h(px(200. * by))
            .rounded(px(20. * by))
            .border(px((6. * by).max(2.)))
            .border_color(theme.grey)
            .bg(theme.frame)
            .child(shows);
        let base = div()
            .mt(px(4. * by))
            .w(px(width))
            .h(px((14. * by).max(4.)))
            .rounded_full()
            .bg(theme.grey);
        return div()
            .flex()
            .flex_col()
            .items_center()
            .child(screen)
            .child(base);
    }
    laptop_showing(theme, width, is_used, Some(shows))
}

/// How far across the ring is around a pointer this big, and how thick: in step with the
/// pointer, and never thinner than 2, or it couldn't be seen.
fn ring_for(pointer: f32) -> (f32, f32) {
    let by = pointer / POINTER;
    (SPOT.0 * by, (SPOT.1 * by).max(2.))
}

impl Render for RemoteScreen {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = theme::of(window);
        let files = self.files.read(cx);
        let phone = files.phone_name();
        let is_away = files.whereabouts() == Whereabouts::Away;
        let is_used = files.is_controlled();
        let works = remote::WORKS_HERE;
        let (switch, _) = control_line(theme, &self.files, !is_away, false, window, cx);

        let permission = permission_line(theme, &self.files, &self.known, window, cx);
        let permission = permission.map(|(_, (line, _))| line);

        if theme.is_material() {
            // The switch and how it stands are one group. While the phone is in control, the
            // way to stop it is in that group too, where the eye already is.
            let mut lines = Vec::new();
            if is_away && works {
                let away = fit(Type::BodyLarge.of(format!("{phone} is away"))).pb(px(12.));
                lines.push((away.into_any_element(), RowKind::Loose));
            }
            lines.push((switch, RowKind::Row));
            lines.extend(permission.map(|line| (line, RowKind::Row)));
            if is_used {
                let stop = on(theme.frame, theme, primary_button(theme, "Stop the remote"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.files.update(cx, |files, cx| files.stop_remote(cx));
                    }));
                let row = fit(line(theme, "Or press Esc twice", None)).child(stop);
                lines.push((row.into_any_element(), RowKind::Row));
            }
            let drawing = self.drawing(theme, is_used, is_away || !works);
            return div()
                .size_full()
                .flex()
                .flex_col()
                .child(pane_header(theme, Screen::Remote.title()))
                .child(
                    list("remote")
                        .children(in_groups(theme, lines))
                        .child(drawing),
                );
        }
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(pane_header(theme, Screen::Remote.title()))
            .child(
                list("remote")
                    .when(is_away && works, |list| {
                        list.child(
                            fit(div())
                                .py(px(12.))
                                .border_b_1()
                                .border_color(theme.line)
                                .line_height(px(16.))
                                .child(format!("{phone} is away")),
                        )
                    })
                    .child(switch)
                    .children(permission)
                    .child(self.drawing(theme, is_used, is_away || !works)),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::permissions::Permission;

    #[test]
    fn the_ring_is_in_step_with_the_pointer() {
        // On the Remote screen: 40 across and 3 thick.
        assert_eq!(ring_for(POINTER), SPOT);
        // In the panel the pointer is 20 across, and the ring is still plain to see.
        let (across, thick) = ring_for(20.);
        assert!((across - 30.77).abs() < 0.01 && (thick - 2.31).abs() < 0.01);
        assert_eq!(ring_for(10.).1, 2.);
    }

    #[test]
    fn windows_says_what_it_keeps_out_of_reach() {
        // Nothing was allowed, because nothing has to be.
        let (icon, words, under) = standing(Says::Allowed, Asks::Nobody, true);
        assert_eq!((icon, words), ("check", NOTHING_TO_ALLOW));
        assert!(under.is_some_and(|under| under.contains("administrator")));
        let on_a_mac = |says| standing(says, Asks::System, false);
        assert_eq!(on_a_mac(Says::Allowed), ("check", "Allowed", None));
        assert_eq!(on_a_mac(Says::NotYet).2, Some(TRUST));
    }

    #[test]
    fn linux_says_who_asks() {
        // X11, Sway and Hyprland ask nobody. GNOME and KDE ask the person themselves.
        let on_linux = |asks| standing(Says::Allowed, asks, false);
        assert_eq!(
            on_linux(Asks::Nobody),
            ("check", NOTHING_TO_ALLOW_HERE, None)
        );
        assert_eq!(on_linux(Asks::Desktop), ("check", DESKTOP_ASKS, None));
    }

    #[test]
    fn says_how_macos_stands_once_someone_said_yes_here() {
        // Off, or macOS hasn't answered yet.
        assert_eq!(permission(false, Some(true), false), None);
        assert_eq!(permission(true, None, false), None);
        assert_eq!(
            permission(true, Some(true), true),
            Some((Says::Allowed, None))
        );
        assert_eq!(
            permission(true, Some(false), false),
            Some((Says::NotYet, Some(Does::Continue)))
        );
        let page = Does::OpenSettings(Permission::Accessibility);
        assert_eq!(
            permission(true, Some(false), true),
            Some((Says::NotYet, Some(page)))
        );
    }

    #[test]
    fn says_when_the_spot_is_on() {
        assert_eq!(in_use(false), "In use");
        assert_eq!(in_use(true), "In use, with the pointer spot");
    }
}
