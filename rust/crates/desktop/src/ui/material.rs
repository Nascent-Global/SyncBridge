//! What only the Material look has: its type scale, its shapes, its flat drawings of the two
//! devices, its lines that fill, and its groups of rows. The pictures are `design/m3.py` and
//! `design/desktop/round15.py`, which have every size.
//!
//! The parts that both looks have (buttons, switches, lines) stay where they are in `ui/`, and
//! ask `Theme::is_material` which way to draw themselves.

use std::cell::RefCell;
use std::collections::HashMap;
use std::f32::consts::TAU;
use std::sync::LazyLock;
use std::time::{Duration, Instant};

use gpui::{
    AnyElement, Div, FontWeight, Hsla, PathBuilder, Pixels, Point, Rgba, SharedString, Window,
    canvas, div, point, prelude::*, px, svg,
};

use super::motion::motion_is_reduced;
use crate::material::Roles;
use crate::theme::{Theme, role};

/// Material's type scale, in the system's font. Four of them carry almost everything.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Type {
    /// The number to compare when a phone is connected.
    Display,
    HeadlineLarge,
    HeadlineSmall,
    /// A screen's title.
    TitleLarge,
    TitleMedium,
    BodyLarge,
    BodyMedium,
    /// What a button says, and a group's name.
    LabelLarge,
    LabelMedium,
}

impl Type {
    /// How big it is, how tall its line, and whether it's of medium weight.
    pub const fn sizes(self) -> (f32, f32, bool) {
        match self {
            Type::Display => (57., 64., false),
            Type::HeadlineLarge => (32., 40., false),
            Type::HeadlineSmall => (24., 32., false),
            Type::TitleLarge => (22., 28., false),
            Type::TitleMedium => (16., 24., true),
            Type::BodyLarge => (16., 24., false),
            Type::BodyMedium => (14., 20., false),
            Type::LabelLarge => (14., 20., true),
            Type::LabelMedium => (12., 16., true),
        }
    }

    /// Gives something this size, line and weight.
    pub fn on<E: Styled>(self, element: E) -> E {
        let (size, line, is_medium) = self.sizes();
        let weight = if is_medium {
            FontWeight::MEDIUM
        } else {
            FontWeight::NORMAL
        };
        element
            .text_size(px(size))
            .line_height(px(line))
            .font_weight(weight)
    }

    /// Words in this size.
    pub fn of(self, words: impl Into<SharedString>) -> Div {
        self.on(div()).child(words.into())
    }
}

/// Material's shapes, which stand behind a drawing or a letter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Circle,
    /// A square with soft corners.
    Square,
    /// A square whose sides bulge a little: for the kind of a file.
    Cookie4,
    /// Scalloped, with so many lobes.
    Cookie6,
    Cookie9,
    Cookie12,
}

impl Shape {
    /// How far its edge is from its middle in this direction, where 1 is half its size. The
    /// angle is counted from the top, in radians. It's the formula the pictures are made with.
    pub fn radius(self, angle: f32) -> f32 {
        let scalloped = |lobes: f32, depth: f32| 1. - depth * (1. - (lobes * angle).cos()) / 2.;
        match self {
            Shape::Circle => 1.,
            Shape::Square => rounded_square(angle, 0.6),
            Shape::Cookie4 => 1. - 0.15 * (1. + (4. * angle).cos()) / 2.,
            Shape::Cookie6 => scalloped(6., 0.13),
            Shape::Cookie9 => scalloped(9., 0.09),
            Shape::Cookie12 => scalloped(12., 0.075),
        }
    }
}

/// The edge of a square that's 2 across with corners of this radius, seen from its middle.
fn rounded_square(angle: f32, corner: f32) -> f32 {
    let (x, y) = (angle.sin().abs(), angle.cos().abs());
    // Where the ray meets a straight side.
    let straight = 1. / x.max(y);
    let inner = 1. - corner;
    if x * straight <= inner || y * straight <= inner {
        return straight;
    }
    // Otherwise it meets the quarter circle in the corner, whose middle is at (inner, inner).
    let along = (x + y) * inner;
    let apart = 2. * inner * inner - corner * corner;
    along + (along * along - apart).max(0.).sqrt()
}

