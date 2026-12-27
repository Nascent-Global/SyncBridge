//! The icon beside the clock on Windows. A click on it opens the panel, upwards from the icon,
//! and a click with the right button opens its menu, with the same lines as on a Mac.
//!
//! Windows tells a window what happens to the icon. So there's a window that's never shown, on a
//! thread of its own that does nothing else, and what someone picks goes to the app through the
//! same channel as on Linux. The menu is put together when it opens, from what the app said
//! last.
//!
//! Windows' functions are declared here as they are in `winuser.h` and `shellapi.h`, so no
//! library is added for them. None of this was ever run on Windows.

// Only Windows uses what's in here. The tests elsewhere don't reach all of it.
#![cfg_attr(not(windows), allow(dead_code))]

use std::cell::{Cell, RefCell};
use std::mem::size_of;
use std::ptr::{null, null_mut};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::Builder;
use std::time::Duration;

use super::{Choice, Choices, IconPlace, RingLine, TrayPlace};
use crate::windows::registry::Key;
use crate::windows::{Bool, Handle, wide, wide_into};

// The structure below is laid out differently where a pointer has 32 bits.
#[cfg(all(windows, not(target_pointer_width = "64")))]
compile_error!("The tray icon is only written for 64-bit Windows");

/// `POINT` from `windef.h`.
#[repr(C)]
#[derive(Default)]
struct Point {
    x: i32,
    y: i32,
}

/// `MSG` from `winuser.h`: something that happened to a window.
#[repr(C)]
struct Message {
    window: Handle,
    message: u32,
    wparam: usize,
    lparam: isize,
    time: u32,
    at: Point,
}

/// What Windows calls with everything that happens to a window.
type Procedure = unsafe extern "system" fn(Handle, u32, usize, isize) -> isize;

/// `WNDCLASSW` from `winuser.h`: a kind of window.
#[repr(C)]
struct WindowClass {
    style: u32,
    procedure: Option<Procedure>,
    class_extra: i32,
    window_extra: i32,
    instance: Handle,
    icon: Handle,
    cursor: Handle,
    background: Handle,
    menu_name: *const u16,
    class_name: *const u16,
}

/// `NOTIFYICONDATAW` from `shellapi.h`, as it is for 64 bits: the icon, and what to tell about
/// it.
#[repr(C)]
struct IconData {
    /// How big this is, which Windows wants to be told.
    size: u32,
    window: Handle,
    id: u32,
    /// Which of the fields below count.
    flags: u32,
    /// What the window is told when something happens to the icon.
    message: u32,
    icon: Handle,
    tip: [u16; 128],
    state: u32,
    state_mask: u32,
    info: [u16; 256],
    version: u32,
    info_title: [u16; 64],
    info_flags: u32,
    /// A `GUID`: 16 bytes that start where a number of 32 bits can.
    guid: [u32; 4],
    balloon_icon: Handle,
}

#[cfg_attr(windows, link(name = "user32"))]
unsafe extern "system" {
    fn RegisterClassW(class: *const WindowClass) -> u16;
    fn CreateWindowExW(
        more_style: u32,
        class_name: *const u16,
        title: *const u16,
        style: u32,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        parent: Handle,
        menu: Handle,
        instance: Handle,
        given: *const std::ffi::c_void,
    ) -> Handle;
    fn DefWindowProcW(window: Handle, message: u32, wparam: usize, lparam: isize) -> isize;
    fn DestroyWindow(window: Handle) -> Bool;
    fn GetMessageW(message: *mut Message, window: Handle, first: u32, last: u32) -> Bool;
    fn TranslateMessage(message: *const Message) -> Bool;
    fn DispatchMessageW(message: *const Message) -> isize;
    fn PostMessageW(window: Handle, message: u32, wparam: usize, lparam: isize) -> Bool;
    fn PostQuitMessage(code: i32);
    fn RegisterWindowMessageW(name: *const u16) -> u32;
    fn CreatePopupMenu() -> Handle;
    fn AppendMenuW(menu: Handle, flags: u32, id: usize, words: *const u16) -> Bool;
    fn TrackPopupMenu(
        menu: Handle,
        flags: u32,
        x: i32,
        y: i32,
        reserved: i32,
        window: Handle,
        ignored: *const std::ffi::c_void,
    ) -> Bool;
    fn DestroyMenu(menu: Handle) -> Bool;
    fn SetForegroundWindow(window: Handle) -> Bool;
    fn GetCursorPos(at: *mut Point) -> Bool;
    fn CreateIcon(
        instance: Handle,
        width: i32,
        height: i32,
        planes: u8,
        bits_per_pixel: u8,
        mask: *const u8,
        pixels: *const u8,
    ) -> Handle;
    fn DestroyIcon(icon: Handle) -> Bool;
}

/// `NOTIFYICONIDENTIFIER` from `shellapi.h`, as it is for 64 bits: which icon is meant.
#[repr(C)]
struct WhichIcon {
    /// How big this is, which Windows wants to be told.
    size: u32,
    window: Handle,
    id: u32,
    guid: [u32; 4],
}

/// `MONITORINFO` from `winuser.h`: a screen, and the part of it that the taskbar leaves free.
#[repr(C)]
struct ScreenInfo {
    /// How big this is, which Windows wants to be told.
    size: u32,
    whole: [i32; 4],
    free: [i32; 4],
    flags: u32,
}

#[cfg_attr(windows, link(name = "shell32"))]
unsafe extern "system" {
    fn Shell_NotifyIconW(what: u32, data: *const IconData) -> Bool;
    /// Where an icon is, as left, top, right and bottom in pixels of the whole desktop. What
    /// comes back is zero when it worked.
    fn Shell_NotifyIconGetRect(icon: *const WhichIcon, place: *mut [i32; 4]) -> i32;
}

