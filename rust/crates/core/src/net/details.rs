//! What a device says about itself. The computer tells the phone its system, how full its memory
//! and disk are and its battery, for the phone's Home screen. The phone tells the computer its
//! battery, for the sidebar. Each sends it when the other arrives, and now and then after that,
//! because some of it changes.
//!
//! It travels as a few lines of text, one thing per line, like `os macOS 27.3` or
//! `memory 9876543210 17179869184`. A line that isn't understood is skipped, so a newer computer
//! can say more to an older phone.

use quinn::{RecvStream, SendStream};

use super::protocol::{self, Outgoing};
use super::{Connection, Error, Result, Side};

/// The longest a name in here can be, like the name of a chip.
const MAX_NAME: usize = 60;

/// What a device can do with the newer things the other one could send it. Everything is off
/// until its interface says otherwise with `Link::set_can`, and it's all off for an older version,
/// which says nothing about it. Nothing is sent to a device that didn't say it can take it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Can {
    /// It asks its person when a web address is offered, and opens it after a yes.
    pub open_links: bool,
    /// It takes pictures on its clipboard.
    pub take_pictures: bool,
    /// Only a computer: it presses the media keys that the phone sends in the remote.
    pub media_keys: bool,
    /// Only a computer: it draws the spot around its pointer when the phone says so.
    pub spot: bool,
    /// Only a phone: it closes a notification that was closed on the computer.
    pub close_alerts: bool,
    /// Only a phone: it rings when the computer asks.
    pub ring: bool,
}

impl Can {
    /// The lines of the details, in the order of the fields.
    const LINES: [&str; 6] = ["links", "pictures", "media", "spot", "closing", "ring"];

    fn all(&mut self) -> [&mut bool; 6] {
        [
            &mut self.open_links,
            &mut self.take_pictures,
            &mut self.media_keys,
            &mut self.spot,
            &mut self.close_alerts,
            &mut self.ring,
        ]
    }

    /// Without what only the other kind of device can do. Nobody can claim it, and nobody is
    /// believed who does.
    pub(super) fn of(mut self, side: Side) -> Self {
        match side {
            Side::Phone => (self.media_keys, self.spot) = (false, false),
            Side::Computer => (self.close_alerts, self.ring) = (false, false),
        }
        self
    }
}

/// Each one is `None` when the device couldn't find it out, or doesn't say.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Details {
    /// Like "macOS 27.3".
    pub os: Option<String>,
    /// Like "MacBook Air".
    pub model: Option<String>,
    /// Like "Apple M3".
    pub chip: Option<String>,
    /// In bytes: what's in use, and all of it.
    pub memory: Option<(u64, u64)>,
    /// In bytes: what's free, and all of it.
    pub disk: Option<(u64, u64)>,
    /// From 0 to 100, and whether it's charging. Not every computer has one.
    pub battery: Option<(u8, bool)>,
    /// Seconds since the computer started.
    pub uptime: Option<u64>,
    /// Of SyncBridge on the computer.
    pub version: Option<String>,
    /// From a phone: whether its notifications are shown on the computer. The link fills this in
    /// and the next one too, from `Link::set_alerts_on` and `Link::allow_remote`.
    pub alerts_on: Option<bool>,
    /// From a computer: whether the phone may control it right now.
    pub allows_remote: Option<bool>,
    /// From a computer: whether it can type what the phone sends in the remote. The link fills this
    /// in as well, from `Link::set_takes_text`.
    pub takes_text: Option<bool>,
    /// What it can do with the newer things. The link fills this in too, from `Link::set_can`.
    pub can: Can,
    /// From a computer: how loud it plays, from 0 to 100, and whether it's muted. The link fills
    /// this in from `Link::set_volume`. Missing from an older computer and from one that can't
    /// tell, and then the phone has no slider for it.
    pub volume: Option<(u8, bool)>,
}

impl Details {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    fn write(&self) -> String {
        let mut text = String::new();
        let mut line = |key: &str, value: String| {
            text.push_str(key);
            text.push(' ');
            text.push_str(&value);
            text.push('\n');
        };
        let names = [
            ("os", &self.os),
            ("model", &self.model),
            ("chip", &self.chip),
            ("version", &self.version),
        ];
        for (key, name) in names {
            if let Some(name) = name.as_deref().and_then(tidy) {
                line(key, name);
            }
        }
        if let Some((used, all)) = self.memory {
            line("memory", format!("{used} {all}"));
        }
        if let Some((free, all)) = self.disk {
            line("disk", format!("{free} {all}"));
        }
        if let Some((percent, is_charging)) = self.battery {
            let state = if is_charging { "charging" } else { "not" };
            line("battery", format!("{} {state}", percent.min(100)));
        }
        if let Some(uptime) = self.uptime {
            line("uptime", uptime.to_string());
        }
        let yes_or_no = |is_so| if is_so { "yes" } else { "no" }.to_owned();
        if let Some(is_on) = self.alerts_on {
            line("alerts", yes_or_no(is_on));
        }
        if let Some(is_allowed) = self.allows_remote {
            line("remote", yes_or_no(is_allowed));
        }
        if let Some(takes_text) = self.takes_text {
            line("text", yes_or_no(takes_text));
        }
        if let Some((level, is_muted)) = self.volume {
            let state = if is_muted { "muted" } else { "not" };
            line("volume", format!("{} {state}", level.min(100)));
        }
        // Only what it can do gets a line. Without one it can't, like an older version.
        let mut can = self.can;
        for (key, can) in Can::LINES.into_iter().zip(can.all()) {
            if *can {
                line(key, yes_or_no(true));
            }
        }
        text
    }

