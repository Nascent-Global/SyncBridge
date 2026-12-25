//! The choices SyncBridge remembers between runs, in a small text file: one per line.

use std::path::{Path, PathBuf};
use std::{fs, io};

use syncbridge_core::folders;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    /// Off means it's only in the menu bar. Only a Mac has a Dock to leave.
    pub show_in_dock: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self { show_in_dock: true }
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
                Some(("show-in-dock", "yes")) => settings.show_in_dock = true,
                Some(("show-in-dock", "no")) => settings.show_in_dock = false,
                _ => {}
            }
        }
        settings
    }

    fn write(&self) -> String {
        let answer = if self.show_in_dock { "yes" } else { "no" };
        format!("show-in-dock {answer}\n")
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
        assert!(Settings::default().show_in_dock);

        let hidden = Settings {
            show_in_dock: false,
        };
        hidden.save_to(&file).unwrap();
        assert_eq!(Settings::load_from(&file), hidden);
        Settings::default().save_to(&file).unwrap();
        assert_eq!(Settings::load_from(&file), Settings::default());

        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn skips_what_it_does_not_know() {
        let text = "something-new 12\n\nshow-in-dock no\nshow-in-dock maybe\n";
        assert!(!Settings::read(text).show_in_dock);
        assert!(Settings::read("show-in-dock\n").show_in_dock);
        assert!(Settings::read("").show_in_dock);
    }
}
