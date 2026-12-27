//! The app's own small window that opens upwards from the icon beside the clock: where it is on
//! the screen, and putting it somewhere else. GPUI opens a window at a place and can make it
//! bigger, and then it grows downwards. A panel above the taskbar has to grow upwards, so its
//! window is moved here.
//!
//! GPUI doesn't hand out Windows' own handle of a window. So the window is found the way the
//! Mac's are found (`small/mod.rs`): among this thread's windows, it's the one that's this wide.
//! All of this has to be asked on the thread that the windows are on, which is GPUI's.

use std::ptr::null_mut;

use super::{Bool, Handle};

/// `RECT` from `windef.h`: left, top, right and bottom, in pixels of the whole desktop.
type Rect = [i32; 4];

/// `POINT` from `windef.h`.
#[repr(C)]
#[derive(Default)]
struct Point {
    x: i32,
    y: i32,
}

/// What Windows calls for each window of a thread: the window, and what was handed in. Yes goes
/// on to the next one.
type EachWindow = unsafe extern "system" fn(Handle, isize) -> Bool;

#[cfg_attr(windows, link(name = "user32"))]
unsafe extern "system" {
    fn EnumThreadWindows(thread: u32, each: Option<EachWindow>, handed_in: isize) -> Bool;
    fn IsWindowVisible(window: Handle) -> Bool;
    fn GetWindowRect(window: Handle, place: *mut Rect) -> Bool;
    fn GetDpiForWindow(window: Handle) -> u32;
    fn SetWindowPos(
        window: Handle,
        behind: Handle,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        flags: u32,
    ) -> Bool;
    fn GetCursorPos(at: *mut Point) -> Bool;
    fn GetAsyncKeyState(key: i32) -> i16;
}

#[cfg_attr(windows, link(name = "kernel32"))]
unsafe extern "system" {
    fn GetCurrentThreadId() -> u32;
}

/// `SWP_NOZORDER` and `SWP_NOACTIVATE`: it stays in front of what it's in front of, and whoever
/// has the keyboard keeps it.
const SAME_ORDER: u32 = 0x0004;
const NO_KEYBOARD: u32 = 0x0010;
/// `VK_LBUTTON`: the mouse's main button, as a key.
const MAIN_BUTTON: i32 = 0x01;
/// How many dots an inch has while Windows enlarges nothing.
const PLAIN_DPI: f32 = 96.;

/// What's looked for among the windows, and what was found.
struct Search {
    /// How wide it is, in points.
    width: f32,
    found: Option<(Handle, Rect)>,
}

/// Windows calls this for each window of the thread while `find` waits.
unsafe extern "system" fn each_window(window: Handle, search: isize) -> Bool {
    // SAFETY: `search` is what `find` handed in, which nobody else touches meanwhile.
    let search = unsafe { &mut *(search as *mut Search) };
    let mut place = [0; 4];
    // SAFETY: the window is one that Windows just named, and there's room for its place.
    let dpi = unsafe {
        if IsWindowVisible(window) == 0 || GetWindowRect(window, &mut place) == 0 {
            return 1;
        }
        GetDpiForWindow(window)
    };
    if is_this_wide(place, dpi, search.width) {
        search.found = Some((window, place));
        return 0;
    }
    1
}

/// Whether a window at this place is `width` points wide, on a screen with so many dots to an
/// inch. Half a pixel more or less is the same.
fn is_this_wide(place: Rect, dpi: u32, width: f32) -> bool {
    let pixels = (width * dpi as f32 / PLAIN_DPI).round() as i32;
    dpi != 0 && (place[2].saturating_sub(place[0]) - pixels).abs() <= 1
}

/// The app's window that's `width` points wide and can be seen, with where it is.
fn find(width: f32) -> Option<(Handle, Rect)> {
    let mut search = Search { width, found: None };
    // SAFETY: `each_window` is what Windows wants to call, and what's handed in is the search
    // above, which outlives the call and is only used by `each_window` during it.
    unsafe {
        let handed_in = &raw mut search as isize;
        EnumThreadWindows(GetCurrentThreadId(), Some(each_window), handed_in);
    }
    search.found
}

