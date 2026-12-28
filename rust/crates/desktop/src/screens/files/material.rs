//! The Files screen in Material: two cards side by side where Classic has the slanted edge.
//! Send is on the live colour's container, with the frame to drop files in. Receive is plain,
//! with the slot that files come out of. Whichever side something happens on grows, as in
//! Classic, and everything either side says and does is what it says and does there.

use gpui::{
    Context, Div, Hsla, Stateful, Svg, Transformation, Window, div, point, prelude::*, px, radians,
    svg,
};
use syncbridge_core::{Direction, Transfer};

use super::item::{Listed, file_art, how_much};
use super::receive::CANNOT_RECEIVE;
use super::send::FROM_FINDER;
use super::{FilesScreen, Question, Whereabouts, may_it_control, may_it_open, readable};
use crate::material::Roles;
use crate::screens::problem::{self, During};
use crate::theme::{self, DROP_EDGE, Theme, role};
use crate::ui::{
    Shape, Type, artwork, button, icon, link, on, primary_button, room, shaped, window_drag_area,
};

/// The room around the two cards, and between them.
const AROUND: f32 = 24.;
const BETWEEN: f32 = 12.;
/// A card's corners, and the room inside it.
const CARD: (f32, f32) = (28., 20.);

/// How wide each card is, in a pane this wide, when Send has this share of it.
fn widths(pane: f32, share: f32) -> (f32, f32) {
    let both = (pane - 2. * AROUND - BETWEEN).max(0.);
    let send = both * share.clamp(0., 1.);
    (send, both - send)
}

/// How many papers the frame shows: three where there's room for them side by side, one where
/// there isn't, and none in a card too narrow even for that. Whatever shows is whole.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Papers {
    Three,
    One,
    None,
}

/// `card` is how wide Send's card is. The papers are inside its frame, which is inside it.
fn papers_for(card: f32) -> Papers {
    let room = card - 2. * CARD.1 - 2. * 12. - 2. * 2.;
    if room >= THREE_PAPERS.0 {
        Papers::Three
    } else if room >= ONE_PAPER.0 {
        Papers::One
    } else {
        Papers::None
    }
}

/// How much room three papers take, and one.
const THREE_PAPERS: (f32, f32) = (140., 78.);
const ONE_PAPER: (f32, f32) = (56., 70.);

/// How much of the paper shows under the slot: a little while it waits, and most of it when
/// the phone offers something. `peek` goes from 0 to 1.
fn paper_shows(peek: f32) -> f32 {
    20. + 60. * peek.clamp(0., 1.)
}

impl FilesScreen {
    pub(super) fn in_material(
        &mut self,
        theme: &'static Theme,
        roles: &'static Roles,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let is_dragging = cx.has_active_drag();
        let wanted = self.wanted_share(is_dragging, cx.reduce_motion());
        let share = self.share.pull(wanted, window, cx);
        // This screen fills the pane, which ends 8 from the edges of the window.
        let pane = room(window).width / px(1.) - theme::EXPANDED - 8.;
        let (send, receive) = widths(pane, share);
        div()
            .size_full()
            .p(px(AROUND))
            .flex()
            .gap(px(BETWEEN))
            .child(
                self.send_card(theme, roles, send, is_dragging, window, cx)
                    .w(px(send)),
            )
            .child(self.receive_card(theme, roles, window, cx).w(px(receive)))
    }

    /// What a card is called, with its arrow, and "Clear" while there's something to clear.
    fn card_title(
        &self,
        title: &'static str,
        arrow: &'static str,
        ink: Hsla,
        direction: Direction,
        cx: &mut Context<Self>,
    ) -> Div {
        let can_clear = self.all(direction).any(Transfer::is_over);
        let id = match direction {
            Direction::ToPhone => "clear-sent",
            Direction::FromPhone => "clear-received",
        };
        let clear = can_clear.then(|| {
            link(id, "Clear", ink)
                .on_click(cx.listener(move |this, _, _, cx| this.clear(direction, cx)))
        });
        window_drag_area()
            .flex_none()
            .min_h(px(28.))
            .flex()
            .items_center()
            .gap(px(8.))
            .text_color(ink)
            .child(icon(arrow, ink))
            .child(Type::TitleMedium.of(title).flex_1().truncate())
            .children(clear)
    }

