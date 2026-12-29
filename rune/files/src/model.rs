//! Data model, persistence (`files.json`), places, tabs, undo stack, picker, detail card,
//! and human/date/plural formatters for Files.
use chrono::{Datelike, Local, TimeZone, Timelike};
use nakar_kit::{
    blood,
    words::{fill, say, said},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::{HashMap, HashSet},
    env, fs,
    path::{Path, PathBuf},
};

// untranslated: from here
pub const VIRTUAL_START: &str = "home:";
pub const VIRTUAL_RECENT: &str = "recent:";
pub const VIRTUAL_STARRED: &str = "featured:";
pub const SHRINKABLE_EXTS: &[&str] = &[
    "mp4", "mkv", "mov", "webm", "avi", "m4v", "jpg", "jpeg", "png", "webp", "bmp",
];
pub const OFFICE_THUMB_EXTS: &[&str] = &[
    "pdf", "doc", "docx", "odt", "ods", "odp", "xls", "xlsx", "ppt", "pptx", "rtf",
];
pub const KIND_KEYS: &[&str] = &[
    "dir", "image", "video", "audio", "doc", "code", "archive", "app", "other",
];
// untranslated: to here

#[derive(Debug, Clone, Default)]
pub struct FileEntry {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub cat: &'static str, // dir|image|video|audio|doc|code|archive|app|other
    pub suffix: String,
    pub size: u64,
    pub mtime: i64,
    pub used: i64,
    pub icon: &'static str,
    pub meta: String,
    pub broken: bool,
    pub target: String,
    pub trash_orig: Option<String>,
    pub trash_when: i64,
    pub is_sub: bool,
}

impl FileEntry {
    pub fn make(name: String, path: String, is_dir: bool, size: u64, mtime: i64) -> Self {
        let suffix = if !is_dir && name.rfind('.').is_some_and(|i| i > 0) {
            file_ext(&name)
        } else {
            String::new()
        };
        let cat = if is_dir {
            "dir" // untranslated
        } else {
            kind_key(blood::files_kind_of(&suffix))
        };
        Self {
            name,
            path,
            is_dir,
            cat,
            suffix,
            size: if is_dir { 0 } else { size },
            mtime,
            used: 0,
            icon: kind_glyph(cat),
            meta: String::new(),
            broken: false,
            target: String::new(),
            trash_orig: None,
            trash_when: 0,
            is_sub: false,
        }
    }

    pub fn is_shrinkable(&self) -> bool {
        !self.is_dir && !self.broken && SHRINKABLE_EXTS.contains(&self.suffix.as_str())
    }

    pub fn wants_thumb(&self) -> bool {
        const BIG_IMG: u64 = 3 * 1024 * 1024;
        !self.is_dir
            && !self.broken
            && self.size > 0
            && (self.cat == "video"
                || (self.cat == "image" && self.size > BIG_IMG)
                || (self.cat == "doc" && OFFICE_THUMB_EXTS.contains(&self.suffix.as_str())))
    }
}

pub fn kind_key(id: i32) -> &'static str {
    // untranslated: from here
    match id {
        0 => "dir",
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

pub fn kind_glyph(cat: &str) -> &'static str {
    // untranslated: from here
    match cat {
        "dir" => "folder",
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
        "dir" => say("FOLDERS"),
        "image" => say("Images"),
        "video" => say("VIDEOS"),
        "audio" => say("AUDIO"),
        "doc" => say("DOCUMENTS"),
        "code" => say("Code"),
        "archive" => say("ARCHIVES"),
        "app" => say("APPLICATIONS"),
        _ => say("OTHER"),
    }
}

pub fn kind_one(cat: &str) -> String {
    match cat {
        "dir" => say("FOLDER"),
        "image" => say("IMAGE"),
        "video" => say("Video"),
        "audio" => say("AUDIO"),
        "doc" => say("Document"),
        "code" => say("Code"),
        "archive" => say("COMPRESSED FILE"),
        "app" => say("Application"),
        _ => say("File"),
    }
}

