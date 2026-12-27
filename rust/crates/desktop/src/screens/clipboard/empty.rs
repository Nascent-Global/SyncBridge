//! What Clipboard shows before anything has been copied: a note that follows the pointer
//! between the computer and the phone, and lands on whichever is nearer. While nothing is synced,
//! it says why.

use std::cell::Cell;
use std::f32::consts::PI;
use std::rc::Rc;

use gpui::{
    AnimationExt, Bounds, Context, MouseMoveEvent, Pixels, SpringAnimation, SpringConfig, Window,
    canvas, div, prelude::*, px,
};

use crate::theme::{self, Theme, role};
use crate::ui::{Type, artwork, laptop_drawing, phone_drawing, two_devices};

const STAGE: (f32, f32) = (460., 230.);
const LAPTOP: f32 = 210.;
const PHONE: f32 = 86.;
const NOTE: f32 = 64.;

/// Where the note lands, from the middle of the stage.
const ON_LAPTOP: (f32, f32) = (-110., 0.);
const ON_PHONE: (f32, f32) = (150., 0.);
/// How high it flies in between.
const ARC: f32 = 74.;

/// What the note shows. It changes every time it lands. A picture can be sent too, and has no
/// drawing here yet: none was approved.
const KINDS: [&str; 2] = ["text-aa", "link"];

/// What it means that the phone is away. The list says it too.
pub const AWAY: &str = "What you copy now isn’t sent. Nothing is kept for later.";

/// How things are, with the phone's name where it's needed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Says {
    Ready(String),
    Away(String),
    /// Syncing is switched off.
    Off,
}

#[derive(Clone, Copy, PartialEq)]
enum Place {
    Laptop,
    Between,
    Phone,
}

pub struct Empty {
    says: Says,
    first_name: Option<String>,
    /// Where the note is heading: 0 is the laptop, 1 is the phone.
    target: f32,
    kind: usize,
    /// Where this screen was last drawn, to know which side the pointer is on.
    bounds: Rc<Cell<Bounds<Pixels>>>,
}

impl Empty {
    pub fn new(first_name: Option<&str>) -> Self {
        Self {
            says: Says::Off,
            first_name: first_name.map(str::to_string),
            target: 0.5,
            kind: 0,
            bounds: Rc::default(),
        }
    }

    pub fn say(&mut self, says: Says, cx: &mut Context<Self>) {
        self.says = says;
        cx.notify();
    }

    /// The headline, and the line under it.
    fn words(&self) -> (String, String) {
        self.words_at(self.place())
    }

    /// The same where there's no note to move: in the panel under the icon.
    pub fn words_at_rest(&self) -> (String, String) {
        self.words_at(Place::Between)
    }

    fn words_at(&self, place: Place) -> (String, String) {
        match &self.says {
            Says::Ready(phone) => {
                let title = match &self.first_name {
                    Some(name) => format!("Hi {name}, copy here, paste there"),
                    None => "Copy here, paste there".into(),
                };
                let caption = match place {
                    Place::Laptop => "Copy it on your computer".into(),
                    // Android lets an app see what's copied only while it's on the screen.
                    Place::Between => {
                        format!(
                            "Text, links and pictures. {phone} sends while SyncBridge is open on it"
                        )
                    }
                    Place::Phone => "Paste it on your phone".into(),
                };
                (title, caption)
            }
            Says::Away(phone) => (format!("{phone} is away"), AWAY.into()),
            Says::Off => (
                "Sync is off".into(),
                "What you copy stays here. The switch is at the top.".into(),
            ),
        }
    }

    fn place(&self) -> Place {
        match self.target {
            target if target <= 0.15 => Place::Laptop,
            target if target >= 0.85 => Place::Phone,
            _ => Place::Between,
        }
    }

    /// While nothing is synced the note stays on the computer.
    fn stays(&self) -> bool {
        !matches!(self.says, Says::Ready(_))
    }

    fn follow(&mut self, event: &MouseMoveEvent, _: &mut Window, cx: &mut Context<Self>) {
        if self.stays() {
            return;
        }
        let from_middle = (event.position.x - self.bounds.get().center().x) / px(1.);
        let (laptop, phone) = (ON_LAPTOP.0, ON_PHONE.0);
        let before = self.place();
        self.target = ((from_middle - laptop) / (phone - laptop)).clamp(0., 1.);

        let now = self.place();
        if now != before && now != Place::Between {
            self.kind = (self.kind + 1) % KINDS.len();
        }
        cx.notify();
    }