    fn send_card(
        &mut self,
        theme: &'static Theme,
        roles: &'static Roles,
        width: f32,
        is_dragging: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let ink = role(roles.on_primary_container);
        let is_away = self.whereabouts() == Whereabouts::Away;
        let has_files = self.all(Direction::ToPhone).next().is_some();
        let (title, hint) = self.sending_says(is_dragging);
        let tells_of_finder = self.tells_of_finder(is_dragging);
        let listed = Listed::Side(Direction::ToPhone);
        let (items, focused) = self.items(theme, listed, None, window, cx);
        self.sent_list.keep_in_sight(focused, window);

        // In a card too narrow for three papers, the button and the frame give up some of the
        // room at their sides, so the button stays inside the frame.
        let is_narrow = papers_for(width) != Papers::Three;
        let choose = (!is_away && !is_dragging).then(|| {
            on(
                theme.from_here,
                theme,
                primary_button(theme, "Choose files"),
            )
            .when(is_narrow, |button| button.px(px(10.)))
            .on_click(cx.listener(|this, _, _, cx| this.choose(cx)))
        });
        // The dashed frame is the sign for "drop it here". It lights up when files are held
        // over it. With files in the list it's one line, so the list has the room.
        let frame = div()
            .id("drop-here")
            .rounded(px(if has_files { 16. } else { 20. }))
            .border_2()
            .border_dashed()
            .border_color(ink.opacity(if is_dragging {
                1.
            } else if is_away {
                0.25
            } else {
                DROP_EDGE
            }))
            .when(is_dragging, |frame| frame.bg(ink.opacity(0.08)))
            .when(!is_away, |frame| frame.cursor_pointer())
            .on_hover(cx.listener(|this, hovered, _, cx| {
                this.is_send_hovered = *hovered;
                cx.notify();
            }))
            .on_click(cx.listener(|this, _, _, cx| {
                if this.whereabouts() != Whereabouts::Away {
                    this.choose(cx);
                }
            }));
        let frame = if has_files {
            frame
                .flex_none()
                .mt(px(12.))
                .min_h(px(56.))
                .pl(px(16.))
                .pr(px(8.))
                .py(px(8.))
                .flex()
                // In a narrow card the button goes under the words, or they'd have no room.
                .flex_wrap()
                .items_center()
                .gap(px(12.))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(96.))
                        .child(Type::BodyLarge.of(title).truncate())
                        .children((!hint.is_empty() && hint != "or").then(|| {
                            Type::BodyMedium
                                .of(hint.clone())
                                .line_clamp(2)
                                .text_ellipsis()
                        })),
                )
                .children(choose)
        } else {
            frame
                .flex_1()
                .min_h_0()
                .mt(px(16.))
                .p(px(if is_narrow { 4. } else { 12. }))
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .text_center()
                .children(papers(papers_for(width), theme.pane, ink).map(|papers| {
                    div()
                        .mb(px(12.))
                        .when(is_away, |papers| papers.opacity(0.5))
                        .child(papers)
                }))
                .child(Type::TitleMedium.of(title).max_w_full())
                .children((!hint.is_empty()).then(|| {
                    Type::BodyMedium
                        .of(hint.clone())
                        .max_w_full()
                        .mt(px(2.))
                        .mb(px(8.))
                        .line_clamp(3)
                        .text_ellipsis()
                }))
                .children(choose)
        };
        let from_finder = tells_of_finder.then(|| {
            Type::BodyMedium
                .of(FROM_FINDER)
                .flex_none()
                .mt(px(12.))
                .text_center()
        });
        let list = has_files.then(|| {
            div()
                .id("sent")
                .track_scroll(&self.sent_list.scroll)
                .flex_1()
                .min_h_0()
                .mt(px(12.))
                .flex()
                .flex_col()
                .gap(px(4.))
                .overflow_y_scroll()
                .children(items)
        });
        card(theme.from_here)
            .text_color(ink)
            .child(self.card_title("Send to your phone", "up", ink, Direction::ToPhone, cx))
            .child(frame)
            .children(from_finder)
            .children(list)
    }

    fn receive_card(
        &mut self,
        theme: &'static Theme,
        roles: &'static Roles,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let offer = self.offer().cloned();
        let asked = offer.as_ref().map(|offer| offer.id);
        let has_files = self
            .all(Direction::FromPhone)
            .any(|transfer| Some(transfer.id) != asked);
        self.look_at_question();
        // A web address that the phone offers comes out of the slot like a file would.
        let asks_about_link = matches!(self.question(), Some(Question::Link(_)));
        let peek = if offer.is_some() || asks_about_link {
            1.
        } else if !self.arriving.is_empty() {
            0.7
        } else if self.is_receive_hovered && !cx.reduce_motion() {
            0.42
        } else {
            0.2
        };
        let peek = self.peek.pull(peek, window, cx);
        let art = offer
            .as_ref()
            .or(self.arriving())
            .map_or("file-text", |file| file_art(file));
        let art = if asks_about_link { "link" } else { art };
        let is_listening = self.link.is_some() && self.whereabouts() == Whereabouts::Here;
        let below = self.under_slot(theme, roles, offer.as_ref(), cx);
        let listed = Listed::Side(Direction::FromPhone);
        let (items, focused) = self.items(theme, listed, asked, window, cx);
        self.received_list.keep_in_sight(focused, window);

        let drawn = role(roles.on_secondary_container);
        let slot = flat_slot(theme, art, drawn, peek, is_listening);
        let top = div()
            .id("slot")
            .flex()
            .flex_col()
            .items_center()
            .on_hover(cx.listener(|this, hovered, _, cx| {
                this.is_receive_hovered = *hovered;
                cx.notify();
            }))
            .child(slot)
            .child(below);
        // With nothing listed, the slot and its words are in the middle of the card.
        let top = if has_files {
            top.flex_none().mt(px(12.))
        } else {
            top.flex_1().min_h_0().justify_center()
        };
        let list = has_files.then(|| {
            div()
                .id("received")
                .track_scroll(&self.received_list.scroll)
                .flex_1()
                .min_h_0()
                .mt(px(12.))
                .flex()
                .flex_col()
                .gap(px(4.))
                .overflow_y_scroll()
                .children(items)
        });
        let title = self.card_title(
            "From your phone",
            "down",
            theme.text,
            Direction::FromPhone,
            cx,
        );
        card(theme.frame)
            .child(title)
            .child(top)
            .children(list)
            .children(self.debug_button(theme, cx))
    }

    /// Under the slot: the phone's question as a card of its own, or what went wrong with a way
    /// to try again, or what this side is doing.
    fn under_slot(
        &self,
        theme: &'static Theme,
        roles: &'static Roles,
        offer: Option<&Transfer>,
        cx: &mut Context<Self>,
    ) -> Div {
        let asks = |words: Div| {
            div()
                .w_full()
                .mt(px(14.))
                .pt(px(12.))
                .px(px(16.))
                .pb(px(16.))
                .rounded(px(20.))
                .bg(theme.pane)
                .child(words)
        };
        let question = self.question();
        if question == Some(Question::Remote) {
            let words = Type::BodyLarge.of(may_it_control(&self.phone_name()));
            return asks(words).child(
                self.answers(theme, Question::Remote, "Allow", cx)
                    .flex_wrap(),
            );
        }
        if let Some(to @ Question::Link(_)) = question
            && let Some(address) = self.asked_address()
        {
            // The site is in the question and the whole address under it. A long one wraps,
            // and its start is never cut.
            let words = div()
                .child(Type::BodyLarge.of(may_it_open(address, &self.phone_name())))
                .child(
                    Type::BodyMedium
                        .of(readable(address))
                        .mt(px(2.))
                        .text_color(theme.muted),
                );
            return asks(words).child(self.answers(theme, to, "Open", cx).flex_wrap());
        }
        if let Some(offer) = offer {
            let is_asked = question == Some(Question::File(offer.id));
            let hint = if is_asked {
                format!("{} from {}", how_much(offer), self.phone_name())
            } else {
                // The phone's own pointer could take it.
                "You can take it once the remote is off".into()
            };
            let row = div()
                .min_h(px(56.))
                .flex()
                .items_center()
                .gap(px(12.))
                .child(shaped(Shape::Cookie4, 40., theme.control).child(artwork(
                    file_art(offer),
                    22.,
                    role(roles.on_secondary_container),
                )))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(
                            Type::BodyLarge
                                .of(offer.name.clone())
                                .line_clamp(2)
                                .text_ellipsis(),
                        )
                        .child(Type::BodyMedium.of(hint).text_color(theme.muted)),
                );
            return asks(row).when(is_asked, |asks| {
                let answers = self.answers(theme, Question::File(offer.id), "Take it", cx);
                asks.child(answers.flex_wrap())
            });
        }
        let says = div()
            .w_full()
            .mt(px(20.))
            .flex()
            .flex_col()
            .items_center()
            .text_center();
        if let Some(problem) = &self.receive_problem {
            // All of it can be read, because it says what to do.
            let again = on(theme.frame, theme, button(theme, "Try again"))
                .on_click(cx.listener(|this, _, _, cx| this.start_link(cx)));
            return says
                .child(Type::TitleMedium.of(CANNOT_RECEIVE))
                .child(Type::BodyMedium.of(problem.clone()).text_color(theme.muted))
                .child(div().mt(px(14.)).child(again));
        }
        let (title, hint) = self.receiving_says();
        let folder = link("open-folder", "Open the folder", theme.accent)
            .mt(px(8.))
            .on_click(cx.listener(|this, _, _, cx| {
                let folder = this.inbox().and_then(|folder| {
                    std::fs::create_dir_all(&folder)?;
                    Ok(folder)
                });
                match folder {
                    Ok(folder) => cx.open_with_system(&folder),
                    // Files couldn't be saved either.
                    Err(error) => {
                        let phone = this.phone_name();
                        let why = problem::words(error, During::Receiving, &phone);
                        this.receive_problem = Some(why);
                        cx.notify();
                    }
                }
            }));
        // "(name) is away" goes onto a second line in a narrow card: there's room under it,
        // and cut at the card's edge it would lose what it says.
        says.child(Type::TitleMedium.of(title).max_w_full())
            .child(Type::BodyMedium.of(hint).text_color(theme.muted))
            .child(folder)
    }
}

