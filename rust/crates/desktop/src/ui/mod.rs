//! Small building blocks shared by every part of the window.

mod button;
mod choice;
mod control;
mod drag_area;
mod drawings;
mod icon;
mod keyboard;
mod line;
mod material;
mod motion;
mod progress_line;
mod qr;
mod switch;
mod title_bar;

pub use button::{
    button, button_with_icon, danger_button, icon_button, on, pressed_button, primary_button,
    primary_button_with_icon, sidebar_button, text_button,
};
pub use choice::{choices, colour_choice};
pub use control::{
    Follows, control, focus_of, link, ring, ring_inside, round_button, round_word,
    round_word_plain, row_button, with_tip,
};
pub use drag_area::window_drag_area;
pub use drawings::{card_to_phone, drawn_battery, laptop_drawing, laptop_showing, phone_drawing};
pub use icon::{artwork, icon};
pub use keyboard::{
    NextControl, PreviousControl, follow_tab, follow_window, set_tab_keys, stay_inside,
};
pub use line::{
    bare_line, compact_line, compact_way_to, fit, group, line, line_with, list, stands, way_to,
};
pub use material::{
    RowKind, Shape, Type, empty_shelf, flat_handset, flat_laptop, in_groups, shaped, small_alert,
    small_devices, small_note, spinning, turning, two_devices, wavy_line,
};
pub use motion::{Glide, Motion, Spring, between, during, follow_reduce_motion, motion_is_reduced};
pub use progress_line::progress_line;
pub use qr::{Qr, behind as behind_code};
pub use switch::{switch, switch_in, switch_out_of_reach};
pub use title_bar::{room, title_bar};