/// How many points an outline is made of. More than anyone can see at these sizes.
const STEPS: usize = 180;

/// The outline of a shape on its way from one to another, as points around the middle, where 1
/// is half the size. At 0 it's `from`, and at 1 it's `to`.
pub fn outline(from: Shape, to: Shape, progress: f32) -> Vec<(f32, f32)> {
    let progress = progress.clamp(0., 1.);
    let step = |step: usize| {
        let angle = TAU * step as f32 / STEPS as f32;
        let radius = from.radius(angle) * (1. - progress) + to.radius(angle) * progress;
        (radius * angle.sin(), -radius * angle.cos())
    };
    (0..STEPS).map(step).collect()
}

/// The outlines of the shapes at rest, which never change.
static AT_REST: LazyLock<[Vec<(f32, f32)>; 6]> = LazyLock::new(|| {
    use Shape::*;
    [Circle, Square, Cookie4, Cookie6, Cookie9, Cookie12].map(|shape| outline(shape, shape, 0.))
});

fn at_rest(shape: Shape) -> &'static [(f32, f32)] {
    &AT_REST[shape as usize]
}

/// Something of this size with a shape behind what's put in its middle.
pub fn shaped(shape: Shape, size: f32, color: Hsla) -> Div {
    behind(at_rest(shape).to_vec(), size, color)
}

/// The same while one shape turns into another, and one colour into the other. `progress` goes
/// from 0, all `from`, to 1.
pub fn turning(from: (Shape, Hsla), to: (Shape, Hsla), progress: f32, size: f32) -> Div {
    let progress = progress.clamp(0., 1.);
    if progress == 0. {
        return shaped(from.0, size, from.1);
    }
    if progress == 1. {
        return shaped(to.0, size, to.1);
    }
    let over = Rgba {
        a: progress,
        ..Rgba::from(to.1)
    };
    let color = Rgba::from(from.1).blend(over);
    behind(outline(from.0, to.0, progress), size, color.into())
}

fn behind(outline: Vec<(f32, f32)>, size: f32, color: Hsla) -> Div {
    let drawn = canvas(
        |_, _, _| {},
        move |area, _, window, _| {
            let middle = area.center();
            let half = area.size.width / 2.;
            let points: Vec<Point<Pixels>> = outline
                .iter()
                .map(|(x, y)| middle + point(half * *x, half * *y))
                .collect();
            let mut path = PathBuilder::fill();
            path.add_polygon(&points, true);
            if let Ok(path) = path.build() {
                window.paint_path(path, color);
            }
        },
    )
    .absolute()
    .size_full();
    div()
        .relative()
        .flex_none()
        .size(px(size))
        .flex()
        .items_center()
        .justify_center()
        .child(drawn)
}

/// How long a shape takes to turn round once while something is looked for.
const ROUND_ONCE: f32 = 4.;

/// How far a shape has turned by now, in radians. It stands still under "Reduce motion".
fn turned_by(seconds: f32, is_still: bool) -> f32 {
    if is_still {
        0.
    } else {
        TAU * (seconds / ROUND_ONCE).fract()
    }
}

/// A shape that turns round for as long as it's drawn: the sign that something is being looked
/// for. Whoever draws it only does so while that's true, so nothing moves at rest.
pub fn spinning(shape: Shape, size: f32, color: Hsla, window: &Window) -> Div {
    let is_still = motion_is_reduced();
    if !is_still {
        window.request_animation_frame();
    }
    let by = turned_by(BEGAN.elapsed().as_secs_f32(), is_still);
    let (sin, cos) = by.sin_cos();
    let turned = at_rest(shape)
        .iter()
        .map(|(x, y)| (x * cos - y * sin, x * sin + y * cos));
    behind(turned.collect(), size, color)
}

/// The phone, flat: its body, its screen and the bar at the top of it. Here the screen is the
/// live colour, and away it's a quiet one.
pub fn flat_handset(height: f32, body: Hsla, screen: Hsla) -> Div {
    let by = height / 88.;
    div()
        .relative()
        .flex_none()
        .w(px(44. * by))
        .h(px(84. * by))
        .rounded(px(12. * by))
        .bg(body)
        .child(
            div()
                .absolute()
                .left(px(4. * by))
                .top(px(4. * by))
                .w(px(36. * by))
                .h(px(76. * by))
                .rounded(px(8. * by))
                .bg(screen),
        )
        .child(
            div()
                .absolute()
                .left(px(17. * by))
                .top(px(7. * by))
                .w(px(10. * by))
                .h(px(3. * by))
                .rounded_full()
                .bg(body),
        )
}

