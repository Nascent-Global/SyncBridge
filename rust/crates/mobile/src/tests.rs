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

    /// Finds the phone on the network, and asks to pair with it.
    fn ask(&self, phone: &Engine) -> Session {
        Session::ask(self.me(), self.find(phone), self.list()).unwrap()
    }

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

/// The other way round: the computer finds the phone and starts the pairing.
#[test]
fn a_computer_finds_the_phone_and_asks() {
    let _ports = PORTS.lock().unwrap_or_else(PoisonError::into_inner);
    let folder = Folder::new("mobile-found");
    let engine = phone(&folder.0.join("phone"));
    let computer = TestComputer::new(&folder, "Test Mac");
    assert!(engine.lock().findable.is_none());
    engine.look().unwrap();

    // The computer says no. The phone hears why, and can still be found.
    let asking = computer.ask(&engine);
    let (at_phone, name) = number_at_phone(&engine);
    assert_eq!(
        (at_phone, &*name),
        (number_at_computer(&asking), "Test Mac")
    );
    asking.answer(false);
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

    // The phone says no, the way the app does it. Nobody has to be told what they just did.
    let asking = computer.ask(&engine);
    let (at_phone, _) = number_at_phone(&engine);
    number_at_computer(&asking);
    asking.answer(true);
    engine.answer_number(at_phone, false);
    engine.stop_pairing();
    failed_at_computer(&asking);
    std::thread::sleep(Duration::from_millis(200));
    assert_eq!(engine.events(), []);

    // Both say yes.
    let asking = computer.ask(&engine);
    let (at_phone, _) = number_at_phone(&engine);
    assert_eq!(at_phone, number_at_computer(&asking));
    asking.answer(true);
    engine.answer_number(at_phone, true);
    let paired = wait_for(|| {
        engine.events().into_iter().find_map(|event| match event {
            EngineEvent::Paired { computer } => Some(computer),
            EngineEvent::PairingFailed { reason, .. } => panic!("{reason}"),
            _ => None,
        })
    });
    assert_eq!((&*paired.name, paired.is_mac), ("Test Mac", true));
    wait_for(|| {
        let mut events = asking.events();
        events.find(|event| matches!(event, Event::Paired(_)))
    });
    drop(asking);

    // Nobody else can find it now, not even when the app looks again, and the link works.
    engine.look().unwrap();
    assert!(engine.lock().findable.is_none());
    let link = computer.link();
    wait_for(|| engine.events().contains(&EngineEvent::Here).then_some(()));
    wait_for(|| {
        let mut events = link.events();
        events.find(|event| matches!(event, LinkEvent::Here { .. }))
    });

    // After disconnecting it can be found again, until the app stops looking.
    engine.disconnect().unwrap();
    assert!(engine.lock().findable.is_some());
    computer.find(&engine);
    engine.stop_looking();
    assert!(engine.lock().findable.is_none());
}

