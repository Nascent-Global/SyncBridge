//! Where SyncBridge keeps things on this computer.

use std::io;
use std::path::PathBuf;

/// For the app's own files, like this device's identity.
pub fn data() -> io::Result<PathBuf> {
    if cfg!(target_os = "macos") {
        return Ok(home()?.join("Library/Application Support/SyncBridge"));
    }
    match std::env::var_os("XDG_DATA_HOME").map(PathBuf::from) {
        Some(folder) if folder.is_absolute() => Ok(folder.join("syncbridge")),
        _ => Ok(home()?.join(".local/share/syncbridge")),
    }
}

/// Where received files go.
pub fn received() -> io::Result<PathBuf> {
    Ok(home()?.join("Downloads/SyncBridge"))
}

fn home() -> io::Result<PathBuf> {
    std::env::home_dir().ok_or_else(|| io::Error::other("This account has no home folder"))
}
