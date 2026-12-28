//! Every colour in the app, once for a light computer and once for a dark one. They're the table in
//! `DESIGN.md` 5.2, where the dark one is set B. The app follows the
//! computer's look by itself, so whatever is drawn asks for the theme of its own window: see `of`.
//!
//! There are two looks. Classic is the one above. Material is Material Design 3 in one of four
//! sets of colours (`material.rs`), and it fills the same `Theme` from that set's roles, so every
//! screen is in the chosen colours without knowing which look it's in. What a screen draws
//! differently in Material, it asks `Theme::is_material` for.
//!
//! Classic is switched off for now (`CLASSIC_IS_OFFERED`): every computer is drawn in Material,
//! and Settings only has Material's colours to choose from. Classic's code stays as it is.
//!
//! The QR code is the one thing that isn't here (`ui/qr.rs`): it's dark on white in every look,
//! because some phones can't read it the other way around.

use std::sync::LazyLock;
use std::sync::atomic::{AtomicU8, Ordering};

use gpui::{App, Hsla, Rgba, Window, WindowAppearance, rgb, rgba};

use crate::material::{self, Roles};
use crate::settings::Settings;

pub const EXPANDED: f32 = 244.;

/// How strongly something is tinted with the colour of its own words: the name of a side of the
/// Files screen, or a link under the pointer.
pub const TINT: f32 = 0.1;
/// The same while it's pressed.
pub const TINT_PRESSED: f32 = 0.16;
/// How clear the smaller words on the violet half are.
pub const SOFT: f32 = 0.85;
/// How clear the dashed frame to drop files in is, in Material, in the colour of its card's
/// words. The pictures have 0.55, which three of the light sets and one dark one don't show
/// clearly enough against the card.
pub const DROP_EDGE: f32 = 0.65;
/// How much of what's behind it the grey cover hides, which is over the parts of the panel
/// under the icon while the phone is away.
pub const COVER: f32 = 0.78;

pub struct Theme {
    pub frame: Hsla,
    pub frame_text: Hsla,
    /// The selected row in the sidebar, and what can be pressed there.
    pub selected: Hsla,
    pub selected_pressed: Hsla,
    pub hover: Hsla,
    pub text: Hsla,
    pub muted: Hsla,
    pub pane: Hsla,
    /// What comes in front of the rest: the bubble, and a question over the window.
    pub raised: Hsla,
    pub line: Hsla,

    /// Buttons, and the line that something fills up.
    pub control: Hsla,
    pub track: Hsla,
    pub control_pressed: Hsla,
    /// The words of a button that can't be used.
    pub disabled: Hsla,
    /// The round button on a card, which lets the card's colour through.
    pub round: Hsla,
    pub round_hover: Hsla,
    pub off: Hsla,
    pub off_hover: Hsla,
    pub on_hover: Hsla,
    /// What moves in a switch, while it's off and while it's on.
    pub knob: Hsla,
    pub knob_on: Hsla,

    /// Violet in front of something: icons, links, an on switch, how far a file is, and the ring
    /// that shows where the keyboard is.
    pub accent: Hsla,
    /// Violet behind something: the main button, and Send's half of the Files screen.
    pub fill: Hsla,
    pub fill_hover: Hsla,
    pub fill_pressed: Hsla,
    /// Words and icons on `fill`.
    pub on_accent: Hsla,
    /// The lighter stripe along the edge of the violet half.
    pub stripe: Hsla,
    /// Over the violet half: the place to drop files, and that place while files are held over it.
    pub drop_here: Hsla,
    pub drop_here_lit: Hsla,
    /// Over everything while files are held over the window.
    pub drop_anywhere: Hsla,

    /// A file in a list on the violet half, and over that the part of it that's done.
    pub sent: Hsla,
    pub sent_done: Hsla,
    /// The same on the other half.
    pub row_hover: Hsla,
    pub row_done: Hsla,

    /// The papers and the button on the violet half. That half looks the same in both looks.
    pub sheet: Hsla,
    pub sheet_behind: Hsla,
    pub on_sheet: Hsla,

    pub device: Hsla,
    /// The slot, the light in it, and the paper that comes out of it.
    pub ink: Hsla,
    pub slot_light: Hsla,
    pub paper: Hsla,
    /// Over everything, behind a question.
    pub shade: Hsla,
    /// Under a paper.
    pub paper_shade: Hsla,
    /// A card for something that came from the phone, and one for something from this computer.
    pub from_phone: Hsla,
    pub from_here: Hsla,
    /// A card that says nothing is sent right now.
    pub grey: Hsla,
    pub grey_text: Hsla,
    /// What went wrong, and what can't be taken back.
    pub danger: Hsla,
    /// The button for what can't be taken back: on a question, under the pointer, and pressed. In
    /// the dark it gets darker instead of lighter, or its red words couldn't be read.
    pub danger_raised: Hsla,
    pub danger_hover: Hsla,
    pub danger_pressed: Hsla,
    /// The spot around the pointer, which is over other apps and not over anything of this one:
    /// a violet ring between two white edges, the same in both looks.
    pub spot: Hsla,
    pub spot_edge: Hsla,

    /// In Material, the set of colours all of the above was taken from, for what has a role of
    /// its own there. Classic has none.
    pub material: Option<&'static Roles>,
}

impl Theme {
    /// Whether this is drawn in Material, for what looks different there.
    pub fn is_material(&self) -> bool {
        self.material.is_some()
    }
}

