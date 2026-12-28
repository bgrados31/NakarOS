//! Built-in screenshots of screen, region, and window, clipboard, last region, and annotation.
use super::screenshot2;
use anyhow::{Context, Result, bail, ensure};
use image::imageops;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::{
    fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

#[derive(Debug, Serialize, Deserialize)]
struct LastZone {
    x: i32,
    y: i32,
    w: u32,
    h: u32,
    #[serde(default)]
    screen: String,
}

fn temp_dir() -> Result<PathBuf> {
    screenshot2::dir_private("captures")
}

/// Cleans up temporary files in RAM (`$XDG_RUNTIME_DIR/nakar/captures`) older than 24 h.
fn clean_old(dir: &Path) {
    let Ok(now) = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) else {
        return;
    };
    let Ok(rd) = fs::read_dir(dir) else { return };
    for entry in rd.flatten() {
        let p = entry.path();
        let Ok(meta) = entry.metadata() else { continue };
        let Ok(modif) = meta.modified().and_then(|t| {
            t.duration_since(std::time::UNIX_EPOCH)
                .map_err(|e| io::Error::other(e.to_string()))
        }) else {
            continue;
        };
        if now.saturating_sub(modif).as_secs() > 86_400 {
            let _ = fs::remove_file(p);
        }
    }
}

/// Deletes a temporary `background-*.png` file only if it lives inside `$XDG_RUNTIME_DIR/nakar/captures`.
fn delete_frozen(path: &Path) {
    let Ok(dir) = temp_dir() else { return };
    if path.parent() == Some(dir.as_path())
        && path
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.starts_with("background-") && n.ends_with(".png"))
    {
        let _ = fs::remove_file(path);
    }
}

