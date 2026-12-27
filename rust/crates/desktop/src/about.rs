//! What this computer is, for the phone's Home screen: its system, its chip, how full its memory
//! and disk are, its battery, how long it's been on.
//!
//! All of it is asked from the system's own small programs and files, so nothing is added to
//! what SyncBridge is built from. That takes a moment, so it's done away from the screen. Windows
//! is asked directly (`windows/system.rs`), and says nothing about the model or the chip that way.

// A computer with Windows has none of these programs and files.
#![cfg_attr(windows, allow(dead_code))]

use std::fs;
use std::process::Command;
use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};

use syncbridge_core::net::Details;

/// What doesn't change while the computer is on. Finding the model's name takes the longest.
struct Fixed {
    os: Option<String>,
    model: Option<String>,
    chip: Option<String>,
}

/// Everything that can be found out right now.
pub fn this_computer() -> Details {
    #[cfg(windows)]
    return on_windows();
    #[cfg(not(windows))]
    on_a_mac_or_linux()
}

/// What Windows says. It's also built for the tests elsewhere, where something stands in for
/// Windows.
#[cfg(any(windows, test))]
fn on_windows() -> Details {
    use crate::windows::system;

    // Where this person's files are, which may be another disk than the one Windows is on.
    let home = std::env::home_dir();
    let home = home.as_deref().and_then(|home| home.to_str());
    Details {
        os: system::version(),
        memory: system::memory(),
        disk: home.and_then(system::disk),
        battery: system::battery(),
        uptime: Some(system::uptime()),
        version: Some(env!("CARGO_PKG_VERSION").into()),
        ..Details::default()
    }
}

fn on_a_mac_or_linux() -> Details {
    static FIXED: OnceLock<Fixed> = OnceLock::new();
    let is_mac = cfg!(target_os = "macos");
    let fixed = FIXED.get_or_init(|| if is_mac { mac_fixed() } else { linux_fixed() });
    let mut details = if is_mac { mac_now() } else { linux_now() };
    details.os = fixed.os.clone();
    details.model = fixed.model.clone();
    details.chip = fixed.chip.clone();
    // The disk is asked the same way on both. On a Mac, what people keep is on its own volume.
    let disk = run("df", &["-Pk", "/System/Volumes/Data"]).or_else(|| run("df", &["-Pk", "/"]));
    details.disk = disk.as_deref().and_then(disk_from_df);
    details.version = Some(env!("CARGO_PKG_VERSION").into());
    details
}

fn mac_fixed() -> Fixed {
    let version = run("sw_vers", &["-productVersion"]);
    let hardware = run("system_profiler", &["SPHardwareDataType"]);
    Fixed {
        os: version.map(|version| format!("macOS {}", version.trim())),
        model: hardware
            .as_deref()
            .and_then(|text| labelled(text, "Model Name")),
        chip: run("sysctl", &["-n", "machdep.cpu.brand_string"])
            .map(|chip| chip.trim().to_string())
            .filter(|chip| !chip.is_empty()),
    }
}

fn mac_now() -> Details {
    let total = run("sysctl", &["-n", "hw.memsize"]).and_then(|text| text.trim().parse().ok());
    let used = run("vm_stat", &[]).as_deref().and_then(used_from_vm_stat);
    let started = run("sysctl", &["-n", "kern.boottime"])
        .as_deref()
        .and_then(started_from_boottime);
    let now = SystemTime::now().duration_since(UNIX_EPOCH).ok();
    Details {
        memory: used
            .zip(total)
            .map(|(used, total): (u64, u64)| (used.min(total), total)),
        battery: run("pmset", &["-g", "batt"])
            .as_deref()
            .and_then(battery_from_pmset),
        uptime: now
            .zip(started)
            .and_then(|(now, started)| now.as_secs().checked_sub(started)),
        ..Details::default()
    }
}

fn linux_fixed() -> Fixed {
    let read = |file: &str| fs::read_to_string(file).ok();
    let name = |file: &str| {
        read(file)
            .map(|text| text.trim().to_string())
            .filter(|text| !text.is_empty())
    };
    Fixed {
        os: read("/etc/os-release")
            .as_deref()
            .and_then(|text| labelled(&text.replace('=', ":"), "PRETTY_NAME"))
            .map(|name| name.trim_matches('"').to_string()),
        model: name("/sys/devices/virtual/dmi/id/product_name"),
        chip: read("/proc/cpuinfo")
            .as_deref()
            .and_then(|text| labelled(text, "model name")),
    }
}

