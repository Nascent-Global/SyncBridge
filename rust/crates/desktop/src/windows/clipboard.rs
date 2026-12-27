//! What Windows says about its clipboard without anyone reading what's on it: how often it has
//! changed, and whether whoever copied marked it as not to be kept or passed on. Password
//! managers do that.
//!
//! Windows has three such marks, which its own clipboard history goes by. Each is a kind of thing
//! on the clipboard, known by its name. The first says no by being there. The other two carry a
//! yes or a no, and reading that would mean opening the clipboard, so here they count as a no by
//! being there too: a clip that says anything about where it may go isn't sent to the phone.

use std::sync::OnceLock;

use super::{Bool, wide};

#[cfg_attr(windows, link(name = "user32"))]
unsafe extern "system" {
    fn GetClipboardSequenceNumber() -> u32;
    fn RegisterClipboardFormatW(name: *const u16) -> u32;
    fn IsClipboardFormatAvailable(kind: u32) -> Bool;
}

/// The marks, by the names Microsoft gives them: not for anyone who watches the clipboard, not
/// for its history, and not for the person's other devices.
const MARKS: [&str; 3] = [
    "ExcludeClipboardContentFromMonitorProcessing",
    "CanIncludeInClipboardHistory",
    "CanUploadToCloudClipboard",
];

/// How many times the clipboard has changed. Asking this doesn't open it. `None` if Windows
/// doesn't say, which it does with a zero.
pub fn change_count() -> Option<isize> {
    // SAFETY: takes nothing and returns a number.
    let count = unsafe { GetClipboardSequenceNumber() };
    isize::try_from(count).ok().filter(|count| *count != 0)
}

/// Whether what's on the clipboard carries one of the marks. Asking this doesn't open it either.
/// If Windows won't say what number a mark has, nobody can tell, and then everything counts as
/// marked.
pub fn is_private() -> bool {
    static NUMBERS: OnceLock<[u32; 3]> = OnceLock::new();
    let numbers = NUMBERS.get_or_init(|| {
        MARKS.map(|name| {
            let name = wide(name);
            // SAFETY: the name ends with a zero, and Windows copies it. The same name gets the
            // same number in every program.
            unsafe { RegisterClipboardFormatW(name.as_ptr()) }
        })
    });
    numbers.iter().any(|number| {
        // SAFETY: takes a number and answers yes or no.
        *number == 0 || unsafe { IsClipboardFormatAvailable(*number) } != 0
    })
}

#[cfg(all(test, not(windows)))]
mod tests {
    use super::super::pretend;
    use super::*;

    #[test]
    fn has_what_the_watch_needs() {
        // `screens/clipboard/watch.rs` asks for these by name where it's built for Windows.
        let _: fn() -> Option<isize> = change_count;
        let _: fn() -> bool = is_private;
    }

    /// With something in Windows' place that keeps a clipboard for each test.
    #[test]
    fn counts_the_changes_without_opening_the_clipboard() {
        // Windows doesn't say, as for a program that may not use the clipboard.
        pretend::copy(0, &[]);
        assert_eq!(change_count(), None);
        pretend::copy(41, &["CF_UNICODETEXT"]);
        assert_eq!(change_count(), Some(41));
        pretend::copy(42, &[]);
        assert_eq!(change_count(), Some(42));
    }

    #[test]
    fn knows_what_a_password_manager_copied() {
        pretend::copy(1, &["CF_UNICODETEXT"]);
        assert!(!is_private());
        // Each of the three marks is enough, whatever else is there.
        for mark in MARKS {
            pretend::copy(2, &["CF_UNICODETEXT", mark]);
            assert!(is_private(), "{mark}");
        }
        // Something else that's only named alike isn't one.
        pretend::copy(3, &["CanIncludeInClipboardHistoryToo", "HTML Format"]);
        assert!(!is_private());
        // Nothing on it at all.
        pretend::copy(4, &[]);
        assert!(!is_private());
    }
}
