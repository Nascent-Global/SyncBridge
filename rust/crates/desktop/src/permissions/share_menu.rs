//! Whether SyncBridge's extension is switched on for the Share menu.
//!
//! No public interface of macOS says that about an app's own share extension. `pluginkit`, which
//! comes with macOS, does: it's the tool for the list that System Settings shows, and `man
//! pluginkit` describes what it prints. It's only asked, and never told to change anything.

use std::io::Read;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use super::State;
use super::mac::is_in_bundle;

/// The extension, as `share-extension/Info.plist` names it.
const EXTENSION: &str = "com.nascent.syncbridge.share";
const TOOL: &str = "/usr/bin/pluginkit";
/// How long the tool gets, and how much of what it says is read. An answer is one short line.
const PATIENCE: Duration = Duration::from_secs(2);
const LONGEST: u64 = 16 * 1024;

/// Takes a moment, so ask away from the main thread. A program that isn't in an app has no
/// extension, so then nobody is asked.
pub fn state() -> State {
    if !is_in_bundle() {
        return State::Unknown;
    }
    ask().map_or(State::Unknown, |said| read(&said))
}

/// `None` if the tool isn't there, doesn't finish in time or says that something went wrong.
/// Nothing in the command comes from outside.
fn ask() -> Option<String> {
    let mut tool = Command::new(TOOL)
        .args(["-m", "-A", "-i", EXTENSION])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let start = Instant::now();
    let is_fine = loop {
        match tool.try_wait() {
            Ok(Some(status)) => break status.success(),
            Ok(None) if start.elapsed() < PATIENCE => {
                std::thread::sleep(Duration::from_millis(10));
            }
            _ => {
                let _ = tool.kill();
                let _ = tool.wait();
                break false;
            }
        }
    };
    let mut said = Vec::new();
    let output = tool.stdout.take().filter(|_| is_fine)?;
    output.take(LONGEST).read_to_end(&mut said).ok()?;
    String::from_utf8(said).ok()
}

/// What its lines say. Each is one copy of the extension: a sign for what someone chose in System
/// Settings, if they did, then the name and the version, like
/// `+    com.nascent.syncbridge.share(0.1.0)`.
///
/// Someone chooses for all copies at once. If two lines disagree anyway, or there's no choice yet,
/// nothing is claimed.
fn read(said: &str) -> State {
    let mut chosen = said.lines().filter_map(line);
    match chosen.next() {
        Some(first) if chosen.all(|other| other == first) => first,
        _ => State::Unknown,
    }
}

/// `None` for a line about something else, and for a copy that makes room for another one.
fn line(line: &str) -> Option<State> {
    let mut rest = line.chars();
    let (sign, name) = match rest.next()? {
        sign @ ('+' | '-' | '!' | '=' | '?') => (Some(sign), rest.as_str()),
        _ => (None, line),
    };
    let after = name.trim_start().strip_prefix(EXTENSION)?;
    // Not one whose name only starts the same.
    if !(after.is_empty() || after.starts_with(['(', ' ', '\t'])) {
        return None;
    }
    match sign {
        // The second is "on" too, for someone who's looking for mistakes in it.
        Some('+' | '!') => Some(State::Granted),
        Some('-') => Some(State::NotGranted),
        Some('=') => None,
        _ => Some(State::Unknown),
    }
}

/// None of these run the tool.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sign_in_front_says_whether_its_on() {
        let on = "+    com.nascent.syncbridge.share(0.1.0)\n";
        assert_eq!(read(on), State::Granted);
        assert_eq!(
            read("-    com.nascent.syncbridge.share(0.1.0)\n"),
            State::NotGranted
        );
        assert_eq!(
            read("!    com.nascent.syncbridge.share(0.1.0)\n"),
            State::Granted
        );
        // With `-v` there's more after it, and without a version nothing.
        assert_eq!(
            read("+ com.nascent.syncbridge.share(0.1.0)\tA1B2\t/Applications\n"),
            State::Granted
        );
        assert_eq!(read("+com.nascent.syncbridge.share"), State::Granted);
        // Two copies, and an older one that doesn't count.
        assert_eq!(read(&on.repeat(2)), State::Granted);
        let older = "=    com.nascent.syncbridge.share(0.0.9)\n";
        assert_eq!(read(&format!("{older}{on}")), State::Granted);
    }

    #[test]
    fn what_is_not_understood_claims_nothing() {
        for said in [
            "",
            "\n\n",
            // Nobody chose yet.
            "     com.nascent.syncbridge.share(0.1.0)\n",
            "?    com.nascent.syncbridge.share(0.1.0)\n",
            "=    com.nascent.syncbridge.share(0.1.0)\n",
            // About something else.
            "+    com.nascent.syncbridge.share.other(1.0)\n",
            "+    com.nascent.syncbridge.sharing(1.0)\n",
            "+    com.example.share(1.0)\n",
            "match: Connection invalid",
            "+",
            "é+ com.nascent.syncbridge.share(0.1.0)",
            // They can't both be right.
            "+    com.nascent.syncbridge.share(0.1.0)\n-    com.nascent.syncbridge.share(0.0.9)\n",
        ] {
            assert_eq!(read(said), State::Unknown, "{said:?}");
        }
    }

    #[test]
    fn asks_about_the_extension_that_is_built() {
        let built = include_str!("../../share-extension/Info.plist");
        let name = format!("<key>CFBundleIdentifier</key><string>{EXTENSION}</string>");
        assert!(built.contains(&name));
    }
}
