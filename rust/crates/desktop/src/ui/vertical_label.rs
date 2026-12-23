use gpui::{Hsla, Svg, prelude::*, px, svg};

/// Text that reads bottom to top. GPUI can't rotate text, but it can draw text inside an SVG.
pub fn vertical_label(name: &str, model: &str, height: f32, color: Hsla) -> Svg {
    let (name, model) = (escape(name), escape(model));
    let end = height - 14.;
    let source = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 40 {height}" font-family="Helvetica Neue, Inter, Noto Sans, sans-serif">
<g transform="translate(0 {height}) rotate(-90)">
<text x="14" y="25" font-size="14" font-weight="600">{name}</text>
<text x="{end}" y="24" font-size="12" text-anchor="end" opacity="0.85">{model}</text>
</g></svg>"##
    );
    svg()
        .data(source.as_bytes())
        .w(px(40.))
        .h(px(height))
        .text_color(color)
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;")
}
