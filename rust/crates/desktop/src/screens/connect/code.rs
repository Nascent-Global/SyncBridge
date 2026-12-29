//! The QR code in the middle of the signal.

use std::time::Duration;

use gpui::{
    Animation, AnimationExt, ClipboardItem, Context, SharedString, Task, ease_out_quint, prelude::*,
};
use syncbridge_core::net::{Code, PAIRING_BY_CODE, Session, local_address};

use super::{ConnectScreen, NO_NETWORK, list, me};
use crate::ui::Qr;

pub(super) const QR: f32 = 192.;
/// How long it says that the link was copied.
const SAY_COPIED: Duration = Duration::from_secs(2);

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
    /// `Some` while it says that the link was copied.
    pub copied: Option<Task<()>>,
    /// It can't be used, because there's no network.
    is_dead: bool,
}

impl ConnectScreen {
    /// Also replaces an old code with a new one.
    pub(super) fn show_code(&mut self, cx: &mut Context<Self>) {
        self.hide_code(cx);
        let address = local_address();
        self.has_network = address.is_ok();
        let session = address.and_then(|address| {
            // The same port every time, so that a firewall can be told to let it in.
            let port = ([0, 0, 0, 0], PAIRING_BY_CODE).into();
            Session::show_code(me()?, port, address, list()?)
        });
        // If it's not the network, `be_findable` failed in the same way and said why.
        if let Ok(session) = session {
            self.showing = Some(Showing {
                session,
                code: None,
            });
            self.code_port.starts();
        } else {
            // There's nothing to scan, and an empty card would say nothing. The code stands there in
            // grey, and what's in it is that there's no network.
            self.drawing = Qr::new(NO_NETWORK).map(|qr| Drawing {
                link: NO_NETWORK.into(),
                qr,
                copied: None,
                is_dead: true,
            });
        }
        cx.notify();
    }

    pub(super) fn hide_code(&mut self, cx: &mut Context<Self>) {
        if let Some(showing) = self.showing.take() {
            self.let_go(showing.session, false, cx);
        }
    }

    pub(super) fn draw_code(&mut self, code: Code) {
        let link = code.to_string();
        self.drawing = Qr::new(&link).map(|qr| Drawing {
            link: link.into(),
            qr,
            copied: None,
            is_dead: false,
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

    /// Puts the link that's in the code on the clipboard, and says so for a moment.
    pub fn copy_link(&mut self, cx: &mut Context<Self>) {
        if let Some(drawing) = &mut self.drawing {
            cx.write_to_clipboard(ClipboardItem::new_string(drawing.link.to_string()));
            drawing.copied = Some(cx.spawn(async move |this, cx| {
                cx.background_executor().timer(SAY_COPIED).await;
                let _ = this.update(cx, |this, cx| {
                    if let Some(drawing) = &mut this.drawing {
                        drawing.copied = None;
                        cx.notify();
                    }
                });
            }));
            cx.notify();
        }
    }

    /// The code itself, without the card behind it. A new one fades in.
    pub fn qr(&self) -> Option<impl IntoElement + use<>> {
        self.code(QR)
    }

    /// The same, this big.
    pub fn code(&self, size: f32) -> Option<impl IntoElement + use<>> {
        let drawing = self.drawing.as_ref()?;
        let fade = Animation::new(Duration::from_millis(500)).with_easing(ease_out_quint());
        let qr = drawing.qr.draw(size);
        let clear = if drawing.is_dead { 0.25 } else { 1. };
        Some(
            qr.with_animation(drawing.link.clone(), fade, move |qr, progress| {
                qr.opacity(progress * clear)
            }),
        )
    }
}
