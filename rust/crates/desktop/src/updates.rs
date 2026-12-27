//! "Check for updates": asks GitHub which release of SyncBridge is the newest. Only when someone
//! presses the button in Settings, and never by itself: not when the app starts, not on a timer,
//! not when Settings opens. It's the one place where the app reaches beyond the local network.
//! Nothing is downloaded and nothing is installed. The person gets a button that opens the
//! release's page.
//!
//! GPUI has a place for an HTTP client, and nothing to put in it: what's there by default answers
//! every request with "No HttpClient available", and a real one would be a library that isn't
//! here. So the system's own `curl` asks. It's part of macOS, of Windows 10 and later, and of
//! nearly every Linux. Its arguments are a fixed list, `ARGUMENTS`: nothing from outside is ever
//! among them, and nothing about this computer or the person is sent.
//!
//! What comes back is from outside, so it's hostile until checked. Only two strings are taken
//! from it, by a small reader that refuses anything it doesn't understand. The tag has to be a
//! version and nothing else. The page that's opened is put together here from that version, and
//! what GitHub calls the page is only compared with it.

use std::ffi::OsStr;
use std::fmt;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// Where every release is, for when GitHub doesn't name the page of the newest one.
pub const RELEASES: &str = "https://github.com/Nascent-Global/Syncbridge/releases";

/// The newest release first, pre-releases among them. GitHub's "latest" leaves those out.
const ASK: &str = "https://api.github.com/repos/Nascent-Global/Syncbridge/releases?per_page=1";

/// How much of an answer is read. One release with all that's attached to it is far shorter.
const MOST: usize = 1024 * 1024;

/// What `curl` is started with, always and in this order.
const ARGUMENTS: [&str; 20] = [
    // First, or it would count for nothing: the person's own settings file for curl isn't read,
    // so nothing in it can change what's asked or where the answer goes.
    "--disable",
    // An answer that says no is an error, and not something to read.
    "--fail",
    "--silent",
    "--max-time",
    "10",
    // Nothing but https, and nobody is followed anywhere else.
    "--proto",
    "=https",
    "--no-location",
    "--tlsv1.2",
    // As many bytes as `MOST`.
    "--max-filesize",
    "1048576",
    "--header",
    "Accept: application/vnd.github+json",
    // GitHub wants a name. This one says nothing about the computer or the person.
    "--user-agent",
    concat!("SyncBridge/", env!("CARGO_PKG_VERSION")),
    // After the answer, on a line of its own: the number GitHub gave it, like 200 or 403. An
    // answer that says no isn't printed, and its number still is.
    "--write-out",
    r"\n%{http_code}",
    "--output",
    "-",
    ASK,
];

/// How long that last line is, with its line break.
const NUMBER: usize = 4;

/// What says which certificates count, if it's in the environment. `curl` isn't told: for this
/// question only the system's own count. What names a proxy is passed on, because someone behind
/// one needs it.
const NOT_PASSED_ON: [&str; 3] = ["CURL_CA_BUNDLE", "SSL_CERT_FILE", "SSL_CERT_DIR"];

/// With this, Windows opens no black window for a program that only has text.
#[cfg(windows)]
const NO_WINDOW: u32 = 0x0800_0000;

/// How deep lists and objects may be inside each other. GitHub's are four deep.
const DEEPEST: usize = 32;

/// Three numbers, compared one after the other as numbers, so that 0.10.0 is newer than 0.9.0.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version(u32, u32, u32);

impl Version {
    /// The version of this app, which is the one in the `VERSION` file. If that weren't three
    /// numbers, the app wouldn't build.
    pub const THIS: Self = Self(
        part(env!("CARGO_PKG_VERSION_MAJOR")),
        part(env!("CARGO_PKG_VERSION_MINOR")),
        part(env!("CARGO_PKG_VERSION_PATCH")),
    );

    /// From "0.3.0": three numbers with dots between them, and nothing else.
    fn parse(text: &str) -> Option<Self> {
        let mut parts = text.split('.');
        let version = Self(
            number(parts.next()?)?,
            number(parts.next()?)?,
            number(parts.next()?)?,
        );
        parts.next().is_none().then_some(version)
    }

    /// From a release's tag, which is "v" and the version.
    fn of_tag(tag: &str) -> Option<Self> {
        Self::parse(tag.strip_prefix('v')?)
    }
}

impl fmt::Display for Version {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(to, "{}.{}.{}", self.0, self.1, self.2)
    }
}

/// One part of this app's own version, read while the app is built.
const fn part(text: &str) -> u32 {
    let digits = text.as_bytes();
    assert!(!digits.is_empty() && digits.len() <= 9);
    let (mut number, mut at) = (0, 0);
    while at < digits.len() {
        assert!(digits[at].is_ascii_digit());
        number = number * 10 + (digits[at] - b'0') as u32;
        at += 1;
    }
    number
}

/// One part of a version: up to nine digits and nothing else, so no sign, no space, and no zero
/// in front of another digit.
fn number(text: &str) -> Option<u32> {
    let is_plain = !text.is_empty()
        && text.len() <= 9
        && text.bytes().all(|byte| byte.is_ascii_digit())
        && (text == "0" || !text.starts_with('0'));
    text.parse().ok().filter(|_| is_plain)
}

/// The newest release that GitHub has.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Release {
    pub version: Version,
    /// Its page, or the page of all releases: one of the two, written here.
    pub page: String,
}

