//! Bytes as short text that's safe in a link (base64url). Shorter links make simpler QR codes.

const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

pub(super) fn encode(bytes: &[u8]) -> String {
    let mut text = String::new();
    // Three bytes are 24 bits, which make four letters of 6 bits each.
    for group in bytes.chunks(3) {
        let mut bits = [0; 4];
        bits[1..=group.len()].copy_from_slice(group);
        let bits = u32::from_be_bytes(bits);
        for letter in 0..=group.len() {
            let index = bits >> (18 - 6 * letter) & 63;
            text.push(LETTERS[index as usize] as char);
        }
    }
    text
}

/// `None` unless it's exactly what `encode` makes for `N` bytes.
pub(super) fn decode<const N: usize>(text: &str) -> Option<[u8; N]> {
    let (mut bytes, mut bits, mut count) = (Vec::with_capacity(N), 0u32, 0);
    for letter in text.bytes() {
        let value = LETTERS.iter().position(|&known| known == letter)?;
        bits = bits << 6 | value as u32;
        count += 6;
        if count >= 8 {
            count -= 8;
            bytes.push((bits >> count) as u8);
        }
    }
    let bytes: [u8; N] = bytes.try_into().ok()?;
    (encode(&bytes) == text).then_some(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_values() {
        assert_eq!(encode(b"Man"), "TWFu");
        assert_eq!(encode(b"Ma"), "TWE");
        assert_eq!(encode(&[0xfb, 0xff]), "-_8");
    }

    #[test]
    fn back_and_forth() {
        let bytes: [u8; 32] = std::array::from_fn(|i| (i * 37) as u8);
        assert_eq!(decode(&encode(&bytes)), Some(bytes));
        assert_eq!(
            decode(&encode(&bytes[..16])),
            Some::<[u8; 16]>(bytes[..16].try_into().unwrap())
        );
        // Too short, too long, not our letters, and leftover bits that should be zero.
        assert_eq!(decode::<3>("TWF"), None);
        assert_eq!(decode::<3>("TWFuT"), None);
        assert_eq!(decode::<3>("TW+u"), None);
        assert_eq!(decode::<2>("TWF"), None);
    }
}
