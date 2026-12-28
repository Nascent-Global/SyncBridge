//! Whether the screen is locked, asked from the part of Linux that keeps track of who is logged
//! in (`systemd-logind`, over D-Bus). GNOME's and KDE's locks tell it. A lock that doesn't, as
//! the small ones for Sway, Hyprland and plain X11 mostly don't, isn't noticed here, and there
//! the phone can still type and click while the lock is up. None of this ran on Linux.

use std::sync::{Mutex, PoisonError};

use zbus::blocking::Connection;
use zbus::blocking::connection::Builder;
use zbus::zvariant::OwnedValue;

use super::PATIENCE;

const LOGIN: &str = "org.freedesktop.login1";
/// The session that whoever asks is in.
const OWN_SESSION: &str = "/org/freedesktop/login1/session/auto";
const SESSION: &str = "org.freedesktop.login1.Session";
const PROPERTIES: &str = "org.freedesktop.DBus.Properties";

/// No where nobody can say. It's asked anew each time, because changes are announced under the
/// session's real name, which isn't the one that's asked here.
pub(in crate::remote) fn is_locked() -> bool {
    static SYSTEM: Mutex<Option<Connection>> = Mutex::new(None);
    let mut system = SYSTEM.lock().unwrap_or_else(PoisonError::into_inner);
    if system.is_none() {
        let reaching = Builder::system().map(|reaching| reaching.method_timeout(PATIENCE));
        *system = reaching.and_then(Builder::build).ok();
    }
    let Some(reached) = system.as_ref() else {
        return false;
    };
    let asked = (SESSION, "LockedHint");
    match reached.call_method(Some(LOGIN), OWN_SESSION, Some(PROPERTIES), "Get", &asked) {
        Ok(said) => {
            let body = said.body();
            let is_locked = body.deserialize::<OwnedValue>().ok();
            is_locked.is_some_and(|is_locked| bool::try_from(is_locked).unwrap_or(false))
        }
        // It answered, and the answer is that it knows no such session.
        Err(zbus::Error::MethodError(..)) => false,
        // It's gone. The next time it's reached anew.
        Err(_) => {
            *system = None;
            false
        }
    }
}
