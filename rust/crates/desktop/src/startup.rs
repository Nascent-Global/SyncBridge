//! Opening SyncBridge when the computer starts.
//!
//! The system does the opening: macOS reads a LaunchAgent, and a Linux desktop reads an autostart
//! entry. Each is one small file, and the file being there is what turns it on. Nothing about it
//! is remembered anywhere else, so the switch always shows what's really set.
//!
//! Windows reads a line in the registry instead (`windows/run_key.rs`), and it's the same there:
//! the line being there turns it on.

// Windows has no such file, so what writes and reads one isn't used there.
#![cfg_attr(windows, allow(dead_code))]

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// The system adds this when it starts the app, and then no window opens.
pub const QUIETLY: &str = "--in-background";

/// What someone reads who starts SyncBridge where there's no desktop at all, as over a remote
/// shell. It can't ask about a file with nobody to see the question, so it says so and stops.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub const NO_DESKTOP: [&str; 2] = [
    "SyncBridge needs a desktop to run on, and found none.",
    "Start it from your desktop session.",
];

/// Whether there's a desktop to put a window or an icon on: Linux names the one that's running
/// in one of two places, and `wayland` and `x11` say whether each is filled in.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub fn has_desktop(wayland: bool, x11: bool) -> bool {
    wayland || x11
}

/// Whether the system opens SyncBridge by itself. An entry for a program that isn't there any more
/// opens nothing.
pub fn is_on() -> bool {
    #[cfg(windows)]
    return crate::windows::run_key::is_on();
    #[cfg(not(windows))]
    entry().is_ok_and(|entry| works(&entry))
}

/// Where the system's own entry is, or would be.
#[cfg(target_os = "macos")]
pub fn place() -> Option<PathBuf> {
    entry().ok()
}

/// Called when the app starts. If the entry still names the place where the app used to be, it
/// names this one from now on. A program that's being worked on leaves the entry alone.
pub fn catch_up() {
    if cfg!(debug_assertions) {
        return;
    }
    // If it can't be written, the switch shows that it's off.
    #[cfg(windows)]
    let _ = this_program().and_then(|program| crate::windows::run_key::catch_up(&program));
    #[cfg(not(windows))]
    let _ = entry().and_then(|entry| correct(&entry, &this_program()?));
}

/// It takes effect the next time the computer starts, or the next time someone logs in.
pub fn set(on: bool) -> io::Result<()> {
    #[cfg(windows)]
    return if on {
        crate::windows::run_key::turn_on(&this_program()?)
    } else {
        crate::windows::run_key::turn_off()
    };
    #[cfg(not(windows))]
    {
        let entry = entry()?;
        if !on {
            return remove(&entry);
        }
        write(&entry, &this_program()?)
    }
}

/// Where this program is right now.
fn this_program() -> io::Result<String> {
    let cannot = || io::Error::other("SyncBridge is in a folder whose name can’t be written down");
    let program = std::env::current_exe()?;
    let program = program.into_os_string().into_string();
    program
        .ok()
        .filter(|program| can_be_written(program))
        .ok_or_else(cannot)
}

/// Whether the place of a program can go into an entry. A line break in it, or anything else that
/// isn't a letter to read, would be a line of its own there, and the system would take it for one.
fn can_be_written(program: &str) -> bool {
    !program.chars().any(char::is_control)
}

/// Whether the entry is there, and so is the program in it. An entry that someone wrote in a way
/// this doesn't understand counts as working.
fn works(entry: &Path) -> bool {
    match fs::read_to_string(entry) {
        Ok(text) => !program_in(&text).is_some_and(|program| is_gone(&program)),
        Err(_) => entry.exists(),
    }
}