/// The page to open for a release. `said` is what GitHub calls it. That's never opened: it only
/// decides whether the release's own page is, or the one with all of them.
fn page_of(said: Option<&str>, version: Version) -> String {
    let own = format!("{RELEASES}/tag/v{version}");
    if said.is_some_and(|said| said.eq_ignore_ascii_case(&own)) {
        own
    } else {
        RELEASES.into()
    }
}

/// Goes through an answer from its start. Every step is `None` for what it doesn't know.
struct Reader<'a> {
    text: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn peek(&self) -> Option<u8> {
        self.text.get(self.at).copied()
    }

    fn next(&mut self) -> Option<u8> {
        let byte = self.peek()?;
        self.at += 1;
        Some(byte)
    }

    /// Past spaces and line breaks.
    fn space(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.at += 1;
        }
    }

    fn take(&mut self, byte: u8) -> Option<()> {
        (self.next()? == byte).then_some(())
    }

    fn word(&mut self, word: &[u8]) -> Option<()> {
        let end = self.at.checked_add(word.len())?;
        let is_it = self.text.get(self.at..end)? == word;
        self.at = end;
        is_it.then_some(())
    }

    /// Four letters for a number in sixteens, as after `\u`.
    fn sixteens(&mut self) -> Option<u32> {
        let mut number = 0;
        for _ in 0..4 {
            number = number * 16 + char::from(self.next()?).to_digit(16)?;
        }
        Some(number)
    }

    /// Text in quotes, with what its backslashes stand for.
    fn string(&mut self) -> Option<String> {
        self.take(b'"')?;
        let mut said = Vec::new();
        loop {
            match self.next()? {
                b'"' => break,
                b'\\' => {
                    let letter = match self.next()? {
                        b'"' => '"',
                        b'\\' => '\\',
                        b'/' => '/',
                        b'b' => '\u{8}',
                        b'f' => '\u{c}',
                        b'n' => '\n',
                        b'r' => '\r',
                        b't' => '\t',
                        b'u' => self.letter_by_number()?,
                        _ => return None,
                    };
                    said.extend_from_slice(letter.encode_utf8(&mut [0; 4]).as_bytes());
                }
                // A line break or the like has no place inside quotes.
                byte if byte < 0x20 => return None,
                byte => said.push(byte),
            }
        }
        // Whole letters only: the answer was whole letters, and it's only cut at quotes and
        // backslashes.
        String::from_utf8(said).ok()
    }

    /// A letter written as its number. Those beyond the first 65,536 come as two halves.
    fn letter_by_number(&mut self) -> Option<char> {
        let first = self.sixteens()?;
        if !(0xD800..0xDC00).contains(&first) {
            // The second half alone is no letter, and `from_u32` says so.
            return char::from_u32(first);
        }
        self.word(b"\\u")?;
        let second = self.sixteens()?;
        if !(0xDC00..0xE000).contains(&second) {
            return None;
        }
        char::from_u32(0x10000 + ((first - 0xD800) << 10) + (second - 0xDC00))
    }

    fn digits(&mut self) -> Option<()> {
        let start = self.at;
        while self.peek().is_some_and(|byte| byte.is_ascii_digit()) {
            self.at += 1;
        }
        (self.at > start).then_some(())
    }

    fn number(&mut self) -> Option<()> {
        if self.peek() == Some(b'-') {
            self.at += 1;
        }
        self.digits()?;
        if self.peek() == Some(b'.') {
            self.at += 1;
            self.digits()?;
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.at += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.at += 1;
            }
            self.digits()?;
        }
        Some(())
    }

    /// Past one value of any kind, which has to be whole and well made. `deep` is how many lists
    /// and objects it's inside of.
    fn skip(&mut self, deep: usize) -> Option<()> {
        if deep > DEEPEST {
            return None;
        }
        match self.peek()? {
            b'"' => self.string().map(|_| ()),
            b't' => self.word(b"true"),
            b'f' => self.word(b"false"),
            b'n' => self.word(b"null"),
            b'-' | b'0'..=b'9' => self.number(),
            b'[' => self.inside(b']', deep, |reader| reader.skip(deep + 1)),
            b'{' => self.inside(b'}', deep, |reader| {
                reader.string()?;
                reader.space();
                reader.take(b':')?;
                reader.space();
                reader.skip(deep + 1)
            }),
            _ => None,
        }
    }

    /// A list or an object: what `one` reads, with commas between, up to `end`.
    fn inside(
        &mut self,
        end: u8,
        deep: usize,
        mut one: impl FnMut(&mut Self) -> Option<()>,
    ) -> Option<()> {
        if deep > DEEPEST {
            return None;
        }
        self.at += 1;
        self.space();
        if self.peek()? == end {
            self.at += 1;
            return Some(());
        }
        loop {
            self.space();
            one(self)?;
            self.space();
            match self.next()? {
                b',' => {}
                byte if byte == end => return Some(()),
                _ => return None,
            }
        }
    }
}

