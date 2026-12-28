//! The way in on GNOME and KDE under Wayland: the desktop's own door for a program that wants to
//! do what a mouse and a keyboard do, the "RemoteDesktop" portal, which is spoken to over D-Bus.
//! The desktop asks the person itself before it opens the door, and shows that it's open, with
//! its own way to shut it. None of this ran on Linux.
//!
//! The door opens in three steps, and each is answered a moment later, or once the person has
//! answered: a session, what's wanted in it (the keyboard and the pointer), and the start. The
//! start is where the desktop asks. It hands back a token, and with that it doesn't ask the next
//! time. The token is kept in the app's data folder.
//!
//! Letters go by what they mean, and the desktop finds the key. It only finds one for a letter
//! that the keyboard's layout has, so a letter from another alphabet, or a picture, is left out
//! here. The pointer is only told how far to go: no Wayland desktop says where it is.

use std::collections::HashMap;
use std::fs;
use std::io::Write as _;
use std::os::unix::fs::OpenOptionsExt as _;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Instant;

use zbus::blocking::connection::Builder;
use zbus::blocking::{Connection, Proxy};
use zbus::zvariant::{ObjectPath, OwnedObjectPath, OwnedValue, Value};

use super::super::Event;
use super::{Named, PATIENCE, button_code, known_sym, turned};

const DESKTOP: &str = "org.freedesktop.portal.Desktop";
const DOOR: &str = "/org/freedesktop/portal/desktop";
const REMOTE: &str = "org.freedesktop.portal.RemoteDesktop";
const REQUEST: &str = "org.freedesktop.portal.Request";
const SESSION: &str = "org.freedesktop.portal.Session";
/// The portal's numbers for a keyboard and a pointer, together.
const KEYBOARD_AND_POINTER: u32 = 1 | 2;
/// Its number for "remember the yes until someone takes it back".
const UNTIL_TAKEN_BACK: u32 = 2;
/// Its numbers for a button or key going down and coming up.
const DOWN: u32 = 1;
const UP: u32 = 0;
/// Its numbers for how a step ended: fine, and the person said no. Everything else went wrong.
const FINE: u32 = 0;
const PERSON_SAID_NO: u32 = 1;
/// The pointer's steps aren't answered, so that none of them waits. Every so many, one is, and
/// that's how it's noticed that the desktop shut the door.
const ANSWER_EVERY: u32 = 20;
/// The token's file in the app's data folder, and how long a token is. The portal only takes
/// one that's written like "7f1e0c0a-52c1-4e55-9d4b-6f0f3c7b1a11".
const TOKEN_FILE: &str = "remote-token";
const TOKEN_LENGTH: usize = 36;

type Options<'a> = HashMap<&'a str, Value<'a>>;

/// Why the door stayed shut.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::remote) enum Shut {
    /// The person said no when the desktop asked.
    PersonSaidNo,
    /// There's no such door here, something went wrong, or nobody waits for it any more.
    NoDoor,
}

/// What's waited for at the desktop right now, so that whoever doesn't want it any more can take
/// it back: the question leaves the screen, and the waiting ends.
#[derive(Clone, Default)]
pub(in crate::remote) struct Ask(Arc<Mutex<Waiting>>);

#[derive(Default)]
struct Waiting {
    desktop: Option<Connection>,
    /// The step that's waited for, by where the desktop keeps it.
    step: Option<String>,
    is_withdrawn: bool,
}

impl Ask {
    /// No once it was taken back.
    fn begin(&self, desktop: &Connection) -> bool {
        let mut waiting = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        waiting.desktop = Some(desktop.clone());
        !waiting.is_withdrawn
    }

    /// No once it was taken back.
    fn wait_for(&self, step: Option<&str>) -> bool {
        let mut waiting = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        waiting.step = step.map(str::to_owned);
        !waiting.is_withdrawn
    }

    /// The door is open, and from now on `Portal` looks after it.
    fn is_over(&self) {
        let mut waiting = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        (waiting.desktop, waiting.step) = (None, None);
    }