/// The computer, flat: its lid with the screen in it, and its base. `sign` is the colour of
/// SyncBridge's mark on a screen that's lit.
pub fn flat_laptop(width: f32, body: Hsla, screen: Hsla, sign: Option<Hsla>) -> Div {
    let by = width / 120.;
    let mark = sign.map(|sign| {
        svg()
            .path("windows/mark.svg")
            .size(px(26. * by))
            .flex_none()
            .text_color(sign)
    });
    div()
        .relative()
        .flex_none()
        .w(px(120. * by))
        .h(px(80. * by))
        .child(
            div()
                .absolute()
                .left(px(16. * by))
                .top_0()
                .w(px(88. * by))
                .h(px(60. * by))
                .p(px(6. * by))
                .rounded(px(10. * by))
                .bg(body)
                .child(
                    div()
                        .size_full()
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(5. * by))
                        .bg(screen)
                        .children(mark),
                ),
        )
        .child(
            div()
                .absolute()
                .left(px(2. * by))
                .top(px(62. * by))
                .w(px(116. * by))
                .h(px(12. * by))
                .rounded_full()
                .bg(body),
        )
}

/// The same two devices small, for the panel under the icon: nothing here yet, in the app's
/// own drawings. `between` is the one thing that would pass between them. Not lit, there's
/// nothing between them: the part is switched off.
pub fn small_devices(theme: &Theme, between: Option<Div>, is_lit: bool) -> Div {
    let Some(roles) = theme.material else {
        return div();
    };
    let (body, screen, sign) = if is_lit {
        let body = role(roles.on_primary_container);
        (body, theme.accent, Some(theme.on_accent))
    } else {
        (theme.muted, theme.line, None)
    };
    let between = between.unwrap_or_else(|| div().flex_none().w(px(30.)));
    div()
        .flex_none()
        .px(px(26.))
        .py(px(14.))
        .flex()
        .items_center()
        .gap(px(12.))
        .rounded_full()
        .bg(theme.frame)
        .child(flat_handset(44., body, screen))
        .child(between)
        .child(flat_laptop(70., body, screen, sign))
}

/// What stands between the two small devices: something copied, as a note with two lines.
pub fn small_note(roles: &Roles) -> Div {
    let ink = role(roles.on_tertiary_container).opacity(0.5);
    let line = |width: f32| div().w(px(width)).h(px(3.)).rounded_full().bg(ink);
    div()
        .flex_none()
        .w(px(34.))
        .h(px(26.))
        .px(px(7.))
        .flex()
        .flex_col()
        .justify_center()
        .gap(px(4.))
        .rounded(px(7.))
        .bg(role(roles.tertiary_container))
        .child(line(20.))
        .child(line(12.))
}

/// The same for a notification: the bell, and a line of what it says.
pub fn small_alert(roles: &Roles) -> Div {
    let ink = role(roles.on_tertiary_container);
    div()
        .flex_none()
        .h(px(24.))
        .pl(px(6.))
        .pr(px(9.))
        .flex()
        .items_center()
        .gap(px(5.))
        .rounded_full()
        .bg(role(roles.tertiary_container))
        .child(super::icon("notifications", ink).size(px(14.)))
        .child(
            div()
                .w(px(18.))
                .h(px(3.))
                .rounded_full()
                .bg(ink.opacity(0.5)),
        )
}