pub fn kind_tint_for(cat: &str, suffix: &str, dark: bool) -> rune::Color {
    let hex = if !dark {
        match suffix {
            "pdf" => "#c92a2e",
            "epub" => "#4b7f36",
            "djvu" => "#945f2f",
            "doc" | "docx" | "odt" | "rtf" => "#2457b8",
            "xls" | "xlsx" | "ods" | "csv" => "#177d43",
            "ppt" | "pptx" | "odp" => "#c24c21",
            "txt" | "log" | "md" => "#5f6774",
            "tex" => "#2b6f6f",
            "rar" => "#9640b0",
            "iso" => "#5d6b7a",
            "py" => "#2f6a99",
            "js" => "#a17d0a",
            "html" => "#bd411c",
            "css" => "#2473ad",
            _ => match cat {
                "dir" => "#b87e14",
                "image" => "#14946e",
                "video" => "#c73244",
                "audio" => "#8444b0",
                "doc" => "#5c6470",
                "code" => "#3e8014",
                "archive" => "#bf6417",
                "app" => "#1c72ba",
                _ => "#5c626d",
            },
        }
    } else {
        match suffix {
            "pdf" => "#e5383b",
            "epub" => "#7fb069",
            "djvu" => "#c08552",
            "doc" | "docx" | "odt" | "rtf" => "#2f6bd8",
            "xls" | "xlsx" | "ods" | "csv" => "#1f9d55",
            "ppt" | "pptx" | "odp" => "#e2663a",
            "txt" | "log" => "#a9adb5",
            "md" => "#c9ccd1",
            "tex" => "#3f8f8f",
            "rar" => "#c46bd6",
            "iso" => "#9aa5b1",
            "py" => "#4b8bbe",
            "js" => "#e8c547",
            "html" => "#e45d32",
            "css" => "#3c99dc",
            _ => match cat {
                "dir" => "#f0c975",
                "image" => "#3ee6b4",
                "video" => "#ff6b7a",
                "audio" => "#d39cf2",
                "doc" => "#c9ccd1",
                "code" => "#9fe870",
                "archive" => "#f5a35c",
                "app" => "#6ec6ff",
                _ => "#8b8e94",
            },
        }
    };
    rune::hex(hex).unwrap_or(rune::Color::srgb_u8(139, 142, 148))
}

pub fn sort_entries(entries: &mut [FileEntry], by: &str, down: bool) {
    entries.sort_by(|a, b| {
        let ord = match by {
            "used" => a.used.cmp(&b.used),
            "date" => a.mtime.cmp(&b.mtime),
            "size" => a.size.cmp(&b.size),
            "type" => {
                let ia = KIND_KEYS.iter().position(|k| *k == a.cat).unwrap_or(8);
                let ib = KIND_KEYS.iter().position(|k| *k == b.cat).unwrap_or(8);
                ia.cmp(&ib).then_with(|| a.suffix.cmp(&b.suffix))
            }
            _ => blood::files_natural_cmp(&a.name, &b.name),
        };
        let ord = if down { ord.reverse() } else { ord };
        ord.then_with(|| blood::files_natural_cmp(&a.name, &b.name))
    });
}

#[derive(Debug, Clone)]
pub struct ListingGroup {
    pub title: String,
    pub sub: bool,
    pub more: bool,
    pub items: Vec<FileEntry>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Prefs {
    #[serde(default = "default_sort")]
    pub sort: String,
    #[serde(default = "default_view")]
    pub view: String,
    #[serde(default = "default_one")]
    pub zoom: f64,
    #[serde(default = "default_true")]
    pub nav: bool,
    #[serde(default = "default_nav_w", rename = "navW")]
    pub nav_w: f64,
    #[serde(default = "default_true")]
    pub details: bool,
    #[serde(default)]
    pub grouped: bool,
    #[serde(default)]
    pub stars: Vec<String>,
    #[serde(default)]
    pub folders: HashMap<String, Value>,
    #[serde(default)]
    pub folded: HashMap<String, bool>,
    #[serde(default = "default_neg", rename = "progX")]
    pub prog_x: f64,
    #[serde(default = "default_neg", rename = "progY")]
    pub prog_y: f64,
}

fn default_sort() -> String { "name".into() } // untranslated
fn default_view() -> String { "cards".into() } // untranslated
fn default_one() -> f64 { 1.0 }
fn default_true() -> bool { true }
fn default_nav_w() -> f64 { 240.0 }
fn default_neg() -> f64 { -1.0 }

impl Default for Prefs {
    fn default() -> Self {
        Self {
            sort: default_sort(),
            view: default_view(),
            zoom: 1.0,
            nav: true,
            nav_w: 240.0,
            details: true,
            grouped: false,
            stars: Vec::new(),
            folders: HashMap::new(),
            folded: HashMap::new(),
            prog_x: -1.0,
            prog_y: -1.0,
        }
    }
}

impl Prefs {
    pub fn file_path() -> PathBuf {
        let base = env::var_os("XDG_STATE_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| home_dir_path().join(".local/state"));
        base.join("nakar/files.json")
    }

    pub fn load() -> Self {
        let path = Self::file_path();
        fs::read_to_string(path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) {
        let path = Self::file_path();
        if let Some(p) = path.parent() {
            let _ = fs::create_dir_all(p);
        }
        if let Ok(data) = serde_json::to_string_pretty(self) {
            let tmp = path.with_extension("json.tmp");
            if fs::write(&tmp, data).is_ok() {
                let _ = fs::rename(&tmp, &path);
            }
        }
    }

    pub fn folder_get(&self, dir: &str, key: &str) -> Option<&str> {
        self.folders.get(dir)?.get(key)?.as_str()
    }

    pub fn folder_set(&mut self, dir: &str, key: &str, val: &str) {
        let entry = self.folders.entry(dir.to_string()).or_insert_with(|| json!({}));
        if let Some(obj) = entry.as_object_mut() {
            obj.insert(key.to_string(), json!(val));
        }
    }

    pub fn is_starred(&self, path: &str) -> bool {
        self.stars.iter().any(|p| p == path)
    }

    pub fn set_starred(&mut self, paths: &[String], on: bool) {
        let set: HashSet<&str> = paths.iter().map(String::as_str).collect();
        self.stars.retain(|p| !set.contains(p.as_str()));
        if on {
            for p in paths {
                if !self.stars.contains(p) {
                    self.stars.push(p.clone());
                }
            }
        }
    }
}

pub fn home_dir_path() -> PathBuf {
    env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/"))
}

pub fn home_dir() -> String {
    home_dir_path().to_string_lossy().into_owned()
}

pub fn xdg_data_home() -> PathBuf {
    env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home_dir_path().join(".local/share"))
}

pub fn xdg_config_home() -> PathBuf {
    env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home_dir_path().join(".config"))
}

pub fn xdg_state_home() -> PathBuf {
    env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home_dir_path().join(".local/state"))
}

