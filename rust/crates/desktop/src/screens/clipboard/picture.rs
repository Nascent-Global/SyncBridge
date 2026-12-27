//! A picture that was copied: how big it says it is, the small preview of it in the list, and the
//! file it becomes when it's too big for the clipboard.
//!
//! A picture's bytes come from another device, or from whatever app put them on the clipboard. Its
//! first bytes say how wide and high it is, and that's read here before anything opens it: 5 MB of
//! PNG can claim to be a hundred thousand pixels each way, and opening that would take all the
//! memory there is. Opening is GPUI's work, with the decoders it already has.

use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use gpui::{Image, ImageFormat, RenderImage, SvgRenderer};
use syncbridge_core::{folders, format};

/// The most pixels a picture may have to be opened: 40 million, which is 160 MB while it's open.
/// A screen 8,000 wide has 33 million, and a long page from a phone's screen less.
pub const MOST_PIXELS: u64 = 40_000_000;
/// How many pixels the preview has each way: twice the 48 points it's shown at, for sharp screens.
const PREVIEW: usize = 96;
/// How every PNG file starts, and where its width and height are.
const PNG: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
/// How every JPEG file starts.
const JPEG: [u8; 2] = [0xff, 0xd8];

/// What kind of picture starts like this.
fn format_of(bytes: &[u8]) -> Option<ImageFormat> {
    if bytes.starts_with(&PNG) {
        Some(ImageFormat::Png)
    } else if bytes.starts_with(&JPEG) {
        Some(ImageFormat::Jpeg)
    } else {
        None
    }
}

/// How wide and how high the picture says it is, without opening it. `None` if it isn't a PNG or
/// JPEG file, doesn't say, or says it in any way but the plainest.
///
/// Whatever opens the picture afterwards reads its size for itself, and a file can be made so
/// that two readers find two sizes in it. So this only answers for files in which there's nothing
/// to disagree about, and everything else counts as no picture at all.
pub fn dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    match format_of(bytes)? {
        ImageFormat::Png => png_says(bytes),
        _ => jpeg_says(bytes),
    }
}

/// The number that's written in these bytes of the file, biggest part first.
fn number(bytes: &[u8], at: usize, length: usize) -> Option<u32> {
    let digits = bytes.get(at..at.checked_add(length)?)?;
    let add = |all: u32, digit: &u8| (all << 8) | u32::from(*digit);
    Some(digits.iter().fold(0, add))
}

/// The first part of a PNG has to be its header: 13 bytes called "IHDR", which start with the
/// width and the height. The decoder that GPUI opens it with (the `png` crate) refuses a file
/// that starts with anything else, and one with a second header further on. So the first one is
/// the only one that ever counts.
fn png_says(bytes: &[u8]) -> Option<(u32, u32)> {
    let is_header = number(bytes, 8, 4)? == 13 && bytes.get(12..16)? == b"IHDR";
    is_header.then_some(())?;
    Some((number(bytes, 16, 4)?, number(bytes, 20, 4)?))
}

/// A JPEG is a row of parts, each with a kind and a length, and one of them says how big the
/// picture is. The decoder that GPUI opens it with (`zune-jpeg`) puts up with a lot between
/// them: filling, bytes that belong to nothing, parts without a length. Whoever reads the size
/// differently from it, in any one of those cases, can be told a small size for a huge picture.
///
/// So only the plainest file has a size here: every part follows right after the one before,
/// is one of the kinds a camera or an app writes (tables, notes for other programs, a comment),
/// and has its whole length inside the file. There's exactly one part with the size, of one of
/// the three ordinary kinds, before the picture's own bytes start. For such a file the decoder
/// can only go the same way, part by part, and it refuses a second size later on.
fn jpeg_says(bytes: &[u8]) -> Option<(u32, u32)> {
    let mut size = None;
    let mut at = JPEG.len();
    loop {
        if *bytes.get(at)? != 0xff {
            return None;
        }
        let kind = *bytes.get(at + 1)?;
        let length = number(bytes, at + 2, 2)? as usize;
        let next = at + 2 + length;
        if length < 2 || next > bytes.len() {
            return None;
        }
        match kind {
            // Tables for unpacking, how often to start afresh, notes for other programs (also
            // the camera's, with a small picture of their own inside), and a comment.
            0xc4 | 0xdb | 0xdd | 0xe0..=0xef | 0xfe => {}
            // The size: one byte for how fine it is, then the height and the width.
            0xc0..=0xc2 if size.is_none() && length >= 8 => {
                size = Some((number(bytes, at + 7, 2)?, number(bytes, at + 5, 2)?));
            }
            // The picture's own bytes start. Nothing that follows can change the size.
            0xda => return size,
            // Filling, parts without a length, a second size, kinds that are packed another
            // way, and whatever else there may be.
            _ => return None,
        }
        at = next;
    }
}