fn linux_now() -> Details {
    let read = |file: &str| fs::read_to_string(file).ok();
    let battery = ["BAT0", "BAT1"].into_iter().find_map(|battery| {
        let folder = format!("/sys/class/power_supply/{battery}");
        let percent = read(&format!("{folder}/capacity"))?
            .trim()
            .parse::<u8>()
            .ok()?;
        let status = read(&format!("{folder}/status")).unwrap_or_default();
        Some((percent.min(100), status.trim() == "Charging"))
    });
    Details {
        memory: read("/proc/meminfo")
            .as_deref()
            .and_then(memory_from_meminfo),
        battery,
        uptime: read("/proc/uptime").and_then(|text| {
            let seconds = text.split_whitespace().next()?.parse::<f64>().ok()?;
            Some(seconds as u64)
        }),
        ..Details::default()
    }
}

/// What a small program of the system prints, if it's there and it worked.
fn run(program: &str, arguments: &[&str]) -> Option<String> {
    let output = Command::new(program).args(arguments).output().ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).into_owned())
}

/// The rest of the first line that starts with `label` and a colon, like "Model Name: MacBook Air".
fn labelled(text: &str, label: &str) -> Option<String> {
    text.lines().find_map(|line| {
        let (name, value) = line.split_once(':')?;
        let value = value.trim();
        (name.trim() == label && !value.is_empty()).then(|| value.to_string())
    })
}

/// Free and all, in bytes, from what `df -Pk` prints: a line of titles, then one line with the
/// size, what's used and what's free, in units of 1024 bytes.
fn disk_from_df(text: &str) -> Option<(u64, u64)> {
    let numbers: Vec<u64> = text
        .lines()
        .nth(1)?
        .split_whitespace()
        .skip(1)
        .take(3)
        .filter_map(|number| number.parse().ok())
        .collect();
    let [all, _used, free] = numbers[..] else {
        return None;
    };
    (all != 0 && free <= all).then_some((free * 1024, all * 1024))
}

/// Memory in use, in bytes, from what `vm_stat` prints: what apps hold on to, what the system
/// can't give up, and what's squeezed to make room. That's close to what Activity Monitor says.
fn used_from_vm_stat(text: &str) -> Option<u64> {
    let page: u64 = text
        .lines()
        .next()?
        .split("page size of ")
        .nth(1)?
        .split_whitespace()
        .next()?
        .parse()
        .ok()?;
    let pages =
        |label: &str| -> Option<u64> { labelled(text, label)?.trim_end_matches('.').parse().ok() };
    let used = pages("Pages active")?
        + pages("Pages wired down")?
        + pages("Pages occupied by compressor").unwrap_or(0);
    Some(used * page)
}

/// When the computer started, in seconds since 1970, from `{ sec = 1766650000, usec = 0 } ...`.
fn started_from_boottime(text: &str) -> Option<u64> {
    let seconds = text.split("sec = ").nth(1)?;
    seconds.split([',', ' ']).next()?.parse().ok()
}

/// From what `pmset -g batt` prints, like `-InternalBattery-0 (id=1234) 84%; charging; 1:02
/// remaining`. A Mac without a battery prints no such line.
fn battery_from_pmset(text: &str) -> Option<(u8, bool)> {
    let line = text.lines().find(|line| line.contains('%'))?;
    let (before, after) = line.split_once('%')?;
    let percent: u8 = before.split_whitespace().last()?.parse().ok()?;
    let state = after.trim_start_matches(';').split(';').next()?.trim();
    Some((percent.min(100), state == "charging"))
}

