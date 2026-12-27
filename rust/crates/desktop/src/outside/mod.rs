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
use std::path::{Component, Path, PathBuf};

use futures_channel::mpsc::{UnboundedReceiver, UnboundedSender, unbounded};

/// Where files are handed in. The system does that from outside GPUI, so it can't reach the app
/// itself.
pub type Handed = UnboundedSender<Vec<PathBuf>>;
pub type Arrivals = UnboundedReceiver<Vec<PathBuf>>;

/// The most files one address from the Share menu can hand over.
const MOST_SHARED: usize = 100;
/// Where macOS shows its disk a second time: `/Users` is also `/System/Volumes/Data/Users`, and
/// resolving a path doesn't turn one into the other.
const SAME_DISK: &str = "/System/Volumes/Data";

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
/// them in it. Anyone can make up the second kind, so what those may name is limited.
pub fn from_urls(urls: &[String]) -> Vec<PathBuf> {
    let files = urls.iter().flat_map(|url| match shared_paths(url) {
        Some(shared) => shared
            .iter()
            .take(MOST_SHARED)
            .filter_map(|path| allowed(path))
            .collect::<Vec<_>>(),
        None => path_from_url(url).into_iter().collect(),
    });
    files.collect()
}

/// Whether an address is the kind the Share menu hands over, whatever is in it.
pub fn is_shared(url: &str) -> bool {
    shared_paths(url).is_some()
}

/// Where a file from such an address really is, if it may be offered to the phone.
fn allowed(path: &Path) -> Option<PathBuf> {
    let home = std::env::home_dir()?;
    let real_home = home.canonicalize().ok()?;
    let is_fine = |path: &Path| may_offer(path, &home) && may_offer(path, &real_home);
    // Before looking at the disk, because looking can already reach for another computer.
    if !is_fine(path) {
        return None;
    }
    // A shortcut can lead anywhere, so what counts is where it ends up.
    let real = path.canonicalize().ok()?;
    let about = real.metadata().ok()?;
    (is_fine(&real) && (about.is_file() || about.is_dir())).then_some(real)
}

/// Whether an address that anyone can make up may name this path. Nothing hidden, because that's
/// where keys and passwords are, nothing from the Library, and no folder with the whole home
/// folder in it.
fn may_offer(path: &Path, home: &Path) -> bool {
    let (path, home) = (on_the_disk(path), on_the_disk(home));
    let mut parts = path.components();
    let is_full = parts.next() == Some(Component::RootDir);
    let is_plain = |part: Component| match part {
        Component::Normal(name) => !name.as_encoded_bytes().starts_with(b"."),
        // The way back up could lead anywhere.
        _ => false,
    };
    is_full
        // Not the disk itself, or what's right on it, like `/Users` and `/Volumes`.
        && parts.clone().count() > 1
        && parts.all(is_plain)
        && !holds(&path, &home)
        && !holds(&path, Path::new(SAME_DISK))
        // The one for the whole Mac has keys in it too.
        && !holds(Path::new("/Library"), &path)
        && (!holds(&home.join("Library"), &path) || is_in_the_cloud(&path, &home))
}

/// Whether it's in iCloud Drive, or in what another cloud keeps on this Mac. macOS puts those in
/// the Library, but they hold someone's ordinary files. A whole cloud doesn't count, only what's in
/// it.
fn is_in_the_cloud(path: &Path, home: &Path) -> bool {
    // How many parts a path needs after the folder. iCloud's folder is that cloud itself, and the
    // other one has a folder for each cloud in it.
    let folders = [
        ("Library/Mobile Documents/com~apple~CloudDocs", 1),
        ("Library/CloudStorage", 2),
    ];
    folders.iter().any(|(folder, inside)| {
        let folder = home.join(folder);
        holds(&folder, path) && path.components().count() >= folder.components().count() + inside
    })
}

/// The short way to write a path that goes through `SAME_DISK`.
fn on_the_disk(path: &Path) -> PathBuf {
    let same = Path::new(SAME_DISK);
    if !holds(same, path) {
        return path.into();
    }
    let rest = path.components().skip(same.components().count());
    Path::new("/").join(rest.collect::<PathBuf>())
}

/// Whether `path` is `folder`, or somewhere in it. A Mac's disk doesn't mind capitals.
fn holds(folder: &Path, path: &Path) -> bool {
    let mut parts = path.components();
    folder.components().all(|wanted| {
        parts
            .next()
            .is_some_and(|part| part.as_os_str().eq_ignore_ascii_case(wanted.as_os_str()))
    })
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
    let path = plain(path)?;
    Some(PathBuf::from(if cfg!(windows) {
        without_slash_before_disk(&path)
    } else {
        &path
    }))
}

