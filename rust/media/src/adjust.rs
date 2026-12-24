//! Photo retouching (`nakar photo adjust PATH JSON [--copy]`).
//!
//! Applies the exact geometry of `Editor.qml` and the shader of
//! `components/Nakar/Nacre/shaders/adjust.frag`, preserving EXIF (orientation 1),
//! ICC profile, transparency, and modification time when overwriting.

use nakar_language::t;
use std::fs;
use std::io::{Cursor, Write};
use std::path::{Path, PathBuf};
use std::thread;

use anyhow::{Context, Result, bail};
use image::codecs::jpeg::JpegEncoder;
use image::metadata::Orientation;
use image::{DynamicImage, ImageReader, Limits};
use serde::Deserialize;
use tempfile::NamedTempFile;

use crate::{extension, folder, trash};

const QUALITY_JPEG: u8 = 94;

#[derive(Debug, Default, Deserialize)]
struct Params {
    #[serde(default)]
    turn: i32,
    #[serde(default)]
    fh: bool,
    #[serde(default)]
    fv: bool,
    #[serde(default)]
    angle: f32,
    #[serde(default)]
    crop: Option<[f32; 4]>,
    #[serde(default)]
    light: f32,
    #[serde(default)]
    contrast: f32,
    #[serde(default)]
    high: f32,
    #[serde(default)]
    shade: f32,
    #[serde(default)]
    sat: f32,
    #[serde(default)]
    warm: f32,
    #[serde(default)]
    tint: f32,
    #[serde(default)]
    fade: f32,
    #[serde(default)]
    vig: f32,
}

#[derive(Default)]
struct Metadata {
    orientation: u8,
    exif_tiff: Option<Vec<u8>>, // TIFF bytes (without "Exif\0\0" prefix) with orientation=1
    icc_blocks_jpeg: Vec<Vec<u8>>,
    icc_raw: Option<Vec<u8>>,
    xmp: Option<Vec<u8>>,
}

pub fn main(args: &[String]) -> i32 {
    let mut pos: Vec<&str> = Vec::new();
    let mut copy = false;
    for a in args {
        if a == "--copy" {
            copy = true;
        } else {
            pos.push(a);
        }
    }
    let [path_s, json_s] = pos.as_slice() else {
        eprintln!("Usage: nakar photo adjust FILE JSON [--copy]");
        return 2;
    };
    let p = Path::new(path_s);
    if !p.is_file() {
        return 2;
    }
    let ext = extension(p);
    if !matches!(ext.as_str(), "jpg" | "jpeg" | "png" | "webp" | "bmp") {
        return 6;
    }
    let Ok(params) = serde_json::from_str::<Params>(json_s) else {
        eprintln!("Invalid adjustments JSON");
        return 2;
    };

    let Ok(date) = p.metadata().and_then(|m| m.modified()) else {
        return 2;
    };
    let Ok(tmp) = tempfile::Builder::new()
        .prefix(".nakar-")
        .suffix(&format!(".{ext}"))
        .tempfile_in(folder(p))
    else {
        return 4;
    };

    if let Err(e) = process_and_save(p, &ext, &params, tmp.path()) {
        eprintln!("Could not adjust: {e}");
        return 2;
    }

    if copy {
        match save_copy(p, tmp) {
            Ok(dest) => {
                println!("{}", dest.display());
                0
            }
            Err(e) => {
                eprintln!("Could not save a copy: {e}");
                4
            }
        }
    } else {
        match trash::substitute(p, tmp.path(), Some(date)) {
            Ok(code) => {
                println!("{}", p.display());
                code
            }
            Err(e) => {
                eprintln!("Could not replace: {e}");
                2
            }
        }
    }
}

fn save_copy(orig: &Path, mut tmp: NamedTempFile) -> Result<PathBuf> {
    let dir = folder(orig);
    let stem = orig
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    let ext = orig
        .extension()
        .map(|e| format!(".{}", e.to_string_lossy()))
        .unwrap_or_default();

    for i in 1u32..10_000 {
        let name = if i == 1 {
            format!("{stem} (editada){ext}")
        } else {
            format!("{stem} (editada {i}){ext}")
        };
        let dest = dir.join(name);
        match tmp.persist_noclobber(&dest) {
            Ok(_) => return Ok(dest),
            Err(e) if e.error.kind() == std::io::ErrorKind::AlreadyExists => {
                tmp = e.file;
            }
            Err(e) => return Err(e.error.into()),
        }
    }
    bail!("{}", t("too many edited copies"))
}

