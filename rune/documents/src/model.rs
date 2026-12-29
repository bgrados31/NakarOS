//! Data models, preferences, PDF text geometry, BMP-to-Pixels decoding, MD5 draft hashing,
//! tool palette, and formatting helpers for Rune Documents.
use chrono::{Datelike, Local, TimeZone};
use nakar_kit::{
    blood,
    words::{fill, say},
};
use rune::{Color, Pixels};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::HashMap,
    env, fs,
    path::{Path, PathBuf},
};

pub const TOOL_COLORS: &[&str] = &[
    "#ffd84a", "#7ddb8a", "#6fc3ff", "#ff8fb8", "#ff9f5a", "#e5383b", "#2f6bd8", "#1c1c1f",
];

pub const DRAW_TOOLS: &[(&str, &str)] = &[
    ("mark", "marker"),
    ("under", "underline"),
    ("strike", "strike"),
    ("note", "note"),
    ("text", "type"),
    ("pen", "pencil"),
    ("brush", "brush"),
    ("sign", "sign"),
    ("erase", "erase"),
];

pub const SHAPE_TOOLS: &[(&str, &str)] = &[
    ("rect", "rect"),
    ("ellipse", "ellipse"),
    ("line", "line"),
    ("arrow", "arrowLine"),
    ("image", "image"),
];

pub const TABS: &[(&str, &str)] = &[
    ("all", "docs"),
    ("pdf", "book"),
    ("text", "file"),
    ("sheet", "sheet"),
    ("slides", "slides"),
    ("star", "star"),
];

pub fn tab_label(id: &str) -> String {
    match id {
        "pdf" => "PDF".into(), // untranslated
        "text" => say("Text files"),
        "sheet" => say("Spreadsheets"),
        "slides" => say("Presentations"),
        "star" => say("Favorites"),
        _ => say("Everything"),
    }
}

pub fn tool_label(id: &str) -> String {
    match id {
        "mark" => say("Highlight"),
        "under" => say("Underline"),
        "strike" => say("Strikethrough"),
        "note" => say("Note"),
        "text" => say("Text"),
        "pen" => say("Pen"),
        "brush" => say("Highlighter"),
        "rect" => say("Rectangle"),
        "ellipse" => say("Ellipse"),
        "line" => say("Line"),
        "arrow" => say("Arrow"),
        "sign" => say("Signature"),
        "erase" => say("Delete"),
        "image" => say("Image"),
        _ => String::new(),
    }
}

pub fn note_type_icon(t: &str) -> &'static str {
    // untranslated: from here
    match t {
        "highlight" => "marker",
        "underline" | "squiggly" => "underline",
        "strike" => "strike",
        "note" => "note",
        "text" => "type",
        "ink" => "pencil",
        "image" => "image",
        "shape" => "rect",
        "stamp" => "sign",
        _ => "note",
    }
    // untranslated: to here
}

pub fn note_type_name(t: &str) -> String {
    match t {
        "highlight" => say("Highlight"),
        "underline" | "squiggly" => say("Underline"),
        "strike" => say("Strikethrough"),
        "note" => say("Note"),
        "text" => say("Text"),
        "ink" => say("Drawing"),
        "image" => say("Image"),
        "shape" => say("Shape"),
        "stamp" => say("Stamp"),
        _ => say("Annotation"),
    }
}

pub fn default_tool_color(name: &str) -> &'static str {
    // untranslated: from here
    match name {
        "mark" | "note" | "brush" => "#ffd84a",
        "pen" => "#2f6bd8",
        "text" | "sign" => "#1c1c1f",
        _ => "#e5383b",
    }
    // untranslated: to here
}

pub fn default_tool_width(name: &str) -> f64 {
    if name == "brush" { 12.0 } else { 2.0 }
}

pub fn tool_is_colored(name: &str) -> bool {
    !name.is_empty() && name != "erase" && name != "image"
}

pub fn tool_is_thick(name: &str) -> bool {
    matches!(name, "pen" | "brush" | "rect" | "ellipse" | "line" | "arrow")
}

pub fn kind_tint(suffix: &str, dark: bool) -> Color {
    // untranslated: from here
    let hex = if !dark {
        match suffix {
            "pdf" => "#c92a2e",
            "doc" | "docx" | "odt" | "rtf" | "docm" | "dotx" => "#2457b8",
            "xls" | "xlsx" | "xlsm" | "ods" | "csv" | "tsv" => "#177d43",
            "ppt" | "pptx" | "odp" | "ppsx" | "pps" => "#c24c21",
            "txt" | "log" | "md" | "markdown" => "#5f6774",
            _ => "#5c626d",
        }
    } else {
        match suffix {
            "pdf" => "#e5383b",
            "doc" | "docx" | "odt" | "rtf" | "docm" | "dotx" => "#5b92ff",
            "xls" | "xlsx" | "xlsm" | "ods" | "csv" | "tsv" => "#35c470",
            "ppt" | "pptx" | "odp" | "ppsx" | "pps" => "#f27d52",
            "txt" | "log" | "md" | "markdown" => "#a9adb5",
            _ => "#8b8e94",
        }
    };
    // untranslated: to here
    rune::hex(hex).unwrap_or(Color::srgb_u8(139, 142, 148))
}

