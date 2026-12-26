use std::io::{self, Write};
use std::path::Path;
use std::str::FromStr;
use std::{fmt, fs};

use rustls::pki_types::{CertificateDer, PrivatePkcs8KeyDer};

pub struct Identity {
    pub(super) certificate: CertificateDer<'static>,
    key: Vec<u8>,
}

impl Identity {
    pub fn create() -> io::Result<Self> {
        let made = rcgen::generate_simple_self_signed(["syncbridge".to_owned()])
            .map_err(io::Error::other)?;
        Ok(Self {
            certificate: made.cert.der().clone(),
            key: made.signing_key.serialize_der(),
        })
    }

    pub fn load_or_create(path: &Path) -> io::Result<Self> {
        match Self::load(path) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                let identity = Self::create()?;
                match identity.save(path) {
                    // Another process was a moment faster. This device is who that one says.
                    Err(error) if error.kind() == io::ErrorKind::AlreadyExists => Self::load(path),
                    saved => saved.map(|()| identity),
                }
            }
            loaded => loaded,
        }
    }

    fn load(path: &Path) -> io::Result<Self> {
        Self::from_bytes(&fs::read(path)?).ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidData, "The saved identity is damaged")
        })
    }

    pub fn fingerprint(&self) -> Fingerprint {
        Fingerprint::of(&self.certificate)
    }

    pub(super) fn key(&self) -> PrivatePkcs8KeyDer<'static> {
        self.key.clone().into()
    }

    /// Writes a new file beside the real place and then moves it there, so a crash can't leave half
    /// an identity. Never replaces one that's already there.
    fn save(&self, path: &Path) -> io::Result<()> {
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        let mut options = fs::OpenOptions::new();
        // A crash may have left this file behind. Then it's used again.
        options.write(true).create(true).truncate(false);
        // Whoever has the key can pretend to be this device, so nobody else may read it.
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);

        let new = path.with_extension("new");
        let mut file = options.open(&new)?;
        // Moving a file replaces what's there. So only one process at a time gets past this line,
        // and it looks first. The lock goes away with `file`, also after a crash.
        file.lock()?;
        if path.symlink_metadata().is_ok() {
            // Ours, or left by the process that was faster. There's nothing in it that's needed.
            let _ = fs::remove_file(&new);
            return Err(io::ErrorKind::AlreadyExists.into());
        }
        file.set_len(0)?;
        file.write_all(&(self.certificate.len() as u32).to_be_bytes())?;
        file.write_all(&self.certificate)?;
        file.write_all(&self.key)?;
        file.sync_all()?;
        fs::rename(new, path)
    }

    fn from_bytes(bytes: &[u8]) -> Option<Self> {
        let (length, rest) = bytes.split_first_chunk::<4>()?;
        let (certificate, key) = rest.split_at_checked(u32::from_be_bytes(*length) as usize)?;
        // Checks that both parts are there and that the key can be used.
        rcgen::KeyPair::try_from(key).ok()?;
        Some(Self {
            certificate: certificate.to_vec().into(),
            key: key.to_vec(),
        })
    }
}

/// A short code for a certificate. Two devices never have the same one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Fingerprint([u8; 32]);

impl Fingerprint {
    pub(super) fn from_bytes(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }

    pub(super) fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }

    pub(super) fn of(certificate: &CertificateDer) -> Self {
        Self(*blake3::hash(certificate).as_bytes())
    }
}

impl fmt::Display for Fingerprint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", blake3::Hash::from(self.0).to_hex())
    }
}

impl FromStr for Fingerprint {
    type Err = &'static str;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let hash = blake3::Hash::from_hex(text.trim());
        hash.map(|hash| Self(*hash.as_bytes()))
            .map_err(|_| "A fingerprint is 64 letters and numbers")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stays_the_same_after_saving() {
        let folder =
            std::env::temp_dir().join(format!("syncbridge-identity-{}", std::process::id()));
        let path = folder.join("identity");
        let first = Identity::load_or_create(&path).unwrap();
        let second = Identity::load_or_create(&path).unwrap();
        assert_eq!(first.fingerprint(), second.fingerprint());
        assert_ne!(
            first.fingerprint(),
            Identity::create().unwrap().fingerprint()
        );

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                fs::metadata(&path).unwrap().permissions().mode() & 0o777,
                0o600
            );
        }

        // Never silently replaced: every paired device would stop trusting this one.
        fs::write(&path, b"damaged").unwrap();
        assert!(Identity::load_or_create(&path).is_err());
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_crash_while_saving_does_no_harm() {
        let folder = std::env::temp_dir().join(format!("syncbridge-crash-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        let (path, new) = (folder.join("identity"), folder.join("identity.new"));

        // What a crash halfway leaves: a part of the new file, longer than what comes next.
        fs::write(&new, vec![7; 5000]).unwrap();
        let first = Identity::load_or_create(&path).unwrap();
        let again = Identity::load_or_create(&path).unwrap();
        assert_eq!(first.fingerprint(), again.fingerprint());
        assert!(!new.exists());

        // One that's already there is never replaced, whatever is in it.
        for there in [fs::read(&path).unwrap(), b"damaged".to_vec(), vec![]] {
            fs::write(&path, &there).unwrap();
            let error = Identity::create().unwrap().save(&path).unwrap_err();
            assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
            assert_eq!(fs::read(&path).unwrap(), there);
            assert!(!new.exists());
        }
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn starting_twice_at_once_makes_one_identity() {
        let folder = std::env::temp_dir().join(format!("syncbridge-twice-{}", std::process::id()));
        for round in 0..20 {
            let path = folder.join(round.to_string()).join("identity");
            let made: Vec<_> = std::thread::scope(|scope| {
                let start = || Identity::load_or_create(&path).unwrap().fingerprint();
                let threads = [(); 8].map(|()| scope.spawn(start));
                threads.map(|thread| thread.join().unwrap()).into()
            });
            assert!(made.iter().all(|one| *one == made[0]));
        }
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn fingerprint_can_be_typed_in() {
        let fingerprint = Identity::create().unwrap().fingerprint();
        assert_eq!(format!(" {fingerprint}\n").parse(), Ok(fingerprint));
        assert!("abc".parse::<Fingerprint>().is_err());
        assert!("z".repeat(64).parse::<Fingerprint>().is_err());
    }
}
