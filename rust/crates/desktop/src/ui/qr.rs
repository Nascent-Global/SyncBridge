//! The stylised QR code: round dots, violet corners, and the logo in the middle. It has colours of
//! its own, which stay as they are in the dark (`theme.rs` has all others).

use gpui::{Div, Hsla, Styled, Svg, div, prelude::*, px, rgb, svg};
use qrcode::{Color, EcLevel};

/// How many squares the logo covers each way. A quarter of the code can be missing, and this is
/// much less.
const HOLE: usize = 11;
/// The size of a corner.
const CORNER: usize = 7;

/// What the code has to be on.
pub fn behind() -> Hsla {
    rgb(0xFFFFFF).into()
}

pub struct Qr {
    /// GPUI draws an SVG in one colour, so each colour is a drawing of its own.
    dots: String,
    corners: String,
    logo: [String; 3],
}

impl Qr {
    /// `None` if the text is too long.
    pub fn new(text: &str) -> Option<Self> {
        let code = qrcode::QrCode::with_error_correction_level(text, EcLevel::Q).ok()?;
        let (width, colors) = (code.width(), code.to_colors());
        let far = width - CORNER;

        let hole = (width - HOLE) / 2..(width + HOLE) / 2;
        let is_dot = |x: usize, y: usize| {
            let in_corner = (x < CORNER || x >= far) && y < CORNER || x < CORNER && y >= far;
            let in_hole = hole.contains(&x) && hole.contains(&y);
            x < width && !in_corner && !in_hole && colors[y * width + x] == Color::Dark
        };
        let mut dots = String::new();
        for (y, x) in (0..width).flat_map(|y| (0..width).map(move |x| (y, x))) {
            if is_dot(x, y) {
                let (left, top) = (x as f32 + 0.5, y as f32 + 0.5);
                dots += &format!(r#"<circle cx="{left}" cy="{top}" r=".46"/>"#);
                // Neighbours in a row join up.
                if is_dot(x + 1, y) {
                    let top = top - 0.46;
                    dots += &format!(r#"<rect x="{left}" y="{top}" width="1" height=".92"/>"#);
                }
            }
        }

        let mut corners = String::new();
        for (x, y) in [(0, 0), (far, 0), (0, far)] {
            corners += &format!(
                r##"<rect x="{x}.5" y="{y}.5" width="6" height="6" rx="2" fill="none" stroke="#000"/>"##
            );
            let (x, y) = (x + 2, y + 2);
            dots += &format!(r#"<rect x="{x}" y="{y}" width="3" height="3" rx="1"/>"#);
        }

        let drawing = |inside: &str| {
            format!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width} {width}">{inside}</svg>"#
            )
        };
        let start = hole.start as f32 + 0.75;
        let scale = (HOLE as f32 - 1.5) / 100.;
        let logo = |inside: &str| {
            drawing(&format!(
                r#"<g transform="translate({start} {start}) scale({scale})">{inside}</g>"#
            ))
        };
        let hook = |path: &str| {
            logo(&format!(
                r##"<path d="{path}" fill="none" stroke="#000" stroke-width="11"/>"##
            ))
        };
        Some(Self {
            dots: drawing(&dots),
            corners: drawing(&corners),
            logo: [
                logo(r#"<rect width="100" height="100" rx="24"/>"#),
                hook("M78 26H44L30 40L50 60"),
                hook("M22 74H56L70 60L50 40"),
            ],
        })
    }

    /// Always dark on white, because some phones can't read it the other way around.
    pub fn draw(&self, size: f32) -> Div {
        let layer = |drawing: &str, color: Hsla| -> Svg {
            svg()
                .data(drawing.as_bytes())
                .absolute()
                .inset_0()
                .size(px(size))
                .text_color(color)
        };
        let ink = rgb(0x0B0D10).into();
        let [tile, white_hook, violet_hook] = &self.logo;

        div()
            .relative()
            .flex_none()
            .size(px(size))
            .child(layer(&self.dots, ink))
            .child(layer(&self.corners, rgb(0x6242D6).into()))
            .child(layer(tile, ink))
            .child(layer(white_hook, rgb(0xF4F6F8).into()))
            .child(layer(violet_hook, rgb(0x9B7BFF).into()))
    }
}
