//! The choices SyncBridge remembers between runs, in a small text file: one per line.

use std::path::{Path, PathBuf};
use std::{fs, io};

use syncbridge_core::folders;
use syncbridge_core::net::Fingerprint;

use crate::theme::{Colour, Look};

/// How many phones are remembered. Only one is connected at a time, so this is for a household whose
/// phones take turns, or someone's old and new one. It isn't more, because each is a choice
/// that still counts.
const MOST_PHONES: usize = 5;

/// What one phone may do here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Allowed {
    /// Its files are taken without a question.
    pub take_without_asking: bool,
    /// It may move the pointer, click, scroll, turn slides and type.
    pub let_phone_control: bool,
}

impl Allowed {
    /// Without a phone there's nobody to allow anything.
    pub const NOTHING: Self = Self {
        take_without_asking: false,
        let_phone_control: false,
    };
}

/// What a phone has that nobody chose anything for. Everything is on from the start, as the owner
/// ruled: pairing is the yes. Its files are taken without a question, and it may use the remote,
/// for which macOS asks for Accessibility on top. Either can be switched off for it.
impl Default for Allowed {
    fn default() -> Self {
        Self {
            take_without_asking: true,
            let_phone_control: true,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settings {
    /// Whether what's copied here goes to the phone, and what the phone sends lands on this
    /// computer's clipboard.
    pub sync_clipboard: bool,
    /// Whether the phone's notifications are shown on this computer.
    pub show_alerts: bool,
    /// What each phone was allowed, also while it isn't connected: the one that was changed last
    /// comes first. A phone is written down by its fingerprint, which pairing proves, so another
    /// one never gets what it was allowed. One that has what every phone starts with isn't in here.
    phones: Vec<(Fingerprint, Allowed)>,
    /// macOS was asked to let SyncBridge control this computer. It only shows its question once.
    pub asked_for_control: bool,
    /// Permissions was shown over the window after the first pairing, as it used to be.
    pub saw_permissions: bool,
    /// Someone said "Done" to the first start: the page with everything this computer has to
    /// allow, which comes once before the code to scan.
    pub saw_first_start: bool,
    /// Whether it was said once that SyncBridge started with the computer, and once that it's
    /// still running after its window was closed.
    pub saw_start_hint: bool,
    pub saw_close_hint: bool,
    /// On Linux: ufw was asked to let SyncBridge through, and it said that it did. ufw tells
    /// nobody but an administrator what it lets in, so this is all there is to go by.
    pub firewall_lets_in: bool,
    /// Which look the app is drawn in. It's this computer's choice, and no phone's. `None` in a
    /// file from before there was a choice, and without a file: then `theme::start` decides.
    pub look: Option<Look>,
    /// The colours of the Material look. They're remembered while the look is Classic too.
    pub colour: Colour,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            sync_clipboard: true,
            show_alerts: true,
            phones: Vec::new(),
            asked_for_control: false,
            saw_permissions: false,
            saw_first_start: false,
            saw_start_hint: false,
            saw_close_hint: false,
            firewall_lets_in: false,
            look: None,
            colour: Colour::SoftViolet,
        }
    }
}

impl Settings {
    /// What was chosen before. Anything that can't be read is as it was on the first day.
    pub fn load() -> Self {
        file()
            .map(|file| Self::load_from(&file))
            .unwrap_or_default()
    }

    pub fn save(&self) -> io::Result<()> {
        self.save_to(&file()?)
    }

    /// Whether any choices were ever kept on this computer.
    pub fn are_kept() -> bool {
        file().is_ok_and(|file| file.exists())
    }

    /// What this phone was allowed before. One that isn't known has what every phone starts with.
    pub fn allowed(&self, phone: Fingerprint) -> Allowed {
        let known = self.phones.iter().find(|(one, _)| *one == phone);
        known.map(|(_, allowed)| *allowed).unwrap_or_default()
    }

    /// Remembers what this phone is allowed, in place of what it was before.
    pub fn allow(&mut self, phone: Fingerprint, allowed: Allowed) {
        self.phones.retain(|(one, _)| *one != phone);
        if allowed != Allowed::default() {
            self.phones.insert(0, (phone, allowed));
            self.phones.truncate(MOST_PHONES);
        }
    }

    /// Changes one of the choices for this phone.
    fn change(&mut self, phone: Fingerprint, change: impl FnOnce(&mut Allowed)) {
        let mut allowed = self.allowed(phone);
        change(&mut allowed);
        self.allow(phone, allowed);
    }

    fn load_from(file: &Path) -> Self {
        fs::read_to_string(file)
            .map(|text| Self::read(&text))
            .unwrap_or_default()
    }

