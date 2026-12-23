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
    "icons/panel.svg",
    "icons/connect.svg",
    "icons/files.svg",
    "icons/clipboard.svg",
    "icons/notifications.svg",
    "icons/trackpad.svg",
    "icons/slides.svg",
    "icons/settings.svg",
    "icons/image.svg",
    "icons/plus.svg",
    // From Phosphor Icons, see assets/art/LICENSE.
    "art/device-mobile.svg",
    "art/file-text.svg",
    "art/file-zip.svg",
    "art/film-strip.svg",
    "art/image.svg",
    "art/laptop.svg",
    "art/link.svg",
    "art/music-notes.svg",
    "art/text-aa.svg",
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