/// Whether the picture can be opened: it says how big it is, and that's no more than fits.
pub fn may_be_opened(bytes: &[u8]) -> bool {
    dimensions(bytes).is_some_and(|(width, height)| {
        let pixels = u64::from(width) * u64::from(height);
        pixels > 0 && pixels <= MOST_PIXELS
    })
}

/// Opens the picture and makes its preview: 96 pixels square, cut to fill, on white where the
/// picture is see-through. `None` for what's too big to open, or what can't be opened after all.
/// It takes a moment and a lot of memory, so it's for a thread away from the screen, and for one
/// picture at a time.
pub fn preview(bytes: &[u8], renderer: SvgRenderer) -> Option<Arc<RenderImage>> {
    let format = format_of(bytes).filter(|_| may_be_opened(bytes))?;
    let open = Image::from_bytes(format, bytes.to_vec())
        .to_image_data(renderer.clone())
        .ok()?;
    let size = open.size(0);
    let (width, height) = (
        usize::try_from(size.width.0).ok()?,
        usize::try_from(size.height.0).ok()?,
    );
    let small = cut_to_fill(open.as_bytes(0)?, width, height, PREVIEW)?;
    // Let go of the big one before the small one is made.
    drop(open);
    let small = Image::from_bytes(ImageFormat::Bmp, as_bmp(&small, PREVIEW));
    small.to_image_data(renderer).ok()
}

/// The middle of a picture as a square of `side` pixels each way, three bytes a pixel, row by row
/// from the top. `pixels` has four bytes a pixel, the last of which says how solid it is. `None`
/// if there aren't as many as `width` and `height` say.
fn cut_to_fill(pixels: &[u8], width: usize, height: usize, side: usize) -> Option<Vec<u8>> {
    let all = width.checked_mul(height)?.checked_mul(4)?;
    if all == 0 || pixels.len() != all || side == 0 {
        return None;
    }
    let square = width.min(height);
    let (left, top) = ((width - square) / 2, (height - square) / 2);
    let mut small = Vec::with_capacity(side * side * 3);
    for row in 0..side {
        let rows = part(row, side, square);
        for column in 0..side {
            let columns = part(column, side, square);
            let (mut colors, mut solid, mut count) = ([0u64; 3], 0u64, 0u64);
            for y in rows.clone() {
                let line = (top + y) * width + left;
                for x in columns.clone() {
                    let pixel = &pixels[(line + x) * 4..][..4];
                    let how_solid = u64::from(pixel[3]);
                    for (color, value) in colors.iter_mut().zip(pixel) {
                        *color += u64::from(*value) * how_solid;
                    }
                    solid += how_solid;
                    count += 1;
                }
            }
            // The average of them, with white where they let it through.
            let whole = count * 255;
            for color in colors {
                small.push(((color + 255 * (whole - solid) + whole / 2) / whole) as u8);
            }
        }
    }
    Some(small)
}

/// Which of `whole` pixels make up one of `parts` that share them. Always at least one, so a
/// picture that's smaller than its preview is stretched.
fn part(index: usize, parts: usize, whole: usize) -> std::ops::Range<usize> {
    let from = (index * whole / parts).min(whole - 1);
    let to = ((index + 1) * whole / parts).clamp(from + 1, whole);
    from..to
}

/// A square picture of three bytes a pixel as a BMP file, the plainest kind of picture file there
/// is: 54 bytes that say what follows, then the rows from the bottom up.
fn as_bmp(pixels: &[u8], side: usize) -> Vec<u8> {
    const HEADERS: u32 = 14 + 40;
    let row = side * 3;
    // Every row is filled up to a multiple of four bytes.
    let filling = (4 - row % 4) % 4;
    let picture = ((row + filling) * side) as u32;
    let mut file = Vec::with_capacity((HEADERS + picture) as usize);
    file.extend(b"BM");
    file.extend((HEADERS + picture).to_le_bytes());
    file.extend([0; 4]);
    file.extend(HEADERS.to_le_bytes());
    file.extend(40u32.to_le_bytes());
    file.extend((side as i32).to_le_bytes());
    file.extend((side as i32).to_le_bytes());
    // One layer, 24 bits a pixel, not packed.
    file.extend(1u16.to_le_bytes());
    file.extend(24u16.to_le_bytes());
    file.extend(0u32.to_le_bytes());
    file.extend(picture.to_le_bytes());
    // 72 dots an inch, and no list of colours.
    file.extend(2835u32.to_le_bytes());
    file.extend(2835u32.to_le_bytes());
    file.extend([0; 8]);
    for line in pixels.chunks_exact(row).rev() {
        file.extend(line);
        file.extend(std::iter::repeat_n(0, filling));
    }
    file
}

