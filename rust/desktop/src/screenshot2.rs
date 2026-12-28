//! Fast captures and window thumbnails via `org.kde.KWin.ScreenShot2`.
use anyhow::{Context, Result, bail, ensure};
use image::{ImageFormat, RgbaImage, imageops::FilterType};
use serde::Serialize;
use serde_json::json;
use std::{
    collections::{HashMap, HashSet},
    env, fs,
    io::{self, Read, Write},
    os::fd::OwnedFd,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    thread,
};
use zbus::{
    blocking::{Connection, Proxy},
    zvariant::{Fd, OwnedValue, Value},
};

const KWIN: &str = "org.kde.KWin";
const PATH: &str = "/org/kde/KWin/ScreenShot2";
const IFACE: &str = "org.kde.KWin.ScreenShot2";

#[derive(Debug, Serialize)]
pub struct Meta {
    pub path: String,
    pub width: u32,
    pub height: u32,
    pub scale: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window_id: Option<String>,
}

fn pipe_fds() -> Result<(fs::File, OwnedFd)> {
    let (r, w) = rustix::pipe::pipe().context(nakar_language::t("Couldn't open capture pipe"))?;
    Ok((fs::File::from(r), w))
}

fn meta_u32(map: &HashMap<String, OwnedValue>, key: &str) -> Result<u32> {
    let v = map
        .get(key)
        .with_context(|| nakar_language::tr!("The capture lacks “{key}”", key = key))?;
    u32::try_from(v)
        .or_else(|_| i32::try_from(v).map(|n| n as u32))
        .with_context(|| nakar_language::tr!("Invalid value in “{key}”", key = key))
}

fn meta_f64(map: &HashMap<String, OwnedValue>, key: &str) -> f64 {
    map.get(key)
        .and_then(|v| f64::try_from(v).ok())
        .unwrap_or(1.0)
}

fn meta_str(map: &HashMap<String, OwnedValue>, key: &str) -> Option<String> {
    map.get(key).and_then(|v| String::try_from(v.clone()).ok())
}

/// Creates a private folder (`0700`) for temporary capture or thumbnail files.
pub fn dir_private(sub: &str) -> Result<PathBuf> {
    let base = env::var_os("XDG_RUNTIME_DIR")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(env::temp_dir);
    let root = base.join("nakar");
    fs::create_dir_all(&root)?;
    let _ = fs::set_permissions(&root, fs::Permissions::from_mode(0o700));
    let dir = root.join(sub);
    fs::create_dir_all(&dir)?;
    fs::set_permissions(&dir, fs::Permissions::from_mode(0o700))?;
    Ok(dir)
}

