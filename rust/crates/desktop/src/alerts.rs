//! Notifications from the phone, shown the way this computer shows its own: in the notification
//! centre on a Mac, through the desktop's notification service on Linux, and as what Windows
//! calls a toast. GPUI does all three.
//!
//! The system asks once whether SyncBridge may show notifications. Outside an app bundle, as with
//! `cargo run` on a Mac, nothing is shown.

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
}