static LIGHT: LazyLock<Theme> = LazyLock::new(|| Theme {
    frame: rgb(0xDDD6F3).into(),
    frame_text: rgb(0x4B4468).into(),
    selected: rgba(0xFFFFFFB8).into(),
    selected_pressed: rgba(0xFFFFFF66).into(),
    hover: rgba(0xFFFFFF33).into(),
    text: rgb(0x0B0D10).into(),
    muted: rgb(0x565E6C).into(),
    pane: rgb(0xFFFFFF).into(),
    raised: rgb(0xFFFFFF).into(),
    line: rgb(0xE4E6EB).into(),
    control: rgb(0xECEEF2).into(),
    track: rgb(0xD3D8E0).into(),
    control_pressed: rgb(0xC3C9D3).into(),
    disabled: rgb(0x646C7A).into(),
    round: rgba(0xFFFFFFB3).into(),
    round_hover: rgb(0xFFFFFF).into(),
    off: rgb(0x6E7686).into(),
    off_hover: rgb(0x5F6676).into(),
    on_hover: rgb(0x5535C4).into(),
    knob: rgb(0xFFFFFF).into(),
    knob_on: rgb(0xFFFFFF).into(),
    accent: rgb(0x6242D6).into(),
    fill_hover: rgb(0x5535C4).into(),
    fill_pressed: rgb(0x4A2CB0).into(),
    stripe: rgba(0x6242D638).into(),
    drop_anywhere: rgba(0x6242D61F).into(),
    row_hover: rgb(0xF5F6F8).into(),
    row_done: rgba(0x6242D624).into(),
    ink: rgb(0x1D1833).into(),
    slot_light: rgb(0xB9A4FF).into(),
    paper: rgb(0xDDD6F3).into(),
    shade: rgba(0x1A103A59).into(),
    from_phone: rgb(0xF0ECFD).into(),
    from_here: rgb(0xDDD6F3).into(),
    grey: rgb(0xCBC6DA).into(),
    grey_text: rgb(0x2F2A45).into(),
    danger: rgb(0xB3261E).into(),
    danger_raised: rgb(0xECEEF2).into(),
    danger_hover: rgb(0xDDE1E7).into(),
    danger_pressed: rgb(0xD3D8E0).into(),
    on_accent: rgb(0xFFFFFF).into(),
    fill: rgb(0x6242D6).into(),
    drop_here: rgba(0xFFFFFF0F).into(),
    drop_here_lit: rgba(0xFFFFFF29).into(),
    sent: rgba(0xFFFFFF0F).into(),
    sent_done: rgba(0xFFFFFF1C).into(),
    sheet: rgb(0xFFFFFF).into(),
    sheet_behind: rgb(0xDDD6F3).into(),
    on_sheet: rgb(0x6242D6).into(),
    paper_shade: rgba(0x1D183338).into(),
    device: rgb(0x6242D6).into(),
    spot: rgb(0x6242D6).into(),
    spot_edge: rgb(0xFFFFFF).into(),
    material: None,
});

static DARK: LazyLock<Theme> = LazyLock::new(|| Theme {
    frame: rgb(0x3B3259).into(),
    frame_text: rgb(0xD5CDF0).into(),
    selected: rgba(0xFFFFFF1C).into(),
    selected_pressed: rgba(0xFFFFFF14).into(),
    hover: rgba(0xFFFFFF0F).into(),
    text: rgb(0xF4F6F8).into(),
    muted: rgb(0xCFC9E3).into(),
    pane: rgb(0x2E2748).into(),
    raised: rgb(0x483E69).into(),
    line: rgba(0xFFFFFF1F).into(),
    control: rgba(0xFFFFFF1C).into(),
    track: rgba(0xFFFFFF2E).into(),
    control_pressed: rgba(0xFFFFFF38).into(),
    disabled: rgba(0xF4F6F8A6).into(),
    round: rgba(0xFFFFFF1C).into(),
    round_hover: rgba(0xFFFFFF2E).into(),
    off: rgb(0x968EBA).into(),
    off_hover: rgb(0x8B83B0).into(),
    on_hover: rgb(0xDDD2FF).into(),
    knob: rgb(0xFFFFFF).into(),
    knob_on: rgb(0x2E2748).into(),
    accent: rgb(0xCBBBFF).into(),
    fill_hover: rgb(0x6F50DE).into(),
    fill_pressed: rgb(0x5535C4).into(),
    stripe: rgba(0x6242D652).into(),
    drop_anywhere: rgba(0x6242D647).into(),
    row_hover: rgba(0xFFFFFF0F).into(),
    row_done: rgba(0xCBBBFF24).into(),
    ink: rgb(0xDDD6F3).into(),
    slot_light: rgb(0x6242D6).into(),
    paper: rgb(0x483E69).into(),
    shade: rgba(0x0B0D1099).into(),
    from_phone: rgb(0x3B3259).into(),
    from_here: rgb(0x52438C).into(),
    grey: rgb(0x443F52).into(),
    grey_text: rgb(0xE4DEF5).into(),
    danger: rgb(0xFFB4AB).into(),
    danger_raised: rgba(0xFFFFFF12).into(),
    danger_hover: rgba(0xFFFFFF0F).into(),
    danger_pressed: rgba(0xFFFFFF08).into(),
    on_accent: rgb(0xFFFFFF).into(),
    fill: rgb(0x6242D6).into(),
    drop_here: rgba(0xFFFFFF0F).into(),
    drop_here_lit: rgba(0xFFFFFF29).into(),
    sent: rgba(0xFFFFFF0F).into(),
    sent_done: rgba(0xFFFFFF1C).into(),
    sheet: rgb(0xFFFFFF).into(),
    sheet_behind: rgb(0xDDD6F3).into(),
    on_sheet: rgb(0x6242D6).into(),
    paper_shade: rgba(0x1D183338).into(),
    device: rgb(0x6242D6).into(),
    spot: rgb(0x6242D6).into(),
    spot_edge: rgb(0xFFFFFF).into(),
    material: None,
});

/// Whether the classic look can be chosen. The owner switched it off for now: every computer is
/// drawn in Material whatever its file of choices says, and Settings has no "Theme", only
/// "Colour". What was chosen before stays in the file, so with `true` here it's back.
pub const CLASSIC_IS_OFFERED: bool = false;

/// The looks someone can choose between in Settings. With one there's nothing to choose.
pub fn looks_offered(classic_is_offered: bool) -> &'static [Look] {
    if classic_is_offered {
        &Look::ALL
    } else {
        &[Look::Material]
    }
}

/// The look a computer is drawn in when `kept` is what was chosen for it.
fn drawn(kept: Look, classic_is_offered: bool) -> Look {
    if classic_is_offered {
        kept
    } else {
        Look::Material
    }
}

/// Which of the two looks the app is drawn in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    Classic,
    Material,
}

impl Look {
    pub const ALL: [Self; 2] = [Self::Classic, Self::Material];

    /// What it's called in Settings.
    pub fn name(self) -> &'static str {
        match self {
            Self::Classic => "Classic",
            Self::Material => "Material",
        }
    }

    /// What it's called in the file of choices.
    pub fn word(self) -> &'static str {
        match self {
            Self::Classic => "classic",
            Self::Material => "material",
        }
    }

    pub fn from_word(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|look| look.word() == word)
    }
}

/// The set of colours Material is drawn in, in the order of `material::SETS`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Colour {
    Violet,
    SoftViolet,
    Indigo,
    Plum,
}

impl Colour {
    pub const ALL: [Self; 4] = [Self::Violet, Self::SoftViolet, Self::Indigo, Self::Plum];

    /// What it's called in Settings.
    pub fn name(self) -> &'static str {
        material::NAMES[self as usize]
    }

    /// What it's called in the file of choices.
    pub fn word(self) -> &'static str {
        match self {
            Self::Violet => "violet",
            Self::SoftViolet => "soft-violet",
            Self::Indigo => "indigo",
            Self::Plum => "plum",
        }
    }

    pub fn from_word(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|colour| colour.word() == word)
    }

    /// Its colours for a light computer, which is how its swatch shows it in both.
    pub fn roles(self) -> &'static Roles {
        &ROLES[self as usize][0]
    }
}