/// Converts raw Qt pixels (`QImage::Format`) into `RgbaImage`.
pub fn decode(raw: &[u8], width: u32, height: u32, stride: u32, format: u32) -> Result<RgbaImage> {
    ensure!(
        width > 0 && height > 0,
        nakar_language::t("Screenshot was empty")
    );
    let bpp: usize = match format {
        13 | 29 => 3,
        4 | 5 | 6 | 16 | 17 | 18 => 4,
        _ => bail!(
            "{}",
            nakar_language::tr!("Unsupported image format ({format})", format = format)
        ),
    };
    let stride = stride as usize;
    let w = width as usize;
    let h = height as usize;
    ensure!(stride >= w * bpp, nakar_language::t("Invalid row stride"));
    ensure!(
        raw.len() >= stride * h,
        nakar_language::t("Incomplete screenshot data")
    );

    let mut out = vec![0u8; w * h * 4];
    for y in 0..h {
        let src_row = &raw[y * stride..y * stride + w * bpp];
        let dst_row = &mut out[y * w * 4..(y + 1) * w * 4];
        let dst_px = dst_row.as_chunks_mut::<4>().0;
        match format {
            4 => {
                for (s, d) in src_row.as_chunks::<4>().0.iter().zip(dst_px) {
                    *d = [s[2], s[1], s[0], 255];
                }
            }
            5 => {
                for (s, d) in src_row.as_chunks::<4>().0.iter().zip(dst_px) {
                    *d = [s[2], s[1], s[0], s[3]];
                }
            }
            6 => {
                for (s, d) in src_row.as_chunks::<4>().0.iter().zip(dst_px) {
                    let a = s[3];
                    if a == 255 || a == 0 {
                        *d = [s[2], s[1], s[0], a];
                    } else {
                        let a16 = a as u16;
                        *d = [
                            ((s[2] as u16 * 255 + a16 / 2) / a16).min(255) as u8,
                            ((s[1] as u16 * 255 + a16 / 2) / a16).min(255) as u8,
                            ((s[0] as u16 * 255 + a16 / 2) / a16).min(255) as u8,
                            a,
                        ];
                    }
                }
            }
            13 => {
                for (s, d) in src_row.as_chunks::<3>().0.iter().zip(dst_px) {
                    *d = [s[0], s[1], s[2], 255];
                }
            }
            16 => {
                for (s, d) in src_row.as_chunks::<4>().0.iter().zip(dst_px) {
                    *d = [s[0], s[1], s[2], 255];
                }
            }
            17 => dst_row.copy_from_slice(src_row),
            18 => {
                for (s, d) in src_row.as_chunks::<4>().0.iter().zip(dst_px) {
                    let a = s[3];
                    if a == 255 || a == 0 {
                        *d = *s;
                    } else {
                        let a16 = a as u16;
                        *d = [
                            ((s[0] as u16 * 255 + a16 / 2) / a16).min(255) as u8,
                            ((s[1] as u16 * 255 + a16 / 2) / a16).min(255) as u8,
                            ((s[2] as u16 * 255 + a16 / 2) / a16).min(255) as u8,
                            a,
                        ];
                    }
                }
            }
            29 => {
                for (s, d) in src_row.as_chunks::<3>().0.iter().zip(dst_px) {
                    *d = [s[2], s[1], s[0], 255];
                }
            }
            _ => unreachable!(),
        }
    }
    RgbaImage::from_raw(width, height, out).context(nakar_language::t("Couldn't build the image"))
}

pub fn write_png(img: &RgbaImage, destination: &Path) -> Result<()> {
    if let Some(dir) = destination.parent() {
        fs::create_dir_all(dir)?;
    }
    let tmp = tempfile::Builder::new()
        .prefix(".shot-")
        .suffix(".png")
        .tempfile_in(destination.parent().unwrap_or(Path::new("/tmp")))?;
    let mut w = io::BufWriter::new(tmp.as_file());
    image::DynamicImage::ImageRgba8(img.clone())
        .write_to(&mut w, ImageFormat::Png)
        .context(nakar_language::t("Couldn't save PNG image"))?;
    w.flush()?;
    drop(w);
    tmp.persist(destination).map_err(|e| e.error)?;
    Ok(())
}

pub fn options(
    cursor: bool,
    decoration: bool,
    native: bool,
) -> HashMap<&'static str, Value<'static>> {
    let mut m = HashMap::new();
    m.insert("include-cursor", Value::from(cursor));
    m.insert("include-decoration", Value::from(decoration));
    m.insert("native-resolution", Value::from(native));
    m
}

