//! Notices when something new is copied on this computer.

use gpui::App;
use syncbridge_core::net::MAX_CLIP;

/// Remembers what the clipboard held, so that only what's copied afterwards counts.
pub struct Watch {
    /// How often the clipboard had changed when it was last looked at. Only macOS counts that.
    count: Option<isize>,
    /// The text it held then, if it was read.
    text: Option<String>,
}

impl Watch {
    /// What's on the clipboard right now stays there. It was copied before anyone asked.
    pub fn start(cx: &App) -> Self {
        let count = change_count();
        // Without a count, the text itself has to be compared.
        let text = if count.is_none() { text(cx) } else { None };
        Self { count, text }
    }

    /// The text that was copied since the last call, if any.
    pub fn new_text(&mut self, cx: &App) -> Option<String> {
        let count = change_count();
        if count.is_some() && count == self.count {
            // Nothing was copied, and the clipboard wasn't read to find that out.
            return None;
        }
        self.count = count;
        if is_secret() {
            self.text = None;
            return None;
        }
        let text = text(cx);
        if text == self.text {
            return None;
        }
        self.text = text.clone();
        text.filter(|text| !text.trim().is_empty() && text.len() <= MAX_CLIP)
    }

    /// This app put `text` on the clipboard itself, so it isn't something to send.
    pub fn wrote(&mut self, text: &str) {
        self.text = Some(text.into());
    }
}

fn text(cx: &App) -> Option<String> {
    cx.read_from_clipboard().and_then(|item| item.text())
}

/// How many times the clipboard has changed. Asking this doesn't read what's on it, so macOS
/// has no reason to ask the user about it.
#[cfg(target_os = "macos")]
fn change_count() -> Option<isize> {
    let pasteboard = pasteboard()?;
    // SAFETY: `changeCount` takes nothing and returns an integer, on an object that's not null.
    Some(unsafe { objc2::msg_send![pasteboard, changeCount] })
}

#[cfg(not(target_os = "macos"))]
fn change_count() -> Option<isize> {
    None
}

/// Password managers mark what they copy, so that nobody keeps or passes it on.
#[cfg(target_os = "macos")]
fn is_secret() -> bool {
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

#[cfg(not(target_os = "macos"))]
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
