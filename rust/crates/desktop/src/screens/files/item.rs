//! One file in a list. The whole thing fills up while the file moves.

use std::path::Path;
use std::time::{Duration, SystemTime};

use gpui::{
    AnimationExt, AnyElement, App, Context, FocusHandle, Hsla, SpringAnimation, SpringConfig,
    Window, div, ease_out_quint, prelude::*, px, relative,
};
use syncbridge_core::{Direction, Status, Transfer, format};

use super::FilesScreen;
use super::send::waiting_text;
use crate::material::Roles;
use crate::screens::short;
use crate::theme::{Theme, role};
use crate::ui::{
    Shape, Type, artwork, button, focus_of, icon, on, row_button, shaped, text_button, wavy_line,
    with_tip,
};

/// How much room there is at least for what's said about a saved file: "Downloads/SyncBridge".
const WORDS: f32 = 124.;
/// How high everything to press is in a row of Material's panel under the icon.
const COMPACT: f32 = 32.;

/// Which files a list has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Listed {
    /// One side of the Files screen.
    Side(Direction),
    /// Both ways in one list, the newest first: in the panel under the icon.
    Both,
}

/// Whether a row has the colours of the violet half. Only what goes to the phone, on its own
/// side of the Files screen. In one list for both ways, every row is on the same ground.
fn is_on_violet(listed: Listed, direction: Direction) -> bool {
    listed == Listed::Side(Direction::ToPhone) && direction == Direction::ToPhone
}