/// What a picture is called in the list, like "Picture, 1.4 MB".
pub fn title(size: u64) -> String {
    format!("Picture, {}", format::size(size))
}

/// The picture as GPUI puts it on the clipboard. `None` if it's neither a PNG nor a JPEG file.
pub fn for_clipboard(bytes: &[u8]) -> Option<Image> {
    format_of(bytes).map(|format| Image::from_bytes(format, bytes.to_vec()))
}

/// The bytes of a picture from this computer's clipboard as the phone takes them: a PNG or JPEG
/// file. Many Mac apps copy a TIFF, which AppKit turns into a PNG. `None` for other kinds.
pub fn for_phone(picture: Image) -> Option<Vec<u8>> {
    match picture.format {
        ImageFormat::Png | ImageFormat::Jpeg => Some(picture.bytes),
        ImageFormat::Tiff => as_png(&picture.bytes),
        _ => None,
    }
}

/// More than this isn't turned into a PNG: a screen 8,000 wide is 130 MB as a TIFF.
#[cfg(target_os = "macos")]
const MOST_TIFF: usize = 256 * 1024 * 1024;

/// `NSBitmapImageFileTypePNG`.
#[cfg(target_os = "macos")]
const PNG_FILE: usize = 4;

/// A picture of any kind that the Mac knows, as a PNG file. `None` if it doesn't know it.
#[cfg(target_os = "macos")]
fn as_png(picture: &[u8]) -> Option<Vec<u8>> {
    as_kind(picture, PNG_FILE)
}

/// The same for any kind of file that AppKit writes, by its number.
#[cfg(target_os = "macos")]
fn as_kind(picture: &[u8], kind: usize) -> Option<Vec<u8>> {
    use objc2::rc::{Retained, autoreleasepool};
    use objc2::runtime::AnyObject;
    use objc2_foundation::NSData;

    if picture.len() > MOST_TIFF {
        return None;
    }
    // This runs away from the main thread, which has nowhere to put what AppKit hands out.
    autoreleasepool(|_| {
        let picture = NSData::with_bytes(picture);
        // SAFETY: a class method that takes data and returns a picture or nothing, a dictionary
        // with nothing in it, and a method that takes a number and a dictionary and returns data
        // or nothing. All of them are checked.
        unsafe {
            let open: Option<Retained<AnyObject>> =
                objc2::msg_send![objc2::class!(NSBitmapImageRep), imageRepWithData: &*picture];
            let nothing: Retained<AnyObject> =
                objc2::msg_send![objc2::class!(NSDictionary), dictionary];
            let file: Option<Retained<NSData>> = objc2::msg_send![
                &*open?,
                representationUsingType: kind,
                properties: &*nothing,
            ];
            file.map(|file| file.to_vec())
        }
    })
}

/// Other systems hand over a PNG to begin with.
#[cfg(not(target_os = "macos"))]
fn as_png(_: &[u8]) -> Option<Vec<u8>> {
    None
}

/// What a picture is called as a file.
const FILE_NAMES: [&str; 2] = ["Picture.png", "Picture.jpg"];

/// Where pictures wait that go as a file: a folder among the app's own files, where nobody else
/// can put anything. It's emptied when SyncBridge starts.
pub fn folder() -> io::Result<PathBuf> {
    Ok(folders::data()?.join("clipboard"))
}

/// Writes the picture into a folder of its own in `folder`, as "Picture.png" or "Picture.jpg",
/// and returns where it is. Only this person can read it. It never writes over anything, and
/// never through a shortcut to somewhere else: if something is there already, that's an error.
///
/// On Windows nothing is said about who may read it: the folder is among this person's own
/// files there (`AppData`), which Windows keeps from everyone else by itself.
pub fn save_as_file(folder: &Path, number: u64, bytes: &[u8]) -> io::Result<PathBuf> {
    let folder = folder.join(number.to_string());
    let mut make = std::fs::DirBuilder::new();
    make.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut make, 0o700);
    make.create(&folder)?;
    if !is_real(&folder, true) {
        return Err(io::ErrorKind::AlreadyExists.into());
    }
    let name = match format_of(bytes) {
        Some(ImageFormat::Jpeg) => FILE_NAMES[1],
        _ => FILE_NAMES[0],
    };
    let path = folder.join(name);
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let mut file = options.open(&path)?;
    file.write_all(bytes)?;
    Ok(path)
}