/// Nothing here yet: an empty shelf with one bookend, in its scalloped shape, `size` across.
/// It's the phone's drawing of an empty Files screen (`design/m3.py`, `shelf`).
pub fn empty_shelf(theme: &Theme, size: f32) -> Div {
    let by = size / 208.;
    let at = |x: f32, y: f32, width: f32, height: f32| {
        div()
            .absolute()
            .left(px(x * by))
            .top(px(y * by))
            .w(px(width * by))
            .h(px(height * by))
            .rounded_full()
    };
    let board = |y: f32| {
        [
            at(38., y, 132., 9.).bg(theme.off),
            at(53., y + 9., 6., 18.).bg(theme.line),
            at(149., y + 9., 6., 18.).bg(theme.line),
        ]
    };
    let stage = div()
        .relative()
        .flex_none()
        .size(px(size))
        .children(board(72.))
        .children(board(122.))
        // The bookend: its upright, and its foot along the board.
        .child(at(62., 91., 8., 30.).bg(theme.accent))
        .child(at(58., 117., 30., 5.).bg(theme.accent));
    shaped(Shape::Cookie12, size, theme.frame).child(stage)
}

/// The two devices side by side on a long round ground, with something on its way between
/// them: what Material's empty screens show. `phone_first` puts the phone at the left, for
/// what comes from the phone. `is_lit` is false while nothing passes between them.
pub fn two_devices(theme: &Theme, between: Div, phone_first: bool, is_lit: bool) -> Div {
    let Some(roles) = theme.material else {
        return div();
    };
    let body = role(roles.on_primary_container);
    let (screen, sign) = if is_lit {
        (theme.accent, Some(theme.on_accent))
    } else {
        (theme.line, None)
    };
    let phone = flat_handset(76., body, screen);
    let computer = flat_laptop(110., body, screen, sign);
    let ground = div()
        .flex_none()
        .w(px(340.))
        .h(px(160.))
        .flex()
        .items_center()
        .justify_center()
        .gap(px(12.))
        .rounded_full()
        .bg(theme.frame);
    if phone_first {
        ground.child(phone).child(between).child(computer)
    } else {
        ground.child(computer).child(between).child(phone)
    }
}

/// What a line in a list is, for the containers that Material puts rows in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowKind {
    /// The name of a group, above its rows.
    Label,
    /// A row of a group. Rows that follow each other are one group.
    Row,
    /// Something by itself, like a button under everything.
    Loose,
}

/// Whether a line is the first and the last row of its group: a group has big corners outside
/// and small ones between its rows. `None` for what isn't a row.
pub fn ends_of_groups(kinds: &[RowKind]) -> Vec<Option<(bool, bool)>> {
    let is_row = |place: Option<&RowKind>| place == Some(&RowKind::Row);
    let all = kinds.iter().enumerate();
    all.map(|(place, kind)| {
        let before = place.checked_sub(1).and_then(|before| kinds.get(before));
        let after = kinds.get(place + 1);
        (*kind == RowKind::Row).then(|| (!is_row(before), !is_row(after)))
    })
    .collect()
}

/// The corners of a group outside, and between its rows, and the room between two rows.
const GROUP: (f32, f32) = (20., 4.);
const BETWEEN_ROWS: f32 = 2.;
/// A list doesn't get wider than this, as in `ui::line`.
const WIDEST: f32 = 640.;

/// Puts the rows of a list into Material's groups: each run of rows is one container, on the
/// colour of the window's frame. Every line stays a line of its own, so the list still knows
/// which of them the keyboard is in. In Classic the lines are left as they are.
pub fn in_groups(theme: &Theme, lines: Vec<(AnyElement, RowKind)>) -> Vec<AnyElement> {
    if !theme.is_material() {
        return lines.into_iter().map(|(line, _)| line).collect();
    }
    let kinds: Vec<RowKind> = lines.iter().map(|(_, kind)| *kind).collect();
    let ends = ends_of_groups(&kinds);
    let lines = lines.into_iter().zip(ends);
    lines
        .map(|((line, _), ends)| {
            let Some((is_first, is_last)) = ends else {
                return line;
            };
            let corner = |is_end: bool| px(if is_end { GROUP.0 } else { GROUP.1 });
            div()
                .flex_none()
                .w_full()
                .max_w(px(WIDEST))
                .when(!is_first, |row| row.mt(px(BETWEEN_ROWS)))
                .px(px(16.))
                .rounded_t(corner(is_first))
                .rounded_b(corner(is_last))
                .bg(theme.frame)
                .child(line)
                .into_any_element()
        })
        .collect()
}

