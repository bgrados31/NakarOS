//! Photos and videos library (`nakar library photos [--watch] [DIR…]`).

use std::collections::HashMap;
use std::fs;
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Mutex;
use std::thread;
use std::time::Duration;

use exif::{In, Tag, Value};
use image::{ImageReader, Limits};
use serde::{Deserialize, Serialize};

use crate::common::{self, Found, Watchman};

const PHOTO_EXTS: &[&str] = &[
    "jpg", "jpeg", "png", "webp", "gif", "bmp", "avif", "heic", "heif", "svg", "tif", "tiff", "jxl",
];
const VIDEO_EXTS: &[&str] = &[
    "mp4", "webm", "mkv", "mov", "avi", "m4v", "wmv", "flv", "mpg", "mpeg", "ogv", "3gp", "ts",
];
const DEBOUNCE: Duration = Duration::from_millis(400);

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct ItemPhoto {
    pub path: String,
    pub name: String,
    pub dir: String,
    pub size: u64,
    pub mtime: i64,
    pub taken: i64,
    pub w: u32,
    pub h: u32,
    pub video: bool,
    /// milisegundos
    pub dur: u64,
    pub shot: bool,
    pub camera: String,
}

#[derive(Serialize)]
struct PhotosOutput<'a> {
    items: &'a [ItemPhoto],
    #[serde(rename = "final")]
    es_final: bool,
}

pub fn main(args: &[String]) -> i32 {
    if !common::die_with_parent() {
        return 0;
    }

    let mut watch = false;
    let mut extras = Vec::new();
    for a in args {
        if a == "--watch" {
            watch = true;
        } else {
            extras.push(PathBuf::from(a));
        }
    }

    let roots = photos_roots(&extras);
    let path_cache = path_cache_photos(&roots);

    let mut cache_map: HashMap<String, ItemPhoto> = HashMap::new();
    if let Some(priors) = read_cache(&path_cache) {
        if common::write_line_json(&PhotosOutput {
            items: &priors,
            es_final: false,
        })
        .is_err()
        {
            return 0;
        }
        for it in priors {
            cache_map.insert(it.path.clone(), it);
        }
    }

    let (mut current, mut dirs) = build_list(&roots, &cache_map);
    save_cache(&path_cache, &current);
    if common::write_line_json(&PhotosOutput {
        items: &current,
        es_final: true,
    })
    .is_err()
    {
        return 0;
    }

    if !watch {
        return 0;
    }

    let Ok(mut vig) = Watchman::new() else {
        return 1;
    };
    let mut review = vig.register_dirs(&dirs);

    loop {
        if !review && !vig.wait_change(DEBOUNCE) {
            return 0;
        }
        cache_map.clear();
        for it in &current {
            cache_map.insert(it.path.clone(), it.clone());
        }
        let (fresh, fresh_dirs) = build_list(&roots, &cache_map);
        dirs = fresh_dirs;
        review = vig.register_dirs(&dirs);
        if fresh != current {
            current = fresh;
            save_cache(&path_cache, &current);
            if common::write_line_json(&PhotosOutput {
                items: &current,
                es_final: true,
            })
            .is_err()
            {
                return 0;
            }
        }
    }
}

fn photos_roots(extras: &[PathBuf]) -> Vec<(PathBuf, u8)> {
    use glib::UserDirectory::*;
    let house = common::dir_home();
    let mut roots = Vec::new();
    for (key, name, level) in [
        (Pictures, "Pictures", 99u8),
        (Videos, "Videos", 99),
        (Downloads, "Downloads", 3),
        (Documents, "Documents", 3),
        (Desktop, "Desktop", 3),
    ] {
        let dir = glib::user_special_dir(key)
            .filter(|p| p != &house)
            .unwrap_or_else(|| house.join(name));
        roots.push((dir, level));
    }
    for e in extras {
        roots.push((e.clone(), 99));
    }
    roots
}

fn path_cache_photos(roots: &[(PathBuf, u8)]) -> PathBuf {
    let mut key = String::new();
    for (r, n) in roots {
        key.push_str(&r.to_string_lossy());
        key.push(':');
        key.push_str(&n.to_string());
        key.push('\n');
    }
    common::dir_cache()
        .join("library")
        .join(format!("photos-{}.json", common::md5_hex(key.as_bytes())))
}

fn read_cache(path: &Path) -> Option<Vec<ItemPhoto>> {
    let bytes = fs::read(path).ok()?;
    serde_json::from_slice(&bytes).ok()
}

fn save_cache(path: &Path, items: &[ItemPhoto]) {
    if let Ok(bytes) = serde_json::to_vec(items) {
        let _ = common::save_atomic(path, &bytes);
    }
}

pub(crate) fn es_video(ext: &str) -> bool {
    VIDEO_EXTS.contains(&ext)
}

