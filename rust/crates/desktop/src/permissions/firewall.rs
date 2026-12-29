//! The firewall on a Linux computer. A Mac asks about the local network and Windows' firewall
//! asks by itself. Linux asks nobody, and a firewall there keeps the phone out without a word.
//! So SyncBridge looks whether one is on, which needs no password and changes nothing, and asks
//! it to let SyncBridge's four ports in when someone says "Continue". Then the desktop's own
//! password window opens (polkit). SyncBridge never sees the password.
//!
//! It knows two firewalls: firewalld (Fedora, openSUSE, Red Hat) and ufw (Ubuntu). Rules that
//! someone wrote by hand in nftables or iptables can't be seen or asked.
//!
//! Nothing in here is left out of the build on a Mac or on Windows, so that it's checked and
//! tested wherever SyncBridge is built. Only a Linux computer ever calls `look` and `ask`.
//!
//! In a build that's being worked on, a firewall can be pretended, on any system and without
//! touching a real one, so that the line can be seen and its buttons pressed: start SyncBridge
//! with `SYNCBRIDGE_PRETEND_FIREWALL` set to "firewalld" or "ufw". With ":no" after it the
//! password window is closed without a yes, and with ":nowindow" the desktop has none.

use std::fs;
use std::io;
use std::process::{Command, Stdio};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use syncbridge_core::net::computer_ports;

/// Where ufw keeps whether it's switched on. Anyone may read it. What ufw lets in is only told to
/// an administrator.
const UFW_SAYS: &str = "/etc/ufw/ufw.conf";
/// The programs that are started as an administrator, by their whole path: `pkexec` would look a
/// bare name up in the folders of whoever runs SyncBridge.
const UFW: &str = "/usr/sbin/ufw";
const SHELL: &str = "/bin/sh";
/// What asks for the password, by its whole path too, so that nothing of the same name in the
/// person's own folders can show a window in its place.
const PKEXEC: &str = "/usr/bin/pkexec";
/// How long firewalld's tool gets to answer. It's asked again and again, so one that hangs
/// must not keep the others waiting.
const LOOK_TAKES: Duration = Duration::from_secs(5);
const LOOK_EVERY: Duration = Duration::from_millis(50);
/// A question that comes back this fast was never shown to anyone.
const AT_ONCE: Duration = Duration::from_secs(1);
/// What `pkexec` says when the desktop has no program that shows the password window.
const NO_WINDOW: &str = "No authentication agent";

/// The name of what pretends a firewall, and how long its password window stays open.
const PRETEND: &str = "SYNCBRIDGE_PRETEND_FIREWALL";
const PRETEND_TAKES: Duration = Duration::from_secs(2);
/// The pretended firewall was asked, and said yes.
static PRETEND_LETS_IN: AtomicBool = AtomicBool::new(false);

/// Whether this computer has a firewall that asks nobody: a Linux computer, or one that
/// pretends for a look at the line.
pub fn is_here() -> bool {
    cfg!(target_os = "linux") || is_pretended()
}

pub fn is_pretended() -> bool {
    pretended().is_some()
}

/// The firewall that's pretended, and how asking it ends. Never in a build for people.
fn pretended() -> Option<(Kind, Outcome)> {
    static PRETENDED: OnceLock<Option<(Kind, Outcome)>> = OnceLock::new();
    *PRETENDED.get_or_init(|| {
        let word = std::env::var(PRETEND).ok()?;
        pretend(&word).filter(|_| cfg!(debug_assertions))
    })
}

fn pretend(word: &str) -> Option<(Kind, Outcome)> {
    let (kind, ends) = word.split_once(':').unwrap_or((word, "yes"));
    let kind = match kind {
        "firewalld" => Kind::Firewalld,
        "ufw" => Kind::Ufw,
        _ => return None,
    };
    let outcome = match ends {
        "yes" => Outcome::Done,
        "no" => Outcome::Refused,
        "nowindow" => Outcome::NoWindow,
        _ => return None,
    };
    Some((kind, outcome))
}

/// Which firewall is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Firewalld,
    Ufw,
}

/// What looking found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Found {
    /// Nobody has looked yet.
    NotYet,
    /// No firewall that SyncBridge knows is on.
    Nothing,
    /// firewalld is running, and it says whether it lets all four ports in.
    Firewalld { lets_in: bool },
    /// ufw is on. It doesn't tell SyncBridge what it lets in.
    Ufw,
}

