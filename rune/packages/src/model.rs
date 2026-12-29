//! Data models, preferences, synthesized archive directory tree, category makeup breakdown,
//! details card builder, and formatting helpers for Rune Packages.
use chrono::{Datelike, Local, TimeZone, Timelike};
use nakar_kit::{
    blood,
    words::{fill, say},
};
use rune::Color;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::{BTreeMap, HashMap},
    env, fs,
    path::PathBuf,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Prefs {
    #[serde(default = "default_sort")]
    pub sort: String,
    #[serde(default = "default_cards")]
    pub view: String,
    #[serde(default = "default_one")]
    pub zoom: f64,
    #[serde(default = "default_true")]
    pub details: bool,
    #[serde(default = "default_true")]
    pub smart: bool,
    #[serde(default = "default_ask")]
    pub rule: String,
    #[serde(default, rename = "openAfter")]
    pub open_after: bool,
    #[serde(default, rename = "trashAfter")]
    pub trash_after: bool,
    #[serde(default)]
    pub dests: Vec<String>,
    #[serde(default = "default_zip")]
    pub format: String,
    #[serde(default = "default_level")]
    pub level: i32,
    #[serde(default = "default_true", rename = "encryptNames")]
    pub encrypt_names: bool,
    #[serde(default = "default_true")]
    pub junk: bool,
    #[serde(default)]
    pub verify: bool,
}

fn default_sort() -> String { "name".into() } // untranslated
fn default_cards() -> String { "cards".into() } // untranslated
fn default_one() -> f64 { 1.0 }
fn default_true() -> bool { true }
fn default_ask() -> String { "ask".into() } // untranslated
fn default_zip() -> String { "zip".into() } // untranslated
fn default_level() -> i32 { 3 }

impl Default for Prefs {
    fn default() -> Self {
        Self {
            sort: default_sort(),
            view: default_cards(),
            zoom: 1.0,
            details: true,
            smart: true,
            rule: default_ask(),
            open_after: false,
            trash_after: false,
            dests: Vec::new(),
            format: default_zip(),
            level: 3,
            encrypt_names: true,
            junk: true,
            verify: false,
        }
    }
}

impl Prefs {
    pub fn file_path() -> PathBuf {
        xdg_state_home().join("nakar/packages.json")
    }

    pub fn load() -> Self {
        fs::read_to_string(Self::file_path())
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) {
        let p = Self::file_path();
        if let Some(par) = p.parent() {
            let _ = fs::create_dir_all(par);
        }
        if let Ok(s) = serde_json::to_string_pretty(self) {
            let _ = nakar_kit::state::write(&p, &s);
        }
    }

    pub fn remember_dest(&mut self, p: String) {
        self.dests.retain(|x| x != &p);
        self.dests.insert(0, p);
        self.dests.truncate(3);
        self.save();
    }
}

pub fn home_dir() -> String {
    env::var("HOME").unwrap_or_else(|_| "/".into()) // untranslated
}

pub fn xdg_state_home() -> PathBuf {
    env::var_os("XDG_STATE_HOME")
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(home_dir()).join(".local/state"))
}

pub fn xdg_cache_home() -> PathBuf {
    env::var_os("XDG_CACHE_HOME")
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(home_dir()).join(".cache"))
}

pub fn xdg_dir(key: &str, fallback: &str) -> String {
    if let Ok(v) = env::var(key) && !v.is_empty() {
        return v;
    }
    format!("{}/{fallback}", home_dir())
}

pub fn base_name(path: &str) -> String {
    let p = path.trim_end_matches('/');
    if p.is_empty() {
        return "/".into(); // untranslated
    }
    p.rsplit('/').next().unwrap_or(p).to_string()
}

pub fn parent_dir(path: &str) -> String {
    let p = path.trim_end_matches('/');
    match p.rfind('/') {
        Some(0) => "/".into(), // untranslated
        Some(i) => p[..i].to_string(),
        None => "/".into(), // untranslated
    }
}

pub fn file_ext(name: &str) -> String {
    let b = base_name(name);
    match b.rfind('.') {
        Some(i) if i > 0 && i + 1 < b.len() => b[i + 1..].to_ascii_lowercase(),
        _ => String::new(),
    }
}