fn dir_images() -> Result<PathBuf> {
    let house = glib::home_dir();
    let base = glib::user_special_dir(glib::UserDirectory::Pictures)
        .filter(|d| d.is_absolute() && d != &house)
        .unwrap_or_else(|| house.join("Imágenes")); // untranslated
    let dir = base.join("Capturas");
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

fn capture_name() -> Result<String> {
    let date = glib::DateTime::now_local()?.format("%Y-%m-%d-%H%M%S")?;
    Ok(format!("Captura-{date}.png"))
}

fn unique_destination(dir: &Path) -> Result<PathBuf> {
    let base = capture_name()?;
    let stem = base.trim_end_matches(".png");
    let mut path = dir.join(&base);
    let mut idx = 1u32;
    while path.exists() {
        path = dir.join(format!("{stem}-{idx}.png"));
        idx += 1;
    }
    Ok(path)
}

fn last_zone_path() -> Result<PathBuf> {
    Ok(super::state()?.join("capture-zone.json"))
}

fn save_last_zone(z: &LastZone) {
    if let Ok(path) = last_zone_path() {
        if let Some(p) = path.parent() {
            let _ = fs::create_dir_all(p);
        }
        if let Ok(data) = serde_json::to_vec(z) {
            let _ = fs::write(path, data);
        }
    }
}

fn copy_png(path: &Path) -> bool {
    fs::read(path).is_ok_and(|bytes| copy_as("image/png", &bytes))
}

fn copy_as(kind: &str, bytes: &[u8]) -> bool {
    let Ok(mut child) = Command::new("wl-copy")
        .args(["--type", kind])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    else {
        return false;
    };
    if let Some(mut stdin) = child.stdin.take()
        && stdin.write_all(bytes).is_err()
    {
        return false;
    }
    child.wait().is_ok_and(|s| s.success())
}

/// The screen where the person is, as KWin sees it: the one of the pointer or of the window in use.
fn screen_here() -> Option<String> {
    let bus = zbus::blocking::Connection::session().ok()?;
    zbus::blocking::Proxy::new(&bus, "org.kde.KWin", "/KWin", "org.kde.KWin")
        .ok()?
        .call::<_, _, String>("activeOutputName", &())
        .ok()
        .filter(|n| !n.is_empty())
}

/// Leaves transparent what is outside a line drawn by hand (points of the picture, already in pixels).
fn cut_shape(img: &mut image::RgbaImage, points: &[(f32, f32)]) -> Result<()> {
    use tiny_skia::{FillRule, Mask, PathBuilder, Transform};
    let mut line = PathBuilder::new();
    for (i, (x, y)) in points.iter().enumerate() {
        if i == 0 {
            line.move_to(*x, *y);
        } else {
            line.line_to(*x, *y);
        }
    }
    line.close();
    let empty = || nakar_language::t("Selected area is empty");
    let path = line.finish().context(empty())?;
    let mut mask = Mask::new(img.width(), img.height()).context(empty())?;
    mask.fill_path(&path, FillRule::Winding, true, Transform::identity());
    for (px, m) in img.pixels_mut().zip(mask.data()) {
        px.0[3] = ((u16::from(px.0[3]) * u16::from(*m) + 127) / 255) as u8;
    }
    Ok(())
}

/// `x,y x,y …`, in points of the screen.
fn parse_shape(text: &str) -> Vec<(f32, f32)> {
    text.split_whitespace()
        .filter_map(|p| {
            let (x, y) = p.split_once(',')?;
            Some((x.parse().ok()?, y.parse().ok()?))
        })
        .collect()
}

/// What the reader calls the language of the person, always with English beside it: there is some in every screen.
fn reading_languages(locale: &str) -> String {
    let own = match locale {
        l if l.starts_with("zh") && ["TW", "HK", "Hant"].iter().any(|r| l.contains(r)) => "chi_tra",
        l => match l.split(['_', '-']).next().unwrap_or("") {
            "zh" => "chi_sim",
            "es" => "spa",
            "fr" => "fra",
            "de" => "deu",
            "it" => "ita",
            "pt" => "por",
            "ja" => "jpn",
            "ko" => "kor",
            "ru" => "rus",
            "pl" => "pol",
            "tr" => "tur",
            "nl" => "nld",
            "uk" => "ukr",
            "id" => "ind",
            _ => "",
        },
    };
    if own.is_empty() {
        "eng".into()
    } else {
        format!("{own}+eng")
    }
}

/// The text there is in a picture, read in this computer.
fn read_text(img: &image::RgbaImage) -> Result<String> {
    let mut grey = image::DynamicImage::ImageRgba8(img.clone()).to_luma8();
    // Letters of a screen are small for the reader, which learnt from printed pages
    let most = grey.width().max(grey.height()).max(1);
    let times = (6000 / most).clamp(1, 3);
    if times > 1 {
        grey = imageops::resize(
            &grey,
            grey.width() * times,
            grey.height() * times,
            imageops::FilterType::CatmullRom,
        );
    }
    let file = tempfile::Builder::new()
        .prefix("read-")
        .suffix(".png")
        .tempfile_in(temp_dir()?)?;
    grey.save_with_format(file.path(), image::ImageFormat::Png)?;
    let languages = reading_languages(&nakar_language::region());
    // As a page with its columns and, if it sees none, as a single block: a word alone is not a page
    for layout in ["3", "6"] {
        let out = Command::new("tesseract")
            .arg(file.path())
            .args(["-", "-l", &languages, "--psm", layout])
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .output()
            .context(nakar_language::t("Couldn't read the text"))?;
        ensure!(
            out.status.success(),
            nakar_language::t("Couldn't read the text")
        );
        let text = String::from_utf8_lossy(&out.stdout)
            .replace('\u{c}', "")
            .trim()
            .to_owned();
        if !text.is_empty() {
            return Ok(text);
        }
    }
    Ok(String::new())
}

/// Reads it and, if there is something, leaves it in the clipboard.
fn read_and_copy(img: &image::RgbaImage) -> Result<()> {
    let text = read_text(img)?;
    let copied = !text.is_empty() && copy_as("text/plain;charset=utf-8", text.as_bytes());
    println!("{}", json!({"ok": true, "text": text, "copied": copied}));
    Ok(())
}

pub fn order(args: &[String]) -> Result<()> {
    let Some((op, rest)) = args.split_first() else {
        bail!(
            "Usage: nakar desktop capture freeze|crop|screen|window|read|save|copy|last-zone|annotate|delete"
        );
    };
    match op.as_str() {
        "freeze" => {
            let cursor = rest.iter().any(|a| a == "--cursor");
            let mut full_screen: Option<&str> = None;
            let mut it = rest.iter();
            while let Some(a) = it.next() {
                if a == "--screen" {
                    full_screen = it.next().map(String::as_str);
                }
            }
            // `here`: the one where the person is
            let here = (full_screen == Some("here")).then(screen_here).flatten();
            if full_screen == Some("here") {
                full_screen = here.as_deref();
            }
            let dir = temp_dir()?;
            clean_old(&dir);
            let stamp = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_millis())
                .unwrap_or(0);
            let destination = dir.join(format!("background-{stamp}.png"));
            let (img, scale, _) = if let Some(nom) = full_screen.filter(|s| !s.is_empty()) {
                screenshot2::call_capture(|p, fd| {
                    p.call(
                        "CaptureScreen",
                        &(nom, screenshot2::options(cursor, true, true), fd),
                    )
                })?
            } else {
                screenshot2::call_capture(|p, fd| {
                    p.call(
                        "CaptureWorkspace",
                        &(screenshot2::options(cursor, true, true), fd),
                    )
                })?
            };
            screenshot2::write_png(&img, &destination)?;
            println!(
                "{}",
                json!({"ok": true, "path": destination, "width": img.width(), "height": img.height(), "scale": scale, "screen": full_screen})
            );
        }
        "crop" => {
            ensure!(
                rest.len() >= 5,
                "Usage: nakar desktop capture crop SOURCE X Y W H [--scale S] [--screen NAME] [--shape 'X,Y X,Y…'] [--save] [--copy] [--read]"
            );
            let origin = Path::new(&rest[0]);
            let x: i32 = rest[1]
                .parse()
                .context(nakar_language::t("Invalid X coordinate"))?;
            let y: i32 = rest[2]
                .parse()
                .context(nakar_language::t("Invalid Y coordinate"))?;
            let w: u32 = rest[3]
                .parse()
                .context(nakar_language::t("Invalid width"))?;
            let h: u32 = rest[4]
                .parse()
                .context(nakar_language::t("Invalid height"))?;
            let mut scale = 1.0f64;
            let mut save = false;
            let mut copy = false;
            let mut screen = String::new();
            let mut shape = Vec::new();
            let mut read = false;
            let mut i = 5;
            while i < rest.len() {
                match rest[i].as_str() {
                    "--save" => save = true,
                    "--copy" => copy = true,
                    "--read" => read = true,
                    "--shape" if i + 1 < rest.len() => {
                        i += 1;
                        shape = parse_shape(&rest[i]);
                    }
                    "--scale" if i + 1 < rest.len() => {
                        i += 1;
                        scale = rest[i].parse::<f64>().unwrap_or(1.0).clamp(0.5, 4.0);
                    }
                    "--screen" if i + 1 < rest.len() => {
                        i += 1;
                        screen = rest[i].clone();
                    }
                    _ => {}
                }
                i += 1;
            }
            let img = image::open(origin)
                .context(nakar_language::t("Couldn't open frozen capture"))?
                .to_rgba8();
            let px = ((x as f64) * scale).round().max(0.0) as u32;
            let py = ((y as f64) * scale).round().max(0.0) as u32;
            let pw = ((w as f64) * scale).round().max(1.0) as u32;
            let ph = ((h as f64) * scale).round().max(1.0) as u32;
            let cx = px.min(img.width().saturating_sub(1));
            let cy = py.min(img.height().saturating_sub(1));
            let cw = pw.min(img.width().saturating_sub(cx));
            let ch = ph.min(img.height().saturating_sub(cy));
            ensure!(
                cw > 0 && ch > 0,
                nakar_language::t("Selected area is empty")
            );
            let mut crop = imageops::crop_imm(&img, cx, cy, cw, ch).to_image();
            if read {
                delete_frozen(origin);
                return read_and_copy(&crop);
            }
            if shape.len() >= 3 {
                let inside: Vec<_> = shape
                    .iter()
                    .map(|(x, y)| (x * scale as f32 - cx as f32, y * scale as f32 - cy as f32))
                    .collect();
                cut_shape(&mut crop, &inside)?;
            }
            let dir = if save { dir_images()? } else { temp_dir()? };
            let destination = unique_destination(&dir)?;
            screenshot2::write_png(&crop, &destination)?;
            delete_frozen(origin);
            if shape.is_empty() {
                save_last_zone(&LastZone { x, y, w, h, screen });
            }
            let copied = copy && copy_png(&destination);
            println!(
                "{}",
                json!({"ok": true, "path": destination, "width": crop.width(), "height": crop.height(), "saved": save, "copied": copied})
            );
        }
        "screen" => {
            let save = rest.iter().any(|a| a == "--save");
            let copy = rest.iter().any(|a| a == "--copy");
            let cursor = rest.iter().any(|a| a == "--cursor");
            let name = rest
                .iter()
                .find(|a| !a.starts_with("--"))
                .map(String::as_str);
            let dir = if save { dir_images()? } else { temp_dir()? };
            let destination = unique_destination(&dir)?;
            // the picture frozen for the picker: what the person saw, without the picker itself
            let frozen = rest
                .iter()
                .position(|a| a == "--from")
                .and_then(|i| rest.get(i + 1));
            let (img, scale, _) = if let Some(file) = frozen {
                let img = image::open(file)
                    .context(nakar_language::t("Couldn't open frozen capture"))?
                    .to_rgba8();
                delete_frozen(Path::new(file));
                (img, 1.0, Default::default())
            } else if let Some(nom) = name {
                screenshot2::call_capture(|p, fd| {
                    p.call(
                        "CaptureScreen",
                        &(nom, screenshot2::options(cursor, true, true), fd),
                    )
                })?
            } else {
                screenshot2::call_capture(|p, fd| {
                    p.call(
                        "CaptureWorkspace",
                        &(screenshot2::options(cursor, true, true), fd),
                    )
                })?
            };
            screenshot2::write_png(&img, &destination)?;
            let copied = copy && copy_png(&destination);
            println!(
                "{}",
                json!({"ok": true, "path": destination, "width": img.width(), "height": img.height(), "scale": scale, "saved": save, "copied": copied})
            );
        }
        "window" => {
            let save = rest.iter().any(|a| a == "--save");
            let copy = rest.iter().any(|a| a == "--copy");
            let cursor = rest.iter().any(|a| a == "--cursor");
            let uuid = rest
                .iter()
                .find(|a| !a.starts_with("--"))
                .map(String::as_str);
            let dir = if save { dir_images()? } else { temp_dir()? };
            let destination = unique_destination(&dir)?;
            let (img, scale, wid) = if let Some(u) = uuid {
                screenshot2::call_capture(|p, fd| {
                    p.call(
                        "CaptureWindow",
                        &(u, screenshot2::options(cursor, true, true), fd),
                    )
                })?
            } else {
                screenshot2::call_capture(|p, fd| {
                    p.call(
                        "CaptureActiveWindow",
                        &(screenshot2::options(cursor, true, true), fd),
                    )
                })?
            };
            screenshot2::write_png(&img, &destination)?;
            let copied = copy && copy_png(&destination);
            println!(
                "{}",
                json!({"ok": true, "path": destination, "width": img.width(), "height": img.height(), "scale": scale, "windowId": wid, "saved": save, "copied": copied})
            );
        }
        "read" => {
            let [path] = rest else {
                bail!("Usage: nakar desktop capture read FILE");
            };
            let img = image::open(path)
                .context(nakar_language::t("Screenshot not found"))?
                .to_rgba8();
            read_and_copy(&img)?;
        }
        "save" => {
            let Some(origin) = rest.first() else {
                bail!("Usage: nakar desktop capture save SOURCE [TARGET]");
            };
            let src = Path::new(origin);
            ensure!(src.is_file(), nakar_language::t("Screenshot not found"));
            let destination = if let Some(d) = rest.get(1) {
                PathBuf::from(d)
            } else {
                unique_destination(&dir_images()?)?
            };
            if let Some(p) = destination.parent() {
                fs::create_dir_all(p)?;
            }
            if src != destination {
                let tmp = tempfile::Builder::new()
                    .prefix(".cap-")
                    .suffix(".png")
                    .tempfile_in(destination.parent().unwrap_or(Path::new("/tmp")))?;
                fs::copy(src, tmp.path())?;
                tmp.persist(&destination).map_err(|e| e.error)?;
            }
            println!("{}", json!({"ok": true, "path": destination}));
        }
        "copy" => {
            let [path] = rest else {
                bail!("Usage: nakar desktop capture copy FILE");
            };
            let ok = copy_png(Path::new(path));
            println!("{}", json!({"ok": ok}));
            if !ok {
                bail!("{}", nakar_language::t("Couldn't copy image to clipboard"));
            }
        }
        "last-zone" => {
            let zone: Option<LastZone> = last_zone_path()
                .ok()
                .and_then(|p| fs::read(p).ok())
                .and_then(|b| serde_json::from_slice(&b).ok());
            println!("{}", json!({"ok": true, "zone": zone}));
        }
        "annotate" => {
            let mut input = String::new();
            io::stdin().read_to_string(&mut input)?;
            let req: super::annotate::RequestAnnotate =
                serde_json::from_str(&input).context(nakar_language::t("Invalid annotations"))?;
            let (w, h) = super::annotate::apply(&req)?;
            let copied = rest.iter().any(|a| a == "--copy") && copy_png(Path::new(&req.output));
            println!(
                "{}",
                json!({"ok": true, "path": req.output, "width": w, "height": h, "copied": copied})
            );
        }
        "delete" => {
            if let Some(r) = rest.first() {
                delete_frozen(Path::new(r));
            }
            println!("{}", json!({"ok": true}));
        }
        _ => bail!(
            "{}",
            nakar_language::tr!("Unknown capture command: {op}", op = op)
        ),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn languages_to_read() {
        assert_eq!(reading_languages("es_CO"), "spa+eng");
        assert_eq!(reading_languages("en"), "eng");
        assert_eq!(reading_languages("zh_CN"), "chi_sim+eng");
        assert_eq!(reading_languages("zh_TW"), "chi_tra+eng");
    }

    #[test]
    fn a_shape_cuts_what_is_outside() {
        let mut img = image::RgbaImage::from_pixel(20, 20, image::Rgba([9, 9, 9, 255]));
        let line = parse_shape("0,0 20,0 0,20 nothing");
        assert_eq!(line.len(), 3);
        cut_shape(&mut img, &line).unwrap();
        assert_eq!(img.get_pixel(3, 3).0[3], 255);
        assert_eq!(img.get_pixel(17, 17).0[3], 0);
    }
}