/// Whether this is a folder, or a file, and not a shortcut to one.
pub fn is_real(path: &Path, is_folder: bool) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|about| {
        let kind = about.file_type();
        if is_folder {
            kind.is_dir()
        } else {
            kind.is_file()
        }
    })
}

/// Takes away the pictures that went as files the last time SyncBridge ran. Only what
/// `save_as_file` makes: a folder with a number for a name, and in it a file called
/// "Picture.png" or "Picture.jpg". Shortcuts aren't followed, and anything else stays.
pub fn tidy_up(folder: &Path) {
    let Ok(folders) = std::fs::read_dir(folder) else {
        return;
    };
    for one in folders.flatten() {
        let name = one.file_name();
        let is_number = |name: &str| !name.is_empty() && name.bytes().all(|b| b.is_ascii_digit());
        if !name.to_str().is_some_and(is_number) || !is_real(&one.path(), true) {
            continue;
        }
        for name in FILE_NAMES {
            let file = one.path().join(name);
            if is_real(&file, false) {
                let _ = std::fs::remove_file(file);
            }
        }
        // Only if nothing else is in it.
        let _ = std::fs::remove_dir(one.path());
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// A real picture: one see-through pixel.
    pub const ONE_PIXEL: [u8; 67] = [
        0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44,
        0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1F,
        0x15, 0xC4, 0x89, 0x00, 0x00, 0x00, 0x0A, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9C, 0x63, 0x00,
        0x01, 0x00, 0x00, 0x05, 0x00, 0x01, 0x0D, 0x0A, 0x2D, 0xB4, 0x00, 0x00, 0x00, 0x00, 0x49,
        0x45, 0x4E, 0x44, 0xAE, 0x42, 0x60, 0x82,
    ];

    /// The start of a PNG file that says it's this big.
    fn png(width: u32, height: u32) -> Vec<u8> {
        let mut bytes = PNG.to_vec();
        bytes.extend([0, 0, 0, 13]);
        bytes.extend(b"IHDR");
        bytes.extend(width.to_be_bytes());
        bytes.extend(height.to_be_bytes());
        bytes.extend([8, 6, 0, 0, 0]);
        bytes
    }

    /// One part of a JPEG file.
    fn jpeg_part(kind: u8, inside: &[u8]) -> Vec<u8> {
        let length = (inside.len() + 2) as u16;
        [&[0xff, kind][..], &length.to_be_bytes(), inside].concat()
    }

    /// The part that says how big the picture is.
    fn size_part(kind: u8, width: u16, height: u16) -> Vec<u8> {
        let (width, height) = (width.to_be_bytes(), height.to_be_bytes());
        jpeg_part(kind, &[&[8][..], &height, &width, &[3]].concat())
    }

    fn jpeg(parts: &[Vec<u8>]) -> Vec<u8> {
        [&JPEG[..], &parts.concat()].concat()
    }

    /// The part after which the picture's own bytes start.
    fn scan() -> Vec<u8> {
        jpeg_part(0xda, &[1, 1, 0, 0, 63, 0])
    }

    /// One part of a PNG file, with the sum that the decoder checks it by.
    fn png_part(kind: &[u8; 4], inside: &[u8]) -> Vec<u8> {
        let named = [&kind[..], inside].concat();
        let mut sum = !0u32;
        for byte in &named {
            sum ^= u32::from(*byte);
            for _ in 0..8 {
                sum = if sum & 1 == 1 {
                    (sum >> 1) ^ 0xEDB8_8320
                } else {
                    sum >> 1
                };
            }
        }
        let length = (inside.len() as u32).to_be_bytes();
        [&length[..], &named, &(!sum).to_be_bytes()].concat()
    }

    /// A PNG header that says the picture is this big.
    fn header(width: u32, height: u32) -> Vec<u8> {
        let size = [width.to_be_bytes(), height.to_be_bytes()].concat();
        png_part(b"IHDR", &[&size[..], &[8, 6, 0, 0, 0]].concat())
    }

    fn renderer() -> SvgRenderer {
        SvgRenderer::new(Arc::new(crate::assets::Assets))
    }

    #[test]
    fn a_picture_says_how_big_it_is_before_it_is_opened() {
        assert_eq!(dimensions(&ONE_PIXEL), Some((1, 1)));
        assert_eq!(dimensions(&png(4000, 3000)), Some((4000, 3000)));
        // As a phone writes it: something about the camera first, with a small picture in it
        // that has a size of its own. That one doesn't count. Then tables, and a comment.
        let small_inside = size_part(0xc0, 160, 120);
        let camera = jpeg_part(0xe1, &[b"Exif".as_slice(), &small_inside].concat());
        let ordinary = jpeg(&[
            jpeg_part(0xe0, b"JFIF"),
            camera.clone(),
            jpeg_part(0xfe, b"made by a phone"),
            jpeg_part(0xdb, &[0; 65]),
            jpeg_part(0xdd, &[0, 8]),
            size_part(0xc0, 4000, 3000),
            jpeg_part(0xc4, &[0; 28]),
            scan(),
        ]);
        assert_eq!(dimensions(&ordinary), Some((4000, 3000)));
        // The other two ordinary ways of packing one.
        for kind in [0xc1, 0xc2] {
            let other = jpeg(&[size_part(kind, 640, 480), scan()]);
            assert_eq!(dimensions(&other), Some((640, 480)), "{kind:x}");
        }

        for (what, bytes) in [
            ("nothing", Vec::new()),
            ("text", b"Dinner at seven, and more of it".to_vec()),
            ("a GIF", b"GIF89a, and more of it than that".to_vec()),
            ("a PNG that stops early", png(4000, 3000)[..20].to_vec()),
            ("a JPEG that only has a start", JPEG.to_vec()),
            ("a JPEG that never says", jpeg(&[camera, scan()])),
            (
                "a JPEG that stops before its own bytes start",
                jpeg(&[size_part(0xc0, 640, 480)]),
            ),
            ("a JPEG with a part that stops early", {
                let mut bytes = jpeg(&[size_part(0xc0, 640, 480), scan()]);
                bytes.truncate(8);
                bytes
            }),
            (
                "a JPEG with a part of no length",
                jpeg(&[vec![0xff, 0xe0, 0, 0], size_part(0xc0, 640, 480), scan()]),
            ),
        ] {
            assert_eq!(dimensions(&bytes), None, "{what}");
        }
    }

    /// The decoder puts up with all of these before the part that says the size, each in its
    /// own way. A reader that takes any of them differently is told a small size for a huge
    /// picture. So none of them has a size at all, and nothing ever opens them.
    #[test]
    fn a_jpeg_that_two_readers_could_read_differently_is_no_picture() {
        let (small, huge) = (size_part(0xc0, 1, 1), size_part(0xc0, 30_000, 30_000));
        let between: Vec<(&str, Vec<u8>)> = vec![
            ("filling", vec![0xff]),
            ("a stuffed byte", vec![0xff, 0x00]),
            ("a part without a length", vec![0xff, 0x01]),
            ("a mark to start afresh", vec![0xff, 0xd0]),
            ("the last such mark", vec![0xff, 0xd7]),
            ("bytes that belong to nothing", vec![0x00, 0x10]),
            ("another start", JPEG.to_vec()),
            ("a kind that nobody knows", jpeg_part(0xf0, &[0; 4])),
            ("lines that are counted later", jpeg_part(0xdc, &[0, 9])),
            (
                "tables for another way of packing",
                jpeg_part(0xcc, &[0; 4]),
            ),
        ];
        for (what, odd) in between {
            let plain = jpeg(&[odd.clone(), small.clone(), scan()]);
            assert_eq!(dimensions(&plain), None, "{what}");
            // A small size where one reader looks and the other doesn't, then the real one.
            for hidden in [
                jpeg(&[odd.clone(), small.clone(), huge.clone(), scan()]),
                jpeg(&[small.clone(), odd.clone(), huge.clone(), scan()]),
            ] {
                assert_eq!(dimensions(&hidden), None, "{what}");
                assert!(!may_be_opened(&hidden), "{what}");
                assert!(preview(&hidden, renderer()).is_none(), "{what}");
            }
        }
        // Two sizes, whichever comes first. The decoder refuses the second, and so does this.
        for two in [[small.clone(), huge.clone()], [huge.clone(), small.clone()]] {
            assert_eq!(dimensions(&jpeg(&[two.concat(), scan()])), None);
        }
        // Packed in a way that isn't one of the three ordinary ones.
        for kind in [0xc3, 0xc5, 0xc6, 0xc7, 0xc9, 0xca, 0xcb, 0xcd, 0xce, 0xcf] {
            let other = jpeg(&[size_part(kind, 640, 480), scan()]);
            assert_eq!(dimensions(&other), None, "{kind:x}");
        }
        // A part for the size that's too short to say it, one that runs past the end of the
        // file, and a file that's over before it said anything.
        let short = jpeg(&[jpeg_part(0xc0, &[8, 0, 1]), scan()]);
        assert_eq!(dimensions(&short), None);
        let mut cut = jpeg(&[jpeg_part(0xe1, &[0; 40]), small.clone(), scan()]);
        cut.truncate(30);
        assert_eq!(dimensions(&cut), None);
        assert_eq!(dimensions(&jpeg(&[vec![0xff, 0xd9]])), None);
        // No height, which the decoder would take from further on.
        let later = jpeg(&[size_part(0xc0, 30_000, 0), scan()]);
        assert!(!may_be_opened(&later));
    }

    #[test]
    fn a_png_only_has_the_size_that_its_decoder_goes_by() {
        // The sum is worked out the way the decoder checks it.
        assert_eq!(header(1, 1), ONE_PIXEL[8..33]);
        let rest = &ONE_PIXEL[33..];
        // Something else comes first. The decoder refuses that, and so does this.
        let late = [
            &PNG[..],
            &png_part(b"gAMA", &[0, 1, 0, 0]),
            &header(1, 1),
            rest,
        ]
        .concat();
        assert_eq!(dimensions(&late), None);
        assert!(preview(&late, renderer()).is_none());
        // A header of another length, which only looks like one.
        let long = [&PNG[..], &png_part(b"IHDR", &[0; 14]), rest].concat();
        assert_eq!(dimensions(&long), None);
        let named = [&PNG[..], &png_part(b"IDAT", &[0; 13]), rest].concat();
        assert_eq!(dimensions(&named), None);

        // A second header that says the picture is huge. The first one counts here, and the
        // decoder refuses the file because of the second: it's never opened at that size.
        let twice = [&PNG[..], &header(1, 1), &header(30_000, 30_000), rest].concat();
        assert_eq!(dimensions(&twice), Some((1, 1)));
        assert!(preview(&twice, renderer()).is_none());
        // The other way round it's too big to begin with.
        let twice = [&PNG[..], &header(30_000, 30_000), &header(1, 1), rest].concat();
        assert!(!may_be_opened(&twice));
        assert!(preview(&twice, renderer()).is_none());
    }

    #[test]
    fn what_claims_to_be_enormous_is_never_opened() {
        assert!(may_be_opened(&ONE_PIXEL));
        // A phone's camera, a screen 8,000 wide, and a long page from a phone's screen.
        for (width, height) in [(4000, 3000), (7680, 4320), (1080, 30_000), (8000, 5000)] {
            assert!(may_be_opened(&png(width, height)), "{width} by {height}");
        }
        assert!(!may_be_opened(&png(8001, 5000)));
        // A few bytes can say anything.
        assert!(!may_be_opened(&png(100_000, 100_000)));
        assert!(!may_be_opened(&png(u32::MAX, u32::MAX)));
        assert!(!may_be_opened(&png(0, 3000)));
        assert!(!may_be_opened(&png(4000, 0)));
        let huge = jpeg(&[size_part(0xc0, 65_535, 65_535), scan()]);
        assert_eq!(dimensions(&huge), Some((65_535, 65_535)));
        assert!(!may_be_opened(&huge));
        assert!(!may_be_opened(b"Dinner at seven"));
        // And nothing even starts to open it.
        assert!(preview(&png(100_000, 100_000), renderer()).is_none());
        assert!(preview(&huge, renderer()).is_none());
        assert!(preview(b"Dinner at seven", renderer()).is_none());
    }

    #[test]
    fn the_preview_is_the_middle_of_the_picture() {
        let (red, blue) = ([0, 0, 255, 255], [255, 0, 0, 255]);
        // Four wide and two high: red on the left, blue on the right.
        let wide = [red, red, blue, blue, red, red, blue, blue].concat();
        let small = cut_to_fill(&wide, 4, 2, 2).unwrap();
        assert_eq!(small, [0, 0, 255, 255, 0, 0, 0, 0, 255, 255, 0, 0]);
        // Two wide and four high: red on top. The middle has a row of each.
        let high = [red, red, red, red, blue, blue, blue, blue].concat();
        let small = cut_to_fill(&high, 2, 4, 2).unwrap();
        assert_eq!(small, [0, 0, 255, 0, 0, 255, 255, 0, 0, 255, 0, 0]);
        // Many pixels become one, which is their average.
        let small = cut_to_fill(&wide, 4, 2, 1).unwrap();
        assert_eq!(small, [128, 0, 128]);
        // One pixel becomes many.
        let small = cut_to_fill(&red, 1, 1, 3).unwrap();
        assert_eq!(small, [0, 0, 255].repeat(9));
        // Where it's see-through, it's on white. Half see-through is halfway there.
        let clear = cut_to_fill(&[9, 9, 9, 0], 1, 1, 1).unwrap();
        assert_eq!(clear, [255, 255, 255]);
        let half = cut_to_fill(&[0, 0, 0, 128], 1, 1, 1).unwrap();
        assert_eq!(half, [127, 127, 127]);

        // Fewer bytes than it says, or none at all.
        assert_eq!(cut_to_fill(&wide, 4, 3, 2), None);
        assert_eq!(cut_to_fill(&[], 0, 0, 2), None);
        assert_eq!(cut_to_fill(&wide, usize::MAX, 2, 2), None);
    }

    #[test]
    fn a_real_picture_gets_a_preview() {
        let renderer = SvgRenderer::new(Arc::new(crate::assets::Assets));
        let small = preview(&ONE_PIXEL, renderer.clone()).expect("it's a picture");
        let size = small.size(0);
        assert_eq!((size.width.0, size.height.0), (96, 96));
        // See-through, so white. Each pixel has four bytes here again.
        let pixels = small.as_bytes(0).unwrap();
        assert_eq!(pixels.len(), 96 * 96 * 4);
        assert!(pixels.iter().all(|byte| *byte == 255));
        // It starts like a picture and isn't one.
        let broken = [&ONE_PIXEL[..40], &[0; 27]].concat();
        assert!(may_be_opened(&broken));
        assert!(preview(&broken, renderer).is_none());
    }

    #[test]
    fn the_preview_is_a_file_that_any_program_reads() {
        // Two by two: the top row is red and green, the bottom row blue and white.
        let pixels = [0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 255];
        let file = as_bmp(&pixels, 2);
        assert_eq!(&file[..2], b"BM");
        assert_eq!(file.len(), 54 + 16);
        assert_eq!(file[2..6], 70u32.to_le_bytes());
        assert_eq!(file[10..14], 54u32.to_le_bytes());
        assert_eq!(file[18..22], 2u32.to_le_bytes());
        assert_eq!(file[22..26], 2u32.to_le_bytes());
        assert_eq!(file[28..30], 24u16.to_le_bytes());
        // The bottom row comes first, and each row is filled up to eight bytes.
        assert_eq!(
            file[54..],
            [255, 0, 0, 255, 255, 255, 0, 0, 0, 0, 255, 0, 255, 0, 0, 0]
        );
        // And GPUI reads it back as it was.
        let renderer = SvgRenderer::new(Arc::new(crate::assets::Assets));
        let read = Image::from_bytes(ImageFormat::Bmp, file)
            .to_image_data(renderer)
            .unwrap();
        let first = &read.as_bytes(0).unwrap()[..8];
        assert_eq!(first, [0, 0, 255, 255, 0, 255, 0, 255]);
    }

    #[test]
    fn a_picture_is_called_by_its_size() {
        assert_eq!(title(1_400_000), "Picture, 1.4 MB");
        assert_eq!(title(640_000), "Picture, 640 KB");
    }

    #[test]
    fn only_what_the_phone_takes_goes_to_it() {
        let copied = |format| Image::from_bytes(format, ONE_PIXEL.to_vec());
        assert_eq!(
            for_phone(copied(ImageFormat::Png)),
            Some(ONE_PIXEL.to_vec())
        );
        assert_eq!(
            for_phone(copied(ImageFormat::Jpeg)),
            Some(ONE_PIXEL.to_vec())
        );
        for other in [ImageFormat::Gif, ImageFormat::Webp, ImageFormat::Svg] {
            assert_eq!(for_phone(copied(other)), None);
        }
        assert!(for_clipboard(&ONE_PIXEL).is_some());
        assert!(for_clipboard(b"Dinner at seven").is_none());
    }

    /// A JPEG as the Mac itself writes it is plain enough to have a size, and GPUI's decoder
    /// opens it at that size. With anything odd put in front of that part, it has none.
    #[cfg(target_os = "macos")]
    #[test]
    fn a_jpeg_as_the_mac_writes_it_is_read_the_way_its_decoder_reads_it() {
        /// `NSBitmapImageFileTypeJPEG`.
        const JPEG_FILE: usize = 3;
        let real = as_kind(&ONE_PIXEL, JPEG_FILE).expect("AppKit writes a JPEG");
        assert_eq!(format_of(&real), Some(ImageFormat::Jpeg));
        assert_eq!(dimensions(&real), Some((1, 1)));
        let open = Image::from_bytes(ImageFormat::Jpeg, real.clone())
            .to_image_data(renderer())
            .expect("GPUI opens it");
        assert_eq!((open.size(0).width.0, open.size(0).height.0), (1, 1));
        assert!(preview(&real, renderer()).is_some());

        // Where its size is: the first part of that kind, found the plain way.
        let mut at = 2;
        while real[at + 1] != 0xc0 {
            at += 2 + usize::from(u16::from_be_bytes([real[at + 2], real[at + 3]]));
        }
        for odd in [
            &[0xff][..],
            &[0xff, 0x00],
            &[0xff, 0x01],
            &[0xff, 0xd0],
            &[0x00],
        ] {
            let crafted = [&real[..at], odd, &real[at..]].concat();
            assert_eq!(dimensions(&crafted), None, "{odd:x?}");
            assert!(preview(&crafted, renderer()).is_none(), "{odd:x?}");
        }
    }

    /// AppKit reads a PNG as well as a TIFF, and that's enough to see that it's asked properly.
    #[cfg(target_os = "macos")]
    #[test]
    fn the_mac_turns_another_kind_of_picture_into_a_png() {
        let png = as_png(&ONE_PIXEL).expect("AppKit knows a PNG");
        assert_eq!(dimensions(&png), Some((1, 1)));
        assert!(may_be_opened(&png));
        assert_eq!(as_png(b"Dinner at seven"), None);
        assert_eq!(as_png(&[]), None);
        let copied = Image::from_bytes(ImageFormat::Tiff, ONE_PIXEL.to_vec());
        assert_eq!(for_phone(copied), Some(png));
    }

    /// A folder for one test, which is gone again afterwards.
    fn test_folder(name: &str) -> PathBuf {
        let name = format!("syncbridge-{name}-{}", std::process::id());
        let folder = std::env::temp_dir().join(name);
        let _ = std::fs::remove_dir_all(&folder);
        folder
    }

    #[test]
    fn a_picture_that_goes_as_a_file_is_only_this_persons() {
        use std::os::unix::fs::PermissionsExt;

        let folder = test_folder("picture-file");
        let path = save_as_file(&folder, 7, &ONE_PIXEL).unwrap();
        assert_eq!(path, folder.join("7").join("Picture.png"));
        assert_eq!(std::fs::read(&path).unwrap(), ONE_PIXEL);
        let mode = |path: &Path| std::fs::metadata(path).unwrap().permissions().mode() & 0o777;
        assert_eq!((mode(&path), mode(&folder.join("7"))), (0o600, 0o700));
        // A JPEG keeps its own ending, and another picture never takes this one's place.
        let other = save_as_file(&folder, 8, &jpeg(&[size_part(0xc0, 4, 4)])).unwrap();
        assert_eq!(other, folder.join("8").join("Picture.jpg"));
        // Nothing is ever written over, also not by the same picture once more.
        let again = save_as_file(&folder, 7, b"something else");
        assert_eq!(again.unwrap_err().kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(std::fs::read(&path).unwrap(), ONE_PIXEL);

        // The next time SyncBridge starts, they're gone.
        tidy_up(&folder);
        assert!(!path.exists() && !other.exists());
        assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 0);
        std::fs::remove_dir(&folder).unwrap();
        // A folder that isn't there is nothing to tidy.
        tidy_up(&folder);
    }

    /// What someone else could put in the way: shortcuts to their own or this person's files.
    #[test]
    fn nothing_is_written_or_deleted_through_a_shortcut() {
        use std::os::unix::fs::symlink;

        let folder = test_folder("picture-links");
        let elsewhere = test_folder("picture-elsewhere");
        std::fs::create_dir_all(&elsewhere).unwrap();
        let precious = elsewhere.join("Picture.png");
        std::fs::write(&precious, b"someone's own picture").unwrap();
        let is_untouched = || std::fs::read(&precious).unwrap() == b"someone's own picture";

        // A shortcut where the picture's own folder would be.
        std::fs::create_dir_all(&folder).unwrap();
        symlink(&elsewhere, folder.join("7")).unwrap();
        assert!(save_as_file(&folder, 7, &ONE_PIXEL).is_err());
        tidy_up(&folder);
        assert!(is_untouched());

        // A shortcut where the picture itself would be.
        std::fs::create_dir(folder.join("8")).unwrap();
        symlink(&precious, folder.join("8").join("Picture.png")).unwrap();
        let through = save_as_file(&folder, 8, &ONE_PIXEL);
        assert_eq!(through.unwrap_err().kind(), io::ErrorKind::AlreadyExists);
        tidy_up(&folder);
        assert!(is_untouched());

        // What isn't a picture of ours stays: another name, and a folder without a number.
        std::fs::create_dir(folder.join("9")).unwrap();
        std::fs::write(folder.join("9").join("notes.txt"), b"keep").unwrap();
        std::fs::create_dir(folder.join("mine")).unwrap();
        std::fs::write(folder.join("mine").join("Picture.png"), b"keep").unwrap();
        std::fs::write(folder.join("Picture.png"), b"keep").unwrap();
        tidy_up(&folder);
        assert!(folder.join("9").join("notes.txt").exists());
        assert!(folder.join("mine").join("Picture.png").exists());
        assert!(folder.join("Picture.png").exists());

        for used in [&folder, &elsewhere] {
            std::fs::remove_dir_all(used).unwrap();
        }
    }
}