/// The newest release in GitHub's answer: `tag_name` and `html_url` of the first entry of the
/// list, and nothing else of it. `None` for an empty list, for a tag that isn't a version, and
/// for anything that isn't a whole, well made answer.
fn newest(answer: &[u8]) -> Option<Release> {
    // Before any of it is read.
    if answer.len() > MOST {
        return None;
    }
    let text = std::str::from_utf8(answer).ok()?;
    let mut reader = Reader {
        text: text.as_bytes(),
        at: 0,
    };
    let (mut tag, mut page) = (None, None);
    let mut entries = 0;
    reader.space();
    if reader.peek()? != b'[' {
        return None;
    }
    reader.inside(b']', 0, |reader| {
        entries += 1;
        if entries > 1 {
            // Only looked at to see that the answer is whole.
            return reader.skip(1);
        }
        if reader.peek()? != b'{' {
            return None;
        }
        reader.inside(b'}', 1, |reader| {
            let name = reader.string()?;
            reader.space();
            reader.take(b':')?;
            reader.space();
            // Only names of the entry itself get here. The same name deeper inside, or inside
            // some text, is skipped with whatever it's in.
            let kept = match name.as_str() {
                "tag_name" => &mut tag,
                "html_url" => &mut page,
                _ => return reader.skip(2),
            };
            // Said twice, nobody knows which one counts.
            if kept.is_some() {
                return None;
            }
            *kept = Some(reader.string()?);
            Some(())
        })
    })?;
    reader.space();
    if reader.at != reader.text.len() {
        return None;
    }
    let version = Version::of_tag(&tag?)?;
    Some(Release {
        version,
        page: page_of(page.as_deref(), version),
    })
}

/// Why nothing is known after asking.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Problem {
    /// This computer has no `curl` to ask with.
    NoCurl,
    /// GitHub couldn't be reached at all.
    Offline,
    /// It was reached, and nothing whole came back in time.
    Silent,
    /// GitHub said no, or what it said holds no release. While the repository is private, that's
    /// how every check ends.
    NoReleases,
    /// GitHub answers only so many questions an hour from one network, and this was one more.
    TooMany,
}

/// Which `curl` is started: the system's own by its full path, and never one that happens to lie
/// beside the app or in a folder of the person's. `windows_folder` is where Windows says it is.
/// `is_there` says whether a file is there, which only Linux has to ask: it keeps `curl` in one
/// of two places, and only if it's in neither is it looked for where programs are looked for.
fn program(
    system: &str,
    windows_folder: Option<&OsStr>,
    is_there: impl Fn(&Path) -> bool,
) -> PathBuf {
    match system {
        "macos" => "/usr/bin/curl".into(),
        "windows" => {
            let folder = windows_folder.map(Path::new);
            let folder = folder.filter(|folder| folder.is_absolute());
            let folder = folder.unwrap_or(Path::new(r"C:\Windows"));
            folder.join("System32").join("curl.exe")
        }
        _ => {
            let own = ["/usr/bin/curl", "/bin/curl"].map(Path::new);
            let own = own.into_iter().find(|place| is_there(place));
            own.unwrap_or(Path::new("curl")).into()
        }
    }
}

fn curl() -> Command {
    let windows_folder = std::env::var_os("SystemRoot");
    let system = std::env::consts::OS;
    let program = program(system, windows_folder.as_deref(), |place| place.is_file());
    let mut curl = Command::new(program);
    for name in NOT_PASSED_ON {
        curl.env_remove(name);
    }
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut curl, NO_WINDOW);
    curl
}

/// Asks GitHub, and waits for it: ten seconds at most. Call it away from the screen.
pub fn ask() -> Result<Release, Problem> {
    let started = curl()
        .args(ARGUMENTS)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn();
    let Ok(mut curl) = started else {
        return Err(Problem::NoCurl);
    };
    // Read while it runs, or a long answer would wait for room that never comes. One byte more
    // than is taken, so that too much shows.
    let most = MOST + NUMBER;
    let mut printed = Vec::new();
    if let Some(output) = curl.stdout.take() {
        let _ = output.take(most as u64 + 1).read_to_end(&mut printed);
    }
    if printed.len() > most {
        let _ = curl.kill();
    }
    let ended = curl.wait().ok().and_then(|status| status.code());
    after(ended, &printed)
}

/// What `curl` printed, taken apart: GitHub's answer, and the number GitHub gave it, which is on
/// the last line as three digits. `None` if it doesn't end like that.
fn apart(printed: &[u8]) -> Option<(&[u8], u16)> {
    let (answer, last) = printed.split_last_chunk::<NUMBER>()?;
    let [b'\n', digits @ ..] = last else {
        return None;
    };
    let is_number = digits.iter().all(u8::is_ascii_digit);
    let number = digits.iter().fold(0, |number, digit| {
        number * 10 + u16::from(digit.wrapping_sub(b'0'))
    });
    is_number.then_some((answer, number))
}

/// What asking came to. `ended` is the number `curl` ended with, if it ended by itself, and
/// `printed` is everything it printed.
fn after(ended: Option<i32>, printed: &[u8]) -> Result<Release, Problem> {
    if printed.len() > MOST + NUMBER {
        return Err(Problem::NoReleases);
    }
    let (answer, said) = match apart(printed) {
        Some((answer, said)) => (answer, Some(said)),
        None => (printed, None),
    };
    match (ended, said) {
        (Some(0), Some(200)) => newest(answer).ok_or(Problem::NoReleases),
        // Something else than the list: it was sent on to another place, which nobody follows.
        (Some(0), Some(_)) => Err(Problem::NoReleases),
        // It couldn't find GitHub by its name, or couldn't get through to it.
        (Some(5..=7), _) => Err(Problem::Offline),
        // GitHub said no. With these two numbers it says that too many asked from here.
        (Some(22), Some(403 | 429)) => Err(Problem::TooMany),
        // With any other, as while the repository is private. Or it would have sent more than
        // is read.
        (Some(22 | 63), _) => Err(Problem::NoReleases),
        // It took too long, broke off, or wasn't GitHub at the other end.
        _ => Err(Problem::Silent),
    }
}

/// How the line in Settings stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Check {
    /// Nobody asked yet, since Settings was opened.
    Before,
    Asking,
    /// This app is as new as the newest release, or newer.
    Newest,
    Out(Release),
    Failed(Problem),
}