    /// Nobody wants the door any more. It does no harm at any time, also twice.
    pub fn withdraw(&self) {
        let (desktop, step) = {
            let mut waiting = self.0.lock().unwrap_or_else(PoisonError::into_inner);
            waiting.is_withdrawn = true;
            (waiting.desktop.take(), waiting.step.take())
        };
        let Some(desktop) = desktop else {
            return;
        };
        if let Some(step) = step {
            // The desktop takes its question off the screen. Nobody waits for it to say so.
            let asked = Proxy::new(&desktop, DESKTOP, step, REQUEST);
            let _ = asked.and_then(|asked| asked.call_noreply("Close", &()));
        }
        // Whoever waits for an answer stops waiting, and the desktop forgets the session.
        let _ = desktop.close();
    }
}

/// One thread at a time has it.
pub(in crate::remote) struct Portal {
    desktop: Connection,
    door: Proxy<'static>,
    session: OwnedObjectPath,
    /// How many of the pointer's steps went without an answer.
    unanswered: u32,
    /// The desktop said that it shut the door.
    was_shut_there: Arc<AtomicBool>,
    /// When that was first noticed here.
    noticed: Option<Instant>,
    /// The desktop didn't take something, or didn't answer in time.
    is_broken: bool,
}

impl Portal {
    /// Opens the door. The first time, this waits until the person has answered the desktop's
    /// question, so it's for a thread of its own. `ask` can end the waiting from elsewhere.
    pub fn open(ask: &Ask) -> Result<Self, Shut> {
        let opened = Self::open_in_steps(ask);
        // Whatever came of it, nothing is waited for any more. Without the door, the desktop
        // forgets the session as soon as nobody talks to it.
        ask.is_over();
        opened
    }

    fn open_in_steps(ask: &Ask) -> Result<Self, Shut> {
        // No call waits longer than this for the desktop to take it. The person's answer isn't
        // a call: it comes as a message of its own, whenever it comes.
        let reaching = Builder::session().map(|reaching| reaching.method_timeout(PATIENCE));
        let desktop = reaching
            .and_then(Builder::build)
            .map_err(|_| Shut::NoDoor)?;
        let door = Proxy::new(&desktop, DESKTOP, DOOR, REMOTE).map_err(|_| Shut::NoDoor)?;
        if !ask.begin(&desktop) {
            return Err(Shut::NoDoor);
        }

        let name = session_name();
        let made = step(&desktop, ask, |step| {
            let options: Options = HashMap::from([
                ("handle_token", Value::from(step)),
                ("session_handle_token", Value::from(name.as_str())),
            ]);
            door.call("CreateSession", &(options,))
        })?;
        let session = made.get("session_handle").and_then(place_in);
        let session = session.ok_or(Shut::NoDoor)?;

        let want = |token: Option<&str>| {
            step(&desktop, ask, |step| {
                let mut options: Options = HashMap::from([
                    ("handle_token", Value::from(step)),
                    ("types", Value::from(KEYBOARD_AND_POINTER)),
                    ("persist_mode", Value::from(UNTIL_TAKEN_BACK)),
                ]);
                if let Some(token) = token {
                    options.insert("restore_token", Value::from(token));
                }
                door.call("SelectDevices", &(&session, options))
            })
        };
        let token = kept_token();
        match want(token.as_deref()) {
            // The desktop doesn't take the token. Without it, it asks the person again.
            Err(Shut::NoDoor) if token.is_some() => {
                forget_token();
                want(None)?;
            }
            wanted => drop(wanted?),
        }

        // Here the desktop asks, unless the token still counts. No window of this app is named
        // as the one that asks: the app may have none open.
        let started = step(&desktop, ask, |step| {
            let options: Options = HashMap::from([("handle_token", Value::from(step))]);
            door.call("Start", &(&session, "", options))
        })?;
        let allowed = started
            .get("devices")
            .and_then(|devices| devices.downcast_ref::<u32>().ok());
        if allowed.is_some_and(|allowed| allowed & KEYBOARD_AND_POINTER != KEYBOARD_AND_POINTER) {
            // Half a remote isn't one. The desktop forgets the session when this ends.
            return Err(Shut::PersonSaidNo);
        }
        // A token counts once, so the new one takes the old one's place.
        let token = started
            .get("restore_token")
            .and_then(|token| token.downcast_ref::<&str>().ok());
        if let Some(token) = token.and_then(fine_token) {
            keep_token(token);
        }
        Ok(Self {
            was_shut_there: hear_it_shut(&desktop, &session),
            desktop,
            door,
            session,
            unanswered: 0,
            noticed: None,
            is_broken: false,
        })
    }

