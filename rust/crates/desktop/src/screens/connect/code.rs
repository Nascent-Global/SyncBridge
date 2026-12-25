//! The QR code in the middle of the signal.

use std::time::Duration;

use gpui::{
    Animation, AnimationExt, ClipboardItem, Context, SharedString, ease_out_quint, prelude::*,
};
use syncbridge_core::net::{Code, Session, local_address};

use super::{ConnectScreen, drop_later, list, me};
use crate::ui::Qr;

pub(super) const QR: f32 = 192.;

/// A code on the screen, waiting to be scanned.
pub(super) struct Showing {
    pub session: Session,
    /// It takes a moment to make.
    pub code: Option<Code>,
}

/// What was last on the card. It stays there while the card moves away.
pub(super) struct Drawing {
    link: SharedString,
    qr: Qr,
    pub copied: bool,
}

impl ConnectScreen {
    /// Also replaces an old code with a new one.
    pub(super) fn show_code(&mut self, cx: &mut Context<Self>) {
        self.hide_code(cx);
        let session = local_address().and_then(|address| {
            // Any free port will do, because the code says which one it is.
            Session::show_code(me()?, ([0, 0, 0, 0], 0).into(), address, list()?)
        });
        self.has_network = session.is_ok();
        if let Ok(session) = session {
            self.showing = Some(Showing {
                session,
                code: None,
            });
        } else {
            self.drawing = None;
        }
        cx.notify();
    }

    pub(super) fn hide_code(&mut self, cx: &mut Context<Self>) {
        if let Some(showing) = self.showing.take() {
            drop_later(showing, cx);
        }
    }

    pub(super) fn draw_code(&mut self, code: Code) {
        let link = code.to_string();
        self.drawing = Qr::new(&link).map(|qr| Drawing {
            link: link.into(),
            qr,
            copied: false,
        });
        if let Some(showing) = &mut self.showing {
            showing.code = Some(code);
        }
    }

    /// Makes a new code if this computer moved to another network, or got one at last.
    pub(super) fn check_address(&mut self, cx: &mut Context<Self>) {
        let is_right = match self.showing.as_ref().map(|showing| &showing.code) {
            Some(Some(code)) => local_address().is_ok_and(|here| here == code.address.ip()),
            // Still being made.
            Some(None) => true,
            None => local_address().is_err(),
        };
        if !is_right {
            self.show_code(cx);
        }
    }

    pub(super) fn copy_link(&mut self, cx: &mut Context<Self>) {
        if let Some(drawing) = &mut self.drawing {
            cx.write_to_clipboard(ClipboardItem::new_string(drawing.link.to_string()));
            drawing.copied = true;
            cx.notify();
        }
    }

    /// The code itself, without the card behind it. A new one fades in.
    pub fn qr(&self) -> Option<impl IntoElement + use<>> {
        let drawing = self.drawing.as_ref()?;
        let fade = Animation::new(Duration::from_millis(500)).with_easing(ease_out_quint());
        let qr = drawing.qr.draw(QR);
        Some(
            qr.with_animation(drawing.link.clone(), fade, |qr, progress| {
                qr.opacity(progress)
            }),
        )
    }
}
