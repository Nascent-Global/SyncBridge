//! Notifications from the phone, shown the way this computer shows its own: in the notification
//! centre on a Mac, through the desktop's notification service on Linux, and as what Windows
//! calls a toast. GPUI does all three.
//!
//! The system asks once whether SyncBridge may show notifications. Outside an app bundle, as with
//! `cargo run` on a Mac, nothing is shown.
//!
//! One notification is this computer's own: that the phone's battery is low.

use std::sync::atomic::{AtomicBool, Ordering};

use gpui::{App, SystemNotification};
use syncbridge_core::net::Alert;

/// Something was shown since SyncBridge started. With the first one GPUI has macOS ask whether it
/// may, and after that it never does again, however often something is shown.
static HAS_ASKED: AtomicBool = AtomicBool::new(false);

/// Whether macOS had its one chance to ask. From then on only its settings can change anything.
pub fn has_asked() -> bool {
    HAS_ASKED.load(Ordering::Relaxed)
}

/// Every notification goes through here, so that `has_asked` knows.
fn post(tag: String, title: String, body: String, cx: &App) {
    HAS_ASKED.store(true, Ordering::Relaxed);
    cx.show_system_notification(SystemNotification {
        tag: tag.into(),
        title: title.into(),
        body: body.into(),
        actions: Vec::new(),
    });
}

/// Shows it, in place of an earlier one about the same thing: a chat that got another message
/// stays one notification.
pub fn show(alert: &Alert, cx: &App) {
    let (title, body) = words(alert);
    post(tag(&alert.key), title, body, cx);
}

/// What the system calls the notification about the remote. The phone's own all start with
/// "phone".
const REMOTE: &str = "remote";

/// Says that the phone controls this computer, and how to stop it, for someone who has another app
/// in front.
pub fn remote_started(who: String, how_to_stop: &'static str, cx: &App) {
    post(REMOTE.into(), who, how_to_stop.into(), cx);
}

pub fn remote_is_over(cx: &App) {
    cx.dismiss_system_notification(REMOTE).detach();
}

/// Shows what an alert looks like, which makes macOS ask whether SyncBridge may show any. This is the
/// app speaking for itself, and no made-up message.
pub fn show_one(phone: &str, cx: &App) {
    let body = format!("This is how alerts from {phone} look");
    post("example".into(), "SyncBridge".into(), body, cx);
}

/// At how many percent the phone's battery counts as low.
const LOW: u8 = 15;

/// Whether the phone needs its charger: it's at 15% or less, and isn't charging.
pub fn is_low((percent, is_charging): (u8, bool)) -> bool {
    percent <= LOW && !is_charging
}

/// How full the phone's battery is, in words, beside the small battery that shows the same.
pub fn battery_says((percent, is_charging): (u8, bool)) -> String {
    if is_charging {
        format!("{percent}%, charging")
    } else {
        format!("{percent}%")
    }
}

/// Knows whether the phone's low battery was said already. It's said once each time the battery
/// gets low, and not again before it was above 15%. Charging alone doesn't count as that:
/// someone who unplugs it at 12% knows.
#[derive(Default)]
pub struct LowBattery {
    was_said: bool,
}

impl LowBattery {
    /// The phone said how full it is. True if that's to be said now.
    pub fn hears(&mut self, battery: Option<(u8, bool)>) -> bool {
        let Some(battery) = battery else {
            return false;
        };
        if battery.0 > LOW {
            self.was_said = false;
        }
        let says = is_low(battery) && !self.was_said;
        self.was_said |= says;
        says
    }
}

/// The headline and the line under it: the phone's own name and the number, then the one fact
/// that makes it matter.
fn low_battery_words(phone: &str, percent: u8) -> (String, String) {
    (
        format!("{phone} is at {percent}%"),
        "It isn’t charging.".into(),
    )
}

/// Says that the phone's battery is low, as one of this computer's own notifications. A newer
/// one takes the place of the one before.
pub fn low_battery(phone: &str, percent: u8, cx: &App) {
    let (title, body) = low_battery_words(phone, percent);
    post("battery".into(), title, body, cx);
}

/// Takes it away again, because it's gone from the phone. One that was never shown does nothing.
pub fn dismiss(key: &str, cx: &App) {
    cx.dismiss_system_notification(&tag(key)).detach();
}

/// What the system calls the notification with this key.
fn tag(key: &str) -> String {
    format!("phone {key}")
}

/// The headline and what's under it. The app comes first, because the notification itself says
/// it's from SyncBridge. Many apps use their own name as the title, and that isn't said twice.
pub fn words(alert: &Alert) -> (String, String) {
    let title = if alert.title.is_empty() || alert.title == alert.app {
        alert.app.clone()
    } else {
        format!("{}: {}", alert.app, alert.title)
    };
    (title, alert.text.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_the_app_once() {
        let alert = |title: &str| Alert {
            key: "1".into(),
            app: "Messages".into(),
            title: title.into(),
            text: "See you at six?".into(),
        };
        let from = |title: &str| words(&alert(title)).0;
        assert_eq!(from("Zoë"), "Messages: Zoë");
        assert_eq!(from("Messages"), "Messages");
        assert_eq!(from(""), "Messages");
        assert_eq!(words(&alert("Zoë")).1, "See you at six?");
    }

    #[test]
    fn the_low_battery_is_said_once_each_time_it_gets_low() {
        let mut low = LowBattery::default();
        let mut hears = |percent, is_charging| low.hears(Some((percent, is_charging)));
        assert!(!hears(82, false));
        assert!(!hears(16, false));
        // It falls to 15%.
        assert!(hears(15, false));
        // And goes on falling, every minute that the phone says so.
        for percent in [15, 14, 9, 1] {
            assert!(!hears(percent, false), "{percent}");
        }
        // On the charger and off again, without ever getting above: nothing new.
        assert!(!hears(12, true));
        assert!(!hears(13, false));
        // Charged past it, and then it falls again.
        assert!(!hears(40, true));
        assert!(!hears(16, false));
        assert!(hears(14, false));

        // On the charger it's never low, however empty. Off it, it is.
        let mut low = LowBattery::default();
        assert!(!low.hears(Some((3, true))));
        assert!(low.hears(Some((3, false))));
        // A phone that doesn't say changes nothing.
        assert!(!low.hears(None));
        assert!(!low.hears(Some((2, false))));
    }

    #[test]
    fn low_is_fifteen_or_less_and_not_charging() {
        assert!(is_low((15, false)) && is_low((0, false)));
        assert!(!is_low((16, false)));
        assert!(!is_low((15, true)) && !is_low((100, true)));
        assert_eq!(
            low_battery_words("Zoë’s phone", 15),
            ("Zoë’s phone is at 15%".into(), "It isn’t charging.".into())
        );
    }
}