pub fn pretty_path(path: &str, home: &str) -> String {
    if path == home {
        "~".into() // untranslated
    } else if let Some(rest) = path.strip_prefix(&format!("{home}/")) {
        format!("~/{rest}")
    } else {
        path.to_string()
    }
}

pub fn place_label(path: &str, home: &str, dl: &str, desk: &str, docs: &str) -> String {
    if path == home {
        say("Home folder")
    } else if path == dl {
        say("Downloads")
    } else if path == desk {
        say("Desktop")
    } else if path == docs {
        say("Documents")
    } else {
        base_name(path)
    }
}

pub fn human_size(bytes: u64) -> String {
    if bytes < 1024 {
        return format!("{bytes} B"); // untranslated
    }
    let mut v = bytes as f64 / 1024.0;
    for unit in ["KB", "MB", "GB", "TB"] { // untranslated
        if v < 1024.0 || unit == "TB" {
            return if v >= 100.0 {
                format!("{v:.0} {unit}")
            } else {
                format!("{v:.1} {unit}")
            };
        }
        v /= 1024.0;
    }
    format!("{bytes} B") // untranslated
}

pub fn plural(n: usize, one: String, many: String) -> String {
    if n == 1 { format!("{n} {one}") } else { format!("{n} {many}") }
}

pub fn format_date(ms: i64) -> String {
    if ms <= 0 {
        return String::new();
    }
    let Some(dt) = Local.timestamp_millis_opt(ms).single() else {
        return String::new();
    };
    let now = Local::now();
    if dt.year() == now.year() {
        format!("{:02}/{:02} {:02}:{:02}", dt.day(), dt.month(), dt.hour(), dt.minute())
    } else {
        format!("{:02}/{:02}/{}", dt.day(), dt.month(), dt.year())
    }
}

pub fn format_left_secs(secs: u64) -> String {
    if secs < 60 {
        fill("%1 s", &[&secs.to_string()]) // untranslated
    } else if secs < 3600 {
        let m = secs / 60;
        let s = secs % 60;
        if s == 0 {
            format!("{m} min") // untranslated
        } else {
            format!("{m} min {s} s") // untranslated
        }
    } else {
        let h = secs / 3600;
        let m = (secs % 3600) / 60;
        format!("{h} h {m} min") // untranslated
    }
}

pub fn kind_id_to_cat(k: i32) -> &'static str {
    // untranslated: from here
    match k {
        1 => "image",
        2 => "video",
        3 => "audio",
        4 => "doc",
        5 => "code",
        6 => "archive",
        7 => "app",
        _ => "other",
    }
    // untranslated: to here
}

pub fn kind_icon(cat: &str, is_dir: bool) -> &'static str {
    // untranslated: from here
    if is_dir {
        return "folder";
    }
    match cat {
        "image" => "image",
        "video" => "video",
        "audio" => "music",
        "doc" => "docs",
        "code" => "code",
        "archive" => "archive",
        "app" => "app",
        _ => "file",
    }
    // untranslated: to here
}

pub fn kind_title(cat: &str) -> String {
    match cat {
        "image" => say("Images"),
        "video" => say("Videos"),
        "audio" => say("Music"),
        "doc" => say("Documents"),
        "code" => say("Code"),
        "archive" => say("Archives"),
        "app" => say("Apps"),
        _ => say("Other"),
    }
}

pub fn kind_one(cat: &str) -> String {
    match cat {
        "image" => say("Image"),
        "video" => say("Video"),
        "audio" => say("Music"),
        "doc" => say("Document"),
        "code" => say("Code"),
        "archive" => say("Archive"),
        "app" => say("Application"),
        _ => say("File"),
    }
}

pub fn kind_tint(cat: &str, is_dir: bool, dark: bool) -> Color {
    // Rich, high-contrast tints matching NakarOS theme palette
    if is_dir {
        return if dark { Color::srgb_u8(245, 179, 108) } else { Color::srgb_u8(214, 126, 42) };
    }
    match cat {
        "image" => if dark { Color::srgb_u8(120, 210, 165) } else { Color::srgb_u8(34, 148, 100) },
        "video" => if dark { Color::srgb_u8(178, 142, 245) } else { Color::srgb_u8(118, 72, 206) },
        "audio" => if dark { Color::srgb_u8(242, 132, 174) } else { Color::srgb_u8(198, 62, 118) },
        "doc" => if dark { Color::srgb_u8(116, 176, 248) } else { Color::srgb_u8(46, 112, 204) },
        "code" => if dark { Color::srgb_u8(102, 208, 214) } else { Color::srgb_u8(24, 138, 146) },
        "archive" => if dark { Color::srgb_u8(242, 138, 112) } else { Color::srgb_u8(210, 82, 54) },
        "app" => if dark { Color::srgb_u8(232, 190, 96) } else { Color::srgb_u8(178, 126, 26) },
        _ => if dark { Color::srgb_u8(158, 166, 176) } else { Color::srgb_u8(108, 116, 126) },
    }
}

