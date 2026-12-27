//! What a computer with Windows says about itself, for `about.rs`: which Windows it is, how full
//! its memory and disk are, its battery and how long it's been on. Each is one question to
//! Windows, and none of them starts a program.

use std::mem::size_of;

use super::{Bool, wide};

/// `MEMORYSTATUSEX` from `sysinfoapi.h`.
#[repr(C)]
#[derive(Default)]
struct Memory {
    /// How big this is, which Windows wants to be told.
    length: u32,
    load: u32,
    all: u64,
    free: u64,
    all_page_file: u64,
    free_page_file: u64,
    all_virtual: u64,
    free_virtual: u64,
    free_extended: u64,
}

/// `SYSTEM_POWER_STATUS` from `winbase.h`.
#[repr(C)]
#[derive(Default)]
struct Power {
    on_mains: u8,
    battery: u8,
    percent: u8,
    saver: u8,
    seconds_left: u32,
    seconds_when_full: u32,
}

/// `OSVERSIONINFOW` from `winnt.h`.
#[repr(C)]
struct Version {
    /// How big this is, which Windows wants to be told.
    length: u32,
    major: u32,
    minor: u32,
    build: u32,
    platform: u32,
    service_pack: [u16; 128],
}

#[cfg_attr(windows, link(name = "kernel32"))]
unsafe extern "system" {
    fn GlobalMemoryStatusEx(memory: *mut Memory) -> Bool;
    fn GetSystemPowerStatus(power: *mut Power) -> Bool;
    fn GetDiskFreeSpaceExW(
        folder: *const u16,
        free_for_this_person: *mut u64,
        all: *mut u64,
        free: *mut u64,
    ) -> Bool;
    fn GetTickCount64() -> u64;
}

#[cfg_attr(windows, link(name = "ntdll"))]
unsafe extern "system" {
    /// Unlike `GetVersionEx`, this one says the truth to every program. What comes back is zero
    /// when it worked.
    fn RtlGetVersion(version: *mut Version) -> i32;
}

/// `BATTERY_FLAG_CHARGING`, `BATTERY_FLAG_NO_BATTERY`, and what both the flags and the percentage
/// are when Windows doesn't know.
const CHARGING: u8 = 8;
const NO_BATTERY: u8 = 128;
const UNKNOWN: u8 = 255;

/// Like "Windows 11".
pub fn version() -> Option<String> {
    let mut version = Version {
        length: size_of::<Version>() as u32,
        major: 0,
        minor: 0,
        build: 0,
        platform: 0,
        service_pack: [0; 128],
    };
    // SAFETY: it's told how much room there is, and writes no more than that.
    let status = unsafe { RtlGetVersion(&mut version) };
    (status == 0).then(|| name_of(version.major, version.minor, version.build))
}

/// Windows 11 still calls itself 10. It's told apart by how often Windows was built since.
fn name_of(major: u32, minor: u32, build: u32) -> String {
    match (major, minor) {
        (10, 0) if build >= 22000 => "Windows 11".into(),
        (10, 0) => "Windows 10".into(),
        (major, 0) => format!("Windows {major}"),
        (major, minor) => format!("Windows {major}.{minor}"),
    }
}

/// In use and all, in bytes.
pub fn memory() -> Option<(u64, u64)> {
    let mut memory = Memory {
        length: size_of::<Memory>() as u32,
        ..Memory::default()
    };
    // SAFETY: it's told how much room there is, and writes no more than that.
    let is_known = unsafe { GlobalMemoryStatusEx(&mut memory) } != 0;
    (is_known && memory.all != 0).then(|| (memory.all.saturating_sub(memory.free), memory.all))
}

/// Free and all, in bytes, of the disk that `folder` is on. Free is what this person may still
/// use, which can be less than what's free on the disk.
pub fn disk(folder: &str) -> Option<(u64, u64)> {
    let folder = wide(folder);
    let (mut free, mut all) = (0, 0);
    // SAFETY: the folder's name ends with a zero, there's a place for each of the two numbers,
    // and Windows takes nothing for the third.
    let is_known =
        unsafe { GetDiskFreeSpaceExW(folder.as_ptr(), &mut free, &mut all, std::ptr::null_mut()) }
            != 0;
    (is_known && all != 0 && free <= all).then_some((free, all))
}

/// How full the battery is, and whether it's charging. `None` on a computer without one.
pub fn battery() -> Option<(u8, bool)> {
    let mut power = Power::default();
    // SAFETY: there's room for what Windows writes.
    let is_known = unsafe { GetSystemPowerStatus(&mut power) } != 0;
    is_known
        .then(|| battery_from(power.battery, power.percent))
        .flatten()
}

fn battery_from(flags: u8, percent: u8) -> Option<(u8, bool)> {
    let has_battery = flags != UNKNOWN && flags & NO_BATTERY == 0 && percent != UNKNOWN;
    has_battery.then(|| (percent.min(100), flags & CHARGING != 0))
}

/// How long Windows has been on, in seconds.
pub fn uptime() -> u64 {
    // SAFETY: takes nothing and returns milliseconds.
    unsafe { GetTickCount64() / 1000 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_structures_are_as_big_as_windows_says() {
        // From the sizes in Microsoft's own description of each.
        assert_eq!(size_of::<Memory>(), 64);
        assert_eq!(size_of::<Power>(), 12);
        assert_eq!(size_of::<Version>(), 276);
    }

    #[test]
    fn names_the_windows_it_is() {
        assert_eq!(name_of(10, 0, 26100), "Windows 11");
        assert_eq!(name_of(10, 0, 22000), "Windows 11");
        assert_eq!(name_of(10, 0, 19045), "Windows 10");
        assert_eq!(name_of(6, 3, 9600), "Windows 6.3");
        assert_eq!(name_of(12, 0, 30000), "Windows 12");
    }

    #[test]
    fn reads_the_battery() {
        // Charging at 84%, and on its battery at 61%.
        assert_eq!(battery_from(8, 84), Some((84, true)));
        assert_eq!(battery_from(0, 61), Some((61, false)));
        // "High" and charging are said together.
        assert_eq!(battery_from(1 | 8, 100), Some((100, true)));
        assert_eq!(battery_from(1, 100), Some((100, false)));
        // A computer that sits on a desk, and one that doesn't know.
        assert_eq!(battery_from(128, 255), None);
        assert_eq!(battery_from(255, 255), None);
        assert_eq!(battery_from(0, 255), None);
    }

    /// With made-up answers in Windows' place: 16 GB with 6 free, a disk of 500 GB with 200 free,
    /// a battery at 72% that's charging, and on for an hour.
    #[cfg(not(windows))]
    #[test]
    fn asks_windows_for_each() {
        const GB: u64 = 1 << 30;
        assert_eq!(version().as_deref(), Some("Windows 11"));
        assert_eq!(memory(), Some((10 * GB, 16 * GB)));
        assert_eq!(disk(r"C:\Users\zoe"), Some((200 * GB, 500 * GB)));
        assert_eq!(battery(), Some((72, true)));
        assert_eq!(uptime(), 3600);
    }
}