/// One of the two cards.
fn card(ground: Hsla) -> Div {
    div()
        .flex_none()
        .h_full()
        .min_w_0()
        .p(px(CARD.1))
        .rounded(px(CARD.0))
        .bg(ground)
        .flex()
        .flex_col()
        .overflow_hidden()
}

/// A paper with a folded corner, as the Send side has always had them.
fn sheet() -> Svg {
    svg().data(br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="-3 -3 84 102"><path d="M13 0H54L78 24V83A13 13 0 0 1 65 96H13A13 13 0 0 1 0 83V13A13 13 0 0 1 13 0Z"/></svg>"##)
}

/// The papers in the frame, as many as there's room for.
fn papers(show: Papers, paper: Hsla, ink: Hsla) -> Option<Div> {
    match show {
        Papers::Three => Some(three_papers(paper, ink)),
        Papers::One => {
            let (width, height) = ONE_PAPER;
            let one = div()
                .relative()
                .flex_none()
                .w(px(width))
                .h(px(height))
                .child(sheet().size_full().text_color(paper))
                .child(
                    artwork("image", 26., ink)
                        .absolute()
                        .left(px((width - 26.) / 2.))
                        .top(px((height - 26.) / 2.)),
                );
            Some(one)
        }
        Papers::None => None,
    }
}

/// Three papers, flat and at rest: a song, a picture and a film. `paper` is their colour and
/// `ink` the colour of what's on them.
fn three_papers(paper: Hsla, ink: Hsla) -> Div {
    let stage = THREE_PAPERS;
    let one = |art: &'static str, side: f32, (width, height): (f32, f32), drawing: f32| {
        // The outer ones lean away and sit a little lower, as if held at the bottom.
        let turn = Transformation::rotate(radians(side * 0.17))
            .with_translation(point(px(side * 36.), px(side.abs() * 5.)));
        let place = |drawn: Svg, width: f32, height: f32| {
            drawn
                .absolute()
                .left(px((stage.0 - width) / 2.))
                .top(px((stage.1 - height) / 2.))
                .w(px(width))
                .h(px(height))
                .with_transformation(turn)
        };
        [
            place(sheet(), width, height).text_color(paper),
            place(artwork(art, drawing, ink), drawing, drawing),
        ]
    };
    div()
        .relative()
        .flex_none()
        .w(px(stage.0))
        .h(px(stage.1))
        .children(one("music-notes", -1., (48., 60.), 22.))
        .children(one("film-strip", 1., (48., 60.), 22.))
        .children(one("image", 0., (56., 70.), 26.))
}

