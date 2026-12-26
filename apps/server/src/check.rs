//! What anyone sends, before it is kept or shown to someone else.

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use gummi_community::{MAX_IMAGE_BYTES, MAX_IMAGES, Refusal};

const MAX_SIDE: u32 = 2560;

/// One line, or several with `lines`. Without anything that hides or reorders what is read.
pub fn text(text: &str, length: std::ops::RangeInclusive<usize>, lines: bool) -> Checked<String> {
    let text = text.replace("\r\n", "\n");
    let text = text.trim();
    let misleads = |c: char| {
        (c.is_control() && !(lines && c == '\n'))
            || matches!(c, '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}')
    };
    // The joiner is part of many emoji.
    let bad = text.chars().any(|c| c != '\u{200d}' && misleads(c));
    if bad || !length.contains(&text.chars().count()) {
        return Err(Refusal::BadText);
    }
    Ok(text.to_owned())
}

type Checked<T> = Result<T, Refusal>;

pub fn images(encoded: &[String]) -> Checked<Vec<Vec<u8>>> {
    if encoded.len() > MAX_IMAGES {
        return Err(Refusal::BadImage);
    }
    let decode = |text: &String| {
        let bytes = STANDARD.decode(text).ok()?;
        (bytes.len() <= MAX_IMAGE_BYTES && is_plain_webp(&bytes)).then_some(bytes)
    };
    let images: Option<_> = encoded.iter().map(decode).collect();
    images.ok_or(Refusal::BadImage)
}

/// A still WebP that only has the picture. Others can say where and with what it was made.
fn is_plain_webp(bytes: &[u8]) -> bool {
    let Some((b"RIFF", rest)) = bytes.split_first_chunk::<4>() else {
        return false;
    };
    let Some((size, rest)) = rest.split_first_chunk::<4>() else {
        return false;
    };
    let Some((b"WEBP", mut rest)) = rest.split_first_chunk::<4>() else {
        return false;
    };
    if u32::from_le_bytes(*size) as usize + 8 != bytes.len() {
        return false;
    }
    let mut sides = None;
    while !rest.is_empty() {
        let Some((name, after)) = rest.split_first_chunk::<4>() else {
            return false;
        };
        let Some((size, after)) = after.split_first_chunk::<4>() else {
            return false;
        };
        let size = u32::from_le_bytes(*size) as usize;
        let Some(content) = after.get(..size) else {
            return false;
        };
        match name {
            b"VP8 " => sides = lossy_sides(content),
            b"VP8L" => sides = lossless_sides(content),
            b"VP8X" | b"ALPH" | b"ICCP" => {}
            _ => return false,
        }
        rest = after.get(size + size % 2..).unwrap_or_default();
    }
    sides.is_some_and(|(w, h)| (1..=MAX_SIDE).contains(&w) && (1..=MAX_SIDE).contains(&h))
}

fn lossy_sides(content: &[u8]) -> Option<(u32, u32)> {
    let [_, _, _, 0x9d, 0x01, 0x2a, a, b, c, d, ..] = *content else {
        return None;
    };
    let side = |low, high| u32::from(u16::from_le_bytes([low, high]) & 0x3fff);
    Some((side(a, b), side(c, d)))
}

fn lossless_sides(content: &[u8]) -> Option<(u32, u32)> {
    let [0x2f, a, b, c, d, ..] = *content else {
        return None;
    };
    let bits = u32::from_le_bytes([a, b, c, d]);
    Some(((bits & 0x3fff) + 1, ((bits >> 14) & 0x3fff) + 1))
}

/// To search without minding capitals or accents.
pub fn fold(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ä' | 'ã' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'ö' | 'õ' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ñ' => 'n',
            'ç' => 'c',
            other => other,
        })
        .collect()
}

#[cfg(test)]
pub mod tests {
    use super::*;

    pub fn webp(extra: &[(&[u8; 4], &[u8])]) -> Vec<u8> {
        let mut chunks = Vec::new();
        let picture: &[u8] = &[0x2f, 9, 0, 0, 0, 0];
        for (name, content) in [(b"VP8L", picture)].iter().chain(extra) {
            chunks.extend_from_slice(*name);
            chunks.extend_from_slice(&(content.len() as u32).to_le_bytes());
            chunks.extend_from_slice(content);
            chunks.extend(std::iter::repeat_n(0, content.len() % 2));
        }
        let mut bytes = b"RIFF".to_vec();
        bytes.extend_from_slice(&(chunks.len() as u32 + 4).to_le_bytes());
        bytes.extend_from_slice(b"WEBP");
        bytes.extend(chunks);
        bytes
    }

    #[test]
    fn only_pictures_that_say_nothing_else_are_kept() {
        let good = webp(&[]);
        assert!(is_plain_webp(&good));
        assert!(!is_plain_webp(&webp(&[(b"EXIF", b"place")])));
        assert!(!is_plain_webp(&webp(&[(b"XMP ", b"name")])));
        assert!(!is_plain_webp(&[good.as_slice(), b"more"].concat()));
        assert!(!is_plain_webp(b"\x89PNG\r\n\x1a\n"));
        for length in 0..good.len() {
            assert!(!is_plain_webp(&good[..length]), "{length}");
        }
    }

    #[test]
    fn text_cannot_mislead() {
        assert_eq!(text(" a\r\nb ", 1..=5, true).unwrap(), "a\nb");
        assert!(text("👩‍🚀", 1..=5, false).is_ok());
        for bad in ["a\nb", "a\u{202e}b", "a\u{0}", "", "   ", "123456"] {
            assert!(text(bad, 1..=5, false).is_err(), "{bad:?}");
        }
    }
}