/// What a computer starts with when nobody chose yet. A new one starts in Material. One that had
/// SyncBridge before there was a choice, which shows in choices it kept or a phone it paired with,
/// stays as its owner knows it until they choose.
pub fn at_first(had_choices: bool, had_phone: bool) -> Look {
    if had_choices || had_phone {
        Look::Classic
    } else {
        Look::Material
    }
}

/// What's chosen, for every window at once. Windows are drawn from one thread, and each asks
/// again whenever it's drawn.
static LOOK: AtomicU8 = AtomicU8::new(Look::Classic as u8);
static COLOUR: AtomicU8 = AtomicU8::new(Colour::SoftViolet as u8);

/// The look and the colours that were chosen, as the file of choices has them. The look isn't
/// the one that's drawn while Classic isn't offered: see `chosen`.
fn kept() -> (Look, Colour) {
    let look = Look::ALL[usize::from(LOOK.load(Ordering::Relaxed)) % Look::ALL.len()];
    let colour = Colour::ALL[usize::from(COLOUR.load(Ordering::Relaxed)) % Colour::ALL.len()];
    (look, colour)
}

/// The look and the colours the app is in right now.
pub fn chosen() -> (Look, Colour) {
    let (look, colour) = kept();
    (drawn(look, CLASSIC_IS_OFFERED), colour)
}

fn set(look: Look, colour: Colour) {
    LOOK.store(look as u8, Ordering::Relaxed);
    COLOUR.store(colour as u8, Ordering::Relaxed);
}

/// Takes up what was chosen before, when the app starts and before anything is drawn. On a
/// computer where nobody chose, `at_first` decides, and that's written down at once: pairing a
/// phone a minute later mustn't make a new computer look like an old one. While Classic isn't
/// offered, nobody starts in it: Material is what's written down for a computer where nobody
/// chose. What someone did choose is left as it is.
pub fn start(had_phone: bool) {
    let had_choices = Settings::are_kept();
    let mut settings = Settings::load();
    let look = settings.look.unwrap_or_else(|| {
        let look = drawn(at_first(had_choices, had_phone), CLASSIC_IS_OFFERED);
        settings.look = Some(look);
        // If it can't be saved, the same is decided at the next start.
        let _ = settings.save();
        look
    });
    set(look, settings.colour);
}

/// Someone chose a look in Settings. Every open window is drawn again in it, and it's remembered.
pub fn choose_look(look: Look, cx: &mut App) {
    choose(look, kept().1, cx);
}

/// The same for the colours of Material. The look that was chosen before stays in the file, also
/// while it isn't the one that's drawn.
pub fn choose_colour(colour: Colour, cx: &mut App) {
    choose(kept().0, colour, cx);
}

fn choose(look: Look, colour: Colour, cx: &mut App) {
    if kept() == (look, colour) {
        return;
    }
    set(look, colour);
    let mut settings = Settings::load();
    (settings.look, settings.colour) = (Some(look), colour);
    // If it can't be saved, it's the old look again after the next start.
    let _ = settings.save();
    cx.refresh_windows();
}

/// The theme for the window that's being drawn. It's right again as soon as the computer changes
/// its look, because the window is drawn once more then (`ui::follow_window`), and as soon as
/// someone chooses another look or other colours, because `choose` has every window drawn again.
pub fn of(window: &Window) -> &'static Theme {
    let is_dark = match window.appearance() {
        WindowAppearance::Light | WindowAppearance::VibrantLight => false,
        WindowAppearance::Dark | WindowAppearance::VibrantDark => true,
    };
    match chosen() {
        (Look::Classic, _) if is_dark => &DARK,
        (Look::Classic, _) => &LIGHT,
        (Look::Material, colour) => &MATERIAL[colour as usize][usize::from(is_dark)],
    }
}

/// Material's sets of colours, where they stay for as long as the app runs.
static ROLES: [[Roles; 2]; 4] = material::SETS;

/// Each set as a theme: first for a light computer, then for a dark one.
static MATERIAL: LazyLock<[[Theme; 2]; 4]> = LazyLock::new(|| {
    std::array::from_fn(|set| std::array::from_fn(|dark| from_roles(&ROLES[set], dark == 1)))
});

/// How strongly Material lays the colour of what's on a control over that control while the
/// pointer is on it, and while it's pressed: its state layers, 8% and 10%.
pub const HOVERED: f32 = 0.08;
pub const PRESSED: f32 = 0.1;

/// How strongly a small thing to press is tinted with its own colour under the pointer, and
/// while it's pressed, in the look that's chosen.
pub fn tints() -> [f32; 2] {
    match chosen().0 {
        Look::Classic => [TINT, TINT_PRESSED],
        Look::Material => [HOVERED, PRESSED],
    }
}

/// One of Material's roles as a colour.
pub fn role(role: u32) -> Hsla {
    rgb(role).into()
}

/// One colour with some of another over it.
fn mix(under: u32, over: u32, share: f32) -> Hsla {
    let over = Rgba {
        a: share,
        ..rgb(over)
    };
    rgb(under).blend(over).into()
}

