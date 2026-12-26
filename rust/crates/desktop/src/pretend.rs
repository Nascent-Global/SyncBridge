//! A phone that lives inside the app, to try transfers without a real one. Only in debug builds.
//!
//! It has its own `Link`, like a real phone. The files really go over QUIC, but they never leave
//! this computer.

use std::fs::{self, File};
use std::io;
use std::net::{IpAddr, Ipv4Addr};
use std::path::PathBuf;

use syncbridge_core::net::{
    AskEvent, Details, Device, Fingerprint, Identity, Link, LinkEvent, Save, Side,
};

const HERE: IpAddr = IpAddr::V4(Ipv4Addr::LOCALHOST);

pub struct Pretend {
    link: Link,
    sent: usize,
}

/// How the app sees it.
pub fn device() -> io::Result<Device> {
    Ok(Device {
        fingerprint: identity()?.fingerprint(),
        address: HERE,
        name: "Pretend phone".into(),
        model: "Debug build".into(),
    })
}

/// Everything about it goes in here, including the files it sends.
pub fn folder() -> PathBuf {
    std::env::temp_dir().join("syncbridge-pretend")
}

fn identity() -> io::Result<Identity> {
    Identity::load_or_create(&folder().join("identity"))
}

impl Pretend {
    pub fn start(computer: Fingerprint) -> io::Result<Self> {
        let computer = Device {
            fingerprint: computer,
            address: HERE,
            name: "This computer".into(),
            model: String::new(),
        };
        let link = Link::start(identity()?, Side::Phone, &computer)?;
        // So that it can be asked for them.
        link.set_alerts_on(false);
        Ok(Self { link, sent: 0 })
    }

    /// Says yes to everything.
    pub fn check(&mut self) {
        for event in self.link.events() {
            match event {
                LinkEvent::Offered { id, .. } => {
                    let folder = folder().join("on the phone");
                    self.link.accept(id, Save::In(folder));
                }
                LinkEvent::AlertsAsk(AskEvent::Asked) => {
                    self.link.set_alerts_on(true);
                    self.link.answer_alerts(true);
                }
                // What's switched on goes along with this.
                LinkEvent::Here { .. } => self.link.send_details(Details::default()),
                _ => {}
            }
        }
    }

    /// Offers the computer a file. They take turns, from tiny to big enough to watch.
    pub fn send_something(&mut self) -> io::Result<()> {
        let files = [
            ("Note to self.txt", 2_000),
            ("Sunset.jpg", 6_000_000),
            ("Holiday.mov", 900_000_000),
        ];
        let (name, size) = files[self.sent % files.len()];
        self.sent += 1;

        let path = folder().join(name);
        fs::create_dir_all(folder())?;
        // Nothing but zeros, which take no space here.
        File::create(&path)?.set_len(size)?;
        self.link.send(path);
        Ok(())
    }
}
