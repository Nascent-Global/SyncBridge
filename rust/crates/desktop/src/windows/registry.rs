//! The registry, where Windows and its programs keep their settings. Only the part that belongs
//! to the person who's logged in is ever opened here (`HKEY_CURRENT_USER`), never the part for
//! the whole computer, so nothing here needs an administrator.

use std::io;
use std::ptr::{null, null_mut};

use super::{Handle, wide};

/// `HKEY_CURRENT_USER` from `winreg.h`: the number 0x80000001, widened to the size of a handle
/// with its sign.
const THIS_PERSON: Handle = 0x8000_0001_u32 as i32 as isize as Handle;
/// `KEY_QUERY_VALUE` and `KEY_SET_VALUE`: what may be done with a key that's opened.
const MAY_READ: u32 = 0x0001;
const MAY_WRITE: u32 = 0x0002;
/// `REG_SZ`, `REG_EXPAND_SZ`, `REG_BINARY` and `REG_DWORD`: what kind of thing a value is.
const TEXT: u32 = 1;
const TEXT_WITH_NAMES: u32 = 2;
const BYTES: u32 = 3;
const NUMBER: u32 = 4;
/// `ERROR_SUCCESS`, `ERROR_FILE_NOT_FOUND` and `ERROR_MORE_DATA` from `winerror.h`.
const FINE: u32 = 0;
const NOT_THERE: u32 = 2;
const MORE: u32 = 234;
/// No value that's read here is anywhere near this long. One that says it is isn't read.
const MOST: u32 = 64 * 1024;

#[cfg_attr(windows, link(name = "advapi32"))]
unsafe extern "system" {
    fn RegOpenKeyExW(
        key: Handle,
        path: *const u16,
        options: u32,
        may: u32,
        opened: *mut Handle,
    ) -> u32;
    fn RegCreateKeyExW(
        key: Handle,
        path: *const u16,
        reserved: u32,
        class: *const u16,
        options: u32,
        may: u32,
        security: *const std::ffi::c_void,
        opened: *mut Handle,
        was_made: *mut u32,
    ) -> u32;
    fn RegQueryValueExW(
        key: Handle,
        name: *const u16,
        reserved: *const u32,
        kind: *mut u32,
        data: *mut u8,
        length: *mut u32,
    ) -> u32;
    fn RegSetValueExW(
        key: Handle,
        name: *const u16,
        reserved: u32,
        kind: u32,
        data: *const u8,
        length: u32,
    ) -> u32;
    fn RegDeleteValueW(key: Handle, name: *const u16) -> u32;
    fn RegCloseKey(key: Handle) -> u32;
}

/// A key that's open. It's closed when this is dropped.
pub struct Key(Handle);

impl Key {
    /// Opens a key of this person's, to read what's in it. `path` is like
    /// `Software\Microsoft\Windows`.
    pub fn open(path: &str) -> io::Result<Self> {
        let path = wide(path);
        let mut opened = null_mut();
        // SAFETY: the path ends with a zero and lives until this returns, and `opened` is a place
        // for one handle.
        let error = unsafe { RegOpenKeyExW(THIS_PERSON, path.as_ptr(), 0, MAY_READ, &mut opened) };
        said(error).map(|()| Self(opened))
    }

    /// The same, to change what's in it. The key is made if it isn't there.
    pub fn open_to_change(path: &str) -> io::Result<Self> {
        let path = wide(path);
        let mut opened = null_mut();
        // SAFETY: as above. The class, the security and whether it was made aren't wanted, and
        // Windows takes nothing for each of them.
        let error = unsafe {
            RegCreateKeyExW(
                THIS_PERSON,
                path.as_ptr(),
                0,
                null(),
                0,
                MAY_READ | MAY_WRITE,
                null(),
                &mut opened,
                null_mut(),
            )
        };
        said(error).map(|()| Self(opened))
    }