fn is_medium(ext: &str) -> bool {
    PHOTO_EXTS.contains(&ext) || VIDEO_EXTS.contains(&ext)
}

fn build_list(
    roots: &[(PathBuf, u8)],
    cache: &HashMap<String, ItemPhoto>,
) -> (Vec<ItemPhoto>, Vec<PathBuf>) {
    let (found, dirs) = common::scan_roots(roots, true, is_medium);
    let mut ready: Vec<ItemPhoto> = Vec::with_capacity(found.len());
    let mut pendings: Vec<Found> = Vec::new();

    for h in found {
        let path_s = h.path.to_string_lossy().into_owned();
        if let Some(prev) = cache.get(&path_s)
            && prev.mtime == h.mtime
            && prev.size == h.size
        {
            ready.push(prev.clone());
            continue;
        }
        pendings.push(h);
    }

    if !pendings.is_empty() {
        let n_threads = common::background_threads().min(pendings.len());
        let queue = Mutex::new(pendings.into_iter());
        let done = Mutex::new(Vec::new());
        thread::scope(|s| {
            for _ in 0..n_threads {
                s.spawn(|| {
                    loop {
                        let item = {
                            let Ok(mut guard) = queue.lock() else {
                                break;
                            };
                            guard.next()
                        };
                        let Some(h) = item else { break };
                        let parsed = parse_file(&h);
                        if let Ok(mut g) = done.lock() {
                            g.push(parsed);
                        }
                    }
                });
            }
        });
        if let Ok(mut fresh) = done.into_inner() {
            ready.append(&mut fresh);
        }
    }

    ready.sort_by(|a, b| b.taken.cmp(&a.taken).then_with(|| a.path.cmp(&b.path)));
    (ready, dirs)
}

fn parse_file(h: &Found) -> ItemPhoto {
    let path_s = h.path.to_string_lossy().into_owned();
    let name = h
        .path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let dir = h
        .path
        .parent()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default();
    let ext = common::extension(&h.path);
    let video = es_video(&ext);
    let shot = is_capture(&name, &h.path);

    if video {
        let (w, h_px, dur) = data_video(&h.path);
        let taken = date_in_name(&name).unwrap_or(h.mtime);
        return ItemPhoto {
            path: path_s,
            name,
            dir,
            size: h.size,
            mtime: h.mtime,
            taken,
            w,
            h: h_px,
            video: true,
            dur,
            shot,
            camera: String::new(),
        };
    }

    let exif_info = read_exif(&h.path);
    let (mut w, mut h_px) = image_dimensions(&h.path, &ext);
    if matches!(exif_info.orientation, 5..=8) {
        std::mem::swap(&mut w, &mut h_px);
    }
    let taken = exif_info
        .taken_ms
        .or_else(|| date_in_name(&name))
        .unwrap_or(h.mtime);

    ItemPhoto {
        path: path_s,
        name,
        dir,
        size: h.size,
        mtime: h.mtime,
        taken,
        w,
        h: h_px,
        video: false,
        dur: 0,
        shot,
        camera: exif_info.camera,
    }
}

pub(crate) struct InfoExif {
    pub orientation: u32,
    pub taken_ms: Option<i64>,
    pub camera: String,
}

pub(crate) fn read_exif(path: &Path) -> InfoExif {
    let mut out = InfoExif {
        orientation: 1,
        taken_ms: None,
        camera: String::new(),
    };
    let Ok(f) = fs::File::open(path) else {
        return out;
    };
    let Ok(ex) = exif::Reader::new().read_from_container(&mut BufReader::new(f)) else {
        return out;
    };

    let text = |tag: Tag| -> String {
        if let Some(f) = ex.get_field(tag, In::PRIMARY)
            && let Value::Ascii(v) = &f.value
            && let Some(s) = v.first()
        {
            return String::from_utf8_lossy(s).trim().to_string();
        }
        String::new()
    };

    if let Some(f) = ex.get_field(Tag::Orientation, In::PRIMARY)
        && let Some(o) = f.value.get_uint(0)
    {
        out.orientation = o;
    }

    // Original EXIF date with its timezone if present; otherwise local time.
    for (tag_date, tag_zone) in [
        (Tag::DateTimeOriginal, Tag::OffsetTimeOriginal),
        (Tag::DateTimeDigitized, Tag::OffsetTimeDigitized),
        (Tag::DateTime, Tag::OffsetTime),
    ] {
        let f_txt = text(tag_date);
        if f_txt.is_empty() {
            continue;
        }
        let zone = text(tag_zone);
        let zone_opt = (!zone.is_empty()).then_some(zone.as_str());
        if let Some(ms) = parse_exif_date(&f_txt, zone_opt) {
            out.taken_ms = Some(ms);
            break;
        }
    }

    // Camera: make and model, avoiding repeating the make if the model already includes it.
    let make = text(Tag::Make);
    let mark = make.split_whitespace().next().unwrap_or("");
    let model = text(Tag::Model);
    if !mark.is_empty() || !model.is_empty() {
        out.camera = if mark.is_empty() || model.to_uppercase().starts_with(&mark.to_uppercase()) {
            model
        } else if model.is_empty() {
            mark.to_string()
        } else {
            let mut m = mark.to_string();
            if mark.len() > 4
                && mark == mark.to_uppercase()
                && let Some(s) = m.get_mut(1..)
            {
                s.make_ascii_lowercase();
            }
            format!("{m} {model}")
        };
        out.camera = out.camera.split_whitespace().collect::<Vec<_>>().join(" ");
    }

    out
}