/// A theme in one of Material's sets of colours. Every colour is one of the set's roles, or one
/// role laid over another the way Material shows that something is under the pointer or pressed.
fn from_roles(set: &'static [Roles; 2], is_dark: bool) -> Theme {
    let roles = &set[usize::from(is_dark)];
    let role = |role: u32| -> Hsla { rgb(role).into() };
    let (primary, on_primary) = (role(roles.primary), role(roles.on_primary));
    let quiet = roles.secondary_container;
    Theme {
        frame: role(roles.container),
        frame_text: role(roles.on_surface_variant),
        selected: role(quiet),
        selected_pressed: primary.opacity(PRESSED),
        hover: primary.opacity(HOVERED),
        text: role(roles.on_surface),
        muted: role(roles.on_surface_variant),
        pane: role(roles.surface),
        raised: role(roles.low),
        line: role(roles.outline_variant),
        control: role(quiet),
        track: mix(quiet, roles.on_secondary_container, HOVERED),
        control_pressed: mix(quiet, roles.on_secondary_container, PRESSED),
        disabled: role(roles.on_surface_variant),
        round: role(roles.surface),
        round_hover: mix(roles.surface, roles.primary, HOVERED),
        off: role(roles.outline),
        off_hover: mix(roles.outline, roles.on_surface, HOVERED),
        on_hover: mix(roles.primary, roles.on_primary, HOVERED),
        knob: role(roles.surface),
        knob_on: on_primary,
        accent: primary,
        fill: primary,
        fill_hover: mix(roles.primary, roles.on_primary, HOVERED),
        fill_pressed: mix(roles.primary, roles.on_primary, PRESSED),
        on_accent: on_primary,
        stripe: primary.opacity(if is_dark { 0.32 } else { 0.22 }),
        // As much as in Classic, but for the two that white words have to be read on in every
        // set: three of the sets are fainter than Classic's violet, so these are fainter too.
        drop_here: on_primary.opacity(0.06),
        drop_here_lit: on_primary.opacity(0.12),
        drop_anywhere: primary.opacity(if is_dark { 0.28 } else { 0.12 }),
        sent: on_primary.opacity(0.06),
        sent_done: on_primary.opacity(0.08),
        row_hover: role(roles.on_surface).opacity(HOVERED),
        row_done: primary.opacity(0.14),
        sheet: role(roles.surface),
        sheet_behind: role(roles.highest),
        on_sheet: primary,
        device: primary,
        ink: role(roles.inverse_surface),
        slot_light: role(roles.inverse_primary),
        paper: role(quiet),
        shade: role(roles.scrim).opacity(0.4),
        paper_shade: role(roles.scrim).opacity(0.22),
        from_phone: role(roles.high),
        from_here: role(roles.primary_container),
        grey: role(roles.highest),
        grey_text: role(roles.on_surface),
        danger: role(roles.error),
        // Red words can't be read well enough on a button's own colour in the dark sets. So
        // here the button for what can't be taken back is Material's outlined one, as it's
        // drawn in round 15: nothing behind its words but what it stands on.
        danger_raised: gpui::transparent_black(),
        danger_hover: role(roles.error).opacity(HOVERED),
        danger_pressed: role(roles.error).opacity(PRESSED),
        // Over other apps, so it's the same in light and dark: the set's own colour as a light
        // computer has it, which white edges show up beside.
        spot: role(set[0].primary),
        spot_edge: rgb(0xFFFFFF).into(),
        material: Some(roles),
    }
}

#[cfg(test)]
mod tests {
    use gpui::Rgba;

    use super::*;

    /// What a color looks like with others on top of it. The first one is solid.
    fn on(layers: &[Hsla]) -> Rgba {
        let mut layers = layers.iter().map(|color| Rgba::from(*color));
        let first = layers.next().unwrap();
        assert_eq!(first.a, 1., "there's always something solid at the back");
        layers.fold(first, |below, above| below.blend(above))
    }

    /// How far apart two colors are for the eye, from 1 to 21, as WCAG works it out.
    fn contrast(one: Rgba, other: Rgba) -> f32 {
        let light = |color: Rgba| {
            let part = |part: f32| match part {
                part if part <= 0.04045 => part / 12.92,
                part => ((part + 0.055) / 1.055).powf(2.4),
            };
            0.2126 * part(color.r) + 0.7152 * part(color.g) + 0.0722 * part(color.b)
        };
        let (one, other) = (light(one), light(other));
        (one.max(other) + 0.05) / (one.min(other) + 0.05)
    }

    /// Words, which have to be read, and the parts of controls, which have to be seen.
    const WORDS: f32 = 4.5;
    const PARTS: f32 = 3.;

    /// Everything that's drawn in front of something else: what it is, its colour, what's behind
    /// it from the back to the front, and how clear it has to be.
    fn pairs(t: &Theme) -> Vec<(&'static str, Hsla, Vec<Hsla>, f32)> {
        pairs_with(t, [TINT, TINT_PRESSED])
    }