impl FilesScreen {
    /// The files of a list, without the one that's `asked` about, and which of them the keyboard
    /// is in.
    pub(super) fn items(
        &self,
        theme: &Theme,
        listed: Listed,
        asked: Option<u64>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> (Vec<AnyElement>, Option<usize>) {
        let mut focused = None;
        let mut items = Vec::new();
        let is_listed = |file: &&Transfer| match listed {
            Listed::Side(direction) => file.direction == direction,
            Listed::Both => true,
        };
        let files = self.transfers.iter().filter(is_listed);
        for file in files.filter(|file| Some(file.id) != asked) {
            let focus = focus_of(("in file", file.id), window, cx);
            if focus.contains_focused(window, cx) {
                focused = Some(items.len());
            }
            items.push(self.item(theme, file, listed, &focus, window, cx));
        }
        (items, focused)
    }

    fn item(
        &self,
        theme: &Theme,
        transfer: &Transfer,
        listed: Listed,
        focus: &FocusHandle,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let id = transfer.id;
        if let Some(roles) = theme.material {
            let row = self.material_item(theme, roles, transfer, listed, window, cx);
            return self.arriving_row(id, div().flex_none().track_focus(focus).child(row));
        }
        // Each side has its own colours.
        let (text, detail_text, base, full) = if is_on_violet(listed, transfer.direction) {
            (
                theme.on_accent,
                theme.on_accent,
                theme.sent,
                theme.sent_done,
            )
        } else {
            (theme.text, theme.muted, theme.row_hover, theme.row_done)
        };
        let progress = match transfer.status {
            // Back to calm once it's done.
            Status::Finished { .. } => 0.,
            _ => transfer.progress(),
        };
        let row = div()
            .id(("file", id))
            .relative()
            .flex_none()
            .rounded(px(12.))
            .overflow_hidden()
            .bg(base)
            .text_color(text)
            .child(
                div()
                    .absolute()
                    .left_0()
                    .top_0()
                    .h_full()
                    .rounded(px(12.))
                    .bg(full)
                    .with_spring(
                        ("fill", id),
                        SpringAnimation::new(SpringConfig::new(120., 22., 1.)).to(progress),
                        |fill, progress| fill.w(relative(progress.clamp(0., 1.))),
                    ),
            )
            .child(
                // It's as tall as its words need: why something failed says what to do too.
                div()
                    .relative()
                    .w_full()
                    .min_h(px(54.))
                    .px(px(12.))
                    .py(px(9.))
                    .flex()
                    // In a narrow window "Show" goes under the words, or they'd have no room.
                    .when(saved_at(transfer).is_some(), |row| row.flex_wrap())
                    .items_center()
                    .gap(px(10.))
                    .child(artwork(file_art(transfer), 26., text))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(if saved_at(transfer).is_some() {
                                WORDS
                            } else {
                                0.
                            }))
                            .line_height(px(18.))
                            .child(div().truncate().child(transfer.name.clone()))
                            .child(
                                div()
                                    .line_clamp(3)
                                    .text_size(px(12.))
                                    .text_color(detail_text)
                                    .child(detail(transfer)),
                            ),
                    )
                    .children(self.actions(theme, transfer, text, base, false, cx)),
            );
        // The list keeps an eye on what's in here, for the keyboard.
        self.arriving_row(id, div().flex_none().track_focus(focus).child(row))
    }

    /// A row that's new since the screen was opened comes up into its place.
    fn arriving_row(&self, id: u64, row: gpui::Div) -> AnyElement {
        if id < self.first_new {
            return row.into_any_element();
        }
        row.relative()
            .with_animation(
                ("arrive", id),
                gpui::Animation::new(Duration::from_millis(250)).with_easing(ease_out_quint()),
                |item, progress| item.top(px(18. * (1. - progress))).opacity(progress),
            )
            .into_any_element()
    }

    /// One file in Material: its kind in a soft square, its name, what became of it, the wavy
    /// line while it moves, and what can be done with it. It doesn't fill up as a whole: the
    /// line says how far it is.
    fn material_item(
        &self,
        theme: &Theme,
        roles: &Roles,
        transfer: &Transfer,
        listed: Listed,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let (ink, soft, square, drawn, track, behind) = if is_on_violet(listed, transfer.direction)
        {
            let ink = role(roles.on_primary_container);
            (ink, ink, theme.pane, ink, theme.pane, theme.from_here)
        } else {
            let drawn = role(roles.on_secondary_container);
            (
                theme.text,
                theme.muted,
                theme.control,
                drawn,
                theme.grey,
                theme.frame,
            )
        };
        // In the panel under the icon the row is compact, as round 17 has it: 44 high, the
        // kind in a shape of 32, 8 to the words, and each of the two lines on one line.
        let is_compact = listed == Listed::Both;
        let (across, drawing, name, about, tall, gap) = if is_compact {
            (32., 18., Type::BodyMedium, Type::LabelMedium, 44., 8.)
        } else {
            (40., 22., Type::BodyLarge, Type::BodyMedium, 56., 12.)
        };
        let moving = matches!(transfer.status, Status::Active { .. }).then(|| {
            div()
                .mt(px(if is_compact { 2. } else { 6. }))
                .child(wavy_line(theme.accent, track, transfer.progress(), window))
        });
        let has_failed = matches!(transfer.status, Status::Failed { .. });
        let says = detail(transfer);
        let about = about
            .on(div())
            .id(("about", transfer.id))
            // What's said about a file is never heavier than its name.
            .font_weight(gpui::FontWeight::NORMAL)
            .text_color(soft);
        let about = if is_compact {
            // One line. Why a file failed says what to do next, so all of it is in the
            // tooltip, and a screen reader reads all of it anyway.
            let about = about
                .truncate()
                .when(has_failed, |about| about.text_color(theme.danger));
            if has_failed {
                with_tip(theme, about, says.clone())
            } else {
                about
            }
        } else {
            about.line_clamp(3).text_ellipsis()
        };
        // In a card too narrow for both, "Show" goes under the words, or they'd have no room.
        // The words keep less beside it than in Classic: as much as they have in the two even
        // cards of a window at its smallest size, so only a narrower card has "Show" under
        // them.
        const BESIDE_SHOW: f32 = 60.;
        let has_show = saved_at(transfer).is_some();
        div()
            .id(("file", transfer.id))
            .min_h(px(tall))
            .flex()
            .when(has_show, |row| row.flex_wrap())
            .items_center()
            .gap(px(gap))
            .child(shaped(Shape::Cookie4, across, square).child(artwork(
                file_art(transfer),
                drawing,
                drawn,
            )))
            .child(
                div()
                    .flex_1()
                    .min_w(px(if has_show { BESIDE_SHOW } else { 0. }))
                    .child(name.of(transfer.name.clone()).truncate().text_color(ink))
                    .child(about.child(says))
                    .children(moving),
            )
            .children(self.actions(theme, transfer, ink, behind, is_compact, cx))
    }

    /// `behind` is the colour of the row. `is_compact` is for Material's panel under the icon,
    /// where everything to press is 32 high and "Try again" has its words.
    fn actions(
        &self,
        theme: &Theme,
        transfer: &Transfer,
        color: Hsla,
        behind: Hsla,
        is_compact: bool,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let id = transfer.id;
        let name = &transfer.name;
        let does = if transfer.is_over() {
            format!("Take {name} off the list")
        } else {
            format!("Stop {name}")
        };
        let remove = row_button(("remove", id), "close", does, color)
            .when(is_compact, |remove| remove.size(px(COMPACT)))
            .on_click(cx.listener(move |this, _, _, cx| this.remove(id, cx)))
            .into_any_element();
        match transfer.status {
            Status::Finished { .. } if saved_at(transfer).is_some() => {
                let path = saved_at(transfer).map(Path::to_path_buf);
                let behind = theme.pane.blend(behind);
                // In Material "Show" is words only: the quietest thing in the row.
                let show = if theme.is_material() {
                    on(behind, theme, text_button(theme, "Show"))
                } else {
                    on(behind, theme, button(theme, "Show"))
                };
                let show = show
                    .id(("show", id))
                    .aria_label(format!("Show {name}"))
                    .px(px(10.))
                    .when(is_compact, |show| show.h(px(COMPACT)).px(px(8.)))
                    .ml_auto()
                    .on_click(move |_, _, cx| show_file(path.as_deref(), cx));
                vec![show.into_any_element()]
            }
            // In Material the tick is in the live colour, with room around it like a button.
            Status::Finished { .. } if theme.is_material() => vec![
                div()
                    .flex_none()
                    .size(px(if is_compact { COMPACT } else { 40. }))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(icon("check", theme.accent))
                    .into_any_element(),
            ],
            Status::Finished { .. } => vec![icon("check", color).size(px(16.)).into_any_element()],
            // In the compact panel "Try again" has its words, and "Clear" takes the row away.
            Status::Failed { .. } if transfer.direction == Direction::ToPhone && is_compact => {
                let again = on(behind, theme, text_button(theme, "Try again"))
                    .id(("retry", id))
                    .aria_label(format!("Try {name} again"))
                    .h(px(COMPACT))
                    .px(px(8.))
                    .on_click(cx.listener(move |this, _, _, cx| this.retry(id, cx)));
                vec![again.into_any_element()]
            }
            Status::Failed { .. } if transfer.direction == Direction::ToPhone => {
                let again = format!("Try {name} again");
                let retry = row_button(("retry", id), "retry", again, color)
                    .on_click(cx.listener(move |this, _, _, cx| this.retry(id, cx)));
                vec![retry.into_any_element(), remove]
            }
            _ => vec![remove],
        }
    }
}