/// In use and all, in bytes, from `/proc/meminfo`, which counts in units of 1024 bytes.
fn memory_from_meminfo(text: &str) -> Option<(u64, u64)> {
    let amount = |label: &str| -> Option<u64> {
        labelled(text, label)?
            .split_whitespace()
            .next()?
            .parse()
            .ok()
    };
    let (all, free) = (amount("MemTotal")?, amount("MemAvailable")?);
    (all != 0).then_some((all.saturating_sub(free) * 1024, all * 1024))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A release is named after the VERSION file at the top of the repository. Every part has to
    /// carry that number, or "Check for updates" compares the wrong thing.
    #[test]
    fn every_part_has_the_version_of_the_version_file() {
        let version = include_str!("../../../../VERSION").trim();
        assert!(
            !version.is_empty() && version.split('.').count() == 3,
            "{version:?}"
        );
        assert_eq!(env!("CARGO_PKG_VERSION"), version);
        for part in ["core", "mobile", "cli"] {
            let file = format!("{}/../{part}/Cargo.toml", env!("CARGO_MANIFEST_DIR"));
            let toml = std::fs::read_to_string(&file).unwrap();
            assert!(
                toml.contains(&format!("\nversion = \"{version}\"\n")),
                "{file} has another version"
            );
        }
    }

    #[test]
    fn reads_the_disk() {
        let mac = "Filesystem   1024-blocks      Used Available Capacity  Mounted on\n\
                   /dev/disk3s5   482797652 262144000 207000000    56%    /System/Volumes/Data\n";
        assert_eq!(
            disk_from_df(mac),
            Some((207_000_000 * 1024, 482_797_652 * 1024))
        );
        assert_eq!(
            disk_from_df("Filesystem 1024-blocks Used Available\n"),
            None
        );
        assert_eq!(disk_from_df("titles\n/dev/x 0 0 0 0% /\n"), None);
        assert_eq!(disk_from_df("titles\n/dev/x lots 1 2 0% /\n"), None);
    }

    #[test]
    fn reads_the_memory_in_use() {
        let text = "Mach Virtual Memory Statistics: (page size of 16384 bytes)\n\
                    Pages free:                               12345.\n\
                    Pages active:                            200000.\n\
                    Pages inactive:                          190000.\n\
                    Pages wired down:                        100000.\n\
                    Pages occupied by compressor:             50000.\n";
        assert_eq!(used_from_vm_stat(text), Some(350_000 * 16384));
        assert_eq!(used_from_vm_stat("Pages active: 5.\n"), None);

        let linux = "MemTotal:       16000000 kB\nMemFree:         1000000 kB\n\
                     MemAvailable:    6000000 kB\n";
        assert_eq!(
            memory_from_meminfo(linux),
            Some((10_000_000 * 1024, 16_000_000 * 1024))
        );
        assert_eq!(memory_from_meminfo("MemTotal: 16 kB\n"), None);
    }

    #[test]
    fn reads_the_battery() {
        let charging = "Now drawing from 'AC Power'\n \
                        -InternalBattery-0 (id=1234567)\t84%; charging; 1:02 remaining present: true\n";
        assert_eq!(battery_from_pmset(charging), Some((84, true)));
        let on_battery = "Now drawing from 'Battery Power'\n \
                          -InternalBattery-0 (id=1234567)\t61%; discharging; 4:10 remaining present: true\n";
        assert_eq!(battery_from_pmset(on_battery), Some((61, false)));
        let full = "Now drawing from 'AC Power'\n \
                    -InternalBattery-0 (id=1234567)\t100%; charged; 0:00 remaining present: true\n";
        assert_eq!(battery_from_pmset(full), Some((100, false)));
        // A Mac that sits on a desk.
        assert_eq!(battery_from_pmset("Now drawing from 'AC Power'\n"), None);
    }

    #[test]
    fn reads_names_and_when_it_started() {
        let hardware = "Hardware:\n\n    Hardware Overview:\n\n      Model Name: MacBook Air\n      \
                        Model Identifier: Mac15,12\n";
        assert_eq!(
            labelled(hardware, "Model Name").as_deref(),
            Some("MacBook Air")
        );
        assert_eq!(labelled(hardware, "Colour"), None);
        let cpu = "processor\t: 0\nmodel name\t: AMD Ryzen 7 5800U with Radeon Graphics\n";
        assert_eq!(
            labelled(cpu, "model name").as_deref(),
            Some("AMD Ryzen 7 5800U with Radeon Graphics")
        );

        let boottime = "{ sec = 1766650000, usec = 123456 } Thu Dec 25 09:00:00 2026\n";
        assert_eq!(started_from_boottime(boottime), Some(1_766_650_000));
        assert_eq!(started_from_boottime("no idea"), None);
    }

    /// With made-up answers in Windows' place.
    #[cfg(not(windows))]
    #[test]
    fn a_computer_with_windows_says_what_it_can() {
        let details = on_windows();
        assert_eq!(details.os.as_deref(), Some("Windows 11"));
        assert_eq!(details.memory, Some((10 << 30, 16 << 30)));
        assert_eq!(details.disk, Some((200 << 30, 500 << 30)));
        assert_eq!(details.battery, Some((72, true)));
        assert_eq!(details.uptime, Some(3600));
        assert_eq!(details.version.as_deref(), Some(env!("CARGO_PKG_VERSION")));
        // Windows isn't asked for these.
        assert_eq!((details.model, details.chip), (None, None));
    }

    /// Looks, and changes nothing: whatever this computer says, it has to make sense.
    #[test]
    fn this_computer_makes_sense() {
        let details = this_computer();
        assert_eq!(details.version.as_deref(), Some(env!("CARGO_PKG_VERSION")));
        if let Some((used, all)) = details.memory {
            assert!(used <= all && all > 0);
        }
        if let Some((free, all)) = details.disk {
            assert!(free <= all && all > 0);
        }
        if cfg!(target_os = "macos") {
            assert!(details.os.is_some_and(|os| os.starts_with("macOS ")));
            assert!(details.memory.is_some());
            assert!(details.disk.is_some());
            assert!(details.uptime.is_some());
        }
    }
}
