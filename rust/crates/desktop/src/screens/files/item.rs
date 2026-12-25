//! One file in a list. The whole thing fills up while the file moves.

use std::time::{Duration, SystemTime};

use gpui::{
    AnimationExt, AnyElement, Context, Hsla, SpringAnimation, SpringConfig, Stateful, div,
    ease_out_quint, prelude::*, px, relative,
};
use syncbridge_core::{Direction, Status, Transfer, format};

use super::FilesScreen;
use super::send::waiting_text;
use crate::theme;
use crate::ui::{artwork, icon};

impl FilesScreen {
    pub(super) fn item(&self, transfer: &Transfer, cx: &mut Context<Self>) -> AnyElement {
        let theme = theme::light();
        let id = transfer.id;
        // Each side has its own colours.
        let (text, base, full) = match transfer.direction {
            Direction::ToPhone => {
                let white = theme.on_accent;
                (white, white.opacity(0.12), white.opacity(0.2))
            }
            Direction::FromPhone => (theme.text, theme.row_hover, theme.accent.opacity(0.14)),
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

        div()
            .id(("file", id))
            .relative()
            .flex_none()
            .h(px(54.))
            .rounded(px(12.))
            .overflow_hidden()
            .bg(base)
            .text_color(text)
            .when_some(saved, |item, path| {
                item.cursor_pointer()
                    .hover(|item| item.bg(full))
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
                                    .text_color(text.opacity(0.7))
                                    .child(detail(transfer)),
                            ),
                    )
                    .children(self.actions(transfer, text, cx)),
            )
            .with_animation(
                ("arrive", id),
                gpui::Animation::new(Duration::from_millis(420)).with_easing(ease_out_quint()),
                |item, progress| item.top(px(18. * (1. - progress))).opacity(progress),
            )
            .into_any_element()
    }

    fn actions(&self, transfer: &Transfer, color: Hsla, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let id = transfer.id;
        let remove = round_button(("remove", id), "close", color)
            .on_click(cx.listener(move |this, _, _, cx| {
                cx.stop_propagation();
                this.remove(id, cx);
            }))
            .into_any_element();
        match transfer.status {
            Status::Finished { .. } => vec![icon("check", color).size(px(16.)).into_any_element()],
            Status::Failed { .. } if transfer.direction == Direction::ToPhone => {
                let retry = round_button(("retry", id), "retry", color)
                    .on_click(cx.listener(move |this, _, _, cx| this.retry(id, cx)));
                vec![retry.into_any_element(), remove]
            }
            _ => vec![remove],
        }
    }
}

fn round_button(id: (&'static str, u64), name: &str, color: Hsla) -> Stateful<gpui::Div> {
    div()
        .id(id)
        .flex_none()
        .size(px(26.))
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .cursor_pointer()
        .hover(|button| button.bg(color.opacity(0.14)))
        .child(icon(name, color).size(px(14.)))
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
pub(super) fn how_much(transfer: &Transfer) -> String {
    let size = format::size(transfer.size);
    match transfer.files {
        Some(1) => format!("1 file, {size}"),
        Some(files) => format!("{files} files, {size}"),
        None => size,
    }
}

/// The drawing that fits a folder, or a file's name.
pub(super) fn file_art(transfer: &Transfer) -> &'static str {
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
