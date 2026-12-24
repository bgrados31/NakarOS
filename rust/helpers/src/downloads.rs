//! Tidy Downloads: `nakar downloads look | ordenar | deshacer`. Only moves loose files into folders by what they are; does not touch
//! existing folders, overwrites nothing, and saves each step so it can be undone.
use crate::*;
use anyhow::{bail, ensure};

// untranslated: from here
const FAMILIES: &[(&str, &[&str])] = &[
    (
        "images",
        &[
            "jpg", "jpeg", "png", "webp", "gif", "bmp", "svg", "heic", "heif", "avif", "tiff",
            "tif", "jxl", "raw", "cr2", "nef", "arw", "dng", "ico", "psd", "xcf", "kra",
        ],
    ),
    (
        "documents",
        &[
            "pdf", "doc", "docx", "odt", "rtf", "txt", "md", "xls", "xlsx", "ods", "csv", "ppt",
            "pptx", "odp", "epub", "mobi", "pages", "numbers", "key", "tex", "html", "htm", "ics",
            "eml", "json", "xml",
        ],
    ),
    (
        "videos",
        &[
            "mp4", "mkv", "webm", "mov", "avi", "m4v", "wmv", "flv", "mpg", "mpeg", "ts", "srt",
            "3gp",
        ],
    ),
    (
        "music",
        &[
            "mp3", "flac", "ogg", "opus", "m4a", "wav", "aac", "wma", "aiff", "mid", "midi",
        ],
    ),
    (
        "compressed",
        &[
            "zip", "rar", "7z", "tar", "gz", "xz", "bz2", "zst", "tgz", "txz", "lz4", "cbz", "cbr",
        ],
    ),
    (
        "programs",
        &[
            "exe",
            "msi",
            "deb",
            "rpm",
            "appimage",
            "flatpakref",
            "flatpak",
            "dmg",
            "pkg",
            "apk",
            "iso",
            "img",
            "jar",
            "run",
            "sh",
            "torrent",
        ],
    ),
];
/// Half-downloaded: left untouched.
const HALF_DONE: &[&str] = &[
    "part",
    "crdownload",
    "tmp",
    "download",
    "aria2",
    "partial",
    "opdownload",
    "ytdl",
];
// untranslated: to here

fn title(family: &str) -> &'static str {
    match family {
        "images" => t("Pictures"),
        "documents" => t("Documents"),
        "videos" => t("Videos"),
        "music" => t("Music"),
        "compressed" => t("Archive Manager"),
        "programs" => t("Programs"),
        _ => t("Other"),
    }
}

fn family(p: &Path) -> &'static str {
    let e = extension(p);
    FAMILIES
        .iter()
        .find(|(_, l)| l.contains(&e.as_str()))
        .map_or("others", |c| c.0)
}

fn its() -> Result<PathBuf> {
    let said = std::process::Command::new("xdg-user-dir")
        .arg("DOWNLOAD")
        .output()
        .ok()
        .map(|o| PathBuf::from(String::from_utf8_lossy(&o.stdout).trim()));
    let house = house()?;
    let d = said
        .filter(|d| d.is_absolute() && *d != house)
        .unwrap_or_else(|| house.join("Descargas"));
    ensure!(d.is_dir(), t("I can't find the Downloads folder"));
    Ok(d)
}

/// Loose files already finished downloading, along with what they are.
fn loose(d: &Path) -> Result<Vec<(PathBuf, &'static str)>> {
    let mut v: Vec<_> = fs::read_dir(d)?
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
        .map(|e| e.path())
        .filter(|p| {
            let n = p.file_name().unwrap_or_default().to_string_lossy();
            !n.starts_with('.') && !HALF_DONE.contains(&extension(p).as_str())
        })
        // Chrome and Firefox reserve the final name while downloading to another
        .filter(|p| {
            !HALF_DONE.iter().any(|m| {
                let mut o = p.clone().into_os_string();
                o.push(".");
                o.push(m);
                Path::new(&o).exists()
            })
        })
        .map(|p| {
            let c = family(&p);
            (p, c)
        })
        .collect();
    v.sort();
    Ok(v)
}

