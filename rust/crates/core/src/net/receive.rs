use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use quinn::{RecvStream, SendStream};
use tokio::fs::{self, File, OpenOptions};
use tokio::io::AsyncWriteExt;

use super::protocol::{self, Outgoing};
use super::{Error, Result};

/// A file or a folder another device wants to send. Dropping it tells the other device that we
/// gave up.
pub(super) struct Offer {
    /// Safe to use as a file name, whatever the other device sent.
    pub name: String,
    /// For a folder, all its files together.
    pub size: u64,
    /// How many files, when it's a folder.
    pub folder: Option<u32>,
    to: Outgoing,
    from: RecvStream,
}

impl Offer {
    /// Reads what a stream about a file starts with.
    pub async fn read(to: SendStream, mut from: RecvStream) -> Result<Self> {
        let to = Outgoing::new(to);
        let (name, size) = protocol::read_offer(&mut from).await?;
        Ok(Self {
            name: safe_name(&name),
            size,
            folder: None,
            to,
            from,
        })
    }

    /// Reads what a stream about a folder starts with.
    pub async fn read_folder(to: SendStream, mut from: RecvStream) -> Result<Self> {
        let to = Outgoing::new(to);
        let (name, size, files) = protocol::read_folder_offer(&mut from).await?;
        Ok(Self {
            name: safe_name(&name),
            size,
            folder: Some(files),
            to,
            from,
        })
    }

    /// Waits until the other device takes the offer back, or the connection ends.
    pub async fn withdrawn(&mut self) -> Error {
        match self.from.received_reset().await {
            Ok(_) => Error::Cancelled,
            Err(error) => error.into(),
        }
    }

    pub async fn decline(mut self) -> Result<()> {
        protocol::write_answer(&mut self.to, false).await?;
        self.to.finish().await;
        Ok(())
    }

    /// Saves the file, or the whole folder, in `folder` and returns where it ended up.
    /// `on_progress` gets the bytes received so far. Drop the future to cancel.
    pub async fn accept(mut self, folder: &Path, on_progress: impl FnMut(u64)) -> Result<PathBuf> {
        fs::create_dir_all(folder).await?;
        if let Some(files) = self.folder {
            return self.accept_folder(folder, files, on_progress).await;
        }
        let mut partial = Partial::create(folder).await?;
        protocol::write_answer(&mut self.to, true).await?;

        let size = self.size;
        let saved = match download(&mut self.from, &mut partial.file, size, on_progress).await {
            Ok(()) => partial.keep(folder, &self.name).await,
            Err(error) => Err(error),
        };
        self.say_if_saved(saved.is_ok()).await;
        saved
    }

    /// The files arrive in a folder with a hidden name, which gets its real name once all of them
    /// are there. So nobody ever finds half a folder.
    async fn accept_folder(
        mut self,
        folder: &Path,
        files: u32,
        mut on_progress: impl FnMut(u64),
    ) -> Result<PathBuf> {
        let partial = PartialFolder::create(folder).await?;
        protocol::write_answer(&mut self.to, true).await?;

        let download = async {
            let mut before = 0u64;
            for _ in 0..files {
                let (place, size) = protocol::read_inside(&mut self.from).await?;
                // More than was offered, or a path that leads out of the folder.
                let after = before.checked_add(size).filter(|after| *after <= self.size);
                let (Some(after), Some(place)) = (after, safe_place(&place)) else {
                    return Err(Error::BadMessage);
                };
                let path = partial.path.join(place);
                if let Some(parent) = path.parent() {
                    fs::create_dir_all(parent).await?;
                }
                // `create_new`, so that two files with the same path can't replace each other.
                let mut file = OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(path)
                    .await?;
                let progress = |bytes| on_progress(before + bytes);
                download(&mut self.from, &mut file, size, progress).await?;
                before = after;
            }
            if before == self.size {
                Ok(())
            } else {
                Err(Error::BadMessage)
            }
        };
        let saved = match download.await {
            Ok(()) => partial.keep(folder, &self.name).await,
            Err(error) => Err(error),
        };
        self.say_if_saved(saved.is_ok()).await;
        saved
    }

