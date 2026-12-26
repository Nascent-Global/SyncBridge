use std::os::fd::IntoRawFd;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use syncbridge_core::net::{
    Details, Event, Identity, Link, LinkEvent, Me, Paired, Save, Session, Side,
};

use super::*;

/// Tests with a link use the real ports, so only one of them runs at a time.
static PORTS: Mutex<()> = Mutex::new(());

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("syncbridge-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn wait_for<T>(mut look: impl FnMut() -> Option<T>) -> T {
    let start = Instant::now();
    loop {
        if let Some(found) = look() {
            return found;
        }
        assert!(start.elapsed() < Duration::from_secs(20), "waited too long");
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn phone(folder: &Path) -> Arc<Engine> {
    Engine::new(
        folder.display().to_string(),
        "Test phone".into(),
        "Phone".into(),
    )
    .unwrap()
}

/// The whole way, as the app goes it: pair with a code, connect, and a file in each direction.
/// It uses the real ports, so it can't run while SyncBridge itself is open on this computer.
#[test]
fn pairs_connects_and_moves_files() {
    let _ports = PORTS.lock().unwrap_or_else(PoisonError::into_inner);
    let (at_phone, at_computer) = (Folder::new("mobile-phone"), Folder::new("mobile-computer"));
    let engine = phone(&at_phone.0);
    assert_eq!(engine.computer(), None);
    assert_eq!(engine.fingerprint().unwrap().len(), 64);

    // The computer shows a code, and the phone uses it.
    let identity = at_computer.0.join("identity");
    let list = at_computer.0.join("paired");
    let me = Me {
        identity: Identity::load_or_create(&identity).unwrap(),
        name: "Test Mac".into(),
        model: "Mac".into(),
    };
    let here = [127, 0, 0, 1];
    let showing = Session::show_code(me, (here, 0).into(), here.into(), list.clone()).unwrap();
    let code = wait_for(|| {
        showing.events().find_map(|event| match event {
            Event::Code(code) => Some(code),
            _ => None,
        })
    });
    engine.use_code(code.to_string()).unwrap();
    let computer = wait_for(|| {
        engine.events().into_iter().find_map(|event| match event {
            EngineEvent::Paired { computer } => Some(computer),
            EngineEvent::PairingFailed { reason, .. } => panic!("{reason}"),
            _ => None,
        })
    });
    assert_eq!(
        (computer.name.as_str(), computer.is_mac),
        ("Test Mac", true)
    );
    assert_eq!(engine.computer(), Some(computer.clone()));
    wait_for(|| {
        showing
            .events()
            .any(|event| matches!(event, Event::Paired(_)))
            .then_some(())
    });
    drop(showing);

    // The computer's side of the lasting connection.
    let paired = Paired::load(&list).unwrap();
    let me = Identity::load_or_create(&identity).unwrap();
    let link = Link::start(me, Side::Computer, &paired.devices()[0]).unwrap();
    let mut seen = Vec::new();
    wait_for(|| {
        seen.extend(engine.events());
        seen.contains(&EngineEvent::Here).then_some(())
    });

    // Up to the computer.
    let photo = at_phone.0.join("photo.jpg");
    std::fs::write(&photo, vec![7; 300_000]).unwrap();
    let fd = File::open(&photo).unwrap().into_raw_fd();
    let sent = engine.send(fd, "photo.jpg".into(), 300_000).unwrap();
    let offered = wait_for(|| {
        link.events().find_map(|event| match event {
            LinkEvent::Offered { id, name, size, .. } => Some((id, name, size)),
            _ => None,
        })
    });
    assert_eq!((offered.1.as_str(), offered.2), ("photo.jpg", 300_000));
    link.accept(offered.0, Save::In(at_computer.0.clone()));
    wait_for(|| {
        seen.extend(engine.events());
        seen.contains(&EngineEvent::Sent { id: sent }).then_some(())
    });
    assert_eq!(
        std::fs::read(at_computer.0.join("photo.jpg")).unwrap(),
        vec![7; 300_000]
    );

    // Down to the phone, into a file that the app opened.
    let notes = at_computer.0.join("notes.txt");
    std::fs::write(&notes, "hello").unwrap();
    link.send(notes);
    let id = wait_for(|| {
        engine.events().into_iter().find_map(|event| match event {
            EngineEvent::Offered {
                id,
                name,
                size,
                files,
            } => {
                assert_eq!((name.as_str(), size, files), ("notes.txt", 5, None));
                Some(id)
            }
            _ => None,
        })
    });
    let landed = at_phone.0.join("landed");
    engine.accept(id, File::create(&landed).unwrap().into_raw_fd());
    wait_for(|| {
        engine
            .events()
            .contains(&EngineEvent::Saved { id })
            .then_some(())
    });
    assert_eq!(std::fs::read_to_string(&landed).unwrap(), "hello");

    // What the computer says about itself.
    link.send_details(Details {
        os: Some("macOS 27.3".into()),
        memory: Some((9, 16)),
        battery: Some((84, true)),
        ..Details::default()
    });
    wait_for(|| {
        engine.events().into_iter().find_map(|event| match event {
            EngineEvent::Details {
                os,
                memory_used,
                memory_all,
                disk_all,
                battery,
                is_charging,
                ..
            } => {
                assert_eq!(os.as_deref(), Some("macOS 27.3"));
                assert_eq!(
                    (memory_used, memory_all, disk_all),
                    (Some(9), Some(16), None)
                );
                assert_eq!((battery, is_charging), (Some(84), true));
                Some(())
            }
            _ => None,
        })
    });

    // A notification on the phone shows up at the computer.
    engine.send_alert(
        "chat|42".into(),
        "Messages".into(),
        "Zoë".into(),
        "See you at six?".into(),
    );
    wait_for(|| {
        link.events().find_map(|event| match event {
            LinkEvent::Alert { alert } => {
                assert_eq!(
                    (alert.app.as_str(), alert.title.as_str()),
                    ("Messages", "Zoë")
                );
                assert_eq!(alert.text, "See you at six?");
                Some(())
            }
            _ => None,
        })
    });

    // The phone says how full its battery is.
    engine.send_details(Some("Android 16".into()), Some(82), false);
    wait_for(|| {
        link.events().find_map(|event| match event {
            LinkEvent::Details { details } => {
                assert_eq!(details.os.as_deref(), Some("Android 16"));
                assert_eq!(details.battery, Some((82, false)));
                Some(())
            }
            _ => None,
        })
    });

    // Copied text, each way.
    link.send_clip("Dinner at 7".into());
    wait_for(|| {
        let clip = EngineEvent::Clip {
            text: "Dinner at 7".into(),
        };
        engine.events().contains(&clip).then_some(())
    });
    let id = engine.send_clip("See you at six".into()).unwrap();
    wait_for(|| {
        link.events()
            .find_map(|event| match event {
                LinkEvent::Clip { text } => Some(text),
                _ => None,
            })
            .filter(|text| text == "See you at six")
    });
    wait_for(|| {
        engine
            .events()
            .contains(&EngineEvent::ClipSent { id })
            .then_some(())
    });

    // A folder from the computer arrives as a folder, in the place the app names.
    let album = at_computer.0.join("Album");
    std::fs::create_dir_all(album.join("Day 1")).unwrap();
    std::fs::write(album.join("cover.jpg"), vec![7; 1000]).unwrap();
    std::fs::write(album.join("Day 1/first.jpg"), vec![8; 2000]).unwrap();
    link.send(album);
    let id = wait_for(|| {
        engine.events().into_iter().find_map(|event| match event {
            EngineEvent::Offered {
                id,
                name,
                size,
                files,
            } => {
                assert_eq!((name.as_str(), size, files), ("Album", 3000, Some(2)));
                Some(id)
            }
            _ => None,
        })
    });
    let place = at_phone.0.join("received");
    engine.accept_folder(id, place.display().to_string());
    wait_for(|| {
        engine
            .events()
            .contains(&EngineEvent::Saved { id })
            .then_some(())
    });
    assert_eq!(
        std::fs::read(place.join("Album/Day 1/first.jpg")).unwrap(),
        vec![8; 2000]
    );

    // Remembered after a restart, and forgotten after disconnecting.
    drop(engine);
    let engine = phone(&at_phone.0);
    assert_eq!(engine.computer(), Some(computer));
    engine.disconnect().unwrap();
    assert_eq!(engine.computer(), None);
    drop(engine);
    assert_eq!(phone(&at_phone.0).computer(), None);
}

/// The app keeps rows of files by id, also after the engine gave up and started again.
#[test]
fn ids_are_never_used_again() {
    let _ports = PORTS.lock().unwrap_or_else(PoisonError::into_inner);
    let folder = Folder::new("mobile-ids");
    let path = folder.0.join("a.txt");
    std::fs::write(&path, "hello").unwrap();
    // Two computers that aren't there, one after the other.
    let computers = ["First", "Second"].map(|name| {
        let identity = Identity::load_or_create(&folder.0.join(name)).unwrap();
        Device {
            fingerprint: identity.fingerprint(),
            address: [127, 0, 0, 1].into(),
            name: name.into(),
            model: "Mac".into(),
        }
    });
    let pair = |computer: &Device| {
        let mut list = Paired::load(&folder.0.join("paired")).unwrap();
        list.replace(Some(computer.clone())).unwrap();
    };
    let mut ids = Vec::new();
    let mut send = |engine: &Engine| {
        let fd = File::open(&path).unwrap().into_raw_fd();
        ids.push(engine.send(fd, "a.txt".into(), 5).unwrap());
        ids.push(engine.send_clip("Dinner at 7".into()).unwrap());
    };

    // The port is taken, so the link gives up.
    let taken = std::net::UdpSocket::bind(("0.0.0.0", Side::Phone.port())).unwrap();
    pair(&computers[0]);
    let engine = phone(&folder.0);
    send(&engine);
    wait_for(|| {
        let mut events = engine.events().into_iter();
        events.find(|event| matches!(event, EngineEvent::Stopped { .. }))
    });
    drop(taken);
    engine.wake().unwrap();
    send(&engine);

    // And with another computer.
    drop(engine);
    pair(&computers[1]);
    send(&phone(&folder.0));

    let count = ids.len();
    ids.sort();
    ids.dedup();
    assert_eq!((ids.len(), count), (6, 6));
}

/// The app has its own words for the usual ways pairing goes wrong.
#[test]
fn pairing_problems_have_a_kind() {
    use syncbridge_core::net::Error;

    let kinds = [
        (Error::Declined, Problem::Declined),
        (Error::NoAnswer, Problem::NoAnswer),
        (Error::BadCode, Problem::BadCode),
        (Error::CodeExpired, Problem::BadCode),
        (Error::Connection("gone".into()), Problem::Unreachable),
        (Error::BadMessage, Problem::Other),
    ];
    for (error, kind) in kinds {
        assert_eq!(Problem::of(&error), kind, "{error}");
    }
}
