//! "What you can do": every feature with one sentence about where it is, for someone who looks for
//! it. A line that has a place in this window leads there.

use crate::screens::Screen;

pub struct Ability {
    pub name: &'static str,
    pub how: &'static str,
    /// Where pressing it goes.
    at: Option<Screen>,
}

impl Ability {
    /// The screen that pressing it opens. Without a phone there's none of them, and the choices
    /// about it aren't in Settings either.
    pub fn leads_to(&self, has_phone: bool) -> Option<Screen> {
        self.at.filter(|_| has_phone)
    }
}

const fn there(name: &'static str, how: &'static str, at: Screen) -> Ability {
    Ability {
        name,
        how,
        at: Some(at),
    }
}

const fn elsewhere(name: &'static str, how: &'static str) -> Ability {
    Ability {
        name,
        how,
        at: None,
    }
}

/// `in_finder` says that this runs as an app, and only then the Finder knows about it. `has_icon`
/// says that SyncBridge's icon can be seen, in the menu bar or the system tray.
pub fn all(in_finder: bool, has_icon: bool, has_phone: bool) -> Vec<Ability> {
    let is_mac = cfg!(target_os = "macos");
    let mut all = vec![there(
        "Send files and folders to the phone",
        "Drop them on the window, or press “Choose files”",
        Screen::Files,
    )];
    if in_finder {
        all.push(elsewhere(
            "Send from the Finder",
            "Right-click a file and choose “Send to phone”, use “Open With” or the Share menu, or \
             drop it on SyncBridge in the Dock",
        ));
    }
    if has_icon {
        all.push(elsewhere(
            if is_mac {
                "Send from the menu bar"
            } else {
                "Send from the icon’s menu"
            },
            // On a Mac and on Windows a click opens the panel, and the menu is on a right-click.
            if is_mac || cfg!(windows) {
                "Click SyncBridge’s icon, and drop them on the panel or press “Choose files”"
            } else {
                "Click SyncBridge’s icon and choose “Send files…”"
            },
        ));
    }
    all.extend([
        there(
            "Get files from the phone",
            "They ask first, and are saved in Downloads/SyncBridge",
            Screen::Files,
        ),
        there(
            "Take files without asking",
            "A switch in Settings, for this phone only",
            Screen::Settings,
        ),
        there(
            "Copy here, paste there",
            "Copied text and links go both ways. The phone sends while SyncBridge is open on it",
            Screen::Clipboard,
        ),
        there(
            "Open a web address from the phone",
            "Press “Open” on its card",
            Screen::Clipboard,
        ),
        there(
            "See the phone’s notifications",
            "They’re listed, and shown like this computer’s own",
            Screen::Notifications,
        ),
    ]);
    if crate::remote::WORKS_HERE {
        all.push(there(
            "Use the phone as a trackpad and keyboard, and to turn slides",
            "Allow it once. Press Esc twice to stop it",
            Screen::Remote,
        ));
    }
    all.extend([
        elsewhere("Close the window", closing(is_mac, has_icon)),
        elsewhere("Use the keyboard", keys(is_mac, has_phone)),
    ]);
    all
}

/// What closing the window does. It's the same decision as `background::set_can_hide`.
fn closing(is_mac: bool, has_icon: bool) -> &'static str {
    match (is_mac, has_icon) {
        (true, true) => "SyncBridge goes on in the menu bar, and files keep arriving",
        (true, false) => "SyncBridge goes on in the Dock, and files keep arriving",
        (false, true) => "SyncBridge goes on beside the clock, and files keep arriving",
        (false, false) => {
            "SyncBridge quits, because this desktop has no place for an icon to bring it back with"
        }
    }
}

/// The keys for the screens do nothing without a phone, like their grey lines in the menu
/// (`background::can_open`), so then they're only promised for later.
fn keys(is_mac: bool, has_phone: bool) -> &'static str {
    match (is_mac, has_phone) {
        (true, true) => {
            "Tab and Enter reach everything. ⌘1 to ⌘4 open the screens, ⌘, opens Settings, ⌘W \
             closes the window"
        }
        (true, false) => {
            "Tab and Enter reach everything. ⌘, opens Settings, ⌘W closes the window. Once a phone \
             is connected, ⌘1 to ⌘4 open its screens"
        }
        (false, true) => {
            "Tab and Enter reach everything. Ctrl with 1 to 4 opens the screens, Ctrl with the \
             comma opens Settings, Ctrl+W closes the window"
        }
        (false, false) => {
            "Tab and Enter reach everything. Ctrl with the comma opens Settings, Ctrl+W closes the \
             window. Once a phone is connected, Ctrl with 1 to 4 opens its screens"
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_only_what_is_there() {
        let has = |in_finder, has_icon, words: &str| {
            let all = all(in_finder, has_icon, true);
            all.iter().any(|one| one.name.contains(words))
        };
        assert!(has(true, true, "Finder") && !has(false, true, "Finder"));
        assert!(has(false, true, "Send from the") && !has(false, false, "Send from the"));
        // Every screen that does something is named.
        for screen in Screen::FEATURES {
            let is_named = all(true, true, true)
                .iter()
                .any(|one| one.at == Some(screen));
            assert_eq!(
                is_named,
                screen != Screen::Remote || crate::remote::WORKS_HERE
            );
        }
    }

    #[test]
    fn closing_is_only_harmless_where_there_is_a_way_back() {
        assert!(closing(true, true).contains("in the menu bar"));
        assert!(closing(true, false).contains("in the Dock"));
        assert!(closing(false, true).contains("beside the clock"));
        // On Linux without a tray, closing the window ends it.
        assert!(closing(false, false).starts_with("SyncBridge quits"));
    }

    #[test]
    fn nothing_leads_to_a_screen_that_is_not_there() {
        let leads = |has_phone| {
            let all = all(true, true, true);
            all.iter().any(|one| one.leads_to(has_phone).is_some())
        };
        assert!(leads(true) && !leads(false));
    }

    #[test]
    fn the_keys_for_the_screens_wait_for_a_phone() {
        for (is_mac, screens) in [(true, "⌘1 to ⌘4"), (false, "Ctrl with 1 to 4")] {
            let before = |has_phone| {
                let words = keys(is_mac, has_phone);
                words.split(screens).next().unwrap_or_default().to_string()
            };
            assert!(keys(is_mac, true).contains(screens) && keys(is_mac, false).contains(screens));
            assert!(before(false).contains("Once a phone is connected"));
            assert!(!before(true).contains("Once a phone"));
        }
        // The page has the sentence that goes with how things are.
        let says = |has_phone| all(true, true, has_phone).pop().map(|one| one.how);
        assert_ne!(says(true), says(false));
    }
}