pub fn trash_dir() -> String {
    xdg_data_home().join("Trash/files").to_string_lossy().into_owned()
}

#[derive(Debug, Clone)]
pub struct PlaceItem {
    pub label: String,
    pub path: String,
    pub icon: &'static str,
}

#[derive(Debug, Clone)]
pub struct Places {
    pub home: String,
    pub trash: String,
    pub desktop: String,
    pub downloads: String,
    pub documents: String,
    pub pictures: String,
    pub music: String,
    pub videos: String,
    pub favorites: Vec<PlaceItem>,
}

impl Places {
    pub fn load() -> Self {
        let home = home_dir();
        let trash = trash_dir();
        let mut p = Self {
            desktop: env::var("XDG_DESKTOP_DIR").unwrap_or_else(|_| format!("{home}/Desktop")),
            downloads: env::var("XDG_DOWNLOAD_DIR").unwrap_or_else(|_| format!("{home}/Downloads")),
            documents: env::var("XDG_DOCUMENTS_DIR").unwrap_or_else(|_| format!("{home}/Documents")),
            pictures: env::var("XDG_PICTURES_DIR").unwrap_or_else(|_| format!("{home}/Pictures")),
            music: env::var("XDG_MUSIC_DIR").unwrap_or_else(|_| format!("{home}/Music")),
            videos: env::var("XDG_VIDEOS_DIR").unwrap_or_else(|_| format!("{home}/Videos")),
            home: home.clone(),
            trash,
            favorites: Vec::new(),
        };
        let dirs_file = xdg_config_home().join("user-dirs.dirs");
        if let Ok(text) = fs::read_to_string(dirs_file) {
            for line in text.lines() {
                let t = line.trim();
                if let Some(rest) = t.strip_prefix("XDG_")
                    && let Some((k, v)) = rest.split_once("_DIR=")
                {
                    let val = v.trim_matches('"').replace("$HOME", &home);
                    let clean = strip_trailing_slash(&val);
                    match k {
                        "DESKTOP" => p.desktop = clean,
                        "DOWNLOAD" => p.downloads = clean,
                        "DOCUMENTS" => p.documents = clean,
                        "PICTURES" => p.pictures = clean,
                        "MUSIC" => p.music = clean,
                        "VIDEOS" => p.videos = clean,
                        _ => {}
                    }
                }
            }
        }
        p.reload_bookmarks();
        p
    }

    pub fn reload_bookmarks(&mut self) {
        let file = xdg_config_home().join("gtk-3.0/bookmarks");
        self.favorites.clear();
        let Ok(text) = fs::read_to_string(file) else { return };
        for line in text.lines() {
            let t = line.trim();
            if !t.starts_with("file://") {
                continue;
            }
            let (uri, custom) = match t.split_once(' ') {
                Some((u, lbl)) => (u, Some(lbl.trim())),
                None => (t, None),
            };
            let path = from_url(uri);
            let label = custom
                .filter(|s| !s.is_empty())
                .map_or_else(|| base_name(&path), str::to_string);
            self.favorites.push(PlaceItem {
                label,
                path,
                icon: "folder", // untranslated
            });
        }
    }

    pub fn standard_list(&self) -> Vec<PlaceItem> {
        let all = vec![
            PlaceItem { label: say("Home folder"), path: self.home.clone(), icon: "person" },
            PlaceItem { label: say("Desktop"), path: self.desktop.clone(), icon: "desktop" },
            PlaceItem { label: say("Downloads"), path: self.downloads.clone(), icon: "download" },
            PlaceItem { label: say("Documents"), path: self.documents.clone(), icon: "docs" },
            PlaceItem { label: say("Pictures"), path: self.pictures.clone(), icon: "image" },
            PlaceItem { label: say("Music"), path: self.music.clone(), icon: "music" },
            PlaceItem { label: say("Videos"), path: self.videos.clone(), icon: "video" },
        ];
        all.into_iter()
            .enumerate()
            .filter_map(|(i, it)| (i == 0 || it.path != self.home).then_some(it))
            .collect()
    }

    pub fn is_known(&self, path: &str) -> bool {
        path == "/"
            || path == self.trash
            || is_virtual(path)
            || self.standard_list().iter().any(|p| p.path == path)
    }

    pub fn is_fav(&self, path: &str) -> bool {
        self.favorites.iter().any(|b| b.path == path)
    }

