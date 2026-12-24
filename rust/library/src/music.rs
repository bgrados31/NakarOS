//! Music library (`nakar library music [--watch] [DIR…]`).

use std::collections::HashMap;
use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Mutex;
use std::thread;
use std::time::Duration;

use image::codecs::jpeg::JpegEncoder;
use lofty::file::{AudioFile, TaggedFileExt};
use lofty::tag::{Accessor, ItemKey};
use serde::{Deserialize, Serialize};

use crate::common::{self, Found, Watchman};
use crate::thumbnails;

const AUDIO_EXTS: &[&str] = &[
    "mp3", "flac", "ogg", "oga", "opus", "wav", "m4a", "aac", "wma", "aiff", "aif", "ape", "wv",
    "mka", "weba",
];
const DEBOUNCE: Duration = Duration::from_millis(400);
const COVER_MAX: u32 = 512;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ItemMusic {
    pub path: String,
    pub name: String,
    pub dir: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    #[serde(rename = "albumArtist")]
    pub album_artist: String,
    pub track: u32,
    pub disc: u32,
    pub year: u32,
    pub genre: String,
    /// milisegundos
    pub dur: u64,
    pub size: u64,
    pub mtime: i64,
    pub cover: String,
}

#[derive(Serialize)]
struct MusicOutput<'a> {
    items: &'a [ItemMusic],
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

    let roots = music_roots(&extras);
    let path_cache = path_cache_music(&roots);
    let dir_artworks = common::dir_cache().join("artworks");
    let _ = fs::create_dir_all(&dir_artworks);

    let mut cache_map: HashMap<String, ItemMusic> = HashMap::new();
    if let Some(priors) = read_cache(&path_cache) {
        if common::write_line_json(&MusicOutput {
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

    let (mut current, mut dirs) = build_list(&roots, &cache_map, &dir_artworks);
    save_cache(&path_cache, &current);
    if common::write_line_json(&MusicOutput {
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
        let (fresh, fresh_dirs) = build_list(&roots, &cache_map, &dir_artworks);
        dirs = fresh_dirs;
        review = vig.register_dirs(&dirs);
        if fresh != current {
            current = fresh;
            save_cache(&path_cache, &current);
            if common::write_line_json(&MusicOutput {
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

pub(crate) fn main_music_folder() -> PathBuf {
    let house = common::dir_home();
    if let Some(xdg) = glib::user_special_dir(glib::UserDirectory::Music)
        && xdg != house
    {
        return xdg;
    }
    let esp = house.join("Música"); // untranslated
    if esp.is_dir() {
        return esp;
    }
    let eng = house.join("Music");
    if eng.is_dir() {
        return eng;
    }
    esp
}

pub fn music_folder() -> PathBuf {
    main_music_folder()
}

/// Reads the on-disk cache without walking the filesystem, for instant startup.
pub fn read_fast_cache(extras: &[PathBuf]) -> Option<Vec<ItemMusic>> {
    let roots = music_roots(extras);
    let path_cache = path_cache_music(&roots);
    read_cache(&path_cache)
}

/// Scans the local library using the shared cache and updates that cache.
pub fn scan_music(extras: &[PathBuf]) -> Vec<ItemMusic> {
    let roots = music_roots(extras);
    let path_cache = path_cache_music(&roots);
    let dir_artworks = common::dir_cache().join("artworks");
    let _ = fs::create_dir_all(&dir_artworks);
    let mut cache_map: HashMap<String, ItemMusic> = HashMap::new();
    if let Some(priors) = read_cache(&path_cache) {
        for it in priors {
            cache_map.insert(it.path.clone(), it);
        }
    }
    let (current, _) = build_list(&roots, &cache_map, &dir_artworks);
    save_cache(&path_cache, &current);
    current
}

/// Parses a single audio file (for example, dragged in from another folder).
pub fn parse_file(path: &Path) -> Option<ItemMusic> {
    let meta = fs::metadata(path).ok()?;
    if !meta.is_file() {
        return None;
    }
    let ext = common::extension(path);
    if !es_audio(&ext) {
        return None;
    }
    let dir_artworks = common::dir_cache().join("artworks");
    let _ = fs::create_dir_all(&dir_artworks);
    let h = Found {
        path: path.to_path_buf(),
        size: meta.len(),
        mtime: common::mtime_ms(&meta),
    };
    Some(parse_track(&h, &dir_artworks))
}

fn music_roots(extras: &[PathBuf]) -> Vec<(PathBuf, u8)> {
    let house = common::dir_home();
    let mut roots = Vec::new();
    if let Some(xdg) = glib::user_special_dir(glib::UserDirectory::Music)
        && xdg != house
        && xdg.exists()
    {
        roots.push((xdg, 99u8));
    }
    // untranslated: from here
    for name in ["Music", "Música"] {
        // untranslated: to here
        let p = house.join(name);
        if p.exists() && !roots.iter().any(|(r, _)| r == &p) {
            roots.push((p, 99));
        }
    }
    for e in extras {
        if !roots.iter().any(|(r, _)| r == e) {
            roots.push((e.clone(), 99));
        }
    }
    roots
}

fn path_cache_music(roots: &[(PathBuf, u8)]) -> PathBuf {
    let mut key = String::new();
    for (r, _) in roots {
        key.push_str(&r.to_string_lossy());
        key.push('\n');
    }
    common::dir_cache()
        .join("library")
        .join(format!("music-{}.json", common::md5_hex(key.as_bytes())))
}

fn read_cache(path: &Path) -> Option<Vec<ItemMusic>> {
    let bytes = fs::read(path).ok()?;
    serde_json::from_slice(&bytes).ok()
}

fn save_cache(path: &Path, items: &[ItemMusic]) {
    if let Ok(bytes) = serde_json::to_vec(items) {
        let _ = common::save_atomic(path, &bytes);
    }
}

fn es_audio(ext: &str) -> bool {
    AUDIO_EXTS.contains(&ext)
}

fn build_list(
    roots: &[(PathBuf, u8)],
    cache: &HashMap<String, ItemMusic>,
    dir_artworks: &Path,
) -> (Vec<ItemMusic>, Vec<PathBuf>) {
    let (found, dirs) = common::scan_roots(roots, false, es_audio);
    let mut ready: Vec<ItemMusic> = Vec::with_capacity(found.len());
    let mut pendings: Vec<Found> = Vec::new();

    for h in found {
        let path_s = h.path.to_string_lossy().into_owned();
        if let Some(prev) = cache.get(&path_s)
            && prev.mtime == h.mtime
            && prev.size == h.size
            && (prev.cover.is_empty() || Path::new(&prev.cover).is_file())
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
                            let Ok(mut g) = queue.lock() else { break };
                            g.next()
                        };
                        let Some(h) = item else { break };
                        let parsed = parse_track(&h, dir_artworks);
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

    ready.sort_by(|a, b| {
        a.artist
            .to_lowercase()
            .cmp(&b.artist.to_lowercase())
            .then_with(|| a.album.to_lowercase().cmp(&b.album.to_lowercase()))
            .then_with(|| a.disc.cmp(&b.disc))
            .then_with(|| a.track.cmp(&b.track))
            .then_with(|| a.path.cmp(&b.path))
    });
    (ready, dirs)
}

fn parse_track(h: &Found, dir_artworks: &Path) -> ItemMusic {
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

    let mut title = String::new();
    let mut artist = String::new();
    let mut album = String::new();
    let mut album_artist = String::new();
    let mut track = 0u32;
    let mut disc = 0u32;
    let mut year = 0u32;
    let mut genre = String::new();
    let mut dur = 0u64;
    let mut cover = String::new();

    if let Ok(tagged) = lofty::read_from_path(&h.path) {
        dur = tagged.properties().duration().as_millis() as u64;
        if let Some(tag) = tagged.primary_tag().or_else(|| tagged.first_tag()) {
            title = tag
                .title()
                .map(|s| s.trim().to_string())
                .unwrap_or_default();
            artist = tag
                .artist()
                .map(|s| s.trim().to_string())
                .unwrap_or_default();
            album = tag
                .album()
                .map(|s| s.trim().to_string())
                .unwrap_or_default();
            album_artist = tag
                .get_string(&ItemKey::AlbumArtist)
                .map(|s| s.trim().to_string())
                .unwrap_or_default();
            track = tag.track().unwrap_or(0);
            disc = tag.disk().unwrap_or(0);
            year = tag.year().unwrap_or(0);
            genre = tag
                .genre()
                .map(|s| s.trim().to_string())
                .unwrap_or_default();

            if let Some(pic) = tag.pictures().first()
                && let Some(c) = save_artwork_bytes(pic.data(), dir_artworks)
            {
                cover = c;
            }
        }
    } else if let Some(fp) = read_with_ffprobe(&h.path) {
        title = fp.title;
        artist = fp.artist;
        album = fp.album;
        album_artist = fp.album_artist;
        track = fp.track;
        disc = fp.disc;
        year = fp.year;
        genre = fp.genre;
        dur = (fp.dur * 1000.0) as u64;
    }

    if title.is_empty() {
        let stem = h
            .path
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| name.clone());
        let (art_inf, tit_inf) = deduce_from_name(&stem);
        title = tit_inf;
        if artist.is_empty() {
            artist = art_inf;
        }
    }

    if cover.is_empty()
        && let Some(parent) = h.path.parent()
    {
        cover = find_folder_artwork(parent).unwrap_or_default();
    }

    ItemMusic {
        path: path_s,
        name,
        dir,
        title,
        artist,
        album,
        album_artist,
        track,
        disc,
        year,
        genre,
        dur,
        size: h.size,
        mtime: h.mtime,
        cover,
    }
}

/// Cleans an untagged filename: strips numeric prefix (`01 - `, `01. `)
/// and splits `Artist - Title` if present.
pub(crate) fn deduce_from_name(stem: &str) -> (String, String) {
    let mut s = stem.trim();
    // Strip track number prefix: "01 - ...", "01. ...", "01_..."
    let dig = s.bytes().take_while(u8::is_ascii_digit).count();
    if dig > 0 && dig <= 3 {
        let rest = s[dig..].trim_start();
        if let Some(after) = rest
            .strip_prefix('-')
            .or_else(|| rest.strip_prefix('.'))
            .or_else(|| rest.strip_prefix('_'))
        {
            let clean = after.trim_start();
            if !clean.is_empty() {
                s = clean;
            }
        }
    }
    if let Some((left, right)) = s.split_once(" - ") {
        let a = left.trim();
        let t = right.trim();
        if !a.is_empty() && !t.is_empty() {
            return (a.to_string(), t.to_string());
        }
    }
    (String::new(), s.to_string())
}

/// Saves embedded cover art as a JPEG of max 512 px named by the MD5 of its content,
/// so a whole album shares the same cached file.
fn save_artwork_bytes(bytes: &[u8], dir_artworks: &Path) -> Option<String> {
    if bytes.is_empty() {
        return None;
    }
    let key = common::md5_hex(bytes);
    let destination = dir_artworks.join(format!("{key}.jpg"));
    if destination
        .metadata()
        .is_ok_and(|m| m.is_file() && m.len() > 0)
    {
        return Some(destination.to_string_lossy().into_owned());
    }
    let img = image::ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .ok()?
        .decode()
        .ok()?;
    let scaled = thumbnails::side_scale_max(img, COVER_MAX).to_rgb8();
    let mut out = Vec::new();
    let mut enc = JpegEncoder::new_with_quality(&mut out, 85);
    enc.encode_image(&scaled).ok()?;
    common::save_atomic(&destination, &out).ok()?;
    Some(destination.to_string_lossy().into_owned())
}

fn find_folder_artwork(dir: &Path) -> Option<String> {
    let inputs = fs::read_dir(dir).ok()?;
    let mut best: Vec<(u8, PathBuf)> = Vec::new();
    for e in inputs.flatten() {
        let Ok(t) = e.file_type() else { continue };
        if !t.is_file() {
            continue;
        }
        let path = e.path();
        if !matches!(
            common::extension(&path).as_str(),
            "jpg" | "jpeg" | "png" | "webp"
        ) {
            continue;
        }
        let base = path
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .to_ascii_lowercase();
        let prio = match base.as_str() {
            "cover" => 0,
            "folder" => 1,
            "front" => 2,
            _ => continue,
        };
        best.push((prio, path));
    }
    best.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
    best.into_iter()
        .next()
        .map(|(_, p)| p.to_string_lossy().into_owned())
}

struct FfprobeTags {
    title: String,
    artist: String,
    album: String,
    album_artist: String,
    track: u32,
    disc: u32,
    year: u32,
    genre: String,
    dur: f64,
}

fn read_with_ffprobe(path: &Path) -> Option<FfprobeTags> {
    let out = Command::new("ffprobe")
        .args([
            "-v",
            "error",
            "-print_format",
            "json",
            "-show_format",
            "-show_streams",
        ])
        .arg(path)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).ok()?;
    let mut tags: HashMap<String, String> = HashMap::new();
    let mut add = |obj: &serde_json::Value| {
        if let Some(m) = obj["tags"].as_object() {
            for (k, val) in m {
                if let Some(s) = val.as_str() {
                    tags.entry(k.to_ascii_lowercase())
                        .or_insert_with(|| s.trim().to_string());
                }
            }
        }
    };
    add(&v["format"]);
    if let Some(arr) = v["streams"].as_array() {
        for s in arr {
            if s["codec_type"] == "audio" {
                add(s);
            }
        }
    }
    let parse_num = |k: &str| -> u32 {
        tags.get(k)
            .and_then(|s| s.split('/').next())
            .and_then(|s| s.trim().parse().ok())
            .unwrap_or(0)
    };
    let track = parse_num("track").max(parse_num("tracknumber"));
    let disc = parse_num("disc").max(parse_num("discnumber"));
    let year = tags
        .get("date")
        .or_else(|| tags.get("year"))
        .and_then(|s| s.get(..4))
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    Some(FfprobeTags {
        title: tags.remove("title").unwrap_or_default(),
        artist: tags.remove("artist").unwrap_or_default(),
        album: tags.remove("album").unwrap_or_default(),
        album_artist: tags
            .remove("album_artist")
            .or_else(|| tags.remove("albumartist"))
            .unwrap_or_default(),
        track,
        disc,
        year,
        genre: tags.remove("genre").unwrap_or_default(),
        dur: v["format"]["duration"]
            .as_str()
            .and_then(|s| s.parse().ok())
            .unwrap_or(0.0),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deduces_artist_and_title_without_tags() {
        assert_eq!(
            deduce_from_name("01 - Daft Punk - Digital Love"),
            ("Daft Punk".into(), "Digital Love".into())
        );
        assert_eq!(
            deduce_from_name("03. Solo Título"),
            (String::new(), "Solo Título".into())
        );
    }
}