pub fn jar_palette(hue: usize, dark: bool) -> (Color, Color) {
    match hue % 6 {
        0 => if dark { (Color::srgb_u8(52, 126, 142), Color::srgb_u8(224, 108, 86)) } else { (Color::srgb_u8(86, 176, 192), Color::srgb_u8(232, 114, 88)) },
        1 => if dark { (Color::srgb_u8(104, 88, 166), Color::srgb_u8(216, 120, 148)) } else { (Color::srgb_u8(136, 118, 208), Color::srgb_u8(232, 126, 158)) },
        2 => if dark { (Color::srgb_u8(58, 138, 108), Color::srgb_u8(116, 186, 142)) } else { (Color::srgb_u8(64, 168, 128), Color::srgb_u8(132, 206, 152)) },
        3 => if dark { (Color::srgb_u8(186, 114, 68), Color::srgb_u8(228, 168, 92)) } else { (Color::srgb_u8(224, 134, 78), Color::srgb_u8(242, 186, 104)) },
        4 => if dark { (Color::srgb_u8(64, 108, 178), Color::srgb_u8(108, 176, 224)) } else { (Color::srgb_u8(84, 136, 214), Color::srgb_u8(122, 194, 240)) },
        _ => if dark { (Color::srgb_u8(172, 82, 112), Color::srgb_u8(224, 132, 104)) } else { (Color::srgb_u8(208, 98, 132), Color::srgb_u8(238, 148, 116)) },
    }
}

#[derive(Debug, Clone)]
pub struct PackEntry {
    pub name: String,
    pub path: String, // inside archive starts with "/", on disk is absolute
    pub is_dir: bool,
    pub size: u64,
    pub packed: u64,
    pub mtime: i64,
    pub suffix: String,
    pub cat: &'static str,
    pub locked: bool,
    pub link: String,
    pub holds: usize,
    pub bytes: u64,
    pub meta: String,
}

impl PackEntry {
    pub fn make(name: String, path: String, is_dir: bool, size: u64, mtime: i64) -> Self {
        let suffix = if is_dir { String::new() } else { file_ext(&name) };
        let cat = if is_dir {
            "folder" // untranslated
        } else if blood::pkgs_is_archive_name(&name) {
            "archive" // untranslated
        } else {
            kind_id_to_cat(blood::files_kind_of(&suffix))
        };
        Self {
            name,
            path,
            is_dir,
            size,
            packed: 0,
            mtime,
            suffix,
            cat,
            locked: false,
            link: String::new(),
            holds: 0,
            bytes: 0,
            meta: String::new(),
        }
    }

    pub fn effective_size(&self) -> u64 {
        if self.is_dir { self.bytes } else { self.size }
    }
}

#[derive(Debug, Clone, Default)]
pub struct PackInfo {
    pub format: String,
    pub stem: String,
    pub files: usize,
    pub folders: usize,
    pub size: u64,
    pub packed: u64,
    pub encrypted: bool,
    pub headers_encrypted: bool,
    pub can_edit: bool,
    pub solid: bool,
    pub comment: String,
    pub parts: Vec<String>,
    pub tops: Vec<String>,
}