impl Found {
    /// The firewall to ask, if one is on.
    pub fn kind(self) -> Option<Kind> {
        match self {
            Found::Firewalld { .. } => Some(Kind::Firewalld),
            Found::Ufw => Some(Kind::Ufw),
            Found::NotYet | Found::Nothing => None,
        }
    }
}

/// How asking the firewall went, since the app started.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Asked {
    NotYet,
    /// The password window is open.
    Waiting,
    /// It was closed without a yes, or the password was wrong.
    Refused,
    /// This desktop has nothing that shows a password window.
    NoWindow,
}

/// How one question to the firewall ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Done,
    Refused,
    NoWindow,
}

impl Outcome {
    /// What's remembered of it. After a yes there's nothing left to say.
    pub fn leaves(self) -> Asked {
        match self {
            Outcome::Done => Asked::NotYet,
            Outcome::Refused => Asked::Refused,
            Outcome::NoWindow => Asked::NoWindow,
        }
    }
}

/// How the "Local network" line stands on Linux.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stands {
    NotLooked,
    /// A firewall is on and SyncBridge isn't let through, as far as anyone can tell.
    Ask,
    /// The desktop's password window is open.
    Asking,
    Allowed,
    /// Someone was asked and didn't say yes.
    Refused,
    /// There's no password window on this desktop, so there's a command to run once.
    ByHand(Kind),
    /// The firewall lets SyncBridge in on its ports, and another program has one of them.
    InTheWay,
}

/// How the line stands. `trusted` is all there is to go by for ufw: it said yes to SyncBridge
/// once, or a phone got through while it was on. `port_taken` is what the engine says when
/// pairing had to move to another port (`Event::PortTaken`). Without a firewall that does no
/// harm, because the phone is told the port, so it's only said while one is on.
pub fn stands(found: Found, asked: Asked, trusted: bool, port_taken: bool) -> Stands {
    let (kind, lets_in) = match found {
        Found::NotYet => return Stands::NotLooked,
        Found::Nothing => return Stands::Allowed,
        Found::Firewalld { lets_in } => (Kind::Firewalld, lets_in),
        Found::Ufw => (Kind::Ufw, trusted),
    };
    match (lets_in, asked) {
        (true, _) if port_taken => Stands::InTheWay,
        (true, _) => Stands::Allowed,
        (false, Asked::NotYet) => Stands::Ask,
        (false, Asked::Waiting) => Stands::Asking,
        (false, Asked::Refused) => Stands::Refused,
        (false, Asked::NoWindow) => Stands::ByHand(kind),
    }
}

/// Whether the phone is known not to get through. With ufw nobody knows before a yes: someone
/// may have opened the ports by hand, so that's no reason to say that anything is wrong.
pub fn is_shut(found: Found, stands: Stands) -> bool {
    stands == Stands::InTheWay || found == (Found::Firewalld { lets_in: false })
}

/// Looks which firewall is on and whether it lets SyncBridge in. It changes nothing and asks
/// nobody for anything. It starts a program, so it's called away from the screen.
pub fn look() -> Found {
    match pretended() {
        Some((Kind::Firewalld, _)) => {
            let lets_in = PRETEND_LETS_IN.load(Ordering::Relaxed);
            return Found::Firewalld { lets_in };
        }
        Some((Kind::Ufw, _)) => return Found::Ufw,
        None => {}
    }
    match firewalld() {
        Some(lets_in) => Found::Firewalld { lets_in },
        None if ufw_is_on() => Found::Ufw,
        None => Found::Nothing,
    }
}

/// Whether firewalld lets the four ports in. `None` if it isn't running or isn't installed: its
/// tool only lists the ports while it runs.
fn firewalld() -> Option<bool> {
    let mut list = quiet("firewall-cmd");
    list.arg("--list-ports").stderr(Stdio::null());
    let ports = said_within(list, LOOK_TAKES)?;
    Some(lets_in(&ports, &computer_ports()))
}

/// What a program printed, if it ended well and within `most`. One that takes longer is
/// stopped. Only for a program that prints a line or two: nothing reads while it runs.
fn said_within(mut command: Command, most: Duration) -> Option<String> {
    let mut running = command.stdout(Stdio::piped()).spawn().ok()?;
    let since = Instant::now();
    let ended = loop {
        match running.try_wait() {
            Ok(Some(ended)) => break ended,
            Ok(None) if since.elapsed() < most => std::thread::sleep(LOOK_EVERY),
            _ => {
                let _ = running.kill();
                let _ = running.wait();
                return None;
            }
        }
    };
    let mut said = String::new();
    let mut printed = running.stdout.take()?;
    // No more than a list of ports could ever be.
    io::Read::read_to_string(&mut io::Read::take(&mut printed, 64 * 1024), &mut said).ok()?;
    ended.success().then_some(said)
}