/// Puts the app's window that's `width` points wide at this place, as big as the place is. It
/// keeps its place among the other windows, and the keyboard stays where it is. False if there's
/// no such window, or Windows says no.
pub fn put(width: f32, [left, top, right, bottom]: Rect) -> bool {
    let Some((window, _)) = find(width) else {
        return false;
    };
    let (wide, tall) = (right.saturating_sub(left), bottom.saturating_sub(top));
    let flags = SAME_ORDER | NO_KEYBOARD;
    // SAFETY: the window was just found among this thread's own, and the rest are numbers.
    wide > 0
        && tall > 0
        && unsafe { SetWindowPos(window, null_mut(), left, top, wide, tall, flags) } != 0
}

/// Whether the pointer is over the app's window that's `width` points wide.
pub fn pointer_is_over(width: f32) -> bool {
    let Some((_, place)) = find(width) else {
        return false;
    };
    let mut at = Point::default();
    // SAFETY: there's room for the one place that Windows writes.
    let is_known = unsafe { GetCursorPos(&mut at) } != 0;
    is_known && is_inside(place, [at.x, at.y])
}

fn is_inside([left, top, right, bottom]: Rect, [x, y]: [i32; 2]) -> bool {
    (left..right).contains(&x) && (top..bottom).contains(&y)
}

/// Whether the mouse's main button is down right now, anywhere on the screen. It only looks at
/// that one button.
pub fn mouse_is_down() -> bool {
    // SAFETY: takes the number of a key. The answer is less than nothing while it's down.
    unsafe { GetAsyncKeyState(MAIN_BUTTON) < 0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knows_the_panel_by_how_wide_it_is() {
        // 320 points, with nothing enlarged and with everything enlarged by half.
        assert!(is_this_wide([100, 100, 420, 700], 96, 320.));
        assert!(is_this_wide([-500, 0, -20, 600], 144, 320.));
        assert!(is_this_wide([0, 0, 481, 600], 144, 320.));
        // The window for files from outside is 340 wide, and the big one far wider.
        assert!(!is_this_wide([0, 0, 340, 400], 96, 320.));
        assert!(!is_this_wide([0, 0, 900, 680], 96, 320.));
        assert!(!is_this_wide([0, 0, 320, 400], 0, 320.));
    }

    #[test]
    fn the_pointer_is_over_what_it_is_inside_of() {
        let panel = [1500, 400, 1820, 1000];
        assert!(is_inside(panel, [1500, 400]) && is_inside(panel, [1819, 999]));
        assert!(!is_inside(panel, [1820, 500]) && !is_inside(panel, [1600, 1000]));
        assert!(!is_inside(panel, [1499, 500]) && !is_inside(panel, [1600, 399]));
    }

    #[test]
    fn has_what_the_small_windows_need() {
        // `small/mod.rs` asks for these by name where it's built for Windows.
        let _: fn() -> bool = mouse_is_down;
        let _: fn(f32) -> bool = pointer_is_over;
        let _: fn(f32, Rect) -> bool = put;
    }

    /// With something in Windows' place that has two windows on this thread: the big one, and
    /// the panel at 320 wide.
    #[cfg(not(windows))]
    #[test]
    fn finds_the_panel_among_the_windows_and_moves_it() {
        use super::super::pretend;

        pretend::set_windows(&[[200, 100, 1100, 780], [1588, 432, 1908, 1020]]);
        assert_eq!(
            find(320.).map(|(_, place)| place),
            Some([1588, 432, 1908, 1020])
        );
        assert_eq!(find(500.), None);
        // It grows upwards: the same bottom, a higher top.
        assert!(put(320., [1588, 332, 1908, 1020]));
        assert_eq!(pretend::windows()[1], [1588, 332, 1908, 1020]);
        assert_eq!(pretend::windows()[0], [200, 100, 1100, 780]);
        // A place that's no place, and a window that isn't there.
        assert!(!put(320., [1588, 332, 1588, 1020]));
        assert!(!put(500., [0, 0, 500, 500]));

        pretend::set_pointer(1600, 500);
        assert!(pointer_is_over(320.));
        pretend::set_pointer(300, 300);
        assert!(!pointer_is_over(320.));
        // Nothing is pressed.
        assert!(!mouse_is_down());
    }
}
