//! Data model, persistence (`gallery.json`), date/folder formatting, albums, memories,
//! subtitles (`.srt`/`.vtt` UTF-8 + Latin-1 fallback), and editor adjustments.
use chrono::{Datelike, Local, TimeZone, Timelike};
use nakar_kit::words::{fill, say, said};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::{HashMap, HashSet},
    fs,
    path::{Path, PathBuf},
};

pub const IMAGE_EXTS: &[&str] = &[
    "jpg", "jpeg", "png", "webp", "gif", "bmp", "avif", "heic", "heif", "svg", "tif", "tiff", "jxl",
];
pub const VIDEO_EXTS: &[&str] = &[
    "mp4", "webm", "mkv", "mov", "avi", "m4v", "wmv", "flv", "mpg", "mpeg", "ogv", "3gp", "ts",
];
pub const TURN_EXTS: &[&str] = &["jpg", "jpeg", "png", "webp", "bmp", "tif", "tiff"];

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct PhotoItem {
    pub path: String,
    pub name: String,
    #[serde(default)]
    pub dir: String,
    #[serde(default)]
    pub size: u64,
    #[serde(default)]
    pub mtime: i64,
    #[serde(default)]
    pub taken: i64,
    #[serde(default)]
    pub w: u32,
    #[serde(default)]
    pub h: u32,
    #[serde(default)]
    pub video: bool,
    #[serde(default)]
    pub dur: u64,
    #[serde(default)]
    pub shot: bool,
    #[serde(default)]
    pub camera: String,
}

impl PhotoItem {
    pub fn from_path(path: &str) -> Self {
        let p = Path::new(path);
        let name = file_name(path);
        let dir = file_dir(path);
        let meta = fs::metadata(p).ok();
        let size = meta.as_ref().map_or(0, |m| m.len());
        let mtime = meta
            .as_ref()
            .and_then(|m| m.modified().ok())
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map_or(0, |d| d.as_millis() as i64);
        PhotoItem {
            path: path.to_string(),
            name: name.clone(),
            dir,
            size,
            mtime,
            taken: mtime,
            w: 0,
            h: 0,
            video: is_video_path(path),
            dur: 0,
            shot: is_shot_name(&name),
            camera: String::new(),
        }
    }