impl PackInfo {
    pub fn from_json(v: &Value, file: &str) -> Self {
        let format = v.get("format").and_then(Value::as_str).unwrap_or("").to_string();
        let stem = v
            .get("stem")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .map(ToString::to_string)
            .unwrap_or_else(|| blood::pkgs_archive_stem(&base_name(file)).to_string());
        Self {
            format,
            stem,
            files: v.get("files").and_then(Value::as_u64).unwrap_or(0) as usize,
            folders: v.get("folders").and_then(Value::as_u64).unwrap_or(0) as usize,
            size: v.get("size").and_then(Value::as_u64).unwrap_or(0),
            packed: v.get("packed").and_then(Value::as_u64).unwrap_or(0),
            encrypted: v.get("encrypted").and_then(Value::as_bool).unwrap_or(false),
            headers_encrypted: v.get("headersEncrypted").and_then(Value::as_bool).unwrap_or(false),
            can_edit: v.get("canEdit").and_then(Value::as_bool).unwrap_or(false),
            solid: v.get("solid").and_then(Value::as_bool).unwrap_or(false),
            comment: v.get("comment").and_then(Value::as_str).unwrap_or("").to_string(),
            parts: v
                .get("parts")
                .and_then(Value::as_array)
                .map(|a| a.iter().filter_map(|x| x.as_str().map(ToString::to_string)).collect())
                .unwrap_or_default(),
            tops: v
                .get("tops")
                .and_then(Value::as_array)
                .map(|a| a.iter().filter_map(|x| x.as_str().map(ToString::to_string)).collect())
                .unwrap_or_default(),
        }
    }

    pub fn ratio(&self) -> f32 {
        blood::pkgs_ratio(self.size, self.packed)
    }

    pub fn savings_pct(&self) -> i32 {
        blood::pkgs_savings_pct(self.size, self.packed)
    }
}

/// Synthesizes full archive directory tree (`nodes` and `kids` with recursive folder totals),
/// matching `Bundle.qml::build`.
pub fn build_archive_tree(raw_rows: &[Value]) -> (HashMap<String, PackEntry>, HashMap<String, Vec<String>>) {
    let mut nodes: HashMap<String, PackEntry> = HashMap::new();
    let mut kids: HashMap<String, Vec<String>> = HashMap::new();
    kids.insert("/".into(), Vec::new());

    fn ensure_folder(
        p: &str,
        nodes: &mut HashMap<String, PackEntry>,
        kids: &mut HashMap<String, Vec<String>>,
    ) {
        if p == "/" || nodes.contains_key(p) {
            return;
        }
        let e = PackEntry::make(base_name(p), p.to_string(), true, 0, 0);
        nodes.insert(p.to_string(), e);
        kids.entry(p.to_string()).or_default();
        let up = parent_dir(p);
        ensure_folder(&up, nodes, kids);
    }

    for r in raw_rows {
        let rpath = r.get("path").and_then(Value::as_str).unwrap_or("").trim_start_matches('/');
        if rpath.is_empty() {
            continue;
        }
        let full = format!("/{rpath}");
        let name = r
            .get("name")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .map(ToString::to_string)
            .unwrap_or_else(|| base_name(&full));
        let is_dir = r.get("dir").and_then(Value::as_bool).unwrap_or(false);
        let size = r.get("size").and_then(Value::as_u64).unwrap_or(0);
        let mtime = r.get("mtime").and_then(Value::as_i64).unwrap_or(0);
        let mut e = PackEntry::make(name, full.clone(), is_dir, size, mtime);
        e.locked = r.get("encrypted").and_then(Value::as_bool).unwrap_or(false);
        e.packed = r.get("packed").and_then(Value::as_u64).unwrap_or(0);
        e.link = r.get("link").and_then(Value::as_str).unwrap_or("").to_string();
        if is_dir {
            kids.entry(full.clone()).or_default();
        }
        nodes.insert(full.clone(), e);
        let up = parent_dir(&full);
        ensure_folder(&up, &mut nodes, &mut kids);
    }

    let keys: Vec<String> = nodes.keys().cloned().collect();
    for p in &keys {
        let up = parent_dir(p);
        kids.entry(up).or_default().push(p.clone());
    }

    // Propagate file counts & sizes upward to ancestor folders
    let file_stats: Vec<(String, u64)> = nodes
        .values()
        .filter(|e| !e.is_dir)
        .map(|e| (e.path.clone(), e.size))
        .collect();
    for (fp, sz) in file_stats {
        let mut up = parent_dir(&fp);
        while up != "/" {
            if let Some(dir_entry) = nodes.get_mut(&up) {
                dir_entry.holds += 1;
                dir_entry.bytes = dir_entry.bytes.saturating_add(sz);
            }
            up = parent_dir(&up);
        }
    }

    for e in nodes.values_mut() {
        if e.is_dir {
            let mut parts = vec![plural(e.holds, say("file"), say("files"))];
            if e.bytes > 0 {
                parts.push(human_size(e.bytes));
            }
            e.meta = parts.join("  ·  ");
        }
    }

    (nodes, kids)
}

