//! `nakar documents can FILE` and `nakar documents recent [--watch]`.
use super::*;
use inotify::{Inotify, WatchMask};
use percent_encoding::percent_decode_str;
use std::{
    collections::{HashMap, HashSet},
    os::unix::fs::MetadataExt,
    time::{Duration, Instant},
};

const PDF_EXTS: &[&str] = &["pdf"];
const OFFICE_EXTS: &[&str] = &[
    "docx", "doc", "docm", "dotx", "odt", "rtf", "pptx", "ppt", "odp", "ppsx", "pps",
];
const SHEET_EXTS: &[&str] = &["xlsx", "xlsm", "xls", "ods", "csv", "tsv"];
const TEXT_EXTS: &[&str] = &[
    "txt", "md", "log", "conf", "ini", "json", "toml", "yaml", "yml", "xml", "csv", "tsv", "rs",
    "py", "js", "ts", "qml", "nix", "sh", "c", "h", "cpp", "css", "html", "sql",
];

pub fn file_family(path: &Path) -> Option<&'static str> {
    let ext = path
        .extension()
        .unwrap_or_default()
        .to_string_lossy()
        .to_ascii_lowercase();
    if PDF_EXTS.contains(&ext.as_str()) {
        return Some("pdf");
    }
    if SHEET_EXTS.contains(&ext.as_str()) {
        return Some("sheet");
    }
    if OFFICE_EXTS.contains(&ext.as_str()) {
        return Some("office");
    }
    if TEXT_EXTS.contains(&ext.as_str()) {
        return Some("text");
    }
    if path.is_file() && text::seems_text(path) {
        return Some("text");
    }
    None
}

pub fn can(path: &Path) -> i32 {
    if !path.is_file() {
        return 1;
    }
    if file_family(path).is_some() { 0 } else { 1 }
}

fn kind_recent(path: &Path) -> Option<&'static str> {
    let ext = path
        .extension()
        .unwrap_or_default()
        .to_string_lossy()
        .to_ascii_lowercase();
    if PDF_EXTS.contains(&ext.as_str()) {
        Some("pdf")
    } else if SHEET_EXTS.contains(&ext.as_str()) {
        Some("sheet")
    } else if matches!(ext.as_str(), "pptx" | "ppt" | "odp" | "ppsx" | "pps") {
        Some("presentation")
    } else if OFFICE_EXTS.contains(&ext.as_str()) {
        Some("office")
    } else if TEXT_EXTS.contains(&ext.as_str()) {
        Some("text")
    } else {
        None
    }
}

fn parse_iso_ms(s: &str) -> i64 {
    // "2026-12-22T12:34:56Z" or with timezone
    let bytes = s.as_bytes();
    if bytes.len() < 19 {
        return 0;
    }
    let y: i64 = s[0..4].parse().unwrap_or(0);
    let mo: u64 = s[5..7].parse().unwrap_or(0);
    let day: u64 = s[8..10].parse().unwrap_or(0);
    let h: i64 = s[11..13].parse().unwrap_or(0);
    let mi: i64 = s[14..16].parse().unwrap_or(0);
    let se: i64 = s[17..19].parse().unwrap_or(0);
    if y < 1970 || !(1..=12).contains(&mo) || !(1..=31).contains(&day) {
        return 0;
    }
    let y_adj = y - i64::from(mo <= 2);
    let era = if y_adj >= 0 { y_adj } else { y_adj - 399 } / 400;
    let yoe = (y_adj - era * 400) as u64;
    let doy = (153 * (if mo > 2 { mo - 3 } else { mo + 9 }) + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe as i64 - 719_468;
    (days * 86_400 + h * 3600 + mi * 60 + se) * 1000
}

fn xbel_path() -> PathBuf {
    if let Ok(p) = env::var("RECENT_XBEL")
        && !p.is_empty()
    {
        return PathBuf::from(p);
    }
    let data = env::var_os("XDG_DATA_HOME")
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| home_dir().join(".local/share"));
    data.join("recently-used.xbel")
}

fn read_xbel() -> HashMap<PathBuf, i64> {
    let mut map = HashMap::new();
    let Ok(xml) = fs::read_to_string(xbel_path()) else {
        return map;
    };
    let Ok(doc) = roxmltree::Document::parse(&xml) else {
        return map;
    };
    for bm in doc.descendants().filter(|n| n.has_tag_name("bookmark")) {
        let Some(href) = bm.attribute("href").and_then(|s| s.strip_prefix("file://")) else {
            continue;
        };
        let dec = percent_decode_str(href).decode_utf8_lossy().into_owned();
        let p = PathBuf::from(dec);
        if !p.is_file() || kind_recent(&p).is_none() {
            continue;
        }
        let ts = bm
            .attribute("visited")
            .or_else(|| bm.attribute("modified"))
            .or_else(|| bm.attribute("added"))
            .map(parse_iso_ms)
            .unwrap_or(0);
        map.entry(p).and_modify(|e| *e = (*e).max(ts)).or_insert(ts);
    }
    map
}

