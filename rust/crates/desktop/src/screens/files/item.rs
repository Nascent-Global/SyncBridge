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
use crate::screens::short;
use crate::theme::Theme;
use crate::ui::{artwork, button, focus_of, icon, on, row_button};

/// How much room there is at least for what's said about a saved file: "Downloads/SyncBridge".
const WORDS: f32 = 124.;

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
            items.push(self.item(theme, file, listed, &focus, cx));
        }
        (items, focused)
    }

    fn item(
        &self,
        theme: &Theme,
        transfer: &Transfer,
        listed: Listed,
        focus: &FocusHandle,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let id = transfer.id;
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
                    .children(self.actions(theme, transfer, text, base, cx)),
            );
        // The list keeps an eye on what's in here, for the keyboard.
        let row = div().flex_none().track_focus(focus).child(row);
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

    /// `behind` is the colour of the row.
    fn actions(
        &self,
        theme: &Theme,
        transfer: &Transfer,
        color: Hsla,
        behind: Hsla,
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
            .on_click(cx.listener(move |this, _, _, cx| this.remove(id, cx)))
            .into_any_element();
        match transfer.status {
            Status::Finished { .. } if saved_at(transfer).is_some() => {
                let path = saved_at(transfer).map(Path::to_path_buf);
                let behind = theme.pane.blend(behind);
                let show = on(behind, theme, button(theme, "Show"))
                    .id(("show", id))
                    .aria_label(format!("Show {name}"))
                    .px(px(10.))
                    .ml_auto()
                    .on_click(move |_, _, cx| show_file(path.as_deref(), cx));
                vec![show.into_any_element()]
            }
            Status::Finished { .. } => vec![icon("check", color).size(px(16.)).into_any_element()],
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
