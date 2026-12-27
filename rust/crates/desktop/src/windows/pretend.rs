//! Stands in for Windows in the tests on other systems, so that everything written for Windows
//! is at least compiled there and tried against something. Each function has the name Windows
//! gives it, and does what Microsoft's description of it says, as far as the tests need it.
//!
//! It reads and writes the structures by counting bytes itself, and not through the declarations
//! it's there to try. So a structure that's laid out wrong shows up as a test that fails.
//!
//! What it keeps, it keeps for each thread by itself: tests run side by side.

#![allow(non_snake_case, clippy::missing_safety_doc)]

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::ffi::c_void;

use super::{Bool, Handle};

/// What `SendInput` was handed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sent {
    Mouse {
        flags: u32,
        x: i32,
        y: i32,
        wheel: i32,
    },
    Key {
        key: u16,
        scan: u16,
        flags: u32,
    },
}

/// A key's values by their names in small letters: what kind each is, and its bytes.
type Values = HashMap<String, (u32, Vec<u8>)>;

thread_local! {
    /// The registry: keys by their paths in small letters.
    static REGISTRY: RefCell<HashMap<String, Values>> = RefCell::new(HashMap::new());
    /// The keys that are open. A handle is one more than its place in here.
    static OPEN: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    static INPUTS: RefCell<Vec<Sent>> = const { RefCell::new(Vec::new()) };
    static POINTER: Cell<(i32, i32)> = const { Cell::new((0, 0)) };
    static DPI: Cell<u32> = const { Cell::new(96) };
    /// What the desktop that takes what's typed is called. `None` if it can't be opened.
    static DESKTOP: RefCell<Option<String>> = RefCell::new(Some("Default".into()));
    static PICK: Cell<i32> = const { Cell::new(0) };
    /// How many windows were destroyed, and how many messages were posted.
    static DESTROYED: Cell<u32> = const { Cell::new(0) };
    static POSTED: Cell<u32> = const { Cell::new(0) };
    /// Where the icon beside the clock is, if Windows says, and what it last said.
    static ICON_AT: Cell<Option<[i32; 4]>> = const { Cell::new(None) };
    static SAID: RefCell<Option<(String, String)>> = const { RefCell::new(None) };
    /// Where this thread's windows are.
    static WINDOWS: RefCell<Vec<[i32; 4]>> = const { RefCell::new(Vec::new()) };
    /// The clipboard: how often it has changed, and the kinds of thing on it by their names.
    static COPIED: RefCell<(u32, Vec<String>)> = const { RefCell::new((1, Vec::new())) };
}

/// Two screens side by side, the second a little lower: left, top, right and bottom of each.
const SCREENS: [[i32; 4]; 2] = [[0, 0, 1920, 1080], [1920, 300, 3840, 1380]];

/// Puts a value into the registry, as another program would have.
pub fn put(path: &str, name: &str, kind: u32, data: &[u8]) {
    REGISTRY.with_borrow_mut(|registry| {
        let key = registry.entry(path.to_lowercase()).or_default();
        key.insert(name.to_lowercase(), (kind, data.to_vec()));
    });
}

pub fn inputs() -> Vec<Sent> {
    INPUTS.with_borrow(Clone::clone)
}

pub fn forget_inputs() {
    INPUTS.with_borrow_mut(Vec::clear);
}

/// Where the pointer is, in pixels.
pub fn set_pointer(x: i32, y: i32) {
    POINTER.set((x, y));
}

/// How many dots Windows counts in an inch. 96 is nothing enlarged.
pub fn set_dpi(dpi: u32) {
    DPI.set(dpi);
}

/// Which desktop takes what's typed: "Default" is the one people work on. `None` can't be
/// opened, as behind the lock.
pub fn set_desktop(name: Option<&str>) {
    DESKTOP.set(name.map(str::to_owned));
}

/// Something was copied: the clipboard has changed `count` times now, and holds these kinds of
/// thing, by their names.
pub fn copy(count: u32, kinds: &[&str]) {
    COPIED.set((
        count,
        kinds.iter().map(|kind| kind.to_lowercase()).collect(),
    ));
}

