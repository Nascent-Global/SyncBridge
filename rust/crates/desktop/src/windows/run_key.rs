//! Opening SyncBridge when Windows starts: a line under this person's "Run" in the registry, which
//! Windows goes through when they log in. The line being there is what turns it on, as the file is
//! on the other systems (`startup.rs`).
//!
//! Someone can switch such a line off in Windows' own Settings, under Apps, Startup. Windows
//! notes that in a place of its own and leaves the line alone, so that's looked at too.

use std::io;
use std::path::{Path, PathBuf};

use super::registry::Key;
use crate::startup::QUIETLY;

/// Where Windows looks when this person logs in.
const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
/// Where it notes which of those lines someone switched off. Microsoft describes this nowhere:
/// it's what Settings and the Task Manager write, as far as anyone can see.
const SWITCHED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";
const NAME: &str = "SyncBridge";

/// Whether Windows opens SyncBridge by itself, as far as SyncBridge's own line goes. A line for
/// a program that isn't there any more opens nothing.
pub fn is_on() -> bool {
    line().is_some_and(|line| !is_gone(&line))
}

pub fn turn_on(program: &str) -> io::Result<()> {
    Key::open_to_change(RUN)?.set_text(NAME, &command(program)?)
}

pub fn turn_off() -> io::Result<()> {
    Key::open_to_change(RUN)?.remove(NAME)
}

/// If the line still names the place where the app used to be, it names `program` from now on.
/// Never makes a line that wasn't there.
pub fn catch_up(program: &str) -> io::Result<()> {
    if line().is_some_and(|line| is_gone(&line)) {
        turn_on(program)?;
    }
    Ok(())
}

/// Whether someone switched SyncBridge's line off in Windows' Settings. `None` if Windows has
/// noted nothing about it, which is how it is until someone touches that switch.
pub fn is_switched_off() -> Option<bool> {
    let noted = Key::open(SWITCHED).ok()?.bytes(NAME)?;
    is_off(&noted)
}

/// What Windows noted about a line: its first byte is even while the line counts (2), and odd
/// once someone switched it off (3).
fn is_off(noted: &[u8]) -> Option<bool> {
    noted.first().map(|first| first % 2 == 1)
}

fn line() -> Option<String> {
    Key::open(RUN).ok()?.text(NAME).ok()?
}

/// Only if that's certain, and only if the line says where the program is in full.
fn is_gone(line: &str) -> bool {
    let program = program_in(line).map(PathBuf::from);
    program
        .filter(|program| program.is_absolute())
        .is_some_and(|program| is_missing(&program))
}

fn is_missing(program: &Path) -> bool {
    program.try_exists().is_ok_and(|exists| !exists)
}

/// What Windows runs: the program in quotes, because its folder may have spaces in its name, and
/// then how to start. Windows allows no quote in the name of a file, so one that has it is
/// refused: it couldn't be written so that only the program is run.
fn command(program: &str) -> io::Result<String> {
    let breaks_out = |letter: char| letter == '"' || letter.is_control();
    if program.is_empty() || program.chars().any(breaks_out) {
        return Err(io::Error::other(
            "SyncBridge is in a folder whose name can’t be written down",
        ));
    }
    Ok(format!("\"{program}\" {QUIETLY}"))
}

/// The program in such a line: what's in the first quotes, or up to the first space if someone
/// wrote it without.
fn program_in(line: &str) -> Option<String> {
    let line = line.trim_start();
    let program = match line.strip_prefix('"') {
        Some(quoted) => quoted.split_once('"')?.0,
        None => line.split(' ').next()?,
    };
    (!program.is_empty()).then(|| program.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_line_starts_this_program_quietly() {
        let line = command(r"C:\Program Files\Sync Bridge\SyncBridge.exe").unwrap();
        assert_eq!(
            line,
            r#""C:\Program Files\Sync Bridge\SyncBridge.exe" --in-background"#
        );
        // Nothing can be slipped in behind the program's name.
        assert!(command(r#"C:\a" --evil "b.exe"#).is_err());
        // Nor a line of its own.
        assert!(command("C:\\a\nb.exe").is_err());
        assert!(command("").is_err());
    }

    #[test]
    fn reads_the_program_back() {
        let programs = [
            r"C:\Program Files\Sync Bridge\SyncBridge.exe",
            r"C:\Users\zoë\Tom & Jerry's\100%\SyncBridge.exe",
            r"D:\SyncBridge.exe",
        ];
        for program in programs {
            let line = command(program).unwrap();
            assert_eq!(program_in(&line).as_deref(), Some(program));
        }
        // Written by someone else, without quotes.
        assert_eq!(
            program_in(r"C:\Tools\SyncBridge.exe --in-background").as_deref(),
            Some(r"C:\Tools\SyncBridge.exe")
        );
        // Damaged, or nothing at all.
        for line in ["", "   ", r#""C:\cut off"#, r#""" --in-background"#] {
            assert_eq!(program_in(line), None, "{line}");
        }
    }

    #[test]
    fn knows_what_windows_noted_about_the_line() {
        // As Settings writes them: twelve bytes, and the first one says it.
        assert_eq!(is_off(&[2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]), Some(false));
        assert_eq!(is_off(&[3, 0, 0, 0, 9, 9, 9, 9, 9, 9, 9, 9]), Some(true));
        // The Task Manager's way of saying the same.
        assert_eq!(is_off(&[6]), Some(false));
        assert_eq!(is_off(&[7]), Some(true));
        assert_eq!(is_off(&[]), None);
    }

    /// With something that keeps values like the registry does in Windows' place. It's kept
    /// for each thread by itself, so these don't get in each other's way.
    #[cfg(not(windows))]
    #[test]
    fn the_line_being_there_turns_it_on() {
        let folder = std::env::temp_dir().join(format!("syncbridge-run-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let (old, new) = (folder.join("old app"), folder.join("new app"));
        let (old, new) = (old.to_str().unwrap(), new.to_str().unwrap());
        std::fs::write(old, "").unwrap();
        std::fs::write(new, "").unwrap();

        // Turning it off when it's already off is fine, and nothing is made by catching up.
        turn_off().unwrap();
        catch_up(new).unwrap();
        assert!(!is_on());
        assert_eq!(line(), None);

        turn_on(old).unwrap();
        assert!(is_on());
        assert_eq!(line(), Some(format!("\"{old}\" --in-background")));
        // The program in it is still there, so it's right as it is.
        catch_up(new).unwrap();
        assert_eq!(line(), Some(format!("\"{old}\" --in-background")));

        // The app was moved: the line opens nothing, until it's put right.
        std::fs::remove_file(old).unwrap();
        assert!(!is_on());
        catch_up(new).unwrap();
        assert!(is_on());
        assert_eq!(line(), Some(format!("\"{new}\" --in-background")));

        turn_off().unwrap();
        assert!(!is_on());
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[cfg(not(windows))]
    #[test]
    fn reads_whether_someone_switched_it_off_in_settings() {
        assert_eq!(is_switched_off(), None);
        super::super::pretend::put(SWITCHED, NAME, 3, &[3, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8]);
        assert_eq!(is_switched_off(), Some(true));
        super::super::pretend::put(SWITCHED, NAME, 3, &[2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(is_switched_off(), Some(false));
    }
}