pub fn parse_hex_color(hex: &str, fallback: Color) -> Color {
    let s = hex.trim();
    if s.is_empty() {
        return fallback;
    }
    rune::hex(s).unwrap_or(fallback)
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

pub fn xdg_dir(key: &str, fallback: &str) -> String {
    if let Ok(v) = env::var(key) && !v.is_empty() {
        return v;
    }
    format!("{}/{fallback}", home_dir())
}

pub fn base_name(path: &str) -> String {
    let p = path.trim_end_matches('/');
    p.rsplit('/').next().unwrap_or(p).to_string()
}

pub fn parent_dir(path: &str) -> String {
    let p = path.trim_end_matches('/');
    match p.rfind('/') {
        Some(0) => "/".into(),
        Some(i) => p[..i].to_string(),
        None => String::new(),
    }
}

pub fn file_ext(name: &str) -> String {
    let b = base_name(name);
    match b.rfind('.') {
        Some(i) if i > 0 && i + 1 < b.len() => b[i + 1..].to_ascii_lowercase(),
        _ => String::new(),
    }
}

pub fn file_stem(name: &str) -> String {
    let b = base_name(name);
    match b.rfind('.') {
        Some(i) if i > 0 => b[..i].to_string(),
        _ => b,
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

pub fn format_date(ms: i64) -> String {
    if ms <= 0 {
        return String::new();
    }
    let Some(dt) = Local.timestamp_millis_opt(ms).single() else {
        return String::new();
    };
    dt.format("%d/%m/%Y · %H:%M").to_string() // untranslated
}

pub fn format_when(ms: i64) -> String {
    if ms <= 0 {
        return String::new();
    }
    let Some(dt) = Local.timestamp_millis_opt(ms).single() else {
        return String::new();
    };
    let now = Local::now();
    if dt.date_naive() == now.date_naive() {
        return fill("Today · %1", &[&dt.format("%H:%M").to_string()]);
    }
    if (now.date_naive() - dt.date_naive()).num_days() == 1 {
        return fill("Yesterday · %1", &[&dt.format("%H:%M").to_string()]);
    }
    if dt.year() == now.year() {
        dt.format("%d/%m · %H:%M").to_string() // untranslated
    } else {
        dt.format("%d/%m/%Y").to_string() // untranslated
    }
}

pub fn day_start_ms() -> i64 {
    let now = Local::now();
    Local
        .with_ymd_and_hms(now.year(), now.month(), now.day(), 0, 0, 0)
        .single()
        .map_or(0, |d| d.timestamp_millis())
}

pub fn band_title(band: i32) -> String {
    match band {
        0 => say("Today"),
        1 => say("Yesterday"),
        2 => say("This week"),
        3 => say("This month"),
        _ => say("Earlier"),
    }
}

pub fn paper_size_label(w_pt: f64, h_pt: f64) -> String {
    let (code, mm_w, mm_h) = blood::docs_paper_format(w_pt, h_pt);
    match code {
        1 => "A4".into(), // untranslated
        2 => "A5".into(), // untranslated
        3 => "A3".into(), // untranslated
        4 => say("Letter"),
        5 => say("Legal"),
        _ => fill("%1 × %2 mm", &[&mm_w.to_string(), &mm_h.to_string()]),
    }
}

pub fn plural(n: usize, one: &str, many: &str) -> String {
    if n == 1 {
        format!("1 {}", say(one))
    } else {
        format!("{n} {}", say(many))
    }
}

/// Decodes a 32-bit BGRA BMP produced by `nakar documents paint` directly into Rune `Pixels`.
pub fn decode_bmp_to_pixels(path: &Path) -> Option<Pixels> {
    let bytes = fs::read(path).ok()?;
    if bytes.len() < 54 || &bytes[0..2] != b"BM" {
        return None;
    }
    let off = u32::from_le_bytes(bytes[10..14].try_into().ok()?) as usize;
    let w = i32::from_le_bytes(bytes[18..22].try_into().ok()?);
    let h_raw = i32::from_le_bytes(bytes[22..26].try_into().ok()?);
    let bpp = u16::from_le_bytes(bytes[28..30].try_into().ok()?);
    if w <= 0 || h_raw == 0 || bpp != 32 {
        return None;
    }
    let h = h_raw.unsigned_abs() as usize;
    let w_u = w as usize;
    let row_bytes = w_u * 4;
    let need = off.checked_add(row_bytes.checked_mul(h)?)?;
    if bytes.len() < need {
        return None;
    }
    let top_down = h_raw < 0;
    let mut rgba = vec![0u8; row_bytes * h];
    for y in 0..h {
        let src_y = if top_down { y } else { h - 1 - y };
        let src_off = off + src_y * row_bytes;
        let dst_off = y * row_bytes;
        let src = &bytes[src_off..src_off + row_bytes];
        let dst = &mut rgba[dst_off..dst_off + row_bytes];
        for i in (0..row_bytes).step_by(4) {
            dst[i] = src[i + 2];
            dst[i + 1] = src[i + 1];
            dst[i + 2] = src[i];
            dst[i + 3] = 255;
        }
    }
    Some(Pixels::from_rgba(w_u as u32, h as u32, rgba))
}

/// RFC 1321 MD5 hex digest (matches `Qt.md5(...)` so draft files share exact naming with QML).
pub fn md5_hex(data: &[u8]) -> String {
    const S: [u32; 64] = [
        7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22,
        5, 9, 14, 20, 5, 9, 14, 20, 5, 9, 14, 20, 5, 9, 14, 20,
        4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23,
        6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21,
    ];
    const K: [u32; 64] = [
        0xd76aa478, 0xe8c7b756, 0x242070db, 0xc1bdceee, 0xf57c0faf, 0x4787c62a, 0xa8304613, 0xfd469501,
        0x698098d8, 0x8b44f7af, 0xffff5bb1, 0x895cd7be, 0x6b901122, 0xfd987193, 0xa679438e, 0x49b40821,
        0xf61e2562, 0xc040b340, 0x265e5a51, 0xe9b6c7aa, 0xd62f105d, 0x02441453, 0xd8a1e681, 0xe7d3fbc8,
        0x21e1cde6, 0xc33707d6, 0xf4d50d87, 0x455a14ed, 0xa9e3e905, 0xfcefa3f8, 0x676f02d9, 0x8d2a4c8a,
        0xfffa3942, 0x8771f681, 0x6d9d6122, 0xfde5380c, 0xa4beea44, 0x4bdecfa9, 0xf6bb4b60, 0xbebfbc70,
        0x289b7ec6, 0xeaa127fa, 0xd4ef3085, 0x04881d05, 0xd9d4d039, 0xe6db99e5, 0x1fa27cf8, 0xc4ac5665,
        0xf4292244, 0x432aff97, 0xab9423a7, 0xfc93a039, 0x655b59c3, 0x8f0ccc92, 0xffeff47d, 0x85845dd1,
        0x6fa87e4f, 0xfe2ce6e0, 0xa3014314, 0x4e0811a1, 0xf7537e82, 0xbd3af235, 0x2ad7d2bb, 0xeb86d391,
    ];
    let mut msg = data.to_vec();
    let bit_len = (data.len() as u64).wrapping_mul(8);
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_le_bytes());

    let (mut a0, mut b0, mut c0, mut d0) = (0x67452301u32, 0xefcdab89u32, 0x98badcfeu32, 0x10325476u32);
    for chunk in msg.chunks_exact(64) {
        let mut m = [0u32; 16];
        for (i, w) in m.iter_mut().enumerate() {
            *w = u32::from_le_bytes([chunk[i * 4], chunk[i * 4 + 1], chunk[i * 4 + 2], chunk[i * 4 + 3]]);
        }
        let (mut a, mut b, mut c, mut d) = (a0, b0, c0, d0);
        for i in 0..64 {
            let (f, g) = match i {
                0..=15 => ((b & c) | ((!b) & d), i),
                16..=31 => ((d & b) | ((!d) & c), (5 * i + 1) % 16),
                32..=47 => (b ^ c ^ d, (3 * i + 5) % 16),
                _ => (c ^ (b | (!d)), (7 * i) % 16),
            };
            let tmp = d;
            d = c;
            c = b;
            let x = a.wrapping_add(f).wrapping_add(K[i]).wrapping_add(m[g]);
            b = b.wrapping_add(x.rotate_left(S[i]));
            a = tmp;
        }
        a0 = a0.wrapping_add(a);
        b0 = b0.wrapping_add(b);
        c0 = c0.wrapping_add(c);
        d0 = d0.wrapping_add(d);
    }
    let mut out = String::with_capacity(32);
    for v in [a0, b0, c0, d0] {
        for b in v.to_le_bytes() {
            use std::fmt::Write;
            let _ = write!(&mut out, "{b:02x}");
        }
    }
    out
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PlaceRecord {
    #[serde(default)]
    pub t: i64,
    #[serde(default)]
    pub page: usize,
    #[serde(default)]
    pub of: usize,
    #[serde(default)]
    pub end: bool,
    #[serde(default)]
    pub f: f64,
    #[serde(default)]
    pub fit: String,
    #[serde(default)]
    pub free: f64,
    #[serde(default)]
    pub pairs: bool,
    #[serde(default)]
    pub cover: bool,
    #[serde(default)]
    pub sheet: usize,
    #[serde(default)]
    pub at: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SignData {
    pub strokes: Vec<Vec<f64>>,
    pub aspect: f64,
    pub width: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Prefs {
    #[serde(default = "default_one")]
    pub zoom: f64,
    #[serde(default = "default_cards")]
    pub view: String,
    #[serde(default)]
    pub night: bool,
    #[serde(default = "default_side")]
    pub side: String,
    #[serde(default)]
    pub stars: Vec<String>,
    #[serde(default)]
    pub places: HashMap<String, PlaceRecord>,
    #[serde(default)]
    pub inks: HashMap<String, String>,
    #[serde(default)]
    pub thick: HashMap<String, f64>,
    #[serde(default = "default_text_size", rename = "textSize")]
    pub text_size: f64,
    #[serde(default)]
    pub sign: Option<SignData>,
    #[serde(default = "default_true")]
    pub wrap: bool,
    #[serde(default = "default_letter")]
    pub letter: i32,
    #[serde(default)]
    pub preview: bool,
}

fn default_one() -> f64 { 1.0 }
fn default_cards() -> String { "cards".into() } // untranslated
fn default_side() -> String { "pages".into() } // untranslated
fn default_text_size() -> f64 { 12.0 }
fn default_true() -> bool { true }
fn default_letter() -> i32 { 15 }

impl Default for Prefs {
    fn default() -> Self {
        Self {
            zoom: 1.0,
            view: default_cards(),
            night: false,
            side: default_side(),
            stars: Vec::new(),
            places: HashMap::new(),
            inks: HashMap::new(),
            thick: HashMap::new(),
            text_size: 12.0,
            sign: None,
            wrap: true,
            letter: 15,
            preview: false,
        }
    }
}

impl Prefs {
    pub fn file_path() -> PathBuf {
        xdg_state_home().join("nakar/documents.json")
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
            let tmp = p.with_extension("json.tmp");
            if fs::write(&tmp, s).is_ok() {
                let _ = fs::rename(&tmp, &p);
            }
        }
    }

    pub fn is_starred(&self, path: &str) -> bool {
        self.stars.iter().any(|p| p == path)
    }

    pub fn set_starred(&mut self, paths: &[String], on: bool) {
        self.stars.retain(|p| !paths.contains(p));
        if on {
            let mut next = paths.to_vec();
            next.append(&mut self.stars);
            self.stars = next;
        }
    }

    pub fn color_of(&self, tool: &str) -> String {
        self.inks
            .get(tool)
            .cloned()
            .unwrap_or_else(|| default_tool_color(tool).to_string())
    }

    pub fn width_of(&self, tool: &str) -> f64 {
        self.thick
            .get(tool)
            .copied()
            .unwrap_or_else(|| default_tool_width(tool))
    }

    pub fn trim_places(&mut self) {
        if self.places.len() <= 300 {
            return;
        }
        let mut by_t: Vec<(String, i64)> = self.places.iter().map(|(k, v)| (k.clone(), v.t)).collect();
        by_t.sort_by_key(|(_, t)| *t);
        let drop_n = by_t.len().saturating_sub(300);
        for (k, _) in by_t.into_iter().take(drop_n) {
            self.places.remove(&k);
        }
    }
}

#[derive(Debug, Clone)]
pub struct DocEntry {
    pub path: String,
    pub name: String,
    pub suffix: String,
    pub group: &'static str,
    pub size: u64,
    pub mtime: i64,
    pub used: i64,
    pub when: i64,
    pub meta: String,
}

impl DocEntry {
    pub fn from_json(v: &Value, home: &str) -> Option<Self> {
        let path = v.get("path")?.as_str()?.to_string();
        let name = v.get("name").and_then(Value::as_str).map_or_else(|| base_name(&path), str::to_string);
        let suffix = file_ext(&name);
        let group = blood::docs_group_of(&suffix);
        let size = v.get("size").and_then(Value::as_u64).unwrap_or(0);
        let mtime = v.get("mtime").and_then(Value::as_i64).unwrap_or(0);
        let used = v.get("opened").and_then(Value::as_i64).unwrap_or(0);
        let when = v.get("when").and_then(Value::as_i64).unwrap_or_else(|| used.max(mtime));
        let dir = v.get("dir").and_then(Value::as_str).map_or_else(|| parent_dir(&path), str::to_string);
        Some(Self {
            path,
            name,
            suffix,
            group,
            size,
            mtime,
            used,
            when,
            meta: pretty_path(&dir, home),
        })
    }
}

#[derive(Debug, Clone)]
pub struct ReadingItem {
    pub entry: DocEntry,
    pub page: usize,
    pub of: usize,
}

#[derive(Debug, Clone)]
pub struct ShelfBand {
    pub title: String,
    pub items: Vec<DocEntry>,
}

#[derive(Debug, Clone, Default)]
pub struct SheetMeta {
    pub name: String,
    pub rows: usize,
    pub cols: usize,
    pub frozen_r: usize,
    pub frozen_c: usize,
    pub widths: Vec<f64>,
}

#[derive(Debug, Clone, Default)]
pub struct DocInfo {
    pub kind: String, // "pdf" | "sheet" | "text"
    pub pages: usize,
    pub sizes: Vec<[f64; 2]>,
    pub sheets: Vec<SheetMeta>,
    pub title: String,
    pub author: String,
    pub created: String,
    pub modified: i64,
    pub size: u64,
    pub producer: String,
    pub encrypted: bool,
    pub signed: bool,
    pub can_edit: bool,
    pub can_copy: bool,
    pub has_form: bool,
    pub has_outline: bool,
    pub office: bool,
    pub recovered: bool,
    pub text: String,
    pub encoding: String,
    pub read_only: bool,
}

impl DocInfo {
    pub fn from_json(v: &Value) -> Self {
        let sizes = v
            .get("sizes")
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .filter_map(|p| {
                        let a = p.as_array()?;
                        Some([a.first()?.as_f64()?, a.get(1)?.as_f64()?])
                    })
                    .collect()
            })
            .unwrap_or_default();
        let sheets = v
            .get("sheets")
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .map(|s| {
                        let frozen = s.get("frozen").and_then(Value::as_array);
                        let fr = frozen.and_then(|a| a.first()).and_then(Value::as_u64).unwrap_or(0) as usize;
                        let fc = frozen.and_then(|a| a.get(1)).and_then(Value::as_u64).unwrap_or(0) as usize;
                        let widths = s
                            .get("widths")
                            .and_then(Value::as_array)
                            .map(|w| w.iter().filter_map(Value::as_f64).collect())
                            .unwrap_or_default();
                        SheetMeta {
                            name: s.get("name").and_then(Value::as_str).unwrap_or("").to_string(),
                            rows: s.get("rows").and_then(Value::as_u64).unwrap_or(0) as usize,
                            cols: s.get("cols").and_then(Value::as_u64).unwrap_or(0) as usize,
                            frozen_r: fr,
                            frozen_c: fc,
                            widths,
                        }
                    })
                    .collect()
            })
            .unwrap_or_default();
        Self {
            kind: v.get("kind").and_then(Value::as_str).unwrap_or("").to_string(),
            pages: v.get("pages").and_then(Value::as_u64).unwrap_or(0) as usize,
            sizes,
            sheets,
            title: v.get("title").and_then(Value::as_str).unwrap_or("").to_string(),
            author: v.get("author").and_then(Value::as_str).unwrap_or("").to_string(),
            created: v.get("created").and_then(Value::as_str).unwrap_or("").to_string(),
            modified: v.get("modified").and_then(Value::as_i64).unwrap_or(0),
            size: v.get("size").and_then(Value::as_u64).unwrap_or(0),
            producer: v.get("producer").and_then(Value::as_str).unwrap_or("").to_string(),
            encrypted: v.get("encrypted").and_then(Value::as_bool).unwrap_or(false),
            signed: v.get("signed").and_then(Value::as_bool).unwrap_or(false),
            can_edit: v.get("canEdit").and_then(Value::as_bool).unwrap_or(false),
            can_copy: v.get("canCopy").and_then(Value::as_bool).unwrap_or(true),
            has_form: v.get("hasForm").and_then(Value::as_bool).unwrap_or(false),
            has_outline: v.get("hasOutline").and_then(Value::as_bool).unwrap_or(false),
            office: v.get("office").and_then(Value::as_bool).unwrap_or(false),
            recovered: v.get("recovered").and_then(Value::as_bool).unwrap_or(false),
            text: v.get("text").and_then(Value::as_str).unwrap_or("").to_string(),
            encoding: v.get("encoding").and_then(Value::as_str).unwrap_or("").to_string(),
            read_only: v.get("readOnly").and_then(Value::as_bool).unwrap_or(false),
        }
    }

    pub fn sort_kind(&self, file: &str) -> &'static str {
        if self.kind == "sheet" { return "sheet"; }
        if self.kind == "text" { return "text"; }
        let ext = file_ext(file);
        if matches!(ext.as_str(), "pptx" | "ppt" | "ppsx" | "pps" | "odp") { return "slides"; }
        if self.office { return "word"; }
        "pdf"
    }
}

