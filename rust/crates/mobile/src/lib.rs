//! The bridge between the Android app and `core`.
//!
//! Kotlin can't call Rust by itself. Everything marked `uniffi` here gets a Kotlin twin, written
//! by the `uniffi-bindgen` tool, and that twin calls into this library.
//!
//! The app asks for things with the functions of `Engine`, and reads what happened with
//! `Engine::events`, a few times a second. Nothing here waits for the network, with one
//! exception: ending a pairing or a connection says goodbye first, which can take half a second.
//! So the app calls these from a background thread.

mod events;

use std::fs::File;
use std::io;
use std::os::fd::{FromRawFd, RawFd};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use syncbridge_core::net::{
    Alert, Code, Details, Device, FileToSend, Found, Identity, Link, Me, Paired, Save, Search,
    Session, Side,
};

pub use events::{Computer, EngineError, EngineEvent, Problem};

uniffi::setup_scaffolding!();

/// One per app. It remembers who this phone is and which computer it belongs to.
#[derive(uniffi::Object)]
pub struct Engine {
    /// The app's own folder, where no other app can read.
    folder: PathBuf,
    name: String,
    model: String,
    state: Mutex<State>,
}

#[derive(Default)]
struct State {
    search: Option<Search>,
    pairing: Option<Session>,
    link: Option<Link>,
    computer: Option<Device>,
}

type Result<T> = std::result::Result<T, EngineError>;

#[uniffi::export]
impl Engine {
    /// `name` is what the phone is called, like "Pixel 9", and `model` what it is.
    #[uniffi::constructor]
    pub fn new(folder: String, name: String, model: String) -> Result<Arc<Self>> {
        let engine = Self {
            folder: folder.into(),
            name,
            model,
            state: Mutex::default(),
        };
        // Makes the identity on the first start, so a problem with it shows up right away.
        engine.identity()?;
        // The one paired most recently. There's only ever one.
        let computer = engine.paired()?.devices().last().cloned();
        let mut state = engine.lock();
        state.computer = computer;
        engine.start_link(&mut state)?;
        drop(state);
        Ok(Arc::new(engine))
    }

    /// What other devices recognise this phone by.
    pub fn fingerprint(&self) -> Result<String> {
        Ok(self.identity()?.fingerprint().to_string())
    }

    /// The computer this phone belongs to.
    pub fn computer(&self) -> Option<Computer> {
        self.lock().computer.as_ref().map(Computer::of)
    }

    /// Starts looking for computers on this network. Android must have allowed that.
    pub fn look(&self) -> Result<()> {
        let mut state = self.lock();
        if state.search.is_none() {
            state.search = Some(Search::start(Side::Computer)?);
        }
        Ok(())
    }

    pub fn stop_looking(&self) {
        self.lock().search = None;
    }

    /// The computers that answered lately, in the order they were found.
    pub fn nearby(&self) -> Vec<Computer> {
        let found = self.lock().search.as_ref().map(Search::devices);
        found
            .unwrap_or_default()
            .iter()
            .map(Computer::found)
            .collect()
    }

    /// True when the network can't be searched: no connection, or no permission.
    pub fn is_blocked(&self) -> bool {
        self.lock().search.as_ref().is_some_and(Search::is_blocked)
    }

    /// Asks a computer from `nearby` to pair. Both then show a number: see `EngineEvent::Number`.
    pub fn connect(&self, id: String) -> Result<()> {
        let mut state = self.lock();
        let found = state.search.as_ref().map(Search::devices);
        let found: Option<Found> = found
            .unwrap_or_default()
            .into_iter()
            .find(|found| found.fingerprint.to_string() == id);
        let found = found.ok_or_else(|| EngineError::new("That computer is gone"))?;
        state.pairing = Some(Session::ask(self.me()?, found, self.list())?);
        Ok(())
    }

    /// Pairs with the computer whose QR code said `code`.
    pub fn use_code(&self, code: String) -> Result<()> {
        let code: Code = code.parse().map_err(EngineError::new)?;
        let session = Session::use_code(self.me()?, code, self.list())?;
        self.lock().pairing = Some(session);
        Ok(())
    }

    /// Says whether the computer shows the same number.
    pub fn answer_number(&self, matches: bool) {
        if let Some(pairing) = &self.lock().pairing {
            pairing.answer(matches);
        }
    }

    pub fn stop_pairing(&self) {
        self.lock().pairing = None;
    }

    /// Forgets the computer. It has to be paired again afterwards.
    pub fn disconnect(&self) -> Result<()> {
        let mut state = self.lock();
        state.link = None;
        state.pairing = None;
        state.computer = None;
        Ok(self.paired()?.replace(None)?)
    }