/// The wavy line of something that's on its way: so high, with waves this long and this far
/// from its middle, drawn so thick.
const WAVE: (f32, f32, f32, f32) = (12., 24., 3., 4.);
/// How far the waves travel in a second.
const WAVE_SPEED: f32 = 36.;
/// The room between the wave and the rest of the line.
const WAVE_GAP: f32 = 6.;

/// The points of the wave, from the left to where the file is, in a line this wide. `phase` is
/// how far the waves have travelled. Each point is across and down from the top left corner.
pub fn wave_points(width: f32, done: f32, phase: f32) -> Vec<(f32, f32)> {
    let (tall, long, reach, _) = WAVE;
    let end = (width * done.clamp(0., 1.)).max(0.);
    let steps = (end / 2.).ceil() as usize;
    (0..=steps)
        .map(|step| {
            let x = (step as f32 * 2.).min(end);
            let y = tall / 2. + reach * (TAU * (x - phase) / long).sin();
            (x, y)
        })
        .collect()
}

/// When the app started, which is what the waves count from.
static BEGAN: LazyLock<Instant> = LazyLock::new(Instant::now);

/// A line that fills, wavy as far as the file has come, and straight for the rest. The waves
/// travel while it's drawn, which is only while a file moves. Under "Reduce motion" they stand.
pub fn wavy_line(color: Hsla, track: Hsla, done: f32, window: &Window) -> Div {
    let (tall, long, _, thick) = WAVE;
    let phase = if motion_is_reduced() {
        0.
    } else {
        window.request_animation_frame();
        (BEGAN.elapsed().as_secs_f32() * WAVE_SPEED) % long
    };
    let drawn = canvas(
        |_, _, _| {},
        move |area, _, window, _| {
            let width = area.size.width / px(1.);
            let at = |(x, y): (f32, f32)| area.origin + point(px(x), px(y));
            let wave = wave_points(width, done, phase);
            let mut path = PathBuilder::stroke(px(thick));
            for (place, spot) in wave.iter().enumerate() {
                if place == 0 {
                    path.move_to(at(*spot));
                } else {
                    path.line_to(at(*spot));
                }
            }
            if wave.len() > 1
                && let Ok(path) = path.build()
            {
                window.paint_path(path, color);
            }
            // The rest of the way, straight.
            let from = width * done.clamp(0., 1.) + WAVE_GAP;
            if from < width {
                let mut rest = PathBuilder::stroke(px(thick));
                rest.move_to(at((from, tall / 2.)));
                rest.line_to(at((width, tall / 2.)));
                if let Ok(rest) = rest.build() {
                    window.paint_path(rest, track);
                }
            }
        },
    )
    .size_full();
    div().w_full().h(px(tall)).child(drawn)
}

/// The thick line that fills: so high, with a dot at its end, where it will be full.
pub fn thick_line(color: Hsla, track: Hsla, behind: Hsla, done: f32) -> Div {
    div()
        .relative()
        .w_full()
        .h(px(8.))
        .rounded_full()
        .overflow_hidden()
        .bg(track)
        .child(
            div()
                .h_full()
                .w(gpui::relative(done.clamp(0., 1.)))
                .rounded_full()
                .bg(color)
                // What keeps the filled part apart from the rest.
                .border_r(px(4.))
                .border_color(behind),
        )
        .child(
            div()
                .absolute()
                .right(px(2.))
                .top(px(2.))
                .size(px(4.))
                .rounded_full()
                .bg(color),
        )
}

/// How long a switch's knob takes to slide over.
const SLIDE: Duration = Duration::from_millis(150);

thread_local! {
    /// How each switch last stood, by its name, and since when. A switch is drawn by a plain
    /// function, so this is where it finds out that it was flipped.
    static SWITCHES: RefCell<HashMap<SharedString, (bool, Instant)>> = RefCell::default();
}

/// How far a switch's knob is on its way to where it belongs now, from 0 to 1. A switch that's
/// drawn for the first time is there already: nothing moves at rest. Asks for another frame
/// while it slides. Under "Reduce motion" it jumps.
pub fn slide_of(name: &SharedString, is_on: bool, window: &Window) -> f32 {
    let since = SWITCHES.with_borrow_mut(|switches| {
        let now = Instant::now();
        match switches.get_mut(name) {
            Some((was_on, since)) => {
                if *was_on != is_on {
                    (*was_on, *since) = (is_on, now);
                }
                Some(*since)
            }
            None => {
                switches.insert(name.clone(), (is_on, now));
                None
            }
        }
    });
    let slid = since.map_or(1., |since| slid(since.elapsed()));
    if slid < 1. && !motion_is_reduced() {
        window.request_animation_frame();
        slid
    } else {
        1.
    }
}