fn parse_exif_date(s: &str, zone: Option<&str>) -> Option<i64> {
    // Standard format: "YYYY:MM:DD HH:MM:SS"
    let b = s.as_bytes();
    if b.len() < 19
        || b[4] != b':'
        || b[7] != b':'
        || b[10] != b' '
        || b[13] != b':'
        || b[16] != b':'
    {
        return None;
    }
    let year = s[0..4].parse::<i32>().ok()?;
    let month = s[5..7].parse::<i32>().ok()?;
    let day = s[8..10].parse::<i32>().ok()?;
    let hour = s[11..13].parse::<i32>().ok()?;
    let min = s[14..16].parse::<i32>().ok()?;
    let seg = s[17..19].parse::<i32>().ok()?;
    common::date_to_ms(year, month, day, hour, min, seg, zone)
}

fn image_dimensions(path: &Path, ext: &str) -> (u32, u32) {
    if ext == "svg" || ext == "svgz" {
        if let Ok(data) = fs::read(path)
            && let Ok(tree) = resvg::usvg::Tree::from_data(&data, &resvg::usvg::Options::default())
        {
            let sz = tree.size();
            return (sz.width().round() as u32, sz.height().round() as u32);
        }
        return (0, 0);
    }
    let Ok(mut reader) = ImageReader::open(path).and_then(|r| r.with_guessed_format()) else {
        return (0, 0);
    };
    let mut lim = Limits::default();
    lim.max_image_width = Some(65_536);
    lim.max_image_height = Some(65_536);
    reader.limits(lim);
    reader.into_dimensions().unwrap_or((0, 0))
}

fn data_video(path: &Path) -> (u32, u32, u64) {
    let Ok(output) = Command::new("ffprobe")
        .args([
            "-v",
            "error",
            "-select_streams",
            "v:0",
            "-show_entries",
            "stream=width,height:stream_tags=rotate:stream_side_data=rotation:format=duration",
            "-of",
            "json",
        ])
        .arg(path)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
    else {
        return (0, 0, 0);
    };
    if !output.status.success() {
        return (0, 0, 0);
    }
    let Ok(v) = serde_json::from_slice::<serde_json::Value>(&output.stdout) else {
        return (0, 0, 0);
    };
    let dur = v["format"]["duration"]
        .as_str()
        .and_then(|s| s.parse::<f64>().ok())
        .filter(|d| d.is_finite() && *d >= 0.0)
        .map_or(0, |d| (d * 1000.0) as u64);
    let Some(st) = v["streams"].as_array().and_then(|a| a.first()) else {
        return (0, 0, dur);
    };
    let mut w = st["width"].as_u64().unwrap_or(0) as u32;
    let mut h = st["height"].as_u64().unwrap_or(0) as u32;
    let rot = st["tags"]["rotate"]
        .as_str()
        .and_then(|s| s.parse::<i32>().ok())
        .or_else(|| {
            st["side_data_list"]
                .as_array()?
                .iter()
                .find_map(|sd| sd["rotation"].as_i64().map(|r| r as i32))
        })
        .unwrap_or(0);
    if rot.abs() % 180 == 90 {
        std::mem::swap(&mut w, &mut h);
    }
    (w, h, dur)
}

fn is_capture(name: &str, path: &Path) -> bool {
    let low = name.to_ascii_lowercase();
    if low.contains("screenshot") || low.contains("capture") {
        return true;
    }
    if let Some(parent) = path.parent() {
        for comp in parent.components() {
            let s = comp.as_os_str().to_string_lossy().to_ascii_lowercase();
            if s == "screenshots" || s == "captures" {
                return true;
            }
        }
    }
    false
}