    /// The same, with how strongly a small thing to press is tinted under the pointer and while
    /// it's pressed, which Material does by its own numbers (`tints`).
    fn pairs_with(
        t: &Theme,
        [hovered, pressed]: [f32; 2],
    ) -> Vec<(&'static str, Hsla, Vec<Hsla>, f32)> {
        let sent = vec![t.fill, t.sent];
        let sent_done = vec![t.fill, t.sent, t.sent_done];
        let received = vec![t.pane, t.row_hover];
        let received_done = vec![t.pane, t.row_hover, t.row_done];
        let tint = |behind: Hsla, color: Hsla, tint: f32| vec![behind, color.opacity(tint)];
        vec![
            ("text", t.text, vec![t.pane], WORDS),
            ("small text", t.muted, vec![t.pane], WORDS),
            ("an icon or a link", t.accent, vec![t.pane], WORDS),
            (
                "a link, hovered",
                t.accent,
                tint(t.pane, t.accent, hovered),
                WORDS,
            ),
            (
                "a link, pressed",
                t.accent,
                tint(t.pane, t.accent, pressed),
                WORDS,
            ),
            ("what went wrong", t.danger, vec![t.pane], WORDS),
            ("text on a question", t.text, vec![t.raised], WORDS),
            ("small text on a question", t.muted, vec![t.raised], WORDS),
            (
                "why it failed, in the bubble",
                t.danger,
                vec![t.raised],
                WORDS,
            ),
            ("an icon in the bubble", t.accent, vec![t.raised], WORDS),
            (
                "a button on a question",
                t.text,
                vec![t.raised, t.control],
                WORDS,
            ),
            (
                "how far a file is, in the bubble",
                t.accent,
                vec![t.raised, t.control],
                PARTS,
            ),
            ("Disconnect", t.danger, vec![t.pane, t.control], WORDS),
            (
                "Disconnect in the sidebar",
                t.danger,
                vec![t.frame, t.control],
                WORDS,
            ),
            (
                "Disconnect on the question",
                t.danger,
                vec![t.raised, t.danger_raised],
                WORDS,
            ),
            (
                "Disconnect on the question, pressed",
                t.danger,
                vec![t.raised, t.danger_pressed],
                WORDS,
            ),
            (
                "Disconnect in the sidebar, hovered",
                t.danger,
                vec![t.frame, t.danger_hover],
                WORDS,
            ),
            (
                "Disconnect in the sidebar, pressed",
                t.danger,
                vec![t.frame, t.danger_pressed],
                WORDS,
            ),
            (
                "a button on a question, pressed",
                t.text,
                vec![t.raised, t.control_pressed],
                WORDS,
            ),
            ("the ring on a question", t.accent, vec![t.raised], PARTS),
            ("an off switch on a question", t.off, vec![t.raised], PARTS),
            (
                "an on switch on a question",
                t.accent,
                vec![t.raised],
                PARTS,
            ),
            (
                "the pointer in the lit laptop",
                t.accent,
                vec![t.pane, t.accent.opacity(0.25)],
                PARTS,
            ),
            (
                "the pointer in the laptop",
                t.frame_text,
                vec![t.frame],
                PARTS,
            ),
            (
                "Disconnect in Settings, hovered",
                t.danger,
                vec![t.pane, t.danger_hover],
                WORDS,
            ),
            (
                "Disconnect in Settings, pressed",
                t.danger,
                vec![t.pane, t.danger_pressed],
                WORDS,
            ),
            ("a hint over the window", t.pane, vec![t.text], WORDS),
            ("a drawing's outline", t.frame_text, vec![t.pane], PARTS),
            //
            ("a button", t.text, vec![t.pane, t.control], WORDS),
            ("a button, hovered", t.text, vec![t.pane, t.track], WORDS),
            (
                "a button, pressed",
                t.text,
                vec![t.pane, t.control_pressed],
                WORDS,
            ),
            (
                "a button on the frame",
                t.text,
                vec![t.frame, t.control],
                WORDS,
            ),
            (
                "a button on the frame, hovered",
                t.text,
                vec![t.frame, t.track],
                WORDS,
            ),
            (
                "a button on the frame, pressed",
                t.text,
                vec![t.frame, t.control_pressed],
                WORDS,
            ),
            ("an icon button", t.muted, vec![t.pane, t.control], PARTS),
            (
                "an icon button, hovered",
                t.muted,
                vec![t.pane, t.track],
                PARTS,
            ),
            (
                "an icon button, pressed",
                t.muted,
                vec![t.pane, t.control_pressed],
                PARTS,
            ),
            (
                "an app's letter in Alerts",
                t.muted,
                vec![t.pane, t.control],
                WORDS,
            ),
            ("the main button", t.on_accent, vec![t.fill], WORDS),
            (
                "the main button, hovered",
                t.on_accent,
                vec![t.fill_hover],
                WORDS,
            ),
            (
                "the main button, pressed",
                t.on_accent,
                vec![t.fill_pressed],
                WORDS,
            ),
            (
                "how far a file is",
                t.accent,
                vec![t.pane, t.control],
                PARTS,
            ),
            //
            ("an off switch", t.off, vec![t.pane], PARTS),
            ("an off switch, hovered", t.off_hover, vec![t.pane], PARTS),
            ("its knob", t.knob, vec![t.off], PARTS),
            ("its knob, hovered", t.knob, vec![t.off_hover], PARTS),
            ("an on switch", t.accent, vec![t.pane], PARTS),
            ("an on switch, hovered", t.on_hover, vec![t.pane], PARTS),
            ("the knob of an on switch", t.knob_on, vec![t.accent], PARTS),
            (
                "the knob of an on switch, hovered",
                t.knob_on,
                vec![t.on_hover],
                PARTS,
            ),
            ("the ring", t.accent, vec![t.pane], PARTS),
            ("the ring in the sidebar", t.accent, vec![t.frame], PARTS),
            (
                "the ring in the selected row",
                t.accent,
                vec![t.frame, t.selected],
                PARTS,
            ),
            (
                "the ring on the phone's card",
                t.accent,
                vec![t.from_phone],
                PARTS,
            ),
            (
                "the ring on this computer's card",
                t.accent,
                vec![t.from_here],
                PARTS,
            ),
            (
                "the ring on the violet half",
                t.on_accent,
                sent.clone(),
                PARTS,
            ),
            //
            ("the sidebar", t.text, vec![t.frame], WORDS),
            ("a row, hovered", t.text, vec![t.frame, t.hover], WORDS),
            (
                "a row, pressed",
                t.text,
                vec![t.frame, t.selected_pressed],
                WORDS,
            ),
            ("the selected row", t.text, vec![t.frame, t.selected], WORDS),
            (
                "the selected row's icon",
                t.accent,
                vec![t.frame, t.selected],
                PARTS,
            ),
            (
                "small text in the sidebar",
                t.frame_text,
                vec![t.frame],
                WORDS,
            ),
            (
                "a number in a row, hovered",
                t.frame_text,
                vec![t.frame, t.hover],
                WORDS,
            ),
            (
                "a number in a row, pressed",
                t.frame_text,
                vec![t.frame, t.selected_pressed],
                WORDS,
            ),
            (
                "a link on the frame, hovered",
                t.frame_text,
                tint(t.frame, t.frame_text, hovered),
                WORDS,
            ),
            (
                "a link on the frame, pressed",
                t.frame_text,
                tint(t.frame, t.frame_text, pressed),
                WORDS,
            ),
            //
            ("the phone's card", t.text, vec![t.from_phone], WORDS),
            (
                "small text on the phone's card",
                t.muted,
                vec![t.from_phone],
                WORDS,
            ),
            ("this computer's card", t.text, vec![t.from_here], WORDS),
            (
                "small text on this computer's card",
                t.muted,
                vec![t.from_here],
                WORDS,
            ),
            ("Open", t.accent, vec![t.from_phone, t.round], WORDS),
            (
                "Open, pressed",
                t.accent,
                vec![t.from_phone, t.selected_pressed],
                WORDS,
            ),
            (
                "Copy, hovered",
                t.accent,
                vec![t.from_phone, t.round_hover],
                PARTS,
            ),
            ("Send", t.accent, vec![t.from_here, t.round], PARTS),
            (
                "Send, pressed",
                t.accent,
                vec![t.from_here, t.selected_pressed],
                PARTS,
            ),
            ("the grey card", t.grey_text, vec![t.grey], WORDS),
            (
                "the cover over the panel while the phone is away",
                t.grey_text,
                vec![t.raised, t.grey.opacity(COVER)],
                WORDS,
            ),
            (
                "the ring of Try again on that cover",
                t.accent,
                vec![t.raised, t.grey.opacity(COVER)],
                PARTS,
            ),
            (
                "Send as a file, and Open on my phone",
                t.text,
                vec![t.from_here, t.round],
                WORDS,
            ),
            (
                "Send as a file, hovered",
                t.text,
                vec![t.from_here, t.round_hover],
                WORDS,
            ),
            (
                "Send as a file, pressed",
                t.text,
                vec![t.from_here, t.selected_pressed],
                WORDS,
            ),
            (
                "how a picture stands, on this computer's card",
                t.muted,
                vec![t.from_here],
                WORDS,
            ),
            (
                "Ring my phone, hovered",
                t.text,
                vec![t.frame, t.round_hover],
                WORDS,
            ),
            (
                "Stop ringing in the sidebar",
                t.on_accent,
                vec![t.fill],
                WORDS,
            ),
            (
                "a low battery in the sidebar",
                t.danger,
                vec![t.frame],
                WORDS,
            ),
            ("the cross on a row of Alerts", t.text, vec![t.pane], PARTS),
            (
                "the cross of Alerts, hovered",
                t.text,
                tint(t.pane, t.text, hovered),
                PARTS,
            ),
            ("what a cross is called", t.pane, vec![t.text], WORDS),
            (
                "the ring around the pointer in the lit laptop",
                t.accent,
                vec![t.pane, t.accent.opacity(0.25)],
                PARTS,
            ),
            // The spot is over anything at all. Its two colours are far enough apart that one of
            // them shows.
            (
                "the spot's edges beside its violet",
                t.spot_edge,
                vec![t.spot],
                PARTS,
            ),
            //
            (
                "the name of the violet half",
                t.on_accent,
                tint(t.fill, t.on_accent, TINT),
                WORDS,
            ),
            (
                "Clear, pressed",
                t.on_accent,
                tint(t.fill, t.on_accent, pressed),
                WORDS,
            ),
            (
                "Drop files here",
                t.on_accent,
                vec![t.fill, t.drop_here],
                WORDS,
            ),
            (
                "Let go to send",
                t.on_accent,
                vec![t.fill, t.drop_here_lit],
                WORDS,
            ),
            (
                "Let go to send, tinted",
                t.on_accent,
                vec![t.fill, t.drop_here_lit, t.drop_anywhere],
                WORDS,
            ),
            (
                "the line under it",
                t.on_accent.opacity(SOFT),
                vec![t.fill, t.drop_here],
                WORDS,
            ),
            ("Choose files", t.on_sheet, vec![t.sheet], WORDS),
            (
                "Choose files, hovered",
                t.on_sheet,
                vec![t.sheet_behind],
                WORDS,
            ),
            (
                "the drawing on a paper",
                t.on_sheet,
                vec![t.sheet_behind],
                PARTS,
            ),
            ("a sent file", t.on_accent, sent, WORDS),
            ("a sent file, filled up", t.on_accent, sent_done, WORDS),
            //
            (
                "the name of the other half",
                t.text,
                tint(t.pane, t.text, TINT),
                WORDS,
            ),
            (
                "Clear on the other half",
                t.muted,
                tint(t.pane, t.muted, hovered),
                WORDS,
            ),
            ("a received file", t.text, received.clone(), WORDS),
            (
                "a received file, filled up",
                t.text,
                received_done.clone(),
                WORDS,
            ),
            ("a received file's size", t.muted, received, WORDS),
            (
                "a received file's size, filled up",
                t.muted,
                received_done,
                WORDS,
            ),
            (
                "a received file's size, pressed",
                t.muted,
                vec![t.pane, t.track],
                WORDS,
            ),
            ("the drawing in the slot", t.accent, vec![t.paper], PARTS),
            ("the slot", t.ink, vec![t.pane], PARTS),
        ]
    }

