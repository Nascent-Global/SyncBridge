//! What SyncBridge asks Windows itself, where GPUI has nothing for it: the registry, what this
//! computer says about itself, and what the clipboard says about what's on it. The icon beside the clock is `tray/windows.rs`, and moving
//! the pointer is `remote/windows.rs`.
//!
//! Windows' functions are declared by hand, as they are in its headers, so no library is added.
//! Each one was compared with the bindings Microsoft generates from its own description of
//! Windows (the `windows-sys` crate, which other libraries here already bring along), and the
//! tests check that every structure is as big as Windows says it is.
//!
//! None of it was ever run on Windows. On other systems these files only exist in tests, where
//! `pretend.rs` stands in for Windows, so that they are at least compiled and tried.

// Only Windows uses what's in here. The tests elsewhere don't reach all of it.
#![cfg_attr(not(windows), allow(dead_code))]

pub mod clipboard;
pub mod flyout;
#[cfg(all(test, not(windows)))]
pub mod pretend;
pub mod registry;
pub mod run_key;
pub mod system;

use std::ffi::c_void;

/// A window, a key of the registry, an icon, a menu: Windows hands each out as a number that only
/// it understands, the size of a pointer.
pub type Handle = *mut c_void;
/// Windows' yes and no: anything but zero is yes.
pub type Bool = i32;

/// Text as Windows takes it: in units of 16 bits, with a zero at the end. A zero in the text
/// itself would end it early, so those are left out.
pub fn wide(text: &str) -> Vec<u16> {
    let units = text.encode_utf16().filter(|unit| *unit != 0);
    units.chain([0]).collect()
}

/// Text that Windows wrote, up to its zero.
pub fn from_wide(units: &[u16]) -> String {
    let end = units.iter().position(|unit| *unit == 0);
    String::from_utf16_lossy(&units[..end.unwrap_or(units.len())])
}

/// The same into a place of a fixed size, cut off if it's longer. The last unit stays zero, and
/// a letter that takes two units is never cut in half.
pub fn wide_into<const ROOM: usize>(text: &str) -> [u16; ROOM] {
    let mut units = [0; ROOM];
    let mut used = 0;
    let mut pair = [0; 2];
    for letter in text.chars().filter(|letter| *letter != '\0') {
        let letter = letter.encode_utf16(&mut pair);
        if used + letter.len() >= ROOM {
            break;
        }
        units[used..used + letter.len()].copy_from_slice(letter);
        used += letter.len();
    }
    units
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_goes_to_windows_and_back() {
        assert_eq!(wide("Zoë"), [0x5A, 0x6F, 0xEB, 0]);
        assert_eq!(wide(""), [0]);
        // A zero would end it early.
        assert_eq!(wide("a\0b"), [0x61, 0x62, 0]);
        assert_eq!(from_wide(&wide("Zoë’s phone 📱")), "Zoë’s phone 📱");
        assert_eq!(from_wide(&[0x61, 0, 0x62]), "a");
        assert_eq!(from_wide(&[0x61, 0x62]), "ab");
    }

    #[test]
    fn text_that_is_too_long_is_cut_between_letters() {
        assert_eq!(wide_into::<4>("ab"), [0x61, 0x62, 0, 0]);
        assert_eq!(wide_into::<3>("abcdef"), [0x61, 0x62, 0]);
        // The phone takes two units, and only one is left.
        assert_eq!(wide_into::<3>("a📱"), [0x61, 0, 0]);
        assert_eq!(wide_into::<1>("a"), [0]);
    }
}