fn look(d: &Path) -> Result<V> {
    let l = loose(d)?;
    let groups: Vec<V> = FAMILIES
        .iter()
        .map(|c| c.0)
        .chain(["others"])
        .filter_map(|c| {
            let de: Vec<&PathBuf> = l.iter().filter(|x| x.1 == c).map(|x| &x.0).collect();
            (!de.is_empty()).then(|| {
                json!({"family": c, "title": title(c), "howmany": de.len(),
                    "examples": de.iter().take(3).map(|p| p.file_name().unwrap_or_default().to_string_lossy()).collect::<Vec<_>>()})
            })
        })
        .collect();
    Ok(json!({"folder": d, "howmany": l.len(), "groups": groups}))
}

fn sort(d: &Path, daily: &Path) -> Result<V> {
    let mut done: Vec<V> = vec![];
    let mut folders: Vec<PathBuf> = vec![];
    let mut bad = 0;
    for (p, c) in loose(d)? {
        let en = d.join(title(c));
        if !en.is_dir() {
            fs::create_dir(&en)
                .with_context(|| t("I can't create folders in Downloads").to_string())?;
            folders.push(en.clone());
        }
        let a = free(&en.join(p.file_name().unwrap_or_default()));
        if fs::rename(&p, &a).is_ok() {
            done.push(json!([p, a]));
        } else {
            bad += 1;
        }
    }
    if !done.is_empty() {
        writes(
            daily,
            &serde_json::to_vec(&json!({"when": now(), "moved": done, "folders": folders}))?,
        )?;
    }
    Ok(json!({"folder": d, "moved": done.len(), "bad": bad}))
}

fn undo(daily: &Path) -> Result<V> {
    let nothing = || t("There's nothing to undo in Downloads");
    let v: V =
        serde_json::from_slice(&fs::read(daily).with_context(nothing)?).with_context(nothing)?;
    let (mut ok, mut bad) = (0, 0);
    for par in v["moved"].as_array().into_iter().flatten() {
        let (Some(de), Some(a)) = (par[0].as_str(), par[1].as_str()) else {
            continue;
        };
        // anything no longer where it was left is the user's business
        if Path::new(a).is_file() && fs::rename(a, free(Path::new(de))).is_ok() {
            ok += 1;
        } else {
            bad += 1;
        }
    }
    for c in v["folders"].as_array().into_iter().flatten() {
        // only if it ended up empty
        let _ = c.as_str().map(fs::remove_dir);
    }
    fs::remove_file(daily)?;
    Ok(json!({"moved": ok, "bad": bad}))
}

pub fn main(args: &[String]) -> i32 {
    answers((|| {
        let daily = state()?.join("downloads.json");
        match args.first().map(String::as_str) {
            Some("look") => look(&its()?),
            Some("sort") => sort(&its()?, &daily),
            Some("undo") => undo(&daily),
            _ => bail!("Usage: nakar downloads look | sort | undo"), // untranslated
        }
    })())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_and_leaves_it_as_it_was() {
        let d = tempfile::tempdir().unwrap();
        let (dir, daily) = (d.path().join("d"), d.path().join("e/daily.json"));
        fs::create_dir_all(dir.join("Pictures")).unwrap();
        fs::create_dir(dir.join("Viaje")).unwrap();
        for n in [
            "a.jpg",
            "Pictures/a.jpg",
            "b.PDF",
            "odd",
            "c.mp4.part",
            "e.zip",
            "e.zip.crdownload",
            ".hidden",
            "Viaje/x.jpg",
        ] {
            fs::write(dir.join(n), n).unwrap();
        }
        let before = look(&dir).unwrap();
        assert_eq!(before["howmany"], 3);
        assert_eq!(sort(&dir, &daily).unwrap()["moved"], 3);
        assert_eq!(
            fs::read_to_string(dir.join("Pictures/a.jpg")).unwrap(),
            "Pictures/a.jpg"
        );
        assert_eq!(
            fs::read_to_string(dir.join("Pictures/a (2).jpg")).unwrap(),
            "a.jpg"
        );
        assert!(dir.join("Documents/b.PDF").is_file() && dir.join("Other/odd").is_file());
        for n in ["c.mp4.part", "e.zip", ".hidden", "Viaje/x.jpg"] {
            assert!(dir.join(n).is_file(), "{n}");
        }
        assert_eq!(undo(&daily).unwrap()["moved"], 3);
        assert!(dir.join("a.jpg").is_file() && dir.join("b.PDF").is_file());
        assert!(!dir.join("Documents").exists() && dir.join("Pictures").is_dir());
        assert!(undo(&daily).is_err());
    }
}
