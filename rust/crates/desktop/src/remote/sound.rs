//! How loud this Mac plays, and whether at all: read and set through CoreAudio, the system's own
//! audio interface. Its functions are declared here as they are in C (`AudioHardware.h`,
//! `AudioHardwareService.h`), so no library is added for them.
//!
//! It's about whatever the sound comes out of right now. Some outputs have no volume of their own,
//! like a screen's speakers over HDMI. Then nothing is said, and the phone has no slider.

use std::ffi::c_void;
use std::ptr::null;

use super::Sound;

/// What to ask an audio object about: which property, of which side, of which channel.
#[repr(C)]
struct About {
    property: u32,
    side: u32,
    channel: u32,
}

#[link(name = "CoreAudio", kind = "framework")]
unsafe extern "C" {
    fn AudioObjectGetPropertyData(
        object: u32,
        about: *const About,
        qualifier_size: u32,
        qualifier: *const c_void,
        size: *mut u32,
        value: *mut c_void,
    ) -> i32;
    fn AudioObjectSetPropertyData(
        object: u32,
        about: *const About,
        qualifier_size: u32,
        qualifier: *const c_void,
        size: u32,
        value: *const c_void,
    ) -> i32;
    fn AudioObjectHasProperty(object: u32, about: *const About) -> u8;
    fn AudioObjectIsPropertySettable(object: u32, about: *const About, is_settable: *mut u8)
    -> i32;
}

/// Apple names these with four letters, read as one number.
const fn named(letters: &[u8; 4]) -> u32 {
    u32::from_be_bytes(*letters)
}

/// `kAudioObjectSystemObject`: where to ask about the computer as a whole.
const COMPUTER: u32 = 1;
/// `kAudioObjectPropertyElementMain`: all channels together.
const ALL_CHANNELS: u32 = 0;
/// `kAudioHardwarePropertyDefaultOutputDevice`, asked with `kAudioObjectPropertyScopeGlobal`.
const OUTPUT: About = About {
    property: named(b"dOut"),
    side: named(b"glob"),
    channel: ALL_CHANNELS,
};
/// `kAudioHardwareServiceDeviceProperty_VirtualMainVolume`, of what plays
/// (`kAudioDevicePropertyScopeOutput`): the slider in the menu bar, from 0 to 1.
const LEVEL: About = About {
    property: named(b"vmvc"),
    side: named(b"outp"),
    channel: ALL_CHANNELS,
};
/// `kAudioDevicePropertyMute`: 1 while it's silent.
const MUTED: About = About {
    property: named(b"mute"),
    side: named(b"outp"),
    channel: ALL_CHANNELS,
};

/// Reads one value of this kind. `None` if the object doesn't have it.
fn read<T: Copy + Default>(object: u32, about: &About) -> Option<T> {
    let mut value = T::default();
    let mut size = size_of::<T>() as u32;
    // SAFETY: there's room for as many bytes as it's told, and it says how many it wrote. An
    // object that's gone, like headphones that were just unplugged, is an error and no more.
    let error = unsafe {
        AudioObjectGetPropertyData(object, about, 0, null(), &mut size, (&raw mut value).cast())
    };
    (error == 0 && size as usize == size_of::<T>()).then_some(value)
}

/// False if the object doesn't take it.
fn write<T: Copy>(object: u32, about: &About, value: T) -> bool {
    let size = size_of::<T>() as u32;
    // SAFETY: it reads as many bytes as it's told, and those are there.
    let error = unsafe {
        AudioObjectSetPropertyData(object, about, 0, null(), size, (&raw const value).cast())
    };
    error == 0
}

fn can_set(object: u32, about: &About) -> bool {
    let mut can_set = 0;
    // SAFETY: it writes one yes or no.
    let has = unsafe { AudioObjectHasProperty(object, about) } != 0;
    has && unsafe { AudioObjectIsPropertySettable(object, about, &mut can_set) } == 0
        && can_set != 0
}

/// What the sound comes out of. `None` if nothing does.
fn output() -> Option<u32> {
    read::<u32>(COMPUTER, &OUTPUT).filter(|output| *output != 0)
}

/// How loud this Mac plays right now, from 0 to 100, and whether it's muted. `None` when what
/// plays has no volume that can be set, or nothing plays at all.
pub fn now() -> Option<(u8, bool)> {
    let output = output()?;
    if !can_set(output, &LEVEL) {
        return None;
    }
    let level = read::<f32>(output, &LEVEL)?;
    // An output without a mute of its own is never muted.
    let is_muted = read::<u32>(output, &MUTED).is_some_and(|muted| muted != 0);
    Some((percent(level), is_muted))
}

/// Does what the phone said. If what plays doesn't take it, nothing happens.
pub(super) fn set(sound: Sound) {
    let Some(output) = output() else { return };
    match sound {
        Sound::Level(level) => write(output, &LEVEL, share(level)),
        Sound::Muted(is_muted) => write(output, &MUTED, u32::from(is_muted)),
    };
}

/// A share from 0 to 1 as a number from 0 to 100. Whatever the system says, it's one of those.
fn percent(share: f32) -> u8 {
    if share.is_finite() {
        (share.clamp(0., 1.) * 100.).round() as u8
    } else {
        0
    }
}

fn share(percent: u8) -> f32 {
    f32::from(percent.min(100)) / 100.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_level_is_always_between_nothing_and_everything() {
        assert_eq!((percent(0.), percent(0.5), percent(1.)), (0, 50, 100));
        assert_eq!(percent(0.004), 0);
        assert_eq!(percent(0.996), 100);
        // The system can say anything.
        assert_eq!((percent(-3.), percent(7.), percent(f32::NAN)), (0, 100, 0));
        assert_eq!(
            (share(0), share(40), share(100), share(250)),
            (0., 0.4, 1., 1.)
        );
        // What the phone sets is what it's told a moment later.
        for level in 0..=100 {
            assert_eq!(percent(share(level)), level);
        }
    }

    #[test]
    fn the_names_are_apples() {
        assert_eq!(named(b"dOut"), 0x644F_7574);
        assert_eq!(named(b"vmvc"), 0x766D_7663);
        assert_eq!(named(b"mute"), 0x6D75_7465);
        assert_eq!(named(b"outp"), 0x6F75_7470);
        assert_eq!(named(b"glob"), 0x676C_6F62);
    }

    /// Only asks. What it hears depends on what's plugged in while the tests run, and nothing is
    /// set.
    #[test]
    fn the_mac_can_be_asked_how_loud_it_is() {
        if let Some((level, _)) = now() {
            assert!(level <= 100);
        }
        // Something that isn't there says nothing, and takes nothing.
        assert_eq!(read::<f32>(0, &LEVEL), None);
        assert!(!can_set(0, &LEVEL));
        assert!(!write(0, &MUTED, 1u32));
    }
}