/// Whether all of `ports` are among what firewalld lists, like "48368/udp 28000-29000/udp".
fn lets_in(listed: &str, ports: &[u16]) -> bool {
    let open: Vec<(u16, u16)> = listed.split_whitespace().filter_map(udp_ports).collect();
    let is_open = |port: &u16| open.iter().any(|(from, to)| (from..=to).contains(&port));
    ports.iter().all(is_open)
}

/// The first and the last port of one entry, if it's about UDP.
fn udp_ports(entry: &str) -> Option<(u16, u16)> {
    let (ports, protocol) = entry.split_once('/')?;
    if protocol != "udp" {
        return None;
    }
    let (from, to) = ports.split_once('-').unwrap_or((ports, ports));
    Some((from.parse().ok()?, to.parse().ok()?))
}

fn ufw_is_on() -> bool {
    fs::read_to_string(UFW_SAYS).is_ok_and(|says| says_enabled(&says))
}

/// Whether ufw's own file says that it's switched on: a line "ENABLED=yes".
fn says_enabled(says: &str) -> bool {
    let is_on = |line: &str| {
        let on = line.trim().split_once('=');
        on.is_some_and(|(name, answer)| {
            name.trim() == "ENABLED" && answer.trim().trim_matches('"').eq_ignore_ascii_case("yes")
        })
    };
    says.lines().any(is_on)
}

/// Asks the firewall to let the four ports in, now and after a restart. The desktop asks for
/// the password in its own window, and this waits until that's answered, so it's called away
/// from the screen. Nothing else in the firewall is touched.
///
/// Everything that's started is written here and made of SyncBridge's own port numbers. Nothing
/// from outside is in it.
pub fn ask(kind: Kind) -> Outcome {
    if let Some((_, outcome)) = pretended() {
        std::thread::sleep(PRETEND_TAKES);
        PRETEND_LETS_IN.store(outcome == Outcome::Done, Ordering::Relaxed);
        return outcome;
    }
    let since = Instant::now();
    // Without this, `pkexec` would ask for the password in the terminal that SyncBridge was
    // started from, where nobody looks.
    let mut ask = quiet(PKEXEC);
    ask.arg("--disable-internal-agent");
    match kind {
        Kind::Ufw => ask.args([UFW, "allow"]).arg(ufw_ports()),
        // firewalld's tool changes either what counts now or what counts after a restart, so
        // it's started twice. One shell does both, so that the password is asked for once.
        Kind::Firewalld => ask.args([SHELL, "-c"]).arg(firewalld_lets_in()),
    };
    let answer = ask.output();
    let answer = answer.map(|answer| {
        let said = String::from_utf8_lossy(&answer.stderr).into_owned();
        (answer.status.code(), said)
    });
    outcome(answer, since.elapsed())
}

/// What became of the question, from how `pkexec` ended: 126 when someone closed the window,
/// 127 when nobody was allowed or nothing could ask, and otherwise what the firewall's own
/// tool ended with.
fn outcome(answer: io::Result<(Option<i32>, String)>, took: Duration) -> Outcome {
    match answer {
        // There's no `pkexec` at all.
        Err(_) => Outcome::NoWindow,
        Ok((Some(0), _)) => Outcome::Done,
        Ok((Some(127), said)) if said.contains(NO_WINDOW) || took < AT_ONCE => Outcome::NoWindow,
        Ok(_) => Outcome::Refused,
    }
}

/// A program of the system's that gets nothing to read, so it can't wait for a keyboard, and
/// that answers in English, so what it says can be told apart.
fn quiet(program: &str) -> Command {
    let mut command = Command::new(program);
    command.stdin(Stdio::null()).env("LC_ALL", "C");
    command
}

/// "--add-port=48368/udp --add-port=48371/udp ...", as firewalld's tool wants the four.
fn add_ports() -> String {
    let ports = computer_ports().map(|port| format!("--add-port={port}/udp"));
    ports.join(" ")
}

/// What the shell runs for firewalld: let them in now, and write it down for after a restart.
fn firewalld_lets_in() -> String {
    let ports = add_ports();
    format!("firewall-cmd {ports} && firewall-cmd --permanent {ports}")
}

