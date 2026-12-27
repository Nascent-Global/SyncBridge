//! Where SyncBridge keeps things on this computer.

use std::io;
use std::path::PathBuf;

/// For the app's own files, like this device's identity.
pub fn data() -> io::Result<PathBuf> {
    if cfg!(target_os = "macos") {
        return Ok(home()?.join("Library/Application Support/SyncBridge"));
    }
    if cfg!(windows) {
        // The folder Windows gives each person for what their programs keep.
        return match std::env::var_os("APPDATA").map(PathBuf::from) {
            Some(folder) if folder.is_absolute() => Ok(folder.join("SyncBridge")),
            _ => Ok(home()?.join("AppData").join("Roaming").join("SyncBridge")),
        };
    }
    match std::env::var_os("XDG_DATA_HOME").map(PathBuf::from) {
        Some(folder) if folder.is_absolute() => Ok(folder.join("syncbridge")),
        _ => Ok(home()?.join(".local/share/syncbridge")),
    }
}

/// Where received files go.
pub fn received() -> io::Result<PathBuf> {
    Ok(home()?.join("Downloads").join("SyncBridge"))
}

fn home() -> io::Result<PathBuf> {
    std::env::home_dir().ok_or_else(|| io::Error::other("This account has no home folder"))
}