fn process_and_save(p: &Path, ext: &str, params: &Params, output: &Path) -> Result<()> {
    let bytes = fs::read(p)?;
    let meta = read_metadata(&bytes, ext);

    let mut reader = ImageReader::new(Cursor::new(&bytes))
        .with_guessed_format()
        .context(t("unrecognized format"))?;
    let mut lim = Limits::default();
    lim.max_image_width = Some(32_768);
    lim.max_image_height = Some(32_768);
    lim.max_alloc = Some(512 * 1024 * 1024);
    reader.limits(lim);
    let img = reader.decode().context(t("unreadable image"))?;

    let has_alpha = img.color().has_alpha() && !matches!(ext, "jpg" | "jpeg" | "bmp");
    let (pixels, w, h) = if has_alpha {
        let rgba = img.into_rgba8();
        let (w, h) = (rgba.width() as usize, rgba.height() as usize);
        apply_pipeline::<4>(rgba.into_raw(), w, h, meta.orientation, params)
    } else {
        let rgb = img.into_rgb8();
        let (w, h) = (rgb.width() as usize, rgb.height() as usize);
        apply_pipeline::<3>(rgb.into_raw(), w, h, meta.orientation, params)
    };

    write_output(output, ext, &pixels, w as u32, h as u32, has_alpha, &meta)
}