    fn read(text: &str) -> Self {
        let mut details = Self::default();
        for line in text.lines() {
            let Some((key, value)) = line.split_once(' ') else {
                continue;
            };
            match key {
                "os" => details.os = tidy(value),
                "model" => details.model = tidy(value),
                "chip" => details.chip = tidy(value),
                "version" => details.version = tidy(value),
                "memory" => details.memory = two(value).filter(|(used, all)| used <= all),
                "disk" => details.disk = two(value).filter(|(free, all)| free <= all),
                "battery" => {
                    details.battery = value.split_once(' ').and_then(|(percent, state)| {
                        let percent = percent.parse::<u8>().ok().filter(|percent| *percent <= 100);
                        Some((percent?, state == "charging"))
                    });
                }
                "uptime" => details.uptime = value.parse().ok(),
                "alerts" => details.alerts_on = yes(value),
                "remote" => details.allows_remote = yes(value),
                "text" => details.takes_text = yes(value),
                "volume" => {
                    details.volume = value.split_once(' ').and_then(|(level, state)| {
                        let level = level.parse::<u8>().ok().filter(|level| *level <= 100);
                        Some((level?, state == "muted"))
                    });
                }
                key => {
                    // Only a clear yes is one.
                    let lines = Can::LINES.into_iter().zip(details.can.all());
                    for (_, can) in lines.filter(|(line, _)| *line == key) {
                        *can = yes(value) == Some(true);
                    }
                }
            }
        }
        details
    }
}

/// A name on one line and not too long, or nothing if nothing is left of it.
fn tidy(name: &str) -> Option<String> {
    let words: Vec<&str> = name.split_whitespace().collect();
    let name: String = words.join(" ").chars().take(MAX_NAME).collect();
    (!name.is_empty()).then_some(name)
}

fn yes(value: &str) -> Option<bool> {
    match value {
        "yes" => Some(true),
        "no" => Some(false),
        _ => None,
    }
}

/// Two numbers with a space between them, where the second isn't zero.
fn two(value: &str) -> Option<(u64, u64)> {
    let (first, second) = value.split_once(' ')?;
    let (first, second) = (first.parse().ok()?, second.parse().ok()?);
    (second != 0).then_some((first, second))
}

impl Connection {
    /// Tells the other device about this computer, and waits until it says it has it.
    pub async fn send_details(&self, details: &Details) -> Result<()> {
        let (to, mut from) = self.0.open_bi().await?;
        // Leaving early resets the stream, so the far side gives up too.
        let mut to = Outgoing::new(to);
        protocol::write_details(&mut to, &details.write()).await?;
        let has_it = protocol::read_answer(&mut from).await?;
        to.finish().await;
        if has_it { Ok(()) } else { Err(Error::Declined) }
    }
}

