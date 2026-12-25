use gpui::{Hsla, Svg, prelude::*, px, svg};

/// A 20px icon from `assets/icons`, all from the Phosphor family. GPUI uses the SVG as a mask and
/// tints it with `color`.
pub fn icon(name: &str, color: Hsla) -> Svg {
    tinted(format!("icons/{name}.svg"), 20., color)
}

/// A bigger two-tone drawing from `assets/art`.
pub fn artwork(name: &str, size: f32, color: Hsla) -> Svg {
    tinted(format!("art/{name}.svg"), size, color)
}

fn tinted(path: String, size: f32, color: Hsla) -> Svg {
    svg()
        .path(path)
        .size(px(size))
        .flex_none()
        .text_color(color)
}
