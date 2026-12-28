use std::net::SocketAddr;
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
    let engine = Engine::new(
        folder.display().to_string(),
        "Test phone".into(),
        "Phone".into(),
    )
    .unwrap();
    // So that a test computer can ask it without searching the network first.
    engine.lock().findable_at = Some(free_address());
    engine
}

/// A port on this computer that nothing uses right now.
fn free_address() -> SocketAddr {
    let socket = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
    socket.local_addr().unwrap()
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

/// A computer that only exists in a test.
struct TestComputer {
    folder: PathBuf,
    name: &'static str,
}

impl TestComputer {
    fn new(folder: &Folder, name: &'static str) -> Self {
        Self {
            folder: folder.0.join(name),
            name,
        }
    }

    fn me(&self) -> Me {
        Me {
            identity: Identity::load_or_create(&self.folder.join("identity")).unwrap(),
            name: self.name.into(),
            model: "Mac".into(),
        }
    }

    fn list(&self) -> PathBuf {
        self.folder.join("paired")
    }

    /// Shows a code, and returns what's in it.
    fn show_code(&self) -> (Session, String) {
        let here = [127, 0, 0, 1];
        let showing =
            Session::show_code(self.me(), (here, 0).into(), here.into(), self.list()).unwrap();
        let code = wait_for(|| {
            showing.events().find_map(|event| match event {
                Event::Code(code) => Some(code.to_string()),
                _ => None,
            })
        });
        (showing, code)
    }

    /// Lets phones ask it, as the desktop app does while its Connect screen is open. Also gives
    /// what a phone that found it on the network would know about it.
    fn wait(&self) -> (Session, Found) {
        let address = free_address();
        let waiting = Session::be_found(self.me(), Side::Computer, address, self.list()).unwrap();
        wait_for(|| {
            let mut events = waiting.events();
            events.find(|event| matches!(event, Event::Waiting))
        });
        let found = Found {
            fingerprint: self.me().identity.fingerprint(),
            address,
            name: self.name.into(),
            model: "Mac".into(),
        };
        (waiting, found)
    }

    /// Asks the phone to pair. The apps don't do that any more, but anything on the network can
    /// that heard where the phone answers.
    fn ask(&self, phone: &Engine) -> Session {
        let found = Found {
            fingerprint: phone.identity().unwrap().fingerprint(),
            address: phone.lock().findable_at.unwrap(),
            name: "Test phone".into(),
            model: "Phone".into(),
        };
        Session::ask(self.me(), found, self.list()).unwrap()
    }

    /// Finds the phone by searching the network, which needs one that carries multicast.
    fn find(&self, phone: &Engine) -> Found {
        let id = phone.fingerprint().unwrap();
        // A search asks right away and then every 2 seconds. Starting over is quicker, when the
        // phone wasn't ready for the first question.
        wait_for(|| {
            let search = Search::start(Side::Phone).unwrap();
            let start = Instant::now();
            while start.elapsed() < Duration::from_millis(150) {
                let mut found = search.devices().into_iter();
                let phone = found.find(|found| found.fingerprint.to_string() == id);
                if phone.is_some() {
                    return phone;
                }
                std::thread::sleep(Duration::from_millis(5));
            }
            None
        })
    }

    /// Connects to the phone it's paired with.
    fn link(&self) -> Link {
        let paired = Paired::load(&self.list()).unwrap();
        Link::start(self.me().identity, Side::Computer, &paired.devices()[0]).unwrap()
    }
}

/// Makes the two know each other, without the pairing.
fn pair_on_disk(phone: &Path, computer: &TestComputer) {
    let identity = Identity::load_or_create(&phone.join("identity")).unwrap();
    let device = |fingerprint, name: &str, model: &str| Device {
        fingerprint,
        address: [127, 0, 0, 1].into(),
        name: name.into(),
        model: model.into(),
    };
    let their = computer.me().identity.fingerprint();
    for (list, device) in [
        (phone.join("paired"), device(their, computer.name, "Mac")),
        (
            computer.list(),
            device(identity.fingerprint(), "Test phone", "Phone"),
        ),
    ] {
        let mut list = Paired::load(&list).unwrap();
        list.replace(Some(device)).unwrap();
    }
}

fn number_at_phone(engine: &Engine) -> (String, String) {
    wait_for(|| {
        engine.events().into_iter().find_map(|event| match event {
            EngineEvent::Number { number, name } => Some((number, name)),
            EngineEvent::PairingFailed { reason, .. } => panic!("{reason}"),
            _ => None,
        })
    })
}

fn number_at_computer(session: &Session) -> String {
    wait_for(|| {
        session.events().find_map(|event| match event {
            Event::Number { number, .. } => Some(number),
            Event::Failed(error) => panic!("{error}"),
            _ => None,
        })
    })
}

fn failed_at_computer(session: &Session) {
    wait_for(|| {
        let mut events = session.events();
        events.find(|event| {
            assert!(!matches!(event, Event::Paired(_)));
            matches!(event, Event::Failed(_))
        })
    });
}

/// The one tap on a computer that the phone found. What `Engine::connect` does once it has looked
/// the computer up in its search, which isn't used here so that this runs on any network.
fn tap(engine: &Engine, computer: &Found) {
    engine.ask(&mut engine.lock(), computer.clone()).unwrap();
}

/// The way the apps pair: the phone finds the computer, one tap asks it, and only the computer's
/// person answers.
#[test]
fn one_tap_pairs_when_the_computer_says_yes() {
    let _ports = PORTS.lock().unwrap_or_else(PoisonError::into_inner);
    let folder = Folder::new("mobile-tap");
    let engine = phone(&folder.0.join("phone"));
    let computer = TestComputer::new(&folder, "Test Mac");
    let (waiting, found) = computer.wait();
    assert!(engine.lock().findable.is_none());
    engine.look().unwrap();

    // The computer says no. The phone hears why.
    tap(&engine, &found);
    let (at_phone, name) = number_at_phone(&engine);
    assert_eq!(
        (at_phone, &*name),
        (number_at_computer(&waiting), "Test Mac")
    );
    waiting.answer(false);
    failed_at_computer(&waiting);
    wait_for(|| {
        engine.events().into_iter().find(|event| {
            matches!(
                event,
                EngineEvent::PairingFailed {
                    why: Problem::Declined,
                    ..
                }
            )
        })
    });

    // The phone's person wants out while the number shows. Nobody has to be told what they just
    // did. The computer hears that the phone left without its person doing anything, so the
    // number goes from its screen, and a yes there comes too late.
    tap(&engine, &found);
    let (at_phone, _) = number_at_phone(&engine);
    number_at_computer(&waiting);
    engine.answer_number(at_phone, false);
    failed_at_computer(&waiting);
    waiting.answer(true);
    std::thread::sleep(Duration::from_millis(200));
    assert_eq!(engine.events(), []);
    assert_eq!((engine.computer(), names_on_disk(&engine)), (None, vec![]));

    // The phone taps again right away and is answered. The yes that came too late doesn't count
    // for the new number: the computer's person has to say it for this one.
    tap(&engine, &found);
    let (at_phone, _) = number_at_phone(&engine);
    assert_eq!(at_phone, number_at_computer(&waiting));
    std::thread::sleep(Duration::from_millis(200));
    assert_eq!((engine.events(), engine.computer()), (vec![], None));
    // The computer says yes, and that's all it takes: the app never answers.
    waiting.answer(true);
    let paired = wait_for(|| {
        engine.events().into_iter().find_map(|event| match event {
            EngineEvent::Paired { computer } => Some(computer),
            EngineEvent::PairingFailed { reason, .. } => panic!("{reason}"),
            _ => None,
        })
    });
    assert_eq!((&*paired.name, paired.is_mac), ("Test Mac", true));
    paired_at_computer(&waiting);
    drop(waiting);

    // Computers don't hear of it now, not even when the app looks again, and the link works.
    engine.look().unwrap();
    assert!(engine.lock().findable.is_none());
    let link = computer.link();
    wait_for(|| engine.events().contains(&EngineEvent::Here).then_some(()));
    wait_for(|| {
        let mut events = link.events();
        events.find(|event| matches!(event, LinkEvent::Here { .. }))
    });

    // After disconnecting they hear of it again, until the app stops looking.
    engine.disconnect().unwrap();
    assert!(engine.lock().findable.is_some());
    engine.stop_looking();
    assert!(engine.lock().findable.is_none());
}

/// A computer that searches the network hears of the phone while the app looks, and the phone
/// hears of a computer that lets itself be found. This is the one test that needs a network that
/// carries multicast.
#[test]
fn they_hear_of_each_other_on_the_network() {
    let _ports = PORTS.lock().unwrap_or_else(PoisonError::into_inner);
    let folder = Folder::new("mobile-heard");
    let engine = phone(&folder.0.join("phone"));
    let computer = TestComputer::new(&folder, "Test Mac");
    // On every address, as the desktop app waits: the search finds it at the network's address.
    let anywhere = ([0, 0, 0, 0], 0).into();
    let waiting =
        Session::be_found(computer.me(), Side::Computer, anywhere, computer.list()).unwrap();
    engine.look().unwrap();
    computer.find(&engine);
    let id = computer.me().identity.fingerprint().to_string();
    let heard = wait_for(|| engine.nearby().into_iter().find(|found| found.id == id));
    assert_eq!(heard.name, "Test Mac");
    // The tap, the way the app does it, and the computer's yes.
    engine.connect(id).unwrap();
    let (at_phone, _) = number_at_phone(&engine);
    assert_eq!(at_phone, number_at_computer(&waiting));
    waiting.answer(true);
    paired_at_computer(&waiting);
    wait_for(|| {
        let mut events = engine.events().into_iter();
        events.find(|event| matches!(event, EngineEvent::Paired { .. }))
    });
}

/// Nothing on the network can make the phone pair: only a tap on the phone starts it. A computer
/// that asks is told no, and the phone shows nothing.
#[test]
fn a_computer_that_asks_is_turned_away() {
    let _ports = PORTS.lock().unwrap_or_else(PoisonError::into_inner);
    let folder = Folder::new("mobile-asked");
    let engine = phone(&folder.0.join("phone"));
    let (wanted, other) = (
        TestComputer::new(&folder, "Wanted"),
        TestComputer::new(&folder, "Other"),
    );
    let (waiting, found) = wanted.wait();
    engine.look().unwrap();

    // It asks while nothing is going on, and says yes to its own number.
    let turned_away = |asking: Session| {
        asking.answer(true);
        let mut events = Vec::new();
        wait_for(|| {
            events.extend(engine.events());
            asking.events().find(|event| {
                assert!(!matches!(event, Event::Paired(_)));
                matches!(event, Event::Failed(_))
            })
        });
        std::thread::sleep(Duration::from_millis(200));
        events.extend(engine.events());
        assert_eq!(events, []);
        assert_eq!((engine.computer(), names_on_disk(&engine)), (None, vec![]));
    };
    turned_away(other.ask(&engine));

    // It asks again while the number of the computer that was tapped is showing. The phone
    // doesn't show a second number, and its yes stays with the one that was tapped.
    tap(&engine, &found);
    let (at_phone, name) = number_at_phone(&engine);
    assert_eq!(
        (&*at_phone, &*name),
        (&*number_at_computer(&waiting), "Wanted")
    );
    turned_away(other.ask(&engine));

    waiting.answer(true);
    let paired = wait_for(|| {
        engine.events().into_iter().find_map(|event| match event {
            EngineEvent::Paired { computer } => Some(computer),
            _ => None,
        })
    });
    assert_eq!(paired.name, "Wanted");
    let saved = Paired::load(&engine.list()).unwrap();
    assert_eq!(saved.fingerprints(), [wanted.me().identity.fingerprint()]);
    assert!(Paired::load(&other.list()).unwrap().devices().is_empty());
}

fn paired_at_computer(session: &Session) {
    wait_for(|| {
        session.events().find(|event| match event {
            Event::Failed(error) => panic!("{error}"),
            event => matches!(event, Event::Paired(_)),
        })
    });
}

/// Who the phone would belong to after a restart.
fn names_on_disk(engine: &Engine) -> Vec<String> {
    let list = Paired::load(&engine.list()).unwrap();
    let names = list.devices().iter().map(|device| device.name.clone());
    names.collect()
}

/// Another computer is tapped between two looks at the screen.
#[test]
fn a_no_only_counts_for_the_number_that_was_seen() {
    let _ports = PORTS.lock().unwrap_or_else(PoisonError::into_inner);
    let folder = Folder::new("mobile-unseen");
    let engine = phone(&folder.0.join("phone"));
    let (first, second) = (
        TestComputer::new(&folder, "First"),
        TestComputer::new(&folder, "Second"),
    );
    let ((at_first, first_found), (at_second, second_found)) = (first.wait(), second.wait());
    engine.look().unwrap();
    tap(&engine, &first_found);
    let (seen, _) = number_at_phone(&engine);
    number_at_computer(&at_first);

    // Tapping the second one ends it with the first, also when the first says yes after that.
    tap(&engine, &second_found);
    at_first.answer(true);
    failed_at_computer(&at_first);
    let (unseen, name) = number_at_phone(&engine);
    assert_eq!(
        (&*name, &*unseen),
        ("Second", &*number_at_computer(&at_second))
    );

    // The no was for the number that isn't there any more, so nothing happens.
    engine.answer_number(seen, false);
    std::thread::sleep(Duration::from_millis(200));
    assert_eq!((engine.events(), engine.computer()), (vec![], None));
    at_second.answer(true);
    paired_at_computer(&at_second);
    wait_for(|| {
        engine
            .events()
            .into_iter()
            .find(|event| matches!(event, EngineEvent::Paired { .. }))
    });
    assert_eq!(names_on_disk(&engine), ["Second"]);
    assert!(Paired::load(&first.list()).unwrap().devices().is_empty());

    // With no number at all, a late answer does nothing either.
    engine.disconnect().unwrap();
    engine.answer_number(unseen.clone(), true);
    engine.answer_number(unseen, false);
    assert_eq!(engine.events(), []);
}

/// The computer says that they're paired, and the app does something else before it has heard.
#[test]
fn pairing_that_just_worked_counts() {
    let _ports = PORTS.lock().unwrap_or_else(PoisonError::into_inner);
    let folder = Folder::new("mobile-unread");
    let (computer, other) = (
        TestComputer::new(&folder, "Test Mac"),
        TestComputer::new(&folder, "Other"),
    );
    let showing = other.show_code();
    type Act<'a> = &'a dyn Fn(&Engine, &str);
    let acts: [(&str, Act); 5] = [
        ("stops", &|engine, _| engine.stop_pairing()),
        ("says no", &|engine, number| {
            engine.answer_number(number.into(), false)
        }),
        ("leaves", &|engine, _| engine.stop_looking()),
        ("uses a code", &|engine, _| {
            engine.use_code(showing.1.clone()).unwrap()
        }),
        ("disconnects", &|engine, _| engine.disconnect().unwrap()),
    ];
    for (name, act) in acts {
        let engine = phone(&folder.0.join(name));
        let (waiting, found) = computer.wait();
        engine.look().unwrap();
        tap(&engine, &found);
        let (number, _) = number_at_phone(&engine);
        number_at_computer(&waiting);
        waiting.answer(true);
        paired_at_computer(&waiting);
        // The phone's session has saved it too, and `Paired` is waiting there, unread.
        wait_for(|| (!names_on_disk(&engine).is_empty()).then_some(()));
        act(&engine, &number);
        let is_paired = name != "disconnects";
        let mut events = engine.events().into_iter();
        let heard = events.any(|event| matches!(event, EngineEvent::Paired { .. }));
        assert_eq!(heard, is_paired, "{name}");
        assert_eq!(engine.computer().is_some(), is_paired, "{name}");
        let expected = if is_paired { vec!["Test Mac"] } else { vec![] };
        assert_eq!(names_on_disk(&engine), expected, "{name}");
    }
}

/// Stopping at any moment leaves both sides with the same idea, and disconnecting leaves nobody.
#[test]
fn stopping_in_the_middle_leaves_nothing_half_done() {
    let _ports = PORTS.lock().unwrap_or_else(PoisonError::into_inner);
    let folder = Folder::new("mobile-middle");
    let try_once = |round: u64| {
        let place = Folder(folder.0.join(round.to_string()));
        let computer = TestComputer::new(&place, "Test Mac");
        let engine = phone(&place.0.join("phone"));
        let (_showing, code) = computer.show_code();
        engine.use_code(code).unwrap();
        // Pairing takes about 10 milliseconds here, so these are spread over all of it.
        std::thread::sleep(Duration::from_micros(300 * round));
        if round.is_multiple_of(3) {
            engine.disconnect().unwrap();
            assert_eq!((engine.computer(), names_on_disk(&engine)), (None, vec![]));
            return;
        }
        engine.stop_pairing();
        let is_paired = engine.computer().is_some();
        assert_eq!(names_on_disk(&engine).len(), usize::from(is_paired));
        // The computer may need a moment to save it.
        let start = Instant::now();
        let knows = || {
            let list = Paired::load(&computer.list()).unwrap();
            !list.devices().is_empty()
        };
        while knows() != is_paired && start.elapsed() < Duration::from_secs(1) {
            std::thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(knows(), is_paired, "round {round}");
    };
    std::thread::scope(|scope| {
        for lane in 0..6 {
            let try_once = &try_once;
            scope.spawn(move || (0..8).for_each(|turn| try_once(lane + 6 * turn)));
        }
    });
}

/// The app goes to the background and comes back, again and again.
#[test]
fn looking_can_stop_and_start_often() {
    let _ports = PORTS.lock().unwrap_or_else(PoisonError::into_inner);
    let folder = Folder::new("mobile-often");
    let engine = phone(&folder.0.join("phone"));
    let start = Instant::now();
    for _ in 0..20 {
        engine.look().unwrap();
        engine.look().unwrap();
        engine.stop_looking();
        engine.stop_looking();
    }
    assert!(start.elapsed() < Duration::from_secs(1));
    assert_eq!(engine.events(), []);

    // It answers computers each time the app looks, and not in between.
    engine.look().unwrap();
    assert!(engine.lock().findable.is_some());
    engine.stop_looking();
    assert!(engine.lock().findable.is_none());
    assert_eq!(engine.events(), []);
}

#[test]
fn disconnecting_reaches_the_other_side() {
    let _ports = PORTS.lock().unwrap_or_else(PoisonError::into_inner);
    let folder = Folder::new("mobile-forgotten");
    let at_phone = folder.0.join("phone");
    let computer = TestComputer::new(&folder, "Test Mac");
    let connect = || {
        pair_on_disk(&at_phone, &computer);
        let (engine, link) = (phone(&at_phone), computer.link());
        wait_for(|| engine.events().contains(&EngineEvent::Here).then_some(()));
        wait_for(|| {
            let mut events = link.events();
            events.find(|event| matches!(event, LinkEvent::Here { .. }))
        });
        (engine, link)
    };
    let until_away = |link: &Link| {
        let mut events = Vec::new();
        wait_for(|| {
            events.extend(link.events());
            events
                .iter()
                .any(|event| matches!(event, LinkEvent::Away))
                .then_some(())
        });
        std::thread::sleep(Duration::from_millis(200));
        events.extend(link.events());
        events
            .iter()
            .any(|event| matches!(event, LinkEvent::Forgotten))
    };

    // The computer disconnects.
    let (engine, link) = connect();
    link.disconnect();
    let mut events = Vec::new();
    wait_for(|| {
        events.extend(engine.events());
        events.contains(&EngineEvent::Forgotten).then_some(())
    });
    assert_eq!(events, [EngineEvent::Away, EngineEvent::Forgotten]);
    // The app decides when to forget it. Until then nothing calls a computer that isn't ours.
    assert!(engine.computer().is_some());
    engine.wake().unwrap();
    assert!(engine.lock().link.is_none());
    engine.disconnect().unwrap();
    assert_eq!(engine.computer(), None);
    drop(engine);

    // The phone disconnects.
    let (engine, link) = connect();
    engine.disconnect().unwrap();
    assert!(until_away(&link));
    drop((engine, link));

    // The app only closes.
    let (engine, link) = connect();
    drop(engine);
    assert!(!until_away(&link));
}

#[test]
fn a_notification_can_be_taken_away() {
    let _ports = PORTS.lock().unwrap_or_else(PoisonError::into_inner);
    let folder = Folder::new("mobile-gone");
    let at_phone = folder.0.join("phone");
    let computer = TestComputer::new(&folder, "Test Mac");
    pair_on_disk(&at_phone, &computer);
    let engine = phone(&at_phone);
    // The computer is away, so this goes nowhere.
    engine.send_alert_gone("too early".into());
    let link = computer.link();
    wait_for(|| engine.events().contains(&EngineEvent::Here).then_some(()));

    let app = "Messages".into();
    engine.send_alert("chat|42".into(), app, "Zoë".into(), "Six?".into());
    engine.send_alert_gone("chat|42".into());
    let mut keys = Vec::new();
    wait_for(|| {
        keys.extend(link.events().filter_map(|event| match event {
            LinkEvent::Alert { alert } => Some((alert.key, true)),
            LinkEvent::AlertGone { key } => Some((key, false)),
            _ => None,
        }));
        (keys.len() == 2).then_some(())
    });
    assert_eq!(
        keys,
        [("chat|42".to_owned(), true), ("chat|42".to_owned(), false)]
    );
}

/// The phone as a trackpad and slide remote, the whole way.
#[test]
fn the_phone_controls_the_computer() {
    use syncbridge_core::net::{self, RemoteEvent};

    let _ports = PORTS.lock().unwrap_or_else(PoisonError::into_inner);
    let folder = Folder::new("mobile-remote");
    let at_phone = folder.0.join("phone");
    let computer = TestComputer::new(&folder, "Test Mac");
    let engine = phone(&at_phone);
    let refused = |why| [EngineEvent::RemoteRefused { why }];
    engine.open_remote();
    assert_eq!(engine.events(), refused(RemoteProblem::Away));
    engine.ask_remote();
    let (answer, wait) = (RemoteAnswer::Away, 0);
    assert_eq!(
        engine.events(),
        [EngineEvent::RemoteAnswered { answer, wait }]
    );
    drop(engine);

    pair_on_disk(&at_phone, &computer);
    let engine = phone(&at_phone);
    let link = computer.link();
    wait_for(|| engine.events().contains(&EngineEvent::Here).then_some(()));
    let next_event = || {
        wait_for(|| {
            let mut events = engine.events();
            assert!(events.len() < 2, "{events:?}");
            events.pop()
        })
    };
    engine.open_remote();
    assert_eq!([next_event()], refused(RemoteProblem::NotAllowed));

    // So the phone asks, and the person at the computer says yes.
    engine.ask_remote();
    wait_for(|| {
        let mut events = link.events();
        events.find(|event| matches!(event, LinkEvent::Remote(RemoteEvent::Asked)))
    });
    link.allow_remote(true);
    link.answer_remote(true);
    let answer = RemoteAnswer::Yes;
    assert_eq!(next_event(), EngineEvent::RemoteAnswered { answer, wait });
    engine.open_remote();
    assert_eq!(next_event(), EngineEvent::RemoteOpened);
    let remote = wait_for(|| {
        link.events().find_map(|event| match event {
            LinkEvent::Remote(RemoteEvent::Started { remote }) => Some(remote),
            _ => None,
        })
    });
    engine.remote_move(3.5, -1.);
    engine.remote_button(RemoteButton::Right, true);
    engine.remote_button(RemoteButton::Right, false);
    engine.remote_scroll(0., 12.);
    engine.remote_key(RemoteKey::Back, true);
    engine.remote_key(RemoteKey::Next, true);
    engine.remote_still_down();
    let button = |is_down| RemoteInput::Button {
        button: net::RemoteButton::Right,
        is_down,
    };
    let key = |key| RemoteInput::Key { key, is_down: true };
    for expected in [
        RemoteInput::Move { dx: 3.5, dy: -1. },
        button(true),
        button(false),
        RemoteInput::Scroll { dx: 0., dy: 12. },
        key(net::RemoteKey::Back),
        key(net::RemoteKey::Next),
    ] {
        assert_eq!(remote.next(), Some(expected));
    }

    // Someone presses Escape on the computer, and that holds until it's allowed again. Then the
    // phone starts again, and closes it itself.
    link.end_remote();
    assert_eq!(remote.next(), None);
    assert_eq!(
        next_event(),
        EngineEvent::RemoteClosed { by_computer: true }
    );
    engine.open_remote();
    assert_eq!([next_event()], refused(RemoteProblem::NotAllowed));
    link.allow_remote(true);
    std::thread::sleep(Duration::from_millis(20));
    engine.open_remote();
    assert_eq!(next_event(), EngineEvent::RemoteOpened);
    engine.close_remote();
    assert_eq!(
        next_event(),
        EngineEvent::RemoteClosed { by_computer: false }
    );
}

/// The computer asks for the phone's notifications, and each knows how things stand on the other.
#[test]
fn the_computer_asks_for_the_phones_notifications() {
    use syncbridge_core::net::{Answer, AskEvent};

    let _ports = PORTS.lock().unwrap_or_else(PoisonError::into_inner);
    let folder = Folder::new("mobile-alerts-ask");
    let at_phone = folder.0.join("phone");
    let computer = TestComputer::new(&folder, "Test Mac");
    drop(phone(&at_phone));
    pair_on_disk(&at_phone, &computer);
    let engine = phone(&at_phone);
    engine.set_alerts_on(false);
    let link = computer.link();
    wait_for(|| engine.events().contains(&EngineEvent::Here).then_some(()));
    let phone_says = || {
        wait_for(|| {
            link.events().find_map(|event| match event {
                LinkEvent::Details { details } => Some(details.alerts_on),
                _ => None,
            })
        })
    };
    engine.send_details(Some("Android 16".into()), Some(82), false);
    assert_eq!(phone_says(), Some(false));

    link.ask_alerts();
    wait_for(|| {
        engine
            .events()
            .contains(&EngineEvent::AlertsAsked)
            .then_some(())
    });
    engine.set_alerts_on(true);
    engine.answer_alerts(true);
    let mut events = Vec::new();
    wait_for(|| {
        events.extend(link.events());
        (events.len() == 2).then_some(())
    });
    let is_yes = |event: &LinkEvent| {
        let answer = Answer::Yes;
        let wait = Duration::ZERO;
        matches!(event, LinkEvent::AlertsAsk(heard) if *heard == AskEvent::Answered { answer, wait })
    };
    let is_on = |event: &LinkEvent| matches!(event, LinkEvent::Details { details } if details.alerts_on == Some(true));
    assert!(
        events.iter().any(is_yes) && events.iter().any(is_on),
        "{events:?}"
    );

    // The phone's Remote screen knows whether it's allowed before anyone taps.
    let computer_says = || {
        wait_for(|| {
            engine.events().into_iter().find_map(|event| match event {
                EngineEvent::Details { allows_remote, .. } => Some(allows_remote),
                _ => None,
            })
        })
    };
    link.send_details(Details {
        os: Some("macOS 27.3".into()),
        ..Details::default()
    });
    assert_eq!(computer_says(), Some(false));
    link.allow_remote(true);
    assert_eq!(computer_says(), Some(true));

    // A new link hears it from the engine, without the app saying it again.
    drop(link);
    wait_for(|| engine.events().contains(&EngineEvent::Away).then_some(()));
    engine.lock().link = None;
    engine.wake().unwrap();
    let link = computer.link();
    wait_for(|| engine.events().contains(&EngineEvent::Here).then_some(()));
    link.ask_alerts();
    wait_for(|| link.events().find(is_yes));
    // But it isn't carried over to the next computer.
    engine.disconnect().unwrap();
    assert_eq!(engine.lock().alerts_on, None);
}

/// The app shows a question, and then its computer is replaced, forgotten, or forgets the phone.
#[test]
fn a_question_never_outlives_its_computer() {
    let _ports = PORTS.lock().unwrap_or_else(PoisonError::into_inner);
    let folder = Folder::new("mobile-ask-over");
    let (computer, other) = (
        TestComputer::new(&folder, "Test Mac"),
        TestComputer::new(&folder, "Other"),
    );
    let showing = other.show_code();
    for way in [
        "paired anew",
        "disconnected here",
        "disconnected there",
        "answered",
    ] {
        let at_phone = folder.0.join(way);
        drop(phone(&at_phone));
        pair_on_disk(&at_phone, &computer);
        let engine = phone(&at_phone);
        let link = computer.link();
        wait_for(|| engine.events().contains(&EngineEvent::Here).then_some(()));
        link.ask_alerts();
        wait_for(|| {
            engine
                .events()
                .contains(&EngineEvent::AlertsAsked)
                .then_some(())
        });

        let mut events = Vec::new();
        let mut until = |last: fn(&EngineEvent) -> bool| {
            wait_for(|| {
                events.extend(engine.events());
                events.iter().any(last).then_some(())
            });
        };
        match way {
            "paired anew" => {
                engine.use_code(showing.1.clone()).unwrap();
                until(|event| matches!(event, EngineEvent::Paired { .. }));
            }
            "disconnected here" => engine.disconnect().unwrap(),
            "disconnected there" => {
                link.disconnect();
                until(|event| *event == EngineEvent::Forgotten);
            }
            _ => {
                engine.answer_alerts(false);
                engine.disconnect().unwrap();
            }
        }
        events.extend(engine.events());
        let is_over = |event: &&EngineEvent| **event == EngineEvent::AlertsAskOver;
        let times = events.iter().filter(is_over).count();
        assert_eq!(times, usize::from(way != "answered"), "{way}: {events:?}");
    }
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

/// What's private doesn't show up where someone prints an event: not a web address, and not which
/// notification someone has.
#[test]
fn what_is_private_stays_out_of_what_is_printed() {
    let secret = "https://museu.example/visit?ticket=4711";
    let hidden = || Hidden {
        text: secret.into(),
    };
    for event in [
        EngineEvent::AddressAsked {
            id: 7,
            address: hidden(),
        },
        EngineEvent::AlertClosed { key: hidden() },
    ] {
        let shown = format!("{event:?}");
        assert!(
            !shown.contains("museu") && !shown.contains("4711"),
            "{shown}"
        );
        assert!(shown.contains("39 bytes"), "{shown}");
    }
    // And a picture's event never has the picture in it, only how big it is.
    let event = EngineEvent::Picture {
        is_png: true,
        size: 300_000,
    };
    assert_eq!(
        format!("{event:?}"),
        "Picture { is_png: true, size: 300000 }"
    );
}

/// The check that both apps use before they show or open an address, and the biggest picture.
#[test]
fn the_app_can_ask_what_passes() {
    assert_eq!(
        web_address(" HTTPS://museu.example/visit \n".into()).as_deref(),
        Some("https://museu.example/visit")
    );
    for text in [
        "museu.example",
        "file:///etc/passwd",
        "intent://museu.example#Intent;scheme=https;end",
        "https://bank.example@evil.example",
        "https://museu.example/\nhttps://other.example",
    ] {
        assert_eq!(web_address(text.into()), None, "{text}");
    }
    assert_eq!(max_picture_bytes(), 5 * 1024 * 1024);
}

/// A phone and its computer, connected, where both can do everything new and have heard so.
fn able(folder: &Folder) -> (Arc<Engine>, Link) {
    use syncbridge_core::net::Can;

    let at_phone = folder.0.join("phone");
    let computer = TestComputer::new(folder, "Test Mac");
    drop(phone(&at_phone));
    pair_on_disk(&at_phone, &computer);
    let engine = phone(&at_phone);
    // Said before the computer is there, like an app that starts.
    engine.set_can(true, true, true, true);
    let link = computer.link();
    link.set_can(Can {
        open_links: true,
        take_pictures: true,
        media_keys: true,
        spot: true,
        ..Can::default()
    });
    wait_for(|| engine.events().contains(&EngineEvent::Here).then_some(()));
    wait_for(|| {
        link.events()
            .any(|event| matches!(event, LinkEvent::Here { .. }))
            .then_some(())
    });
    engine.send_details(Some("Android 16".into()), Some(82), false);
    let phone_can = wait_for(|| {
        link.events().find_map(|event| match event {
            LinkEvent::Details { details } => Some(details.can),
            _ => None,
        })
    });
    assert!(phone_can.open_links && phone_can.take_pictures);
    assert!(phone_can.close_alerts && phone_can.ring);
    // A phone doesn't claim what only a computer does.
    assert!(!phone_can.media_keys && !phone_can.spot);
    link.send_details(Details {
        os: Some("macOS 27.3".into()),
        ..Details::default()
    });
    let computer_can = wait_for(|| {
        engine.events().into_iter().find_map(|event| match event {
            EngineEvent::Details {
                opens_links,
                takes_pictures,
                takes_media,
                shows_spot,
                ..
            } => Some([opens_links, takes_pictures, takes_media, shows_spot]),
            _ => None,
        })
    });
    assert_eq!(computer_can, [true; 4]);
    (engine, link)
}

/// The next thing the app hears, when it's one thing.
fn next_event(engine: &Engine) -> EngineEvent {
    wait_for(|| {
        let mut events = engine.events();
        assert!(events.len() < 2, "{events:?}");
        events.pop()
    })
}

/// A web address goes each way, and opens only after a yes.
#[test]
fn a_web_address_is_offered_each_way() {
    use syncbridge_core::net::{AddressEvent, Answer, WebAddress};

    let _ports = PORTS.lock().unwrap_or_else(PoisonError::into_inner);
    let folder = Folder::new("mobile-address");
    let (engine, link) = able(&folder);
    let address_event = || {
        wait_for(|| {
            link.events().find_map(|event| match event {
                LinkEvent::Address(event) => Some(event),
                _ => None,
            })
        })
    };

    // Up to the computer. What isn't a web address doesn't even leave.
    assert!(engine.offer_address("file:///etc/passwd".into()).is_err());
    assert!(engine.offer_address("museu.example".into()).is_err());
    let offered = engine
        .offer_address(" https://museu.example/visit\n".into())
        .unwrap();
    let AddressEvent::Asked { id, address } = address_event() else {
        panic!("that's no question");
    };
    assert_eq!(address.as_str(), "https://museu.example/visit");
    link.answer_address(id, true);
    let (answer, wait) = (RemoteAnswer::Yes, 0);
    assert_eq!(
        next_event(&engine),
        EngineEvent::AddressAnswered {
            id: offered,
            answer,
            wait
        }
    );

    // Down to the phone. A no lasts for half a minute.
    let offered = link.offer_address(WebAddress::new("https://other.example").unwrap());
    let EngineEvent::AddressAsked { id, address } = next_event(&engine) else {
        panic!("that's no question");
    };
    assert_eq!(address.text, "https://other.example");
    engine.answer_address(id, false);
    let AddressEvent::Answered { id, answer, wait } = address_event() else {
        panic!("that's no answer");
    };
    assert_eq!((id, answer), (offered, Answer::No));
    assert_eq!(wait, Duration::from_secs(30));
    assert_eq!(engine.lock().address_asked, None);
}

/// The app is asked about an address, and then its computer is forgotten.
#[test]
fn an_address_question_never_outlives_its_computer() {
    use syncbridge_core::net::WebAddress;

    let _ports = PORTS.lock().unwrap_or_else(PoisonError::into_inner);
    let folder = Folder::new("mobile-address-over");
    let (engine, link) = able(&folder);
    // The first question got a yes, so nothing stands in the way of the second.
    for answers in [true, false] {
        link.offer_address(WebAddress::new("https://museu.example").unwrap());
        let EngineEvent::AddressAsked { id, .. } = next_event(&engine) else {
            panic!("that's no question");
        };
        if answers {
            engine.answer_address(id, true);
            continue;
        }
        engine.disconnect().unwrap();
        assert_eq!(engine.events(), [EngineEvent::AddressAskOver { id }]);
    }
}

/// A picture goes each way, and what's too big is refused before anything is sent.
#[test]
fn a_copied_picture_goes_each_way() {
    use syncbridge_core::net::{MAX_PICTURE, Picture};

    let _ports = PORTS.lock().unwrap_or_else(PoisonError::into_inner);
    let folder = Folder::new("mobile-picture");
    let (engine, link) = able(&folder);
    let png = |length: usize| {
        let mut bytes = vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
        bytes.resize(length, 7);
        bytes
    };

    // Too big, and not a picture: neither leaves, and the app can tell which it was.
    let too_big = engine.send_picture(png(MAX_PICTURE + 1));
    assert!(matches!(too_big, Err(EngineError::TooBig)), "{too_big:?}");
    let text = engine.send_picture(b"Dinner at seven, at the usual place".to_vec());
    assert!(matches!(text, Err(EngineError::Failed { .. })), "{text:?}");
    assert_eq!(engine.take_picture().map(|picture| picture.is_png), None);

    // Up to the computer.
    let sent = engine.send_picture(png(MAX_PICTURE)).unwrap();
    let arrived = wait_for(|| {
        link.events().find_map(|event| match event {
            LinkEvent::ClipPicture { picture } => Some(picture),
            _ => None,
        })
    });
    assert!(arrived.bytes() == png(MAX_PICTURE));
    assert_eq!(next_event(&engine), EngineEvent::ClipSent { id: sent });

    // Down to the phone. The event says what it is, and the app fetches it once.
    for size in [300_000, 1000] {
        link.send_picture(Picture::new(png(size)).unwrap());
        let (is_png, size) = (true, size as u64);
        assert_eq!(next_event(&engine), EngineEvent::Picture { is_png, size });
    }
    // The newest is the one that's there, like on any clipboard.
    let picture = engine.take_picture().unwrap();
    assert!(picture.is_png && picture.bytes == png(1000));
    assert!(engine.take_picture().is_none());

    // It doesn't stay behind for the next computer.
    link.send_picture(Picture::new(png(1000)).unwrap());
    assert!(matches!(next_event(&engine), EngineEvent::Picture { .. }));
    engine.disconnect().unwrap();
    assert!(engine.take_picture().is_none());
}

/// The computer can close the notifications it was shown since it arrived, and no others.
#[test]
fn the_computer_closes_only_what_it_was_shown() {
    let _ports = PORTS.lock().unwrap_or_else(PoisonError::into_inner);
    let folder = Folder::new("mobile-close");
    let (engine, link) = able(&folder);
    let app = || "Messages".to_owned();
    // Android's key has a tag in it that isn't tidy. The computer gets it tidied.
    let given = "0|com.chat|7|two  spaces|10123";
    engine.send_alert(given.into(), app(), "Zoë".into(), "Six?".into());
    engine.send_alert(
        "0|com.chat|8|null|10123".into(),
        app(),
        "Ana".into(),
        "Hi".into(),
    );
    let mut keys = Vec::new();
    wait_for(|| {
        keys.extend(link.events().filter_map(|event| match event {
            LinkEvent::Alert { alert } => Some(alert.key),
            _ => None,
        }));
        (keys.len() == 2).then_some(())
    });
    assert_eq!(keys[0], "0|com.chat|7|two spaces|10123");

    // One that it never saw, then one that it did. Only that one reaches the app, with the key
    // as Android knows it, and only once.
    assert!(link.close_alert("0|com.bank|1|null|10200".into()));
    assert!(link.close_alert(keys[0].clone()));
    assert!(link.close_alert(keys[0].clone()));
    let closed = next_event(&engine);
    let EngineEvent::AlertClosed { key } = closed else {
        panic!("{closed:?}");
    };
    assert_eq!(key.text, given);
    // One that's gone from the phone meanwhile can't be closed any more.
    engine.send_alert_gone("0|com.chat|8|null|10123".into());
    assert!(link.close_alert(keys[1].clone()));
    std::thread::sleep(Duration::from_millis(300));
    let news: Vec<_> = engine.events();
    assert_eq!(news, []);

    // After the computer left and came back, what it saw before doesn't count.
    engine.send_alert(
        "0|com.chat|9|null|10123".into(),
        app(),
        "Zoë".into(),
        "?".into(),
    );
    wait_for(|| {
        link.events()
            .any(|event| matches!(event, LinkEvent::Alert { .. }))
            .then_some(())
    });
    drop(link);
    wait_for(|| engine.events().contains(&EngineEvent::Away).then_some(()));
    assert_eq!(
        engine.lock().sent_keys.closed("0|com.chat|9|null|10123"),
        None
    );
}

/// The computer makes the phone ring, and the app always hears when to stop.
#[test]
fn the_computer_rings_the_phone() {
    use syncbridge_core::net::RingEvent;

    let _ports = PORTS.lock().unwrap_or_else(PoisonError::into_inner);
    let folder = Folder::new("mobile-ring");
    let (engine, link) = able(&folder);
    let ring_event = || {
        wait_for(|| {
            link.events().find_map(|event| match event {
                LinkEvent::Ring(event) => Some(event),
                _ => None,
            })
        })
    };

    // The computer stops it.
    link.ring();
    assert_eq!(next_event(&engine), EngineEvent::RingStart);
    assert_eq!(ring_event(), RingEvent::Ringing);
    link.stop_ring();
    assert_eq!(next_event(&engine), EngineEvent::RingStop);
    assert_eq!(ring_event(), RingEvent::Over { by_phone: false });

    // Someone picks the phone up. The app isn't told to stop what it just stopped.
    link.ring();
    assert_eq!(next_event(&engine), EngineEvent::RingStart);
    assert_eq!(ring_event(), RingEvent::Ringing);
    engine.ring_stopped();
    assert_eq!(ring_event(), RingEvent::Over { by_phone: true });
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(engine.events(), []);

    // The computer is disconnected on the phone while it rings. The link can't say stop any
    // more, so the engine does.
    link.ring();
    assert_eq!(next_event(&engine), EngineEvent::RingStart);
    engine.disconnect().unwrap();
    assert_eq!(engine.events(), [EngineEvent::RingStop]);
}

/// The media keys and the spot go through the remote, when the computer takes them.
#[test]
fn media_keys_and_the_spot_reach_the_computer() {
    use syncbridge_core::net::{self, RemoteEvent};

    let _ports = PORTS.lock().unwrap_or_else(PoisonError::into_inner);
    let folder = Folder::new("mobile-media");
    let (engine, link) = able(&folder);
    link.allow_remote(true);
    std::thread::sleep(Duration::from_millis(20));
    engine.open_remote();
    let remote = wait_for(|| {
        link.events().find_map(|event| match event {
            LinkEvent::Remote(RemoteEvent::Started { remote }) => Some(remote),
            _ => None,
        })
    });
    wait_for(|| {
        engine
            .events()
            .contains(&EngineEvent::RemoteOpened)
            .then_some(())
    });
    // The computer says how loud it is, so the app has a slider for it.
    link.set_volume(Some((40, true)));
    let heard = wait_for(|| {
        engine.events().into_iter().find_map(|event| match event {
            EngineEvent::Details {
                volume: Some(level),
                is_muted,
                ..
            } => Some((level, is_muted)),
            _ => None,
        })
    });
    assert_eq!(heard, (40, true));
    engine.remote_volume(250);
    engine.remote_mute(false);
    for expected in [
        RemoteInput::Volume { level: 100 },
        RemoteInput::Mute { is_muted: false },
    ] {
        assert_eq!(remote.next(), Some(expected));
    }
    engine.remote_spot(true);
    engine.remote_move(2., 0.);
    engine.remote_media(MediaKey::PlayPause, true);
    engine.remote_media(MediaKey::PlayPause, false);
    engine.remote_media(MediaKey::Mute, true);
    engine.remote_media(MediaKey::Mute, false);
    engine.remote_spot(false);
    let media = |key, is_down| RemoteInput::Media { key, is_down };
    for expected in [
        RemoteInput::Spot { is_on: true },
        RemoteInput::Move { dx: 2., dy: 0. },
        media(net::MediaKey::PlayPause, true),
        media(net::MediaKey::PlayPause, false),
        media(net::MediaKey::Mute, true),
        media(net::MediaKey::Mute, false),
        RemoteInput::Spot { is_on: false },
    ] {
        assert_eq!(remote.next(), Some(expected));
    }
}