    #[test]
    fn everything_can_be_read_in_both_looks() {
        for (look, theme) in [("light", &*LIGHT), ("dark", &*DARK)] {
            for (what, front, behind, least) in pairs(theme) {
                let behind = on(&behind);
                let reaches = contrast(behind.blend(front.into()), behind);
                assert!(reaches >= least, "{what}, {look}: {reaches:.2} of {least}");
            }
            // Nothing asks for it, but it should still say what it would do.
            let behind = on(&[theme.pane, theme.control]);
            let reaches = contrast(behind.blend(theme.disabled.into()), behind);
            assert!(reaches >= WORDS, "can't be used, {look}: {reaches:.2}");
        }
    }

    /// Every pair of `DESIGN.md` 6.1 that the desktop has, with the number it says there, for light
    /// and dark.
    #[test]
    fn the_design_specification_is_kept() {
        type Pair = (fn(&Theme) -> Hsla, fn(&Theme) -> Vec<Hsla>, [f32; 2]);
        let pairs: [Pair; 17] = [
            (|t| t.text, |t| vec![t.pane], [19.5, 12.9]),
            (|t| t.text, |t| vec![t.frame], [13.9, 10.9]),
            (|t| t.text, |t| vec![t.raised], [19.5, 8.9]),
            (|t| t.text, |t| vec![t.from_here], [13.9, 7.6]),
            (|t| t.text, |t| vec![t.pane, t.control], [16.8, 9.2]),
            (|t| t.muted, |t| vec![t.pane], [6.5, 8.7]),
            (|t| t.muted, |t| vec![t.frame], [4.7, 7.3]),
            (|t| t.muted, |t| vec![t.from_here], [4.7, 5.2]),
            (|t| t.grey_text, |t| vec![t.grey], [8.2, 7.7]),
            (|t| t.accent, |t| vec![t.pane], [6.4, 8.1]),
            (|t| t.accent, |t| vec![t.frame], [4.6, 6.8]),
            (|t| t.accent, |t| vec![t.from_here], [4.6, 4.8]),
            (|t| t.accent, |t| vec![t.from_phone], [5.5, 6.8]),
            (|t| t.on_accent, |t| vec![t.fill], [6.4, 6.4]),
            (|t| t.danger, |t| vec![t.pane], [6.5, 8.3]),
            (|t| t.danger, |t| vec![t.frame, t.control], [5.6, 4.9]),
            (|t| t.knob_on, |t| vec![t.accent], [6.4, 8.1]),
        ];
        for (index, (front, behind, says)) in pairs.into_iter().enumerate() {
            for (theme, says) in [&*LIGHT, &*DARK].into_iter().zip(says) {
                let behind = on(&behind(theme));
                let reaches = contrast(behind.blend(front(theme).into()), behind);
                assert!(
                    (reaches - says).abs() < 0.12,
                    "pair {index}: {reaches}, not {says}"
                );
            }
        }
    }

    #[test]
    fn contrast_is_worked_out_as_wcag_says() {
        let (black, white) = (rgb(0x000000), rgb(0xFFFFFF));
        assert!((contrast(black, white) - 21.).abs() < 0.01);
        assert_eq!(contrast(white, white), 1.);
        // The grey that's known for only just passing.
        assert!((contrast(rgb(0x767676), white) - 4.54).abs() < 0.01);
    }

    /// Every set of Material's colours, light and dark, with what it's called.
    fn sets() -> impl Iterator<Item = (String, &'static Roles, &'static Theme)> {
        Colour::ALL.into_iter().flat_map(|colour| {
            ["light", "dark"]
                .into_iter()
                .enumerate()
                .map(move |(dark, look)| {
                    let roles = &ROLES[colour as usize][dark];
                    let theme = &MATERIAL[colour as usize][dark];
                    (format!("{}, {look}", colour.name()), roles, theme)
                })
        })
    }