#[derive(Debug, Clone)]
pub struct Trouble {
    pub title: String,
    pub text: String,
    pub code: String,
}

impl Trouble {
    pub fn from_err(code: &str, err: &str, had_password: bool) -> Self {
        let (title, text) = match code {
            "password" => {
                if had_password {
                    (say("Wrong password"), say("Try again."))
                } else {
                    (say("Protected"), say("Enter its password to view it."))
                }
            }
            "damaged" => (say("Cannot be read"), say("The file is damaged or incomplete.")),
            "missing" => (say("No longer there"), say("The file was moved, renamed, or deleted.")),
            "perm" => (say("Can't open"), say("You don't have permission to read this file.")),
            "office" => (say("LibreOffice required"), say("With it, Word, PowerPoint, and OpenDocument files open right here.")),
            "big" => (say("File is too large"), say("A file this large won't fit in memory.")),
            "broken" => (say("Something went wrong reading it"), say("Your saved work is safe.")),
            _ => (
                say("Can't open"),
                if err.is_empty() { say("This document cannot be viewed here.") } else { err.to_string() },
            ),
        };
        Self { title, text, code: code.to_string() }
    }
}

#[derive(Debug, Clone)]
pub struct OutlineItem {
    pub title: String,
    pub depth: usize,
    pub page: usize,
    pub y: f64,
}