/// Reads what a stream about a device carries, and says thanks. `tell` comes before the thanks, so
/// that whoever listens here hears the newest one last.
pub(super) async fn receive(
    to: SendStream,
    mut from: RecvStream,
    tell: impl FnOnce(Details),
) -> Result<()> {
    let mut to = Outgoing::new(to);
    tell(Details::read(&protocol::read_details(&mut from).await?));
    protocol::write_answer(&mut to, true).await?;
    to.finish().await;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::node::tests::pair;
    use super::*;

    fn all() -> Details {
        Details {
            os: Some("macOS 27.3".into()),
            model: Some("MacBook Air".into()),
            chip: Some("Apple M3".into()),
            memory: Some((9_876_543_210, 17_179_869_184)),
            disk: Some((212_000_000_000, 494_000_000_000)),
            battery: Some((84, true)),
            uptime: Some(273_600),
            version: Some("0.1.0".into()),
            alerts_on: Some(false),
            allows_remote: Some(true),
            takes_text: Some(true),
            can: Can {
                open_links: true,
                take_pictures: true,
                media_keys: true,
                spot: true,
                close_alerts: true,
                ring: true,
            },
            volume: Some((40, false)),
        }
    }

    #[test]
    fn says_how_loud_it_is() {
        for volume in [(0, false), (40, true), (100, false)] {
            let details = Details {
                volume: Some(volume),
                ..Details::default()
            };
            assert_eq!(Details::read(&details.write()), details);
        }
        let quiet = Details {
            volume: Some((40, true)),
            ..Details::default()
        };
        assert_eq!(quiet.write(), "volume 40 muted\n");
        // More than all of it is all of it.
        let loud = Details {
            volume: Some((250, false)),
            ..Details::default()
        };
        assert_eq!(Details::read(&loud.write()).volume, Some((100, false)));
        // An older computer says nothing, and what isn't a level from 0 to 100 is nothing too.
        assert_eq!(Details::read("os macOS 14\nremote yes\n").volume, None);
        for nonsense in [
            "volume",
            "volume 40",
            "volume loud not",
            "volume 101 not",
            "volume -1 not",
            "volume 4.5 not",
            "volume  40 not",
        ] {
            assert_eq!(Details::read(nonsense).volume, None, "{nonsense}");
        }
    }

    #[test]
    fn says_what_it_can_do_and_nothing_about_the_rest() {
        // Each one has a line of its own, and only when it's so.
        let lines = ["links", "pictures", "media", "spot", "closing", "ring"];
        for (number, line) in lines.into_iter().enumerate() {
            let mut can = Can::default();
            *can.all()[number] = true;
            let details = Details {
                can,
                ..Details::default()
            };
            assert_eq!(details.write(), format!("{line} yes\n"));
            assert_eq!(Details::read(&details.write()), details);
        }
        // An older version says nothing about any of it, and then it can't. Neither can one that
        // says anything but a clear yes, and a later line counts.
        let older = "os Android 16\nbattery 82 not\nalerts yes\n";
        assert_eq!(Details::read(older).can, Can::default());
        let unclear =
            "links no\npictures maybe\nmedia\nspot  yes\nclosing YES\nring yes\nring no\n";
        assert_eq!(Details::read(unclear).can, Can::default());
        // And an older version skips these lines, like any it doesn't know: what it does know
        // still reads the same with them in between.
        let mixed = format!("links yes\n{older}ring yes\n");
        let read = Details::read(&mixed);
        assert_eq!(read.os.as_deref(), Some("Android 16"));
        assert_eq!(
            (read.battery, read.alerts_on),
            (Some((82, false)), Some(true))
        );
        assert!(read.can.open_links && read.can.ring && !read.can.take_pictures);

        // Nobody is believed who claims what only the other kind of device can do.
        let everything = all().can;
        let phone = everything.of(Side::Phone);
        assert!(!phone.media_keys && !phone.spot && phone.ring && phone.close_alerts);
        let computer = everything.of(Side::Computer);
        assert!(!computer.ring && !computer.close_alerts && computer.media_keys && computer.spot);
        assert!(phone.open_links && phone.take_pictures);
        assert!(computer.open_links && computer.take_pictures);
    }

    #[test]
    fn says_what_it_was_told() {
        assert_eq!(Details::read(&all().write()), all());
        assert_eq!(
            Details::read(&Details::default().write()),
            Details::default()
        );
        assert!(Details::default().is_empty());
        assert!(!all().is_empty());

        // A desktop computer has no battery.
        let no_battery = Details {
            battery: None,
            ..all()
        };
        assert_eq!(Details::read(&no_battery.write()), no_battery);
    }

    #[test]
    fn skips_what_makes_no_sense() {
        let text = "colour teal\nos\nos  \nmemory 5 0\nmemory 9 4\ndisk lots 4\nbattery 140 charging\n\
                    battery 40\nuptime soon\nalerts maybe\nremote\nchip  Apple \t M3 \n";
        let details = Details::read(text);
        assert_eq!(
            details,
            Details {
                chip: Some("Apple M3".into()),
                ..Details::default()
            }
        );

        // A name can't smuggle in a line of its own, or go on forever.
        let sneaky = Details {
            os: Some("macOS\nbattery 3 charging".into()),
            model: Some("x".repeat(500)),
            ..Details::default()
        };
        let read = Details::read(&sneaky.write());
        assert_eq!(read.os.as_deref(), Some("macOS battery 3 charging"));
        assert_eq!(read.model.map(|model| model.len()), Some(MAX_NAME));
        assert_eq!(read.battery, None);
    }

    #[tokio::test]
    async fn details_arrive() {
        let (_a, _b, to_b, to_a) = pair().await;
        let receiving = async {
            let (to, mut from) = to_a.0.accept_bi().await?;
            assert_eq!(
                protocol::read_about(&mut from).await?,
                protocol::About::Details
            );
            let mut heard = None;
            receive(to, from, |details| heard = Some(details)).await?;
            Ok::<_, Error>(heard)
        };
        let details = all();
        let (sent, received) = tokio::join!(to_b.send_details(&details), receiving);
        sent.unwrap();
        assert_eq!(received.unwrap(), Some(all()));

        // Nothing to say doesn't even leave.
        let nothing = to_b.send_details(&Details::default()).await;
        assert!(matches!(nothing, Err(Error::BadMessage)));
    }
}