/// The number that a kind of thing on the clipboard has, which is the same for the same name in
/// every thread, as it is in every program on Windows.
fn kind_number(name: &str) -> u32 {
    let hash = name.bytes().fold(0x811C_9DC5_u32, |hash, byte| {
        (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193)
    });
    0xC000 | (hash & 0x3FFF)
}

/// Where the icon beside the clock is. `None` if Windows doesn't say, as for one behind the arrow.
pub fn set_icon(place: Option<[i32; 4]>) {
    ICON_AT.set(place);
}

/// The headline and the sentence that the icon last said.
pub fn said() -> Option<(String, String)> {
    SAID.with_borrow(Clone::clone)
}

/// This thread's windows, by where each one is.
pub fn set_windows(places: &[[i32; 4]]) {
    WINDOWS.set(places.to_vec());
}

pub fn windows() -> Vec<[i32; 4]> {
    WINDOWS.with_borrow(Clone::clone)
}

/// The screen that a place is on: the one with its middle on it.
fn screen_of([left, top, right, bottom]: [i32; 4]) -> Option<usize> {
    let (x, y) = ((left + right) / 2, (top + bottom) / 2);
    SCREENS.iter().position(|screen| {
        (screen[0]..screen[2]).contains(&x) && (screen[1]..screen[3]).contains(&y)
    })
}

/// How many windows this thread has destroyed, and how many messages it has posted.
pub fn destroyed() -> u32 {
    DESTROYED.get()
}

pub fn posted() -> u32 {
    POSTED.get()
}

/// Which line the next menu answers with. Zero is none.
pub fn pick_from_menu(line: i32) {
    PICK.set(line);
}

/// The text behind a pointer, up to its zero, in small letters.
unsafe fn text(from: *const u16) -> String {
    let mut units = Vec::new();
    // SAFETY: whoever calls a function of Windows with text ends it with a zero.
    unsafe {
        let mut at = from;
        while !at.is_null() && *at != 0 {
            units.push(*at);
            at = at.add(1);
        }
    }
    String::from_utf16_lossy(&units).to_lowercase()
}

fn handle(number: usize) -> Handle {
    std::ptr::without_provenance_mut(number)
}

fn open(path: String) -> Handle {
    OPEN.with_borrow_mut(|open| {
        open.push(path);
        handle(open.len())
    })
}

fn path_of(key: Handle) -> Option<String> {
    OPEN.with_borrow(|open| open.get((key as usize).checked_sub(1)?).cloned())
}

// SAFETY, for all that follow: each is only called by the code under test, with what Windows'
// own function of that name takes: text that ends with a zero, and places with as much room
// as that function writes.