/// Applies geometry (EXIF, turn, fh/fv, angle+crop) and color (`adjust.frag`) in parallel.
fn apply_pipeline<const C: usize>(
    mut src: Vec<u8>,
    mut w: usize,
    mut h: usize,
    orient_exif: u8,
    p: &Params,
) -> (Vec<u8>, usize, usize) {
    // 1. EXIF orientation.
    if orient_exif > 1 && orient_exif <= 8 {
        let (g, nw, nh) = transform_d_4::<C>(&src, w, h, orient_exif);
        src = g;
        w = nw;
        h = nh;
    }

    // 2. turn (quarter turns right: 1->90° CW = EXIF 6, 2->180° = EXIF 3, 3->270° CW = EXIF 8).
    let turn = p.turn.rem_euclid(4);
    let orient_turn = match turn {
        1 => 6,
        2 => 3,
        3 => 8,
        _ => 1,
    };
    if orient_turn != 1 {
        let (g, nw, nh) = transform_d_4::<C>(&src, w, h, orient_turn);
        src = g;
        w = nw;
        h = nh;
    }

    // 3. fh / fv.
    if p.fh {
        let (g, nw, nh) = transform_d_4::<C>(&src, w, h, 2);
        src = g;
        w = nw;
        h = nh;
    }
    if p.fv {
        let (g, nw, nh) = transform_d_4::<C>(&src, w, h, 4);
        src = g;
        w = nw;
        h = nh;
    }

    // 4. Crop rectangle over (w, h).
    let [cx, cy, cw_f, ch_f] = p.crop.unwrap_or([0.0, 0.0, 1.0, 1.0]);
    let x0 = (cx.clamp(0.0, 1.0) * w as f32).round() as usize;
    let y0 = (cy.clamp(0.0, 1.0) * h as f32).round() as usize;
    let x0 = x0.min(w.saturating_sub(1));
    let y0 = y0.min(h.saturating_sub(1));
    let cw = ((cw_f.clamp(0.0, 1.0) * w as f32).round() as usize)
        .max(1)
        .min(w - x0);
    let ch = ((ch_f.clamp(0.0, 1.0) * h as f32).round() as usize)
        .max(1)
        .min(h - y0);

    // 5. angle (-45..45) + crop + adjust.frag in a single parallel row pass.
    let angle = p.angle.clamp(-45.0, 45.0);
    let uses_angle = angle.abs() >= 1e-4;
    let a = angle.to_radians();
    let cos_a = a.cos();
    let without_a = a.sin();
    let scale = a.abs().cos()
        + a.abs().sin() * (w as f32 / h.max(1) as f32).max(h as f32 / w.max(1) as f32);
    let inv_scale = 1.0 / scale;
    let mid_x = w as f32 * 0.5;
    let mid_y = h as f32 * 0.5;

    let light_mul = p.light.clamp(-1.0, 1.0).exp2();
    let warm = p.warm.clamp(-1.0, 1.0);
    let tint = p.tint.clamp(-1.0, 1.0);
    let shade = p.shade.clamp(-1.0, 1.0);
    let high = p.high.clamp(-1.0, 1.0);
    let contrast = p.contrast.clamp(-1.0, 1.0);
    let sat = p.sat.clamp(-1.0, 1.0);
    let fade = p.fade.clamp(0.0, 1.0);
    let vig = p.vig.clamp(0.0, 1.0);

    let has_color = p.light != 0.0
        || warm != 0.0
        || tint != 0.0
        || shade != 0.0
        || high != 0.0
        || contrast != 0.0
        || sat != 0.0
        || fade != 0.0
        || vig != 0.0;

    let mut out = vec![0u8; cw * ch * C];
    let n_threads = thread::available_parallelism()
        .map(usize::from)
        .unwrap_or(2)
        .clamp(1, 8)
        .min(ch.max(1));
    let rows_per_thread = ch.div_ceil(n_threads);
    let src_ref = src.as_slice();

    thread::scope(|s| {
        for (block_idx, chunk) in out.chunks_mut(rows_per_thread * cw * C).enumerate() {
            let y_ini = block_idx * rows_per_thread;
            let n_rows = chunk.len() / (cw * C);
            s.spawn(move || {
                let w_max = (w - 1) as f32;
                let h_max = (h - 1) as f32;
                let inv_cw = 1.0 / cw as f32;
                let inv_ch = 1.0 / ch as f32;

                for ry in 0..n_rows {
                    let dy_crop = y_ini + ry;
                    let gy = (y0 + dy_crop) as f32 + 0.5;
                    let v = (dy_crop as f32 + 0.5) * inv_ch;
                    let row_dst = &mut chunk[ry * cw * C..(ry + 1) * cw * C];

                    for rx in 0..cw {
                        let px: [u8; C] = if uses_angle {
                            let gx = (x0 + rx) as f32 + 0.5;
                            let ux = (gx - mid_x) * inv_scale;
                            let uy = (gy - mid_y) * inv_scale;
                            let sx = (mid_x + ux * cos_a + uy * without_a - 0.5).clamp(0.0, w_max);
                            let sy = (mid_y - ux * without_a + uy * cos_a - 0.5).clamp(0.0, h_max);
                            sample_bilinear::<C>(src_ref, w, h, sx, sy)
                        } else {
                            let off = ((y0 + dy_crop) * w + (x0 + rx)) * C;
                            let mut p_arr = [0u8; C];
                            p_arr.copy_from_slice(&src_ref[off..off + C]);
                            p_arr
                        };

                        if !has_color {
                            row_dst[rx * C..rx * C + C].copy_from_slice(&px);
                            continue;
                        }

                        let mut r = f32::from(px[0]) * (1.0 / 255.0);
                        let mut g = f32::from(px[1]) * (1.0 / 255.0);
                        let mut b = f32::from(px[2]) * (1.0 / 255.0);

                        // Exacto a `components/Nakar/Nacre/shaders/adjust.frag`:
                        r *= light_mul * (1.0 + 0.22 * warm);
                        g *= light_mul * (1.0 - 0.12 * tint);
                        b *= light_mul * (1.0 - 0.22 * warm);

                        let l = (0.2126 * r + 0.7152 * g + 0.0722 * b).clamp(0.0, 1.0);
                        let sh = 1.0 + 0.8 * shade * (1.0 - l) * (1.0 - l);
                        let hi = 0.35 * high * l * l;
                        r = r * sh + hi;
                        g = g * sh + hi;
                        b = b * sh + hi;

                        let cmul = 1.0 + 0.6 * contrast;
                        r = (r - 0.5) * cmul + 0.5;
                        g = (g - 0.5) * cmul + 0.5;
                        b = (b - 0.5) * cmul + 0.5;

                        let l2 = 0.2126 * r + 0.7152 * g + 0.0722 * b;
                        let smul = 1.0 + sat;
                        r = l2 + (r - l2) * smul;
                        g = l2 + (g - l2) * smul;
                        b = l2 + (b - l2) * smul;

                        let fmul = 1.0 - 0.25 * fade;
                        let fadd = 0.16 * fade;
                        r = r * fmul + fadd;
                        g = g * fmul + fadd;
                        b = b * fmul + fadd;

                        if vig > 0.0 {
                            let u = (rx as f32 + 0.5) * inv_cw;
                            let d = (u - 0.5).hypot(v - 0.5) * std::f32::consts::SQRT_2;
                            let t = ((d - 0.35) / 0.65).clamp(0.0, 1.0);
                            let ss = t * t * (3.0 - 2.0 * t);
                            let vmul = 1.0 - 0.75 * vig * ss;
                            r *= vmul;
                            g *= vmul;
                            b *= vmul;
                        }

                        row_dst[rx * C] = (r.clamp(0.0, 1.0) * 255.0).round() as u8;
                        row_dst[rx * C + 1] = (g.clamp(0.0, 1.0) * 255.0).round() as u8;
                        row_dst[rx * C + 2] = (b.clamp(0.0, 1.0) * 255.0).round() as u8;
                        if C == 4 {
                            row_dst[rx * C + 3] = px[3];
                        }
                    }
                }
            });
        }
    });

    (out, cw, ch)
}