/// Calls a `ScreenShot2` method on an already-open proxy, draining the pipe in parallel.
pub fn capture_with_proxy<F>(proxy: &Proxy<'_>, call: F) -> Result<(RgbaImage, f64, Option<String>)>
where
    F: FnOnce(&Proxy<'_>, Fd<'_>) -> zbus::Result<HashMap<String, OwnedValue>>,
{
    let (mut reader, writer) = pipe_fds()?;
    let read_end = thread::spawn(move || -> io::Result<Vec<u8>> {
        let mut buf = Vec::new();
        reader.read_to_end(&mut buf)?;
        Ok(buf)
    });
    let res = call(proxy, Fd::from(&writer));
    drop(writer);
    let info = res.context(nakar_language::t("KWin rejected or cancelled the capture"))?;
    let raw = read_end
        .join()
        .map_err(|_| anyhow::anyhow!("{}", nakar_language::t("Failed to read the screenshot")))??;
    let width = meta_u32(&info, "width")?;
    let height = meta_u32(&info, "height")?;
    let stride = meta_u32(&info, "stride")?;
    let format = meta_u32(&info, "format")?;
    let scale = meta_f64(&info, "scale");
    let window_id = meta_str(&info, "windowId");
    let img = decode(&raw, width, height, stride, format)?;
    Ok((img, scale, window_id))
}

pub fn call_capture<F>(call: F) -> Result<(RgbaImage, f64, Option<String>)>
where
    F: FnOnce(&Proxy<'_>, Fd<'_>) -> zbus::Result<HashMap<String, OwnedValue>>,
{
    let bus =
        Connection::session().context(nakar_language::t("Couldn't connect to the session"))?;
    let proxy = Proxy::new(&bus, KWIN, PATH, IFACE)
        .context(nakar_language::t("KWin doesn't support screenshots"))?;
    capture_with_proxy(&proxy, call)
}

pub fn capture_window_in(
    proxy: &Proxy<'_>,
    uuid: &str,
    max_side: Option<u32>,
    destination: &Path,
) -> Result<Meta> {
    let mut how = options(false, true, false);
    how.insert("include-shadow", Value::from(false)); // a thumbnail is the window, not the air around it
    let (mut img, scale, window_id) =
        capture_with_proxy(proxy, |p, fd| p.call("CaptureWindow", &(uuid, how, fd)))?;
    if let Some(limit) = max_side
        && limit > 0
        && (img.width() > limit || img.height() > limit)
    {
        let ratio = (limit as f64 / img.width() as f64).min(limit as f64 / img.height() as f64);
        let nw = ((img.width() as f64 * ratio).round() as u32).max(1);
        let nh = ((img.height() as f64 * ratio).round() as u32).max(1);
        img = image::imageops::resize(&img, nw, nh, FilterType::Triangle);
    }
    write_png(&img, destination)?;
    Ok(Meta {
        path: destination.to_string_lossy().into_owned(),
        width: img.width(),
        height: img.height(),
        scale,
        window_id,
    })
}

fn safe_name(uuid: &str) -> String {
    uuid.chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .collect()
}

/// Deletes any `.png` in the thumbnail directory whose window is no longer open.
pub fn purge_thumbnails(dir: &Path, alive: &[&str]) {
    let keep: HashSet<String> = alive
        .iter()
        .map(|u| format!("{}.png", safe_name(u)))
        .collect();
    let Ok(rd) = fs::read_dir(dir) else { return };
    for entry in rd.flatten() {
        let p = entry.path();
        if p.extension().is_some_and(|e| e == "png")
            && let Some(nom) = p.file_name().and_then(|n| n.to_str())
            && !keep.contains(nom)
        {
            let _ = fs::remove_file(p);
        }
    }
}

/// The color there is most of along the upper edge of a window, so that the bar above can continue it. None if it lets see through it.
fn edge_color(img: &RgbaImage) -> Option<[u8; 3]> {
    let mut seen: HashMap<[u8; 3], (u32, [u32; 3])> = HashMap::new();
    let (mut all, mut clear) = (0u32, 0u32);
    for y in 1..img.height().min(4) {
        for x in 0..img.width() {
            let [r, g, b, a] = img.get_pixel(x, y).0;
            all += 1;
            if a < 250 {
                clear += 1;
                continue;
            }
            // Nearly the same color counts as one, and what is given is its average
            let e = seen.entry([r / 6, g / 6, b / 6]).or_default();
            e.0 += 1;
            for (sum, v) in e.1.iter_mut().zip([r, g, b]) {
                *sum += u32::from(v);
            }
        }
    }
    if all == 0 || clear * 2 > all {
        return None;
    }
    let (n, sum) = seen.into_values().max_by_key(|e| e.0)?;
    Some(sum.map(|v| ((v + n / 2) / n) as u8))
}

pub fn edge(args: &[String]) -> Result<()> {
    let [uuid] = args else {
        bail!("Usage: nakar desktop edge WINDOW");
    };
    let mut how = options(false, true, false);
    how.insert("include-shadow", Value::from(false));
    let (img, _, _) = call_capture(|p, fd| p.call("CaptureWindow", &(uuid, how, fd)))?;
    if let Some([r, g, b]) = edge_color(&img) {
        println!("#{r:02x}{g:02x}{b:02x}");
    }
    Ok(())
}

/// Batch-captures thumbnails of windows given by UUID and purges closed ones. Prints one JSON per line.
pub fn thumbnails(args: &[String]) -> Result<()> {
    let mut max_side = 480u32;
    let mut uuids: Vec<&str> = Vec::new();
    let mut alive: Option<Vec<&str>> = None;
    let mut clean_only = false;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a == "--max" {
            if let Some(n) = it.next().and_then(|v| v.parse::<u32>().ok()) {
                max_side = n.clamp(64, 1600);
            }
        } else if a == "--alive" {
            if let Some(list) = it.next() {
                alive = Some(list.split(',').filter(|s| !s.is_empty()).collect());
            }
        } else if a == "--clean" {
            clean_only = true;
        } else if !a.is_empty() {
            uuids.push(a.as_str());
        }
    }
    let dir = dir_private("thumbs")?;
    if clean_only {
        purge_thumbnails(&dir, &uuids);
        return Ok(());
    }
    if let Some(list) = &alive {
        purge_thumbnails(&dir, list);
    }
    if uuids.is_empty() {
        return Ok(());
    }
    let bus =
        Connection::session().context(nakar_language::t("Couldn't connect to the session"))?;
    let proxy = Proxy::new(&bus, KWIN, PATH, IFACE)
        .context(nakar_language::t("KWin doesn't support screenshots"))?;
    let mut out = io::stdout().lock();
    for uuid in uuids {
        let safe = safe_name(uuid);
        if safe.is_empty() {
            continue;
        }
        let destination = dir.join(format!("{safe}.png"));
        match capture_window_in(&proxy, uuid, Some(max_side), &destination) {
            Ok(meta) => {
                let _ = writeln!(
                    out,
                    "{}",
                    json!({"ok": true, "uuid": uuid, "path": meta.path, "width": meta.width, "height": meta.height})
                );
            }
            Err(e) => {
                let _ = writeln!(
                    out,
                    "{}",
                    json!({"ok": false, "uuid": uuid, "error": e.to_string()})
                );
            }
        }
        let _ = out.flush();
    }
    Ok(())
}