impl Check {
    /// Whether a press asks GitHub. Not while it's being asked: there's never a second `curl`
    /// beside the first.
    pub fn can_ask(&self) -> bool {
        *self != Check::Asking
    }

    /// When Settings is opened. What was found was for the last visit. One that's still asking
    /// goes on asking, and its answer shows when it comes: letting go of it here wouldn't stop
    /// its `curl`, and the next press would start another beside it.
    pub fn when_opened(self) -> Self {
        match self {
            Check::Asking => Check::Asking,
            Check::Before | Check::Newest | Check::Out(_) | Check::Failed(_) => Check::Before,
        }
    }

    /// After GitHub was asked. `this` is this app's own version.
    pub fn after(asked: Result<Release, Problem>, this: Version) -> Self {
        match asked {
            Ok(release) if release.version > this => Check::Out(release),
            Ok(_) => Check::Newest,
            Err(problem) => Check::Failed(problem),
        }
    }
}

/// What the button at the end of the line does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Press {
    /// Asks GitHub.
    Check,
    /// Asks again, after it didn't work.
    Again,
    /// Opens the release's page, as "Open" does for an address on Clipboard.
    Open,
}

impl Press {
    pub fn name(self) -> &'static str {
        match self {
            Press::Check => "Check",
            Press::Again => "Try again",
            Press::Open => "Open",
        }
    }
}

/// What the line says, and the button it ends in, if it has one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Says {
    pub title: String,
    pub detail: Option<String>,
    pub press: Option<Press>,
}

impl Says {
    /// The button's name for a screen reader, which reads it without the line around it.
    pub fn spoken(&self) -> Option<String> {
        let press = self.press?;
        Some(match press {
            Press::Check => self.title.clone(),
            Press::Again | Press::Open => format!("{}. {}", self.title, press.name()),
        })
    }
}