#[derive(Debug, Clone)]
pub struct MakeupSlice {
    pub cat: &'static str,
    pub bytes: u64,
    pub part: f32,
}

/// Proportional breakdown by category (top 4–5 categories, remainder merged into `other`),
/// matching `Detail.js::makeup`.
pub fn build_makeup(entries: &[PackEntry]) -> Vec<MakeupSlice> {
    let mut map: HashMap<&'static str, u64> = HashMap::new();
    let mut total: u64 = 0;
    for e in entries {
        let b = e.effective_size();
        if b > 0 {
            let c = if e.is_dir { "other" } else { e.cat }; // untranslated
            *map.entry(c).or_insert(0) += b;
            total = total.saturating_add(b);
        }
    }
    if total == 0 {
        return Vec::new();
    }
    let mut list: Vec<MakeupSlice> = map
        .into_iter()
        .map(|(cat, bytes)| MakeupSlice {
            cat,
            bytes,
            part: (bytes as f64 / total as f64) as f32,
        })
        .collect();
    list.sort_by(|a, b| b.bytes.cmp(&a.bytes).then_with(|| a.cat.cmp(b.cat)));
    if list.len() > 5 {
        let rest: Vec<MakeupSlice> = list.split_off(4);
        let rb: u64 = rest.iter().map(|s| s.bytes).sum();
        if let Some(o) = list.iter_mut().find(|s| s.cat == "other") {
            o.bytes += rb;
            o.part = (o.bytes as f64 / total as f64) as f32;
        } else {
            list.push(MakeupSlice {
                cat: "other", // untranslated
                bytes: rb,
                part: (rb as f64 / total as f64) as f32,
            });
        }
    }
    list
}

