use std::borrow::Cow;

use gpui::{AssetSource, Result, SharedString};

/// Builds the files into the app, so there's nothing to ship beside it.
macro_rules! files {
    ($($path:literal),* $(,)?) => {
        const FILES: &[(&str, &[u8])] = &[
            $(($path, include_bytes!(concat!("../assets/", $path)))),*
        ];
    };
}

files![
    // From Phosphor Icons, see assets/icons/LICENSE.
    "icons/files.svg",
    "icons/clipboard.svg",
    "icons/notifications.svg",
    "icons/settings.svg",
    "icons/check.svg",
    "icons/close.svg",
    "icons/retry.svg",
    "icons/plus.svg",
    "icons/up.svg",
    "icons/down.svg",
    "icons/copy.svg",
    "icons/send.svg",
    "icons/trash.svg",
    "icons/trackpad.svg",
    "icons/back.svg",
    "icons/caret.svg",
    "icons/circle-notch.svg",
    "icons/wifi.svg",
    // From Phosphor Icons, see assets/art/LICENSE.
    "art/device-mobile.svg",
    "art/file-text.svg",
    "art/file-zip.svg",
    "art/film-strip.svg",
    "art/folder.svg",
    "art/image.svg",
    "art/laptop.svg",
    "art/link.svg",
    "art/music-notes.svg",
    "art/text-aa.svg",
    // Drawn for this app, as in round 13's picture: the app's own mark, and the three buttons on
    // top of a window on Windows.
    "windows/mark.svg",
    "windows/minimize.svg",
    "windows/maximize.svg",
    "windows/restore.svg",
    "windows/close.svg",
];

/// Tells GPUI where to find the files that `svg().path(...)` asks for.
pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        let found = FILES.iter().find(|(name, _)| *name == path);
        Ok(found.map(|(_, bytes)| Cow::Borrowed(*bytes)))
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let names = FILES.iter().map(|(name, _)| *name);
        Ok(names
            .filter(|name| name.starts_with(path))
            .map(Into::into)
            .collect())
    }
}
