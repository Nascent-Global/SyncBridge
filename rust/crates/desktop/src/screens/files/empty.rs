//! What Files shows before anything has been shared: a phone with files floating around it.
//! They drift with the pointer, and slip into the phone while files are dragged over the window.

use std::time::Duration;

use gpui::{
    Animation, AnimationExt, Context, EventEmitter, MouseMoveEvent, Window, div, ease_out_quint,
    prelude::*, px,
};

use crate::theme;
use crate::ui::{artwork, phone_drawing, primary_button};

const STAGE: (f32, f32) = (400., 230.);
const PHONE: f32 = 98.;
const CARD: f32 = 60.;

struct Card {
    art: &'static str,
    /// Shown while the pointer is on the card.
    caption: &'static str,
    /// From the middle of the phone.
    x: f32,
    y: f32,
    /// How far it drifts with the pointer. Nearer cards drift more.
    drift: f32,
}

const CARDS: [Card; 5] = [
    card("image", "Send a photo", -104., -62., 9.),
    card("music-notes", "Send a song", -146., 22., 16.),
    card("file-text", "Send a document", -88., 80., 6.),
    card("film-strip", "Send a video", 106., -48., 14.),
    card("file-zip", "Send a zip file", 124., 48., 8.),
];

const fn card(art: &'static str, caption: &'static str, x: f32, y: f32, drift: f32) -> Card {
    Card {
        art,
        caption,
        x,
        y,
        drift,
    }
}

/// The person wants to pick files.
pub struct ChooseFiles;

pub struct Empty {
    title: String,
    /// Where the pointer is in the window, from -1 to 1 each way.
    pointer: (f32, f32),
    hovered: Option<usize>,
    dragging: bool,
    /// Counts drags starting and ending, so each one starts a fresh animation.
    changes: usize,
}

impl EventEmitter<ChooseFiles> for Empty {}

impl Empty {
    pub fn new(first_name: Option<&str>) -> Self {
        Self {
            title: match first_name {
                Some(name) => format!("Hi {name}, drop something in"),
                None => "Drop something in".into(),
            },
            pointer: (0., 0.),
            hovered: None,
            dragging: false,
            changes: 0,
        }
    }

    fn follow(&mut self, event: &MouseMoveEvent, window: &mut Window, cx: &mut Context<Self>) {
        let size = window.viewport_size();
        self.pointer = (
            (event.position.x / size.width) * 2. - 1.,
            (event.position.y / size.height) * 2. - 1.,
        );
        cx.notify();
    }

    fn card(&self, index: usize, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let theme = theme::light();
        let card = &CARDS[index];
        let hovered = self.hovered == Some(index);
        let color = if hovered { theme.accent } else { theme.muted };
        let x = card.x + self.pointer.0 * card.drift;
        let y = card.y + self.pointer.1 * card.drift;
        let dragging = self.dragging;

        div()
            .id(card.art)
            .absolute()
            .size(px(CARD))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(14.))
            .bg(theme.pane)
            .border_1()
            .border_color(if hovered { theme.accent } else { theme.line })
            .shadow_md()
            .cursor_pointer()
            .child(artwork(card.art, 32., color))
            .on_hover(cx.listener(move |this, hovered, _, cx| {
                if *hovered {
                    this.hovered = Some(index);
                } else if this.hovered == Some(index) {
                    this.hovered = None;
                }
                cx.notify();
            }))
            .on_click(cx.listener(|_, _, _, cx| cx.emit(ChooseFiles)))
            .with_animation(
                (card.art, self.changes),
                Animation::new(Duration::from_millis(520)).with_easing(ease_out_quint()),
                move |card, progress| {
                    // 0 is inside the phone, 1 is floating beside it.
                    let out = if dragging { 1. - progress } else { progress };
                    card.left(px(STAGE.0 / 2. + x * out - CARD / 2.))
                        .top(px(STAGE.1 / 2. + y * out - CARD / 2.))
                        .opacity(out)
                },
            )
    }

    /// Solid, so the cards disappear behind it.
    fn phone(&self) -> impl IntoElement {
        phone_drawing(PHONE, self.dragging)
            .absolute()
            .left(px((STAGE.0 - PHONE) / 2. - self.pointer.0 * 3.))
            .top(px((STAGE.1 - PHONE * 2.08) / 2. - self.pointer.1 * 3.))
    }

    fn stage(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .relative()
            .flex_none()
            .w(px(STAGE.0))
            .h(px(STAGE.1))
            .children((0..CARDS.len()).map(|index| self.card(index, cx)))
            .child(self.phone())
    }
}

impl Render for Empty {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = theme::light();
        if self.dragging != cx.has_active_drag() {
            self.dragging = !self.dragging;
            self.changes += 1;
        }

        let title = if self.dragging {
            "Let go to add".to_owned()
        } else {
            self.title.clone()
        };
        let caption = match self.hovered {
            Some(index) if !self.dragging => CARDS[index].caption,
            _ => "It’ll wait here until your phone is connected",
        };

        div()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .on_mouse_move(cx.listener(Self::follow))
            .child(self.stage(cx))
            .child(div().mt(px(20.)).text_size(px(20.)).child(title))
            .child(div().mt(px(4.)).text_color(theme.muted).child(caption))
            .child(
                div().mt(px(18.)).child(
                    primary_button("Choose files…")
                        .on_click(cx.listener(|_, _, _, cx| cx.emit(ChooseFiles))),
                ),
            )
    }
}