    /// The pairs of roles that Material's parts are drawn in, straight from `material.rs`, with
    /// the number WCAG asks of each: words 4.5, and the outline of a control 3.
    #[test]
    fn materials_roles_can_be_read_on_each_other() {
        type Role = fn(&Roles) -> u32;
        let grounds: [(&str, Role); 3] = [
            ("surface", |r| r.surface),
            ("container", |r| r.container),
            ("highest", |r| r.highest),
        ];
        let on_grounds: [(&str, Role); 3] = [
            ("on_surface", |r| r.on_surface),
            ("on_surface_variant", |r| r.on_surface_variant),
            ("primary", |r| r.primary),
        ];
        let mut pairs: Vec<(String, Role, Role, f32)> = Vec::new();
        for (front_name, front) in on_grounds {
            for (behind_name, behind) in grounds {
                let what = format!("{front_name} on {behind_name}");
                pairs.push((what, front, behind, WORDS));
            }
        }
        let rest: [(&str, Role, Role, f32); 9] = [
            (
                "on_primary on primary",
                |r| r.on_primary,
                |r| r.primary,
                WORDS,
            ),
            (
                "on_primary_container on primary_container",
                |r| r.on_primary_container,
                |r| r.primary_container,
                WORDS,
            ),
            (
                "on_secondary_container on secondary_container",
                |r| r.on_secondary_container,
                |r| r.secondary_container,
                WORDS,
            ),
            (
                "on_tertiary_container on tertiary_container",
                |r| r.on_tertiary_container,
                |r| r.tertiary_container,
                WORDS,
            ),
            ("error on surface", |r| r.error, |r| r.surface, WORDS),
            ("error on container", |r| r.error, |r| r.container, WORDS),
            (
                "on_error_container on error_container",
                |r| r.on_error_container,
                |r| r.error_container,
                WORDS,
            ),
            ("outline on surface", |r| r.outline, |r| r.surface, PARTS),
            (
                "outline on container",
                |r| r.outline,
                |r| r.container,
                PARTS,
            ),
        ];
        pairs.extend(
            rest.map(|(what, front, behind, least)| (what.to_owned(), front, behind, least)),
        );
        assert_eq!(pairs.len(), 18);

        let mut too_faint = Vec::new();
        for (set, roles, _) in sets() {
            for (what, front, behind, least) in &pairs {
                let reaches = contrast(rgb(front(roles)), rgb(behind(roles)));
                if reaches < *least {
                    too_faint.push(format!("{what}, {set}: {reaches:.2} of {least}"));
                }
            }
        }
        assert!(too_faint.is_empty(), "{too_faint:#?}");
    }

    /// What Material draws in another way than Classic, so that it can be read: "Disconnect" is
    /// an outlined button there, and a line that leads somewhere is pressed in the colour of
    /// its words (`ui::danger_button`, `ui::way_to`). These are the pairs of `pairs` that it
    /// doesn't have, by name.
    const NOT_IN_MATERIAL: [&str; 3] = [
        "Disconnect",
        "Disconnect in the sidebar",
        "a received file's size, pressed",
    ];

    /// And what it has in their place.
    fn only_in_material(t: &Theme) -> Vec<(&'static str, Hsla, Vec<Hsla>, f32)> {
        let mut pairs = vec![
            (
                "a pressed line's small words",
                t.muted,
                vec![t.pane, t.text.opacity(PRESSED)],
                WORDS,
            ),
            (
                "a button that can't be used",
                t.disabled,
                vec![t.pane, t.control],
                WORDS,
            ),
        ];
        // What the cover over the panel's parts says in smaller words, while the phone is away.
        pairs.push((
            "small words on the cover while the phone is away",
            t.muted,
            vec![t.raised, t.grey.opacity(COVER)],
            WORDS,
        ));
        // "Disconnect" is on the pane in Settings, on the frame in the sidebar, and on a question.
        for behind in [t.pane, t.frame, t.raised] {
            pairs.extend([
                ("Disconnect, outlined", t.danger, vec![behind], WORDS),
                (
                    "Disconnect, outlined, hovered",
                    t.danger,
                    vec![behind, t.danger_hover],
                    WORDS,
                ),
                (
                    "Disconnect, outlined, pressed",
                    t.danger,
                    vec![behind, t.danger_pressed],
                    WORDS,
                ),
                ("the outline of Disconnect", t.off, vec![behind], PARTS),
            ]);
        }
        pairs
    }

    /// What Material's own shapes and layouts put in front of what, in the big window: each
    /// pair straight from `material.rs`, for all four sets, light and dark. Words 4.5, and the
    /// edges of controls, their rings and what a drawing is made of 3.
    #[test]
    fn materials_shapes_can_be_read_and_seen() {
        type Role = fn(&Roles) -> u32;
        let pairs: [(&str, Role, Role, f32); 27] = [
            // Something over the window, and the panel: on `low`.
            ("words on a question", |r| r.on_surface, |r| r.low, WORDS),
            (
                "small words on a question",
                |r| r.on_surface_variant,
                |r| r.low,
                WORDS,
            ),
            ("Disconnect on a question", |r| r.error, |r| r.low, WORDS),
            ("Show, in the panel", |r| r.primary, |r| r.low, WORDS),
            // The phone's card on Clipboard.
            ("the phone's card", |r| r.on_surface, |r| r.high, WORDS),
            (
                "small words on the phone's card",
                |r| r.on_surface_variant,
                |r| r.high,
                WORDS,
            ),
            // The edges of controls.
            (
                "the knob of an off switch",
                |r| r.outline,
                |r| r.highest,
                PARTS,
            ),
            (
                "the edge of an off switch on a row",
                |r| r.outline,
                |r| r.container,
                PARTS,
            ),
            (
                "the outline of Disconnect on a question",
                |r| r.outline,
                |r| r.low,
                PARTS,
            ),
            (
                "the outline of Copy on the phone's card",
                |r| r.outline,
                |r| r.high,
                PARTS,
            ),
            (
                "an on switch on a row",
                |r| r.primary,
                |r| r.container,
                PARTS,
            ),
            // The ring that shows where the keyboard is, on every ground it can be on.
            ("the ring on the pane", |r| r.primary, |r| r.surface, PARTS),
            ("the ring on a row", |r| r.primary, |r| r.container, PARTS),
            ("the ring on a question", |r| r.primary, |r| r.low, PARTS),
            (
                "the ring on the phone's card",
                |r| r.primary,
                |r| r.high,
                PARTS,
            ),
            (
                "the ring and the wavy line on Send's card",
                |r| r.primary,
                |r| r.primary_container,
                PARTS,
            ),
            (
                "the ring on the chosen row of the sidebar",
                |r| r.primary,
                |r| r.secondary_container,
                PARTS,
            ),
            (
                "the ring on the card about banners",
                |r| r.primary,
                |r| r.tertiary_container,
                PARTS,
            ),
            // What the drawings are made of.
            (
                "the slot on Receive's card",
                |r| r.inverse_surface,
                |r| r.container,
                PARTS,
            ),
            (
                "the phone in its shape",
                |r| r.on_primary_container,
                |r| r.primary_container,
                PARTS,
            ),
            (
                "the wavy line on Receive's card",
                |r| r.primary,
                |r| r.container,
                PARTS,
            ),
            // The panel under the icon, and the empty screens.
            (
                "the devices on their ground",
                |r| r.on_primary_container,
                |r| r.container,
                PARTS,
            ),
            (
                "the chosen part's icon in its pill",
                |r| r.on_secondary_container,
                |r| r.secondary_container,
                PARTS,
            ),
            (
                "the shape that turns while phones are looked for",
                |r| r.primary,
                |r| r.low,
                PARTS,
            ),
            (
                "the question before disconnecting, on its card",
                |r| r.on_surface_variant,
                |r| r.container,
                WORDS,
            ),
            (
                "Disconnect on that card",
                |r| r.error,
                |r| r.container,
                WORDS,
            ),
            (
                "the outline of Disconnect on that card",
                |r| r.outline,
                |r| r.container,
                PARTS,
            ),
        ];
        let mut too_faint = Vec::new();
        for (set, roles, _) in sets() {
            for (what, front, behind, least) in &pairs {
                let reaches = contrast(rgb(front(roles)), rgb(behind(roles)));
                if reaches < *least {
                    too_faint.push(format!("{what}, {set}: {reaches:.2} of {least}"));
                }
            }
            // The dashed frame to drop files in is its card's own colour for words, fainter.
            let card = rgb(roles.primary_container);
            let ink = Rgba {
                a: DROP_EDGE,
                ..rgb(roles.on_primary_container)
            };
            let reaches = contrast(card.blend(ink), card);
            if reaches < PARTS {
                too_faint.push(format!(
                    "the frame to drop in, {set}: {reaches:.2} of {PARTS}"
                ));
            }
        }
        assert!(too_faint.is_empty(), "{too_faint:#?}");
    }