#[cfg_attr(windows, link(name = "user32"))]
unsafe extern "system" {
    /// The screen that has most of a rectangle on it. With zero for `otherwise`, nothing if
    /// it's on none.
    fn MonitorFromRect(place: *const [i32; 4], otherwise: u32) -> Handle;
    fn GetMonitorInfoW(screen: Handle, about: *mut ScreenInfo) -> Bool;
}

#[cfg_attr(windows, link(name = "kernel32"))]
unsafe extern "system" {
    fn GetModuleHandleW(name: *const u16) -> Handle;
}

/// `WM_NULL`, `WM_DESTROY`, `WM_CLOSE`, `WM_ENDSESSION`, `WM_SETTINGCHANGE`, `WM_LBUTTONUP` and
/// `WM_RBUTTONUP`.
const NOTHING: u32 = 0x0000;
const DESTROYED: u32 = 0x0002;
const CLOSE: u32 = 0x0010;
const SESSION_ENDS: u32 = 0x0016;
const SETTING_CHANGED: u32 = 0x001A;
const LEFT_UP: u32 = 0x0202;
const RIGHT_UP: u32 = 0x0205;
/// What the window is told about the icon: the first number that's an app's own (`WM_APP`), and
/// one more.
const FROM_ICON: u32 = 0x8000 + 1;
/// What the app itself tells the window when the icon is to go. Any program can send the window
/// this number, so it only counts while the app has said so too (`Tray::leaving`).
const LEAVE: u32 = 0x8000 + 2;
/// The app has something for the icon to say (`Tray::say`).
const SAY: u32 = 0x8000 + 3;
/// `NIM_ADD`, `NIM_MODIFY` and `NIM_DELETE`.
const ADD: u32 = 0;
const CHANGE: u32 = 1;
const REMOVE: u32 = 2;
/// `NIF_MESSAGE`, `NIF_ICON` and `NIF_TIP`.
const HAS_MESSAGE: u32 = 1;
const HAS_ICON: u32 = 2;
const HAS_TIP: u32 = 4;
/// `NIF_INFO`: the icon says something, in what Windows calls a notification.
const HAS_WORDS: u32 = 0x10;
/// `MF_STRING`, `MF_GRAYED` and `MF_SEPARATOR`.
const WORDS: u32 = 0x0000;
const GREY: u32 = 0x0001;
const RULE: u32 = 0x0800;
/// `TPM_RIGHTBUTTON`, `TPM_NONOTIFY` and `TPM_RETURNCMD`: either button picks a line, and what
/// was picked comes back from the call instead of as a message.
const EITHER_BUTTON: u32 = 0x0002;
const TELLS_NOBODY: u32 = 0x0080;
const RETURNS_PICK: u32 = 0x0100;

/// SyncBridge has one icon.
const ID: u32 = 1;
/// The icon's shape: how solid each pixel is, from 0 to 255, 36 across and 36 down, the top row
/// first. It's `tray.png` without its colour.
const SHAPE: &[u8] = include_bytes!("../../assets/tray-windows.alpha");
const SIDE: usize = 36;
/// What the icon is drawn in: nearly black on a light taskbar, white on a dark one.
const ON_LIGHT: [u8; 3] = [0x1A, 0x1A, 0x1A];
const ON_DARK: [u8; 3] = [0xFF, 0xFF, 0xFF];
/// Where Windows keeps whether the taskbar is light. Microsoft describes this nowhere, but it's
/// what Windows' own Settings write.
const LOOK: &str = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
const LIGHT_TASKBAR: &str = "SystemUsesLightTheme";
/// How long the icon gets to go away when the app quits.
const GOES_WITHIN: Duration = Duration::from_millis(500);

/// What the menu says right now.
#[derive(Clone)]
struct Menu {
    status: String,
    is_controlled: bool,
    can_send: bool,
    ring: RingLine,
    /// What the icon is to say next: a headline, and a sentence under it.
    says: Option<(String, String)>,
}

/// One line of the menu.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Line {
    /// Grey words that can't be picked.
    Says(String),
    Does(&'static str, Choice),
    Rule,
}

/// The menu from top to bottom, as on the other systems.
fn lines(menu: &Menu) -> Vec<Line> {
    let mut lines = vec![Line::Says(menu.status.clone())];
    if menu.is_controlled {
        lines.push(Line::Does("Stop the remote", Choice::StopRemote));
    }
    if menu.ring == RingLine::Ringing {
        lines.push(Line::Does("Stop ringing", Choice::StopRing));
    }
    if menu.can_send {
        lines.push(Line::Does("Send files…", Choice::SendFiles));
    }
    match menu.ring {
        RingLine::CanRing => lines.push(Line::Does("Ring my phone", Choice::Ring)),
        // Dimmed in its place: a menu keeps its lines where they are.
        RingLine::Dimmed => lines.push(Line::Says("Ring my phone".into())),
        RingLine::Hidden | RingLine::Ringing => {}
    }
    lines.extend([
        Line::Rule,
        Line::Does("Open SyncBridge", Choice::Open),
        Line::Does("Settings…", Choice::Settings),
        Line::Rule,
        Line::Does("Quit SyncBridge", Choice::Quit),
    ]);
    lines
}

/// Where the icon is, if what Windows said makes sense: each of the three is a rectangle with
/// something in it.
fn place(screen: u64, icon: [i32; 4], whole: [i32; 4], free: [i32; 4]) -> Option<TrayPlace> {
    let is_something = |[left, top, right, bottom]: [i32; 4]| left < right && top < bottom;
    let makes_sense =
        screen != 0 && is_something(icon) && is_something(whole) && is_something(free);
    makes_sense.then_some(TrayPlace {
        screen,
        icon,
        whole,
        free,
    })
}

