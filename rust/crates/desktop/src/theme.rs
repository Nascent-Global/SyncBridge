use gpui::{Hsla, rgb, rgba};

pub const EXPANDED: f32 = 244.;
pub const COLLAPSED: f32 = 76.;

pub struct Theme {
    pub frame: Hsla,
    pub frame_text: Hsla,
    pub selected: Hsla,
    pub hover: Hsla,
    pub text: Hsla,
    pub muted: Hsla,
    pub pane: Hsla,
    pub line: Hsla,
    pub control: Hsla,
    pub track: Hsla,
    pub row_hover: Hsla,
    pub accent: Hsla,
    pub on_accent: Hsla,
    pub device: Hsla,
    /// Dark enough for things on white that should feel solid.
    pub ink: Hsla,
    /// Over everything, behind a question.
    pub shade: Hsla,
    /// A card for something that came from the phone, and one for something from this computer.
    pub from_phone: Hsla,
    pub from_here: Hsla,
}

pub fn light() -> Theme {
    Theme {
        frame: rgb(0xDDD6F3).into(),
        frame_text: rgb(0x4B4468).into(),
        selected: rgba(0xFFFFFFB8).into(),
        hover: rgba(0xFFFFFF33).into(),
        text: rgb(0x0B0D10).into(),
        muted: rgb(0x565E6C).into(),
        pane: rgb(0xFFFFFF).into(),
        line: rgb(0xE4E6EB).into(),
        control: rgb(0xECEEF2).into(),
        track: rgb(0xD3D8E0).into(),
        row_hover: rgb(0xF5F6F8).into(),
        accent: rgb(0x6242D6).into(),
        on_accent: rgb(0xFFFFFF).into(),
        device: rgb(0x6242D6).into(),
        ink: rgb(0x1D1833).into(),
        shade: rgba(0x1A103A59).into(),
        from_phone: rgb(0xF1EDFC).into(),
        from_here: rgb(0xE2DAF8).into(),
    }
}