    /// Like `accept`, but writes to a file that something else opened. What to do with half a file
    /// is up to whoever opened it.
    pub async fn accept_into(
        mut self,
        file: std::fs::File,
        on_progress: impl FnMut(u64),
    ) -> Result<()> {
        if self.folder.is_some() {
            let _ = self.decline().await;
            return Err(std::io::Error::other("A folder can't be saved in one file").into());
        }
        protocol::write_answer(&mut self.to, true).await?;
        let size = self.size;
        let saved = download(&mut self.from, &mut file.into(), size, on_progress).await;
        self.say_if_saved(saved.is_ok()).await;
        saved
    }

    async fn say_if_saved(&mut self, is_saved: bool) {
        // The other side may be gone already, and the result here is what matters.
        let _ = protocol::write_answer(&mut self.to, is_saved).await;
        // Closing the connection sooner could lose the answer.
        self.to.finish().await;
    }
}

/// Reads `size` bytes into `file`, then checks them against the checksum that follows.
async fn download(
    from: &mut RecvStream,
    file: &mut File,
    size: u64,
    mut on_progress: impl FnMut(u64),
) -> Result<()> {
    let mut checksum = blake3::Hasher::new();
    let mut chunk = vec![0; protocol::CHUNK];
    let mut received = 0;
    while received < size {
        let wanted = chunk.len().min((size - received) as usize);
        let length = from.read(&mut chunk[..wanted]).await?;
        let length = length.ok_or(Error::BadMessage)?;
        file.write_all(&chunk[..length]).await?;
        checksum.update(&chunk[..length]);
        received += length as u64;
        on_progress(received);
    }

    let mut expected = [0; 32];
    from.read_exact(&mut expected).await?;
    if checksum.finalize() != expected {
        return Err(Error::Damaged);
    }
    // Make sure it's really on the disk before saying so.
    file.sync_all().await?;
    Ok(())
}

/// A file that's still arriving. It deletes itself unless it's kept, also when cancelled.
struct Partial {
    file: File,
    path: Option<PathBuf>,
}

impl Partial {
    async fn create(folder: &Path) -> Result<Self> {
        static COUNT: AtomicU64 = AtomicU64::new(0);
        loop {
            let count = COUNT.fetch_add(1, Ordering::Relaxed);
            let name = format!(".syncbridge-{}-{count}.part", std::process::id());
            let path = folder.join(name);
            match OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&path)
                .await
            {
                Ok(file) => {
                    return Ok(Self {
                        file,
                        path: Some(path),
                    });
                }
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(error) => return Err(error.into()),
            }
        }
    }

    /// Gives the file its real name, or "name (2)" and so on if that's taken.
    async fn keep(mut self, folder: &Path, name: &str) -> Result<PathBuf> {
        let (stem, extension) = match name.rsplit_once('.') {
            Some((stem, extension)) if !stem.is_empty() => (stem, format!(".{extension}")),
            _ => (name, String::new()),
        };
        for count in 1u32.. {
            let target = match count {
                1 => folder.join(name),
                _ => folder.join(format!("{stem} ({count}){extension}")),
            };
            // Renaming would replace an existing file, so claim the name with an empty one first.
            match OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&target)
                .await
            {
                Ok(_) => {}
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(error.into()),
            }
            if let Some(path) = &self.path
                && let Err(error) = fs::rename(path, &target).await
            {
                let _ = fs::remove_file(&target).await;
                return Err(error.into());
            }
            self.path = None;
            return Ok(target);
        }
        unreachable!("a folder can't hold that many files")
    }
}

impl Drop for Partial {
    fn drop(&mut self) {
        if let Some(path) = &self.path {
            let _ = std::fs::remove_file(path);
        }
    }
}

/// A folder that's still arriving. It deletes itself unless it's kept, also when cancelled.
struct PartialFolder {
    path: PathBuf,
    is_kept: bool,
}

impl PartialFolder {
    async fn create(folder: &Path) -> Result<Self> {
        static COUNT: AtomicU64 = AtomicU64::new(0);
        loop {
            let count = COUNT.fetch_add(1, Ordering::Relaxed);
            let name = format!(".syncbridge-{}-{count}.folder", std::process::id());
            let path = folder.join(name);
            match fs::create_dir(&path).await {
                Ok(()) => {
                    let is_kept = false;
                    return Ok(Self { path, is_kept });
                }
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(error) => return Err(error.into()),
            }
        }
    }