/// Words as a menu shows them. In a menu "&" underlines the letter after it, and two are shown as
/// one.
fn in_menu(words: &str) -> Vec<u16> {
    wide(&words.replace('&', "&&"))
}

/// The icon's pixels as `CreateIcon` takes them: blue, green, red and how solid, the top row
/// first.
fn pixels(shape: &[u8], ink: [u8; 3]) -> Vec<u8> {
    let [red, green, blue] = ink;
    shape
        .iter()
        .flat_map(|solid| [blue, green, red, *solid])
        .collect()
}

/// Where the icon is see-through, for programs that can't draw half-solid pixels: one bit for
/// each pixel, set where nothing is, each row filled up to a multiple of 16 bits.
fn mask(shape: &[u8], side: usize) -> Vec<u8> {
    let row = side.div_ceil(16) * 2;
    let mut mask = vec![0; row * side];
    for (index, solid) in shape.iter().enumerate().take(side * side) {
        if *solid == 0 {
            let (x, y) = (index % side, index / side);
            mask[y * row + x / 8] |= 0x80 >> (x % 8);
        }
    }
    mask
}

/// The icon disappears when this is dropped.
pub struct Tray {
    /// The window that hears about the icon, as a number, because it lives on another thread.
    window: isize,
    menu: Arc<Mutex<Menu>>,
    /// The app wants the icon gone. Nothing from outside can say this.
    leaving: Arc<AtomicBool>,
    /// Hears when the icon's thread is over, and its window with it.
    ended: Receiver<()>,
}

impl Tray {
    /// Also when the taskbar isn't there to show it yet, as right after logging in. Then
    /// `Choice::IconIsGone` is sent before this returns, and `Choice::IconIsBack` once Windows
    /// says that there's a taskbar. `None` if Windows gives it no window to listen with.
    pub fn new(choices: Choices) -> Option<Self> {
        let menu = Arc::new(Mutex::new(Menu {
            status: String::new(),
            is_controlled: false,
            can_send: false,
            ring: RingLine::Hidden,
            says: None,
        }));
        let leaving = Arc::new(AtomicBool::new(false));
        let (started, has_started) = channel();
        let (end, ended) = channel();
        let (shared, leaves) = (menu.clone(), leaving.clone());
        Builder::new()
            .name("tray".into())
            .spawn(move || run(shared, choices, leaves, started, end))
            .ok()?;
        // The thread always answers, or goes away without an answer. If there was no taskbar
        // for the icon, it has said so by now.
        let window = has_started.recv().ok()??;
        Some(Self {
            window,
            menu,
            leaving,
            ended,
        })
    }

    fn change(&self, change: impl FnOnce(&mut Menu)) {
        change(&mut self.menu.lock().unwrap_or_else(PoisonError::into_inner));
    }

    /// The first line of the menu.
    pub fn set_status(&self, status: &str) {
        self.change(|menu| menu.status = status.to_string());
    }

    /// Whether the menu has a way to stop the phone.
    pub fn set_controlled(&self, is_controlled: bool) {
        self.change(|menu| menu.is_controlled = is_controlled);
    }

    /// Whether there's a phone to send files to.
    pub fn set_can_send(&self, can_send: bool) {
        self.change(|menu| menu.can_send = can_send);
    }

    /// How the line about ringing the phone stands.
    pub fn set_ring(&self, ring: RingLine) {
        self.change(|menu| menu.ring = ring);
    }

    /// The menu has no line for a copied web address on Windows, as on Linux: nothing here
    /// reads the clipboard for it when the menu opens. It's offered from its card on the
    /// Clipboard screen.
    pub fn set_can_offer_link(&self, _: Option<bool>) {}

    /// The newest files from the phone, and how the two switches stand. Only a panel's plain
    /// menu on Linux has lines for those: here they're in the panel above the icon.
    pub fn set_latest(&self, _: &[(u64, String)]) {}

    pub fn set_switches(&self, _: bool, _: bool) {}

    /// Nothing hangs under the icon on Windows: the taskbar is at the bottom. See `above_place`.
    pub fn icon_place(&self) -> Option<IconPlace> {
        None
    }

    /// Where the icon is right now, for the panel that opens upwards from it. `None` if Windows
    /// doesn't say, as it may for an icon that it keeps behind the arrow beside the clock.
    pub fn above_place(&self) -> Option<TrayPlace> {
        let which = WhichIcon {
            size: size_of::<WhichIcon>() as u32,
            window: self.window as Handle,
            id: ID,
            guid: [0; 4],
        };
        let mut icon = [0; 4];
        let mut about = ScreenInfo {
            size: size_of::<ScreenInfo>() as u32,
            whole: [0; 4],
            free: [0; 4],
            flags: 0,
        };
        // SAFETY: each structure says how big it is, and there's room for what Windows writes.
        // The icon is named by the window it tells and its number, and if there's no such icon
        // any more, Windows says so. The screen is checked before it's asked about.
        let screen = unsafe {
            if Shell_NotifyIconGetRect(&which, &mut icon) != 0 {
                return None;
            }
            let screen = MonitorFromRect(&icon, 0);
            if screen.is_null() || GetMonitorInfoW(screen, &mut about) == 0 {
                return None;
            }
            screen
        };
        place(screen as usize as u64, icon, about.whole, about.free)
    }

    /// Has the icon say something, the way Windows lets an icon speak: as one of its
    /// notifications. False if there's no icon to say it. Windows may hold it back while
    /// someone doesn't want to be disturbed, and doesn't say so.
    pub fn say(&self, title: &str, words: &str) -> bool {
        if !matches!(self.ended.try_recv(), Err(TryRecvError::Empty)) {
            return false;
        }
        self.change(|menu| menu.says = Some((title.to_string(), words.to_string())));
        // SAFETY: only posts a message, to a window whose thread was there a moment ago.
        unsafe { PostMessageW(self.window as Handle, SAY, 0, 0) != 0 }
    }
}