    /// What kind of thing a value is, and its bytes. `None` if there's no such value.
    fn value(&self, name: &str) -> io::Result<Option<(u32, Vec<u8>)>> {
        let name = wide(name);
        // The value can change between asking how long it is and reading it.
        for _ in 0..3 {
            let mut length = 0;
            // SAFETY: with nowhere to put the value, Windows only writes how long it is.
            let error = unsafe {
                RegQueryValueExW(
                    self.0,
                    name.as_ptr(),
                    null(),
                    null_mut(),
                    null_mut(),
                    &mut length,
                )
            };
            match error {
                FINE => {}
                NOT_THERE => return Ok(None),
                error => return said(error).map(|()| None),
            }
            if length > MOST {
                return Err(io::Error::other("A setting of Windows is too long to read"));
            }
            let mut data = vec![0; length as usize];
            let mut kind = 0;
            // SAFETY: there's room for `length` bytes, which is what Windows is told. It writes
            // how many it used.
            let error = unsafe {
                RegQueryValueExW(
                    self.0,
                    name.as_ptr(),
                    null(),
                    &mut kind,
                    data.as_mut_ptr(),
                    &mut length,
                )
            };
            match error {
                FINE => {
                    data.truncate(length as usize);
                    return Ok(Some((kind, data)));
                }
                NOT_THERE => return Ok(None),
                MORE => continue,
                error => return said(error).map(|()| None),
            }
        }
        Err(io::Error::other("A setting of Windows keeps changing"))
    }

    /// A value that's text. `None` if it isn't there, or isn't text.
    pub fn text(&self, name: &str) -> io::Result<Option<String>> {
        Ok(self
            .value(name)?
            .and_then(|(kind, data)| text_in(kind, &data)))
    }

    /// A value that's a number. `None` if it isn't there, isn't a number or can't be read.
    pub fn number(&self, name: &str) -> Option<u32> {
        let (kind, data) = self.value(name).ok()??;
        let number: [u8; 4] = data.try_into().ok()?;
        (kind == NUMBER).then(|| u32::from_le_bytes(number))
    }

    /// A value that's plain bytes. `None` if it isn't there, isn't that or can't be read.
    pub fn bytes(&self, name: &str) -> Option<Vec<u8>> {
        let (kind, data) = self.value(name).ok()??;
        (kind == BYTES).then_some(data)
    }

    pub fn set_text(&self, name: &str, text: &str) -> io::Result<()> {
        let name = wide(name);
        let data: Vec<u8> = wide(text).into_iter().flat_map(u16::to_le_bytes).collect();
        let length = u32::try_from(data.len())
            .map_err(|_| io::Error::other("That’s too long for a setting of Windows"))?;
        // SAFETY: the name ends with a zero. The data is `length` bytes long, with the zero at
        // its end counted, as Windows wants it for text.
        let error =
            unsafe { RegSetValueExW(self.0, name.as_ptr(), 0, TEXT, data.as_ptr(), length) };
        said(error)
    }

    /// Takes a value away. One that wasn't there is fine.
    pub fn remove(&self, name: &str) -> io::Result<()> {
        let name = wide(name);
        // SAFETY: the name ends with a zero.
        match unsafe { RegDeleteValueW(self.0, name.as_ptr()) } {
            NOT_THERE => Ok(()),
            error => said(error),
        }
    }
}

impl Drop for Key {
    fn drop(&mut self) {
        // SAFETY: it's a key that was opened here, and nobody else has it.
        unsafe { RegCloseKey(self.0) };
    }
}

/// The registry answers with one of Windows' numbers for what went wrong, or zero.
fn said(error: u32) -> io::Result<()> {
    match error {
        FINE => Ok(()),
        error => Err(io::Error::from_raw_os_error(error as i32)),
    }
}

