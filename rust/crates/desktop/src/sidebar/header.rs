use gpui::{prelude::*, px};

use crate::ui::window_drag_area;

/// Empty space at the top: room for the Mac window buttons, and a place to drag from.
pub(super) const HEIGHT: f32 = if cfg!(target_os = "macos") { 38. } else { 12. };

pub(super) fn header() -> impl IntoElement {
    window_drag_area().flex_none().w_full().h(px(HEIGHT))
}
