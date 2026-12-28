//! Tests with the real app behind them, but without a window.
//!
//! macOS only lets an app live on the main thread, and the test program keeps that for itself. So
//! such a test starts the test program once more, and there its inside runs first of all, before
//! `main`. That one gets a home folder of its own, and never sees the real one.

use std::path::PathBuf;
use std::process::Command;

use gpui::App;

use crate::app::tests::{
    a_phone_never_gets_what_another_was_allowed_inside, the_menus_hear_about_every_question_inside,
    the_same_phone_has_its_choices_again_inside,
};

type Inside = fn(&mut App);

const INSIDES: [(&str, Inside); 3] = [
    (
        "a_phone_never_gets_what_another_was_allowed",
        a_phone_never_gets_what_another_was_allowed_inside,
    ),
    (
        "the_same_phone_has_its_choices_again",
        the_same_phone_has_its_choices_again_inside,
    ),
    (
        "the_menus_hear_about_every_question",
        the_menus_hear_about_every_question_inside,
    ),
];

/// Names the test to run the inside of.
const INSIDE: &str = "SYNCBRIDGE_TEST_INSIDE";
const WENT_WELL: &str = "the inside went well";

/// A Mac calls these places in the order they stand in the program, and they stand in the order
/// in which the program's pieces first name them. So the usual place, where GPUI gets itself
/// ready, is named here first, with something that does nothing, and the place of `PLACE_2_AFTER`
/// below can only come after it. Without this it was luck which of the two came first, and the
/// luck changed with the app's version number.
///
/// Within this piece the compiler puts the two in the order of their names, not in the order
/// they're written in. So they're called `PLACE_1_USUAL` and `PLACE_2_AFTER`, as long as each
/// other, and are written in that order too. Called `USUAL_PLACE_FIRST` and `BEFORE_MAIN`, the
/// second stood first, and it was luck again: it only went well while another piece of the
/// program that names the usual place happened to come before this one, which any change
/// anywhere could end.
// SAFETY: it takes nothing and returns nothing, which is what's called there.
#[cfg(target_os = "macos")]
#[used]
#[unsafe(link_section = "__DATA,__mod_init_func,mod_init_funcs")]
static PLACE_1_USUAL: extern "C" fn() = nothing_before_main;

#[cfg(target_os = "macos")]
extern "C" fn nothing_before_main() {}

/// The system calls what's in this place of a program before `main`, on the main thread. On a Mac it's
/// a place of its own, which comes after the one where GPUI gets itself ready.
// SAFETY: it takes nothing and returns nothing, which is what's called there.
#[used]
#[cfg_attr(
    target_os = "macos",
    unsafe(link_section = "__DATA,__after,mod_init_funcs")
)]
#[cfg_attr(target_os = "linux", unsafe(link_section = ".init_array"))]
static PLACE_2_AFTER: extern "C" fn() = before_main;

extern "C" fn before_main() {
    let Ok(name) = std::env::var(INSIDE) else {
        return;
    };
    let inside = INSIDES.iter().find(|(one, _)| *one == name);
    let (_, inside) = inside.expect("there is no such inside");
    gpui_platform::headless().run(|cx| {
        inside(cx);
        // One that fails ends the program before this.
        println!("{WENT_WELL}");
        std::process::exit(0);
    });
}

/// Runs the inside of the test with this name, which has to be in `INSIDES`.
pub fn in_app(name: &str) {
    let home = Home::new(name);
    let mut inside = Command::new(std::env::current_exe().unwrap());
    inside
        .env(INSIDE, name)
        .env("HOME", &home.0)
        .env("TMPDIR", &home.0);
    // Linux can be told to keep things elsewhere.
    for elsewhere in ["XDG_DATA_HOME", "XDG_CONFIG_HOME"] {
        inside.env_remove(elsewhere);
    }
    let output = inside.output().unwrap();
    let said = String::from_utf8_lossy(&output.stdout);
    let went_wrong = String::from_utf8_lossy(&output.stderr);
    assert!(said.contains(WENT_WELL), "{said}\n{went_wrong}");
}

/// Goes away with everything in it, also when the test fails.
struct Home(PathBuf);

impl Home {
    fn new(name: &str) -> Self {
        let folder = format!("syncbridge-{name}-{}", std::process::id());
        let home = std::env::temp_dir().join(folder);
        std::fs::create_dir_all(&home).unwrap();
        Self(home)
    }
}

impl Drop for Home {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
