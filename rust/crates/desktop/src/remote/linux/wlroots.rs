//! The way in on Sway, Hyprland and the other Wayland desktops built on wlroots: a pointer and a
//! keyboard that this program makes up (`wlr-virtual-pointer-unstable-v1` and
//! `virtual-keyboard-unstable-v1`). The desktop takes them for real ones, and asks nobody. None of
//! this ran on Linux.
//!
//! A made-up keyboard brings its own layout, so every letter of every language gets a key of its
//! own (`Letters`), whatever layout the real keyboard has. The pointer is only told how far to
//! go: no Wayland desktop says where it is.

use std::fs::{File, OpenOptions, remove_file};
use std::io::{ErrorKind, Write as _};
use std::os::fd::AsFd as _;
use std::os::unix::fs::OpenOptionsExt as _;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

use wayland_client::backend::WaylandError;
use wayland_client::globals::{Global, GlobalListContents, registry_queue_init};
use wayland_client::protocol::{wl_pointer, wl_registry, wl_seat};
use wayland_client::{Connection, Dispatch, EventQueue, QueueHandle, delegate_noop};
use wayland_protocols_misc::zwp_virtual_keyboard_v1::client::zwp_virtual_keyboard_manager_v1::ZwpVirtualKeyboardManagerV1;
use wayland_protocols_misc::zwp_virtual_keyboard_v1::client::zwp_virtual_keyboard_v1::ZwpVirtualKeyboardV1;
use wayland_protocols_wlr::virtual_pointer::v1::client::zwlr_virtual_pointer_manager_v1::ZwlrVirtualPointerManagerV1;
use wayland_protocols_wlr::virtual_pointer::v1::client::zwlr_virtual_pointer_v1::ZwlrVirtualPointerV1;

use super::super::Event;
use super::{Letters, Named, button_code, turned};

/// `WL_KEYBOARD_KEYMAP_FORMAT_XKB_V1`: the layout is text, the way `Letters::layout` writes it.
const AS_TEXT: u32 = 1;
/// `WL_KEYBOARD_KEY_STATE_PRESSED` and `_RELEASED`.
const DOWN: u32 = 1;
const UP: u32 = 0;
/// How often the desktop is listened to. It has little to say, and what it says has to be read
/// so that it doesn't pile up.
const LISTEN_EVERY: Duration = Duration::from_secs(1);