    pub fn label(&self, path: &str) -> String {
        if path == "/" { return say("Computer"); }
        if path == self.trash { return say("Trash"); }
        if path == VIRTUAL_RECENT { return say("Recent"); }
        if path == VIRTUAL_START { return say("Home"); }
        if path == VIRTUAL_STARRED { return say("Starred"); }
        for it in self.standard_list() {
            if it.path == path { return it.label; }
        }
        base_name(path)
    }

    pub fn icon(&self, path: &str) -> &'static str {
        // untranslated: from here
        if path == "/" { return "drive"; }
        if path == self.trash { return "trash"; }
        if path == VIRTUAL_RECENT { return "clock"; }
        if path == VIRTUAL_START { return "home"; }
        if path == VIRTUAL_STARRED { return "starLine"; }
        for it in self.standard_list() {
            if it.path == path { return it.icon; }
        }
        "folder"
        // untranslated: to here
    }
}

pub fn is_virtual(path: &str) -> bool {
    path == VIRTUAL_START || path == VIRTUAL_RECENT || path == VIRTUAL_STARRED
}

#[derive(Debug, Clone, Default)]
pub struct DriveInfo {
    pub path: String,
    pub label: String,
    pub icon: &'static str,
    pub dev: String,
    pub mounted: bool,
    pub eject: bool,
    pub free: u64,
    pub total: u64,
    pub used: f64,
}

#[derive(Debug, Clone)]
pub struct TabState {
    pub dir: String,
    pub hist: Vec<String>,
    pub pos: usize,
    pub sel: Vec<String>,
    pub focus: String,
    pub scroll_y: f32,
    pub query: String,
}