/// The slot, flat: a dark bar with its light, and a paper as far out of it as `peek` says.
/// The light is on while it's ready for files.
fn flat_slot(
    theme: &Theme,
    art: &'static str,
    drawn: Hsla,
    peek: f32,
    is_listening: bool,
) -> Stateful<Div> {
    let shows = paper_shows(peek);
    let (width, height) = (88., 106.);
    div()
        .id("flat slot")
        .relative()
        .flex_none()
        .w(px(132.))
        .h(px(shows + 14.))
        .child(
            // Cuts the paper off at the slot: its lower end is what comes out.
            div()
                .absolute()
                .left(px(22.))
                .top(px(7.))
                .w(px(width))
                .h(px(shows + 7.))
                .overflow_hidden()
                .child(
                    div()
                        .absolute()
                        .left_0()
                        .bottom_0()
                        .w(px(width))
                        .h(px(height))
                        .child(sheet().size_full().text_color(theme.paper))
                        .child(
                            artwork(art, 30., drawn)
                                .absolute()
                                .left(px((width - 30.) / 2.))
                                .bottom(px(16.)),
                        ),
                ),
        )
        .child(
            div()
                .absolute()
                .top_0()
                .left_0()
                .w_full()
                .h(px(14.))
                .pr(px(6.))
                .flex()
                .items_center()
                .justify_end()
                .rounded_full()
                .bg(theme.ink)
                .child(div().size(px(6.)).rounded_full().bg(if is_listening {
                    theme.slot_light
                } else {
                    theme.off
                })),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_two_cards_share_the_pane_and_the_busy_one_grows() {
        // Even: each has half of what's left of the pane after the room around and between.
        let (send, receive) = widths(660., 0.5);
        assert_eq!((send, receive), (300., 300.));
        // Something is on its way to the phone: Send has more, and Receive what's left.
        let (send, receive) = widths(660., 0.58);
        assert!(send > receive);
        assert!((send + receive - 600.).abs() < 0.001);
        // The smallest window: 760 wide, less the sidebar and the edge.
        let (send, receive) = widths(760. - 244. - 8., 0.5);
        assert!(send > 200. && receive > 200.);
        // A share that makes no sense is still inside the pane, and a pane that's too small
        // has no negative cards.
        assert_eq!(widths(660., 2.), (600., 0.));
        assert_eq!(widths(10., 0.5), (0., 0.));
    }

    #[test]
    fn the_frame_only_shows_papers_that_fit_whole() {
        // The window at its usual size: three.
        assert_eq!(papers_for(300.), Papers::Three);
        // Just enough for three: the card's own room, the frame's, and its edge.
        assert_eq!(papers_for(140. + 68.), Papers::Three);
        assert_eq!(papers_for(140. + 67.), Papers::One);
        // The smallest window while the phone asks, when Send has about a third of the pane.
        let (send, _) = widths(760. - 244. - 8., 0.36);
        assert_eq!(papers_for(send), Papers::One);
        // Narrower than one paper: none, and the words and the button are still there.
        assert_eq!(papers_for(56. + 67.), Papers::None);
        assert_eq!(papers_for(0.), Papers::None);
    }

    #[test]
    fn the_paper_comes_out_as_far_as_what_is_offered() {
        // Waiting: a little of it shows. Offered: most of it.
        assert_eq!(paper_shows(0.2), 32.);
        assert_eq!(paper_shows(1.), 80.);
        assert!(paper_shows(0.7) > paper_shows(0.42));
        // A spring that overshoots doesn't pull the paper out of the slot.
        assert_eq!(paper_shows(1.4), 80.);
        assert_eq!(paper_shows(-0.3), 20.);
    }
}