    /// Call this when the network changed, the phone woke up, or someone tapped "Try again".
    pub fn wake(&self) -> Result<()> {
        let mut state = self.lock();
        match &state.link {
            Some(link) => link.wake(),
            // It had given up, or never started.
            None => self.start_link(&mut state)?,
        }
        Ok(())
    }

    /// Offers a file to the computer. `fd` is the open file, which now belongs to the engine, and
    /// `size` is how many bytes it has. Events about it carry the id that this returns.
    pub fn send(&self, fd: i32, name: String, size: u64) -> Result<i64> {
        let file = owned(fd);
        let state = self.lock();
        let link = state
            .link
            .as_ref()
            .ok_or_else(|| EngineError::new("No computer is paired"))?;
        Ok(link.send_open(FileToSend::new(file, name, size)) as i64)
    }

    /// Sends copied text to the computer, for pasting there. `ClipSent` or `ClipFailed` follows,
    /// with the id that this returns.
    pub fn send_clip(&self, text: String) -> Result<i64> {
        let state = self.lock();
        let link = state
            .link
            .as_ref()
            .ok_or_else(|| EngineError::new("No computer is paired"))?;
        Ok(link.send_clip(text) as i64)
    }

    /// Shows a notification from this phone on the computer. `key` is the same for a notification
    /// and what replaces it later. Nothing follows, and while the computer is away it's dropped.
    pub fn send_alert(&self, key: String, app: String, title: String, text: String) {
        if let Some(link) = &self.lock().link {
            link.send_alert(Alert {
                key,
                app,
                title,
                text,
            });
        }
    }

    /// Tells the computer about this phone, for its sidebar: the system, like "Android 16", and
    /// the battery from 0 to 100. Nothing follows, and while the computer is away it's dropped.
    pub fn send_details(&self, os: Option<String>, battery: Option<u8>, is_charging: bool) {
        if let Some(link) = &self.lock().link {
            link.send_details(Details {
                os,
                battery: battery.map(|percent| (percent.min(100), is_charging)),
                ..Details::default()
            });
        }
    }

    /// Says yes to a file that was offered. It's written into `fd`, an open and empty file, which
    /// now belongs to the engine.
    pub fn accept(&self, id: i64, fd: i32) {
        let file = owned(fd);
        if let Some(link) = &self.lock().link {
            link.accept(id as u64, Save::To(file));
        }
    }

    /// Says yes to a folder that was offered. It's saved in `place`, a folder this app may write
    /// to, under its own name, or "name (2)" and so on if that's taken.
    pub fn accept_folder(&self, id: i64, place: String) {
        if let Some(link) = &self.lock().link {
            link.accept(id as u64, Save::In(place.into()));
        }
    }

    pub fn decline(&self, id: i64) {
        if let Some(link) = &self.lock().link {
            link.decline(id as u64);
        }
    }

    /// Stops one file, in either direction.
    pub fn cancel(&self, id: i64) {
        if let Some(link) = &self.lock().link {
            link.cancel(id as u64);
        }
    }

    /// Everything that happened since the last call, oldest first.
    pub fn events(&self) -> Vec<EngineEvent> {
        let mut state = self.lock();
        let mut events = Vec::new();
        self.pairing_events(&mut state, &mut events);
        self.link_events(&mut state, &mut events);
        events
    }
}

impl Engine {
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn identity(&self) -> io::Result<Identity> {
        Identity::load_or_create(&self.folder.join("identity"))
    }

    /// Where the paired computer is remembered.
    fn list(&self) -> PathBuf {
        self.folder.join("paired")
    }

    fn paired(&self) -> io::Result<Paired> {
        Paired::load(&self.list())
    }

    fn me(&self) -> io::Result<Me> {
        Ok(Me {
            identity: self.identity()?,
            name: self.name.clone(),
            model: self.model.clone(),
        })
    }

    /// Stays connected to the computer from now on, if there is one.
    fn start_link(&self, state: &mut State) -> io::Result<()> {
        if let Some(computer) = &state.computer {
            state.link = Some(Link::start(self.identity()?, Side::Phone, computer)?);
        }
        Ok(())
    }
}

/// Takes over an open file from Android.
fn owned(fd: RawFd) -> File {
    // SAFETY: the app hands over a file that it opened and then let go of ("detachFd"), so
    // nothing else uses or closes it. From here on, dropping the `File` closes it.
    unsafe { File::from_raw_fd(fd) }
}

#[cfg(test)]
mod tests;
