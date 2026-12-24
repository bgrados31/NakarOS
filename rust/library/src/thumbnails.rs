//! On-demand thumbnail service (`nakar library thumbnails`).
//!
//! Reads JSON paths from stdin (`"/path"` or `null` to clear queue) and writes
//! `{"path":…,"thumb":…}` to stdout. LIFO queue (last requested comes out first),
//! max 4 low-priority threads, 512 px longest side, rotated per EXIF,
//! PNG if transparent and JPEG otherwise, atomic write, and 1 GiB -> 800 MiB pruning.

use std::fs;
use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Condvar, Mutex};
use std::thread;

use image::codecs::jpeg::JpegEncoder;
use image::imageops::FilterType;
use image::{DynamicImage, ImageReader, Limits};
use serde::Serialize;
use serde_json::Value;

use crate::common;
use crate::photos;

const SIDE_MAX: u32 = 512;
const PRUNE_LIMIT: u64 = 1024 * 1024 * 1024; // 1 GiB
const PRUNE_TARGET: u64 = 800 * 1024 * 1024; // 800 MiB

#[derive(Serialize)]
struct Response<'a> {
    path: &'a str,
    thumb: &'a str,
}

struct Queue {
    stack: Vec<String>,
    closed: bool,
}

pub fn main(_args: &[String]) -> i32 {
    if !common::die_with_parent() {
        return 0;
    }
    common::lower_priority();

    let dir = common::dir_cache().join("thumbnails");
    let _ = fs::create_dir_all(&dir);
    prune_cache(&dir);

    let state = Arc::new((
        Mutex::new(Queue {
            stack: Vec::new(),
            closed: false,
        }),
        Condvar::new(),
    ));
    let output = Arc::new(Mutex::new(()));
    let dir_arc = Arc::new(dir);

    let n_threads = common::background_threads();
    let mut workers = Vec::with_capacity(n_threads);
    for _ in 0..n_threads {
        let est = Arc::clone(&state);
        let out_lock = Arc::clone(&output);
        let dir_c = Arc::clone(&dir_arc);
        workers.push(thread::spawn(move || {
            loop {
                let path = {
                    let (mtx, cv) = &*est;
                    let Ok(mut queue) = mtx.lock() else { break };
                    while queue.stack.is_empty() && !queue.closed {
                        let Ok(g) = cv.wait(queue) else { return };
                        queue = g;
                    }
                    // LIFO: last requested comes out first.
                    match queue.stack.pop() {
                        Some(r) => r,
                        None => break,
                    }
                };
                let thumb = generate_or_search(Path::new(&path), &dir_c).unwrap_or_default();
                if respond(&out_lock, &path, &thumb).is_err() {
                    break;
                }
            }
        }));
    }

    let stdin = io::stdin();
    for line in stdin.lock().lines().map_while(Result::ok) {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let Ok(val) = serde_json::from_str::<Value>(trimmed) else {
            continue;
        };
        if val.is_null() {
            let (mtx, _) = &*state;
            if let Ok(mut queue) = mtx.lock() {
                queue.stack.clear();
            }
            continue;
        }
        let Some(path_s) = val.as_str() else {
            continue;
        };
        // If already cached, reply immediately without queuing.
        if let Some(ya) = search_in_cache(Path::new(path_s), &dir_arc) {
            if respond(&output, path_s, &ya).is_err() {
                break;
            }
            continue;
        }
        let (mtx, cv) = &*state;
        if let Ok(mut queue) = mtx.lock() {
            queue.stack.retain(|p| p != path_s);
            queue.stack.push(path_s.to_string());
            cv.notify_one();
        }
    }

    {
        let (mtx, cv) = &*state;
        if let Ok(mut queue) = mtx.lock() {
            queue.closed = true;
            cv.notify_all();
        }
    }
    for w in workers {
        let _ = w.join();
    }
    0
}

fn respond(lock: &Mutex<()>, path: &str, thumb: &str) -> io::Result<()> {
    let _g = lock.lock().map_err(|_| io::Error::other("lock"))?;
    let mut out = io::stdout().lock();
    serde_json::to_writer(&mut out, &Response { path, thumb })?;
    out.write_all(b"\n")?;
    out.flush()
}