    /// Since when it's known here that the desktop shut the door. Someone at the computer ended
    /// it there, or the desktop did by itself, as some do when the screen is locked.
    pub fn shut_there_since(&mut self) -> Option<Instant> {
        if self.noticed.is_none() && self.was_shut_there.load(Ordering::SeqCst) {
            self.noticed = Some(Instant::now());
        }
        self.noticed
    }

    /// The desktop didn't take something, or didn't answer in time. That's nobody's no.
    pub fn is_broken(&self) -> bool {
        self.is_broken
    }

    pub fn post(&mut self, event: Event) {
        match event {
            // A button that's held makes it a drag by itself.
            Event::Move { by, .. } => self.go("NotifyPointerMotion", by.x, by.y),
            // Where the pointer is. Programs count a second click as a double click themselves.
            Event::Button {
                button, is_down, ..
            } => {
                self.press("NotifyPointerButton", button_code(button), is_down);
            }
            Event::Scroll { x, y } => self.go("NotifyPointerAxis", turned(x), turned(y)),
            Event::Key { key, is_down } => self.key(Named::Arrow(key), is_down),
            Event::Media { key, is_down } => self.key(Named::Media(key), is_down),
        }
    }

    /// By Linux's own number for the key, which is the same on every keyboard.
    pub fn key(&mut self, key: Named, is_down: bool) {
        self.press("NotifyKeyboardKeycode", key.code(), is_down);
    }

    /// By what each letter means. The desktop finds its key, with Shift if it needs it.
    pub fn type_text(&mut self, text: &[char]) {
        for sym in text.iter().filter_map(|letter| known_sym(*letter)) {
            self.press("NotifyKeyboardKeysym", sym, true);
            self.press("NotifyKeyboardKeysym", sym, false);
        }
    }

    /// The pointer or the page goes so far.
    fn go(&mut self, how: &str, x: f64, y: f64) {
        self.unanswered += 1;
        let wants_answer = self.unanswered >= ANSWER_EVERY;
        if wants_answer {
            self.unanswered = 0;
        }
        let told = (&self.session, Options::new(), x, y);
        let sent = if wants_answer {
            self.door.call_method(how, &told).map(drop)
        } else {
            self.door.call_noreply(how, &told)
        };
        self.is_broken |= sent.is_err();
    }

    /// A button or a key goes down or comes up. The portal counts all of them in numbers that
    /// can be less than nothing, and none of these is.
    fn press(&mut self, how: &str, which: u32, is_down: bool) {
        let state = if is_down { DOWN } else { UP };
        let told = (&self.session, Options::new(), which as i32, state);
        self.is_broken |= self.door.call_method(how, &told).is_err();
    }
}

impl Drop for Portal {
    /// The desktop stops showing that the door is open. Nobody waits for it to say so, and
    /// whoever listens for the door being shut stops listening.
    fn drop(&mut self) {
        let session = self.session.as_str().to_owned();
        let session = Proxy::new(&self.desktop, DESKTOP, session, SESSION);
        let _ = session.and_then(|session| session.call_noreply("Close", &()));
        let _ = self.desktop.clone().close();
    }
}

/// The place that an answer names. The portal names this one as plain text, which is an old
/// mistake that it keeps. If it's ever put right, the place is taken as it should have been.
fn place_in(answer: &OwnedValue) -> Option<OwnedObjectPath> {
    let as_text = answer.downcast_ref::<&str>().ok();
    let as_text = as_text.and_then(|place| OwnedObjectPath::try_from(place).ok());
    as_text.or_else(|| {
        let place = answer.downcast_ref::<ObjectPath<'_>>().ok()?;
        Some(OwnedObjectPath::from(place))
    })
}