/// "48368,48371,28373,28374/udp", as ufw wants the four.
fn ufw_ports() -> String {
    let ports = computer_ports().map(|port| port.to_string());
    format!("{}/udp", ports.join(","))
}

/// The one command to run in a terminal, where no password window can open.
pub fn command(kind: Kind) -> String {
    match kind {
        Kind::Firewalld => format!(
            "sudo firewall-cmd --permanent {} && sudo firewall-cmd --reload",
            add_ports()
        ),
        Kind::Ufw => format!("sudo ufw allow {}", ufw_ports()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const OPEN: Found = Found::Firewalld { lets_in: true };
    const SHUT: Found = Found::Firewalld { lets_in: false };

    #[test]
    fn without_a_firewall_nothing_is_asked() {
        for asked in [Asked::NotYet, Asked::Refused, Asked::NoWindow] {
            assert_eq!(stands(Found::Nothing, asked, false, false), Stands::Allowed);
        }
        // Another port for pairing works there: the phone is told which.
        assert_eq!(
            stands(Found::Nothing, Asked::NotYet, false, true),
            Stands::Allowed
        );
        // Before anyone looked, nothing is claimed.
        assert_eq!(
            stands(Found::NotYet, Asked::NotYet, true, false),
            Stands::NotLooked
        );
    }

    #[test]
    fn firewalld_says_how_it_stands() {
        assert_eq!(stands(OPEN, Asked::NotYet, false, false), Stands::Allowed);
        assert_eq!(stands(SHUT, Asked::NotYet, false, false), Stands::Ask);
        assert_eq!(stands(SHUT, Asked::Waiting, false, false), Stands::Asking);
        assert_eq!(stands(SHUT, Asked::Refused, false, false), Stands::Refused);
        assert_eq!(
            stands(SHUT, Asked::NoWindow, false, false),
            Stands::ByHand(Kind::Firewalld)
        );
        // What it says counts, whatever SyncBridge remembers: someone ran the command, or
        // took the ports out again.
        assert_eq!(stands(OPEN, Asked::NoWindow, false, false), Stands::Allowed);
        assert_eq!(stands(SHUT, Asked::NotYet, true, false), Stands::Ask);
    }

    #[test]
    fn ufw_is_taken_at_its_word() {
        assert_eq!(stands(Found::Ufw, Asked::NotYet, false, false), Stands::Ask);
        assert_eq!(
            stands(Found::Ufw, Asked::NotYet, true, false),
            Stands::Allowed
        );
        assert_eq!(
            stands(Found::Ufw, Asked::NoWindow, false, false),
            Stands::ByHand(Kind::Ufw)
        );
        // Nobody knows what it lets in, so nothing is said to be wrong before a yes.
        assert!(!is_shut(Found::Ufw, Stands::Ask));
        assert!(is_shut(SHUT, Stands::Ask));
        assert!(!is_shut(OPEN, Stands::Allowed));
    }

    #[test]
    fn a_taken_port_is_only_in_the_way_behind_a_firewall() {
        assert_eq!(stands(OPEN, Asked::NotYet, false, true), Stands::InTheWay);
        assert_eq!(
            stands(Found::Ufw, Asked::NotYet, true, true),
            Stands::InTheWay
        );
        assert!(is_shut(OPEN, Stands::InTheWay));
        // First the firewall, then the port: one thing to do at a time.
        assert_eq!(stands(SHUT, Asked::NotYet, false, true), Stands::Ask);
    }

    #[test]
    fn all_four_ports_have_to_be_listed() {
        let ports = computer_ports();
        let all = "48368/udp 48371/udp 28373/udp 28374/udp";
        assert!(lets_in(all, &ports));
        assert!(lets_in("1714-1764/tcp 28000-49000/udp\n", &ports));
        assert!(!lets_in("48368/udp 48371/udp 28373/udp", &ports));
        // The same numbers for TCP are no use.
        assert!(!lets_in(&all.replace("udp", "tcp"), &ports));
        assert!(!lets_in("", &ports));
        assert!(!lets_in("udp 48368 /udp -/udp 70000/udp", &ports));
        assert_eq!(udp_ports("28373-28374/udp"), Some((28373, 28374)));
        assert_eq!(udp_ports("28373/udp"), Some((28373, 28373)));
        assert_eq!(udp_ports("28373"), None);
    }

    #[test]
    fn ufw_says_in_its_file_whether_it_is_on() {
        assert!(says_enabled("# comment\nENABLED=yes\nLOGLEVEL=low\n"));
        assert!(says_enabled("ENABLED=\"YES\""));
        assert!(!says_enabled("ENABLED=no\n"));
        assert!(!says_enabled("# ENABLED=yes\n"));
        assert!(!says_enabled("NOT_ENABLED=yes\n"));
        assert!(!says_enabled(""));
    }

    #[test]
    fn a_question_nobody_saw_is_told_from_a_no() {
        let ended = |code, said: &str, took| outcome(Ok((code, said.to_owned())), took);
        let (soon, later) = (Duration::from_millis(50), Duration::from_secs(20));
        assert_eq!(ended(Some(0), "", later), Outcome::Done);
        // Someone closed the window.
        assert_eq!(ended(Some(126), "", later), Outcome::Refused);
        // The wrong password, three times.
        assert_eq!(ended(Some(127), "Not authorized", later), Outcome::Refused);
        // Nothing on this desktop could ask.
        let nobody = "Error executing command as another user: No authentication agent found.";
        assert_eq!(ended(Some(127), nobody, later), Outcome::NoWindow);
        assert_eq!(ended(Some(127), "", soon), Outcome::NoWindow);
        let missing = io::Error::from(io::ErrorKind::NotFound);
        assert_eq!(outcome(Err(missing), soon), Outcome::NoWindow);
        // The firewall's own tool failed, or something ended it.
        assert_eq!(ended(Some(1), "", later), Outcome::Refused);
        assert_eq!(ended(None, "", later), Outcome::Refused);
        // What stays of each.
        assert_eq!(Outcome::Done.leaves(), Asked::NotYet);
        assert_eq!(Outcome::Refused.leaves(), Asked::Refused);
        assert_eq!(Outcome::NoWindow.leaves(), Asked::NoWindow);
    }

    #[cfg(unix)]
    #[test]
    fn a_program_that_hangs_is_not_waited_for() {
        let mut says = Command::new("/bin/echo");
        says.arg("48368/udp");
        let said = said_within(says, Duration::from_secs(5));
        assert_eq!(said.as_deref(), Some("48368/udp\n"));
        // It would take a minute, and gets a fifth of a second.
        let mut hangs = Command::new("/bin/sleep");
        hangs.arg("60");
        let since = Instant::now();
        assert_eq!(said_within(hangs, Duration::from_millis(200)), None);
        assert!(since.elapsed() < Duration::from_secs(5));
        // One that isn't there, and one that ends badly, said nothing that counts.
        assert_eq!(
            said_within(Command::new("/no/such/program"), LOOK_TAKES),
            None
        );
        assert_eq!(
            said_within(Command::new("/usr/bin/false"), LOOK_TAKES),
            None
        );
    }

    #[test]
    fn a_firewall_can_be_pretended_in_three_ways() {
        assert_eq!(pretend("firewalld"), Some((Kind::Firewalld, Outcome::Done)));
        assert_eq!(pretend("ufw:yes"), Some((Kind::Ufw, Outcome::Done)));
        assert_eq!(
            pretend("firewalld:no"),
            Some((Kind::Firewalld, Outcome::Refused))
        );
        assert_eq!(
            pretend("ufw:nowindow"),
            Some((Kind::Ufw, Outcome::NoWindow))
        );
        // Anything else pretends nothing.
        for word in ["", "yes", "iptables", "ufw:maybe", "firewalld:"] {
            assert_eq!(pretend(word), None, "{word}");
        }
    }

    #[test]
    fn only_the_four_ports_are_asked_for() {
        assert_eq!(ufw_ports(), "48368,48371,28373,28374/udp");
        let ports = "--add-port=48368/udp --add-port=48371/udp --add-port=28373/udp \
                     --add-port=28374/udp";
        assert_eq!(add_ports(), ports);
        assert_eq!(
            firewalld_lets_in(),
            format!("firewall-cmd {ports} && firewall-cmd --permanent {ports}")
        );
        assert_eq!(
            command(Kind::Firewalld),
            format!("sudo firewall-cmd --permanent {ports} && sudo firewall-cmd --reload")
        );
        assert_eq!(
            command(Kind::Ufw),
            "sudo ufw allow 48368,48371,28373,28374/udp"
        );
        // Nothing that a shell would read as more than a word of a command.
        let plain = |text: &str| !text.contains(['$', '`', ';', '|', '>', '<', '\'', '"', '\\']);
        assert!(plain(&firewalld_lets_in()) && plain(&ufw_ports()));
        assert_eq!(Found::Ufw.kind(), Some(Kind::Ufw));
        assert_eq!(Found::Nothing.kind(), None);
    }
}