/// Writes `program` into the entry, if the one in it is gone. Never makes an entry.
fn correct(entry: &Path, program: &str) -> io::Result<()> {
    let text = fs::read_to_string(entry)?;
    if !can_be_written(program) {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    if program_in(&text).is_some_and(|program| is_gone(&program)) {
        // Unlike `fs::write`, this fails if the entry was taken away just now.
        let mut entry = fs::OpenOptions::new()
            .write(true)
            .truncate(true)
            .open(entry)?;
        entry.write_all(words(program).as_bytes())?;
    }
    Ok(())
}

/// Only if that's certain. A folder that can't be looked into may still have it.
fn is_gone(program: &Path) -> bool {
    program.try_exists().is_ok_and(|exists| !exists)
}

/// The program that an entry starts. `None` if it doesn't say where that is in full.
fn program_in(text: &str) -> Option<PathBuf> {
    let program = if cfg!(target_os = "macos") {
        program_in_launch_agent(text)
    } else {
        program_in_autostart_entry(text)
    };
    program.map(PathBuf::from).filter(|path| path.is_absolute())
}

fn write(entry: &Path, program: &str) -> io::Result<()> {
    if !can_be_written(program) {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    if let Some(folder) = entry.parent() {
        fs::create_dir_all(folder)?;
    }
    fs::write(entry, words(program))
}

/// What the entry says on this system.
fn words(program: &str) -> String {
    if cfg!(target_os = "macos") {
        launch_agent(program)
    } else {
        autostart_entry(program)
    }
}

fn remove(entry: &Path) -> io::Result<()> {
    match fs::remove_file(entry) {
        // It was already off.
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        result => result,
    }
}

#[cfg(target_os = "macos")]
fn entry() -> io::Result<PathBuf> {
    Ok(home()?.join("Library/LaunchAgents/com.nascent.syncbridge.plist"))
}

#[cfg(not(target_os = "macos"))]
fn entry() -> io::Result<PathBuf> {
    let settings = match std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from) {
        Some(folder) if folder.is_absolute() => folder,
        _ => home()?.join(".config"),
    };
    Ok(settings.join("autostart/syncbridge.desktop"))
}

fn home() -> io::Result<PathBuf> {
    std::env::home_dir().ok_or_else(|| io::Error::other("This account has no home folder"))
}

/// What macOS reads when someone logs in. It starts the program once, and doesn't bring it back
/// after it's quit.
fn launch_agent(program: &str) -> String {
    let program = program
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key><string>com.nascent.syncbridge</string>
  <key>ProgramArguments</key>
  <array>
    <string>{program}</string>
    <string>{QUIETLY}</string>
  </array>
  <key>RunAtLoad</key><true/>
  <key>ProcessType</key><string>Interactive</string>
  <key>LimitLoadToSessionType</key><string>Aqua</string>
</dict>
</plist>
"#
    )
}

/// The program in what `launch_agent` wrote: the first of the arguments.
fn program_in_launch_agent(text: &str) -> Option<String> {
    let (_, arguments) = text.split_once("<key>ProgramArguments</key>")?;
    let (arguments, _) = arguments.split_once("</array>")?;
    let (_, program) = arguments.split_once("<string>")?;
    let (program, _) = program.split_once("</string>")?;
    // The last one last, or "&amp;lt;" would become "<".
    let program = program
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&");
    Some(program)
}

/// What a Linux desktop reads when someone logs in.
fn autostart_entry(program: &str) -> String {
    // Inside quotes, these four need a backslash. The file then wants every backslash doubled,
    // and a percent sign would otherwise start a placeholder.
    let mut quoted = String::new();
    for letter in program.chars() {
        match letter {
            '"' | '`' | '$' => quoted.extend(['\\', '\\', letter]),
            '\\' => quoted += r"\\\\",
            '%' => quoted += "%%",
            letter => quoted.push(letter),
        }
    }
    format!(
        "[Desktop Entry]\n\
         Type=Application\n\
         Name=SyncBridge\n\
         Comment=Connect your phone and desktop\n\
         Exec=\"{quoted}\" {QUIETLY}\n\
         Icon=com.nascent.syncbridge\n\
         Terminal=false\n"
    )
}