/// How far the knob is after this long: fast at first, then slower, and there after `SLIDE`.
fn slid(after: Duration) -> f32 {
    let along = (after.as_secs_f32() / SLIDE.as_secs_f32()).clamp(0., 1.);
    1. - (1. - along) * (1. - along)
}

#[cfg(test)]
mod tests {
    use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};

    use super::*;

    fn close(one: f32, other: f32) -> bool {
        (one - other).abs() < 0.001
    }

    #[test]
    fn the_shapes_follow_the_formula_of_the_pictures() {
        // Scalloped: 1 at the tip of a lobe, and less by its depth between two.
        for (shape, lobes, depth) in [
            (Shape::Cookie6, 6., 0.13),
            (Shape::Cookie9, 9., 0.09),
            (Shape::Cookie12, 12., 0.075),
        ] {
            assert!(close(shape.radius(0.), 1.), "{shape:?}");
            assert!(close(shape.radius(PI / lobes), 1. - depth), "{shape:?}");
            assert!(close(shape.radius(TAU / lobes), 1.), "{shape:?}");
            // Halfway, by `r = 1 - depth * (1 - cos(lobes * a)) / 2`.
            let halfway = shape.radius(PI / lobes / 2.);
            assert!(close(halfway, 1. - depth / 2.), "{shape:?}");
        }
        // The soft square for a file's kind is narrowest at its four sides.
        assert!(close(Shape::Cookie4.radius(0.), 0.85));
        assert!(close(Shape::Cookie4.radius(FRAC_PI_4), 1.));
        assert!(close(Shape::Cookie4.radius(FRAC_PI_2), 0.85));
        assert!(close(Shape::Circle.radius(1.234), 1.));
    }

    #[test]
    fn the_square_has_straight_sides_and_round_corners() {
        // The middle of a side is half the size away.
        for side in [0., FRAC_PI_2, PI, 3. * FRAC_PI_2] {
            assert!(close(Shape::Square.radius(side), 1.));
        }
        // A corner of 30 in 100 is cut back from the square's own corner at 1.414.
        let corner = Shape::Square.radius(FRAC_PI_4);
        let expected = 0.4 * 2f32.sqrt() + 0.6;
        assert!(close(corner, expected), "{corner}");
        // Still on the straight side just before the corner starts.
        let before = (0.39f32).atan();
        assert!(close(Shape::Square.radius(before), 1. / before.cos()));
        // And the edge never jumps on the way round.
        let radii: Vec<f32> = (0..=720)
            .map(|step| Shape::Square.radius(TAU * step as f32 / 720.))
            .collect();
        assert!(
            radii
                .windows(2)
                .all(|pair| (pair[0] - pair[1]).abs() < 0.01)
        );
    }

    #[test]
    fn a_shape_turns_into_the_next_without_a_jump() {
        let (here, away) = (Shape::Cookie9, Shape::Square);
        let at = |progress| outline(here, away, progress);
        assert_eq!(at(0.), outline(here, here, 0.));
        assert_eq!(at(1.), outline(away, away, 0.));
        assert_eq!(at(0.).len(), STEPS);
        // Halfway every point is halfway between the two.
        let (from, half, to) = (at(0.), at(0.5), at(1.));
        for place in 0..STEPS {
            assert!(close(half[place].0, (from[place].0 + to[place].0) / 2.));
            assert!(close(half[place].1, (from[place].1 + to[place].1) / 2.));
        }
        // It starts at the top and goes round to the right.
        assert!(close(from[0].0, 0.) && close(from[0].1, -1.));
        assert!(from[STEPS / 4].0 > 0.9);
        // Past its ends it stays what it is.
        assert_eq!(at(-1.), at(0.));
        assert_eq!(at(2.), at(1.));
    }

    #[test]
    fn the_sign_of_looking_turns_and_stands_still_when_asked() {
        assert_eq!(turned_by(0., false), 0.);
        assert!(close(turned_by(ROUND_ONCE / 4., false), FRAC_PI_2));
        // Once round it's where it started, and goes on.
        assert!(close(turned_by(ROUND_ONCE, false), 0.));
        assert!(close(turned_by(ROUND_ONCE * 1.5, false), PI));
        // Under "Reduce motion" it never turns.
        for seconds in [0., 1., 2.5, 100.] {
            assert_eq!(turned_by(seconds, true), 0.);
        }
    }

    #[test]
    fn rows_that_follow_each_other_are_one_group() {
        use RowKind::{Label, Loose, Row};
        let ends = ends_of_groups(&[Label, Row, Row, Row, Label, Row, Loose, Row, Row]);
        assert_eq!(
            ends,
            [
                None,
                // Big corners at the top of the first and at the bottom of the last.
                Some((true, false)),
                Some((false, false)),
                Some((false, true)),
                None,
                // A row by itself is a whole group.
                Some((true, true)),
                None,
                Some((true, false)),
                Some((false, true)),
            ]
        );
        assert_eq!(ends_of_groups(&[]), []);
        assert_eq!(ends_of_groups(&[Row]), [Some((true, true))]);
    }

    #[test]
    fn the_wave_ends_where_the_file_is() {
        let (tall, long, reach, _) = WAVE;
        // Nothing has moved yet: one point at the start, which draws nothing.
        assert_eq!(wave_points(300., 0., 0.), [(0., tall / 2.)]);
        let wave = wave_points(300., 0.63, 0.);
        let last = wave.last().unwrap();
        assert!(close(last.0, 189.));
        // It never leaves its line, and it goes up and down by its reach.
        let highest = wave.iter().map(|spot| spot.1).fold(f32::MAX, f32::min);
        let lowest = wave.iter().map(|spot| spot.1).fold(f32::MIN, f32::max);
        assert!(close(highest, tall / 2. - reach) && close(lowest, tall / 2. + reach));
        assert!(wave.iter().all(|spot| (0. ..=tall).contains(&spot.1)));
        // It goes on from left to right without a gap.
        assert!(wave.windows(2).all(|pair| pair[1].0 > pair[0].0));
        assert!(wave.windows(2).all(|pair| pair[1].0 - pair[0].0 <= 2.));
        // A whole wave further on it looks the same: the waves travel, and nothing else does.
        let moved = wave_points(300., 0.63, long);
        assert!(
            wave.iter()
                .zip(&moved)
                .all(|(one, other)| close(one.1, other.1))
        );
        assert!(!close(wave_points(300., 0.63, long / 4.)[3].1, wave[3].1));
        // More than all of it is all of it.
        assert!(close(wave_points(300., 2., 0.).last().unwrap().0, 300.));
    }

    #[test]
    fn a_knob_slides_once_and_then_rests() {
        let millis = Duration::from_millis;
        assert_eq!(slid(millis(0)), 0.);
        assert!(slid(millis(75)) > 0.5 && slid(millis(75)) < 1.);
        assert_eq!(slid(SLIDE), 1.);
        assert_eq!(slid(millis(5000)), 1.);
        // It never goes back on its way.
        let steps: Vec<f32> = (0..=15).map(|step| slid(millis(step * 10))).collect();
        assert!(steps.windows(2).all(|pair| pair[1] >= pair[0]));
    }

    #[test]
    fn the_type_scale_is_materials() {
        assert_eq!(Type::Display.sizes(), (57., 64., false));
        assert_eq!(Type::HeadlineLarge.sizes(), (32., 40., false));
        assert_eq!(Type::HeadlineSmall.sizes(), (24., 32., false));
        assert_eq!(Type::TitleLarge.sizes(), (22., 28., false));
        assert_eq!(Type::TitleMedium.sizes(), (16., 24., true));
        assert_eq!(Type::BodyLarge.sizes(), (16., 24., false));
        assert_eq!(Type::BodyMedium.sizes(), (14., 20., false));
        assert_eq!(Type::LabelLarge.sizes(), (14., 20., true));
        assert_eq!(Type::LabelMedium.sizes(), (12., 16., true));
    }
}