/// The text in a value's bytes. Whoever wrote it may have left out the zero at its end, or put
/// more behind it.
fn text_in(kind: u32, data: &[u8]) -> Option<String> {
    if kind != TEXT && kind != TEXT_WITH_NAMES {
        return None;
    }
    // Half a unit at the end is left out.
    let (pairs, _) = data.as_chunks::<2>();
    let units = pairs.iter().map(|pair| u16::from_le_bytes(*pair));
    let units: Vec<u16> = units.take_while(|unit| *unit != 0).collect();
    String::from_utf16(&units).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_person_s_own_part_is_the_number_windows_gives_it() {
        // `((HKEY)(ULONG_PTR)((LONG)0x80000001))`, as `winreg.h` has it.
        assert_eq!(THIS_PERSON as usize as u64, 0xFFFF_FFFF_8000_0001);
    }

    #[test]
    fn reads_text_with_and_without_its_zero() {
        let bytes =
            |text: &str| -> Vec<u8> { text.encode_utf16().flat_map(u16::to_le_bytes).collect() };
        assert_eq!(text_in(TEXT, &bytes("Zoë\0")).as_deref(), Some("Zoë"));
        assert_eq!(text_in(TEXT, &bytes("Zoë")).as_deref(), Some("Zoë"));
        assert_eq!(
            text_in(TEXT_WITH_NAMES, &bytes("a\0b\0")).as_deref(),
            Some("a")
        );
        assert_eq!(text_in(TEXT, &[]).as_deref(), Some(""));
        // Half a letter at the end is left out.
        assert_eq!(text_in(TEXT, &[0x61, 0, 0x62]).as_deref(), Some("a"));
        // Not text at all.
        assert_eq!(text_in(NUMBER, &[1, 0, 0, 0]), None);
        assert_eq!(text_in(TEXT, &[0x00, 0xD8]), None);
    }

    /// With something that keeps values like the registry does in Windows' place.
    #[cfg(not(windows))]
    #[test]
    fn keeps_what_was_set_until_it_is_removed() {
        let path = r"Software\SyncBridge\Test";
        // A key that isn't there can't be read.
        assert_eq!(
            Key::open(path).err().map(|error| error.kind()),
            Some(io::ErrorKind::NotFound)
        );
        let key = Key::open_to_change(path).unwrap();
        assert_eq!(key.text("Name").unwrap(), None);
        key.set_text("Name", "Zoë’s computer").unwrap();
        assert_eq!(key.text("Name").unwrap().as_deref(), Some("Zoë’s computer"));
        // Capitals don't count, as in the registry.
        let again = Key::open(r"software\syncbridge\test").unwrap();
        assert_eq!(
            again.text("name").unwrap().as_deref(),
            Some("Zoë’s computer")
        );
        // Text is neither a number nor bytes.
        assert_eq!(again.number("Name"), None);
        assert_eq!(again.bytes("Name"), None);

        key.remove("Name").unwrap();
        assert_eq!(again.text("Name").unwrap(), None);
        // Twice is fine.
        key.remove("Name").unwrap();
    }

    #[cfg(not(windows))]
    #[test]
    fn reads_numbers_and_bytes() {
        super::super::pretend::put(r"Software\SyncBridge\Kinds", "Light", NUMBER, &[1, 0, 0, 0]);
        super::super::pretend::put(r"Software\SyncBridge\Kinds", "Raw", BYTES, &[3, 0, 9]);
        super::super::pretend::put(r"Software\SyncBridge\Kinds", "Odd", NUMBER, &[1, 0]);
        let key = Key::open(r"Software\SyncBridge\Kinds").unwrap();
        assert_eq!(key.number("Light"), Some(1));
        assert_eq!(key.bytes("Raw"), Some(vec![3, 0, 9]));
        assert_eq!(key.number("Raw"), None);
        // A number is four bytes, or it's nothing.
        assert_eq!(key.number("Odd"), None);
        assert_eq!(key.number("Missing"), None);
    }
}
