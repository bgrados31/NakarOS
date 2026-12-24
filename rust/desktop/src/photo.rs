//! Copies of photos without what they carry inside: where and when they were taken, with which phone, comments. A theme or a wallpaper can
//! end up published, and nobody expects their address to be in it.
use anyhow::{Context, Result};
use image::{ImageDecoder, ImageReader, metadata::Orientation};
use std::{fs, io::Cursor, path::Path};

const PNG: &[u8] = b"\x89PNG\r\n\x1a\n";

/// The same image without its notes; `None` if it is not one of ours or it is cut short.
fn bare(b: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(b.len());
    if b.starts_with(&[0xff, 0xd8]) {
        out.extend(&b[..2]);
        let mut i = 2;
        loop {
            let (mark, long) = (
                *b.get(i + 1)?,
                usize::from(u16::from_be_bytes([*b.get(i + 2)?, *b.get(i + 3)?])),
            );
            if b[i] != 0xff || long < 2 {
                return None;
            }
            if mark == 0xda {
                out.extend(&b[i..]);
                return Some(out);
            }
            let part = b.get(i..i + 2 + long)?;
            // Stay: size (APP0), color (APP2, APP14) and the image itself
            if !matches!(mark, 0xe1 | 0xe3..=0xed | 0xef | 0xfe) {
                out.extend(part);
            }
            i += 2 + long;
        }
    }
    if b.starts_with(PNG) {
        out.extend(PNG);
        let mut i = PNG.len();
        while i < b.len() {
            let long = u32::from_be_bytes(b.get(i..i + 4)?.try_into().ok()?) as usize;
            let part = b.get(i..i.checked_add(long)?.checked_add(12)?)?;
            if !matches!(&part[4..8], b"eXIf" | b"tEXt" | b"zTXt" | b"iTXt" | b"tIME") {
                out.extend(part);
            }
            i += part.len();
        }
        return Some(out);
    }
    if b.starts_with(b"RIFF") && b.get(8..12)? == b"WEBP" {
        out.extend(&b[..12]);
        let mut i = 12;
        while i + 8 <= b.len() {
            let long = u32::from_le_bytes(b[i + 4..i + 8].try_into().ok()?) as usize;
            let end = (i.checked_add(8)?.checked_add(long)? + (long & 1)).min(b.len());
            let part = &b[i..end];
            if !matches!(&part[..4], b"EXIF" | b"XMP ") {
                let at = out.len();
                out.extend(part);
                if &part[..4] == b"VP8X" {
                    *out.get_mut(at + 8)? &= !0b1100; // it no longer announces them
                }
            }
            i = end;
        }
        let long = u32::try_from(out.len() - 8).ok()?;
        out[4..8].copy_from_slice(&long.to_le_bytes());
        return Some(out);
    }
    None
}

/// The photo as it should be shared, or an error if it can't be read as an image.
pub(super) fn clean(b: &[u8]) -> Result<Vec<u8>> {
    let mut d = ImageReader::new(Cursor::new(b))
        .with_guessed_format()?
        .into_decoder()
        .context(nakar_language::t("That image can’t be opened"))?;
    let turn = d.orientation().unwrap_or(Orientation::NoTransforms);
    // A phone photo says inside which way up it goes: without the note, it has to be really turned
    if turn == Orientation::NoTransforms
        && let Some(b) = bare(b)
    {
        return Ok(b);
    }
    let mut i = image::DynamicImage::from_decoder(d)?;
    i.apply_orientation(turn);
    let mut out = Cursor::new(vec![]);
    if b.starts_with(&[0xff, 0xd8]) {
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 94)
            .encode_image(&i.to_rgb8())?;
    } else if b.starts_with(PNG) {
        i.write_to(&mut out, image::ImageFormat::Png)?;
    } else {
        i.write_to(&mut out, image::ImageFormat::WebP)?;
    }
    Ok(out.into_inner())
}
pub(super) fn copy(from: &Path, to: &Path) -> Result<()> {
    Ok(fs::write(to, clean(&fs::read(from)?)?)?)
}

