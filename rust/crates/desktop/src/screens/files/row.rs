use std::time::SystemTime;

use gpui::{AnyElement, Context, Div, Stateful, div, prelude::*, px};
use syncbridge_core::{Direction, Status, Transfer, format};

use super::FilesScreen;
use crate::theme;
use crate::ui::{button, icon, progress_bar};

pub const CURRENT_HEIGHT: f32 = 58.;

/// A file being sent or received, or waiting to be.
pub fn current(transfer: &Transfer, cx: &mut Context<FilesScreen>) -> Stateful<Div> {
    let theme = theme::light();
    let id = transfer.id;
    let status = match transfer.status {
        Status::Active { seconds_left, .. } => format::time_left(seconds_left),
        _ => "Waiting for phone".into(),
    };
    let name = div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(div().truncate().child(transfer.name.clone()))
        .child(progress_bar(transfer.progress()));

    columns(
        tile(&transfer.name),
        name,
        status,
        format::size(transfer.size),
        button("Cancel")
            .on_click(cx.listener(move |this, _, _, cx| this.cancel(id, cx)))
            .into_any_element(),
    )
    .id(("current", id))
    .flex_none()
    .h(px(CURRENT_HEIGHT))
    .text_color(theme.text)
}

pub fn finished(transfer: &Transfer) -> Stateful<Div> {
    let theme = theme::light();
    let direction = match transfer.direction {
        Direction::ToPhone => "To phone",
        Direction::FromPhone => "From phone",
    };
    let when = match transfer.status {
        Status::Finished { at } => format::ago(at, SystemTime::now()),
        _ => String::new(),
    };

    columns(
        tile(&transfer.name),
        div().truncate().child(transfer.name.clone()),
        direction,
        format::size(transfer.size),
        muted(when).into_any_element(),
    )
    .id(("finished", transfer.id))
    .h(px(44.))
    .hover(|row| row.bg(theme.row_hover))
}

pub fn column_titles() -> impl IntoElement {
    let theme = theme::light();

    columns(
        div().size(px(30.)).flex_none(),
        muted("Name"),
        "Direction",
        "Size",
        muted("When").into_any_element(),
    )
    .flex_none()
    .h(px(32.))
    .border_b_1()
    .border_color(theme.line)
}

/// Every row uses these columns, so they line up.
fn columns(
    tile: Div,
    name: Div,
    detail: impl IntoElement,
    size: impl IntoElement,
    end: AnyElement,
) -> Div {
    div()
        .w_full()
        .px(px(16.))
        .flex()
        .items_center()
        .gap(px(12.))
        .child(tile)
        .child(name.flex_1().min_w_0())
        .child(muted(detail).w(px(112.)).flex_none())
        .child(muted(size).w(px(64.)).flex_none())
        .child(div().w(px(80.)).flex_none().flex().justify_end().child(end))
}

fn muted(text: impl IntoElement) -> Div {
    div()
        .text_size(px(12.))
        .text_color(theme::light().muted)
        .child(text)
}

fn tile(name: &str) -> Div {
    let theme = theme::light();

    div()
        .size(px(30.))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(6.))
        .bg(theme.control)
        .child(icon(file_icon(name), theme.muted).size(px(17.)))
}

fn file_icon(name: &str) -> &'static str {
    let extension = name.rsplit_once('.').map(|(_, extension)| extension);
    match extension.map(str::to_lowercase).as_deref() {
        Some("jpg" | "jpeg" | "png" | "gif" | "webp" | "heic" | "mov" | "mp4" | "mkv") => "image",
        Some("key" | "ppt" | "pptx" | "odp") => "slides",
        _ => "files",
    }
}
