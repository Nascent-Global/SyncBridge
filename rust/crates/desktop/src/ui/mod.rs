//! Small building blocks shared by every part of the window.

mod button;
mod drag_area;
mod drawings;
mod icon;
mod motion;
mod progress_line;
mod qr;
mod switch;
mod vertical_label;

pub use button::{button, icon_button, primary_button};
pub use drag_area::window_drag_area;
pub use drawings::{card_to_phone, laptop_drawing, phone_drawing};
pub use icon::{artwork, icon};
pub use motion::{Motion, Spring, between, during};
pub use progress_line::progress_line;
pub use qr::Qr;
pub use switch::{switch, toggle};
pub use vertical_label::vertical_label;