/// Cleans the photos of a folder where they are, except for `left`, for the ones that got there some other way.
pub(super) fn clean_all(d: &Path, left: &[String]) -> Result<()> {
    for e in fs::read_dir(d)?.flatten() {
        let (p, kind) = (e.path(), e.file_type()?);
        if left.iter().any(|n| e.file_name() == n.as_str()) {
            continue;
        }
        if kind.is_dir() {
            clean_all(&p, &[])?;
        } else if kind.is_file()
            && p.extension().and_then(|e| e.to_str()).is_some_and(|e| {
                ["jpg", "jpeg", "png", "webp"].contains(&e.to_lowercase().as_str())
            })
        {
            let before = fs::read(&p)?;
            let after = clean(&before)?;
            if after != before {
                super::themes::write_atomic(&p, &after)?;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn jpeg(turn: u8) -> Vec<u8> {
        let mut out = Cursor::new(vec![]);
        image::codecs::jpeg::JpegEncoder::new(&mut out)
            .encode_image(&image::RgbImage::from_pixel(
                8,
                4,
                image::Rgb([200, 90, 60]),
            ))
            .unwrap();
        // One note with the direction, as phones write it, and something private after it
        let mut note = b"Exif\0\0II*\0\x08\0\0\0\x01\0\x12\x01\x03\0\x01\0\0\0".to_vec();
        note.extend([turn, 0, 0, 0, 0, 0, 0, 0]);
        note.extend(b"Calle Falsa 123");
        let b = out.into_inner();
        let mut with = vec![0xff, 0xd8, 0xff, 0xe1];
        with.extend(u16::try_from(note.len() + 2).unwrap().to_be_bytes());
        with.extend(note);
        with.extend(&b[2..]);
        with
    }
    fn says(b: &[u8]) -> bool {
        b.windows(11).any(|w| w == b"Calle Falsa")
    }

    #[test]
    fn a_photo_loses_its_notes_and_keeps_its_way_up() {
        let b = jpeg(1);
        assert!(says(&b));
        let c = clean(&b).unwrap();
        assert!(!says(&c));
        let size = |b: &[u8]| {
            let i = image::load_from_memory(b).unwrap();
            (i.width(), i.height())
        };
        assert_eq!(size(&c), (8, 4));
        assert_eq!(
            clean(&c).unwrap(),
            c,
            "what is already clean stays the same"
        );
        let turned = clean(&jpeg(6)).unwrap();
        assert!(!says(&turned));
        assert_eq!(size(&turned), (4, 8));
    }

    #[test]
    fn png_and_webp_too() {
        for f in [image::ImageFormat::Png, image::ImageFormat::WebP] {
            let mut out = Cursor::new(vec![]);
            image::DynamicImage::new_rgb8(6, 6)
                .write_to(&mut out, f)
                .unwrap();
            let mut b = out.into_inner();
            if f == image::ImageFormat::Png {
                let mut c = 15u32.to_be_bytes().to_vec();
                c.extend(b"tEXtCalle Falsa 123\0\0\0\0");
                b.splice(33..33, c);
            } else {
                b.extend(b"EXIF\x0f\0\0\0Calle Falsa 123\0");
                let long = u32::try_from(b.len() - 8).unwrap().to_le_bytes();
                b[4..8].copy_from_slice(&long);
            }
            assert!(says(&b), "{f:?}");
            let c = bare(&b).unwrap();
            assert!(!says(&c), "{f:?}");
            assert!(image::load_from_memory(&c).is_ok(), "{f:?}");
        }
        assert!(clean(b"not a photo").is_err());
        assert!(bare(&[0xff, 0xd8, 0xff, 0xe1, 0xff, 0xff]).is_none());
    }
}