    /// Gives the folder its real name, or "name (2)" and so on if that's taken.
    async fn keep(mut self, folder: &Path, name: &str) -> Result<PathBuf> {
        for count in 1u32.. {
            let target = match count {
                1 => folder.join(name),
                _ => folder.join(format!("{name} ({count})")),
            };
            // An empty folder is made first to claim the name. Renaming onto it is allowed, and
            // onto anything else it isn't, so nothing that's already there can be lost.
            match fs::create_dir(&target).await {
                Ok(()) => {}
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(error.into()),
            }
            if let Err(error) = fs::rename(&self.path, &target).await {
                let _ = fs::remove_dir(&target).await;
                return Err(error.into());
            }
            self.is_kept = true;
            return Ok(target);
        }
        unreachable!("a folder can't hold that many folders")
    }
}

impl Drop for PartialFolder {
    fn drop(&mut self) {
        if !self.is_kept {
            let _ = std::fs::remove_dir_all(&self.path);
        }
    }
}

/// Keeps only the last part of a path, so a sender can't choose a folder.
fn safe_name(sent: &str) -> String {
    let last = sent.rsplit(['/', '\\']).next().unwrap_or_default();
    safe_part(last).unwrap_or_else(|| "Unnamed file".into())
}

/// Where a file goes inside a folder that's arriving. Every part is made safe like a file name,
/// and `None` means that the path tried to lead somewhere else, with "..".
fn safe_place(sent: &str) -> Option<PathBuf> {
    /// Deeper than any real folder, and short enough for every disk.
    const MAX_DEPTH: usize = 40;

    let parts = sent.split(['/', '\\']).filter(|part| !part.is_empty());
    let parts: Vec<String> = parts.map(safe_part).collect::<Option<_>>()?;
    (1..=MAX_DEPTH)
        .contains(&parts.len())
        .then(|| parts.iter().collect())
}

