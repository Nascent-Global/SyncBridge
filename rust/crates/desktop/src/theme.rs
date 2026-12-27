//! Every colour in the app, once for a light computer and once for a dark one. They're the table in
//! `DESIGN.md` 5.2, where the dark one is set B. The app follows the
//! computer's look by itself, so whatever is drawn asks for the theme of its own window: see `of`.
//!
//! The QR code is the one thing that isn't here (`ui/qr.rs`): it's dark on white in both, because
//! some phones can't read it the other way around.

use std::sync::LazyLock;

use gpui::{Hsla, Window, WindowAppearance, rgb, rgba};

pub const EXPANDED: f32 = 244.;

/// How strongly something is tinted with the colour of its own words: the name of a side of the
/// Files screen, or a link under the pointer.
pub const TINT: f32 = 0.1;
/// The same while it's pressed.
pub const TINT_PRESSED: f32 = 0.16;
/// How clear the smaller words on the violet half are.
pub const SOFT: f32 = 0.85;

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
});

/// The theme for the window that's being drawn. It's right again as soon as the computer changes
/// its look, because the window is drawn once more then (`ui::follow_window`).
pub fn of(window: &Window) -> &'static Theme {
    match window.appearance() {
        WindowAppearance::Light | WindowAppearance::VibrantLight => &LIGHT,
        WindowAppearance::Dark | WindowAppearance::VibrantDark => &DARK,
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
                tint(t.pane, t.accent, TINT),
                WORDS,
            ),
            (
                "a link, pressed",
                t.accent,
                tint(t.pane, t.accent, TINT_PRESSED),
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
                tint(t.frame, t.frame_text, TINT),
                WORDS,
            ),
            (
                "a link on the frame, pressed",
                t.frame_text,
                tint(t.frame, t.frame_text, TINT_PRESSED),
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
                tint(t.pane, t.text, TINT),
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
                tint(t.fill, t.on_accent, TINT_PRESSED),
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
                tint(t.pane, t.muted, TINT),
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