#[derive(Debug, Clone)]
pub struct NoteItem {
    pub id: String,
    pub page: usize,
    pub kind: String,
    pub rect: [f64; 4],
    pub boxes: Vec<[f64; 4]>,
    pub color: String,
    pub text: String,
    pub author: String,
    pub date: i64,
}

impl NoteItem {
    pub fn from_json(v: &Value) -> Option<Self> {
        let id = v.get("id")?.as_str()?.to_string();
        let kind = v.get("type").and_then(Value::as_str).unwrap_or("note").to_string();
        if kind == "link" {
            return None;
        }
        let page = v.get("page").and_then(Value::as_u64).unwrap_or(0) as usize;
        let rect = parse_box(v.get("box")).unwrap_or([0.0; 4]);
        let boxes = v
            .get("boxes")
            .and_then(Value::as_array)
            .map(|a| a.iter().filter_map(|x| parse_box(Some(x))).collect())
            .unwrap_or_default();
        Some(Self {
            id,
            page,
            kind,
            rect,
            boxes,
            color: v.get("color").and_then(Value::as_str).unwrap_or("").to_string(),
            text: v.get("text").and_then(Value::as_str).unwrap_or("").to_string(),
            author: v.get("author").and_then(Value::as_str).unwrap_or("").to_string(),
            date: v.get("date").and_then(Value::as_i64).unwrap_or(0),
        })
    }