/// One name without anything that could surprise a disk. `None` if nothing is left of it, or if
/// it's one of the names that mean "here" and "one up".
fn safe_part(part: &str) -> Option<String> {
    const MAX: usize = 200;

    let clean: String = part.chars().filter(|c| !c.is_control()).collect();
    let clean = clean.trim();
    if clean.chars().all(|c| c == '.') {
        return None;
    }
    if clean.len() <= MAX {
        return Some(clean.into());
    }
    // Too long for some disks. Shorten the middle, so the extension survives.
    let start = clean.floor_char_boundary(MAX - 20);
    let end = clean.ceil_char_boundary(clean.len() - 17);
    Some(format!("{}…{}", &clean[..start], &clean[end..]))
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::super::node::tests::pair;
    use super::super::{Connection, FileToSend, FolderToSend};
    use super::*;

    impl Connection {
        async fn next_offer(&self) -> Result<Offer> {
            let (to, mut from) = self.0.accept_bi().await?;
            match protocol::read_about(&mut from).await? {
                protocol::About::File => Offer::read(to, from).await,
                protocol::About::Folder => Offer::read_folder(to, from).await,
                other => panic!("{other:?}"),
            }
        }

        async fn send_a_folder(&self, path: &Path, on_progress: impl FnMut(u64)) -> Result<()> {
            let folder = FolderToSend::open(path).await?;
            self.send_folder(folder, on_progress).await
        }

        async fn send_file(&self, path: &Path, on_progress: impl FnMut(u64)) -> Result<()> {
            self.send(FileToSend::open(path).await?, on_progress).await
        }
    }

    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str) -> Self {
            let path =
                std::env::temp_dir().join(format!("syncbridge-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&path);
            std::fs::create_dir(&path).unwrap();
            Self(path)
        }

        fn files(&self) -> Vec<String> {
            let files = std::fs::read_dir(&self.0).unwrap();
            let mut names: Vec<_> = files
                .map(|file| file.unwrap().file_name().into_string().unwrap())
                .collect();
            names.sort();
            names
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[tokio::test]
    async fn files_arrive_unchanged_and_replace_nothing() {
        let (_a, _b, to_b, to_a) = pair().await;
        let (outbox, inbox) = (Folder::new("out"), Folder::new("in"));
        let path = outbox.0.join("photo.jpg");

        for (size, expected) in [
            (3_000_001, "photo.jpg"),
            (0, "photo (2).jpg"),
            (1, "photo (3).jpg"),
        ] {
            let data: Vec<u8> = (0..size).map(|i: u32| (i * 7 % 251) as u8).collect();
            std::fs::write(&path, &data).unwrap();
            let (mut sent, mut received) = (0, 0);
            let (sending, receiving) =
                tokio::join!(to_b.send_file(&path, |bytes| sent = bytes), async {
                    let offer = to_a.next_offer().await?;
                    assert_eq!(
                        (offer.name.as_str(), offer.size),
                        ("photo.jpg", size as u64)
                    );
                    offer.accept(&inbox.0, |bytes| received = bytes).await
                });
            sending.unwrap();
            let saved = receiving.unwrap();
            assert_eq!(saved, inbox.0.join(expected));
            assert!(std::fs::read(saved).unwrap() == data);
            assert_eq!((sent, received), (size as u64, size as u64));
        }
        assert_eq!(
            inbox.files(),
            ["photo (2).jpg", "photo (3).jpg", "photo.jpg"]
        );
    }

    #[tokio::test]
    async fn files_that_are_already_open() {
        let (_a, _b, to_b, to_a) = pair().await;
        let folder = Folder::new("open");
        let (from, into) = (folder.0.join("from"), folder.0.join("into"));
        let data = vec![5; 300_000];
        std::fs::write(&from, &data).unwrap();

        let open = || std::fs::File::open(&from).unwrap();
        let file = FileToSend::new(open(), "From Android.jpg".into(), 300_000);
        let (sent, received) = tokio::join!(to_b.send(file, |_| {}), async {
            let offer = to_a.next_offer().await?;
            assert_eq!((&*offer.name, offer.size), ("From Android.jpg", 300_000));
            let file = std::fs::File::create(&into).unwrap();
            offer.accept_into(file, |_| {}).await
        });
        sent.unwrap();
        received.unwrap();
        assert!(std::fs::read(&into).unwrap() == data);

        // Less in it than promised.
        let file = FileToSend::new(open(), "Short.jpg".into(), 300_001);
        let (sent, received) = tokio::join!(to_b.send(file, |_| {}), async {
            let file = std::fs::File::create(&into).unwrap();
            to_a.next_offer().await?.accept_into(file, |_| {}).await
        });
        assert!(matches!(sent, Err(Error::FileChanged)), "{sent:?}");
        assert!(matches!(received, Err(Error::Cancelled)), "{received:?}");
    }

    #[tokio::test]
    async fn several_files_at_once() {
        let (_a, _b, to_b, to_a) = pair().await;
        let (outbox, inbox) = (Folder::new("many-out"), Folder::new("many-in"));
        let paths = ["a", "b", "c"].map(|name| outbox.0.join(name));
        for path in &paths {
            std::fs::write(path, vec![1; 500_000]).unwrap();
        }
        let receive = async {
            let offers = (
                to_a.next_offer().await.unwrap(),
                to_a.next_offer().await.unwrap(),
                to_a.next_offer().await.unwrap(),
            );
            tokio::join!(
                offers.0.accept(&inbox.0, |_| {}),
                offers.1.accept(&inbox.0, |_| {}),
                offers.2.accept(&inbox.0, |_| {})
            )
        };
        let (a, b, c, saved) = tokio::join!(
            to_b.send_file(&paths[0], |_| {}),
            to_b.send_file(&paths[1], |_| {}),
            to_b.send_file(&paths[2], |_| {}),
            receive
        );
        assert!(a.is_ok() && b.is_ok() && c.is_ok());
        assert!(saved.0.is_ok() && saved.1.is_ok() && saved.2.is_ok());
        assert_eq!(inbox.files(), ["a", "b", "c"]);
    }

    #[tokio::test]
    async fn declining_sends_nothing() {
        let (_a, _b, to_b, to_a) = pair().await;
        let outbox = Folder::new("declined");
        let path = outbox.0.join("a.txt");
        std::fs::write(&path, "hello").unwrap();
        let (sending, _) =
            tokio::join!(to_b.send_file(&path, |_| panic!("sent something")), async {
                to_a.next_offer().await.unwrap().decline().await
            });
        assert!(matches!(sending, Err(Error::Declined)));
    }

    #[tokio::test]
    async fn damaged_and_unfinished_files_are_not_kept() {
        let (_a, _b, to_b, to_a) = pair().await;
        let inbox = Folder::new("damaged");

        for finish in [true, false] {
            let send = async {
                let (mut to, mut from) = to_b.0.open_bi().await.unwrap();
                protocol::write_offer(&mut to, "bad.txt", 5).await.unwrap();
                assert!(protocol::read_answer(&mut from).await.unwrap());
                if finish {
                    to.write_all(b"hello").await.unwrap();
                    to.write_all(&[0; 32]).await.unwrap();
                    assert!(!protocol::read_answer(&mut from).await.unwrap());
                } else {
                    to.write_all(b"he").await.unwrap();
                    // Gives up halfway.
                    to.reset(0u32.into()).unwrap();
                }
                from
            };
            let receive = async {
                to_a.next_offer()
                    .await
                    .unwrap()
                    .accept(&inbox.0, |_| {})
                    .await
            };
            let (_from, received) = tokio::join!(send, receive);
            assert!(received.is_err());
            assert_eq!(inbox.files(), [""; 0]);
        }
    }

    #[tokio::test]
    async fn cancelling_cleans_up() {
        let (_a, _b, to_b, to_a) = pair().await;
        let inbox = Folder::new("cancelled");
        let (mut to, _from) = to_b.0.open_bi().await.unwrap();
        protocol::write_offer(&mut to, "slow.txt", 1000)
            .await
            .unwrap();
        to.write_all(b"only a bit").await.unwrap();

        let offer = to_a.next_offer().await.unwrap();
        let receiving = offer.accept(&inbox.0, |_| {});
        assert!(
            tokio::time::timeout(Duration::from_millis(200), receiving)
                .await
                .is_err()
        );
        assert_eq!(inbox.files(), [""; 0]);
    }

    #[tokio::test]
    async fn losing_the_connection_cleans_up() {
        let (a, _b, to_b, to_a) = pair().await;
        let inbox = Folder::new("lost");
        let (mut to, _from) = to_b.0.open_bi().await.unwrap();
        protocol::write_offer(&mut to, "lost.txt", 1000)
            .await
            .unwrap();
        let offer = to_a.next_offer().await.unwrap();
        let (received, ()) = tokio::join!(offer.accept(&inbox.0, |_| {}), a.close());
        assert!(
            matches!(received, Err(Error::Connection(_))),
            "{received:?}"
        );
        assert_eq!(inbox.files(), [""; 0]);
    }

    #[tokio::test]
    async fn folders_arrive_whole_and_replace_nothing() {
        let (_a, _b, to_b, to_a) = pair().await;
        let (outbox, inbox) = (Folder::new("folder-out"), Folder::new("folder-in"));
        let trip = outbox.0.join("Trip");
        let photo: Vec<u8> = (0..300_000).map(|i: u32| (i * 7 % 251) as u8).collect();
        std::fs::create_dir_all(trip.join("2026/June")).unwrap();
        std::fs::create_dir_all(trip.join("2026/Nothing in here")).unwrap();
        std::fs::write(trip.join("notes.txt"), b"sunny").unwrap();
        std::fs::write(trip.join("empty"), b"").unwrap();
        std::fs::write(trip.join("2026/June/beach.jpg"), &photo).unwrap();
        // Neither of these is sent: what the Finder leaves behind, and a shortcut out of the folder.
        std::fs::write(trip.join(".DS_Store"), b"junk").unwrap();
        std::os::unix::fs::symlink(&outbox.0, trip.join("2026/way out")).unwrap();
        let total = photo.len() as u64 + 5;

        for expected in ["Trip", "Trip (2)"] {
            let (mut sent, mut received) = (0, 0);
            let (sending, receiving) =
                tokio::join!(to_b.send_a_folder(&trip, |bytes| sent = bytes), async {
                    let offer = to_a.next_offer().await?;
                    assert_eq!(
                        (offer.name.as_str(), offer.size, offer.folder),
                        ("Trip", total, Some(3))
                    );
                    offer.accept(&inbox.0, |bytes| received = bytes).await
                });
            sending.unwrap();
            let saved = receiving.unwrap();
            assert_eq!(saved, inbox.0.join(expected));
            assert_eq!((sent, received), (total, total));
            assert_eq!(std::fs::read(saved.join("notes.txt")).unwrap(), b"sunny");
            assert_eq!(std::fs::read(saved.join("empty")).unwrap(), b"");
            assert!(std::fs::read(saved.join("2026/June/beach.jpg")).unwrap() == photo);
            let inside = |path: &str| std::fs::read_dir(saved.join(path)).unwrap().count();
            assert_eq!((inside(""), inside("2026")), (3, 1));
        }
        assert_eq!(inbox.files(), ["Trip", "Trip (2)"]);

        // A folder has to go into a folder.
        let (sending, receiving) = tokio::join!(to_b.send_a_folder(&trip, |_| {}), async {
            let file = std::fs::File::create(outbox.0.join("one file")).unwrap();
            to_a.next_offer().await?.accept_into(file, |_| {}).await
        });
        assert!(matches!(sending, Err(Error::Declined)), "{sending:?}");
        assert!(matches!(receiving, Err(Error::Io(_))), "{receiving:?}");
        assert_eq!(inbox.files(), ["Trip", "Trip (2)"]);
    }

    #[tokio::test]
    async fn half_a_folder_is_not_kept() {
        let (_a, _b, to_b, to_a) = pair().await;
        let inbox = Folder::new("half-a-folder");
        let whole = b"all of it";
        let checksum = blake3::hash(whole);

        // The second file stops halfway.
        let (mut to, _from) = to_b.0.open_bi().await.unwrap();
        protocol::write_folder_offer(&mut to, "Trip", 1009, 2)
            .await
            .unwrap();
        protocol::write_inside(&mut to, "first.txt", 9)
            .await
            .unwrap();
        to.write_all(whole).await.unwrap();
        to.write_all(checksum.as_bytes()).await.unwrap();
        protocol::write_inside(&mut to, "deep/second.txt", 1000)
            .await
            .unwrap();
        to.write_all(b"only a bit").await.unwrap();
        let receiving = to_a.next_offer().await.unwrap().accept(&inbox.0, |_| {});
        let waited = tokio::time::timeout(Duration::from_millis(200), receiving).await;
        assert!(waited.is_err());
        assert_eq!(inbox.files(), [""; 0]);

        // A path that leads out of the folder, more than was offered, and the same file twice.
        for (place, size, count) in [("../outside.txt", 9, 1), ("big.txt", 10, 1), ("a", 9, 2)] {
            let (mut to, _from) = to_b.0.open_bi().await.unwrap();
            protocol::write_folder_offer(&mut to, "Trip", 9 * count, count as u32)
                .await
                .unwrap();
            for _ in 0..count {
                protocol::write_inside(&mut to, place, size).await.unwrap();
                to.write_all(&whole[..(size as usize).min(9)])
                    .await
                    .unwrap();
                to.write_all(checksum.as_bytes()).await.unwrap();
            }
            let received = to_a
                .next_offer()
                .await
                .unwrap()
                .accept(&inbox.0, |_| {})
                .await;
            assert!(received.is_err(), "{place}");
            assert_eq!(inbox.files(), [""; 0], "{place}");
        }
        assert!(!inbox.0.parent().unwrap().join("outside.txt").exists());
    }

    #[test]
    fn paths_in_a_folder_stay_in_it() {
        for (sent, expected) in [
            ("photo.jpg", Some("photo.jpg")),
            ("2026/June/beach.jpg", Some("2026/June/beach.jpg")),
            ("2026\\June\\beach.jpg", Some("2026/June/beach.jpg")),
            ("/etc/passwd", Some("etc/passwd")),
            ("a//b/", Some("a/b")),
            ("a/\0b\n/c", Some("a/b/c")),
            ("../../.ssh/authorized_keys", None),
            ("a/../../b", None),
            ("a/./b", None),
            ("a/ /b", None),
            ("", None),
            ("///", None),
        ] {
            assert_eq!(safe_place(sent), expected.map(PathBuf::from), "{sent:?}");
        }
        assert_eq!(safe_place(&"a/".repeat(40)).unwrap().iter().count(), 40);
        assert_eq!(safe_place(&"a/".repeat(41)), None);
    }

    #[test]
    fn names_cannot_escape_the_folder() {
        for (sent, expected) in [
            ("photo.jpg", "photo.jpg"),
            ("../../.ssh/authorized_keys", "authorized_keys"),
            ("/etc/passwd", "passwd"),
            ("C:\\Windows\\win.ini", "win.ini"),
            ("..", "Unnamed file"),
            ("folder/", "Unnamed file"),
            (" \n", "Unnamed file"),
            ("a\0b\u{7}.txt", "ab.txt"),
            ("Zoë’s 📷.png", "Zoë’s 📷.png"),
        ] {
            assert_eq!(safe_name(sent), expected, "{sent:?}");
        }
        let long = safe_name(&format!("{}.jpeg", "é".repeat(400)));
        assert!(long.len() <= 205 && long.ends_with(".jpeg"), "{long}");
    }
}
