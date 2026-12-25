//! Files handed to SyncBridge from outside its window: "Open With", files dropped on the Dock
//! icon, "Send to phone" in the Finder's right-click menu, "SyncBridge" in the Share menu, and
//! files named on the command line.
//!
//! They all end up in one channel, which `background.rs` reads. Each message is what was handed
//! over in one go.

#[cfg(target_os = "macos")]
mod service;
#[cfg(target_os = "macos")]
pub use service::Service;

use std::ffi::OsString;
use std::path::PathBuf;

use futures_channel::mpsc::{UnboundedReceiver, UnboundedSender, unbounded};

/// Where files are handed in. The system does that from outside GPUI, so it can't reach the app
/// itself.
pub type Handed = UnboundedSender<Vec<PathBuf>>;
pub type Arrivals = UnboundedReceiver<Vec<PathBuf>>;

pub fn channel() -> (Handed, Arrivals) {
    unbounded()
}

/// Only the Finder has such a menu entry.
#[cfg(not(target_os = "macos"))]
pub struct Service;

#[cfg(not(target_os = "macos"))]
impl Service {
    pub fn start(_: Handed) -> Option<Self> {
        None
    }

    pub fn started_the_app() -> bool {
        false
    }
}

/// The files and folders named on the command line. A file manager's "Open With" starts the app
/// like that on Linux. Options, and names of things that aren't there, are left out.
pub fn from_arguments(arguments: impl Iterator<Item = OsString>) -> Vec<PathBuf> {
    let paths = arguments.filter_map(|argument| {
        let text = argument.to_string_lossy();
        if text.starts_with('-') {
            return None;
        }
        let path = match path_from_url(&text) {
            Some(path) => path,
            None => PathBuf::from(&argument),
        };
        // Where it is, however the app was started.
        std::path::absolute(path).ok()
    });
    paths.filter(|path| path.exists()).collect()
}

/// The files among what the system asked the app to open. It names them as addresses: one for
/// each file, like `file:///Users/me/My%20notes.txt`, or one from the Share menu with all of
/// them in it.
pub fn from_urls(urls: &[String]) -> Vec<PathBuf> {
    let files = urls.iter().flat_map(|url| match shared_paths(url) {
        Some(shared) => shared,
        None => path_from_url(url).into_iter().collect(),
    });
    files.collect()
}

/// `None` if it isn't the address of a file on this computer.
fn path_from_url(url: &str) -> Option<PathBuf> {
    let rest = url.strip_prefix("file://")?;
    // Between the slashes there can be the name of this computer.
    let path = &rest[rest.find('/')?..];
    let host = &rest[..rest.len() - path.len()];
    if !host.is_empty() && host != "localhost" {
        return None;
    }
    plain(path).map(PathBuf::from)
}

/// The files in an address from the Share menu, like
/// `syncbridge-send:?file=%2FUsers%2Fme%2FBeach%2Ejpg&file=%2FUsers%2Fme%2FTrip`. `None` if it
/// isn't one. `share-extension/Share.swift` writes them, and `Info.plist` says that such
/// addresses are for this app.
fn shared_paths(url: &str) -> Option<Vec<PathBuf>> {
    let files = url.strip_prefix("syncbridge-send:")?;
    let files = files.strip_prefix('?').unwrap_or(files);
    let paths = files
        .split('&')
        .filter_map(|file| plain(file.strip_prefix("file=")?))
        .map(PathBuf::from);
    // Anyone can make up such an address. A file is only meant if it says where it is in full.
    Some(paths.filter(|path| path.is_absolute()).collect())
}

/// The text behind an address, where anything but plain letters is written as a percent sign
/// and two digits. `None` if it's cut off halfway, or isn't text.
fn plain(escaped: &str) -> Option<String> {
    let mut bytes = Vec::with_capacity(escaped.len());
    let mut letters = escaped.bytes();
    while let Some(letter) = letters.next() {
        if letter == b'%' {
            let digits = [letters.next()?, letters.next()?];
            let digits = std::str::from_utf8(&digits).ok()?;
            bytes.push(u8::from_str_radix(digits, 16).ok()?);
        } else {
            bytes.push(letter);
        }
    }
    String::from_utf8(bytes).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_addresses_of_files() {
        let path = |url| path_from_url(url).map(|path| path.to_string_lossy().into_owned());
        assert_eq!(
            path("file:///Users/zoe/My%20notes.txt").as_deref(),
            Some("/Users/zoe/My notes.txt")
        );
        assert_eq!(
            path("file://localhost/Users/zo%C3%AB/Trip/").as_deref(),
            Some("/Users/zoë/Trip/")
        );
        assert_eq!(path("file:///100%25.txt").as_deref(), Some("/100%.txt"));

        // Not files, or not on this computer.
        assert_eq!(path("https://example.com/a.txt"), None);
        assert_eq!(path("file://elsewhere/a.txt"), None);
        assert_eq!(path("syncbridge://192.168.1.5/abc"), None);
        // Cut off halfway.
        assert_eq!(path("file:///a%2"), None);
        assert_eq!(path("file:///a%zz"), None);

        let urls = ["file:///a/b".to_owned(), "mailto:someone".to_owned()];
        assert_eq!(from_urls(&urls), [PathBuf::from("/a/b")]);
    }

    #[test]
    fn reads_what_the_share_menu_hands_over() {
        // As the extension wrote it, for a file with an awkward name and a folder.
        let shared = "syncbridge-send:?file=%2FUsers%2Fzoe%2FZoe%CC%88%20%26%20100%25%20%3D%20\
                      ok%3F%2Etxt&file=%2FUsers%2Fzoe%2FTrip";
        let expected = [
            PathBuf::from("/Users/zoe/Zoe\u{308} & 100% = ok?.txt"),
            PathBuf::from("/Users/zoe/Trip"),
        ];
        assert_eq!(shared_paths(shared).unwrap(), expected);
        // Together with a file that was opened the usual way.
        let urls = [shared.to_owned(), "file:///a/b".to_owned()];
        assert_eq!(from_urls(&urls).len(), 3);

        // Nothing in it, or nothing that says where a file is.
        assert_eq!(
            shared_paths("syncbridge-send:").unwrap(),
            Vec::<PathBuf>::new()
        );
        let odd = "syncbridge-send:?file=notes.txt&name=%2Fa&file=%2Fa%2&file=&file=%2Fb";
        assert_eq!(shared_paths(odd).unwrap(), [PathBuf::from("/b")]);
        // Other addresses aren't its business.
        assert_eq!(shared_paths("file:///a/b"), None);
        assert_eq!(shared_paths("syncbridge://192.168.1.5/abc"), None);
    }

    #[test]
    fn takes_files_from_the_command_line() {
        let folder =
            std::env::temp_dir().join(format!("syncbridge-outside-{}", std::process::id()));
        let file = folder.join("a b.txt");
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(&file, "hello").unwrap();

        let address = format!("file://{}", file.to_string_lossy().replace(' ', "%20"));
        let arguments = [
            "--in-background".into(),
            file.clone().into_os_string(),
            folder.join("not there").into_os_string(),
            address.into(),
            folder.clone().into_os_string(),
        ];
        let found = from_arguments(arguments.into_iter());
        assert_eq!(found, [file.clone(), file, folder.clone()]);

        std::fs::remove_dir_all(folder).unwrap();
    }
}