    pub fn is_movable(&self) -> bool {
        !matches!(self.kind.as_str(), "highlight" | "underline" | "strike" | "squiggly" | "link")
    }
}

#[derive(Debug, Clone)]
pub struct FormFieldItem {
    pub id: String,
    pub page: usize,
    pub kind: String, // text | check | radio | combo | list | sign
    pub label: String,
    pub rect: [f64; 4],
    pub value_str: String,
    pub value_bool: bool,
    pub options: Vec<String>,
    pub multiline: bool,
    pub read_only: bool,
    pub max_len: usize,
}

impl FormFieldItem {
    pub fn from_json(v: &Value) -> Option<Self> {
        let id = v.get("id")?.as_str()?.to_string();
        let kind = v.get("type")?.as_str()?.to_string();
        let page = v.get("page").and_then(Value::as_u64).unwrap_or(0) as usize;
        let rect = parse_box(v.get("box"))?;
        let val = v.get("value");
        let value_bool = val.and_then(Value::as_bool).unwrap_or(false);
        let value_str = val.and_then(Value::as_str).unwrap_or("").to_string();
        let options = v
            .get("options")
            .and_then(Value::as_array)
            .map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect())
            .unwrap_or_default();
        Some(Self {
            id,
            page,
            kind,
            label: v.get("label").and_then(Value::as_str).unwrap_or("").to_string(),
            rect,
            value_str,
            value_bool,
            options,
            multiline: v.get("multiline").and_then(Value::as_bool).unwrap_or(false),
            read_only: v.get("readOnly").and_then(Value::as_bool).unwrap_or(false),
            max_len: v.get("max").and_then(Value::as_u64).unwrap_or(0) as usize,
        })
    }
}