impl Drop for Tray {
    fn drop(&mut self) {
        self.leaving.store(true, Ordering::SeqCst);
        // If the thread is over, its window is gone, and the number it had may be another
        // program's window by now. Nothing is sent there.
        if !matches!(self.ended.try_recv(), Err(TryRecvError::Empty)) {
            return;
        }
        // SAFETY: only posts a message, to a window whose thread was there a moment ago.
        unsafe { PostMessageW(self.window as Handle, LEAVE, 0, 0) };
        // Otherwise the icon would stay beside the clock until the pointer passes over it.
        let _ = self.ended.recv_timeout(GOES_WITHIN);
    }
}

/// What the icon's thread knows. Only that thread has it.
struct Here {
    window: Handle,
    choices: Choices,
    menu: Arc<Mutex<Menu>>,
    /// The number Windows gave the message that says there's a new taskbar.
    taskbar_made: u32,
    icon: Cell<Handle>,
    is_light: Cell<bool>,
    is_menu_open: Cell<bool>,
    /// The icon is beside the clock, as far as Windows said.
    is_shown: Cell<bool>,
    /// The app was told that the icon is gone, and not yet that it's back.
    has_said_gone: Cell<bool>,
    /// The app wants the icon gone (`Tray::leaving`).
    leaving: Arc<AtomicBool>,
}

thread_local! {
    /// The window's procedure finds it here. It's never borrowed while Windows is called, because
    /// Windows can call the procedure again from inside almost any of its functions.
    static HERE: RefCell<Option<Rc<Here>>> = const { RefCell::new(None) };
}

fn here() -> Option<Rc<Here>> {
    HERE.try_with(|here| here.borrow().clone()).ok().flatten()
}

