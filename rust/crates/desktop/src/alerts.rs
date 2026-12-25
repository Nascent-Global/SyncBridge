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
        tag: format!("phone {}", alert.key).into(),
        title: title.into(),
        body: body.into(),
        actions: Vec::new(),
    });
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