/// Extracts a date from the filename (in local time):
/// - `IMG_20240131_101112`, `PXL_20240131_101112`, `Screenshot_20240131_101112`
/// - `2024-01-31 10.11.12`, `2024_01_31_10_11_12`
/// - `IMG-20240131-WA0001` (date only)
pub(crate) fn date_in_name(name: &str) -> Option<i64> {
    let b = name.as_bytes();
    let n = b.len();

    // 1. YYYY[-_]MM[-_]DD[ _T-]HH[.:_-]MM[.:_-]SS (19 bytes)
    for i in 0..n {
        if i + 19 <= n
            && digits(&b[i..i + 4])
            && sep_date(b[i + 4])
            && digits(&b[i + 5..i + 7])
            && b[i + 7] == b[i + 4]
            && digits(&b[i + 8..i + 10])
            && sep_dt(b[i + 10])
            && digits(&b[i + 11..i + 13])
            && sep_hour(b[i + 13])
            && digits(&b[i + 14..i + 16])
            && b[i + 16] == b[i + 13]
            && digits(&b[i + 17..i + 19])
            && let Some(ms) = parse_parts(
                &name[i..i + 4],
                &name[i + 5..i + 7],
                &name[i + 8..i + 10],
                &name[i + 11..i + 13],
                &name[i + 14..i + 16],
                &name[i + 17..i + 19],
            )
        {
            return Some(ms);
        }
    }

    // 2. YYYYMMDD[_-]HHMMSS (15 bytes)
    for i in 0..n {
        if i + 15 <= n
            && (i == 0 || !b[i - 1].is_ascii_digit())
            && digits(&b[i..i + 8])
            && sep_dt(b[i + 8])
            && digits(&b[i + 9..i + 15])
            && let Some(ms) = parse_parts(
                &name[i..i + 4],
                &name[i + 4..i + 6],
                &name[i + 6..i + 8],
                &name[i + 9..i + 11],
                &name[i + 11..i + 13],
                &name[i + 13..i + 15],
            )
        {
            return Some(ms);
        }
    }

    // 3. Date only: YYYY-MM-DD or YYYY_MM_DD (10 bytes)
    for i in 0..n {
        if i + 10 <= n
            && (i == 0 || !b[i - 1].is_ascii_digit())
            && digits(&b[i..i + 4])
            && sep_date(b[i + 4])
            && digits(&b[i + 5..i + 7])
            && b[i + 7] == b[i + 4]
            && digits(&b[i + 8..i + 10])
            && (i + 10 == n || !b[i + 10].is_ascii_digit())
            && let Some(ms) = parse_parts(
                &name[i..i + 4],
                &name[i + 5..i + 7],
                &name[i + 8..i + 10],
                "00",
                "00",
                "00",
            )
        {
            return Some(ms);
        }
    }

    // 4. Compact date only: IMG-20240131-WA0001 (8 digits)
    for i in 0..n {
        if i + 8 <= n
            && (i == 0 || !b[i - 1].is_ascii_digit())
            && digits(&b[i..i + 8])
            && (i + 8 == n || !b[i + 8].is_ascii_digit())
            && let Some(ms) = parse_parts(
                &name[i..i + 4],
                &name[i + 4..i + 6],
                &name[i + 6..i + 8],
                "00",
                "00",
                "00",
            )
        {
            return Some(ms);
        }
    }

    None
}

fn digits(s: &[u8]) -> bool {
    s.iter().all(u8::is_ascii_digit)
}
fn sep_date(c: u8) -> bool {
    matches!(c, b'-' | b'_')
}
fn sep_dt(c: u8) -> bool {
    matches!(c, b'_' | b'-' | b' ' | b'T')
}
fn sep_hour(c: u8) -> bool {
    matches!(c, b'.' | b':' | b'_' | b'-')
}

fn parse_parts(a: &str, m: &str, d: &str, h: &str, mi: &str, s: &str) -> Option<i64> {
    common::date_to_ms(
        a.parse().ok()?,
        m.parse().ok()?,
        d.parse().ok()?,
        h.parse().ok()?,
        mi.parse().ok()?,
        s.parse().ok()?,
        None,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_every_date_format_in_name() {
        for name in [
            "IMG_20240131_101112.jpg",
            "2024-01-31 10.11.12.png",
            "2024_01_31_10_11_12_screenshot.png",
            "PXL_20240131_101112123.jpg",
            "Screenshot_20240131_101112.png",
        ] {
            let ms = date_in_name(name).expect(name);
            let want = common::date_to_ms(2024, 1, 31, 10, 11, 12, None).expect("date");
            assert_eq!(ms, want, "failed for {name}");
        }
        let wa = date_in_name("IMG-20240131-WA0001.jpg").expect("WA");
        let want_wa = common::date_to_ms(2024, 1, 31, 0, 0, 0, None).expect("wa date");
        assert_eq!(wa, want_wa);
    }

    #[test]
    fn exif_date_respects_timezone() {
        let utc = parse_exif_date("2024:01:31 15:11:12", Some("+00:00")).expect("utc");
        let bog = parse_exif_date("2024:01:31 10:11:12", Some("-05:00")).expect("bog");
        assert_eq!(utc, bog);
    }
}