#[inline]
fn sample_bilinear<const C: usize>(src: &[u8], w: usize, h: usize, sx: f32, sy: f32) -> [u8; C] {
    let x0 = sx.floor() as usize;
    let y0 = sy.floor() as usize;
    let x1 = (x0 + 1).min(w - 1);
    let y1 = (y0 + 1).min(h - 1);
    let fx = sx - x0 as f32;
    let fy = sy - y0 as f32;
    let w00 = (1.0 - fx) * (1.0 - fy);
    let w10 = fx * (1.0 - fy);
    let w01 = (1.0 - fx) * fy;
    let w11 = fx * fy;

    let o00 = (y0 * w + x0) * C;
    let o10 = (y0 * w + x1) * C;
    let o01 = (y1 * w + x0) * C;
    let o11 = (y1 * w + x1) * C;

    let mut out = [0u8; C];
    for c in 0..C {
        let v = f32::from(src[o00 + c]) * w00
            + f32::from(src[o10 + c]) * w10
            + f32::from(src[o01 + c]) * w01
            + f32::from(src[o11 + c]) * w11;
        out[c] = v.round().clamp(0.0, 255.0) as u8;
    }
    out
}

fn transform_d_4<const C: usize>(src: &[u8], w: usize, h: usize, n: u8) -> (Vec<u8>, usize, usize) {
    let (nw, nh) = if n >= 5 { (h, w) } else { (w, h) };
    let mut out = vec![0u8; src.len()];
    for y in 0..h {
        for x in 0..w {
            let (mut a, mut b) = if n >= 5 { (y, x) } else { (x, y) };
            if matches!(n, 2 | 3 | 6 | 7) {
                a = nw - 1 - a;
            }
            if matches!(n, 3 | 4 | 7 | 8) {
                b = nh - 1 - b;
            }
            let si = (y * w + x) * C;
            let di = (b * nw + a) * C;
            out[di..di + C].copy_from_slice(&src[si..si + C]);
        }
    }
    (out, nw, nh)
}

// ---- Reading and reinserting metadata (EXIF with orientation=1 and ICC) ----

fn read_metadata(bytes: &[u8], ext: &str) -> Metadata {
    let mut m = Metadata {
        orientation: 1,
        ..Default::default()
    };
    match ext {
        "jpg" | "jpeg" => {
            if !bytes.starts_with(&[0xFF, 0xD8]) {
                return m;
            }
            let mut i = 2usize;
            while bytes.get(i) == Some(&0xFF) {
                i += 1;
                while bytes.get(i) == Some(&0xFF) {
                    i += 1;
                }
                let Some(&mark) = bytes.get(i) else { break };
                if mark == 0xDA || mark == 0xD9 {
                    break;
                }
                i += 1;
                let Some(len_b) = bytes.get(i..i + 2) else {
                    break;
                };
                let long = u16::from_be_bytes([len_b[0], len_b[1]]) as usize;
                if long < 2 || i + long > bytes.len() {
                    break;
                }
                let payload = &bytes[i + 2..i + long];
                if mark == 0xE1 && payload.starts_with(b"Exif\0\0") && m.exif_tiff.is_none() {
                    let mut tiff = payload[6..].to_vec();
                    if let Some(o) = Orientation::remove_from_exif_chunk(&mut tiff) {
                        m.orientation = o.to_exif();
                    }
                    m.exif_tiff = Some(tiff);
                } else if mark == 0xE2 && payload.starts_with(b"ICC_PROFILE\0") {
                    m.icc_blocks_jpeg.push(payload.to_vec());
                }
                i += long;
            }
        }
        "png" => {
            let mut i = 8usize;
            while i + 12 <= bytes.len() {
                let len = u32::from_be_bytes([bytes[i], bytes[i + 1], bytes[i + 2], bytes[i + 3]])
                    as usize;
                let end = i + 12 + len;
                if end > bytes.len() {
                    break;
                }
                let kind = &bytes[i + 4..i + 8];
                let data = &bytes[i + 8..i + 8 + len];
                if kind == b"eXIf" && m.exif_tiff.is_none() {
                    let mut tiff = data.to_vec();
                    if let Some(o) = Orientation::remove_from_exif_chunk(&mut tiff) {
                        m.orientation = o.to_exif();
                    }
                    m.exif_tiff = Some(tiff);
                } else if kind == b"iCCP" && m.icc_raw.is_none() {
                    m.icc_raw = Some(data.to_vec());
                }
                i = end;
            }
        }
        "webp" => {
            if let Ok(mut dec) = image_webp::WebPDecoder::new(Cursor::new(bytes)) {
                if let Ok(Some(mut exif)) = dec.exif_metadata() {
                    if let Some(o) = Orientation::remove_from_exif_chunk(&mut exif) {
                        m.orientation = o.to_exif();
                    }
                    m.exif_tiff = Some(exif);
                }
                m.icc_raw = dec.icc_profile().ok().flatten();
                m.xmp = dec.xmp_metadata().ok().flatten();
            }
        }
        _ => {}
    }
    m
}

