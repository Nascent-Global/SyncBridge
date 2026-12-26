//! One file in a list. The whole thing fills up while the file moves.

use std::time::{Duration, SystemTime};

use gpui::{
    AnimationExt, AnyElement, Context, FocusHandle, Hsla, SpringAnimation, SpringConfig, Window,
    div, ease_out_quint, prelude::*, px, relative,
};
use syncbridge_core::{Direction, Status, Transfer, format};

use super::FilesScreen;
use super::send::waiting_text;
use crate::theme::Theme;
use crate::ui::{artwork, control, focus_of, icon, ring_inside, row_button};

impl FilesScreen {
    /// The files on one side, without the one that's `asked` about, and which of them the keyboard
    /// is in.
    pub(super) fn items(
        &self,
        theme: &Theme,
        direction: Direction,
        asked: Option<u64>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> (Vec<AnyElement>, Option<usize>) {
        let mut focused = None;
        let mut items = Vec::new();
        for file in self.all(direction).filter(|file| Some(file.id) != asked) {
            let focus = focus_of(("in file", file.id), window, cx);
            if focus.contains_focused(window, cx) {
                focused = Some(items.len());
            }
            items.push(self.item(theme, file, &focus, cx));
        }
        (items, focused)
    }

    fn item(
        &self,
        theme: &Theme,
        transfer: &Transfer,
        focus: &FocusHandle,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let id = transfer.id;
        // Each side has its own colours.
        let (text, detail_text, base, full) = match transfer.direction {
            Direction::ToPhone => (
                theme.on_accent,
                theme.on_accent,
                theme.sent,
                theme.sent_done,
            ),
            Direction::FromPhone => (theme.text, theme.muted, theme.row_hover, theme.row_done),
        };
        let progress = match transfer.status {
            // Back to calm once it's done.
            Status::Finished { .. } => 0.,
            _ => transfer.progress(),
        };
        let saved = transfer
            .path
            .clone()
            .filter(|_| transfer.is_finished() && transfer.direction == Direction::FromPhone);

        // A file that's here can be pressed, to see where it is.
        let row = match &saved {
            Some(_) => control(("file", id), format!("Show {}", transfer.name))
                .focus_visible(|row| row.shadow(ring_inside(theme.accent))),
            None => div().id(("file", id)),
        };
        let row = row
            .relative()
            .flex_none()
            .h(px(54.))
            .rounded(px(12.))
            .overflow_hidden()
            .bg(base)
            .text_color(text)
            .when_some(saved, |item, path| {
                item.hover(|item| item.bg(full))
                    .active(|item| item.bg(theme.track))
                    .on_click(move |_, _, cx| cx.reveal_path(&path))
            })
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
                div()
                    .absolute()
                    .size_full()
                    .px(px(12.))
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .child(artwork(file_art(transfer), 26., text))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .line_height(px(18.))
                            .child(div().truncate().child(transfer.name.clone()))
                            .child(
                                div()
                                    .truncate()
                                    .text_size(px(12.))
                                    .text_color(detail_text)
                                    .child(detail(transfer)),
                            ),
                    )
                    .children(self.actions(transfer, text, cx)),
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

    fn actions(&self, transfer: &Transfer, color: Hsla, cx: &mut Context<Self>) -> Vec<AnyElement> {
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

fn detail(transfer: &Transfer) -> String {
    let size = how_much(transfer);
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
        Status::Finished { at } => {
            format!(
                "{size}, {}",
                format::ago(*at, SystemTime::now()).to_lowercase()
            )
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