fn key_cache(path: &Path) -> Option<String> {
    let meta = fs::metadata(path).ok()?;
    if !meta.is_file() {
        return None;
    }
    let mtime = common::mtime_ms(&meta);
    let size = meta.len();
    let mut buf = Vec::new();
    buf.extend_from_slice(path.as_os_str().as_encoded_bytes());
    buf.push(0);
    buf.extend_from_slice(mtime.to_string().as_bytes());
    buf.push(0);
    buf.extend_from_slice(size.to_string().as_bytes());
    Some(common::md5_hex(&buf))
}

fn search_in_cache(path: &Path, dir: &Path) -> Option<String> {
    let key = key_cache(path)?;
    for ext in ["jpg", "png"] {
        let cand = dir.join(format!("{key}.{ext}"));
        if cand.metadata().is_ok_and(|m| m.is_file() && m.len() > 0) {
            return Some(cand.to_string_lossy().into_owned());
        }
    }
    None
}

fn generate_or_search(path: &Path, dir: &Path) -> Option<String> {
    if let Some(ya) = search_in_cache(path, dir) {
        return Some(ya);
    }
    let key = key_cache(path)?;
    let ext = common::extension(path);

    if photos::es_video(&ext) || matches!(ext.as_str(), "heic" | "heif" | "avif" | "jxl") {
        let destination = dir.join(format!("{key}.jpg"));
        if generate_with_ffmpeg(path, &destination, photos::es_video(&ext)) {
            return Some(destination.to_string_lossy().into_owned());
        }
        return None;
    }

    if ext == "svg" || ext == "svgz" {
        return generate_svg(path, dir, &key);
    }

    generate_image(path, dir, &key)
}

fn generate_image(path: &Path, dir: &Path, key: &str) -> Option<String> {
    let orient = photos::read_exif(path).orientation;
    let mut reader = ImageReader::open(path).ok()?.with_guessed_format().ok()?;
    let mut lim = Limits::default();
    lim.max_image_width = Some(32_768);
    lim.max_image_height = Some(32_768);
    lim.max_alloc = Some(256 * 1024 * 1024);
    reader.limits(lim);

    let img = reader.decode().ok()?;
    let scaled = side_scale_max(img, SIDE_MAX);
    let turned = apply_orientation(scaled, orient);
    save_thumbnail(&turned, dir, key)
}

fn generate_svg(path: &Path, dir: &Path, key: &str) -> Option<String> {
    let data = fs::read(path).ok()?;
    let tree = resvg::usvg::Tree::from_data(&data, &resvg::usvg::Options::default()).ok()?;
    let sz = tree.size();
    if sz.width() <= 0.0 || sz.height() <= 0.0 {
        return None;
    }
    let scale = (SIDE_MAX as f32 / sz.width().max(sz.height())).min(4.0);
    let w = (sz.width() * scale).round().max(1.0) as u32;
    let h = (sz.height() * scale).round().max(1.0) as u32;
    let mut pixmap = resvg::tiny_skia::Pixmap::new(w, h)?;
    let tr = resvg::tiny_skia::Transform::from_scale(w as f32 / sz.width(), h as f32 / sz.height());
    resvg::render(&tree, tr, &mut pixmap.as_mut());

    // Un-premultiply alpha to preserve exact transparency.
    let mut rgba = Vec::with_capacity((w * h * 4) as usize);
    for p in pixmap.data().as_chunks::<4>().0 {
        let a = p[3];
        if a == 0 {
            rgba.extend_from_slice(&[0, 0, 0, 0]);
        } else if a == 255 {
            rgba.extend_from_slice(p);
        } else {
            let a32 = u32::from(a);
            rgba.push(((u32::from(p[0]) * 255 + a32 / 2) / a32).min(255) as u8);
            rgba.push(((u32::from(p[1]) * 255 + a32 / 2) / a32).min(255) as u8);
            rgba.push(((u32::from(p[2]) * 255 + a32 / 2) / a32).min(255) as u8);
            rgba.push(a);
        }
    }
    let img = DynamicImage::ImageRgba8(image::RgbaImage::from_raw(w, h, rgba)?);
    save_thumbnail(&img, dir, key)
}