/// Where a file from the phone is on this computer.
fn saved_at(transfer: &Transfer) -> Option<&Path> {
    let is_saved = transfer.is_finished() && transfer.direction == Direction::FromPhone;
    transfer.path.as_deref().filter(|_| is_saved)
}

/// "Saved in Downloads/SyncBridge", in the list and in the bubble.
pub fn saved_in(transfer: &Transfer) -> String {
    let folder = transfer.path.as_ref().and_then(|path| path.parent());
    match folder {
        Some(folder) => format!("Saved in {}", short(folder)),
        None => "Saved".into(),
    }
}

/// Shows a saved file in its folder. If it was moved or deleted since, the folder still opens, so
/// the button never does nothing.
pub fn show_file(path: Option<&Path>, cx: &App) {
    if let Some(place) = path.and_then(|path| still_there(path, Path::exists)) {
        cx.reveal_path(place);
    }
}

/// The file, or the nearest folder around it that's there.
fn still_there(path: &Path, exists: impl Fn(&Path) -> bool) -> Option<&Path> {
    path.ancestors().find(|place| exists(place))
}

fn detail(transfer: &Transfer) -> String {
    match &transfer.status {
        Status::Active {
            bytes_done,
            seconds_left,
        } => {
            let all = format::size(transfer.size);
            let done = format!("{} of {all}", format::size(*bytes_done));
            match seconds_left {
                Some(seconds) => format!("{}, {done}", format::time_left(*seconds)),
                None => done,
            }
        }
        Status::Finished { .. } if transfer.direction == Direction::FromPhone => saved_in(transfer),
        Status::Finished { at } => {
            let when = format::ago(*at, SystemTime::now()).to_lowercase();
            format!("It arrived, {}, {when}", how_much(transfer))
        }
        Status::Failed { reason } => reason.clone(),
        _ => waiting_text(transfer).unwrap_or_default().into(),
    }
}