#[derive(Debug, Clone)]
pub struct LinkItem {
    pub rect: [f64; 4],
    pub page: Option<usize>,
    pub y: f64,
    pub url: String,
}

impl LinkItem {
    pub fn from_json(v: &Value) -> Option<Self> {
        let rect = parse_box(v.get("box"))?;
        Some(Self {
            rect,
            page: v.get("page").and_then(Value::as_u64).map(|p| p as usize),
            y: v.get("y").and_then(Value::as_f64).unwrap_or(0.0),
            url: v.get("url").and_then(Value::as_str).unwrap_or("").to_string(),
        })
    }
}

#[derive(Debug, Clone)]
pub struct SearchHit {
    pub page: Option<usize>,
    pub boxes: Vec<[f64; 4]>,
    pub sheet: Option<usize>,
    pub row: usize,
    pub col: usize,
}

impl SearchHit {
    pub fn from_json(v: &Value) -> Self {
        let boxes = v
            .get("boxes")
            .and_then(Value::as_array)
            .map(|a| a.iter().filter_map(|x| parse_box(Some(x))).collect())
            .unwrap_or_default();
        Self {
            page: v.get("page").and_then(Value::as_u64).map(|n| n as usize),
            boxes,
            sheet: v.get("sheet").and_then(Value::as_u64).map(|n| n as usize),
            row: v.get("row").and_then(Value::as_u64).unwrap_or(0) as usize,
            col: v.get("col").and_then(Value::as_u64).unwrap_or(0) as usize,
        }
    }
}