/// On Windows the address of a file has a slash before the letter of its disk, like
/// `/C:/Users/zoe`, and that slash isn't part of where the file is.
fn without_slash_before_disk(path: &str) -> &str {
    let mut letters = path.bytes();
    let starts_with_disk = letters.next() == Some(b'/')
        && letters
            .next()
            .is_some_and(|letter| letter.is_ascii_alphabetic())
        && letters.next() == Some(b':');
    if starts_with_disk { &path[1..] } else { path }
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
    fn an_address_from_windows_names_its_disk() {
        assert_eq!(
            without_slash_before_disk("/C:/Users/zoe/a.txt"),
            "C:/Users/zoe/a.txt"
        );
        assert_eq!(without_slash_before_disk("/d:/"), "d:/");
        // Not a disk: a folder with a colon in its name, and a path as other systems write it.
        assert_eq!(
            without_slash_before_disk("/Users/zoe/a.txt"),
            "/Users/zoe/a.txt"
        );
        assert_eq!(without_slash_before_disk("/10:30/a.txt"), "/10:30/a.txt");
        assert_eq!(without_slash_before_disk("C:/a.txt"), "C:/a.txt");
        assert_eq!(without_slash_before_disk(""), "");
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
        assert!(is_shared(shared));
        // Those aren't there. A file that was opened the usual way is passed on as it is.
        let urls = [shared.to_owned(), "file:///a/b".to_owned()];
        assert_eq!(from_urls(&urls), [PathBuf::from("/a/b")]);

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
    fn a_made_up_address_cannot_name_just_anything() {
        let may = |path: &str| may_offer(Path::new(path), Path::new("/Users/zoe"));

        // Ordinary files and folders, wherever they are.
        assert!(may("/Users/zoe/Trip/Beach.jpg"));
        assert!(may("/Users/zoe/Documents"));
        assert!(may("/Users/zoe/Library card.pdf"));
        assert!(may("/Users/Shared/notes.v2.txt"));
        assert!(may("/Volumes/Backup"));
        assert!(may("/Volumes/Backup/Library/a.txt"));
        assert!(may("/System/Volumes/Data/Users/zoe/Beach.jpg"));
        assert!(may("/private/var/folders/x/T/Shared.png"));

        // Anything hidden, or in something hidden.
        assert!(!may("/Users/zoe/.ssh/id_ed25519"));
        assert!(!may("/Users/zoe/.zshrc"));
        assert!(!may("/Volumes/Backup/.keys/a.txt"));
        // The Library, however it's written.
        assert!(!may("/Users/zoe/Library"));
        assert!(!may("/Users/zoe/Library/Keychains/login.keychain-db"));
        assert!(!may("/users/ZOE/library/Keychains/login.keychain-db"));
        assert!(!may("/System/Volumes/Data/Users/zoe/Library/Mail"));
        assert!(!may("/system/volumes/data/Users/zoe/Library/Mail"));
        // Except for what's in a cloud's folder, which macOS keeps there.
        let icloud = "/Users/zoe/Library/Mobile Documents/com~apple~CloudDocs";
        assert!(may(&format!("{icloud}/Trip/Beach.jpg")));
        assert!(may("/Users/zoe/Library/CloudStorage/Dropbox/Beach.jpg"));
        assert!(!may(icloud));
        assert!(!may(&format!("{icloud}/.keys/a.txt")));
        assert!(!may("/Users/zoe/Library/CloudStorage"));
        assert!(!may("/Users/zoe/Library/CloudStorage/Dropbox"));
        assert!(!may("/Library/Keychains/System.keychain"));
        assert!(!may("/Users/zoe/Library/Mobile Documents/iCloud~app/a.txt"));
        // Folders with the home folder in them, and that folder itself.
        assert!(!may("/Users/zoe"));
        assert!(!may("/Users/zoe/"));
        assert!(!may("/Users"));
        assert!(!may("/"));
        assert!(!may("/Volumes"));
        assert!(!may("/System/Volumes"));
        assert!(!may("/System/Volumes/Data"));
        assert!(!may("/System/Volumes/Data/Users"));
        let deep = Path::new("/var/home/zoe");
        assert!(!may_offer(Path::new("/var/home"), deep));
        // Ways back up, and paths that don't say where they start.
        assert!(!may("/Users/zoe/Trip/../Library/Mail"));
        assert!(!may("Users/zoe/Beach.jpg"));
        assert!(!may(""));
    }

    /// Shortcuts and sockets are made here the way only these systems make them.
    #[cfg(unix)]
    #[test]
    fn a_shared_file_counts_by_where_it_really_is() {
        let folder = std::env::temp_dir().join(format!("syncbridge-shared-{}", std::process::id()));
        std::fs::create_dir_all(folder.join(".hidden")).unwrap();
        std::fs::write(folder.join("Beach.jpg"), "sand").unwrap();
        std::fs::write(folder.join(".hidden/key"), "secret").unwrap();
        let link = |to: PathBuf, name: &str| {
            std::os::unix::fs::symlink(to, folder.join(name)).unwrap();
        };
        link(folder.join("Beach.jpg"), "Shortcut");
        link(folder.join(".hidden/key"), "Innocent.txt");
        link(std::env::home_dir().unwrap(), "Home");
        let _pipe = std::os::unix::net::UnixListener::bind(folder.join("socket")).unwrap();

        let real = folder.join("Beach.jpg").canonicalize().unwrap();
        assert_eq!(allowed(&folder.join("Beach.jpg")), Some(real.clone()));
        assert_eq!(allowed(&folder.join("Shortcut")), Some(real.clone()));
        assert_eq!(allowed(&folder), folder.canonicalize().ok());
        // Shortcuts to what may not be named itself.
        assert_eq!(allowed(&folder.join("Innocent.txt")), None);
        assert_eq!(allowed(&folder.join("Home")), None);
        // Not there, and neither a file nor a folder.
        assert_eq!(allowed(&folder.join("Gone.jpg")), None);
        assert_eq!(allowed(&folder.join("socket")), None);

        // No more than a hundred at once.
        let one = format!("&file={}", folder.join("Beach.jpg").to_string_lossy());
        let many = format!("syncbridge-send:?{}", one.repeat(150));
        assert_eq!(from_urls(&[many]), vec![real; MOST_SHARED]);

        std::fs::remove_dir_all(folder).unwrap();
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