    /// Under "Reduce motion" (`is_still`) it stays in the middle, and the devices light up.
    fn note(&self, theme: &Theme, is_still: bool) -> impl IntoElement + use<> {
        let target = if self.stays() {
            0.
        } else if is_still {
            0.5
        } else {
            self.target
        };

        div()
            .absolute()
            .size(px(NOTE))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(15.))
            .bg(theme.pane)
            .border_1()
            .border_color(theme.accent)
            .shadow_md()
            .child(artwork(KINDS[self.kind], 34., theme.accent))
            .with_spring(
                "note",
                SpringAnimation::new(SpringConfig::new(140., 17., 1.)).to(target),
                |note, along| {
                    let x = ON_LAPTOP.0 + (ON_PHONE.0 - ON_LAPTOP.0) * along;
                    let y = ON_LAPTOP.1 + (ON_PHONE.1 - ON_LAPTOP.1) * along
                        - (along.clamp(0., 1.) * PI).sin() * ARC;
                    note.left(px((STAGE.0 - NOTE) / 2. + x))
                        .top(px((STAGE.1 - NOTE) / 2. + y))
                },
            )
    }

    fn stage(&self, theme: &Theme, is_still: bool) -> impl IntoElement + use<> {
        // They light up when the note comes near, and it doesn't while nothing is synced.
        let place = (!self.stays()).then_some(self.place());
        let is_away = matches!(self.says, Says::Away(_));

        div()
            .relative()
            .flex_none()
            .w(px(STAGE.0))
            .h(px(STAGE.1))
            .child(
                laptop_drawing(theme, LAPTOP, place == Some(Place::Laptop))
                    .absolute()
                    .left(px((STAGE.0 - LAPTOP) / 2. + ON_LAPTOP.0))
                    .top(px(58.)),
            )
            .child(
                phone_drawing(theme, PHONE, place == Some(Place::Phone))
                    .when(is_away, |phone| phone.opacity(0.4))
                    .absolute()
                    .left(px((STAGE.0 - PHONE) / 2. + ON_PHONE.0))
                    .top(px((STAGE.1 - PHONE * 2.08) / 2.)),
            )
            .child(self.note(theme, is_still))
    }
}

impl Render for Empty {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = theme::of(window);
        if let Some(roles) = theme.material {
            // In Material the two devices stand flat on their ground with a note between
            // them, and nothing follows the pointer. They're lit while what's copied is sent.
            let (title, caption) = self.words_at_rest();
            let note = div()
                .flex_none()
                .w(px(34.))
                .h(px(26.))
                .rounded(px(8.))
                .bg(role(roles.tertiary_container));
            return div()
                .size_full()
                .px(px(24.))
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .text_center()
                .child(two_devices(theme, note, false, !self.stays()))
                .child(Type::HeadlineSmall.of(title).mt(px(16.)))
                .child(
                    Type::BodyMedium
                        .of(caption)
                        .mt(px(8.))
                        .max_w(px(440.))
                        .text_color(theme.muted),
                )
                .into_any_element();
        }
        let (title, caption) = self.words();
        let bounds = self.bounds.clone();

        div()
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .on_mouse_move(cx.listener(Self::follow))
            .child(
                canvas(move |area, _, _| bounds.set(area), |_, _, _, _| {})
                    .absolute()
                    .size_full(),
            )
            .child(self.stage(theme, cx.reduce_motion()))
            .child(div().mt(px(20.)).text_size(px(20.)).child(title))
            .child(div().mt(px(4.)).text_color(theme.muted).child(caption))
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn promises_only_what_works() {
        let mut empty = Empty::new(Some("Maya"));
        empty.says = Says::Ready("Zoë’s phone".into());
        assert_eq!(
            empty.words(),
            (
                "Hi Maya, copy here, paste there".into(),
                "Text, links and pictures. Zoë’s phone sends while SyncBridge is open on it".into()
            )
        );

        // Wherever the note is, that isn't what matters now.
        for target in [0., 0.5, 1.] {
            empty.target = target;
            empty.says = Says::Off;
            assert_eq!(empty.words().0, "Sync is off");
            empty.says = Says::Away("Zoë’s phone".into());
            assert_eq!(empty.words(), ("Zoë’s phone is away".into(), AWAY.into()));
        }
    }
}
