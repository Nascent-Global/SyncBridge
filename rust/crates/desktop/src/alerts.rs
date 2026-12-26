//! Notifications from the phone, shown the way this computer shows its own: in the notification
//! centre on a Mac, and through the desktop's notification service on Linux. GPUI does both.
//!
//! The system asks once whether SyncBridge may show notifications. Outside an app bundle, as with
//! `cargo run` on a Mac, nothing is shown.

use gpui::{App, SystemNotification};
use syncbridge_core::net::Alert;

/// Shows it, in place of an earlier one about the same thing: a chat that got another message
/// stays one notification.
pub fn show(alert: &Alert, cx: &App) {
    let (title, body) = words(alert);
    cx.show_system_notification(SystemNotification {
        tag: tag(&alert.key).into(),
        title: title.into(),
        body: body.into(),
        actions: Vec::new(),
    });
}

/// What the system calls the notification about the remote. The phone's own all start with
/// "phone".
const REMOTE: &str = "remote";

/// Says that the phone controls this computer, and how to stop it, for someone who has another app
/// in front.
pub fn remote_started(who: String, how_to_stop: &'static str, cx: &App) {
    cx.show_system_notification(SystemNotification {
        tag: REMOTE.into(),
        title: who.into(),
        body: how_to_stop.into(),
        actions: Vec::new(),
    });
}

pub fn remote_is_over(cx: &App) {
    cx.dismiss_system_notification(REMOTE).detach();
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
