//! What Clipboard shows before anything has been copied: a note that follows the pointer
//! between the computer and the phone, and lands on whichever is nearer.

use std::cell::Cell;
use std::f32::consts::PI;
use std::rc::Rc;

use gpui::{
    AnimationExt, Bounds, Context, MouseMoveEvent, Pixels, SpringAnimation, SpringConfig, Window,
    canvas, div, prelude::*, px,
};

use crate::theme;
use crate::ui::{artwork, laptop_drawing, phone_drawing};

const STAGE: (f32, f32) = (460., 230.);
const LAPTOP: f32 = 210.;
const PHONE: f32 = 86.;
const NOTE: f32 = 64.;

/// Where the note lands, from the middle of the stage.
const ON_LAPTOP: (f32, f32) = (-110., 0.);
const ON_PHONE: (f32, f32) = (150., 0.);
/// How high it flies in between.
const ARC: f32 = 74.;

/// What the note shows. It changes every time it lands.
const KINDS: [&str; 3] = ["text-aa", "link", "image"];

#[derive(Clone, Copy, PartialEq)]
enum Place {
    Laptop,
    Between,
    Phone,
}

pub struct Empty {
    title: String,
    /// Where the note is heading: 0 is the laptop, 1 is the phone.
    target: f32,
    kind: usize,
    /// Where this screen was last drawn, to know which side the pointer is on.
    bounds: Rc<Cell<Bounds<Pixels>>>,
}

impl Empty {
    pub fn new(first_name: Option<&str>) -> Self {
        Self {
            title: match first_name {
                Some(name) => format!("Hi {name}, copy here, paste there"),
                None => "Copy here, paste there".into(),
            },
            target: 0.5,
            kind: 0,
            bounds: Rc::default(),
        }
    }

    fn place(&self) -> Place {
        match self.target {
            target if target <= 0.15 => Place::Laptop,
            target if target >= 0.85 => Place::Phone,
            _ => Place::Between,
        }
    }

    fn follow(&mut self, event: &MouseMoveEvent, _: &mut Window, cx: &mut Context<Self>) {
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

    fn note(&self) -> impl IntoElement + use<> {
        let theme = theme::light();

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
                SpringAnimation::new(SpringConfig::new(140., 17., 1.)).to(self.target),
                |note, along| {
                    let x = ON_LAPTOP.0 + (ON_PHONE.0 - ON_LAPTOP.0) * along;
                    let y = ON_LAPTOP.1 + (ON_PHONE.1 - ON_LAPTOP.1) * along
                        - (along.clamp(0., 1.) * PI).sin() * ARC;
                    note.left(px((STAGE.0 - NOTE) / 2. + x))
                        .top(px((STAGE.1 - NOTE) / 2. + y))
                },
            )
    }

    fn stage(&self) -> impl IntoElement {
        let place = self.place();

        div()
            .relative()
            .flex_none()
            .w(px(STAGE.0))
            .h(px(STAGE.1))
            .child(
                laptop_drawing(LAPTOP, place == Place::Laptop)
                    .absolute()
                    .left(px((STAGE.0 - LAPTOP) / 2. + ON_LAPTOP.0))
                    .top(px(58.)),
            )
            .child(
                phone_drawing(PHONE, place == Place::Phone)
                    .absolute()
                    .left(px((STAGE.0 - PHONE) / 2. + ON_PHONE.0))
                    .top(px((STAGE.1 - PHONE * 2.08) / 2.)),
            )
            .child(self.note())
    }
}

impl Render for Empty {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = theme::light();
        let caption = match self.place() {
            Place::Laptop => "Copy it on your computer",
            Place::Between => "Text, links and pictures, both ways",
            Place::Phone => "Paste it on your phone",
        };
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
            .child(self.stage())
            .child(
                div()
                    .mt(px(20.))
                    .text_size(px(20.))
                    .child(self.title.clone()),
            )
            .child(div().mt(px(4.)).text_color(theme.muted).child(caption))
    }
}