/// Listens, on a thread of its own, for the desktop saying that it shut the door, and says yes
/// here once it did. The thread ends with the door.
fn hear_it_shut(desktop: &Connection, session: &OwnedObjectPath) -> Arc<AtomicBool> {
    let was_shut = Arc::new(AtomicBool::new(false));
    let session = Proxy::new(desktop, DESKTOP, session.as_str().to_owned(), SESSION);
    let shuts = session.and_then(|session| session.receive_signal("Closed"));
    if let Ok(mut shuts) = shuts {
        let hears = was_shut.clone();
        let listening = std::thread::Builder::new().name("remote door bell".into());
        // Without the thread, it's noticed when the desktop stops taking things.
        let _ = listening.spawn(move || {
            if shuts.next().is_some() {
                hears.store(true, Ordering::SeqCst);
            }
        });
    }
    was_shut
}

/// Asks the desktop for one step, and waits for its answer. The desktop answers each step in a
/// place that's made of this program's name on the bus and a name that the program picks, so the
/// answer can be listened for before the step is asked for. `ask` is handed that name.
fn step(
    desktop: &Connection,
    ask: &Ask,
    ask_for: impl FnOnce(&str) -> zbus::Result<OwnedObjectPath>,
) -> Result<HashMap<String, OwnedValue>, Shut> {
    let name = step_name();
    let here = desktop.unique_name().ok_or(Shut::NoDoor)?;
    let place = answer_place(here.as_str(), &name);
    let answers = Proxy::new(desktop, DESKTOP, place.clone(), REQUEST).map_err(|_| Shut::NoDoor)?;
    let mut answers = answers
        .receive_signal("Response")
        .map_err(|_| Shut::NoDoor)?;
    if !ask.wait_for(Some(&place)) {
        return Err(Shut::NoDoor);
    }
    ask_for(&name).map_err(|_| Shut::NoDoor)?;
    // This is where the person takes their time. It ends without an answer once `ask` is
    // withdrawn.
    let answer = answers.next();
    if !ask.wait_for(None) {
        return Err(Shut::NoDoor);
    }
    let answer = answer.ok_or(Shut::NoDoor)?;
    let body = answer.body();
    let (ended, said): (u32, HashMap<String, OwnedValue>) =
        body.deserialize().map_err(|_| Shut::NoDoor)?;
    match ended {
        FINE => Ok(said),
        PERSON_SAID_NO => Err(Shut::PersonSaidNo),
        _ => Err(Shut::NoDoor),
    }
}

/// Where the desktop answers a step: this program's name on the bus without its colon and with
/// its dots as underscores, and then the step's name.
fn answer_place(here: &str, step: &str) -> String {
    let here = here.trim_start_matches(':').replace('.', "_");
    format!("{DOOR}/request/{here}/{step}")
}

/// A name for a step that no other step of this program has.
fn step_name() -> String {
    static STEPS: AtomicU32 = AtomicU32::new(0);
    format!("syncbridge_{}", STEPS.fetch_add(1, Ordering::Relaxed))
}

fn session_name() -> String {
    static SESSIONS: AtomicU32 = AtomicU32::new(0);
    format!(
        "syncbridge_remote_{}",
        SESSIONS.fetch_add(1, Ordering::Relaxed)
    )
}

/// A token is 32 digits, of the kind that also has a to f, in five groups with dashes between
/// them. Anything else isn't kept, and isn't handed back to the desktop: the portal would take
/// that for a mistake and not open the door at all.
fn fine_token(token: &str) -> Option<&str> {
    let is_dash_at = |place: usize| matches!(place, 8 | 13 | 18 | 23);
    let fits = |(place, letter): (usize, char)| match is_dash_at(place) {
        true => letter == '-',
        false => letter.is_ascii_hexdigit(),
    };
    let is_fine = token.len() == TOKEN_LENGTH && token.chars().enumerate().all(fits);
    is_fine.then_some(token)
}