    /// Writes a new file and swaps it in, so a crash can't leave half of one.
    fn save_to(&self, file: &Path) -> io::Result<()> {
        if let Some(folder) = file.parent() {
            fs::create_dir_all(folder)?;
        }
        let new = file.with_extension("new");
        fs::write(&new, self.write())?;
        fs::rename(new, file)
    }

    /// Lines it doesn't know are skipped, so a file from a newer version still works.
    fn read(text: &str) -> Self {
        let mut settings = Self::default();
        let mut phones = Vec::new();
        for line in text.lines() {
            match line.trim().split_once(' ') {
                Some(("sync-clipboard", "yes")) => settings.sync_clipboard = true,
                Some(("sync-clipboard", "no")) => settings.sync_clipboard = false,
                Some(("show-alerts", "yes")) => settings.show_alerts = true,
                Some(("show-alerts", "no")) => settings.show_alerts = false,
                Some(("allowed", line)) => phones.extend(read_phone(line)),
                // From before there was one line for each phone. Then these two named one. Even
                // earlier there was a plain "yes", and nobody knows which phone that was meant
                // for, so it counts for none. By now every phone starts with it.
                Some(("take-without-asking", phone)) => {
                    if let Ok(phone) = phone.parse() {
                        settings.change(phone, |allowed| allowed.take_without_asking = true);
                    }
                }
                // That's what every phone starts with now, so there's nothing to write down.
                Some(("let-phone-control", _)) => {}
                Some(("asked-for-control", "yes")) => settings.asked_for_control = true,
                Some(("asked-for-control", "no")) => settings.asked_for_control = false,
                Some(("saw-permissions", "yes")) => settings.saw_permissions = true,
                Some(("saw-permissions", "no")) => settings.saw_permissions = false,
                Some(("saw-first-start", answer)) => settings.saw_first_start = answer == "yes",
                Some(("saw-start-hint", answer)) => settings.saw_start_hint = answer == "yes",
                Some(("saw-close-hint", answer)) => settings.saw_close_hint = answer == "yes",
                Some(("firewall-lets-in", answer)) => settings.firewall_lets_in = answer == "yes",
                // A word that isn't known leaves what was there.
                Some(("theme", look)) => settings.look = Look::from_word(look).or(settings.look),
                Some(("colour", colour)) => {
                    settings.colour = Colour::from_word(colour).unwrap_or(settings.colour);
                }
                _ => {}
            }
        }
        // The first line is the latest one, so that goes in last.
        for (phone, allowed) in phones.into_iter().rev() {
            settings.allow(phone, allowed);
        }
        settings
    }