pub fn parse_box(v: Option<&Value>) -> Option<[f64; 4]> {
    let a = v?.as_array()?;
    if a.len() != 4 {
        return None;
    }
    Some([a[0].as_f64()?, a[1].as_f64()?, a[2].as_f64()?, a[3].as_f64()?])
}

#[derive(Debug, Clone)]
pub struct TextLine {
    pub start: usize,
    pub end: usize,
    pub x0: f64,
    pub x1: f64,
    pub y0: f64,
    pub y1: f64,
}

#[derive(Debug, Clone, Default)]
pub struct PageText {
    pub chars: Vec<char>,
    pub boxes: Vec<i32>,
    pub lines: Vec<TextLine>,
}

impl PageText {
    pub fn build(text: &str, boxes: Vec<i32>) -> Self {
        let chars: Vec<char> = text.chars().collect();
        let mut lines: Vec<TextLine> = Vec::new();
        for (i, &ch) in chars.iter().enumerate() {
            if i * 4 + 3 >= boxes.len() {
                break;
            }
            let x = boxes[4 * i] as f64 / 1e4;
            let y = boxes[4 * i + 1] as f64 / 1e4;
            let w = boxes[4 * i + 2] as f64 / 1e4;
            let h = boxes[4 * i + 3] as f64 / 1e4;
            if ch == '\n' || ch == '\r' {
                if let Some(cur) = lines.last_mut() {
                    cur.end = i + 1;
                }
                lines.push(TextLine { start: i + 1, end: i + 1, x0: 0.0, x1: 0.0, y0: -9.0, y1: -9.0 });
                continue;
            }
            if !(w > 0.0 && h > 0.0) {
                if let Some(cur) = lines.last_mut() && cur.y0 >= 0.0 {
                    cur.end = i + 1;
                }
                continue;
            }
            let mid = y + h * 0.5;
            let need_new = match lines.last() {
                None => true,
                Some(cur) => cur.y0 < 0.0 || mid < cur.y0 || mid > cur.y1 || x < cur.x1 - 0.2,
            };
            if need_new {
                if let Some(last) = lines.last() && last.y0 < 0.0 {
                    lines.pop();
                }
                lines.push(TextLine { start: i, end: i + 1, x0: x, x1: x + w, y0: y, y1: y + h });
            } else if let Some(cur) = lines.last_mut() {
                cur.end = i + 1;
                cur.x0 = cur.x0.min(x);
                cur.x1 = cur.x1.max(x + w);
                cur.y0 = cur.y0.min(y);
                cur.y1 = cur.y1.max(y + h);
            }
        }
        lines.retain(|l| l.y0 >= 0.0);
        Self { chars, boxes, lines }
    }

    pub fn char_at(&self, x: f64, y: f64, near: bool) -> Option<usize> {
        if self.lines.is_empty() {
            return None;
        }
        let mut best: Option<&TextLine> = None;
        let mut far = 1e9f64;
        for l in &self.lines {
            let dy = if y < l.y0 { l.y0 - y } else if y > l.y1 { y - l.y1 } else { 0.0 };
            let dx = if x < l.x0 { l.x0 - x } else if x > l.x1 { x - l.x1 } else { 0.0 };
            let d = dy * 3.0 + dx;
            if d < far {
                far = d;
                best = Some(l);
            }
        }
        if !near && far > 0.004 {
            return None;
        }
        let line = best?;
        for i in line.start..line.end {
            if i * 4 + 2 >= self.boxes.len() { break; }
            let bx = self.boxes[4 * i] as f64 / 1e4;
            let bw = self.boxes[4 * i + 2] as f64 / 1e4;
            if bw > 0.0 && x < bx + bw * 0.5 {
                return Some(i);
            }
        }
        let mut e = line.end;
        while e > line.start && matches!(self.chars.get(e - 1), Some('\r' | '\n')) {
            e -= 1;
        }
        Some(e)
    }

    pub fn word_at(&self, idx: usize) -> (usize, usize) {
        let is_word = |c: char| c.is_alphanumeric() || matches!(c, '_' | '\'' | '’' | '-');
        let mut a = idx.min(self.chars.len());
        let mut b = a;
        while a > 0 && is_word(self.chars[a - 1]) { a -= 1; }
        while b < self.chars.len() && is_word(self.chars[b]) { b += 1; }
        (a, b)
    }

    pub fn line_at(&self, idx: usize) -> (usize, usize) {
        self.lines
            .iter()
            .find(|l| idx >= l.start && idx <= l.end)
            .map_or((idx, idx), |l| (l.start, l.end))
    }