fn token_path() -> Option<PathBuf> {
    Some(syncbridge_core::folders::data().ok()?.join(TOKEN_FILE))
}

/// The token from the last time, if there's one.
fn kept_token() -> Option<String> {
    let path = token_path()?;
    // Not something else that only has the name, and not more than a token can be.
    let about = fs::symlink_metadata(&path).ok()?;
    if !about.is_file() || about.len() > 2 * TOKEN_LENGTH as u64 {
        return None;
    }
    let token = fs::read_to_string(&path).ok()?;
    fine_token(token.trim()).map(str::to_owned)
}

/// The desktop didn't take it, so it isn't tried again.
fn forget_token() {
    if let Some(path) = token_path() {
        let _ = fs::remove_file(path);
    }
}

/// For the next time. Only this person can read it. If it can't be kept, the desktop asks again.
fn keep_token(token: &str) {
    let Some(path) = token_path() else {
        return;
    };
    // The one from before goes first, so that the new one is a file of its own.
    let _ = fs::remove_file(&path);
    let mut making = fs::OpenOptions::new();
    making.write(true).create_new(true).mode(0o600);
    if let Ok(mut file) = making.open(&path) {
        let _ = file.write_all(token.as_bytes());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_answer_is_listened_for_where_the_desktop_will_give_it() {
        assert_eq!(
            answer_place(":1.42", "syncbridge_3"),
            "/org/freedesktop/portal/desktop/request/1_42/syncbridge_3"
        );
        // It's a place that D-Bus takes.
        let place = answer_place(":1.1234", &step_name());
        assert!(ObjectPath::try_from(place.as_str()).is_ok());
        assert_ne!(step_name(), step_name());
        assert_ne!(session_name(), session_name());
    }

    #[test]
    fn only_what_the_portal_would_take_counts_as_a_token() {
        let token = "7f1e0c0a-52c1-4e55-9d4b-6f0f3c7b1a11";
        assert_eq!(fine_token(token), Some(token));
        assert_eq!(
            fine_token("7F1E0C0A-52C1-4E55-9D4B-6F0F3C7B1A11").map(str::len),
            Some(36)
        );
        for not_one in [
            "",
            "two words",
            // Half of one, as after a crash while it was written.
            "7f1e0c0a-52c1-4e55",
            // The dashes somewhere else, a letter that's no digit, one too many, and one that
            // only looks like it.
            "7f1e0c0a52c1-4e55-9d4b-6f0f3c7b1a11-",
            "7f1e0c0a-52c1-4e55-9d4b-6f0f3c7b1a1g",
            "7f1e0c0a-52c1-4e55-9d4b-6f0f3c7b1a111",
            "7f1e0c0a-52c1-4e55-9d4b-6f0f3c7b1a1\u{ff11}",
        ] {
            assert_eq!(fine_token(not_one), None, "{not_one}");
        }
    }

    #[test]
    fn the_session_is_found_as_text_and_as_the_place_it_should_be() {
        let place = "/org/freedesktop/portal/desktop/session/1_42/syncbridge_remote_0";
        let as_text = OwnedValue::try_from(Value::from(place)).unwrap();
        assert_eq!(place_in(&as_text).unwrap().as_str(), place);
        let as_place = Value::from(ObjectPath::try_from(place).unwrap());
        let as_place = OwnedValue::try_from(as_place).unwrap();
        assert_eq!(place_in(&as_place).unwrap().as_str(), place);
        // Text that's no place, and something else altogether.
        let no_place = OwnedValue::try_from(Value::from("not a place")).unwrap();
        assert_eq!(place_in(&no_place), None);
        assert_eq!(place_in(&OwnedValue::from(7u32)), None);
    }

    #[test]
    fn taking_it_back_does_no_harm_before_anything_is_asked() {
        let ask = Ask::default();
        assert!(ask.wait_for(Some("/a/step")));
        // No desktop was reached yet, so there's nobody to tell.
        ask.withdraw();
        ask.withdraw();
        assert!(!ask.wait_for(Some("/another/step")));
        assert!(!ask.wait_for(None));
    }
}