fn generate_with_ffmpeg(origin: &Path, destination: &Path, es_video: bool) -> bool {
    let Some(dir) = destination.parent() else {
        return false;
    };
    let Ok(tmp) = tempfile::Builder::new().suffix(".jpg").tempfile_in(dir) else {
        return false;
    };
    let filter = format!("scale={SIDE_MAX}:{SIDE_MAX}:force_original_aspect_ratio=decrease");
    let attempts: &[bool] = if es_video { &[true, false] } else { &[false] };
    for &skip in attempts {
        let mut cmd = Command::new("ffmpeg");
        cmd.args(["-v", "error", "-nostdin", "-y"])
            .stdin(Stdio::null())
            .stderr(Stdio::null());
        if skip {
            cmd.args(["-ss", "2"]);
        }
        let ok = cmd
            .arg("-i")
            .arg(origin)
            .args([
                "-map",
                "0:v:0",
                "-an",
                "-frames:v",
                "1",
                "-vf",
                &filter,
                "-q:v",
                "4",
                "-threads",
                "1",
                "-update",
                "1",
            ])
            .arg(tmp.path())
            .status()
            .is_ok_and(|s| s.success());
        if ok && tmp.path().metadata().is_ok_and(|m| m.len() > 0) {
            return tmp.persist(destination).is_ok();
        }
    }
    false
}

pub(crate) fn side_scale_max(img: DynamicImage, max_side: u32) -> DynamicImage {
    let (w, h) = (img.width(), img.height());
    if w <= max_side && h <= max_side {
        return img;
    }
    img.resize(max_side, max_side, FilterType::Triangle)
}

fn apply_orientation(img: DynamicImage, orient: u32) -> DynamicImage {
    match orient {
        2 => img.fliph(),
        3 => img.rotate180(),
        4 => img.flipv(),
        5 => img.rotate90().fliph(),
        6 => img.rotate90(),
        7 => img.rotate270().fliph(),
        8 => img.rotate270(),
        _ => img,
    }
}

fn has_transparency(img: &DynamicImage) -> bool {
    if !img.color().has_alpha() {
        return false;
    }
    img.to_rgba8().pixels().any(|p| p.0[3] < 255)
}

fn save_thumbnail(img: &DynamicImage, dir: &Path, key: &str) -> Option<String> {
    if has_transparency(img) {
        let destination = dir.join(format!("{key}.png"));
        let mut buf = Vec::new();
        img.write_to(&mut io::Cursor::new(&mut buf), image::ImageFormat::Png)
            .ok()?;
        common::save_atomic(&destination, &buf).ok()?;
        Some(destination.to_string_lossy().into_owned())
    } else {
        let destination = dir.join(format!("{key}.jpg"));
        let rgb = img.to_rgb8();
        let mut buf = Vec::new();
        let mut enc = JpegEncoder::new_with_quality(&mut buf, 85);
        enc.encode_image(&rgb).ok()?;
        common::save_atomic(&destination, &buf).ok()?;
        Some(destination.to_string_lossy().into_owned())
    }
}

/// If the cache exceeds 1 GiB, deletes the oldest-accessed files until down to 800 MiB.
fn prune_cache(dir: &Path) {
    let Ok(inputs) = fs::read_dir(dir) else {
        return;
    };
    let mut files: Vec<(i64, u64, PathBuf)> = Vec::new();
    let mut total: u64 = 0;
    for e in inputs.flatten() {
        let Ok(m) = e.metadata() else { continue };
        if !m.is_file() {
            continue;
        }
        let size = m.len();
        total = total.saturating_add(size);
        files.push((common::atime_secs(&m), size, e.path()));
    }
    if total <= PRUNE_LIMIT {
        return;
    }
    files.sort_unstable_by_key(|(atime, _, _)| *atime);
    for (_, size, path) in files {
        if total <= PRUNE_TARGET {
            break;
        }
        if fs::remove_file(&path).is_ok() {
            total = total.saturating_sub(size);
        }
    }
}