    pub fn boxes_of(&self, a: usize, b: usize) -> Vec<[f64; 4]> {
        let mut out = Vec::new();
        for l in &self.lines {
            let s = a.max(l.start);
            let e = b.min(l.end);
            if s >= e { continue; }
            let mut x0 = 9.0f64;
            let mut x1 = -9.0f64;
            for i in s..e {
                if i * 4 + 2 >= self.boxes.len() { break; }
                let w = self.boxes[4 * i + 2];
                if w > 0 {
                    x0 = x0.min(self.boxes[4 * i] as f64 / 1e4);
                    x1 = x1.max((self.boxes[4 * i] + w) as f64 / 1e4);
                }
            }
            if x1 > x0 {
                out.push([x0, l.y0, x1 - x0, l.y1 - l.y0]);
            }
        }
        out
    }

    pub fn slice_text(&self, a: usize, b: usize) -> String {
        let s = a.min(self.chars.len());
        let e = b.min(self.chars.len());
        if s >= e { return String::new(); }
        self.chars[s..e].iter().collect()
    }
}

#[derive(Debug, Clone, Default)]
pub struct CellData {
    pub r: usize,
    pub c: usize,
    pub text: String,
    pub formula: String,
    pub bold: bool,
    pub italic: bool,
    pub color: String,
    pub fill: String,
    pub align: String,
    pub is_num: bool,
}

impl CellData {
    pub fn from_json(v: &Value) -> Option<Self> {
        Some(Self {
            r: v.get("r")?.as_u64()? as usize,
            c: v.get("c")?.as_u64()? as usize,
            text: v.get("text").and_then(Value::as_str).unwrap_or("").to_string(),
            formula: v.get("formula").and_then(Value::as_str).unwrap_or("").to_string(),
            bold: v.get("b").and_then(Value::as_bool).unwrap_or(false),
            italic: v.get("i").and_then(Value::as_bool).unwrap_or(false),
            color: v.get("color").and_then(Value::as_str).unwrap_or("").to_string(),
            fill: v.get("fill").and_then(Value::as_str).unwrap_or("").to_string(),
            align: v.get("align").and_then(Value::as_str).unwrap_or("").to_string(),
            is_num: v.get("raw").is_some_and(Value::is_number),
        })
    }
}

#[derive(Debug, Clone, Default)]
pub struct SheetSummary {
    pub count: u64,
    pub numbers: u64,
    pub sum: f64,
    pub avg: f64,
}

pub fn format_sheet_num(n: f64) -> String {
    if (n - n.round()).abs() < 1e-9 && n.abs() < 1e15 {
        format!("{:.0}", n)
    } else {
        format!("{:.2}", n)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct SpreadRow {
    pub a: usize,
    pub b: Option<usize>,
    pub w: f64,
    pub h: f64,
    pub y: f64,
}

pub fn build_spread_rows(sizes: &[[f64; 2]], pairs: bool, cover: bool) -> Vec<SpreadRow> {
    let mut out = Vec::new();
    let mut y = 0.0;
    let mut i = 0;
    while i < sizes.len() {
        let two = pairs && !(cover && i == 0) && i + 1 < sizes.len();
        let (b, w, h) = if two {
            (Some(i + 1), sizes[i][0] + sizes[i + 1][0], sizes[i][1].max(sizes[i + 1][1]))
        } else {
            (None, sizes[i][0], sizes[i][1])
        };
        out.push(SpreadRow { a: i, b, w, h, y });
        y += h;
        i += if two { 2 } else { 1 };
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn md5_and_bmp_helpers() {
        assert_eq!(md5_hex(b""), "d41d8cd98f00b204e9800998ecf8427e");
        assert_eq!(md5_hex(b"abc"), "900150983cd24fb0d6963f7d28e17f72");
        assert_eq!(md5_hex(b"fresh"), "76010858c8362d7302ef5f9436aa6639");
        let rows = build_spread_rows(&[[600.0, 800.0], [600.0, 800.0], [600.0, 800.0]], true, true);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].b, None);
        assert_eq!(rows[1].b, Some(2));
    }

    #[test]
    fn page_text_char_and_word_selection() {
        let pt = PageText::build(
            "hola mundo",
            vec![
                1000, 1000, 500, 200,
                1500, 1000, 500, 200,
                2000, 1000, 500, 200,
                2500, 1000, 500, 200,
                3000, 1000, 400, 200,
                3400, 1000, 500, 200,
                3900, 1000, 500, 200,
                4400, 1000, 500, 200,
                4900, 1000, 500, 200,
                5400, 1000, 500, 200,
            ],
        );
        assert_eq!(pt.lines.len(), 1);
        assert_eq!(pt.word_at(2), (0, 4));
        assert_eq!(pt.slice_text(0, 4), "hola");
        assert_eq!(pt.boxes_of(0, 4).len(), 1);
    }
}