    pub fn aspect(&self) -> f64 {
        if self.w > 0 && self.h > 0 {
            self.w as f64 / self.h as f64
        } else {
            1.0
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
pub struct UserAlbum {
    pub name: String,
    #[serde(default)]
    pub items: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Prefs {
    #[serde(default)]
    pub order: String,
    #[serde(default)]
    pub favs: Vec<String>,
    #[serde(default)]
    pub albums: Vec<UserAlbum>,
    #[serde(default = "default_zoom")]
    pub zoom: i32,
    #[serde(default = "default_vol")]
    pub volume: f64,
    #[serde(default)]
    pub seen: HashMap<String, i64>,
}

fn default_zoom() -> i32 { 2 }
fn default_vol() -> f64 { 0.8 }

impl Default for Prefs {
    fn default() -> Self {
        Self {
            order: String::new(),
            favs: Vec::new(),
            albums: Vec::new(),
            zoom: 2,
            volume: 0.8,
            seen: HashMap::new(),
        }
    }
}

impl Prefs {
    pub fn file() -> PathBuf {
        let base = std::env::var_os("XDG_STATE_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".local/state")
            });
        base.join("nakar/gallery.json")
    }

    pub fn load() -> Self {
        let p = Self::file();
        fs::read_to_string(&p)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) {
        let p = Self::file();
        if let Ok(text) = serde_json::to_string_pretty(self) {
            let _ = nakar_kit::state::write(&p, &text);
        }
    }

    pub fn is_fav(&self, path: &str) -> bool {
        self.favs.iter().any(|p| p == path)
    }

    pub fn set_fav(&mut self, paths: &[String], on: bool) {
        let drop_set: HashSet<&str> = paths.iter().map(String::as_str).collect();
        let rest: Vec<String> = self
            .favs
            .iter()
            .filter(|p| !drop_set.contains(p.as_str()))
            .cloned()
            .collect();
        if on {
            let mut next = paths.to_vec();
            next.extend(rest);
            self.favs = next;
        } else {
            self.favs = rest;
        }
    }

    pub fn unique_album_name(&self, raw: &str) -> String {
        let base = raw.trim();
        let mut name = base.to_string();
        let mut i = 2u32;
        while self.albums.iter().any(|a| a.name == name) {
            name = format!("{base} {i}");
            i += 1;
        }
        name
    }

    pub fn remember_movie(&mut self, path: &str, dur_ms: i64, pos_ms: i64) {
        let keep = nakar_kit::blood::gallery_resume_keep(dur_ms, pos_ms);
        let mut next: Vec<(String, i64)> = self
            .seen
            .iter()
            .filter(|(k, _)| k.as_str() != path)
            .map(|(k, v)| (k.clone(), *v))
            .collect();
        if next.len() > 60 {
            let start = next.len() - 60;
            next.drain(0..start);
        }
        if let Some(at) = keep {
            next.push((path.to_string(), at));
        }
        self.seen = next.into_iter().collect();
    }
}

#[derive(Debug, Clone)]
pub struct AlbumView {
    pub id: String,
    pub name: String,
    pub own: bool,
    pub items: Vec<PhotoItem>,
}

#[derive(Debug, Clone)]
pub struct MemoryView {
    pub title: String,
    pub text: String,
    pub items: Vec<PhotoItem>,
}

#[derive(Debug, Clone)]
pub struct SectionMeta {
    pub title: String,
    pub start: usize,
    pub count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrackInfo {
    pub index: i32,
    pub title: String,
    pub lang: String,
}

#[derive(Debug, Clone)]
pub struct SubCue {
    pub from_ms: i64,
    pub to_ms: i64,
    pub text: String,
}

#[derive(Debug, Clone)]
pub struct SidecarSub {
    pub path: String,
    pub label: String,
    pub lang_hint: String,
}

#[derive(Debug, Clone, Default)]
pub struct ExifData {
    pub rows: Vec<(String, String)>,
    pub map_url: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EditParams {
    #[serde(default)]
    pub turn: i32,
    #[serde(default)]
    pub fh: bool,
    #[serde(default)]
    pub fv: bool,
    #[serde(default)]
    pub angle: f64,
    #[serde(default = "full_crop")]
    pub crop: [f64; 4],
    #[serde(default)]
    pub light: f64,
    #[serde(default)]
    pub contrast: f64,
    #[serde(default)]
    pub high: f64,
    #[serde(default)]
    pub shade: f64,
    #[serde(default)]
    pub sat: f64,
    #[serde(default)]
    pub warm: f64,
    #[serde(default)]
    pub tint: f64,
    #[serde(default)]
    pub fade: f64,
    #[serde(default)]
    pub vig: f64,
}

fn full_crop() -> [f64; 4] { [0.0, 0.0, 1.0, 1.0] }

impl Default for EditParams {
    fn default() -> Self {
        Self {
            turn: 0,
            fh: false,
            fv: false,
            angle: 0.0,
            crop: full_crop(),
            light: 0.0,
            contrast: 0.0,
            high: 0.0,
            shade: 0.0,
            sat: 0.0,
            warm: 0.0,
            tint: 0.0,
            fade: 0.0,
            vig: 0.0,
        }
    }
}

impl EditParams {
    pub fn is_dirty(&self) -> bool {
        !self.clean_json().as_object().is_none_or(|m| m.is_empty())
    }

    pub fn clean_json(&self) -> Value {
        let mut o = serde_json::Map::new();
        if self.turn.rem_euclid(4) != 0 {
            o.insert("turn".into(), json!(self.turn.rem_euclid(4)));
        }
        if self.fh { o.insert("fh".into(), json!(true)); }
        if self.fv { o.insert("fv".into(), json!(true)); }
        if self.angle.abs() > 0.01 { o.insert("angle".into(), json!(self.angle)); }
        let c = self.crop;
        if c[0] > 0.0005 || c[1] > 0.0005 || c[2] < 0.9995 || c[3] < 0.9995 {
            o.insert("crop".into(), json!([c[0], c[1], c[2], c[3]]));
        }
        for (k, v) in [
            ("light", self.light), ("contrast", self.contrast), ("high", self.high),
            ("shade", self.shade), ("sat", self.sat), ("warm", self.warm),
            ("tint", self.tint), ("fade", self.fade), ("vig", self.vig),
        ] {
            if v.abs() > 0.0005 {
                o.insert(k.into(), json!(v));
            }
        }
        Value::Object(o)
    }

    pub fn get_slider(&self, key: &str) -> f64 {
        match key {
            "light" => self.light, "contrast" => self.contrast, "high" => self.high,
            "shade" => self.shade, "sat" => self.sat, "warm" => self.warm,
            "tint" => self.tint, "fade" => self.fade, "vig" => self.vig,
            _ => 0.0,
        }
    }

    pub fn set_slider(&mut self, key: &str, v: f64) {
        match key {
            "light" => self.light = v, "contrast" => self.contrast = v, "high" => self.high = v,
            "shade" => self.shade = v, "sat" => self.sat = v, "warm" => self.warm = v,
            "tint" => self.tint = v, "fade" => self.fade = v, "vig" => self.vig = v,
            _ => {}
        }
    }

    pub fn apply_filter(&mut self, preset: &FilterPreset) {
        self.light = preset.light;
        self.contrast = preset.contrast;
        self.high = preset.high;
        self.shade = preset.shade;
        self.sat = preset.sat;
        self.warm = preset.warm;
        self.tint = preset.tint;
        self.fade = preset.fade;
        self.vig = preset.vig;
    }

    pub fn matches_filter(&self, preset: &FilterPreset) -> bool {
        (self.light - preset.light).abs() < 0.001
            && (self.contrast - preset.contrast).abs() < 0.001
            && (self.high - preset.high).abs() < 0.001
            && (self.shade - preset.shade).abs() < 0.001
            && (self.sat - preset.sat).abs() < 0.001
            && (self.warm - preset.warm).abs() < 0.001
            && (self.tint - preset.tint).abs() < 0.001
            && (self.fade - preset.fade).abs() < 0.001
            && (self.vig - preset.vig).abs() < 0.001
    }

    pub fn is_quarter_turned(&self) -> bool {
        self.turn.rem_euclid(2) == 1
    }
}

#[derive(Clone, Copy)]
pub struct FilterPreset {
    pub name: &'static str,
    pub light: f64,
    pub contrast: f64,
    pub high: f64,
    pub shade: f64,
    pub sat: f64,
    pub warm: f64,
    pub tint: f64,
    pub fade: f64,
    pub vig: f64,
}

// untranslated: preset names are translated at render via say()
pub const FILTERS: &[FilterPreset] = &[
    FilterPreset { name: "Original", light: 0.0, contrast: 0.0, high: 0.0, shade: 0.0, sat: 0.0, warm: 0.0, tint: 0.0, fade: 0.0, vig: 0.0 },
    FilterPreset { name: "Tide", light: 0.0, contrast: 0.1, high: 0.0, shade: 0.35, sat: 0.12, warm: -0.25, tint: 0.0, fade: 0.0, vig: 0.0 },
    FilterPreset { name: "Coral", light: 0.08, contrast: 0.0, high: 0.0, shade: 0.0, sat: 0.18, warm: 0.4, tint: 0.0, fade: 0.12, vig: 0.0 },
    FilterPreset { name: "Nacre", light: 0.0, contrast: 0.0, high: 0.2, shade: 0.0, sat: -0.18, warm: 0.0, tint: 0.2, fade: 0.45, vig: 0.0 },
    FilterPreset { name: "Abyss", light: 0.0, contrast: 0.45, high: 0.0, shade: -0.35, sat: -0.1, warm: -0.15, tint: 0.0, fade: 0.0, vig: 0.35 },
    FilterPreset { name: "Summer", light: 0.16, contrast: 0.12, high: 0.0, shade: 0.0, sat: 0.35, warm: 0.25, tint: 0.0, fade: 0.0, vig: 0.0 },
    FilterPreset { name: "Rain", light: 0.0, contrast: 0.08, high: 0.0, shade: 0.0, sat: -0.35, warm: -0.4, tint: 0.0, fade: 0.2, vig: 0.0 },
    FilterPreset { name: "Film", light: 0.0, contrast: 0.22, high: -0.2, shade: 0.0, sat: 0.0, warm: 0.15, tint: 0.0, fade: 0.3, vig: 0.25 },
    FilterPreset { name: "Ink", light: 0.0, contrast: 0.3, high: 0.0, shade: 0.0, sat: -1.0, warm: 0.0, tint: 0.0, fade: 0.0, vig: 0.0 },
    FilterPreset { name: "Silver", light: 0.08, contrast: 0.0, high: 0.0, shade: 0.0, sat: -1.0, warm: 0.0, tint: 0.0, fade: 0.35, vig: 0.0 },
];

pub fn file_ext(path: &str) -> String {
    Path::new(path)
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default()
}

pub fn file_name(path: &str) -> String {
    Path::new(path)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(path)
        .to_string()
}

pub fn file_dir(path: &str) -> String {
    Path::new(path)
        .parent()
        .and_then(|p| p.to_str())
        .unwrap_or("")
        .to_string()
}

pub fn file_stem(path: &str) -> String {
    Path::new(path)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_string()
}

pub fn is_video_path(path: &str) -> bool {
    VIDEO_EXTS.contains(&file_ext(path).as_str())
}

pub fn is_image_path(path: &str) -> bool {
    IMAGE_EXTS.contains(&file_ext(path).as_str())
}

pub fn is_turnable(path: &str) -> bool {
    TURN_EXTS.contains(&file_ext(path).as_str())
}

pub fn is_shot_name(name: &str) -> bool {
    let b = name.as_bytes();
    b.len() >= 30
        && b[4] == b'_'
        && b[7] == b'_'
        && b[10] == b'_'
        && b[13] == b'_'
        && b[16] == b'_'
        && b[19] == b'_'
        && b[20..].starts_with(b"screenshot") // untranslated
}

pub fn human_size(bytes: u64) -> String {
    // untranslated: units
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut v = bytes as f64;
    let mut u = 0usize;
    while v >= 1024.0 && u + 1 < UNITS.len() {
        v /= 1024.0;
        u += 1;
    }
    if u == 0 {
        format!("{bytes} {}", UNITS[0])
    } else if v >= 10.0 {
        format!("{:.0} {}", v, UNITS[u])
    } else {
        format!("{:.1} {}", v, UNITS[u])
    }
}

pub fn format_clock(ms: i64) -> String {
    nakar_kit::blood::music_clock(ms.max(0))
}

pub fn pretty_path(dir: &str) -> String {
    let home = std::env::var("HOME").unwrap_or_default();
    if !home.is_empty() && dir == home {
        return "~".into(); // untranslated
    }
    if !home.is_empty()
        && let Some(rest) = dir.strip_prefix(&home)
        && rest.starts_with('/')
    {
        return format!("~{rest}");
    }
    dir.to_string()
}

pub fn cap_first(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(ch) => ch.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

pub fn month_names() -> [String; 12] {
    [
        said("January", "lowercase"), said("February", "lowercase"), said("March", "lowercase"),
        said("April", "lowercase"), said("May", "lowercase"), said("June", "lowercase"),
        said("July", "lowercase"), said("August", "lowercase"), said("September", "lowercase"),
        said("October", "lowercase"), said("November", "lowercase"), said("December", "lowercase"),
    ]
}

fn day_of_week_name(weekday: chrono::Weekday) -> String {
    nakar_kit::place::weekday(weekday.num_days_from_sunday() as i64, true)
}

pub fn local_dt(ms: i64) -> Option<chrono::DateTime<Local>> {
    Local.timestamp_millis_opt(ms).single()
}

pub fn month_name(ms: i64) -> String {
    let Some(d) = local_dt(ms) else { return String::new() };
    let months = month_names();
    let m = &months[(d.month0() as usize).min(11)];
    cap_first(&format!("{m} {}", d.year()))
}

pub fn day_name(ms: i64) -> String {
    let Some(d) = local_dt(ms) else { return say("No date") };
    let now = Local::now();
    let diff = (now.date_naive() - d.date_naive()).num_days();
    if diff == 0 {
        return say("Today");
    }
    if diff == 1 {
        return say("Yesterday");
    }
    let months = month_names();
    let m = &months[(d.month0() as usize).min(11)];
    let wd = day_of_week_name(d.weekday());
    if d.year() == now.year() {
        cap_first(&format!("{wd}, {} {m}", d.day()))
    } else {
        cap_first(&format!("{wd}, {} {m} {}", d.day(), d.year()))
    }
}

pub fn time_hm(ms: i64) -> String {
    let Some(d) = local_dt(ms) else { return String::new() };
    format!("{:02}:{:02}", d.hour(), d.minute())
}

pub fn date_time_short(ms: i64) -> String {
    let Some(d) = local_dt(ms) else { return String::new() };
    format!("{:02}/{:02}/{} · {:02}:{:02}", d.day(), d.month(), d.year(), d.hour(), d.minute())
}

pub fn plural_items(n: usize) -> String {
    let word = if n == 1 { say("item") } else { say("items") };
    format!("{n} {word}")
}

pub fn plural_selected(n: usize) -> String {
    let word = if n == 1 {
        said("selected", "feminine")
    } else {
        said("selected", "feminine plural")
    };
    format!("{n} {word}")
}

pub fn folder_title(dir: &str) -> String {
    let home = std::env::var("HOME").unwrap_or_default();
    let name = file_name(dir);
    match name.as_str() {
        "Pictures" => say("Pictures"),
        "Videos" => say("Videos"),
        "Downloads" => say("Downloads"),
        "Documents" => say("Documents"),
        "Desktop" => say("Desktop"),
        "Screenshots" => say("Screenshots"),
        "Wallpapers" => say("Wallpapers"),
        _ if !home.is_empty() && dir == home => say("Home folder"),
        _ => cap_first(&name.replace(['_', '-'], " ")),
    }
}

pub fn build_sections(items: &[PhotoItem], by_kind: u8) -> Vec<SectionMeta> {
    if by_kind == 255 || items.is_empty() {
        return vec![SectionMeta { title: String::new(), start: 0, count: items.len() }];
    }
    let mut out: Vec<SectionMeta> = Vec::new();
    let mut last_key: i64 = i64::MIN;
    for (i, it) in items.iter().enumerate() {
        let Some(d) = local_dt(it.taken) else { continue };
        let key = match by_kind {
            0 => d.year() as i64,
            1 => (d.year() as i64) * 12 + d.month0() as i64,
            _ => (d.year() as i64) * 400 + d.ordinal() as i64,
        };
        if key != last_key || out.is_empty() {
            last_key = key;
            let title = match by_kind {
                0 => d.year().to_string(),
                1 => month_name(it.taken),
                _ => day_name(it.taken),
            };
            out.push(SectionMeta { title, start: i, count: 1 });
        } else if let Some(last) = out.last_mut() {
            last.count += 1;
        }
    }
    if out.is_empty() {
        out.push(SectionMeta { title: String::new(), start: 0, count: items.len() });
    }
    out
}

pub fn build_folders(items: &[PhotoItem]) -> Vec<AlbumView> {
    let mut map: HashMap<String, Vec<PhotoItem>> = HashMap::new();
    let mut order: Vec<String> = Vec::new();
    for it in items {
        if !map.contains_key(&it.dir) {
            order.push(it.dir.clone());
        }
        map.entry(it.dir.clone()).or_default().push(it.clone());
    }
    let mut out: Vec<AlbumView> = order
        .into_iter()
        .filter_map(|dir| {
            let list = map.remove(&dir)?;
            Some(AlbumView {
                id: format!("dir:{dir}"),
                name: folder_title(&dir),
                own: false,
                items: list,
            })
        })
        .collect();
    out.sort_by(|a, b| {
        let ta = a.items.first().map_or(0, |i| i.taken);
        let tb = b.items.first().map_or(0, |i| i.taken);
        tb.cmp(&ta)
    });
    out
}

pub fn build_memories(photos: &[PhotoItem]) -> Vec<MemoryView> {
    let now = Local::now();
    let now_date = now.date_naive();
    let mut by_year: HashMap<i32, Vec<PhotoItem>> = HashMap::new();
    let mut by_day: HashMap<(i32, u32), Vec<PhotoItem>> = HashMap::new();

    for it in photos {
        if it.video || it.shot { continue; }
        let Some(d) = local_dt(it.taken) else { continue };
        let years_ago = now.year() - d.year();
        if years_ago >= 1
            && let Some(same_year) = chrono::NaiveDate::from_ymd_opt(now.year(), d.month(), d.day())
            && (same_year - now_date).num_days().abs() <= 3
        {
            by_year.entry(years_ago).or_default().push(it.clone());
        }
        by_day.entry((d.year(), d.ordinal())).or_default().push(it.clone());
    }

    let mut out = Vec::new();
    let mut years: Vec<i32> = by_year.keys().copied().collect();
    years.sort_unstable();
    for y in years {
        if let Some(list) = by_year.remove(&y)
            && !list.is_empty()
        {
            let title = if y == 1 {
                say("1 year ago")
            } else {
                fill("%1 years ago", &[&y.to_string()])
            };
            let text = month_name(list[0].taken);
            out.push(MemoryView { title, text, items: list });
        }
    }

    let mut occasions: Vec<Vec<PhotoItem>> = by_day
        .into_values()
        .filter(|l| {
            l.len() >= 12
                && local_dt(l[0].taken)
                    .is_some_and(|d| (now_date - d.date_naive()).num_days() > 6)
        })
        .collect();
    occasions.sort_by(|a, b| b[0].taken.cmp(&a[0].taken));
    for l in occasions.into_iter().take(5) {
        let year = local_dt(l[0].taken).map_or(now.year(), |d| d.year());
        let word = if l.len() == 1 { say("photo") } else { say("photos") };
        out.push(MemoryView {
            title: day_name(l[0].taken),
            text: format!("{} {word} · {year}", l.len()),
            items: l,
        });
    }
    out.truncate(8);
    out
}

pub fn build_search_haystack(items: &[PhotoItem]) -> String {
    let months = month_names();
    let mut out = String::new();
    for it in items {
        let (month, year, wd) = local_dt(it.taken)
            .map(|d| (months[(d.month0() as usize).min(11)].as_str(), d.year(), day_of_week_name(d.weekday())))
            .unwrap_or(("", 0, String::new()));
        // untranslated: searchable media kind tags
        let kind = if it.video { "video" } else { "photo" };
        let shot = if it.shot { "captura pantalla screenshot" } else { "" };
        let line = format!(
            "{} {} {} {} {} {} {} {} {}\n",
            it.name,
            pretty_path(&it.dir),
            folder_title(&it.dir),
            it.camera,
            month,
            year,
            wd,
            kind,
            shot
        );
        out.push_str(&line);
    }
    out
}

pub fn scan_sidecar_subs(video_path: &str) -> Vec<SidecarSub> {
    let dir = file_dir(video_path);
    let base = file_stem(video_path);
    if dir.is_empty() || base.is_empty() {
        return Vec::new();
    }
    let Ok(rd) = fs::read_dir(&dir) else { return Vec::new() };
    let mut out = Vec::new();
    for entry in rd.flatten() {
        let path = entry.path();
        if !path.is_file() { continue; }
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
        if ext != "srt" && ext != "vtt" { continue; }
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if !name.starts_with(&base) { continue; }
        let rest = name[base.len()..].trim_start_matches(['.', '-', '_']);
        let lang = rest
            .strip_suffix(&format!(".{ext}"))
            .or_else(|| rest.strip_suffix(".SRT"))
            .or_else(|| rest.strip_suffix(".VTT"))
            .or_else(|| rest.strip_suffix(&ext))
            .unwrap_or("")
            .trim_end_matches('.')
            .to_string();
        let label = if lang.is_empty() {
            say("Next to the video")
        } else {
            lang_label(&lang)
        };
        out.push(SidecarSub {
            path: path.to_string_lossy().into_owned(),
            label,
            lang_hint: lang.to_ascii_lowercase(),
        });
    }
    out.sort_by(|a, b| a.label.cmp(&b.label));
    out
}

fn lang_label(code: &str) -> String {
    // untranslated: from here
    match code.to_ascii_lowercase().split(['-', '_']).next().unwrap_or("") {
        "es" => "Español".into(),
        "en" => "English".into(),
        "fr" => "Français".into(),
        "de" => "Deutsch".into(),
        "it" => "Italiano".into(),
        "pt" => "Português".into(),
        "ja" => "日本語".into(),
        "ko" => "한국어".into(),
        "zh" => "中文".into(),
        "nl" => "Nederlands".into(),
        "pl" => "Polski".into(),
        "ru" => "Русский".into(),
        "uk" => "Українська".into(),
        "tr" => "Türkçe".into(),
        "id" => "Bahasa Indonesia".into(),
        _ => code.to_string(),
    }
    // untranslated: to here
}

pub fn load_subtitle_file(path: &str) -> Vec<SubCue> {
    let Ok(bytes) = fs::read(path) else { return Vec::new() };
    let text = match std::str::from_utf8(&bytes) {
        Ok(s) => s.to_string(),
        // Latin-1 fallback for older .srt files
        Err(_) => bytes.iter().map(|&b| b as char).collect(),
    };
    parse_subtitles(&text)
}

pub fn parse_subtitles(raw: &str) -> Vec<SubCue> {
    let clean = raw.replace('\r', "");
    let clean = clean.strip_prefix('\u{feff}').unwrap_or(&clean);
    let mut cues = Vec::new();
    for block in clean.split("\n\n") {
        let mut lines = block.lines();
        let mut arrow_line = None;
        for line in &mut lines {
            if line.contains("-->") {
                arrow_line = Some(line);
                break;
            }
        }
        let Some(arrow) = arrow_line else { continue };
        let Some((lhs, rhs)) = arrow.split_once("-->") else { continue };
        let from_s = lhs.split_whitespace().last().unwrap_or("");
        let to_s = rhs.split_whitespace().next().unwrap_or("");
        let (Some(from_ms), Some(to_ms)) = (parse_cue_ts(from_s), parse_cue_ts(to_s)) else {
            continue;
        };
        let body: String = lines.collect::<Vec<_>>().join("\n");
        let stripped = strip_tags(&body);
        if !stripped.is_empty() {
            cues.push(SubCue { from_ms, to_ms, text: stripped });
        }
    }
    cues.sort_by_key(|c| c.from_ms);
    cues
}

fn parse_cue_ts(s: &str) -> Option<i64> {
    let norm = s.trim().replace(',', ".");
    let parts: Vec<&str> = norm.split(':').collect();
    let (h, m, sec): (f64, f64, f64) = match parts.as_slice() {
        [mm, ss] => (0.0, mm.parse().ok()?, ss.parse().ok()?),
        [hh, mm, ss] => (hh.parse().ok()?, mm.parse().ok()?, ss.parse().ok()?),
        _ => return None,
    };
    Some(((h * 3600.0 + m * 60.0 + sec) * 1000.0).round() as i64)
}

pub fn strip_tags(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut in_angle = false;
    let mut in_brace = false;
    for ch in raw.chars() {
        match ch {
            '<' if !in_brace => in_angle = true,
            '>' if in_angle => in_angle = false,
            '{' if !in_angle => in_brace = true,
            '}' if in_brace => in_brace = false,
            _ if !in_angle && !in_brace => out.push(ch),
            _ => {}
        }
    }
    out.trim().to_string()
}

pub fn is_dark_order(path: &str, items: &[PhotoItem], order_pref: &str) -> String {
    if !order_pref.is_empty() {
        return order_pref.to_string();
    }
    let dir = file_dir(path);
    if dir.ends_with("/Screenshots") || items.first().is_some_and(|i| is_shot_name(&i.name)) {
        "new".into() // untranslated
    } else {
        "name".into() // untranslated
    }
}

pub fn order_label(order: &str) -> String {
    match order {
        "new" => say("NEWEST FIRST"),
        "old" => say("OLDEST FIRST"),
        _ => say("by name"),
    }
}

pub fn sort_folder_items(items: &mut [PhotoItem], order: &str) {
    match order {
        "new" => items.sort_by(|a, b| b.mtime.cmp(&a.mtime).then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))),
        "old" => items.sort_by(|a, b| a.mtime.cmp(&b.mtime).then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))),
        _ => items.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_srt_and_latin1_markup() {
        let cues = parse_subtitles("1\n00:00:00,000 --> 00:01:00,000\n<i>Buenos días, marea</i>\n\n2\n00:01:00,500 --> 00:02:00,000\n{\\an8}La niña\nvolvió\n");
        assert_eq!(cues.len(), 2);
        assert_eq!(cues[0].text, "Buenos días, marea");
        assert_eq!(cues[1].from_ms, 60_500);
        assert_eq!(cues[1].text, "La niña\nvolvió");
    }

    #[test]
    fn edit_params_clean_json_and_filters() {
        let mut p = EditParams::default();
        assert!(!p.is_dirty());
        p.apply_filter(&FILTERS[1]);
        assert!(p.is_dirty());
        assert!(p.matches_filter(&FILTERS[1]));
        let j = p.clean_json();
        assert_eq!(j["warm"], -0.25);
        assert!(j.get("crop").is_none());
    }

    #[test]
    fn albums_and_movie_resume_prefs() {
        let mut prefs = Prefs::default();
        prefs.albums.push(UserAlbum { name: "viaje".into(), items: vec![] });
        assert_eq!(prefs.unique_album_name("viaje"), "viaje 2");
        prefs.remember_movie("/v/a.mkv", 600_000, 90_000);
        assert_eq!(prefs.seen.get("/v/a.mkv"), Some(&90_000));
        prefs.remember_movie("/v/a.mkv", 600_000, 580_000);
        assert!(!prefs.seen.contains_key("/v/a.mkv"));
    }
}