/// The icon's thread: makes the window and the icon, then hands on what Windows tells the window
/// until the window is closed.
fn run(
    menu: Arc<Mutex<Menu>>,
    choices: Choices,
    leaving: Arc<AtomicBool>,
    started: Sender<Option<isize>>,
    ended: Sender<()>,
) {
    let Some(here) = open(menu, choices, leaving) else {
        let _ = started.send(None);
        return;
    };
    if !here.add() {
        here.say_gone();
    }
    let window = here.window;
    let _ = HERE.try_with(|place| *place.borrow_mut() = Some(here.clone()));
    let _ = started.send(Some(window as isize));

    let mut message = Message {
        window: null_mut(),
        message: 0,
        wparam: 0,
        lparam: 0,
        time: 0,
        at: Point::default(),
    };
    // SAFETY: there's room for one message, which Windows fills in and then reads again. It
    // answers 0 once the window is gone and -1 if something is wrong, and both end this.
    unsafe {
        while GetMessageW(&mut message, null_mut(), 0, 0) > 0 {
            TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
    // However the window went, the icon goes with it. If the app didn't ask for that, it has
    // to know: it's running where nobody can reach it.
    here.remove();
    if !here.leaving.load(Ordering::SeqCst) {
        here.say_gone();
    }
    let _ = HERE.try_with(|place| place.borrow_mut().take());
    let _ = ended.send(());
}

/// Makes the window that's never shown. `None` if Windows doesn't.
fn open(menu: Arc<Mutex<Menu>>, choices: Choices, leaving: Arc<AtomicBool>) -> Option<Rc<Here>> {
    let class_name = wide("SyncBridgeTray");
    let taskbar_made = wide("TaskbarCreated");
    // SAFETY: the names end with a zero and live until this returns, and Windows copies what it
    // keeps. The procedure is one that Windows can call. Nothing is asked of the window but to
    // exist: it has no size and is never shown.
    unsafe {
        let instance = GetModuleHandleW(null());
        let class = WindowClass {
            style: 0,
            procedure: Some(procedure),
            class_extra: 0,
            window_extra: 0,
            instance,
            icon: null_mut(),
            cursor: null_mut(),
            background: null_mut(),
            menu_name: null(),
            class_name: class_name.as_ptr(),
        };
        // If there's already such a kind of window, from an icon before this one, that's fine.
        RegisterClassW(&class);
        let window = CreateWindowExW(
            0,
            class_name.as_ptr(),
            null(),
            0,
            0,
            0,
            0,
            0,
            null_mut(),
            null_mut(),
            instance,
            null(),
        );
        if window.is_null() {
            return None;
        }
        let is_light = taskbar_is_light();
        Some(Rc::new(Here {
            window,
            choices,
            menu,
            taskbar_made: RegisterWindowMessageW(taskbar_made.as_ptr()),
            icon: Cell::new(draw(is_light)),
            is_light: Cell::new(is_light),
            is_menu_open: Cell::new(false),
            is_shown: Cell::new(false),
            has_said_gone: Cell::new(false),
            leaving,
        }))
    }
}

/// Without an answer it's dark, as the taskbar is on a Windows that never asked.
fn taskbar_is_light() -> bool {
    let light = Key::open(LOOK)
        .ok()
        .and_then(|key| key.number(LIGHT_TASKBAR));
    light == Some(1)
}

/// The icon in the colour that shows on the taskbar. Nothing if Windows can't make it.
fn draw(is_light: bool) -> Handle {
    if SHAPE.len() != SIDE * SIDE {
        return null_mut();
    }
    let ink = if is_light { ON_LIGHT } else { ON_DARK };
    let (pixels, mask) = (pixels(SHAPE, ink), mask(SHAPE, SIDE));
    // SAFETY: both are as long as an icon of this size with 32 bits for each pixel needs, and
    // Windows copies them before this returns.
    unsafe {
        CreateIcon(
            null_mut(),
            SIDE as i32,
            SIDE as i32,
            1,
            32,
            mask.as_ptr(),
            pixels.as_ptr(),
        )
    }
}

impl Here {
    /// What Windows is told about the icon. `flags` says which parts count.
    fn data(&self, flags: u32) -> IconData {
        IconData {
            size: size_of::<IconData>() as u32,
            window: self.window,
            id: ID,
            flags,
            message: FROM_ICON,
            icon: self.icon.get(),
            tip: wide_into("SyncBridge"),
            state: 0,
            state_mask: 0,
            info: [0; 256],
            version: 0,
            info_title: [0; 64],
            info_flags: 0,
            guid: [0; 4],
            balloon_icon: null_mut(),
        }
    }

    /// Says what the app handed over, if the icon is there to say it.
    fn say(&self) {
        let mut menu = self.menu.lock().unwrap_or_else(PoisonError::into_inner);
        let says = menu.says.take();
        drop(menu);
        let Some((title, words)) = says.filter(|_| self.is_shown.get()) else {
            return;
        };
        let mut data = self.data(HAS_WORDS);
        data.info_title = wide_into(&title);
        data.info = wide_into(&words);
        // SAFETY: the structure says how big it is, and Windows only reads it.
        unsafe { Shell_NotifyIconW(CHANGE, &data) };
    }

    fn tell(&self, what: u32, flags: u32) -> bool {
        let data = self.data(flags);
        // SAFETY: the structure says how big it is, and Windows only reads it.
        unsafe { Shell_NotifyIconW(what, &data) != 0 }
    }

    /// Puts the icon beside the clock. No if there's no taskbar to put it on.
    fn add(&self) -> bool {
        let is_shown = self.tell(ADD, HAS_MESSAGE | HAS_ICON | HAS_TIP);
        self.is_shown.set(is_shown);
        is_shown
    }

    /// Tells the app that the icon is gone, once, until it's back.
    fn say_gone(&self) {
        if !self.has_said_gone.replace(true) {
            self.choose(Choice::IconIsGone);
        }
    }

    /// Windows says that there's a new taskbar: after it logged someone in, or after it started
    /// the taskbar again. The icon has to be put there again.
    fn taskbar_is_back(&self) {
        if self.add() {
            self.has_said_gone.set(false);
            self.choose(Choice::IconIsBack);
        } else {
            self.say_gone();
        }
    }

    /// Some setting of Windows changed. If it was the taskbar's look, the icon follows.
    fn look_again(&self) {
        let is_light = taskbar_is_light();
        if is_light == self.is_light.get() {
            return;
        }
        let new = draw(is_light);
        // Better the wrong colour than no icon.
        if new.is_null() {
            return;
        }
        self.is_light.set(is_light);
        let old = self.icon.replace(new);
        self.tell(CHANGE, HAS_ICON);
        // SAFETY: it was made here, and the taskbar has the new one now.
        unsafe { DestroyIcon(old) };
    }

    /// Takes the icon away. It does no harm twice.
    fn remove(&self) {
        if self.is_shown.replace(false) {
            self.tell(REMOVE, 0);
        }
        let icon = self.icon.replace(null_mut());
        if !icon.is_null() {
            // SAFETY: it was made here, and nothing shows it any more.
            unsafe { DestroyIcon(icon) };
        }
    }

    /// The app wants the icon gone. Only then is the window destroyed, which ends the thread.
    fn leave(&self) {
        if self.leaving.load(Ordering::SeqCst) {
            // SAFETY: it's this thread's own window.
            unsafe { DestroyWindow(self.window) };
        }
    }

    /// Windows is logging the person off or shutting down, and ends this program right after.
    fn session_ends(&self) {
        self.remove();
        self.say_gone();
    }

    fn choose(&self, choice: Choice) {
        let _ = self.choices.unbounded_send(choice);
    }

    /// Something happened to the icon. Windows names it by the mouse button, also when it was
    /// done with the keyboard: Enter on the icon arrives as the right button, and so opens the
    /// menu, which has "Open SyncBridge".
    fn icon_says(&self, what: u32) {
        match what {
            LEFT_UP => {
                // The panel that opens for this gets the keyboard, and Windows only gives that
                // to a program that's in front. The click was on this window's icon, so it may
                // come to the front for it.
                // SAFETY: it's this thread's own window.
                unsafe { SetForegroundWindow(self.window) };
                self.choose(Choice::Panel);
            }
            RIGHT_UP => self.show_menu(),
            _ => {}
        }
    }

    /// Opens the menu at the pointer and waits until something is picked or it's closed.
    fn show_menu(&self) {
        if self.is_menu_open.replace(true) {
            return;
        }
        self.choose(Choice::MenuOpened);
        let menu = self.menu.lock().unwrap_or_else(PoisonError::into_inner);
        let lines = lines(&menu);
        drop(menu);
        let mut choices = Vec::new();
        // SAFETY: the menu is checked before it's used and destroyed before this returns, and
        // every piece of text ends with a zero and lives until Windows has copied it.
        let picked = unsafe {
            let menu = CreatePopupMenu();
            if menu.is_null() {
                self.is_menu_open.set(false);
                return;
            }
            for line in lines {
                match line {
                    Line::Says(words) => {
                        AppendMenuW(menu, WORDS | GREY, 0, in_menu(&words).as_ptr());
                    }
                    Line::Does(words, choice) => {
                        choices.push(choice);
                        // Lines count from one, because zero means that nothing was picked.
                        AppendMenuW(menu, WORDS, choices.len(), in_menu(words).as_ptr());
                    }
                    Line::Rule => {
                        AppendMenuW(menu, RULE, 0, null());
                    }
                }
            }
            let mut pointer = Point::default();
            GetCursorPos(&mut pointer);
            // Otherwise a click somewhere else wouldn't close the menu.
            SetForegroundWindow(self.window);
            let flags = EITHER_BUTTON | TELLS_NOBODY | RETURNS_PICK;
            let picked = TrackPopupMenu(menu, flags, pointer.x, pointer.y, 0, self.window, null());
            // Microsoft's own advice for a menu that belongs to an icon, so that it closes
            // properly the next time too.
            PostMessageW(self.window, NOTHING, 0, 0);
            DestroyMenu(menu);
            picked
        };
        self.is_menu_open.set(false);
        let picked = usize::try_from(picked)
            .ok()
            .and_then(|line| line.checked_sub(1));
        if let Some(choice) = picked.and_then(|line| choices.into_iter().nth(line)) {
            self.choose(choice);
        }
    }
}

/// Windows calls this with everything that happens to the window.
unsafe extern "system" fn procedure(
    window: Handle,
    message: u32,
    wparam: usize,
    lparam: isize,
) -> isize {
    match (message, here()) {
        (FROM_ICON, Some(here)) => here.icon_says(lparam as u32),
        (SETTING_CHANGED, Some(here)) => here.look_again(),
        // Any program can ask a window to close, and `taskkill` does. The icon is the only way
        // back to an app without a window, so this one isn't closed for the asking.
        (CLOSE, _) => {}
        (LEAVE, Some(here)) => here.leave(),
        (SAY, Some(here)) => here.say(),
        (SESSION_ENDS, Some(here)) if wparam != 0 => here.session_ends(),
        (DESTROYED, here) => {
            if let Some(here) = here {
                here.remove();
            }
            // SAFETY: takes a number, and ends the loop of the thread that the window is on.
            unsafe { PostQuitMessage(0) };
        }
        (message, Some(here)) if message == here.taskbar_made && message != 0 => {
            here.taskbar_is_back();
        }
        // SAFETY: this is what Windows wants done with everything else, with what it handed in.
        _ => return unsafe { DefWindowProcW(window, message, wparam, lparam) },
    }
    0
}

#[cfg(test)]
mod tests {
    use futures_channel::mpsc::unbounded;

    use super::*;

    fn menu(status: &str, is_controlled: bool, can_send: bool) -> Menu {
        Menu {
            status: status.into(),
            is_controlled,
            can_send,
            ring: RingLine::Hidden,
            says: None,
        }
    }

    fn ringing(ring: RingLine) -> Menu {
        Menu {
            ring,
            ..menu("Zoë’s phone is here", false, true)
        }
    }

    #[test]
    fn the_structures_are_as_big_as_windows_says() {
        // For 64 bits, from the sizes in Microsoft's own description of each.
        assert_eq!(size_of::<IconData>(), 976);
        assert_eq!(size_of::<Message>(), 48);
        assert_eq!(size_of::<WindowClass>(), 72);
        assert_eq!(size_of::<Point>(), 8);
        assert_eq!(size_of::<WhichIcon>(), 40);
        assert_eq!(std::mem::offset_of!(WhichIcon, id), 16);
        assert_eq!(size_of::<ScreenInfo>(), 40);
        assert_eq!(std::mem::offset_of!(ScreenInfo, free), 20);
        // Where the fields are that are filled in here.
        assert_eq!(std::mem::offset_of!(IconData, window), 8);
        assert_eq!(std::mem::offset_of!(IconData, message), 24);
        assert_eq!(std::mem::offset_of!(IconData, icon), 32);
        assert_eq!(std::mem::offset_of!(IconData, tip), 40);
        assert_eq!(std::mem::offset_of!(IconData, info), 304);
        assert_eq!(std::mem::offset_of!(IconData, balloon_icon), 968);
    }

    #[test]
    fn the_menu_has_the_same_lines_as_elsewhere() {
        use Line::{Does, Rule, Says};
        let rest = [
            Rule,
            Does("Open SyncBridge", Choice::Open),
            Does("Settings…", Choice::Settings),
            Rule,
            Does("Quit SyncBridge", Choice::Quit),
        ];
        // Without a phone.
        let mut expected = vec![Says("No phone yet".into())];
        expected.extend(rest.clone());
        assert_eq!(lines(&menu("No phone yet", false, false)), expected);
        // With one, which is in control.
        let mut expected = vec![
            Says("Zoë’s phone is controlling this computer".into()),
            Does("Stop the remote", Choice::StopRemote),
            Does("Send files…", Choice::SendFiles),
        ];
        expected.extend(rest);
        let status = "Zoë’s phone is controlling this computer";
        assert_eq!(lines(&menu(status, true, true)), expected);
    }

    #[test]
    fn the_line_about_ringing_keeps_its_place() {
        use Line::{Does, Says};
        let after_status = |ring| lines(&ringing(ring))[1..].to_vec();
        let send = Does("Send files…", Choice::SendFiles);
        let rest = lines(&menu("", false, false))[1..].to_vec();
        let with = |before: Vec<Line>| [before, rest.clone()].concat();
        // It's under "Send files…", where it can be picked or is grey.
        let can_ring = with(vec![send.clone(), Does("Ring my phone", Choice::Ring)]);
        assert_eq!(after_status(RingLine::CanRing), can_ring);
        let dimmed = with(vec![send.clone(), Says("Ring my phone".into())]);
        assert_eq!(after_status(RingLine::Dimmed), dimmed);
        // While it rings, the way to stop it comes first.
        let stops = with(vec![Does("Stop ringing", Choice::StopRing), send.clone()]);
        assert_eq!(after_status(RingLine::Ringing), stops);
        assert_eq!(after_status(RingLine::Hidden), with(vec![send]));
    }

    #[test]
    fn a_name_cannot_underline_a_letter_of_the_menu() {
        assert_eq!(
            in_menu("Tom & Jerry’s phone is here"),
            wide("Tom && Jerry’s phone is here")
        );
        assert_eq!(in_menu("Send files…"), wide("Send files…"));
    }

    #[test]
    fn the_icon_is_drawn_in_the_colour_that_shows() {
        assert_eq!(SHAPE.len(), SIDE * SIDE);
        let drawn = pixels(&[0, 128, 255], ON_LIGHT);
        // Blue, green, red and how solid, for each pixel.
        assert_eq!(
            drawn,
            [
                0x1A, 0x1A, 0x1A, 0, 0x1A, 0x1A, 0x1A, 128, 0x1A, 0x1A, 0x1A, 255
            ]
        );
        assert_eq!(pixels(SHAPE, ON_DARK).len(), SIDE * SIDE * 4);
        assert_eq!(pixels(&[9], [1, 2, 3]), [3, 2, 1, 9]);
    }

    #[test]
    fn the_mask_marks_what_is_see_through() {
        // Three across and three down: the middle of the first row and the ends of the second
        // are drawn, and nothing of the third. Each row takes two bytes, and the bits count from
        // the left.
        let shape = [0, 255, 0, 9, 0, 1, 0, 0, 0];
        assert_eq!(
            mask(&shape, 3),
            [0b1010_0000, 0, 0b0100_0000, 0, 0b1110_0000, 0]
        );
        // 36 across needs 48 bits for each row.
        assert_eq!(mask(SHAPE, SIDE).len(), 6 * SIDE);
        // The corners of the real one are empty, and its top edge isn't.
        let real = mask(SHAPE, SIDE);
        assert_eq!(real[0] & 0x80, 0x80);
        assert_eq!(real[3 * 6 + 2] & 0x80, 0);
    }

    /// The window as its thread knows it, with something else in Windows' place. `leaving` says
    /// that the app wants the icon gone.
    #[cfg(not(windows))]
    fn window(
        menu: Menu,
        leaving: bool,
    ) -> (Handle, futures_channel::mpsc::UnboundedReceiver<Choice>) {
        let (choices, heard) = unbounded();
        let window = 7 as Handle;
        let here = Rc::new(Here {
            window,
            choices,
            menu: Arc::new(Mutex::new(menu)),
            taskbar_made: 0xC123,
            icon: Cell::new(null_mut()),
            is_light: Cell::new(false),
            is_menu_open: Cell::new(false),
            is_shown: Cell::new(true),
            has_said_gone: Cell::new(false),
            leaving: Arc::new(AtomicBool::new(leaving)),
        });
        HERE.with(|place| *place.borrow_mut() = Some(here));
        (window, heard)
    }

    /// What the app hears when Windows tells the window something about its icon. A pick from
    /// the menu can be set beforehand.
    #[cfg(not(windows))]
    fn told(what: u32, menu: Menu, picks: i32) -> Vec<Choice> {
        use crate::windows::pretend;

        let (window, mut heard) = window(menu, false);
        pretend::pick_from_menu(picks);
        // SAFETY: it's the procedure itself, with a message as Windows would send it.
        let answer = unsafe { procedure(window, FROM_ICON, ID as usize, what as isize) };
        assert_eq!(answer, 0);
        HERE.with(|place| place.borrow_mut().take());
        std::iter::from_fn(|| heard.try_recv().ok()).collect()
    }

    /// What the app hears when the window is told something else, and whether that destroyed
    /// the window.
    #[cfg(not(windows))]
    fn hears(message: u32, wparam: usize, leaving: bool) -> (Vec<Choice>, bool) {
        use crate::windows::pretend;

        let (window, mut heard) = window(menu("No phone yet", false, false), leaving);
        let before = pretend::destroyed();
        // SAFETY: it's the procedure itself, with a message as Windows would send it.
        let answer = unsafe { procedure(window, message, wparam, 0) };
        assert_eq!(answer, 0);
        HERE.with(|place| place.borrow_mut().take());
        let heard = std::iter::from_fn(|| heard.try_recv().ok()).collect();
        (heard, pretend::destroyed() > before)
    }

    #[test]
    fn only_a_place_that_makes_sense_is_one() {
        let (icon, whole, free) = (
            [1800, 1040, 1824, 1064],
            [0, 0, 1920, 1080],
            [0, 0, 1920, 1032],
        );
        let found = place(0x7000, icon, whole, free);
        assert_eq!(
            found.map(|place| (place.screen, place.icon)),
            Some((0x7000, icon))
        );
        // No screen, an icon with nothing to it, a screen with nothing left free.
        assert_eq!(place(0, icon, whole, free), None);
        assert_eq!(place(0x7000, [5, 5, 5, 9], whole, free), None);
        assert_eq!(place(0x7000, icon, whole, [0, 0, 0, 0]), None);
    }

    /// With something in Windows' place that has two screens, each with a taskbar of 48 pixels
    /// at its bottom, and that says where the icon is when it's told to.
    #[cfg(not(windows))]
    #[test]
    fn asks_windows_where_the_icon_is() {
        use crate::windows::pretend;

        let tray = Tray {
            window: 7,
            menu: Arc::new(Mutex::new(menu("No phone yet", false, false))),
            leaving: Arc::new(AtomicBool::new(false)),
            ended: channel().1,
        };
        // Windows doesn't say, as for an icon behind the arrow.
        pretend::set_icon(None);
        assert_eq!(tray.above_place(), None);
        // Beside the clock of the second screen.
        pretend::set_icon(Some([3700, 1340, 3724, 1364]));
        let expected = TrayPlace {
            screen: 0x7001,
            icon: [3700, 1340, 3724, 1364],
            whole: [1920, 300, 3840, 1380],
            free: [1920, 300, 3840, 1332],
        };
        assert_eq!(tray.above_place(), Some(expected));
        // On no screen at all.
        pretend::set_icon(Some([9000, 9000, 9024, 9024]));
        assert_eq!(tray.above_place(), None);
        pretend::set_icon(None);
        // Its thread is over, so there's no icon to say anything, and nothing is posted.
        assert!(!tray.say("SyncBridge is still running", "It’s here"));
    }

    #[cfg(not(windows))]
    #[test]
    fn the_icon_says_what_the_app_hands_it_once() {
        use crate::windows::pretend;

        let mut says = menu("No phone yet", false, false);
        says.says = Some((
            "SyncBridge is still running".into(),
            "Click this icon".into(),
        ));
        let (window, _heard) = window(says, false);
        // SAFETY: it's the procedure itself, with the app's own message.
        assert_eq!(unsafe { procedure(window, SAY, 0, 0) }, 0);
        let said = pretend::said();
        let expected = (
            "SyncBridge is still running".to_owned(),
            "Click this icon".to_owned(),
        );
        assert_eq!(said, Some(expected));
        // It was said, and isn't kept to be said again.
        assert!(here().unwrap().menu.lock().unwrap().says.is_none());
        HERE.with(|place| place.borrow_mut().take());
    }

    #[cfg(not(windows))]
    #[test]
    fn nothing_from_outside_closes_the_window() {
        // What `taskkill` and any other program can send.
        assert_eq!(hears(CLOSE, 0, false), (vec![], false));
        // The app's own word for it, from someone else: it doesn't count without the app.
        assert_eq!(hears(LEAVE, 0, false), (vec![], false));
        // The app itself wants the icon gone.
        assert_eq!(hears(LEAVE, 0, true), (vec![], true));
        // And while it does, another program's request still isn't what closes it.
        assert_eq!(hears(CLOSE, 0, true), (vec![], false));
    }

    #[cfg(not(windows))]
    #[test]
    fn the_app_hears_when_windows_ends_the_session() {
        assert_eq!(
            hears(SESSION_ENDS, 1, false),
            (vec![Choice::IconIsGone], false)
        );
        // Windows only asked around, and someone said no.
        assert_eq!(hears(SESSION_ENDS, 0, false), (vec![], false));
    }

    #[cfg(not(windows))]
    #[test]
    fn the_app_hears_once_that_the_icon_is_gone_and_again_when_it_is_back() {
        let (_, mut heard) = window(menu("No phone yet", false, false), false);
        let here = here().unwrap();
        here.say_gone();
        here.say_gone();
        // Windows made a new taskbar, and the icon is on it.
        here.taskbar_is_back();
        here.say_gone();
        HERE.with(|place| place.borrow_mut().take());
        let heard: Vec<Choice> = std::iter::from_fn(|| heard.try_recv().ok()).collect();
        let expected = [Choice::IconIsGone, Choice::IconIsBack, Choice::IconIsGone];
        assert_eq!(heard, expected);
    }

    #[cfg(not(windows))]
    #[test]
    fn a_click_opens_the_window_and_the_other_button_the_menu() {
        use Choice::MenuOpened;

        let with_phone = || menu("Zoë’s phone is here", false, true);
        // A plain click is for the panel.
        assert_eq!(told(LEFT_UP, with_phone(), 0), [Choice::Panel]);
        // The menu was opened, and closed without a pick.
        assert_eq!(told(RIGHT_UP, with_phone(), 0), [MenuOpened]);
        // Its lines count from one, without the grey one and the rules.
        let picked = |menu, line| told(RIGHT_UP, menu, line)[1..].to_vec();
        assert_eq!(picked(with_phone(), 1), [Choice::SendFiles]);
        assert_eq!(picked(with_phone(), 2), [Choice::Open]);
        assert_eq!(picked(with_phone(), 3), [Choice::Settings]);
        assert_eq!(picked(with_phone(), 4), [Choice::Quit]);
        assert_eq!(picked(with_phone(), 5), []);
        assert_eq!(
            picked(menu("No phone yet", false, false), 3),
            [Choice::Quit]
        );
        let controlled = menu("Zoë’s phone is controlling this computer", true, true);
        assert_eq!(picked(controlled, 1), [Choice::StopRemote]);
        // A grey "Ring my phone" has no number, so the lines after it keep theirs.
        assert_eq!(picked(ringing(RingLine::CanRing), 2), [Choice::Ring]);
        assert_eq!(picked(ringing(RingLine::Dimmed), 2), [Choice::Open]);
        assert_eq!(picked(ringing(RingLine::Ringing), 1), [Choice::StopRing]);
        // The pointer only passed over it (`WM_MOUSEMOVE`).
        assert_eq!(told(0x0200, with_phone(), 1), []);
    }

    #[cfg(not(windows))]
    #[test]
    fn the_icon_comes_and_goes_with_its_thread() {
        let (choices, mut heard) = unbounded();
        let tray = Tray::new(choices).expect("the pretend Windows makes a window");
        tray.set_status("No phone yet");
        tray.set_can_send(true);
        tray.set_controlled(false);
        tray.set_ring(RingLine::CanRing);
        tray.set_can_offer_link(Some(true));
        assert_eq!(tray.icon_place(), None);
        // What stands in for Windows ends the thread at once, as if something had taken the
        // window away. The app didn't ask for that, so it hears that the icon is gone.
        let started = std::time::Instant::now();
        let heard = loop {
            match heard.try_recv() {
                Ok(choice) => break Some(choice),
                Err(_) if started.elapsed() > Duration::from_secs(5) => break None,
                Err(_) => std::thread::sleep(Duration::from_millis(5)),
            }
        };
        assert_eq!(heard, Some(Choice::IconIsGone));
        // Wait until the thread is over, which is a moment after it said so.
        while !matches!(tray.ended.try_recv(), Err(TryRecvError::Disconnected))
            && started.elapsed() < Duration::from_secs(5)
        {
            std::thread::sleep(Duration::from_millis(5));
        }
        // Its window is gone, so nothing is sent to the number it had.
        let before = crate::windows::pretend::posted();
        drop(tray);
        assert_eq!(crate::windows::pretend::posted(), before);
    }
}