/// Two pairings at the same time, one started on each side. Every answer has to reach its own.
#[test]
fn the_phone_asks_while_a_computer_asks_too() {
    let _ports = PORTS.lock().unwrap_or_else(PoisonError::into_inner);
    let folder = Folder::new("mobile-both-ask");
    let engine = phone(&folder.0.join("phone"));
    let (wanted, other) = (
        TestComputer::new(&folder, "Wanted"),
        TestComputer::new(&folder, "Other"),
    );
    let anywhere = ([0, 0, 0, 0], 0).into();
    let waiting = Session::be_found(wanted.me(), Side::Computer, anywhere, wanted.list()).unwrap();
    engine.look().unwrap();
    let id = wanted.me().identity.fingerprint().to_string();
    wait_for(|| engine.nearby().into_iter().find(|found| found.id == id));

    // Another computer asks first, and even gets a yes. Then the person picks one themselves, so
    // that yes must not count any more.
    let asking = other.ask(&engine);
    let (at_phone, name) = number_at_phone(&engine);
    assert_eq!(name, "Other");
    number_at_computer(&asking);
    engine.answer_number(at_phone, true);
    engine.connect(id).unwrap();
    asking.answer(true);
    failed_at_computer(&asking);

    // While that one's number is showing, the other tries again. The phone doesn't show a second
    // number, and turns it away.
    let (at_phone, name) = number_at_phone(&engine);
    assert_eq!(
        (&*at_phone, &*name),
        (&*number_at_computer(&waiting), "Wanted")
    );
    let asking = other.ask(&engine);
    asking.answer(true);
    let mut events = Vec::new();
    wait_for(|| {
        events.extend(engine.events());
        asking.events().find(|event| {
            assert!(!matches!(event, Event::Paired(_)));
            matches!(event, Event::Failed(_))
        })
    });
    events.extend(engine.events());
    assert_eq!(events, []);

    // The yes goes to the one that's on the screen.
    waiting.answer(true);
    engine.answer_number(at_phone, true);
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

#[test]
fn a_no_after_a_yes_hangs_up() {
    let _ports = PORTS.lock().unwrap_or_else(PoisonError::into_inner);
    let folder = Folder::new("mobile-changed-mind");
    let engine = phone(&folder.0.join("phone"));
    let computer = TestComputer::new(&folder, "Test Mac");
    engine.look().unwrap();
    let asking = computer.ask(&engine);
    let (number, _) = number_at_phone(&engine);
    number_at_computer(&asking);
    engine.answer_number(number.clone(), true);
    std::thread::sleep(Duration::from_millis(50));
    engine.answer_number(number, false);
    asking.answer(true);
    failed_at_computer(&asking);
    assert_eq!(engine.events(), []);
    assert_eq!((engine.computer(), names_on_disk(&engine)), (None, vec![]));
    // It can still be found.
    computer.find(&engine);
}

/// One computer takes the place of another between two looks at the screen.
#[test]
fn a_yes_only_counts_for_the_number_that_was_seen() {
    let _ports = PORTS.lock().unwrap_or_else(PoisonError::into_inner);
    let folder = Folder::new("mobile-unseen");
    let engine = phone(&folder.0.join("phone"));
    engine.look().unwrap();
    let mac = TestComputer::new(&folder, "Test Mac").ask(&engine);
    let (seen, _) = number_at_phone(&engine);
    let stranger = TestComputer::new(&folder, "Stranger").ask(&engine);
    drop(mac);
    stranger.answer(true);
    number_at_computer(&stranger);
    stranger.answer(true);
    // The engine knows already, and the person doesn't.
    let (unseen, name) = wait_for(|| {
        engine.events().into_iter().find_map(|event| match event {
            EngineEvent::Number { number, name } => Some((number, name)),
            _ => None,
        })
    });
    assert_eq!(name, "Stranger");
    engine.answer_number(seen.clone(), true);
    engine.answer_number(seen.clone(), false);
    std::thread::sleep(Duration::from_millis(200));
    assert_eq!((engine.events(), engine.computer()), (vec![], None));

    // It was the number that was wrong, not the stranger.
    engine.answer_number(unseen, true);
    paired_at_computer(&stranger);
    engine.disconnect().unwrap();
    // A yes when there's no number at all takes the old one off the screen.
    engine.answer_number(seen, true);
    assert!(matches!(
        engine.events()[..],
        [EngineEvent::PairingFailed { .. }]
    ));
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
        engine.look().unwrap();
        let asking = computer.ask(&engine);
        let (number, _) = number_at_phone(&engine);
        number_at_computer(&asking);
        asking.answer(true);
        engine.answer_number(number.clone(), true);
        paired_at_computer(&asking);
        // `Paired` is waiting at the phone too, and nobody has read it.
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
    let computer = TestComputer::new(&folder, "Test Mac");
    let start = Instant::now();
    for _ in 0..20 {
        engine.look().unwrap();
        engine.look().unwrap();
        engine.stop_looking();
        engine.stop_looking();
    }
    assert!(start.elapsed() < Duration::from_secs(1));
    assert_eq!(engine.events(), []);

    // A computer is asking when the app leaves. That ends on both sides.
    engine.look().unwrap();
    let asking = computer.ask(&engine);
    let (number, _) = number_at_phone(&engine);
    number_at_computer(&asking);
    asking.answer(true);
    engine.stop_looking();
    failed_at_computer(&asking);
    assert!(matches!(
        engine.events()[..],
        [EngineEvent::PairingFailed { .. }]
    ));
    engine.answer_number(number, false);
    assert_eq!(engine.events(), []);

    engine.look().unwrap();
    computer.find(&engine);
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
