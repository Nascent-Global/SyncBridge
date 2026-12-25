//! The choices SyncBridge remembers between runs, in a small text file: one per line.

use std::path::{Path, PathBuf};
use std::{fs, io};

use syncbridge_core::folders;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    /// Whether what's copied here goes to the phone, and what the phone sends lands on this
    /// computer's clipboard.
    pub sync_clipboard: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            sync_clipboard: true,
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
        for line in text.lines() {
            match line.trim().split_once(' ') {
                Some(("sync-clipboard", "yes")) => settings.sync_clipboard = true,
                Some(("sync-clipboard", "no")) => settings.sync_clipboard = false,
                _ => {}
            }
        }
        settings
    }

    fn write(&self) -> String {
        let answer = if self.sync_clipboard { "yes" } else { "no" };
        format!("sync-clipboard {answer}\n")
    }
}

fn file() -> io::Result<PathBuf> {
    Ok(folders::data()?.join("settings"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remembers_the_choices() {
        let folder =
            std::env::temp_dir().join(format!("syncbridge-settings-{}", std::process::id()));
        let file = folder.join("settings");

        // Nothing was chosen yet.
        assert_eq!(Settings::load_from(&file), Settings::default());
        assert!(Settings::default().sync_clipboard);

        let off = Settings {
            sync_clipboard: false,
        };
        off.save_to(&file).unwrap();
        assert_eq!(Settings::load_from(&file), off);
        Settings::default().save_to(&file).unwrap();
        assert_eq!(Settings::load_from(&file), Settings::default());

        fs::remove_dir_all(folder).unwrap();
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