fn documents_roots() -> Vec<PathBuf> {
    let h = home_dir();
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for name in [
        "Documentos",
        "Documents",
        "Descargas",
        "Downloads",
        "Escritorio",
        "Desktop",
    ] {
        let p = h.join(name);
        if p.is_dir()
            && let Ok(real) = fs::canonicalize(&p)
            && seen.insert(real)
        {
            out.push(p);
        }
    }
    out
}

/// The last thing that happened to a document, and what it was. One copied, downloaded or unpacked keeps the date it was
/// edited somewhere else: here it counts from when it arrived.
fn moment(p: &Path, opened: i64, mtime: i64, born: i64) -> (i64, &'static str) {
    let (when, why) = match born - mtime {
        _ if born == 0 => (mtime, "edited"),
        d if d > 60_000 => (
            born,
            if from_archive(p) {
                "extracted"
            } else {
                "added"
            },
        ),
        d if d >= -60_000 => (mtime, "created"),
        _ => (mtime, "edited"),
    };
    if opened >= when {
        (opened, "opened")
    } else {
        (when, why)
    }
}

/// In a folder named after the archive that is still next to it (`Report/` and `Report.zip`), up to three levels up.
fn from_archive(p: &Path) -> bool {
    p.ancestors().skip(1).take(3).any(|d| {
        d.file_name().is_some()
            && [
                "zip", "rar", "7z", "tar", "tar.gz", "tgz", "tar.xz", "tar.bz2", "tar.zst",
            ]
            .iter()
            .any(|x| {
                let mut name = d.as_os_str().to_owned();
                name.push(".");
                name.push(x);
                Path::new(&name).is_file()
            })
    })
}

fn scan_recent() -> Vec<V> {
    let opened_map = read_xbel();
    let mut found: HashMap<PathBuf, i64> = opened_map.clone();
    let mut seen_dirs: HashSet<(u64, u64)> = HashSet::new();

    for root in documents_roots() {
        let mut stack = vec![(root, 0usize)];
        while let Some((dir, depth)) = stack.pop() {
            if depth > 5 {
                continue;
            }
            let Ok(rd) = fs::read_dir(&dir) else { continue };
            for e in rd.flatten() {
                let name = e.file_name().to_string_lossy().into_owned();
                if name.starts_with('.') || matches!(name.as_str(), "node_modules" | "target") {
                    continue;
                }
                let p = e.path();
                let Ok(ft) = e.file_type() else { continue };
                if ft.is_dir() {
                    if depth < 5
                        && let Ok(m) = e.metadata()
                        && seen_dirs.insert((m.dev(), m.ino()))
                    {
                        stack.push((p, depth + 1));
                    }
                } else if ft.is_file() && kind_recent(&p).is_some() {
                    found.entry(p).or_insert(0);
                }
            }
        }
    }

    let mut items: Vec<(i64, V)> = Vec::with_capacity(found.len());
    for (p, opened) in found {
        let Ok(m) = fs::metadata(&p) else { continue };
        let Some(kind) = kind_recent(&p) else {
            continue;
        };
        let mtime = m.mtime().saturating_mul(1000) + m.mtime_nsec() / 1_000_000;
        let born = m
            .created()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok());
        let (sort_key, why) = moment(&p, opened, mtime, born.map_or(0, |d| d.as_millis() as i64));
        items.push((
            sort_key,
            json!({
                "path": p,
                "name": p.file_name().unwrap_or_default().to_string_lossy(),
                "dir": p.parent().unwrap_or(Path::new("")),
                "size": m.len(),
                "mtime": mtime,
                "opened": opened,
                "when": sort_key,
                "why": why,
                "kind": kind,
            }),
        ));
    }
    items.sort_by_key(|a| std::cmp::Reverse(a.0));
    items.into_iter().map(|(_, v)| v).collect()
}

pub fn recent(watch: bool) -> i32 {
    unsafe {
        libc::signal(libc::SIGPIPE, libc::SIG_IGN);
        libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM);
    }
    if !watch {
        let _ = emit(json!({"items": scan_recent(), "final": true}));
        return 0;
    }

    // The watch is set before the first pass: whatever arrives between the two isn't lost
    let Ok(mut inot) = Inotify::init() else {
        return 0;
    };
    let mask = WatchMask::CREATE
        | WatchMask::DELETE
        | WatchMask::MOVED_TO
        | WatchMask::MOVED_FROM
        | WatchMask::CLOSE_WRITE;
    for r in documents_roots() {
        let _ = inot.watches().add(&r, mask);
    }
    if let Some(par) = xbel_path().parent() {
        let _ = fs::create_dir_all(par);
        let _ = inot.watches().add(par, mask);
    }

    let mut last = scan_recent();
    if emit(json!({"items": last, "final": true})).is_err() {
        return 0;
    }

    let mut buf = [0u8; 4096];
    loop {
        if inot.read_events_blocking(&mut buf).is_err() {
            break;
        }
        // Groups bursts of changes for 400 ms before rescanning.
        let until = Instant::now() + Duration::from_millis(400);
        while Instant::now() < until {
            std::thread::sleep(Duration::from_millis(50));
            let _ = inot.read_events(&mut buf);
        }
        let next = scan_recent();
        if next != last {
            last = next;
            if emit(json!({"items": last, "final": true})).is_err() {
                break;
            }
        }
    }
    0
}