#[derive(Debug, Clone)]
pub struct DetailCard {
    pub heading: String,
    pub title: String,
    pub sub: String,
    pub icon: &'static str,
    pub tint: Color,
    pub thumb_path: Option<String>,
    pub rows: Vec<(String, String)>,
    pub first: Option<(String, &'static str)>,
    pub second: Option<(String, &'static str)>,
}

pub fn build_detail_card(
    file: &str,
    dir: &str,
    query: &str,
    info: Option<&PackInfo>,
    nodes: &HashMap<String, PackEntry>,
    selected: &[PackEntry],
    inside_thumbs: &HashMap<String, String>,
    dark: bool,
) -> DetailCard {
    if selected.len() == 1 {
        let e = &selected[0];
        let mut rows = Vec::new();
        if e.is_dir {
            rows.push((say("CONTAINS"), plural(e.holds, say("file"), say("files"))));
        }
        rows.push((say("SIZE"), human_size(e.effective_size())));
        if !e.is_dir && e.packed > 0 {
            rows.push((say("COMPRESSED"), human_size(e.packed)));
        }
        if e.mtime > 0 {
            rows.push((say("MODIFIED"), format_date(e.mtime)));
        }
        if !query.trim().is_empty() {
            let par = parent_dir(&e.path);
            let loc = if par == "/" { say("Archive root") } else { par.trim_start_matches('/').to_string() };
            rows.push((say("LOCATION"), loc));
        }
        if !e.link.is_empty() {
            rows.push((say("LINK TO"), e.link.clone()));
        }
        if e.locked {
            rows.push((say("PASSWORD"), say("Yes")));
        }
        let sub = if e.is_dir {
            say("Folder")
        } else if !e.suffix.is_empty() {
            format!("{} · {}", kind_one(e.cat), e.suffix.to_ascii_uppercase())
        } else {
            kind_one(e.cat)
        };
        return DetailCard {
            heading: if e.is_dir { say("FOLDER") } else { kind_one(e.cat) },
            title: e.name.clone(),
            sub,
            icon: kind_icon(e.cat, e.is_dir),
            tint: kind_tint(e.cat, e.is_dir, dark),
            thumb_path: inside_thumbs.get(&e.path).cloned(),
            rows,
            first: Some((say("EXTRACT"), "extract")), // untranslated
            second: Some((if e.is_dir { say("ENTER") } else { say("OPEN") }, "open")), // untranslated
        };
    }

    if selected.len() > 1 {
        let dirs = selected.iter().filter(|e| e.is_dir).count();
        let bytes: u64 = selected.iter().map(PackEntry::effective_size).sum();
        return DetailCard {
            heading: say("SELECTION"),
            title: plural(selected.len(), say("item"), say("items")),
            sub: String::new(),
            icon: "copy", // untranslated
            tint: kind_tint("other", false, dark),
            thumb_path: None,
            rows: vec![
                (say("FILES"), (selected.len() - dirs).to_string()),
                (say("FOLDERS"), dirs.to_string()),
                (say("SIZE"), human_size(bytes)),
            ],
            first: Some((say("EXTRACT"), "extract")), // untranslated
            second: Some((say("COPY"), "copy")), // untranslated
        };
    }

    if dir != "/"
        && let Some(d) = nodes.get(dir)
    {
        return DetailCard {
            heading: say("FOLDER"),
            title: d.name.clone(),
            sub: fill("Inside \"%1\"", &[&base_name(file)]),
            icon: "folder", // untranslated
            tint: kind_tint("folder", true, dark),
            thumb_path: None,
            rows: vec![
                (say("CONTAINS"), plural(d.holds, say("file"), say("files"))),
                (say("SIZE"), human_size(d.bytes)),
            ],
            first: None,
            second: None,
        };
    }

    let mut rows = Vec::new();
    let sub = if let Some(i) = info {
        let pct = i.savings_pct();
        let saved_str = if pct > 0 {
            fill("%1% smaller", &[&pct.to_string()])
        } else {
            say("Same size")
        };
        rows.push((say("FORMAT"), i.format.to_ascii_uppercase()));
        rows.push((say("INSIDE"), human_size(i.size)));
        rows.push((say("COMPRESSED"), human_size(i.packed)));
        rows.push((say("SAVES"), saved_str));
        if i.parts.len() > 1 {
            rows.push((say("PARTS"), i.parts.len().to_string()));
        }
        if i.encrypted {
            rows.push((
                say("PASSWORD"),
                if i.headers_encrypted { say("Yes, including names") } else { say("Yes") },
            ));
        }
        if !i.comment.trim().is_empty() {
            rows.push((say("COMMENT"), i.comment.trim().to_string()));
        }
        // Top 5 file categories
        let mut counts: BTreeMap<&'static str, usize> = BTreeMap::new();
        for e in nodes.values() {
            if !e.is_dir {
                *counts.entry(e.cat).or_insert(0) += 1;
            }
        }
        let mut pairs: Vec<(&'static str, usize)> = counts.into_iter().collect();
        pairs.sort_by(|a, b| b.1.cmp(&a.1));
        for (cat, cnt) in pairs.into_iter().take(5) {
            rows.push((kind_title(cat), cnt.to_string()));
        }

        if i.folders > 0 {
            fill(
                "%1 in %2",
                &[
                    &plural(i.files, say("file"), say("files")),
                    &plural(i.folders, say("folder"), say("folders")),
                ],
            )
        } else {
            plural(i.files, say("file"), say("files"))
        }
    } else {
        String::new()
    };

    DetailCard {
        heading: say("ARCHIVE"),
        title: base_name(file),
        sub,
        icon: "archive", // untranslated
        tint: kind_tint("archive", false, dark),
        thumb_path: None,
        rows,
        first: info.map(|_| (say("TEST"), "test")), // untranslated
        second: info.map(|_| (say("CONVERT"), "convert")), // untranslated
    }
}

pub const FORMATS: &[(&str, &str)] = &[
    // untranslated: from here
    ("zip", "ZIP"),
    ("7z", "7Z"),
    ("tar.zst", "TAR.ZST"),
    ("tar.gz", "TAR.GZ"),
    ("tar.xz", "TAR.XZ"),
    ("tar.bz2", "TAR.BZ2"),
    ("tar", "TAR"),
    // untranslated: to here
];

pub fn format_label(id: &str) -> &'static str {
    FORMATS.iter().find(|(k, _)| *k == id).map_or("ZIP", |(_, l)| *l) // untranslated
}

pub fn format_line(id: &str) -> String {
    match id {
        "zip" => say("Opens on any computer"),
        "7z" => say("Smaller size; other computers may need extra software"),
        "tar.zst" => say("Very fast, for Linux"),
        "tar.gz" => say("Standard on Linux"),
        "tar.xz" => say("Smallest on Linux, and slowest"),
        "tar.bz2" => say("For older systems"),
        "tar" => say("Bundles files without compressing"),
        _ => say("Opens on any computer"),
    }
}

pub fn level_label(level: i32) -> String {
    match level.clamp(1, 5) {
        1 => say("Very fast"),
        2 => say("Fast"),
        3 => say("Normal"),
        4 => say("Small"),
        _ => say("Smallest"),
    }
}

pub const SPLITS: &[u32] = &[0, 25, 100, 700, 4000];

pub fn split_label(mb: u32) -> String {
    match mb {
        0 => say("Single file"),
        25 => say("25 MB, for email"),
        100 => "100 MB".into(), // untranslated
        700 => say("700 MB, a CD"),
        4000 => say("4 GB, older USB drive"),
        n => format!("{n} MB"), // untranslated
    }
}

pub fn split_short_label(mb: u32) -> String {
    let full = split_label(mb);
    full.split(',').next().unwrap_or(&full).to_string()
}

pub const SORTS: &[&str] = &[
    // untranslated: from here
    "name", "date-desc", "date", "size-desc", "size", "type",
    // untranslated: to here
];

pub fn sort_label(s: &str) -> String {
    match s {
        "name" => say("Name"),
        "date-desc" => say("Newest"),
        "date" => say("Oldest"),
        "size-desc" => say("Largest first"),
        "size" => say("Smallest"),
        "type" => say("Type"),
        "name-desc" => say("name, reversed"),
        "type-desc" => say("type, reversed"),
        _ => say("Name"),
    }
}

pub fn sort_entries(list: &mut [PackEntry], sort: &str) {
    let down = sort.ends_with("-desc");
    let by = sort.strip_suffix("-desc").unwrap_or(sort);
    list.sort_by(|a, b| {
        let ord = match by {
            "date" => a.mtime.cmp(&b.mtime),
            "size" => a.effective_size().cmp(&b.effective_size()),
            "type" => a.suffix.cmp(&b.suffix),
            _ => blood::files_natural_cmp(&a.name, &b.name),
        };
        let ord = if down { ord.reverse() } else { ord };
        ord.then_with(|| blood::files_natural_cmp(&a.name, &b.name))
    });
}

#[derive(Debug, Clone, Default)]
pub struct EstimateTotal {
    pub size: u64,
    pub files: usize,
    pub folders: usize,
    pub free: u64,
}

#[derive(Debug, Clone)]
pub struct MakeState {
    pub items: Vec<PackEntry>,
    pub name_edit: rune::TextEdit,
    pub folder: String,
    pub format: String,
    pub level: i32,
    pub password_edit: rune::TextEdit,
    pub password_seen: bool,
    pub encrypt_names: bool,
    pub split: u32,
    pub solid: bool,
    pub verify: bool,
    pub separate: bool,
    pub trash_after: bool,
    pub junk: bool,
    pub total: Option<EstimateTotal>,
    pub seq: u64,
}

impl Default for MakeState {
    fn default() -> Self {
        Self {
            items: Vec::new(),
            name_edit: rune::TextEdit::new(""),
            folder: String::new(),
            format: "zip".into(), // untranslated
            level: 3,
            password_edit: rune::TextEdit::new(""),
            password_seen: false,
            encrypt_names: true,
            split: 0,
            solid: false,
            verify: false,
            separate: false,
            trash_after: false,
            junk: true,
            total: None,
            seq: 0,
        }
    }
}

impl MakeState {
    pub fn apply_defaults(&mut self, p: &Prefs) {
        self.format = p.format.clone();
        self.level = p.level.clamp(1, 5);
        self.encrypt_names = p.encrypt_names;
        self.junk = p.junk;
        self.verify = p.verify;
        self.password_edit.text.clear();
        self.password_seen = false;
        self.split = 0;
        self.solid = false;
        self.separate = false;
        self.trash_after = false;
    }

    pub fn clear(&mut self, p: &Prefs) {
        self.items.clear();
        self.total = None;
        self.name_edit.text.clear();
        self.folder.clear();
        self.apply_defaults(p);
    }

    pub fn caps(&self) -> blood::PkgsFormatCaps {
        blood::pkgs_format_caps(&self.format)
    }

    pub fn several(&self, converting: bool) -> bool {
        self.separate && self.items.len() > 1 && !converting
    }

    pub fn target_file(&self) -> String {
        let cleaned = blood::pkgs_clean_name(&self.name_edit.text);
        let stem = if cleaned.is_empty() { say("Archive") } else { cleaned };
        format!("{}/{}.{}", self.folder.trim_end_matches('/'), stem, self.format)
    }

    pub fn summary(&self) -> String {
        if self.items.is_empty() {
            say("Nothing yet")
        } else if let Some(tot) = &self.total {
            format!("{}  ·  {}", plural(tot.files, say("file"), say("files")), human_size(tot.size))
        } else {
            plural(self.items.len(), say("item"), say("items"))
        }
    }
}

#[derive(Debug, Clone)]
pub struct JobState {
    pub kind: &'static str,
    pub done: u64,
    pub total: u64,
    pub file: String,
    pub speed: u64,
    pub left: u64,
    pub cancelling: bool,
    pub shown: bool,
}

impl JobState {
    pub fn new(kind: &'static str) -> Self {
        Self {
            kind,
            done: 0,
            total: 0,
            file: String::new(),
            speed: 0,
            left: 0,
            cancelling: false,
            shown: false,
        }
    }

    pub fn level(&self) -> f32 {
        if self.total == 0 {
            0.0
        } else {
            (self.done as f64 / self.total as f64).clamp(0.0, 1.0) as f32
        }
    }

    pub fn word(&self) -> String {
        if self.cancelling {
            return say("Canceling");
        }
        match self.kind {
            "extract" => say("Extracting"),
            "test" => say("Testing"),
            "add" => say("Adding"),
            "remove" => say("Removing"),
            "rename" => say("Renaming"),
            "move" => say("Moving"),
            "mkdir" => say("Creating folder"),
            "make" => say("Compressing"),
            "convert" => say("Converting"),
            "password" => say("Changing password"),
            "take" => say("Unpacking"),
            "save" => say("Saving"),
            "undo" => say("Undoing"),
            _ => say("Working"),
        }
    }

    pub fn detail(&self) -> String {
        let mut parts = Vec::new();
        parts.push(if self.file.is_empty() { say("Preparing…") } else { base_name(&self.file) });
        if self.speed > 0 && self.total > 0 {
            parts.push(fill("%1/s", &[&human_size(self.speed)]));
        }
        if self.left > 0 {
            parts.push(format_left_secs(self.left));
        }
        parts.join("  ·  ")
    }
}

#[derive(Debug, Clone)]
pub struct LastResult {
    pub text: String,
    pub path: String,
    pub open: bool,
}

#[derive(Debug, Clone)]
pub struct UndoStep {
    pub label: String,
    pub keep: String,
    pub file: String,
    pub password: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn builds_archive_tree_and_totals() {
        let rows = vec![
            json!({"path": "Fotos/foto 1.jpg", "name": "foto 1.jpg", "dir": false, "size": 1200, "packed": 900, "mtime": 1000}),
            json!({"path": "Fotos/verano/playa.png", "name": "playa.png", "dir": false, "size": 2400, "packed": 1800, "mtime": 2000}),
            json!({"path": "leeme.txt", "name": "leeme.txt", "dir": false, "size": 100, "packed": 80, "mtime": 500}),
        ];
        let (nodes, kids) = build_archive_tree(&rows);
        assert!(nodes.contains_key("/Fotos"));
        assert!(nodes.contains_key("/Fotos/verano"));
        assert_eq!(nodes["/Fotos"].holds, 2);
        assert_eq!(nodes["/Fotos"].bytes, 3600);
        assert_eq!(nodes["/Fotos/verano"].holds, 1);
        assert_eq!(kids["/"].len(), 2); // Fotos + leeme.txt
        let makeup = build_makeup(&nodes.values().filter(|e| !e.is_dir).cloned().collect::<Vec<_>>());
        assert_eq!(makeup[0].cat, "image");
        assert_eq!(makeup[0].bytes, 3600);
    }

    #[test]
    fn archive_helpers_match_blood() {
        assert_eq!(blood::pkgs_archive_stem("linux.tar.gz"), "linux");
        assert_eq!(blood::pkgs_next_copy_name("/tmp/viaje.zip", "zip"), "/tmp/viaje (2).zip");
        assert_eq!(blood::pkgs_savings_pct(1000, 350), 65);
    }
}