impl TabState {
    pub fn new(dir: String) -> Self {
        Self {
            hist: vec![dir.clone()],
            dir,
            pos: 0,
            sel: Vec::new(),
            focus: String::new(),
            scroll_y: 0.0,
            query: String::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct UndoStep {
    pub verb: String,
    pub label: String,
    pub made: Vec<String>,
    pub moved: Vec<(String, String)>, // (now, before)
    pub trashed: Vec<String>,
    pub at: Vec<String>,
    pub made_at: Vec<String>,
}

#[derive(Debug, Default)]
pub struct UndoStack {
    pub past: Vec<UndoStep>,
    pub future: Vec<UndoStep>,
}

impl UndoStack {
    pub fn verb(&self) -> Option<&str> {
        self.past.last().map(|s| s.verb.as_str())
    }

    pub fn next_verb(&self) -> Option<&str> {
        self.future.last().map(|s| s.verb.as_str())
    }

    pub fn note(&mut self, verb: String, label: String, made: Vec<String>, moved: Vec<(String, String)>, trashed: Vec<String>, at: Vec<String>) {
        if made.is_empty() && moved.is_empty() && trashed.is_empty() {
            return;
        }
        self.past.push(UndoStep { verb, label, made, moved, trashed, at, made_at: Vec::new() });
        if self.past.len() > 40 {
            self.past.remove(0);
        }
        self.future.clear();
    }

    pub fn count(&mut self, verb: String, made: Vec<String>, moved: Vec<(String, String)>, trashed: Vec<String>, at: Vec<String>) {
        let n = made.len() + moved.len();
        let n = if n > 0 { n } else { trashed.len() };
        let label = fill("%1 %2", &[&verb, &plural_items(n)]);
        self.note(verb, label, made, moved, trashed, at);
    }
}

#[derive(Debug, Clone, Default)]
pub struct PickerFilter {
    pub name: String,
    pub globs: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct PickerState {
    pub mode: String, // "" | "open" | "save" | "folder"
    pub many: bool,
    pub heading: String,
    pub word: String,
    pub filters: Vec<PickerFilter>,
    pub filter: usize,
    pub name: String,
    pub replacing: String,
    pub output_path: String,
}

impl PickerState {
    pub fn from_env() -> Self {
        let mode = env::var("NAKAR_CHOOSE").unwrap_or_default();
        if mode.is_empty() {
            return Self::default();
        }
        let many = env::var("NAKAR_CHOOSE_SEVERAL").as_deref() == Ok("1");
        let heading = env::var("NAKAR_CHOOSE_TITLE")
            .ok()
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| match mode.as_str() {
                "save" => say("Save as"),
                "folder" => say("Choose a folder"),
                _ => say("Open"),
            });
        let raw_accept = env::var("NAKAR_CHOOSE_ACCEPT").unwrap_or_default().replace('_', "");
        let word = if !raw_accept.trim().is_empty() {
            raw_accept.trim().to_uppercase()
        } else {
            match mode.as_str() {
                "save" => say("SAVE"),
                "folder" => say("SELECT"),
                _ => say("OPEN"),
            }
        };
        let filters: Vec<PickerFilter> = env::var("NAKAR_CHOOSE_FILTERS")
            .ok()
            .and_then(|s| serde_json::from_str::<Value>(&s).ok())
            .and_then(|v| v.as_array().cloned())
            .map(|arr| {
                arr.into_iter()
                    .map(|it| PickerFilter {
                        name: it.get("name").and_then(Value::as_str).unwrap_or("").to_string(),
                        globs: it
                            .get("globs")
                            .and_then(Value::as_array)
                            .map(|gs| gs.iter().filter_map(|x| x.as_str().map(str::to_string)).collect())
                            .unwrap_or_default(),
                    })
                    .collect()
            })
            .unwrap_or_default();
        let req_idx = env::var("NAKAR_CHOOSE_FILTER").ok().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
        let filter = if filters.is_empty() { 0 } else { req_idx.min(filters.len() - 1) };
        let name = env::var("NAKAR_CHOOSE_NAME").unwrap_or_default();
        let output_path = env::var("NAKAR_CHOOSE_OUTPUT").unwrap_or_default();
        Self { mode, many, heading, word, filters, filter, name, replacing: String::new(), output_path }
    }

    pub fn active(&self) -> bool {
        !self.mode.is_empty()
    }

    pub fn shows(&self, e: &FileEntry) -> bool {
        if !self.active() || e.is_dir {
            return true;
        }
        if self.mode == "folder" {
            return false;
        }
        let Some(f) = self.filters.get(self.filter) else { return true };
        if f.globs.is_empty() || f.globs.iter().any(|g| g == "*") {
            return true;
        }
        f.globs.iter().any(|g| blood::files_glob_match(g, &e.name))
    }

    pub fn write_result(&self, paths: &[String]) {
        if self.output_path.is_empty() {
            return;
        }
        let filter_out = if self.filters.is_empty() { -1 } else { self.filter as i64 };
        let payload = json!({ "paths": paths, "filter": filter_out }).to_string();
        let p = Path::new(&self.output_path);
        let tmp = p.with_extension("tmp");
        if fs::write(&tmp, payload).is_ok() {
            let _ = fs::rename(&tmp, p);
        }
    }
}

#[derive(Debug, Clone)]
pub struct TransferItem {
    pub key: u64,
    pub op: String,
    pub p: f64,
    pub t: f64,
    pub n: u64,
    pub of: u64,
    pub f: String,
    pub d: String,
    pub dp: f64,
    pub dt: f64,
    pub replacing: bool,
    pub started_ms: i64,
    pub cancelling: bool,
}

#[derive(Debug, Clone, Default)]
pub struct ConflictSide {
    pub size: i64,
    pub mtime: i64,
}

#[derive(Debug, Clone, Default)]
pub struct ConflictItem {
    pub src: String,
    pub name: String,
    pub is_dir: bool,
    pub same: bool,
    pub have: ConflictSide,
    pub incoming: ConflictSide,
}

#[derive(Debug, Clone, Default)]
pub struct FolderSizeInfo {
    pub size: u64,
    pub count: u64,
    pub ready: bool,
}

#[derive(Debug, Clone, Default)]
pub struct PropsData {
    pub ok: bool,
    pub msg: String,
    pub size: u64,
    pub mode: u32,
    pub can_chmod: bool,
    pub link: bool,
    pub broken: bool,
    pub target: String,
    pub birth: i64,
    pub mtime: i64,
    pub atime: i64,
    pub owner: String,
    pub group: String,
    pub ctype: String,
}

#[derive(Debug, Clone, Default)]
pub struct SpaceEntry {
    pub path: String,
    pub size: u64,
    pub is_dir: bool,
    pub group_idx: Option<usize>,
}

#[derive(Debug, Clone, Default)]
pub struct SpaceGroup {
    pub size: u64,
    pub paths: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct SpaceResult {
    pub ok: bool,
    pub msg: String,
    pub size: u64,
    pub free: Option<u64>,
    pub waste: u64,
    pub items: Vec<SpaceEntry>,
    pub groups: Vec<SpaceGroup>,
}

#[derive(Debug, Clone, Default)]
pub struct QuickPeek {
    pub ok: bool,
    pub msg: String,
    pub kind: String, // pdf | text | archive | dir | ""
    pub image: String,
    pub pages: u64,
    pub text: String,
    pub truncated: bool,
    pub locked: bool,
    pub count: u64,
    pub hidden: u64,
    pub items: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct DetailCard {
    pub title: String,
    pub sub: String,
    pub icon: &'static str,
    pub rows: Vec<(String, String)>,
    pub first: Option<(String, String)>,
    pub second: Option<(String, String)>,
}

#[allow(clippy::too_many_arguments)]
pub fn build_detail_card(
    selected: &[&FileEntry],
    dir: &str,
    home: &str,
    in_trash: bool,
    in_virtual: bool,
    writable: bool,
    listing_total: usize,
    readable: bool,
    query: &str,
    counts: &[(&str, usize)],
    current_drive_free: Option<u64>,
    folder_infos: &HashMap<String, FolderSizeInfo>,
    places: &Places,
) -> DetailCard {
    if selected.len() == 1 {
        let e = selected[0];
        if e.broken {
            return DetailCard {
                title: e.name.clone(),
                sub: say("The target no longer exists"),
                icon: "file", // untranslated
                rows: vec![
                    (say("POINTS TO"), e.target.clone()),
                    (say("MODIFIED"), format_date(e.mtime)),
                ],
                first: Some((say("MOVE TO TRASH"), "trash".into())), // untranslated
                second: None,
            };
        }
        let sz = if !e.is_dir {
            human_size(e.size)
        } else if let Some(i) = folder_infos.get(&e.path) && i.ready {
            format!("{}  ·  {}", human_size(i.size), plural_items(i.count as usize))
        } else {
            say("Calculating…")
        };
        let mut rows = vec![(say("SIZE"), sz)];
        if let Some(orig) = &e.trash_orig {
            rows.push((say("WAS IN"), pretty_path(&parent_dir(orig), home)));
            rows.push((say("DELETED"), format_date(e.trash_when)));
        } else {
            rows.push((say("MODIFIED"), format_date(e.mtime)));
            rows.push((say("LOCATION"), pretty_path(&parent_dir(&e.path), home)));
        }
        let sub = if e.is_dir {
            say("Folder")
        } else {
            [e.suffix.to_uppercase(), human_size(e.size)]
                .into_iter()
                .filter(|x| !x.is_empty())
                .collect::<Vec<_>>()
                .join(" · ")
        };
        return DetailCard {
            title: e.name.clone(),
            sub,
            icon: e.icon,
            rows,
            first: Some(if in_trash {
                (say("RESTORE"), "restore".into()) // untranslated
            } else {
                (say("OPEN"), "open".into()) // untranslated
            }),
            second: Some(if in_trash {
                (say("DELETE"), "deltrash".into()) // untranslated
            } else if e.is_dir {
                (say("TERMINAL"), format!("terminal:{}", e.path)) // untranslated
            } else {
                (say("OPEN WITH"), "openWith".into()) // untranslated
            }),
        };
    }

    if selected.len() > 1 {
        let dirs = selected.iter().filter(|e| e.is_dir).count();
        let bytes: u64 = selected.iter().map(|e| e.size).sum();
        let sz = if dirs > 0 {
            fill("%1 + folders", &[&human_size(bytes)])
        } else {
            human_size(bytes)
        };
        return DetailCard {
            title: plural_items(selected.len()),
            sub: String::new(),
            icon: "copy", // untranslated
            rows: vec![
                (say("FILES"), (selected.len() - dirs).to_string()),
                (say("FOLDERS"), dirs.to_string()),
                (say("SIZE"), sz),
            ],
            first: Some(if in_trash {
                (say("RESTORE"), "restore".into()) // untranslated
            } else {
                (say("COPY"), "copy".into()) // untranslated
            }),
            second: Some(if in_trash {
                (say("DELETE"), "deltrash".into()) // untranslated
            } else {
                (say("MOVE TO TRASH"), "trash".into()) // untranslated
            }),
        };
    }

    let mut rows = Vec::new();
    let many = counts.len() > 5;
    for &(cat, c) in counts.iter().take(if many { 4 } else { 5 }) {
        rows.push((kind_title(cat), c.to_string()));
    }
    if many {
        let rest: usize = counts.iter().skip(4).map(|(_, c)| *c).sum();
        rows.push((say("EVERYTHING ELSE"), rest.to_string()));
    }
    if !rows.is_empty() && !in_virtual && !in_trash && rows.len() < 5
        && let Some(free) = current_drive_free
    {
        rows.push((say("FREE SPACE"), human_size(free)));
    }
    if rows.is_empty() {
        let reason = if !readable {
            say("No permission")
        } else if !query.is_empty() {
            say("No results")
        } else {
            say("No items")
        };
        rows.push((said("EMPTY", "status"), reason));
    }
    let sub = if dir == VIRTUAL_RECENT {
        say("Files you opened recently")
    } else if dir == VIRTUAL_STARRED {
        say("Items you starred")
    } else if in_trash {
        say("Can be restored")
    } else {
        pretty_path(dir, home)
    };
    DetailCard {
        title: places.label(dir),
        sub,
        icon: places.icon(dir),
        rows,
        first: if in_trash {
            (listing_total > 0).then(|| (say("EMPTY"), "empty".into())) // untranslated
        } else if writable {
            Some((say("NEW FOLDER"), "mkdir".into())) // untranslated
        } else {
            None
        },
        second: if in_trash || in_virtual {
            None
        } else {
            Some((say("TERMINAL"), "terminal".into())) // untranslated
        },
    }
}

pub fn file_ext(name: &str) -> String {
    let base = base_name(name);
    match base.rfind('.') {
        Some(i) if i > 0 => base[i + 1..].to_lowercase(),
        _ => String::new(),
    }
}

pub fn file_stem(name: &str, is_dir: bool) -> String {
    if is_dir {
        return name.to_string();
    }
    match name.rfind('.') {
        Some(i) if i > 0 => name[..i].to_string(),
        _ => name.to_string(),
    }
}

pub fn file_suffix_with_dot(name: &str, is_dir: bool) -> String {
    if is_dir {
        return String::new();
    }
    match name.rfind('.') {
        Some(i) if i > 0 => name[i..].to_string(),
        _ => String::new(),
    }
}

pub fn base_name(p: &str) -> String {
    let s = strip_trailing_slash(p);
    if s == "/" {
        return "/".into();
    }
    s.rsplit('/').next().unwrap_or(&s).to_string()
}

pub fn parent_dir(p: &str) -> String {
    let s = strip_trailing_slash(p);
    match s.rfind('/') {
        Some(0) => "/".into(),
        Some(i) => s[..i].to_string(),
        None => ".".into(),
    }
}

pub fn strip_trailing_slash(p: &str) -> String {
    if p.len() > 1 {
        let t = p.trim_end_matches('/');
        if t.is_empty() { "/".into() } else { t.to_string() }
    } else {
        p.to_string()
    }
}

pub fn pretty_path(p: &str, home: &str) -> String {
    if p == home {
        "~".into()
    } else if let Some(rest) = p.strip_prefix(&format!("{home}/")) {
        format!("~/{rest}")
    } else {
        p.to_string()
    }
}

pub fn archive_stem(name: &str) -> String {
    let lower = name.to_lowercase();
    for ext in [
        ".tar.gz", ".tar.xz", ".tar.bz2", ".tar.zst", ".tar.lz4", ".tar.lzma",
        ".tgz", ".tbz2", ".txz", ".zip", ".7z", ".rar", ".tar", ".gz", ".xz",
        ".bz2", ".zst", ".iso", ".cab", ".cpio", ".jar", ".apk",
    ] {
        if lower.ends_with(ext) && name.len() > ext.len() {
            return name[..name.len() - ext.len()].to_string();
        }
    }
    file_stem(name, false)
}

pub fn file_url(p: &str) -> String {
    let mut out = String::from("file://"); // untranslated
    for &b in p.as_bytes() {
        if b.is_ascii_alphanumeric() || b"/-_.~".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

pub fn from_url(u: &str) -> String {
    let raw = u
        .strip_prefix("file://localhost") // untranslated
        .or_else(|| u.strip_prefix("file://")) // untranslated
        .unwrap_or(u);
    let mut bytes = Vec::with_capacity(raw.len());
    let b = raw.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len()
            && let Ok(v) = u8::from_str_radix(&raw[i + 1..i + 3], 16)
        {
            bytes.push(v);
            i += 3;
            continue;
        }
        bytes.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

pub fn human_size(bytes: u64) -> String {
    let units = ["B", "KB", "MB", "GB", "TB"]; // untranslated
    let mut i = 0usize;
    let mut v = bytes as f64;
    while v >= 1024.0 && i < units.len() - 1 {
        v /= 1024.0;
        i += 1;
    }
    if i == 0 {
        format!("{bytes} B")
    } else {
        format!("{v:.1} {}", units[i])
    }
}

pub fn format_left(ms: f64) -> String {
    let s = (ms / 1000.0).round() as i64;
    let m = (s as f64 / 60.0).round() as i64;
    if s < 5 {
        say("almost done")
    } else if s < 60 {
        fill("%1 s left", &[&s.to_string()])
    } else if m < 60 {
        fill("%1 min left", &[&m.to_string()])
    } else {
        fill("%1 h %2 min left", &[&(m / 60).to_string(), &(m % 60).to_string()])
    }
}

pub fn day_and_year_bounds_ms() -> (i64, i64) {
    let now = Local::now();
    let day_start = Local
        .with_ymd_and_hms(now.year(), now.month(), now.day(), 0, 0, 0)
        .single()
        .map_or(0, |dt| dt.timestamp_millis());
    let year_start = Local
        .with_ymd_and_hms(now.year(), 1, 1, 0, 0, 0)
        .single()
        .map_or(0, |dt| dt.timestamp_millis());
    (day_start, year_start)
}

pub fn format_date(ms: i64) -> String {
    if ms <= 0 {
        return String::new();
    }
    let Some(dt) = Local.timestamp_millis_opt(ms).single() else {
        return String::new();
    };
    format!(
        "{:02}/{:02}/{} · {:02}:{:02}",
        dt.day(), dt.month(), dt.year(), dt.hour(), dt.minute()
    )
}

pub fn format_when(ms: i64) -> String {
    if ms <= 0 {
        return String::new();
    }
    let Some(dt) = Local.timestamp_millis_opt(ms).single() else {
        return String::new();
    };
    let (day_start, year_start) = day_and_year_bounds_ms();
    let band = blood::files_date_band(ms, day_start, year_start);
    let hm = format!("{:02}:{:02}", dt.hour(), dt.minute());
    match band {
        0 => fill("Today · %1", &[&hm]),
        1 => fill("Yesterday · %1", &[&hm]),
        _ => format!("{:02}/{:02}/{}", dt.day(), dt.month(), dt.year()),
    }
}

pub fn format_date_band(ms: i64) -> String {
    if ms <= 0 {
        return say("NO DATE");
    }
    let Some(dt) = Local.timestamp_millis_opt(ms).single() else {
        return say("NO DATE");
    };
    let (day_start, year_start) = day_and_year_bounds_ms();
    let now_month = Local::now().month();
    match blood::files_date_band(ms, day_start, year_start) {
        0 => say("TODAY"),
        1 => say("YESTERDAY"),
        2 => say("Last 7 days"),
        3 if dt.month() == now_month => say("THIS MONTH"),
        4 | 3 => month_upper(dt.month()),
        _ => {
            if dt.year() != Local::now().year() {
                dt.year().to_string()
            } else {
                month_upper(dt.month())
            }
        }
    }
}

fn month_upper(m: u32) -> String {
    match m {
        1 => say("JANUARY"),
        2 => say("FEBRUARY"),
        3 => say("MARCH"),
        4 => say("APRIL"),
        5 => say("MAY"),
        6 => say("JUNE"),
        7 => say("JULY"),
        8 => say("AUGUST"),
        9 => say("SEPTEMBER"),
        10 => say("OCTOBER"),
        11 => say("NOVEMBER"),
        _ => say("DECEMBER"),
    }
}

pub fn sort_options() -> Vec<(&'static str, String)> {
    // untranslated: from here
    vec![
        ("name", say("Name (A → Z)")),
        ("name-desc", say("Name (Z → A)")),
        ("date-desc", say("Newest first")),
        ("date", say("Oldest first")),
        ("size-desc", say("Largest first")),
        ("size", say("Smallest first")),
        ("type", say("By type")),
    ]
    // untranslated: to here
}

pub fn sort_label(id: &str) -> String {
    for (k, v) in sort_options() {
        if k == id { return v; }
    }
    if id == "type-desc" { say("By type, reversed") } else { say("Name (A → Z)") }
}

pub fn date_filter_options() -> Vec<(&'static str, String)> {
    // untranslated: from here
    vec![
        ("", say("ANY DATE")),
        ("today", say("TODAY")),
        ("week", say("Last 7 days")),
        ("month", say("LAST 30 DAYS")),
        ("year", say("THIS YEAR")),
    ]
    // untranslated: to here
}

pub fn date_filter_label(id: &str) -> String {
    for (k, v) in date_filter_options() {
        if k == id { return v; }
    }
    say("ANY DATE")
}

pub fn plural_items(n: usize) -> String {
    format!("{n} {}", if n == 1 { say("item") } else { say("items") })
}

pub fn plural_selected(n: usize) -> String {
    format!("{n} {}", if n == 1 { say("selected") } else { said("selected", "plural") })
}

pub fn plural_copied(n: usize) -> String {
    if n == 1 { say("1 copied") } else { fill("%1 copied", &[&n.to_string()]) }
}

pub fn plural_copied_items(n: usize) -> String {
    format!("{n} {}", if n == 1 { say("item copied") } else { say("items copied") })
}

pub fn plural_to_move(n: usize) -> String {
    if n == 1 { say("1 item to move") } else { fill("%1 items to move", &[&n.to_string()]) }
}

pub fn plural_ready_move(n: usize) -> String {
    if n == 1 { say("1 item ready to move") } else { fill("%1 items ready to move", &[&n.to_string()]) }
}

pub fn plural_results(n: usize) -> String {
    format!("{n} {}", if n == 1 { say("result") } else { say("results") })
}

pub fn plural_files(n: usize) -> String {
    format!("{n} {}", if n == 1 { say("file") } else { say("files") })
}

pub fn plural_pages(n: u64) -> String {
    format!("{n} {}", if n == 1 { say("page") } else { say("pages") })
}

pub fn plural_hidden(n: u64) -> String {
    format!("{n} {}", if n == 1 { say("hidden") } else { said("hidden", "plural") })
}

pub fn plural_starred(n: usize) -> String {
    if n == 1 { say("1 item starred") } else { fill("%1 items starred", &[&n.to_string()]) }
}

pub fn plural_unstarred(n: usize) -> String {
    if n == 1 { say("1 item unstarred") } else { fill("%1 items unstarred", &[&n.to_string()]) }
}

pub fn plural_skipped(n: usize) -> String {
    format!("{n} {}", if n == 1 { say("item skipped") } else { say("items skipped") })
}

pub fn plural_clashes(n: usize) -> String {
    if n == 1 {
        say("1 name clashes: duplicate or already in folder")
    } else {
        fill("%1 names clash: duplicate or already in folder", &[&n.to_string()])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn url_and_archive_helpers() {
        assert_eq!(from_url("file:///tmp/my%20doc%231.txt"), "/tmp/my doc#1.txt");
        assert_eq!(file_url("/tmp/a b#c"), "file:///tmp/a%20b%23c");
        assert_eq!(archive_stem("backup.tar.gz"), "backup");
        assert_eq!(archive_stem("photos.zip"), "photos");
        assert_eq!(file_stem("hello.world.png", false), "hello.world");
        assert_eq!(file_stem("my.folder", true), "my.folder");
        assert_eq!(parent_dir("/a/b/c/"), "/a/b");
        assert_eq!(parent_dir("/a"), "/");
    }

    #[test]
    fn natural_sort_via_blood() {
        let mut items = vec![
            FileEntry::make("file10.txt".into(), "/file10.txt".into(), false, 10, 0),
            FileEntry::make("file2.txt".into(), "/file2.txt".into(), false, 20, 0),
            FileEntry::make("Árbol.txt".into(), "/Árbol.txt".into(), false, 5, 0),
        ];
        sort_entries(&mut items, "name", false);
        assert_eq!(items[0].name, "Árbol.txt");
        assert_eq!(items[1].name, "file2.txt");
        assert_eq!(items[2].name, "file10.txt");
    }
}