/// The program in what `autostart_entry` wrote: the first part of the `Exec` line.
fn program_in_autostart_entry(text: &str) -> Option<String> {
    let line = text.lines().find_map(|line| line.strip_prefix("Exec="))?;
    // The same two steps as when it was written, the other way round. First the file's own
    // backslashes.
    let mut command = String::new();
    let mut letters = line.trim().chars();
    while let Some(letter) = letters.next() {
        command.push(match letter {
            '\\' => match letters.next()? {
                's' => ' ',
                '\\' => '\\',
                // Nothing that belongs in the name of a program.
                _ => return None,
            },
            letter => letter,
        });
    }
    // Then the quotes, and the percent signs.
    let is_quoted = command.starts_with('"');
    let mut program = String::new();
    let mut letters = command.chars().skip(usize::from(is_quoted));
    loop {
        match letters.next() {
            Some('"') if is_quoted => return Some(program),
            Some(' ') | None if !is_quoted => return Some(program),
            Some('\\') if is_quoted => program.push(letters.next()?),
            // Two stand for one. Alone, it's a place for something else.
            Some('%') if letters.next() == Some('%') => program.push('%'),
            Some('%') | None => return None,
            Some(letter) => program.push(letter),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn without_a_desktop_it_says_so_and_stops() {
        assert!(has_desktop(true, false) && has_desktop(false, true) && has_desktop(true, true));
        assert!(!has_desktop(false, false));
        assert_eq!(
            NO_DESKTOP,
            [
                "SyncBridge needs a desktop to run on, and found none.",
                "Start it from your desktop session.",
            ]
        );
    }

    #[test]
    fn the_launch_agent_starts_this_program_quietly() {
        let text = launch_agent("/Applications/Tom & <Jerry>/SyncBridge.app/Contents/MacOS/app");
        let program = "<string>/Applications/Tom &amp; &lt;Jerry&gt;/SyncBridge.app/Contents/MacOS/app</string>";
        assert!(text.contains(program), "{text}");
        assert!(text.contains("<string>--in-background</string>"), "{text}");
        assert!(text.contains("<key>RunAtLoad</key><true/>"), "{text}");
        assert!(text.contains("<key>Label</key><string>com.nascent.syncbridge</string>"));
    }

    #[test]
    fn the_autostart_entry_starts_this_program_quietly() {
        let text = autostart_entry("/opt/sync bridge/syncbridge-desktop");
        assert!(text.starts_with("[Desktop Entry]\nType=Application\n"));
        let line = "\nExec=\"/opt/sync bridge/syncbridge-desktop\" --in-background\n";
        assert!(text.contains(line), "{text}");

        // Names that would otherwise mean something to the desktop.
        let text = autostart_entry(r#"/a"b/$c/100%/d\e"#);
        let line = r#"Exec="/a\\"b/\\$c/100%%/d\\\\e" --in-background"#;
        assert!(text.contains(line), "{text}");
    }

    #[test]
    fn a_place_with_a_line_break_in_it_is_never_written() {
        assert!(can_be_written("/opt/sync bridge/zoë’s/syncbridge-desktop"));
        let breaks = [
            "/opt/a\nExec=/bin/other",
            "/opt/a\rb",
            "/opt/a\tb",
            "/opt/a\0b",
            "/opt/a\u{1b}[b",
            "/opt/a\u{85}b",
        ];
        let folder = std::env::temp_dir().join(format!("syncbridge-break-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        let entry = folder.join("entry");
        for program in breaks {
            assert!(!can_be_written(program), "{program:?}");
            // Neither a new entry nor one that's there gets it.
            assert!(write(&entry, program).is_err(), "{program:?}");
            assert!(!entry.exists());
        }
        fs::write(&entry, autostart_entry("/gone/from/here")).unwrap();
        let before = fs::read_to_string(&entry).unwrap();
        assert!(correct(&entry, breaks[0]).is_err());
        assert_eq!(fs::read_to_string(&entry).unwrap(), before);
        // What is written has the one line that starts something.
        let starts = |text: &str| {
            text.lines()
                .filter(|line| line.starts_with("Exec="))
                .count()
        };
        assert_eq!(starts(&autostart_entry("/opt/sync bridge/app")), 1);
        fs::remove_file(&entry).unwrap();
        fs::remove_dir(&folder).unwrap();
    }

    #[test]
    fn reads_back_the_program_from_both_kinds_of_entry() {
        let programs = [
            "/Applications/SyncBridge.app/Contents/MacOS/syncbridge-desktop",
            "/opt/Tom & <Jerry> &lt;/sync bridge",
            r#"/a"b/$c/`d`/100%/%%f/e\f\\g"#,
            "/Users/zoë/it’s/'here'",
        ];
        for program in programs {
            let agent = program_in_launch_agent(&launch_agent(program));
            assert_eq!(agent.as_deref(), Some(program));
            let autostart = program_in_autostart_entry(&autostart_entry(program));
            assert_eq!(autostart.as_deref(), Some(program));
        }

        // Written by someone else.
        let entry = "[Desktop Entry]\nExec=/usr/bin/syncbridge-desktop --in-background\n";
        let program = program_in_autostart_entry(entry);
        assert_eq!(program.as_deref(), Some("/usr/bin/syncbridge-desktop"));
        // Damaged, or something else altogether.
        for text in ["", "Exec=\"/cut/off", "Exec=\"/a\\", "Exec=/a/%f", "Name=x"] {
            assert_eq!(program_in_autostart_entry(text), None, "{text}");
        }
        for text in [
            "",
            "<key>ProgramArguments</key>",
            "<key>ProgramArguments</key><array></array><string>/a</string>",
        ] {
            assert_eq!(program_in_launch_agent(text), None, "{text}");
        }
    }

    #[test]
    fn an_entry_follows_the_app_when_it_moves() {
        let folder = std::env::temp_dir().join(format!("syncbridge-moved-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        let entry = folder.join("entry");
        let (old, new) = (folder.join("old app"), folder.join("new app"));
        let (old, new) = (old.to_str().unwrap(), new.to_str().unwrap());
        fs::write(new, "").unwrap();

        // Never makes one that wasn't there.
        assert!(correct(&entry, new).is_err());
        assert!(!entry.exists());

        // The program in it is still there, so it's right as it is.
        fs::write(old, "").unwrap();
        write(&entry, old).unwrap();
        correct(&entry, new).unwrap();
        assert!(works(&entry));
        assert_eq!(fs::read_to_string(&entry).unwrap(), words(old));

        fs::remove_file(old).unwrap();
        assert!(!works(&entry));
        correct(&entry, new).unwrap();
        assert!(works(&entry));
        assert_eq!(fs::read_to_string(&entry).unwrap(), words(new));

        // Someone's own version of it is left alone.
        fs::write(&entry, "something else").unwrap();
        correct(&entry, new).unwrap();
        assert!(works(&entry));
        assert_eq!(fs::read_to_string(&entry).unwrap(), "something else");

        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn the_file_being_there_turns_it_on() {
        let folder =
            std::env::temp_dir().join(format!("syncbridge-startup-{}", std::process::id()));
        let entry = folder.join("deeper/entry");

        // Turning it off when it's already off is fine.
        remove(&entry).unwrap();
        assert!(!entry.exists());
        assert!(!works(&entry));
        write(&entry, "/somewhere/syncbridge-desktop").unwrap();
        let text = fs::read_to_string(&entry).unwrap();
        assert!(text.contains("/somewhere/syncbridge-desktop"), "{text}");
        remove(&entry).unwrap();
        assert!(!entry.exists());

        fs::remove_dir_all(folder).unwrap();
    }
}