/// Its size, and for a folder also how many files are in it: "12 files, 80 MB".
pub fn how_much(transfer: &Transfer) -> String {
    let size = format::size(transfer.size);
    match transfer.files {
        Some(1) => format!("1 file, {size}"),
        Some(files) => format!("{files} files, {size}"),
        None => size,
    }
}

/// The drawing that fits a folder, or a file's name.
pub fn file_art(transfer: &Transfer) -> &'static str {
    if transfer.files.is_some() {
        return "folder";
    }
    let name = &transfer.name;
    let extension = name.rsplit_once('.').map(|(_, extension)| extension);
    match extension.map(str::to_lowercase).as_deref() {
        Some("jpg" | "jpeg" | "png" | "gif" | "webp" | "heic" | "svg") => "image",
        Some("mov" | "mp4" | "mkv" | "webm" | "avi") => "film-strip",
        Some("mp3" | "m4a" | "wav" | "flac" | "ogg" | "opus") => "music-notes",
        Some("zip" | "rar" | "7z" | "tar" | "gz" | "xz") => "file-zip",
        _ => "file-text",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(direction: Direction, status: Status) -> Transfer {
        Transfer {
            id: 0,
            name: "Beach.jpg".into(),
            size: 3_800_000,
            files: None,
            direction,
            status,
            path: Some("/Users/zoe/Downloads/SyncBridge/Beach.jpg".into()),
        }
    }

    #[test]
    fn only_the_violet_half_has_white_rows() {
        use Direction::{FromPhone, ToPhone};
        assert!(is_on_violet(Listed::Side(ToPhone), ToPhone));
        assert!(!is_on_violet(Listed::Side(FromPhone), FromPhone));
        // In the panel both ways are in one list, on the panel's own ground.
        assert!(!is_on_violet(Listed::Both, ToPhone));
        assert!(!is_on_violet(Listed::Both, FromPhone));
    }

    #[test]
    fn a_row_says_what_became_of_the_file() {
        let done = Status::Finished {
            at: SystemTime::now(),
        };
        let sent = file(Direction::ToPhone, done.clone());
        assert_eq!(detail(&sent), "It arrived, 3.8 MB, just now");
        // What was sent is where it always was, so there's nothing to show.
        assert_eq!(saved_at(&sent), None);

        let saved = file(Direction::FromPhone, done);
        assert_eq!(detail(&saved), "Saved in Downloads/SyncBridge");
        assert_eq!(saved_at(&saved), saved.path.as_deref());

        let arriving = Status::Active {
            bytes_done: 0,
            seconds_left: None,
        };
        assert_eq!(saved_at(&file(Direction::FromPhone, arriving)), None);
        let next = file(Direction::ToPhone, Status::Waiting);
        assert_eq!(detail(&next), "Up next");
    }

    #[test]
    fn show_leads_somewhere_even_after_the_file_was_moved() {
        let file = Path::new("/zoe/Downloads/SyncBridge/Beach.jpg");
        let there = |gone: &[&str]| {
            still_there(file, |place| {
                !gone.iter().any(|one| place == Path::new(one))
            })
        };
        assert_eq!(there(&[]), Some(file));
        let gone = ["/zoe/Downloads/SyncBridge/Beach.jpg"];
        assert_eq!(there(&gone), file.parent());
        let gone = [gone[0], "/zoe/Downloads/SyncBridge"];
        assert_eq!(there(&gone), Some(Path::new("/zoe/Downloads")));
    }
}