fn write_output(
    output: &Path,
    ext: &str,
    pixels: &[u8],
    w: u32,
    h: u32,
    has_alpha: bool,
    meta: &Metadata,
) -> Result<()> {
    match ext {
        "jpg" | "jpeg" => {
            let mut raw = Vec::new();
            let img = DynamicImage::ImageRgb8(
                image::RgbImage::from_raw(w, h, pixels.to_vec()).context("RGB buffer")?, // untranslated
            );
            JpegEncoder::new_with_quality(&mut raw, QUALITY_JPEG).encode_image(&img)?;
            let mut out = fs::File::create(output)?;
            if raw.starts_with(&[0xFF, 0xD8]) {
                out.write_all(&[0xFF, 0xD8])?;
                if let Some(tiff) = &meta.exif_tiff
                    && tiff.len() + 8 <= u16::MAX as usize
                {
                    let len = (tiff.len() + 8) as u16;
                    out.write_all(&[0xFF, 0xE1])?;
                    out.write_all(&len.to_be_bytes())?;
                    out.write_all(b"Exif\0\0")?;
                    out.write_all(tiff)?;
                }
                for icc in &meta.icc_blocks_jpeg {
                    if icc.len() + 2 <= u16::MAX as usize {
                        let len = (icc.len() + 2) as u16;
                        out.write_all(&[0xFF, 0xE2])?;
                        out.write_all(&len.to_be_bytes())?;
                        out.write_all(icc)?;
                    }
                }
                out.write_all(&raw[2..])?;
            } else {
                out.write_all(&raw)?;
            }
            Ok(())
        }
        "png" => {
            let mut buf = Vec::new();
            let mut enc = png::Encoder::new(&mut buf, w, h);
            enc.set_depth(png::BitDepth::Eight);
            enc.set_color(if has_alpha {
                png::ColorType::Rgba
            } else {
                png::ColorType::Rgb
            });
            let mut wr = enc.write_header()?;
            wr.write_image_data(pixels)?;
            wr.finish()?;

            // Insert eXIf (orientation=1) and iCCP after IHDR (first 33 bytes).
            let mut out = fs::File::create(output)?;
            if buf.len() > 33 {
                out.write_all(&buf[..33])?;
                if let Some(tiff) = &meta.exif_tiff {
                    write_chunk_png(&mut out, b"eXIf", tiff)?;
                }
                if let Some(icc) = &meta.icc_raw {
                    write_chunk_png(&mut out, b"iCCP", icc)?;
                }
                out.write_all(&buf[33..])?;
            } else {
                out.write_all(&buf)?;
            }
            Ok(())
        }
        "webp" => {
            let mut enc = image_webp::WebPEncoder::new(fs::File::create(output)?);
            if let Some(tiff) = &meta.exif_tiff {
                enc.set_exif_metadata(tiff.clone());
            }
            if let Some(icc) = &meta.icc_raw {
                enc.set_icc_profile(icc.clone());
            }
            if let Some(xmp) = &meta.xmp {
                enc.set_xmp_metadata(xmp.clone());
            }
            enc.encode(
                pixels,
                w,
                h,
                if has_alpha {
                    image_webp::ColorType::Rgba8
                } else {
                    image_webp::ColorType::Rgb8
                },
            )?;
            Ok(())
        }
        "bmp" => {
            let mut bytes = Vec::new();
            image::codecs::bmp::BmpEncoder::new(&mut bytes).encode(
                pixels,
                w,
                h,
                image::ExtendedColorType::Rgb8,
            )?;
            fs::write(output, bytes)?;
            Ok(())
        }
        _ => bail!("{}", t("unsupported format")),
    }
}

fn write_chunk_png(out: &mut impl Write, kind: &[u8; 4], data: &[u8]) -> std::io::Result<()> {
    let mut crc = crc32fast::Hasher::new();
    crc.update(kind);
    crc.update(data);
    out.write_all(&(data.len() as u32).to_be_bytes())?;
    out.write_all(kind)?;
    out.write_all(data)?;
    out.write_all(&crc.finalize().to_be_bytes())
}