#[unsafe(no_mangle)]
pub unsafe extern "system" fn RegOpenKeyExW(
    _: Handle,
    path: *const u16,
    _: u32,
    _: u32,
    opened: *mut Handle,
) -> u32 {
    let path = unsafe { text(path) };
    if !REGISTRY.with_borrow(|registry| registry.contains_key(&path)) {
        return 2;
    }
    unsafe { *opened = open(path) };
    0
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn RegCreateKeyExW(
    _: Handle,
    path: *const u16,
    _: u32,
    _: *const u16,
    _: u32,
    _: u32,
    _: *const c_void,
    opened: *mut Handle,
    _: *mut u32,
) -> u32 {
    let path = unsafe { text(path) };
    REGISTRY.with_borrow_mut(|registry| {
        registry.entry(path.clone()).or_default();
    });
    unsafe { *opened = open(path) };
    0
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn RegQueryValueExW(
    key: Handle,
    name: *const u16,
    _: *const u32,
    kind: *mut u32,
    data: *mut u8,
    length: *mut u32,
) -> u32 {
    let name = unsafe { text(name) };
    let found = path_of(key)
        .and_then(|path| REGISTRY.with_borrow(|registry| registry.get(&path)?.get(&name).cloned()));
    let Some((its_kind, bytes)) = found else {
        return 2;
    };
    unsafe {
        let room = *length as usize;
        *length = bytes.len() as u32;
        if !kind.is_null() {
            *kind = its_kind;
        }
        if data.is_null() {
            return 0;
        }
        if room < bytes.len() {
            return 234;
        }
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), data, bytes.len());
    }
    0
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn RegSetValueExW(
    key: Handle,
    name: *const u16,
    _: u32,
    kind: u32,
    data: *const u8,
    length: u32,
) -> u32 {
    let name = unsafe { text(name) };
    let bytes = unsafe { std::slice::from_raw_parts(data, length as usize) }.to_vec();
    let Some(path) = path_of(key) else {
        return 6;
    };
    REGISTRY.with_borrow_mut(|registry| {
        registry
            .entry(path)
            .or_default()
            .insert(name, (kind, bytes));
    });
    0
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn RegDeleteValueW(key: Handle, name: *const u16) -> u32 {
    let name = unsafe { text(name) };
    let was_there = path_of(key).is_some_and(|path| {
        REGISTRY.with_borrow_mut(|registry| {
            registry
                .get_mut(&path)
                .is_some_and(|values| values.remove(&name).is_some())
        })
    });
    if was_there { 0 } else { 2 }
}

#[unsafe(no_mangle)]
pub extern "system" fn RegCloseKey(_: Handle) -> u32 {
    0
}

/// 16 GB, of which 6 are free. Only if it's told the right size.
#[unsafe(no_mangle)]
pub unsafe extern "system" fn GlobalMemoryStatusEx(memory: *mut u8) -> Bool {
    unsafe {
        if memory.cast::<u32>().read_unaligned() != 64 {
            return 0;
        }
        memory.add(8).cast::<u64>().write_unaligned(16 << 30);
        memory.add(16).cast::<u64>().write_unaligned(6 << 30);
    }
    1
}

/// On mains, charging, at 72%.
#[unsafe(no_mangle)]
pub unsafe extern "system" fn GetSystemPowerStatus(power: *mut u8) -> Bool {
    unsafe {
        power.write(1);
        power.add(1).write(8);
        power.add(2).write(72);
    }
    1
}

/// A disk of 500 GB, of which 200 are free.
#[unsafe(no_mangle)]
pub unsafe extern "system" fn GetDiskFreeSpaceExW(
    folder: *const u16,
    free_for_this_person: *mut u64,
    all: *mut u64,
    free: *mut u64,
) -> Bool {
    if unsafe { text(folder) }.is_empty() {
        return 0;
    }
    unsafe {
        *free_for_this_person = 200 << 30;
        *all = 500 << 30;
        if !free.is_null() {
            *free = 210 << 30;
        }
    }
    1
}

/// On for an hour.
#[unsafe(no_mangle)]
pub extern "system" fn GetTickCount64() -> u64 {
    3_600_000
}

/// Windows 11. Only if it's told the right size.
#[unsafe(no_mangle)]
pub unsafe extern "system" fn RtlGetVersion(version: *mut u32) -> i32 {
    unsafe {
        if version.read_unaligned() != 276 {
            return -1;
        }
        version.add(1).write_unaligned(10);
        version.add(2).write_unaligned(0);
        version.add(3).write_unaligned(26100);
    }
    0
}

#[unsafe(no_mangle)]
pub extern "system" fn GetModuleHandleW(_: *const u16) -> Handle {
    handle(0x40_0000)
}

#[unsafe(no_mangle)]
pub extern "system" fn RegisterClassW(_: *const c_void) -> u16 {
    0xC001
}

#[unsafe(no_mangle)]
pub extern "system" fn CreateWindowExW(
    _: u32,
    _: *const u16,
    _: *const u16,
    _: u32,
    _: i32,
    _: i32,
    _: i32,
    _: i32,
    _: Handle,
    _: Handle,
    _: Handle,
    _: *const c_void,
) -> Handle {
    handle(0x10)
}

#[unsafe(no_mangle)]
pub extern "system" fn DefWindowProcW(_: Handle, _: u32, _: usize, _: isize) -> isize {
    0
}

/// As if the window were closed right away.
#[unsafe(no_mangle)]
pub extern "system" fn GetMessageW(_: *mut c_void, _: Handle, _: u32, _: u32) -> Bool {
    0
}

#[unsafe(no_mangle)]
pub extern "system" fn TranslateMessage(_: *const c_void) -> Bool {
    0
}

#[unsafe(no_mangle)]
pub extern "system" fn DispatchMessageW(_: *const c_void) -> isize {
    0
}

#[unsafe(no_mangle)]
pub extern "system" fn PostMessageW(_: Handle, _: u32, _: usize, _: isize) -> Bool {
    POSTED.set(POSTED.get() + 1);
    1
}

#[unsafe(no_mangle)]
pub extern "system" fn DestroyWindow(_: Handle) -> Bool {
    DESTROYED.set(DESTROYED.get() + 1);
    1
}

#[unsafe(no_mangle)]
pub extern "system" fn PostQuitMessage(_: i32) {}

#[unsafe(no_mangle)]
pub extern "system" fn RegisterWindowMessageW(_: *const u16) -> u32 {
    0xC0DE
}

#[unsafe(no_mangle)]
pub extern "system" fn CreatePopupMenu() -> Handle {
    handle(0x20)
}

#[unsafe(no_mangle)]
pub extern "system" fn AppendMenuW(_: Handle, _: u32, _: usize, _: *const u16) -> Bool {
    1
}

/// Answers with the line that a test picked beforehand.
#[unsafe(no_mangle)]
pub extern "system" fn TrackPopupMenu(
    _: Handle,
    _: u32,
    _: i32,
    _: i32,
    _: i32,
    _: Handle,
    _: *const c_void,
) -> Bool {
    PICK.get()
}

#[unsafe(no_mangle)]
pub extern "system" fn DestroyMenu(_: Handle) -> Bool {
    1
}

#[unsafe(no_mangle)]
pub extern "system" fn SetForegroundWindow(_: Handle) -> Bool {
    1
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn GetCursorPos(at: *mut i32) -> Bool {
    let (x, y) = POINTER.get();
    unsafe {
        at.write_unaligned(x);
        at.add(1).write_unaligned(y);
    }
    1
}

#[unsafe(no_mangle)]
pub extern "system" fn CreateIcon(
    _: Handle,
    _: i32,
    _: i32,
    _: u8,
    _: u8,
    _: *const u8,
    _: *const u8,
) -> Handle {
    handle(0x30)
}

#[unsafe(no_mangle)]
pub extern "system" fn DestroyIcon(_: Handle) -> Bool {
    1
}

/// Only if it's told the right size, as Windows wants it for 64 bits. What the icon is to say
/// is kept: the sentence starts 304 bytes in and its headline 820, and the flags are at 20.
#[unsafe(no_mangle)]
pub unsafe extern "system" fn Shell_NotifyIconW(_: u32, data: *const u32) -> Bool {
    unsafe {
        if data.read_unaligned() != 976 {
            return 0;
        }
        let bytes = data.cast::<u8>();
        if bytes.add(20).cast::<u32>().read_unaligned() & 0x10 != 0 {
            let read = |at: usize, room: usize| {
                let units = std::slice::from_raw_parts(bytes.add(at).cast::<u16>(), room);
                let end = units.iter().position(|unit| *unit == 0).unwrap_or(room);
                String::from_utf16_lossy(&units[..end])
            };
            SAID.set(Some((read(820, 64), read(304, 256))));
        }
    }
    1
}

/// Where the icon is. Only if it's told the right size, and only while Windows says.
#[unsafe(no_mangle)]
pub unsafe extern "system" fn Shell_NotifyIconGetRect(
    icon: *const u32,
    place: *mut [i32; 4],
) -> i32 {
    const FAILED: i32 = 0x8000_4005_u32 as i32;
    match ICON_AT.get() {
        Some(at) if unsafe { icon.read_unaligned() } == 40 => {
            unsafe { *place = at };
            0
        }
        _ => FAILED,
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn MonitorFromRect(place: *const [i32; 4], _: u32) -> Handle {
    match screen_of(unsafe { *place }) {
        Some(screen) => handle(0x7000 + screen),
        None => handle(0),
    }
}

/// The screen, and the same without a taskbar of 48 pixels at its bottom. Only if it's told the
/// right size.
#[unsafe(no_mangle)]
pub unsafe extern "system" fn GetMonitorInfoW(screen: Handle, about: *mut i32) -> Bool {
    let Some(whole) = (screen as usize)
        .checked_sub(0x7000)
        .and_then(|screen| SCREENS.get(screen))
    else {
        return 0;
    };
    unsafe {
        if about.read_unaligned() != 40 {
            return 0;
        }
        for (at, edge) in whole.iter().enumerate() {
            about.add(1 + at).write_unaligned(*edge);
            about.add(5 + at).write_unaligned(*edge);
        }
        about.add(8).write_unaligned(whole[3] - 48);
    }
    1
}

#[unsafe(no_mangle)]
pub extern "system" fn GetCurrentThreadId() -> u32 {
    1
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn EnumThreadWindows(
    _: u32,
    each: Option<unsafe extern "system" fn(Handle, isize) -> Bool>,
    handed_in: isize,
) -> Bool {
    let Some(each) = each else {
        return 0;
    };
    for window in 0..WINDOWS.with_borrow(Vec::len) {
        if unsafe { each(handle(0x100 + window), handed_in) } == 0 {
            break;
        }
    }
    1
}

#[unsafe(no_mangle)]
pub extern "system" fn IsWindowVisible(_: Handle) -> Bool {
    1
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn GetWindowRect(window: Handle, place: *mut [i32; 4]) -> Bool {
    let at = (window as usize).checked_sub(0x100);
    match at.and_then(|at| WINDOWS.with_borrow(|windows| windows.get(at).copied())) {
        Some(at) => {
            unsafe { *place = at };
            1
        }
        None => 0,
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn GetDpiForWindow(_: Handle) -> u32 {
    DPI.get()
}

#[unsafe(no_mangle)]
pub extern "system" fn SetWindowPos(
    window: Handle,
    _: Handle,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    _: u32,
) -> Bool {
    let Some(at) = (window as usize).checked_sub(0x100) else {
        return 0;
    };
    WINDOWS.with_borrow_mut(|windows| match windows.get_mut(at) {
        Some(place) => {
            *place = [x, y, x + width, y + height];
            1
        }
        None => 0,
    })
}

/// Keeps what it's handed. Only if each one is said to be as big as Windows makes it.
#[unsafe(no_mangle)]
pub unsafe extern "system" fn SendInput(count: u32, inputs: *const u8, size_of_one: i32) -> u32 {
    if size_of_one != 40 {
        return 0;
    }
    for index in 0..count as usize {
        // The kind comes first, and what it is starts 8 bytes in.
        let sent = unsafe {
            let input = inputs.add(index * 40);
            let what = input.add(8);
            let number = |at: usize| what.add(at).cast::<u32>().read_unaligned();
            match input.cast::<u32>().read_unaligned() {
                0 => Sent::Mouse {
                    x: number(0) as i32,
                    y: number(4) as i32,
                    wheel: number(8) as i32,
                    flags: number(12),
                },
                _ => Sent::Key {
                    key: what.cast::<u16>().read_unaligned(),
                    scan: what.add(2).cast::<u16>().read_unaligned(),
                    flags: number(4),
                },
            }
        };
        INPUTS.with_borrow_mut(|inputs| inputs.push(sent));
    }
    count
}

/// Where all screens together start, and how big they are.
#[unsafe(no_mangle)]
pub extern "system" fn GetSystemMetrics(which: i32) -> i32 {
    let [first, second] = SCREENS;
    match which {
        76 => first[0].min(second[0]),
        77 => first[1].min(second[1]),
        78 => first[2].max(second[2]) - first[0].min(second[0]),
        79 => first[3].max(second[3]) - first[1].min(second[1]),
        _ => 0,
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn GetAsyncKeyState(_: i32) -> i16 {
    0
}

#[unsafe(no_mangle)]
pub extern "system" fn GetDoubleClickTime() -> u32 {
    500
}

#[unsafe(no_mangle)]
pub extern "system" fn GetDpiForSystem() -> u32 {
    DPI.get()
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn EnumDisplayMonitors(
    _: Handle,
    _: *const c_void,
    each: Option<unsafe extern "system" fn(Handle, Handle, *mut [i32; 4], isize) -> Bool>,
    handed_in: isize,
) -> Bool {
    let Some(each) = each else {
        return 0;
    };
    for mut screen in SCREENS {
        let goes_on = unsafe { each(handle(0x50), handle(0), &mut screen, handed_in) };
        if goes_on == 0 {
            break;
        }
    }
    1
}

/// Nothing while the lock is in front.
#[unsafe(no_mangle)]
pub extern "system" fn OpenInputDesktop(_: u32, _: Bool, _: u32) -> Handle {
    if DESKTOP.with_borrow(Option::is_some) {
        handle(0x60)
    } else {
        handle(0)
    }
}

/// The desktop's name, with a zero at its end. As Microsoft describes it: how many bytes that
/// takes is always written, and the name only if there's room for all of it.
#[unsafe(no_mangle)]
pub unsafe extern "system" fn GetUserObjectInformationW(
    _: Handle,
    which: i32,
    answer: *mut c_void,
    room_in_bytes: u32,
    needed: *mut u32,
) -> Bool {
    let Some(name) = DESKTOP.with_borrow(Clone::clone).filter(|_| which == 2) else {
        return 0;
    };
    let units: Vec<u16> = name.encode_utf16().chain([0]).collect();
    let bytes = units.len() * 2;
    unsafe {
        *needed = bytes as u32;
        if bytes > room_in_bytes as usize {
            return 0;
        }
        std::ptr::copy_nonoverlapping(units.as_ptr(), answer.cast::<u16>(), units.len());
    }
    1
}

#[unsafe(no_mangle)]
pub extern "system" fn CloseDesktop(_: Handle) -> Bool {
    1
}

/// As long awake as the test has been running: nothing here sleeps.
#[unsafe(no_mangle)]
pub unsafe extern "system" fn QueryUnbiasedInterruptTime(awake: *mut u64) -> Bool {
    thread_local! {
        static STARTED: std::time::Instant = std::time::Instant::now();
    }
    if awake.is_null() {
        return 0;
    }
    let since = STARTED.with(std::time::Instant::elapsed);
    unsafe { *awake = (since.as_nanos() / 100) as u64 };
    1
}

#[unsafe(no_mangle)]
pub extern "system" fn GetClipboardSequenceNumber() -> u32 {
    COPIED.with_borrow(|copied| copied.0)
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn RegisterClipboardFormatW(name: *const u16) -> u32 {
    kind_number(&unsafe { text(name) })
}

#[unsafe(no_mangle)]
pub extern "system" fn IsClipboardFormatAvailable(kind: u32) -> Bool {
    let is_there =
        COPIED.with_borrow(|copied| copied.1.iter().any(|name| kind_number(name) == kind));
    Bool::from(is_there)
}

/// Windows shows its animations, which is the one thing that's asked here.
#[unsafe(no_mangle)]
pub unsafe extern "system" fn SystemParametersInfoW(
    what: u32,
    _: u32,
    answer: *mut c_void,
    _: u32,
) -> Bool {
    if what != 0x1042 {
        return 0;
    }
    unsafe { answer.cast::<Bool>().write_unaligned(1) };
    1
}
