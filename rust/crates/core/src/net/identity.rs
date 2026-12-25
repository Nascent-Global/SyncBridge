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
        match fs::read(path) {
            Ok(bytes) => Self::from_bytes(&bytes).ok_or_else(|| {
                io::Error::new(io::ErrorKind::InvalidData, "The saved identity is damaged")
            }),
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                let identity = Self::create()?;
                identity.save(path)?;
                Ok(identity)
            }
            Err(error) => Err(error),
        }
    }

    pub fn fingerprint(&self) -> Fingerprint {
        Fingerprint::of(&self.certificate)
    }

    pub(super) fn key(&self) -> PrivatePkcs8KeyDer<'static> {
        self.key.clone().into()
    }

    fn save(&self, path: &Path) -> io::Result<()> {
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        let mut options = fs::OpenOptions::new();
        options.write(true).create_new(true);
        // Whoever has the key can pretend to be this device, so nobody else may read it.
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);

        let mut file = options.open(path)?;
        file.write_all(&(self.certificate.len() as u32).to_be_bytes())?;
        file.write_all(&self.certificate)?;
        file.write_all(&self.key)?;
        file.sync_all()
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
    fn fingerprint_can_be_typed_in() {
        let fingerprint = Identity::create().unwrap().fingerprint();
        assert_eq!(format!(" {fingerprint}\n").parse(), Ok(fingerprint));
        assert!("abc".parse::<Fingerprint>().is_err());
        assert!("z".repeat(64).parse::<Fingerprint>().is_err());
    }
}
