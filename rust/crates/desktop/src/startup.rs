//! Opening SyncBridge when the computer starts.
//!
//! The system does the opening: macOS reads a LaunchAgent, and a Linux desktop reads an autostart
//! entry. Each is one small file, and the file being there is what turns it on. Nothing about it
//! is remembered anywhere else, so the switch always shows what's really set.

use std::path::{Path, PathBuf};
use std::{fs, io};

/// The system adds this when it starts the app, and then no window opens.
pub const QUIETLY: &str = "--in-background";

/// Whether the system opens SyncBridge by itself.
pub fn is_on() -> bool {
    entry().is_ok_and(|entry| entry.exists())
}

/// It takes effect the next time the computer starts, or the next time someone logs in.
pub fn set(on: bool) -> io::Result<()> {
    let entry = entry()?;
    if !on {
        return remove(&entry);
    }
    let program = std::env::current_exe()?;
    let program = program.to_str().ok_or_else(|| {
        io::Error::other("SyncBridge is in a folder whose name can’t be written down")
    })?;
    write(&entry, program)
}

fn write(entry: &Path, program: &str) -> io::Result<()> {
    if let Some(folder) = entry.parent() {
        fs::create_dir_all(folder)?;
    }
    let text = if cfg!(target_os = "macos") {
        launch_agent(program)
    } else {
        autostart_entry(program)
    };
    fs::write(entry, text)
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

#[cfg(test)]
mod tests {
    use super::*;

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
    fn the_file_being_there_turns_it_on() {
        let folder =
            std::env::temp_dir().join(format!("syncbridge-startup-{}", std::process::id()));
        let entry = folder.join("deeper/entry");

        // Turning it off when it's already off is fine.
        remove(&entry).unwrap();
        assert!(!entry.exists());
        write(&entry, "/somewhere/syncbridge-desktop").unwrap();
        let text = fs::read_to_string(&entry).unwrap();
        assert!(text.contains("/somewhere/syncbridge-desktop"), "{text}");
        remove(&entry).unwrap();
        assert!(!entry.exists());

        fs::remove_dir_all(folder).unwrap();
    }
}