/// The words for each way the line can stand. `by_command` is true on a Mac and on Linux, where
/// the line that installed SyncBridge also updates it.
pub fn says(check: &Check, by_command: bool) -> Says {
    let line = |title: &str, detail: Option<&str>, press| Says {
        title: title.into(),
        detail: detail.map(Into::into),
        press,
    };
    match check {
        Check::Before => line(
            "Check for updates",
            Some("Asks GitHub for the newest version, and only when you press this"),
            Some(Press::Check),
        ),
        Check::Asking => line(
            "Checking…",
            Some("Asking GitHub for the newest version"),
            None,
        ),
        Check::Newest => line("This is the newest version", None, None),
        Check::Out(release) => {
            let how = if by_command {
                "The install command updates SyncBridge when it’s run again"
            } else {
                "The download is on its page"
            };
            let title = format!("Version {} is out", release.version);
            line(&title, Some(how), Some(Press::Open))
        }
        Check::Failed(problem) => {
            let (title, to_do) = match problem {
                Problem::Offline => (
                    "Couldn’t reach GitHub",
                    "Check that this computer is online, then try again",
                ),
                Problem::Silent => ("GitHub didn’t answer", "Try again in a moment"),
                Problem::NoReleases => (
                    "Couldn’t find SyncBridge’s releases",
                    "GitHub has none to show. Try again later",
                ),
                Problem::TooMany => (
                    "GitHub can’t answer right now",
                    "Too many questions came from this network. Try again in an hour",
                ),
                Problem::NoCurl => (
                    "Couldn’t ask GitHub",
                    "That’s done with curl, which this computer doesn’t have. Install curl, then \
                     try again",
                ),
            };
            line(title, Some(to_do), Some(Press::Again))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: &str = "https://github.com/Nascent-Global/Syncbridge/releases/tag/v0.4.0";

    fn release(version: Version, page: &str) -> Release {
        Release {
            version,
            page: page.into(),
        }
    }

    /// What `curl` prints for an answer with this number: the answer, then the number on a line
    /// of its own.
    fn printed(answer: &[u8], number: u16) -> Vec<u8> {
        [answer, format!("\n{number}").as_bytes()].concat()
    }

    /// An answer as GitHub writes it, with what else an entry holds.
    fn answer(tag: &str, page: &str) -> String {
        format!(
            r#"[{{"url":"https://api.github.com/repos/Nascent-Global/Syncbridge/releases/1","html_url":"{page}","id":1,"author":{{"login":"someone","id":2,"site_admin":false}},"tag_name":"{tag}","target_commitish":"main","name":"SyncBridge {tag}","draft":false,"prerelease":true,"created_at":"2026-12-27T10:00:00Z","assets":[{{"name":"SyncBridge-mac.zip","size":12345678,"download_count":3,"uploader":{{"login":"someone"}}}}],"body":"What's new:\r\n- a panel\r\n- \u00e9 and \ud83d\udcf1","mentions_count":null}}]"#
        )
    }

    #[test]
    fn reads_the_newest_release_on_one_line_and_on_many() {
        let on_one = answer("v0.4.0", PAGE);
        let newest_is = release(Version(0, 4, 0), PAGE);
        assert_eq!(newest(on_one.as_bytes()), Some(newest_is.clone()));

        // As a person would lay it out, with the names in another order.
        let on_many = format!(
            "\n[\n  {{\n    \"tag_name\" : \"v0.4.0\",\n    \"prerelease\": true,\r\n    \
             \"assets\": [ ],\n    \"author\": {{ }},\n    \"size\": -1.5e+3,\n\t\"html_url\": \
             \"{PAGE}\"\n  }}\n]\n"
        );
        assert_eq!(newest(on_many.as_bytes()), Some(newest_is.clone()));

        // More entries than were asked for: only the first counts.
        let two = format!(
            "{},{}]",
            on_one.strip_suffix(']').unwrap(),
            r#"{"tag_name":"v9.9.9","html_url":"https://example.com"}"#
        );
        assert_eq!(newest(two.as_bytes()), Some(newest_is.clone()));

        // Written with backslashes, it's still the same tag and the same page.
        let escaped = r#"[{"tag_name":"\u00760.4.0","html_url":"https:\/\/github.com\/Nascent-Global\/Syncbridge\/releases\/tag\/v0.4.0"}]"#;
        assert_eq!(newest(escaped.as_bytes()), Some(newest_is));
    }

    #[test]
    fn an_empty_list_holds_no_release() {
        for empty in ["[]", " [ ] ", "[\n]\n"] {
            assert_eq!(newest(empty.as_bytes()), None, "{empty:?}");
        }
        // That's what the line then says.
        assert_eq!(
            after(Some(0), &printed(b"[]", 200)),
            Err(Problem::NoReleases)
        );
    }

    #[test]
    fn a_tag_that_is_not_a_version_is_refused() {
        let tags = [
            "0.4.0",
            "v0.4",
            "v0.4.0.1",
            "v0.4.0-beta",
            "v0.4.0 ",
            " v0.4.0",
            "V0.4.0",
            "v0.4.x",
            "v+0.4.0",
            "v-1.4.0",
            "v00.4.0",
            "v0.04.0",
            "v0..0",
            "v.0.0",
            "v0.4.0\\n",
            "v1234567890.0.0",
            "v٠.٤.٠",
            "latest",
            "",
            "v0.4.0/../../..",
            "v0.4.0?x=1",
        ];
        for tag in tags {
            let said = answer(tag, PAGE);
            assert_eq!(newest(said.as_bytes()), None, "{tag:?}");
        }
        // Not text at all, missing, or said twice.
        for said in [
            r#"[{"tag_name":4,"html_url":"x"}]"#,
            r#"[{"tag_name":null}]"#,
            r#"[{"tag_name":["v0.4.0"]}]"#,
            r#"[{"html_url":"x"}]"#,
            r#"[{}]"#,
            r#"[{"tag_name":"v0.4.0","tag_name":"v9.9.9"}]"#,
            r#"[{"tag_name":"v0.4.0","html_url":"a","html_url":"b"}]"#,
        ] {
            assert_eq!(newest(said.as_bytes()), None, "{said}");
        }
    }

    #[test]
    fn only_the_release_s_own_page_on_github_is_opened() {
        let version = Version(0, 4, 0);
        // GitHub may write the names with other capitals.
        let capitals = "https://GitHub.com/nascent-global/SyncBridge/releases/tag/v0.4.0";
        for said in [PAGE, capitals] {
            assert_eq!(page_of(Some(said), version), PAGE);
        }
        let others = [
            "http://github.com/Nascent-Global/Syncbridge/releases/tag/v0.4.0",
            "https://github.com.example.com/Nascent-Global/Syncbridge/releases/tag/v0.4.0",
            "https://example.com/Nascent-Global/Syncbridge/releases/tag/v0.4.0",
            "https://github.com/someone-else/Syncbridge/releases/tag/v0.4.0",
            "https://github.com/Nascent-Global/Syncbridge/releases/tag/v0.4.0/../../../../x",
            "https://github.com/Nascent-Global/Syncbridge/releases/tag/v0.4.0?next=https://x",
            "https://github.com/Nascent-Global/Syncbridge/releases/tag/v0.4.0#x",
            "https://github.com/Nascent-Global/Syncbridge/releases/tag/v0.5.0",
            "https://user@github.com/Nascent-Global/Syncbridge/releases/tag/v0.4.0",
            "file:///Applications/Calculator.app",
            "javascript:alert(1)",
            "",
        ];
        for said in others {
            assert_eq!(page_of(Some(said), version), RELEASES, "{said}");
            // And so through the whole reader. The version still counts.
            let read = newest(answer("v0.4.0", said).as_bytes());
            assert_eq!(read, Some(release(version, RELEASES)), "{said}");
        }
        assert_eq!(page_of(None, version), RELEASES);
        // GitHub left the page out: the page of all releases.
        let read = newest(br#"[{"tag_name":"v0.4.0"}]"#);
        assert_eq!(read, Some(release(version, RELEASES)));
        // Something else than text in its place isn't an answer of GitHub's.
        let read = newest(br#"[{"tag_name":"v0.4.0","html_url":null}]"#);
        assert_eq!(read, None);
        assert!(RELEASES.starts_with("https://github.com/Nascent-Global/Syncbridge/"));
    }

    #[test]
    fn a_name_inside_some_text_or_deeper_inside_is_not_the_tag() {
        // In the release's notes, as text.
        let in_text = r#"[{"body":"\"tag_name\":\"v9.9.9\", \"html_url\":\"https://example.com\"","name":"tag_name","tag_name":"v0.4.0"}]"#;
        let read = newest(in_text.as_bytes());
        assert_eq!(read, Some(release(Version(0, 4, 0), RELEASES)));
        // Inside something that belongs to the entry.
        let deeper = r#"[{"author":{"tag_name":"v9.9.9","html_url":"https://example.com"},"assets":[{"tag_name":"v8.8.8"}],"tag_name":"v0.4.0"}]"#;
        let read = newest(deeper.as_bytes());
        assert_eq!(read, Some(release(Version(0, 4, 0), RELEASES)));
        // Only deeper inside, there's no tag.
        let only_deeper = r#"[{"author":{"tag_name":"v9.9.9"}}]"#;
        assert_eq!(newest(only_deeper.as_bytes()), None);
        // The name as a value says nothing either.
        let as_value = r#"[{"name":"tag_name","body":"v9.9.9"}]"#;
        assert_eq!(newest(as_value.as_bytes()), None);
    }

    #[test]
    fn far_too_much_is_not_read() {
        let good = answer("v0.4.0", PAGE);
        // A real answer padded with spaces up to the most that's read, and one byte more.
        let mut long = good.clone().into_bytes();
        long.resize(MOST, b' ');
        assert!(newest(&long).is_some());
        long.push(b' ');
        assert_eq!(newest(&long), None);
        assert_eq!(
            after(Some(0), &printed(&long, 200)),
            Err(Problem::NoReleases)
        );
        // With its number it's four bytes more, and that much is still read.
        long.pop();
        assert_eq!(printed(&long, 200).len(), MOST + NUMBER);
        assert!(after(Some(0), &printed(&long, 200)).is_ok());
        // Lists inside lists without end.
        let deep = format!("[{{\"x\":{}{}}}]", "[".repeat(5000), "]".repeat(5000));
        assert_eq!(newest(deep.as_bytes()), None);
        let deep = "[".repeat(5000) + &"]".repeat(5000);
        assert_eq!(newest(deep.as_bytes()), None);
        // The number in the arguments is the same.
        let at = ARGUMENTS.iter().position(|word| *word == "--max-filesize");
        assert_eq!(ARGUMENTS[at.unwrap() + 1], MOST.to_string());
    }

    #[test]
    fn nonsense_is_refused() {
        let good = answer("v0.4.0", PAGE);
        let cut_off = &good[..good.len() - 1];
        let with_more = format!("{good} x");
        let not_whole_letters = [
            b"[{\"tag_name\":\"v0.4.0\",\"x\":\"".as_slice(),
            &[0xff],
            b"\"}]",
        ]
        .concat();
        let said: Vec<&[u8]> = vec![
            b"",
            b" ",
            b"null",
            b"{}",
            b"\"v0.4.0\"",
            br#"{"tag_name":"v0.4.0"}"#,
            br#"{"message":"Not Found","documentation_url":"https://docs.github.com/rest"}"#,
            b"<html><body>Sign in to this network</body></html>",
            br#"["v0.4.0"]"#,
            br#"[[{"tag_name":"v0.4.0"}]]"#,
            br#"[{"tag_name":"v0.4.0",}]"#,
            br#"[{"tag_name":"v0.4.0"},]"#,
            br#"[{"tag_name" "v0.4.0"}]"#,
            br#"[{tag_name:"v0.4.0"}]"#,
            br#"[{'tag_name':'v0.4.0'}]"#,
            br#"[{"tag_name":"v0.4.0"}"#,
            br#"[{"tag_name":"v0.4.0"}]]"#,
            br#"[{"tag_name":"v0.4.0","x":tru}]"#,
            br#"[{"tag_name":"v0.4.0","x":01x}]"#,
            br#"[{"tag_name":"v0.4.0","x":1.}]"#,
            br#"[{"tag_name":"v0.4.0","x":"\q"}]"#,
            br#"[{"tag_name":"v0.4.0","x":"\ud83d"}]"#,
            br#"[{"tag_name":"v0.4.0","x":"\udcf1"}]"#,
            br#"[{"tag_name":"v0.4.0","x":"\u12"}]"#,
            b"[{\"tag_name\":\"v0.4.0\",\"x\":\"a\nb\"}]",
            b"[{\"tag_name\":\"v0.4.0\"}]\0",
            cut_off.as_bytes(),
            with_more.as_bytes(),
            &not_whole_letters,
        ];
        for said in said {
            let shown = String::from_utf8_lossy(said);
            assert_eq!(newest(said), None, "{shown}");
            let ended = after(Some(0), &printed(said, 200));
            assert_eq!(ended, Err(Problem::NoReleases), "{shown}");
        }
    }

    #[test]
    fn versions_are_compared_as_numbers() {
        let version = |text| Version::parse(text).unwrap();
        assert!(version("0.10.0") > version("0.9.0"));
        assert!(version("0.3.10") > version("0.3.9"));
        assert!(version("1.0.0") > version("0.99.99"));
        assert!(version("0.3.1") > version("0.3.0"));
        assert!(version("0.3.0") == version("0.3.0"));
        assert!(version("0.2.9") < version("0.3.0"));
        assert_eq!(Version::of_tag("v0.10.0"), Some(Version(0, 10, 0)));
        assert_eq!(Version(0, 10, 0).to_string(), "0.10.0");
        // This app's own is what the tag of its release is made of.
        assert_eq!(Version::THIS.to_string(), env!("CARGO_PKG_VERSION"));
        let own_tag = format!("v{}", env!("CARGO_PKG_VERSION"));
        assert_eq!(Version::of_tag(&own_tag), Some(Version::THIS));

        // What that comes to: only something newer is out.
        let asked = |text| Ok(release(version(text), RELEASES));
        let this = version("0.9.0");
        assert_eq!(
            Check::after(asked("0.10.0"), this),
            Check::Out(release(Version(0, 10, 0), RELEASES))
        );
        assert_eq!(Check::after(asked("0.9.0"), this), Check::Newest);
        // Someone runs what isn't released yet.
        assert_eq!(Check::after(asked("0.8.12"), this), Check::Newest);
        assert_eq!(
            Check::after(Err(Problem::Silent), this),
            Check::Failed(Problem::Silent)
        );
    }

    #[test]
    fn while_it_asks_there_is_never_a_second_question() {
        let out = Check::Out(release(Version(0, 4, 0), PAGE));
        let rest = [
            Check::Before,
            Check::Newest,
            out,
            Check::Failed(Problem::Silent),
            Check::Failed(Problem::TooMany),
        ];
        // A press asks, except while it's asking. Then there's no button either.
        assert!(!Check::Asking.can_ask());
        assert_eq!(says(&Check::Asking, true).press, None);
        for check in &rest {
            assert!(check.can_ask(), "{check:?}");
        }
        // Leaving Settings and coming back doesn't make it ready for another press: the first
        // curl is still running, and its answer shows when it comes.
        assert_eq!(Check::Asking.when_opened(), Check::Asking);
        assert!(!Check::Asking.when_opened().can_ask());
        // What was found was for the last visit.
        for check in rest {
            assert_eq!(check.when_opened(), Check::Before);
        }
    }

    #[test]
    fn curl_is_always_started_with_the_same_words() {
        let version = env!("CARGO_PKG_VERSION");
        let agent = format!("SyncBridge/{version}");
        let expected = [
            "--disable",
            "--fail",
            "--silent",
            "--max-time",
            "10",
            "--proto",
            "=https",
            "--no-location",
            "--tlsv1.2",
            "--max-filesize",
            "1048576",
            "--header",
            "Accept: application/vnd.github+json",
            "--user-agent",
            agent.as_str(),
            "--write-out",
            "\\n%{http_code}",
            "--output",
            "-",
            "https://api.github.com/repos/Nascent-Global/Syncbridge/releases?per_page=1",
        ];
        assert_eq!(ARGUMENTS, expected);
        // The person's own settings for curl only stay out if this comes first.
        assert_eq!(ARGUMENTS[0], "--disable");
        // One address, the last word, and it's GitHub's over https.
        let addresses: Vec<_> = ARGUMENTS
            .iter()
            .filter(|word| word.contains("://"))
            .collect();
        assert_eq!(addresses, [&ASK]);
        assert_eq!(ARGUMENTS.last(), Some(&ASK));
        assert!(ASK.starts_with("https://api.github.com/repos/Nascent-Global/Syncbridge/"));
        // Nothing that follows somewhere else, trusts anyone, writes a file or sends something.
        for word in ARGUMENTS {
            let never = [
                "--location",
                "-L",
                "--insecure",
                "-k",
                "--data",
                "-d",
                "--upload-file",
                "--config",
                "--remote-name",
                "--netrc",
                "--cookie",
                "--proxy",
            ];
            assert!(!never.contains(&word), "{word}");
        }
    }

    #[test]
    fn it_is_the_system_s_own_curl() {
        let nowhere = |_: &Path| false;
        assert_eq!(program("macos", None, nowhere), Path::new("/usr/bin/curl"));
        // Windows says where it is. Anything that isn't a whole path isn't believed.
        let windows = program("windows", None, nowhere);
        assert!(windows.starts_with(r"C:\Windows") && windows.ends_with("curl.exe"));
        let said = OsStr::new("curl");
        assert_eq!(program("windows", Some(said), nowhere), windows);
        assert_eq!(program("windows", Some(OsStr::new("")), nowhere), windows);

        // Linux keeps it in one of two places. One in a folder of the person's, which comes
        // first where programs are looked for, is never the one.
        let only = |there: &'static [&'static str]| {
            move |place: &Path| there.iter().any(|one| Path::new(one) == place)
        };
        let everywhere = only(&["/usr/bin/curl", "/bin/curl", "/home/zoe/.local/bin/curl"]);
        assert_eq!(
            program("linux", None, everywhere),
            Path::new("/usr/bin/curl")
        );
        let in_bin = only(&["/bin/curl", "/home/zoe/.local/bin/curl"]);
        assert_eq!(program("linux", None, in_bin), Path::new("/bin/curl"));
        // In neither: wherever programs are looked for.
        assert_eq!(program("linux", None, nowhere), Path::new("curl"));
    }

    #[test]
    fn curl_is_not_told_which_certificates_count() {
        let curl = curl();
        // Taken out of its environment, and nothing else is: a proxy is passed on.
        let changed: Vec<_> = curl.get_envs().collect();
        let taken_out = ["CURL_CA_BUNDLE", "SSL_CERT_FILE", "SSL_CERT_DIR"];
        assert_eq!(changed.len(), taken_out.len());
        for name in taken_out {
            assert!(changed.contains(&(OsStr::new(name), None)), "{name}");
        }
        for (name, _) in changed {
            let name = name.to_string_lossy().to_lowercase();
            assert!(!name.contains("proxy"), "{name}");
        }
        // And it's the system's own, also when that is asked for real.
        let system = std::env::consts::OS;
        let own = program(system, None, |place| place.is_file());
        if system != "windows" {
            assert_eq!(curl.get_program(), own);
        }
        assert!(curl.get_args().next().is_none());
    }

    #[test]
    fn the_number_after_the_answer_is_read() {
        assert_eq!(apart(b"[]\n200"), Some((b"[]".as_slice(), 200)));
        // An answer that says no isn't printed, and its number is.
        assert_eq!(apart(b"\n403"), Some((b"".as_slice(), 403)));
        assert_eq!(apart(b"\n000"), Some((b"".as_slice(), 0)));
        // Only the last line counts, whatever the answer itself ends in.
        assert_eq!(apart(b"[]\n404\n200"), Some((b"[]\n404".as_slice(), 200)));
        for not_one in [
            b"".as_slice(),
            b"200",
            b"[]200",
            b"[]\n20",
            b"[]\n2000",
            b"[]\n+20",
            b"[]\n 20",
            b"[]\n2x0",
            b"[]\n200\n",
            b"[]\r200",
        ] {
            assert_eq!(apart(not_one), None, "{}", String::from_utf8_lossy(not_one));
        }
    }

    #[test]
    fn what_curl_ends_with_says_what_went_wrong() {
        let good = answer("v0.4.0", PAGE);
        let good = good.as_bytes();
        assert_eq!(
            after(Some(0), &printed(good, 200)),
            Ok(release(Version(0, 4, 0), PAGE))
        );
        // No name for GitHub, or no way through to it.
        for ended in [5, 6, 7] {
            assert_eq!(after(Some(ended), b"\n000"), Err(Problem::Offline));
            assert_eq!(after(Some(ended), b""), Err(Problem::Offline));
        }
        // GitHub said no because too many asked from this network in the last hour.
        for number in [403, 429] {
            let ended = after(Some(22), &printed(b"", number));
            assert_eq!(ended, Err(Problem::TooMany), "{number}");
        }
        // It said no for another reason, as it does while the repository is private.
        for number in [404, 401, 410, 451, 500, 502, 503] {
            let ended = after(Some(22), &printed(b"", number));
            assert_eq!(ended, Err(Problem::NoReleases), "{number}");
        }
        assert_eq!(after(Some(22), b""), Err(Problem::NoReleases));
        assert_eq!(after(Some(63), b"\n200"), Err(Problem::NoReleases));
        // Those two numbers only mean that when curl itself says GitHub said no.
        for number in [403, 429] {
            let ended = after(Some(0), &printed(good, number));
            assert_eq!(ended, Err(Problem::NoReleases), "{number}");
        }
        // It ended well, and GitHub pointed somewhere else or sent nothing. Nobody follows.
        for number in [301, 302, 204, 304] {
            let ended = after(Some(0), &printed(good, number));
            assert_eq!(ended, Err(Problem::NoReleases), "{number}");
        }
        // It ended well without saying which number: that isn't what was asked for.
        assert_eq!(after(Some(0), good), Err(Problem::Silent));
        // Too slow, cut off, not GitHub at the other end, or stopped from outside.
        for ended in [
            Some(28),
            Some(35),
            Some(52),
            Some(56),
            Some(60),
            Some(1),
            None,
        ] {
            assert_eq!(after(ended, b"\n000"), Err(Problem::Silent), "{ended:?}");
            // Whatever came with it isn't read, whatever number it claims.
            assert_eq!(after(ended, &printed(good, 200)), Err(Problem::Silent));
            assert_eq!(after(ended, &printed(b"", 403)), Err(Problem::Silent));
        }
    }

    #[test]
    fn the_line_says_how_it_stands() {
        let words = |check: &Check, by_command| {
            let says = says(check, by_command);
            (says.title, says.detail.unwrap_or_default(), says.press)
        };
        let both = |check: &Check| {
            assert_eq!(words(check, true), words(check, false));
            words(check, true)
        };
        assert_eq!(
            both(&Check::Before),
            (
                "Check for updates".into(),
                "Asks GitHub for the newest version, and only when you press this".into(),
                Some(Press::Check)
            )
        );
        // While it asks there's nothing to press, so it can't be pressed twice.
        assert_eq!(
            both(&Check::Asking),
            (
                "Checking…".into(),
                "Asking GitHub for the newest version".into(),
                None
            )
        );
        assert_eq!(
            both(&Check::Newest),
            ("This is the newest version".into(), String::new(), None)
        );
        let out = Check::Out(release(Version(0, 10, 0), PAGE));
        assert_eq!(
            words(&out, true),
            (
                "Version 0.10.0 is out".into(),
                "The install command updates SyncBridge when it’s run again".into(),
                Some(Press::Open)
            )
        );
        assert_eq!(
            words(&out, false),
            (
                "Version 0.10.0 is out".into(),
                "The download is on its page".into(),
                Some(Press::Open)
            )
        );
        let failed = [
            (
                Problem::Offline,
                "Couldn’t reach GitHub",
                "Check that this computer is online, then try again",
            ),
            (
                Problem::Silent,
                "GitHub didn’t answer",
                "Try again in a moment",
            ),
            (
                Problem::NoReleases,
                "Couldn’t find SyncBridge’s releases",
                "GitHub has none to show. Try again later",
            ),
            (
                Problem::TooMany,
                "GitHub can’t answer right now",
                "Too many questions came from this network. Try again in an hour",
            ),
            (
                Problem::NoCurl,
                "Couldn’t ask GitHub",
                "That’s done with curl, which this computer doesn’t have. Install curl, then try \
                 again",
            ),
        ];
        for (problem, title, to_do) in failed {
            // What happened, what to do, and the way to do it.
            assert_eq!(
                both(&Check::Failed(problem)),
                (title.into(), to_do.into(), Some(Press::Again))
            );
        }
        assert_eq!(
            [Press::Check, Press::Again, Press::Open].map(Press::name),
            ["Check", "Try again", "Open"]
        );

        // A screen reader hears the button without the line, so its name says what the line says.
        let spoken = |check: &Check| says(check, true).spoken();
        assert_eq!(spoken(&Check::Before).unwrap(), "Check for updates");
        assert_eq!(spoken(&out).unwrap(), "Version 0.10.0 is out. Open");
        assert_eq!(
            spoken(&Check::Failed(Problem::Silent)).unwrap(),
            "GitHub didn’t answer. Try again"
        );
        assert_eq!(spoken(&Check::Asking), None);
        assert_eq!(spoken(&Check::Newest), None);
    }
}
