use super::*;
use anyhow::{Context, bail};
use image::metadata::Orientation;
use nakar_language::t;
use std::io::{Cursor, Write};
use tempfile::NamedTempFile;

// Compositing before rotating avoids multiple JPEG passes and intermediate crops.
fn orientation(exif: &mut [u8], ops: &[String]) -> u8 {
    let tiff = if exif.starts_with(b"Exif\0\0") {
        &mut exif[6..]
    } else {
        exif
    };
    let mut n = Orientation::remove_from_exif_chunk(tiff).map_or(1, Orientation::to_exif);
    for op in ops {
        let table = match op.as_str() {
            "r" => [6, 7, 8, 5, 2, 3, 4, 1],
            "l" => [8, 5, 6, 7, 4, 1, 2, 3],
            "h" => [2, 1, 4, 3, 6, 5, 8, 7],
            "v" => [4, 3, 2, 1, 8, 7, 6, 5],
            _ => unreachable!(),
        };
        n = table[usize::from(n - 1)];
    }
    n
}
fn transform(data: &[u8], w: u32, h: u32, n: u8) -> (Vec<u8>, u32, u32) {
    let (width, height) = if n >= 5 { (h, w) } else { (w, h) };
    let step = data.len() / (w as usize * h as usize);
    let mut output = vec![0; data.len()];
    for (i, pixel) in data.chunks_exact(step).enumerate() {
        let x = i % w as usize;
        let y = i / w as usize;
        let (mut a, mut b) = if n >= 5 { (y, x) } else { (x, y) };
        if matches!(n, 2 | 3 | 6 | 7) {
            a = width as usize - 1 - a
        }
        if matches!(n, 3 | 4 | 7 | 8) {
            b = height as usize - 1 - b
        }
        let j = (b * width as usize + a) * step;
        output[j..j + step].copy_from_slice(pixel);
    }
    (output, width, height)
}
fn exif_jpeg(data: &mut [u8]) -> Option<&mut [u8]> {
    if !data.starts_with(&[255, 216]) {
        return None;
    }
    let mut i = 2;
    while data.get(i) == Some(&255) {
        i += 1;
        while data.get(i) == Some(&255) {
            i += 1
        }
        let mark = *data.get(i)?;
        if mark == 0xda || mark == 0xd9 {
            return None;
        }
        i += 1;
        let long = u16::from_be_bytes(data.get(i..i + 2)?.try_into().ok()?) as usize;
        if long < 2 {
            return None;
        }
        if mark == 0xe1 && data.get(i + 2..i + long)?.starts_with(b"Exif\0\0") {
            return data.get_mut(i + 2..i + long);
        }
        i += long;
    }
    None
}
fn jpeg(p: &Path, output: &Path, ops: &[String]) -> Result<bool> {
    let mut bytes = fs::read(p)?;
    let n = orientation(exif_jpeg(&mut bytes).unwrap_or_default(), ops);
    let options: &[&str] = match n {
        2 => &["-flip", "horizontal"],
        3 => &["-rotate", "180"],
        4 => &["-flip", "vertical"],
        5 => &["-transpose"],
        6 => &["-rotate", "90"],
        7 => &["-transverse"],
        8 => &["-rotate", "270"],
        _ => &[],
    };
    let mut child = Command::new("jpegtran")
        .env("LC_ALL", "C")
        .args(["-copy", "all", "-perfect"])
        .args(options)
        .stdin(Stdio::piped())
        .stdout(fs::File::create(output)?)
        .stderr(Stdio::piped())
        .spawn()?;
    let shipment = child.stdin.take().unwrap().write_all(&bytes);
    let r = child.wait_with_output()?;
    if !r.status.success() {
        // untranslated: from here
        if String::from_utf8_lossy(&r.stderr).contains("not perfect") {
            // untranslated: to here
            return Ok(false);
        }
        bail!("{}", String::from_utf8_lossy(&r.stderr))
    }
    shipment?;
    Ok(true)
}