#[test]
fn decodes_bgra_and_rgba_premul() {
    let img = decode(&[10, 20, 30, 0], 1, 1, 4, 4).unwrap();
    assert_eq!(img.get_pixel(0, 0).0, [30, 20, 10, 255]);

    let img2 = decode(&[64, 128, 0, 128], 1, 1, 4, 18).unwrap();
    let px = img2.get_pixel(0, 0).0;
    assert_eq!(px[3], 128);
    assert!((px[0] as i32 - 128).abs() <= 1);
    assert_eq!(px[1], 255);
}

#[test]
fn purge_closed_thumbnails() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("alive-1.png"), b"x").unwrap();
    fs::write(dir.path().join("closed-2.png"), b"x").unwrap();
    purge_thumbnails(dir.path(), &["{alive-1}"]);
    assert!(dir.path().join("alive-1.png").exists());
    assert!(!dir.path().join("closed-2.png").exists());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_color_of_an_edge() {
        let mut img = RgbaImage::from_pixel(100, 10, image::Rgba([20, 20, 22, 255]));
        for x in 0..30 {
            img.put_pixel(x, 2, image::Rgba([250, 0, 0, 255]));
        }
        assert_eq!(edge_color(&img), Some([20, 20, 22]));
        let glass = RgbaImage::from_pixel(10, 10, image::Rgba([20, 20, 22, 90]));
        assert_eq!(edge_color(&glass), None);
    }
}
