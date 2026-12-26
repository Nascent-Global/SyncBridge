use std::io;
use std::path::{Path, PathBuf};

use quinn::SendStream;
use tokio::fs::File;
use tokio::io::AsyncReadExt;

use super::protocol::{self, Outgoing};
use super::{Connection, Error, Result};

/// A file that's open and ready to be sent.
pub struct FileToSend {
    file: File,
    name: String,
    size: u64,
}

impl FileToSend {
    /// For a file that something else opened. Android gives those instead of paths. Reading starts
    /// where the file is now, and `size` is how much there is from there.
    pub fn new(file: std::fs::File, name: String, size: u64) -> Self {
        Self {
            file: file.into(),
            name,
            size,
        }
    }

    pub async fn open(path: &Path) -> Result<Self> {
        // Look before opening, because opening a pipe would wait for its other end.
        let is_file = tokio::fs::metadata(path).await?.is_file();
        let name = path.file_name().filter(|_| is_file);
        let name = name.ok_or(std::io::Error::other("Only files can be sent"))?;
        let file = File::open(path).await?;
        Ok(Self {
            name: name.to_string_lossy().into_owned(),
            size: file.metadata().await?.len(),
            file,
        })
    }

    pub fn size(&self) -> u64 {
        self.size
    }
}

/// A folder that has been looked through, and is ready to be sent.
pub struct FolderToSend {
    name: String,
    files: Vec<Inside>,
    size: u64,
}

/// One file in a folder that's being sent.
struct Inside {
    /// Where it is on this device.
    path: PathBuf,
    /// Where it is inside the folder, like "2026/June/beach.jpg".
    place: String,
    size: u64,
}

impl FolderToSend {
    /// Lists every file in the folder at `path`, and in the folders inside it. Shortcuts to other
    /// places (symlinks) are left out, and so are folders with nothing in them.
    pub async fn open(path: &Path) -> Result<Self> {
        let path = path.to_owned();
        // Looking through a big folder takes a while, so it gets a thread of its own.
        let listed = tokio::task::spawn_blocking(move || Self::look_through(&path)).await;
        Ok(listed.map_err(io::Error::other)??)
    }

    /// The same, for when waiting is fine: to show the size before sending.
    pub fn look_through(path: &Path) -> io::Result<Self> {
        let name = path
            .file_name()
            .ok_or(io::Error::other("That folder has no name"))?;
        let mut files = Vec::new();
        list(path, "", &mut files)?;
        if files.is_empty() {
            return Err(io::Error::other("That folder is empty"));
        }
        Ok(Self {
            name: name.to_string_lossy().into_owned(),
            size: files.iter().map(|file| file.size).sum(),
            files,
        })
    }

    /// All its files together, in bytes.
    pub fn size(&self) -> u64 {
        self.size
    }

    /// How many files are in it.
    pub fn files(&self) -> usize {
        self.files.len()
    }
}

/// Adds the files in `folder` to `files`. `place` is where `folder` is inside the one being sent:
/// empty for that folder itself, or something like "2026/June/".
fn list(folder: &Path, place: &str, files: &mut Vec<Inside>) -> io::Result<()> {
    let mut entries = std::fs::read_dir(folder)?.collect::<io::Result<Vec<_>>>()?;
    // Always in the same order, whatever the disk does.
    entries.sort_by_key(|entry| entry.file_name());
    for entry in entries {
        let name = entry.file_name().to_string_lossy().into_owned();
        // What the Finder leaves behind in every folder it has shown.
        if name == ".DS_Store" {
            continue;
        }
        let place = format!("{place}{name}");
        // `file_type` doesn't follow shortcuts, so one that points back up can't loop forever.
        let kind = entry.file_type()?;
        if kind.is_dir() {
            list(&entry.path(), &format!("{place}/"), files)?;
        } else if kind.is_file() {
            if place.len() > protocol::MAX_TEXT {
                return Err(io::Error::other(format!("This path is too long: {place}")));
            }
            if files.len() == protocol::MAX_FILES as usize {
                return Err(io::Error::other("That folder has too many files"));
            }
            files.push(Inside {
                path: entry.path(),
                place,
                size: entry.metadata()?.len(),
            });
        }
    }
    Ok(())
}

impl Connection {
    /// Offers a file, waits for the answer, then sends it. `on_progress` gets the bytes sent so
    /// far. Drop the future to cancel.
    pub async fn send(
        &self,
        file_to_send: FileToSend,
        mut on_progress: impl FnMut(u64),
    ) -> Result<()> {
        let FileToSend {
            mut file,
            name,
            size,
        } = file_to_send;
        let (to, mut from) = self.0.open_bi().await?;
        // Leaving early resets the stream, so the far side gives up too.
        let mut to = Outgoing::new(to);
        protocol::write_offer(&mut to, &name, size).await?;
        if !protocol::read_answer(&mut from).await? {
            return Err(Error::Declined);
        }
        write_file(&mut to, &mut file, size, &mut on_progress).await?;

        let is_saved = protocol::read_answer(&mut from).await?;
        to.finish().await;
        if is_saved {
            Ok(())
        } else {
            Err(Error::Damaged)
        }
    }

    /// Offers a folder, waits for the answer, then sends every file in it, one after the other on
    /// the same stream. `on_progress` gets the bytes sent so far, of all files together.
    pub async fn send_folder(
        &self,
        folder: FolderToSend,
        mut on_progress: impl FnMut(u64),
    ) -> Result<()> {
        let (to, mut from) = self.0.open_bi().await?;
        let mut to = Outgoing::new(to);
        let count = folder.files.len() as u32;
        protocol::write_folder_offer(&mut to, &folder.name, folder.size, count).await?;
        if !protocol::read_answer(&mut from).await? {
            return Err(Error::Declined);
        }

        let mut before = 0;
        for inside in &folder.files {
            // Only one file is open at a time. A folder can have more files than a program may
            // have open.
            let mut file = File::open(&inside.path).await?;
            protocol::write_inside(&mut to, &inside.place, inside.size).await?;
            let mut progress = |bytes| on_progress(before + bytes);
            write_file(&mut to, &mut file, inside.size, &mut progress).await?;
            before += inside.size;
        }

        let is_saved = protocol::read_answer(&mut from).await?;
        to.finish().await;
        if is_saved {
            Ok(())
        } else {
            Err(Error::Damaged)
        }
    }
}

/// Sends `size` bytes of `file`, then their checksum.
async fn write_file(
    to: &mut SendStream,
    file: &mut File,
    size: u64,
    on_progress: &mut impl FnMut(u64),
) -> Result<()> {
    let mut checksum = blake3::Hasher::new();
    let mut chunk = vec![0; protocol::CHUNK];
    let mut sent = 0;
    while sent < size {
        let wanted = chunk.len().min((size - sent) as usize);
        let length = file.read(&mut chunk[..wanted]).await?;
        if length == 0 {
            // It got shorter.
            return Err(Error::FileChanged);
        }
        to.write_all(&chunk[..length]).await?;
        checksum.update(&chunk[..length]);
        sent += length as u64;
        on_progress(sent);
    }
    // It got longer. What was sent is only the start of it, and must not count as the whole file.
    if file.read(&mut chunk[..1]).await? > 0 {
        return Err(Error::FileChanged);
    }
    Ok(to.write_all(checksum.finalize().as_bytes()).await?)
}