    fn write(&self) -> String {
        let answer = |on: bool| if on { "yes" } else { "no" };
        let phones: String = self.phones.iter().map(write_phone).collect();
        // Nothing is written for a look that nobody decided on yet.
        let look = self.look.map(|look| format!("theme {}\n", look.word()));
        format!(
            "sync-clipboard {}\nshow-alerts {}\nasked-for-control {}\nsaw-permissions {}\n\
             saw-first-start {}\nsaw-start-hint {}\nsaw-close-hint {}\nfirewall-lets-in {}\n\
             {}colour {}\n{phones}",
            answer(self.sync_clipboard),
            answer(self.show_alerts),
            answer(self.asked_for_control),
            answer(self.saw_permissions),
            answer(self.saw_first_start),
            answer(self.saw_start_hint),
            answer(self.saw_close_hint),
            answer(self.firewall_lets_in),
            look.unwrap_or_default(),
            self.colour.word(),
        )
    }
}

const TAKE: &str = "take-without-asking";
const NO_CONTROL: &str = "phone-control-off";

/// What a line says that has the fingerprint and no word after it: the phone's files ask first,
/// and it may use the remote. That's what the words always meant, so a phone that was written
/// down before everything started switched on keeps what it had: only one that says
/// `take-without-asking` has its files taken without a question.
const NO_WORDS: Allowed = Allowed {
    take_without_asking: false,
    let_phone_control: true,
};

/// One phone's line: its fingerprint, `take-without-asking` if its files are taken without a
/// question, and `phone-control-off` if someone switched the remote off for it. Only a phone
/// that differs from what every phone starts with has a line (`Settings::allow`), so one whose
/// files ask first is written down, by a line without `take-without-asking`.
fn write_phone((phone, allowed): &(Fingerprint, Allowed)) -> String {
    let choices = [
        (TAKE, allowed.take_without_asking),
        (NO_CONTROL, !allowed.let_phone_control),
    ];
    let choices = choices.iter().filter(|(_, on)| *on);
    let choices: String = choices.map(|(name, _)| format!(" {name}")).collect();
    format!("allowed {phone}{choices}\n")
}

fn read_phone(line: &str) -> Option<(Fingerprint, Allowed)> {
    let mut words = line.split_whitespace();
    let phone = words.next()?.parse().ok()?;
    let mut allowed = NO_WORDS;
    for word in words {
        match word {
            TAKE => allowed.take_without_asking = true,
            NO_CONTROL => allowed.let_phone_control = false,
            _ => {}
        }
    }
    Some((phone, allowed))
}

fn file() -> io::Result<PathBuf> {
    Ok(folders::data()?.join("settings"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What a phone starts with: everything.
    const AT_FIRST: Allowed = Allowed {
        take_without_asking: true,
        let_phone_control: true,
    };
    /// Someone switched "Take files without asking" off for it.
    const ASKS: Allowed = Allowed {
        take_without_asking: false,
        let_phone_control: true,
    };
    /// Its files are taken, and someone switched the remote off for it.
    const TAKES: Allowed = Allowed {
        take_without_asking: true,
        let_phone_control: false,
    };
    /// Someone switched both off for it.
    const NEITHER: Allowed = Allowed {
        take_without_asking: false,
        let_phone_control: false,
    };

    fn phone(number: u8) -> Fingerprint {
        format!("{number:02x}").repeat(32).parse().unwrap()
    }

    #[test]
    fn each_phone_has_its_own_choices() {
        let mut settings = Settings::default();
        settings.allow(phone(1), ASKS);
        settings.allow(phone(2), TAKES);
        settings.allow(phone(4), NEITHER);
        let settings_again = Settings::read(&settings.write());
        assert_eq!(settings_again, settings);
        assert_eq!(settings.allowed(phone(1)), ASKS);
        assert_eq!(settings.allowed(phone(2)), TAKES);
        assert_eq!(settings.allowed(phone(4)), NEITHER);
        // One that was never here: its files are taken, and it may use the remote.
        assert_eq!(settings.allowed(phone(3)), AT_FIRST);
        assert_eq!(Allowed::default(), AT_FIRST);
        assert!(AT_FIRST.take_without_asking && AT_FIRST.let_phone_control);

        // Back to what every phone starts with, nothing about it stays in the file.
        settings.allow(phone(1), AT_FIRST);
        assert_eq!(settings.allowed(phone(1)), AT_FIRST);
        assert!(!settings.write().contains(&phone(1).to_string()));
        assert_eq!(settings.allowed(phone(2)), TAKES);
    }

    #[test]
    fn what_was_switched_off_for_a_phone_is_written_down_and_stays_off() {
        let again = |settings: &Settings| Settings::read(&settings.write());
        for off in [ASKS, TAKES, NEITHER] {
            let mut settings = Settings::default();
            settings.allow(phone(1), off);
            // It's in the file, or the next start would switch it back on.
            assert!(settings.write().contains(&phone(1).to_string()), "{off:?}");
            assert_eq!(again(&settings).allowed(phone(1)), off);
            // Also after the file was read and written once more.
            assert_eq!(again(&again(&settings)).allowed(phone(1)), off);
        }
        // "Take files without asking" switched off is a line without that word.
        let mut settings = Settings::default();
        settings.allow(phone(1), ASKS);
        assert!(
            settings
                .write()
                .ends_with(&format!("allowed {}\n", phone(1)))
        );
    }

    #[test]
    fn a_phone_that_was_written_down_before_keeps_what_it_had() {
        // From before everything started switched on. Its files asked first then, and they
        // still do: someone only switched the remote off for it.
        let old = format!("allowed {} phone-control-off\n", phone(1));
        assert_eq!(Settings::read(&old).allowed(phone(1)), NEITHER);
        let old = format!(
            "allowed {} take-without-asking phone-control-off\n",
            phone(1)
        );
        assert_eq!(Settings::read(&old).allowed(phone(1)), TAKES);
        // Someone switched taking on for it then. That's what every phone starts with now.
        let old = format!("allowed {} take-without-asking\n", phone(1));
        let read = Settings::read(&old);
        assert_eq!(read.allowed(phone(1)), AT_FIRST);
        assert!(read.phones.is_empty());
        // One that wasn't in the file gets what every phone starts with now.
        assert_eq!(Settings::read(&old).allowed(phone(2)), AT_FIRST);
        assert_eq!(
            Settings::read("sync-clipboard yes\n").allowed(phone(1)),
            AT_FIRST
        );
    }

    #[test]
    fn only_a_few_phones_are_remembered() {
        let mut settings = Settings::default();
        let count = MOST_PHONES as u8 + 2;
        for number in 1..=count {
            settings.allow(phone(number), NEITHER);
        }
        let known = |settings: &Settings| -> Vec<bool> {
            let all = (1..=count).map(|number| settings.allowed(phone(number)) == NEITHER);
            all.collect()
        };
        // The ones that were changed longest ago are gone.
        assert_eq!(
            known(&settings),
            [false, false, true, true, true, true, true]
        );
        // Also from a file with too many lines in it.
        let long: String = (1..=count)
            .rev()
            .map(|number| write_phone(&(phone(number), NEITHER)))
            .collect();
        assert_eq!(known(&Settings::read(&long)), known(&settings));
    }

    #[test]
    fn an_old_yes_only_counts_with_a_name() {
        let old = Settings::read("take-without-asking yes\nlet-phone-control yes\n");
        assert!(old.phones.is_empty());
        // The version after that named one phone for each.
        let named = |take, control| {
            let (take, control) = (phone(take), phone(control));
            Settings::read(&format!(
                "take-without-asking {take}\nlet-phone-control {control}\n"
            ))
        };
        // Each of them has what every phone starts with now, the named one and any other, and
        // nothing is written down for them.
        assert_eq!(named(1, 1).allowed(phone(1)), AT_FIRST);
        assert_eq!(named(1, 2).allowed(phone(1)), AT_FIRST);
        assert_eq!(named(1, 2).allowed(phone(2)), AT_FIRST);
        assert!(named(1, 2).phones.is_empty());
        // Half a line, or something else in it, allows nothing.
        for line in [
            "allowed",
            "allowed yes take-without-asking",
            "allowed abab phone-control-off",
        ] {
            assert!(Settings::read(line).phones.is_empty(), "{line}");
        }
    }

    #[test]
    fn remembers_the_choices() {
        let folder =
            std::env::temp_dir().join(format!("syncbridge-settings-{}", std::process::id()));
        let file = folder.join("settings");

        // Nothing was chosen yet.
        assert_eq!(Settings::load_from(&file), Settings::default());
        assert!(Settings::default().sync_clipboard);
        assert!(Settings::default().phones.is_empty());

        let mut off = Settings {
            sync_clipboard: false,
            show_alerts: false,
            phones: Vec::new(),
            asked_for_control: true,
            saw_permissions: true,
            saw_first_start: true,
            saw_start_hint: true,
            saw_close_hint: false,
            firewall_lets_in: true,
            look: Some(Look::Material),
            colour: Colour::Plum,
        };
        off.allow(phone(1), ASKS);
        off.allow(phone(2), TAKES);
        off.save_to(&file).unwrap();
        assert_eq!(Settings::load_from(&file), off);
        Settings::default().save_to(&file).unwrap();
        assert_eq!(Settings::load_from(&file), Settings::default());

        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn remembers_the_look_and_its_colours() {
        for look in [None, Some(Look::Classic), Some(Look::Material)] {
            for colour in Colour::ALL {
                let settings = Settings {
                    look,
                    colour,
                    ..Settings::default()
                };
                assert_eq!(Settings::read(&settings.write()), settings);
            }
        }
        // A file from before there was a choice still loads, and says nothing about the look,
        // so that `theme::start` can tell it was never chosen.
        let old = "sync-clipboard no\nshow-alerts yes\nasked-for-control yes\nsaw-permissions yes\n\
                   saw-start-hint no\nsaw-close-hint yes\n";
        let read = Settings::read(old);
        assert_eq!((read.look, read.colour), (None, Colour::SoftViolet));
        assert!(!read.sync_clipboard && read.saw_permissions && read.saw_close_hint);
        // And writing it again for something else decides nothing about the look.
        assert!(!read.write().contains("theme"));

        // Words nobody knows change nothing, wherever they stand.
        let read = Settings::read("theme material\ncolour indigo\ntheme glass\ncolour teal\n");
        assert_eq!(
            (read.look, read.colour),
            (Some(Look::Material), Colour::Indigo)
        );
        let read = Settings::read("theme\ncolour\ntheme \ncolour  plum\n");
        assert_eq!((read.look, read.colour), (None, Colour::SoftViolet));
    }

    #[test]
    fn skips_what_it_does_not_know() {
        // "show-in-dock" was a choice once. Now the Dock follows the window.
        let text = "something-new 12\n\nshow-in-dock no\nsync-clipboard no\nsync-clipboard maybe\n";
        assert!(!Settings::read(text).sync_clipboard);
        assert!(Settings::read("sync-clipboard\n").sync_clipboard);
        assert!(Settings::read("").sync_clipboard);
    }
}
