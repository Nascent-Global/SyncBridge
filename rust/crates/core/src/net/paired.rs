use std::fs;
use std::io::{self, Write};
use std::net::IpAddr;
use std::path::{Path, PathBuf};

use quinn::SendStream;

use super::{Fingerprint, Identity, Result, protocol};

/// This device, as others see it.
pub struct Me {
    pub identity: Identity,
    pub name: String,
    /// Like "Google Pixel 9".
    pub model: String,
}

impl Me {
    pub(super) async fn introduce(&self, to: &mut SendStream) -> Result<()> {
        protocol::write_text(to, &self.name).await?;
        protocol::write_text(to, &self.model).await
    }

    #[cfg(test)]
    pub(super) fn test(name: &str) -> Self {
        Self {
            identity: Identity::create().unwrap(),
            name: name.into(),
            model: "Test".into(),
        }
    }
}

/// A device we've paired with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Device {
    pub fingerprint: Fingerprint,
    /// Where it was last seen. It may have moved since.
    pub address: IpAddr,
    /// What it calls itself. Anyone can pick any name, so never use it to recognise a device.
    pub name: String,
    pub model: String,
}

impl Device {
    pub(super) fn new(name: &str, model: &str, fingerprint: Fingerprint, address: IpAddr) -> Self {
        // Without control characters, a name can't break the list it's saved in.
        let clean = |text: &str| {
            let text: String = text.chars().filter(|c| !c.is_control()).take(60).collect();
            text.trim().to_owned()
        };
        let name = clean(name);
        Self {
            fingerprint,
            address,
            name: if name.is_empty() {
                "Unnamed device".into()
            } else {
                name
            },
            model: clean(model),
        }
    }
}

/// The devices this one trusts, kept in a small text file: one per line, oldest first.
pub struct Paired {
    path: PathBuf,
    devices: Vec<Device>,
}

impl Paired {
    pub fn load(path: &Path) -> io::Result<Self> {
        let text = match fs::read_to_string(path) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => String::new(),
            text => text?,
        };
        let devices = text.lines().map(read_line).collect::<Option<_>>();
        let devices = devices.ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                "The list of paired devices is damaged",
            )
        })?;
        Ok(Self {
            path: path.into(),
            devices,
        })
    }

    pub fn devices(&self) -> &[Device] {
        &self.devices
    }

    pub fn fingerprints(&self) -> Vec<Fingerprint> {
        self.devices
            .iter()
            .map(|device| device.fingerprint)
            .collect()
    }

    /// Adds a device, or updates it if it was paired before.
    pub fn add(&mut self, device: Device) -> io::Result<()> {
        let mut devices = self.devices.clone();
        devices.retain(|known| known.fingerprint != device.fingerprint);
        devices.push(device);
        self.save(devices)
    }

    /// Stops trusting a device.
    pub fn remove(&mut self, fingerprint: Fingerprint) -> io::Result<()> {
        let mut devices = self.devices.clone();
        devices.retain(|known| known.fingerprint != fingerprint);
        self.save(devices)
    }

    /// Remembers where a device is now. Does nothing if it isn't paired any more, so a late message
    /// can't bring back a device that was just disconnected.
    pub fn moved(&mut self, fingerprint: Fingerprint, address: IpAddr) -> io::Result<()> {
        let mut devices = self.devices.clone();
        let known = devices
            .iter_mut()
            .find(|known| known.fingerprint == fingerprint);
        match known {
            Some(known) if known.address != address => known.address = address,
            _ => return Ok(()),
        }
        self.save(devices)
    }

    /// Trusts only this device from now on, or none at all.
    pub fn replace(&mut self, device: Option<Device>) -> io::Result<()> {
        self.save(device.into_iter().collect())
    }

    /// Writes a new file and swaps it in, so a crash can't leave half a list.
    fn save(&mut self, devices: Vec<Device>) -> io::Result<()> {
        if let Some(folder) = self.path.parent() {
            fs::create_dir_all(folder)?;
        }
        let new = self.path.with_extension("new");
        let mut file = fs::File::create(&new)?;
        for Device {
            fingerprint,
            address,
            name,
            model,
        } in &devices
        {
            writeln!(file, "{fingerprint} {address} {name}\t{model}")?;
        }
        file.sync_all()?;
        fs::rename(new, &self.path)?;
        self.devices = devices;
        Ok(())
    }
}

fn read_line(line: &str) -> Option<Device> {
    let mut parts = line.splitn(3, ' ');
    let (fingerprint, address) = (parts.next()?, parts.next()?);
    let about = parts.next()?;
    // Lists from before models were saved have only a name.
    let (name, model) = about.split_once('\t').unwrap_or((about, ""));
    Some(Device {
        fingerprint: fingerprint.parse().ok()?,
        address: address.parse().ok()?,
        name: name.into(),
        model: model.into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remembers_devices() {
        let folder = std::env::temp_dir().join(format!("syncbridge-paired-{}", std::process::id()));
        let path = folder.join("paired");
        let device = |name: &str| {
            Device::new(
                name,
                "Test\tphone",
                Identity::create().unwrap().fingerprint(),
                [192, 168, 1, 5].into(),
            )
        };
        let (phone, tablet) = (device("Zoë’s phone\nfake line"), device(" "));
        assert_eq!(
            (phone.name.as_str(), tablet.name.as_str()),
            ("Zoë’s phonefake line", "Unnamed device")
        );

        let mut paired = Paired::load(&path).unwrap();
        paired.add(phone.clone()).unwrap();
        paired.add(tablet.clone()).unwrap();
        // Pairing again updates the name instead of adding it twice.
        let renamed = Device {
            name: "New name".into(),
            ..phone
        };
        paired.add(renamed.clone()).unwrap();
        assert_eq!(
            Paired::load(&path).unwrap().devices(),
            [tablet.clone(), renamed.clone()]
        );

        paired.remove(tablet.fingerprint).unwrap();
        assert_eq!(
            Paired::load(&path).unwrap().fingerprints(),
            [renamed.fingerprint]
        );

        paired.add(tablet.clone()).unwrap();
        paired.replace(Some(renamed.clone())).unwrap();
        assert_eq!(
            Paired::load(&path).unwrap().devices(),
            std::slice::from_ref(&renamed)
        );
        paired.replace(None).unwrap();
        assert!(Paired::load(&path).unwrap().devices().is_empty());

        // It moves, and keeps its place in the list. A device that isn't paired stays unknown.
        paired.replace(None).unwrap();
        paired.add(renamed.clone()).unwrap();
        paired.add(tablet.clone()).unwrap();
        let address = [10, 0, 0, 7].into();
        paired.moved(renamed.fingerprint, address).unwrap();
        paired
            .moved(Identity::create().unwrap().fingerprint(), address)
            .unwrap();
        let moved = Device {
            address,
            ..renamed.clone()
        };
        assert_eq!(Paired::load(&path).unwrap().devices(), [moved, tablet]);

        let old = format!("{} 10.0.0.2 Old phone\n", renamed.fingerprint);
        fs::write(&path, old).unwrap();
        let old = Paired::load(&path).unwrap();
        assert_eq!(
            (&*old.devices()[0].name, &*old.devices()[0].model),
            ("Old phone", "")
        );

        // A damaged list is an error, not an empty one.
        fs::write(&path, "nonsense").unwrap();
        assert!(Paired::load(&path).is_err());
        fs::remove_dir_all(folder).unwrap();
    }
}