    /// Until its shapes are rebuilt, Material is drawn with the same parts as Classic. So what
    /// has to be read there has to be read here, in every set.
    #[test]
    fn everything_can_be_read_in_material() {
        let mut too_faint = Vec::new();
        for (set, _, theme) in sets() {
            let mut all = pairs_with(theme, [HOVERED, PRESSED]);
            let before = all.len();
            all.retain(|(what, ..)| !NOT_IN_MATERIAL.contains(what));
            assert_eq!(all.len(), before - NOT_IN_MATERIAL.len());
            all.extend(only_in_material(theme));
            for (what, front, behind, least) in all {
                let behind = on(&behind);
                let reaches = contrast(behind.blend(front.into()), behind);
                if reaches < least {
                    too_faint.push(format!("{what}, {set}: {reaches:.2} of {least}"));
                }
            }
        }
        assert!(too_faint.is_empty(), "{too_faint:#?}");
    }

    #[test]
    fn material_is_filled_from_the_chosen_set() {
        for (set, roles, theme) in sets() {
            let role = |role: u32| Hsla::from(rgb(role));
            let filled = [
                (theme.frame, roles.container),
                (theme.pane, roles.surface),
                (theme.raised, roles.low),
                (theme.text, roles.on_surface),
                (theme.muted, roles.on_surface_variant),
                (theme.frame_text, roles.on_surface_variant),
                (theme.accent, roles.primary),
                (theme.fill, roles.primary),
                (theme.on_accent, roles.on_primary),
                (theme.control, roles.secondary_container),
                (theme.selected, roles.secondary_container),
                (theme.from_here, roles.primary_container),
                (theme.from_phone, roles.high),
                (theme.grey, roles.highest),
                (theme.danger, roles.error),
                (theme.off, roles.outline),
                (theme.line, roles.outline_variant),
            ];
            for (place, (has, should)) in filled.into_iter().enumerate() {
                assert_eq!(has, role(should), "{set}, {place}");
            }
            assert!(theme.is_material());
            assert!(std::ptr::eq(theme.material.unwrap(), roles));
        }
        assert!(!LIGHT.is_material() && !DARK.is_material());
        // Over other apps, the spot doesn't change with the computer's look in Material either.
        for colour in Colour::ALL {
            let [light, dark] = &MATERIAL[colour as usize];
            assert_eq!((light.spot, light.spot_edge), (dark.spot, dark.spot_edge));
            assert_eq!(light.spot, light.fill);
        }
    }

    #[test]
    fn a_new_computer_starts_in_material_and_an_old_one_stays_classic() {
        // Nothing was ever kept here: a new computer.
        assert_eq!(at_first(false, false), Look::Material);
        // It kept choices from before there was a look to choose, or it has a phone, or both.
        assert_eq!(at_first(true, false), Look::Classic);
        assert_eq!(at_first(false, true), Look::Classic);
        assert_eq!(at_first(true, true), Look::Classic);
        // And what a new one gets is Soft violet, unless the file says otherwise.
        assert_eq!(Settings::default().colour, Colour::SoftViolet);
        assert_eq!(Settings::default().look, None);
    }

    #[test]
    fn everyone_is_in_material_while_classic_is_not_offered() {
        // Whatever the file of choices says.
        for kept in Look::ALL {
            assert_eq!(drawn(kept, false), Look::Material);
        }
        // There's one look, so nothing to choose between.
        assert_eq!(looks_offered(false), [Look::Material]);
        // Offered again, what was chosen is back, and both can be chosen.
        for kept in Look::ALL {
            assert_eq!(drawn(kept, true), kept);
        }
        assert_eq!(looks_offered(true), Look::ALL);
        // That's how it stands now: a saved "classic" is drawn in Material.
        let saved = Look::from_word("classic").unwrap();
        assert_eq!(drawn(saved, CLASSIC_IS_OFFERED), Look::Material);
        // And an old computer where nobody chose starts in Material too.
        assert_eq!(
            drawn(at_first(true, true), CLASSIC_IS_OFFERED),
            Look::Material
        );
    }

    #[test]
    fn looks_and_colours_have_their_words() {
        for look in Look::ALL {
            assert_eq!(Look::from_word(look.word()), Some(look));
        }
        for colour in Colour::ALL {
            assert_eq!(Colour::from_word(colour.word()), Some(colour));
        }
        assert_eq!(Look::ALL.map(Look::name), ["Classic", "Material"]);
        let names = ["Violet", "Soft violet", "Indigo", "Plum"];
        assert_eq!(Colour::ALL.map(Colour::name), names);
        assert_eq!(Look::from_word("Material"), None);
        assert_eq!(Colour::from_word("soft violet"), None);
    }

    /// It's drawn over other apps, which have looks of their own.
    #[test]
    fn the_spot_is_the_same_in_both_looks() {
        assert_eq!((LIGHT.spot, LIGHT.spot_edge), (DARK.spot, DARK.spot_edge));
        assert_eq!(LIGHT.spot, LIGHT.fill);
    }

    #[test]
    fn the_violet_half_is_the_same_in_both_looks() {
        let half = |t: &Theme| {
            [
                t.fill,
                t.on_accent,
                t.drop_here,
                t.drop_here_lit,
                t.sent,
                t.sent_done,
                t.sheet,
                t.sheet_behind,
                t.on_sheet,
                t.paper_shade,
            ]
        };
        assert_eq!(half(&LIGHT), half(&DARK));
    }
}
