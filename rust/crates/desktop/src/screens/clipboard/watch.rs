//! Notices when something new is copied on this computer.

use gpui::{App, ClipboardEntry, Image};
use syncbridge_core::net::MAX_CLIP;

/// Something that was copied on this computer.
pub enum Copied {
    Text(String),
    /// As the clipboard holds it: a file of some kind of picture.
    Picture(Image),
}

impl Copied {
    fn mark(&self) -> Mark {
        match self {
            Copied::Text(text) => Mark::Text(text.clone()),
            Copied::Picture(picture) => Mark::Picture(picture.id()),
        }
    }

    /// Text with something in it that isn't too long for a clip. A picture is looked at later.
    fn is_worth_sending(&self) -> bool {
        match self {
            Copied::Text(text) => !text.trim().is_empty() && text.len() <= MAX_CLIP,
            Copied::Picture(_) => true,
        }
    }
}

/// Enough of what the clipboard held to know it again. A picture is known by a number that's
/// worked out from its bytes.
#[derive(PartialEq, Eq)]
enum Mark {
    Text(String),
    Picture(u64),
}

/// Remembers what the clipboard held, so that only what's copied afterwards counts.
pub struct Watch {
    /// How often the clipboard had changed when it was last looked at. macOS and Windows count
    /// that, and Linux doesn't.
    count: Option<isize>,
    /// What it held then, if it was read.
    held: Option<Mark>,
}

impl Watch {
    /// What's on the clipboard right now stays there. It was copied before anyone asked.
    pub fn start(cx: &App) -> Self {
        let count = change_count();
        // Without a count, what it holds has to be compared.
        let held = if count.is_none() { read(cx) } else { None };
        let held = held.as_ref().map(Copied::mark);
        Self { count, held }
    }

    /// What was copied since the last call, if anything.
    pub fn new_copy(&mut self, cx: &App) -> Option<Copied> {
        let count = change_count();
        if count.is_some() && count == self.count {
            // Nothing was copied, and the clipboard wasn't read to find that out.
            return None;
        }
        self.count = count;
        if is_secret() {
            self.held = None;
            return None;
        }
        let copied = read(cx);
        let mark = copied.as_ref().map(Copied::mark);
        if mark == self.held {
            return None;
        }
        self.held = mark;
        copied.filter(Copied::is_worth_sending)
    }

    /// This app put `text` on the clipboard itself, so it isn't something to send.
    pub fn wrote(&mut self, text: &str) {
        self.held = Some(Mark::Text(text.into()));
    }

    /// The same for a picture.
    pub fn wrote_picture(&mut self, picture: &Image) {
        self.held = Some(Mark::Picture(picture.id()));
    }
}

/// Text if there's any, and otherwise a picture if there's one.
fn read(cx: &App) -> Option<Copied> {
    let item = cx.read_from_clipboard()?;
    if let Some(text) = item.text() {
        return Some(Copied::Text(text));
    }
    item.into_entries().find_map(|entry| match entry {
        ClipboardEntry::Image(picture) => Some(Copied::Picture(picture)),
        _ => None,
    })
}

/// How many times the clipboard has changed. Asking this doesn't read what's on it, so macOS
/// has no reason to ask the user about it.
#[cfg(target_os = "macos")]
fn change_count() -> Option<isize> {
    let pasteboard = pasteboard()?;
    // SAFETY: `changeCount` takes nothing and returns an integer, on an object that's not null.
    Some(unsafe { objc2::msg_send![pasteboard, changeCount] })
}

/// Windows counts them too, and asking doesn't open the clipboard.
#[cfg(windows)]
fn change_count() -> Option<isize> {
    crate::windows::clipboard::change_count()
}

#[cfg(not(any(target_os = "macos", windows)))]
fn change_count() -> Option<isize> {
    None
}

/// Password managers mark what they copy, so that nobody keeps or passes it on.
#[cfg(target_os = "macos")]
pub fn is_secret() -> bool {
    use objc2::runtime::AnyObject;
    use objc2_foundation::ns_string;

    let Some(pasteboard) = pasteboard() else {
        return false;
    };
    // SAFETY: `types` takes nothing and returns a list or nothing. `containsObject:` takes one
    // object, here a string, and returns yes or no.
    unsafe {
        let types: *mut AnyObject = objc2::msg_send![pasteboard, types];
        if types.is_null() {
            return false;
        }
        let marks = [
            ns_string!("org.nspasteboard.ConcealedType"),
            ns_string!("org.nspasteboard.TransientType"),
        ];
        marks
            .iter()
            .any(|mark| objc2::msg_send![types, containsObject: *mark])
    }
}

/// On Windows they mark it in the ways that Windows' own clipboard history goes by.
#[cfg(windows)]
fn is_secret() -> bool {
    crate::windows::clipboard::is_private()
}

/// Linux has no such mark that every desktop knows.
#[cfg(not(any(target_os = "macos", windows)))]
fn is_secret() -> bool {
    false
}

#[cfg(target_os = "macos")]
fn pasteboard() -> Option<std::ptr::NonNull<objc2::runtime::AnyObject>> {
    use objc2::runtime::AnyObject;

    // SAFETY: `generalPasteboard` is a class method that takes nothing and returns an object.
    let pasteboard: *mut AnyObject =
        unsafe { objc2::msg_send![objc2::class!(NSPasteboard), generalPasteboard] };
    std::ptr::NonNull::new(pasteboard)
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;

    /// Only looks, so it doesn't disturb what the person running the tests has copied.
    #[test]
    fn the_clipboard_can_be_asked_without_reading_it() {
        let count = change_count();
        assert!(count.is_some_and(|count| count >= 0), "{count:?}");
        // Whatever the answer is, asking must work.
        let _ = is_secret();
    }
}