// Original chunks are preserved (profile, text, transparency, EXIF).
// Only dimensions, orientation, and compressed pixel data change.
fn blocks(bytes: &[u8]) -> Result<Vec<std::ops::Range<usize>>> {
    let mut i = 8;
    let mut parts = vec![];
    while i < bytes.len() {
        let len =
            u32::from_be_bytes(bytes.get(i..i + 4).context("PNG truncado")?.try_into()?) as usize;
        let end = i + 12 + len;
        ensure!(end <= bytes.len(), "PNG truncado");
        parts.push(i..end);
        i = end;
    }
    Ok(parts)
}
fn crc(b: &mut [u8]) {
    let end = b.len() - 4;
    let sum = crc32fast::hash(&b[4..end]);
    b[end..].copy_from_slice(&sum.to_be_bytes());
}
fn png(p: &Path, output: &Path, ops: &[String]) -> Result<bool> {
    let mut bytes = fs::read(p)?;
    let mut reader = png::Decoder::new(Cursor::new(&bytes)).read_info()?;
    if reader.info().animation_control.is_some() {
        return Ok(false);
    }
    let mut data = vec![0; reader.output_buffer_size().context(t("PNG too large"))?];
    let f = reader.next_frame(&mut data)?;
    let palette = reader.info().palette.clone();
    drop(reader);
    let parts = blocks(&bytes)?;
    let mut n = orientation(&mut [], ops);
    for r in &parts {
        let b = &mut bytes[r.clone()];
        if &b[4..8] == b"eXIf" {
            let end = b.len() - 4;
            n = orientation(&mut b[8..end], ops);
            crc(b);
        }
    }
    // Indexed or grayscale images may pack 2, 4, or 8 pixels per byte.
    let bits = f.bit_depth as usize;
    let (pixels, w, h) = if bits < 8 {
        let by_byte = 8 / bits;
        let scroll = |x: usize| 8 - bits * (1 + x % by_byte);
        let mut indexes = Vec::with_capacity(f.width as usize * f.height as usize);
        for row in data.chunks_exact(f.line_size) {
            for x in 0..f.width as usize {
                indexes.push((row[x / by_byte] >> scroll(x)) & ((1 << bits) - 1));
            }
        }
        let (turned, w, h) = transform(&indexes, f.width, f.height, n);
        let step = (w as usize).div_ceil(by_byte);
        let mut packaged = vec![0; step * h as usize];
        for (y, row) in turned.chunks_exact(w as usize).enumerate() {
            for (x, &value) in row.iter().enumerate() {
                packaged[y * step + x / by_byte] |= value << scroll(x);
            }
        }
        (packaged, w, h)
    } else {
        transform(&data, f.width, f.height, n)
    };
    let mut fresh = vec![];
    let mut encoder = png::Encoder::new(&mut fresh, w, h);
    encoder.set_depth(f.bit_depth);
    encoder.set_color(f.color_type);
    if let Some(palette) = palette {
        encoder.set_palette(palette)
    }
    let mut writer = encoder.write_header()?;
    writer.write_image_data(&pixels)?;
    writer.finish()?;
    let compressed = blocks(&fresh)?;
    let mut out = fs::File::create(output)?;
    out.write_all(&bytes[..8])?;
    let mut written = false;
    for r in parts {
        let b = &mut bytes[r];
        match &b[4..8] {
            b"IHDR" => out.write_all(&fresh[8..33])?,
            b"IDAT" => {
                if !written {
                    for part in &compressed {
                        let c = &fresh[part.clone()];
                        if &c[4..8] == b"IDAT" {
                            out.write_all(c)?;
                        }
                    }
                    written = true;
                }
            }
            _ => out.write_all(b)?,
        }
    }
    Ok(written)
}
fn webp(p: &Path, output: &Path, ops: &[String]) -> Result<bool> {
    use image_webp::{ColorType, WebPDecoder, WebPEncoder};
    let mut reader = WebPDecoder::new(std::io::BufReader::new(fs::File::open(p)?))?;
    if reader.is_animated() {
        return Ok(false);
    }
    let mut exif = reader.exif_metadata()?.unwrap_or_default();
    let n = orientation(&mut exif, ops);
    let (w, h) = reader.dimensions();
    let mut data = vec![0; reader.output_buffer_size().context(t("WebP too large"))?];
    reader.read_image(&mut data)?;
    let (pixels, w, h) = transform(&data, w, h, n);
    let mut enc = WebPEncoder::new(fs::File::create(output)?);
    enc.set_exif_metadata(exif);
    enc.set_xmp_metadata(reader.xmp_metadata()?.unwrap_or_default());
    enc.set_icc_profile(reader.icc_profile()?.unwrap_or_default());
    enc.encode(
        &pixels,
        w,
        h,
        if reader.has_alpha() {
            ColorType::Rgba8
        } else {
            ColorType::Rgb8
        },
    )?;
    Ok(true)
}
fn bmp(p: &Path, output: &Path, ops: &[String]) -> Result<bool> {
    let original = fs::read(p)?;
    // BITMAPINFOHEADER 24-bit RGB only, no palette or extended profiles.
    if original.len() < 54
        || original[10..18] != [54, 0, 0, 0, 40, 0, 0, 0]
        || original[28..34] != [24, 0, 0, 0, 0, 0]
    {
        return Ok(false);
    }
    let img = image::load_from_memory_with_format(&original, image::ImageFormat::Bmp)?.into_rgb8();
    let (pixels, w, h) = transform(
        img.as_raw(),
        img.width(),
        img.height(),
        orientation(&mut [], ops),
    );
    let mut bytes = vec![];
    image::codecs::bmp::BmpEncoder::new(&mut bytes).encode(
        &pixels,
        w,
        h,
        image::ExtendedColorType::Rgb8,
    )?;
    bytes[38..46].copy_from_slice(&original[38..46]);
    fs::write(output, bytes)?;
    Ok(true)
}
fn temporal(p: &Path) -> std::io::Result<NamedTempFile> {
    tempfile::Builder::new()
        .prefix(".nakar-")
        .suffix(".png")
        .tempfile_in(folder(p))
}
pub fn rotate(p: &Path, ops: &[String]) -> i32 {
    if !p.is_file()
        || ops.is_empty()
        || ops
            .iter()
            .any(|s| !matches!(s.as_str(), "r" | "l" | "h" | "v"))
    {
        return 2;
    }
    let convert = match extension(p).as_str() {
        "jpg" | "jpeg" => jpeg,
        "png" => png,
        "webp" => webp,
        "bmp" => bmp,
        _ => return 6,
    };
    let Ok(t) = temporal(p) else { return 4 };
    let Ok(date) = p.metadata().and_then(|m| m.modified()) else {
        return 2;
    };
    match convert(p, t.path(), ops) {
        Ok(false) => 6,
        Ok(true) => trash::substitute(p, t.path(), Some(date)).unwrap_or(2),
        Err(e) => {
            eprintln!("Could not rotate: {e}");
            2
        }
    }
}
pub fn edit(p: &Path) -> i32 {
    let Some(satty) = glib::find_program_in_path("satty") else {
        return 3;
    };
    let Ok(t) = temporal(p) else { return 4 };
    let Ok(date) = p.metadata().and_then(|m| m.modified()) else {
        return 1;
    };
    // Satty interprets % signs in the output as date tokens.
    let Ok(input) = p.canonicalize() else {
        return 1;
    };
    let r = Command::new(satty)
        .current_dir(folder(p))
        .arg("--filename")
        .arg(input)
        .arg("--output-filename")
        .arg(t.path().file_name().unwrap())
        .args(["--copy-command", "wl-copy", "--early-exit"])
        .status();
    if !r.is_ok_and(|s| s.success()) || image::open(t.path()).is_err() {
        return 1;
    }
    if extension(p) != "png" {
        let copy = p.with_file_name(format!(
            "{}_editada.png",
            p.file_stem().unwrap_or_default().to_string_lossy()
        ));
        if let Err(e) = t.persist_noclobber(copy) {
            eprintln!("Could not save the edited copy: {e}");
            return 4;
        }
        return 1;
    }
    if fs::read(p).ok() == fs::read(t.path()).ok() {
        return 1;
    }
    trash::substitute(p, t.path(), Some(date)).unwrap_or(1)
}

#[test]
fn combine_orientations() {
    let data = [1, 2, 3, 4, 5, 6];
    for n in 1..=8 {
        for (op, step) in [("r", 6), ("l", 8), ("h", 2), ("v", 4)] {
            let mut exif =
                *b"II*\x00\x08\x00\x00\x00\x01\x00\x12\x01\x03\x00\x01\x00\x00\x00\x01\x00\x00\x00";
            exif[18] = n;
            let combined = orientation(&mut exif, &[op.into()]);
            let (first, w, h) = transform(&data, 3, 2, n);
            assert_eq!(
                transform(&first, w, h, step),
                transform(&data, 3, 2, combined)
            );
            assert_eq!(exif[18], 1);
        }
    }
}