/// Nothing the desktop says matters here.
struct Quiet;

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for Quiet {
    fn event(
        _: &mut Self,
        _: &wl_registry::WlRegistry,
        _: wl_registry::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

delegate_noop!(Quiet: ignore wl_seat::WlSeat);
delegate_noop!(Quiet: ignore ZwlrVirtualPointerManagerV1);
delegate_noop!(Quiet: ignore ZwlrVirtualPointerV1);
delegate_noop!(Quiet: ignore ZwpVirtualKeyboardManagerV1);
delegate_noop!(Quiet: ignore ZwpVirtualKeyboardV1);

/// One thread at a time has it.
pub(in crate::remote) struct Wlroots {
    desktop: Connection,
    heard: EventQueue<Quiet>,
    pointer: ZwlrVirtualPointerV1,
    keyboard: ZwpVirtualKeyboardV1,
    letters: Letters,
    /// The desktop wants a time with everything, and only how far apart they are counts.
    started: Instant,
    listened: Instant,
    is_broken: bool,
}

impl Wlroots {
    /// Whether the desktop offers both, without taking them.
    pub fn offers() -> bool {
        let Ok(desktop) = Connection::connect_to_env() else {
            return false;
        };
        let Ok((offers, _)) = registry_queue_init::<Quiet>(&desktop) else {
            return false;
        };
        let has = |name: &str| {
            let named = |offered: &[Global]| offered.iter().any(|offer| offer.interface == name);
            offers.contents().with_list(named)
        };
        has("zwlr_virtual_pointer_manager_v1") && has("zwp_virtual_keyboard_manager_v1")
    }

    /// `None` on a desktop that doesn't offer both, or doesn't let this program have them.
    pub fn open() -> Option<Self> {
        let desktop = Connection::connect_to_env().ok()?;
        let (offers, heard) = registry_queue_init::<Quiet>(&desktop).ok()?;
        let handle = heard.handle();
        // Whoever sits at the computer: its real mouse and keyboard belong to the same seat.
        let seat: wl_seat::WlSeat = offers.bind(&handle, 1..=1, ()).ok()?;
        let pointers: ZwlrVirtualPointerManagerV1 = offers.bind(&handle, 1..=2, ()).ok()?;
        let keyboards: ZwpVirtualKeyboardManagerV1 = offers.bind(&handle, 1..=1, ()).ok()?;
        let pointer = pointers.create_virtual_pointer(Some(&seat), &handle, ());
        let keyboard = keyboards.create_virtual_keyboard(&seat, &handle, ());
        let now = Instant::now();
        let mut devices = Self {
            desktop,
            heard,
            pointer,
            keyboard,
            letters: Letters::default(),
            started: now,
            listened: now,
            is_broken: false,
        };
        // A keyboard has to say its layout before its first key.
        devices.describe();
        // A desktop that doesn't let this program have them says so now. This waits for it, which
        // is fine here: whoever opens the way in has a thread of its own.
        let is_let = devices.heard.roundtrip(&mut Quiet).is_ok();
        (is_let && !devices.is_broken).then_some(devices)
    }

    /// The desktop is gone, or stopped listening.
    pub fn is_broken(&self) -> bool {
        self.is_broken
    }

    pub fn post(&mut self, event: Event) {
        let now = self.now();
        match event {
            // A button that's held makes it a drag by itself.
            Event::Move { by, .. } => {
                self.pointer.motion(now, by.x, by.y);
                self.pointer.frame();
            }
            // Where the pointer is. Programs count a second click as a double click themselves.
            Event::Button {
                button, is_down, ..
            } => {
                let state = if is_down {
                    wl_pointer::ButtonState::Pressed
                } else {
                    wl_pointer::ButtonState::Released
                };
                self.pointer.button(now, button_code(button), state);
                self.pointer.frame();
            }
            Event::Scroll { x, y } => {
                // Not a wheel with notches: it goes as far as the fingers went. That's said
                // after each way it goes, because the desktop takes it to be about the last one
                // named, and one that's told nothing takes a wheel. Two kinds in one step make
                // Sway give up altogether.
                if y != 0 {
                    self.pointer
                        .axis(now, wl_pointer::Axis::VerticalScroll, turned(y));
                    self.pointer.axis_source(wl_pointer::AxisSource::Continuous);
                }
                if x != 0 {
                    self.pointer
                        .axis(now, wl_pointer::Axis::HorizontalScroll, turned(x));
                    self.pointer.axis_source(wl_pointer::AxisSource::Continuous);
                }
                self.pointer.frame();
            }
            Event::Key { key, is_down } => self.press(Named::Arrow(key).code(), is_down),
            Event::Media { key, is_down } => self.press(Named::Media(key).code(), is_down),
        }
        self.send();
    }

    pub fn key(&mut self, key: Named, is_down: bool) {
        self.press(key.code(), is_down);
        self.send();
    }

    /// A letter that gets no key is left out.
    pub fn type_text(&mut self, text: &[char]) {
        if self.letters.make_room(text) {
            self.describe();
        }
        for letter in text {
            if let Some(key) = self.letters.code(*letter) {
                self.press(key, true);
                self.press(key, false);
            }
        }
        self.send();
    }

    fn press(&mut self, key: u32, is_down: bool) {
        let state = if is_down { DOWN } else { UP };
        self.keyboard.key(self.now(), key, state);
    }

    /// Milliseconds since the start. They begin again from nothing after seven weeks, as the
    /// desktop's own do.
    fn now(&self) -> u32 {
        self.started.elapsed().as_millis() as u32
    }

    /// Hands the desktop the keyboard's layout, in a file that only the two of them have. The
    /// text ends with a zero, as the desktop expects.
    fn describe(&mut self) {
        let mut layout = self.letters.layout().into_bytes();
        layout.push(0);
        let handed = u32::try_from(layout.len()).ok().zip(nameless_file(&layout));
        let Some((size, file)) = handed else {
            self.is_broken = true;
            return;
        };
        self.keyboard.keymap(AS_TEXT, file.as_fd(), size);
        // While the file is still open here.
        self.send();
    }

    fn send(&mut self) {
        match self.desktop.flush() {
            Ok(()) => {}
            // The desktop is busy. What's left goes with the next thing.
            Err(WaylandError::Io(error)) if error.kind() == ErrorKind::WouldBlock => {}
            Err(_) => self.is_broken = true,
        }
        if self.listened.elapsed() >= LISTEN_EVERY {
            self.listen();
        }
    }

    /// Reads what the desktop said so far. It never waits for more.
    fn listen(&mut self) {
        self.listened = Instant::now();
        if let Some(reading) = self.desktop.prepare_read() {
            match reading.read() {
                Ok(_) => {}
                Err(WaylandError::Io(error)) if error.kind() == ErrorKind::WouldBlock => {}
                Err(_) => self.is_broken = true,
            }
        }
        if self.heard.dispatch_pending(&mut Quiet).is_err() {
            self.is_broken = true;
        }
    }
}

/// A file with this in it that has no name any more, so only whoever is handed it can read it.
/// It's made where only this person's programs can look, and nothing that's there is written
/// over or followed.
fn nameless_file(holds: &[u8]) -> Option<File> {
    static MADE: AtomicU32 = AtomicU32::new(0);
    let folder = std::env::var_os("XDG_RUNTIME_DIR").filter(|folder| !folder.is_empty());
    let folder = folder.map_or_else(std::env::temp_dir, PathBuf::from);
    let count = MADE.fetch_add(1, Ordering::Relaxed);
    let path = folder.join(format!("syncbridge-keys-{}-{count}", std::process::id()));
    let mut making = OpenOptions::new();
    making.read(true).write(true).create_new(true).mode(0o600);
    let mut file = making.open(&path).ok()?;
    let _ = remove_file(&path);
    file.write_all(holds).ok()?;
    Some(file)
}

#[cfg(test)]
mod tests {
    use std::io::{Read as _, Seek as _};

    use super::*;

    #[test]
    fn the_layout_goes_in_a_file_that_leaves_nothing_behind() {
        let mut file = nameless_file(b"a layout\0").unwrap();
        let mut held = Vec::new();
        file.rewind().unwrap();
        file.read_to_end(&mut held).unwrap();
        assert_eq!(held, b"a layout\0");
        // Two at once don't get in each other's way.
        assert!(nameless_file(b"another").is_some());
    }
}
