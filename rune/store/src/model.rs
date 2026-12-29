//! Data models, embedded starter collections, category/sort/filter definitions,
//! and Blood-backed formatting helpers for Rune Store.
use chrono::{Datelike, Local, TimeZone};
use nakar_kit::{
    blood,
    words::{fill, say},
};
use rune::Color;
use serde_json::{Value, json};
use std::{env, path::Path};

pub const CATEGORIES: &[(&str, &str)] = &[
    // untranslated: from here
    ("all", "grid"),
    ("Game", "gamepad"),
    ("AudioVideo", "video"),
    ("Graphics", "brush"),
    ("Office", "docs"),
    ("Network", "globe"),
    ("Development", "code"),
    ("Education", "book"),
    ("Science", "wand"),
    ("Utility", "sliders"),
    ("System", "gear"),
    // untranslated: to here
];

pub fn category_name(key: &str) -> String {
    match key {
        "Game" => say("Games"), // untranslated
        "AudioVideo" => say("Audio & video"),
        "Graphics" => say("Graphics & design"),
        "Office" => say("Office"),
        "Network" => say("Web"),
        "Development" => say("Development"),
        "Education" => say("Education"),
        "Science" => say("Science"),
        "Utility" => say("Utilities"), // untranslated
        "System" => say("System"),
        _ => say("All"),
    }
}

pub fn category_heading(key: &str) -> String {
    if key == "all" { say("All apps") } else { category_name(key) }
}

pub fn cat_sort_label(id: &str) -> String {
    match id {
        "recent" => say("New arrivals"),
        "name" => say("Name A–Z"),
        _ => say("Relevance"),
    }
}

pub fn lib_filter_label(id: &str) -> String {
    match id {
        "flathub" => "Flathub".into(), // untranslated
        "nix" => "Nix".into(),         // untranslated
        "file" => say("From file"),
        "system" => "NakarOS".into(),  // untranslated
        "unused" => say("Unused"),
        _ => say("All"),
    }
}

pub fn lib_sort_label(id: &str) -> String {
    match id {
        "size" => say("Size"),
        "usage" => say("Last used"),
        "date" => say("Date"),
        _ => say("Name"),
    }
}

pub fn human_size(bytes: u64) -> String {
    if bytes == 0 {
        return String::new();
    }
    let units = ["B", "KB", "MB", "GB", "TB"]; // untranslated
    let mut v = bytes as f64;
    let mut i = 0usize;
    while v >= 1024.0 && i < units.len() - 1 {
        v /= 1024.0;
        i += 1;
    }
    if i == 0 {
        format!("{:.0} {}", v.round(), units[i])
    } else {
        format!("{v:.1} {}", units[i])
    }
}

pub fn speed_label(bps: u64) -> String {
    let h = human_size(bps);
    if h.is_empty() { String::new() } else { format!("{h}/s") } // untranslated
}

pub fn eta_label(secs: i64) -> String {
    let (mode, a, b) = blood::store_eta_parts(secs);
    match mode {
        1 => fill("%1 s left", &[&a.to_string()]),
        2 => fill("%1 min left", &[&a.to_string()]),
        3 => fill("%1 min %2 s left", &[&a.to_string(), &b.to_string()]),
        4 => fill("%1 h %2 min left", &[&a.to_string(), &b.to_string()]),
        _ => String::new(),
    }
}

pub fn date_short(secs: i64) -> String {
    if secs <= 0 {
        return String::new();
    }
    let Some(dt) = Local.timestamp_opt(secs, 0).single() else {
        return String::new();
    };
    format!("{:02}/{:02}/{}", dt.day(), dt.month(), dt.year())
}

pub fn plural(n: usize, one: String, many: String) -> String {
    if n == 1 { format!("{n} {one}") } else { format!("{n} {many}") }
}

pub fn op_verb(op: &str) -> String {
    match op {
        "install" => say("Installing"),
        "remove" => say("Uninstalling"),
        "update" | "update_all" => say("Updating"),
        "back" | "rollback" => say("Switching version"),
        "repair" => say("Repairing"),
        "file_install" => say("Installing file"),
        "file_remove" => say("Removing"),
        "synchronize" => say("Updating catalog"),
        _ => say("Working"),
    }
}

pub fn op_done(op: &str) -> String {
    match op {
        "install" => say("Installed"),
        "remove" => say("Uninstalled"),
        "update" => say("Updated"),
        "update_all" => say("All updated"),
        "back" | "rollback" => say("Version restored"),
        "repair" => say("Repair finished"),
        "file_install" => say("File installed"),
        "file_remove" => say("App removed"),
        "synchronize" => say("Catalog updated"),
        _ => say("Done"),
    }
}

pub fn origin_label(origin: &str) -> String {
    match origin {
        "" | "flathub" => "Flathub".into(), // untranslated
        "nix" => say("Nix (your profile)"),
        "system" => say("Included with NakarOS"),
        "file" => say("From file"),
        other => other.to_string(),
    }
}

pub fn short_license(lic: &str) -> String {
    if lic.is_empty() {
        return String::new();
    }
    let (kind, primary) = blood::store_short_license(lic);
    match kind {
        2 => say("Proprietary (non-free)"),
        1 => fill("%1 and others", &[&primary]),
        _ => primary,
    }
}

pub fn text_usage(last_usage: i64, days_unused: Option<i32>, unused: bool, installed_in: i64) -> String {
    match blood::store_usage_band(last_usage, days_unused, unused, installed_in) {
        0 => say("Used today"),
        1 => say("Used yesterday"),
        2 => fill("Used %1 days ago", &[&days_unused.unwrap_or(0).to_string()]),
        3 => fill("Unused for %1 days", &[&days_unused.unwrap_or(0).to_string()]),
        4 => fill("No recorded use (%1 days)", &[&days_unused.unwrap_or(0).to_string()]),
        5 => fill("Installed on %1", &[&date_short(installed_in)]),
        _ => String::new(),
    }
}

pub fn base_name(path: &str) -> String {
    let p = path.trim_end_matches('/');
    p.rsplit('/').next().unwrap_or(p).to_string()
}

pub fn xdg_dir(key: &str, fallback: &str) -> String {
    if let Ok(v) = env::var(key) && !v.is_empty() {
        return v;
    }
    let home = env::var("HOME").unwrap_or_else(|_| "/".into()); // untranslated
    format!("{home}/{fallback}")
}

pub fn hue_color(hue: usize, dark: bool) -> Color {
    match hue % 6 {
        0 => if dark { Color::srgb_u8(236, 118, 92) } else { Color::srgb_u8(216, 84, 58) },
        1 => if dark { Color::srgb_u8(78, 192, 182) } else { Color::srgb_u8(34, 148, 138) },
        2 => if dark { Color::srgb_u8(176, 142, 246) } else { Color::srgb_u8(122, 82, 210) },
        3 => if dark { Color::srgb_u8(238, 186, 84) } else { Color::srgb_u8(194, 132, 24) },
        4 => if dark { Color::srgb_u8(102, 174, 246) } else { Color::srgb_u8(42, 114, 206) },
        _ => if dark { Color::srgb_u8(116, 204, 148) } else { Color::srgb_u8(38, 152, 86) },
    }
}

pub fn accent_tone(name: &str, dark: bool, fallback: Color) -> Color {
    match name {
        "teal" => if dark { Color::srgb_u8(78, 192, 182) } else { Color::srgb_u8(28, 146, 138) },
        "violet" => if dark { Color::srgb_u8(176, 142, 246) } else { Color::srgb_u8(120, 78, 208) },
        "gold" => if dark { Color::srgb_u8(238, 186, 84) } else { Color::srgb_u8(194, 132, 24) },
        _ => fallback,
    }
}

pub fn starter_collections_json() -> Value {
    let raw: &[(&str, &str, &str, String, String, &[&str])] = &[
        (
            "windows", "home", "red", // untranslated
            say("Coming from Windows"),
            say("Everything essential to feel at home from day one"),
            &[
                "org.libreoffice.LibreOffice", "org.gimp.GIMP", "org.videolan.VLC",
                "org.mozilla.firefox", "org.mozilla.Thunderbird", "org.kde.krita",
                "org.inkscape.Inkscape", "com.obsproject.Studio",
            ],
        ),
        (
            "study", "book", "teal", // untranslated
            say("Study & take notes"),
            say("Notes, mind maps, books, citations, and flashcards"),
            &[
                "net.ankiweb.Anki", "md.obsidian.Obsidian", "org.zotero.Zotero",
                "com.github.xournalpp.xournalpp", "org.geogebra.GeoGebra", "com.calibre_ebook.calibre",
            ],
        ),
        (
            "draw", "brush", "violet", // untranslated
            say("Draw & design"),
            say("Illustration, retouching, photography, vectors, and 3D"),
            &[
                "org.kde.krita", "org.inkscape.Inkscape", "org.gimp.GIMP",
                "org.blender.Blender", "org.darktable.Darktable", "com.github.PintaProject.Pinta",
            ],
        ),
        (
            "play", "gamepad", "red", // untranslated
            say("Gaming"),
            say("Your PC libraries, mods, emulators, and voice chat with friends"),
            &[
                "com.valvesoftware.Steam", "com.heroicgameslauncher.hgl", "net.lutris.Lutris",
                "org.prismlauncher.PrismLauncher", "dev.vencord.Vesktop", "org.libretro.RetroArch",
            ],
        ),
        (
            "video", "video", "gold", // untranslated
            say("Audio & video"),
            say("Editing, recording, mixing, and conversion without watermarks"),
            &[
                "org.kde.kdenlive", "com.obsproject.Studio", "org.videolan.VLC",
                "org.audacityteam.Audacity", "fr.handbrake.ghb", "io.lmms.LMMS",
            ],
        ),
        (
            "office", "docs", "teal", // untranslated
            say("Office & productivity"),
            say("Documents, email, tasks, and files compatible with everything"),
            &[
                "org.libreoffice.LibreOffice", "org.onlyoffice.desktopeditors",
                "org.mozilla.Thunderbird", "net.cozic.joplin_desktop", "com.github.johnfactotum.Foliate",
            ],
        ),
        (
            "security", "shield", "gold", // untranslated
            say("Security & privacy"),
            say("Strong passwords, encrypted messaging, and permission control"),
            &[
                "com.bitwarden.desktop", "org.keepassxc.KeePassXC", "org.signal.Signal",
                "com.github.tchx84.Flatseal", "io.github.giantpinkrobots.flatsweep",
            ],
        ),
    ];
    Value::Array(
        raw.iter()
            .map(|(id, ic, acc, title, sub, apps)| {
                let app_arr: Vec<Value> = apps.iter().map(|a| json!({"id": a})).collect();
                json!({
                    "id": id,
                    "icon": ic,
                    "accent": acc,
                    "title": title,
                    "subtitle": sub,
                    "apps": app_arr,
                })
            })
            .collect(),
    )
}

#[derive(Debug, Clone, Default)]
pub struct AppItem {
    pub id: String,
    pub name: String,
    pub summary: String,
    pub origin: String,
    pub remote: String,
    pub icon: String,
    pub capture: String,
    pub verified: bool,
    pub not_free: bool,
    pub insecure: bool,
    pub guarded: bool,
    pub equivalence_note: String,
    pub size: u64,
    pub version: String,
    pub last_usage: i64,
    pub days_unused: Option<i32>,
    pub unused: bool,
    pub installed_in: i64,
}

impl AppItem {
    pub fn from_json(v: &Value) -> Option<Self> {
        let id = v.get("id").and_then(Value::as_str)?.to_string();
        if id.is_empty() {
            return None;
        }
        Some(Self {
            name: v.get("name").and_then(Value::as_str).unwrap_or(&id).to_string(),
            id,
            summary: v.get("summary").and_then(Value::as_str).unwrap_or("").to_string(),
            origin: v.get("origin").and_then(Value::as_str).unwrap_or("flathub").to_string(),
            remote: v.get("remote").and_then(Value::as_str).unwrap_or("flathub").to_string(),
            icon: v.get("icon").and_then(Value::as_str).unwrap_or("").to_string(),
            capture: v.get("capture").and_then(Value::as_str).unwrap_or("").to_string(),
            verified: v.get("verified").and_then(Value::as_bool).unwrap_or(false),
            not_free: v.get("notFree").and_then(Value::as_bool).unwrap_or(false),
            insecure: v.get("insecure").and_then(Value::as_bool).unwrap_or(false),
            guarded: v.get("guarded").and_then(Value::as_bool).unwrap_or(false),
            equivalence_note: v.get("equivalenceNote").and_then(Value::as_str).unwrap_or("").to_string(),
            size: v.get("size").and_then(Value::as_u64).unwrap_or(0),
            version: v.get("version").and_then(Value::as_str).unwrap_or("").to_string(),
            last_usage: v.get("lastUsage").and_then(Value::as_i64).unwrap_or(0),
            days_unused: v.get("daysUnused").and_then(Value::as_i64).map(|x| x as i32),
            unused: v.get("unused").and_then(Value::as_bool).unwrap_or(false),
            installed_in: v.get("installedIn").and_then(Value::as_i64).unwrap_or(0),
        })
    }
}

#[derive(Debug, Clone)]
pub struct CollectionItem {
    pub id: String,
    pub title: String,
    pub subtitle: String,
    pub icon: String,
    pub accent: String,
    pub items: Vec<AppItem>,
}

impl CollectionItem {
    pub fn from_json(v: &Value) -> Option<Self> {
        let id = v.get("id").and_then(Value::as_str)?.to_string();
        Some(Self {
            id,
            title: v.get("title").and_then(Value::as_str).unwrap_or("").to_string(),
            subtitle: v.get("subtitle").and_then(Value::as_str).unwrap_or("").to_string(),
            icon: v.get("icon").and_then(Value::as_str).unwrap_or("app").to_string(),
            accent: v.get("accent").and_then(Value::as_str).unwrap_or("red").to_string(),
            items: v
                .get("items")
                .and_then(Value::as_array)
                .map(|a| a.iter().filter_map(AppItem::from_json).collect())
                .unwrap_or_default(),
        })
    }
}

#[derive(Debug, Clone)]
pub struct CategoryCount {
    pub key: String,
    pub name: String,
    pub icon: String,
    pub total: usize,
}

#[derive(Debug, Clone, Default)]
pub struct HomeData {
    pub featured: Vec<AppItem>,
    pub collections: Vec<CollectionItem>,
    pub popular: Vec<AppItem>,
    pub categories: Vec<CategoryCount>,
    pub offline: bool,
}

impl HomeData {
    pub fn from_json(v: &Value) -> Self {
        Self {
            featured: v
                .get("featured")
                .and_then(Value::as_array)
                .map(|a| a.iter().filter_map(AppItem::from_json).collect())
                .unwrap_or_default(),
            collections: v
                .get("collections")
                .and_then(Value::as_array)
                .map(|a| a.iter().filter_map(CollectionItem::from_json).collect())
                .unwrap_or_default(),
            popular: v
                .get("popular")
                .and_then(Value::as_array)
                .map(|a| a.iter().filter_map(AppItem::from_json).collect())
                .unwrap_or_default(),
            categories: v
                .get("categories")
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .filter_map(|c| {
                            let key = c.get("key").and_then(Value::as_str)?.to_string();
                            let total = c.get("total").and_then(Value::as_u64).unwrap_or(0) as usize;
                            let ic = CATEGORIES
                                .iter()
                                .find(|(k, _)| *k == key)
                                .map_or("grid", |(_, i)| *i)
                                .to_string();
                            Some(CategoryCount { name: category_name(&key), key, icon: ic, total })
                        })
                        .collect()
                })
                .unwrap_or_default(),
            offline: v.get("offline").and_then(Value::as_bool).unwrap_or(false),
        }
    }
}

#[derive(Debug, Clone)]
pub struct ShotItem {
    pub thumb: String,
    pub full: String,
    pub caption: String,
}

#[derive(Debug, Clone)]
pub struct VersionNote {
    pub version: String,
    pub date: i64,
    pub notes: String,
}

#[derive(Debug, Clone)]
pub struct PermItem {
    pub key: String,
    pub title: String,
    pub detail: String,
    pub active: bool,
    pub editable: bool,
}

#[derive(Debug, Clone, Default)]
pub struct PermissionsData {
    pub available: bool,
    pub trust: String,
    pub label: String,
    pub summary: String,
    pub editable: bool,
    pub has_changes: bool,
    pub items: Vec<PermItem>,
}

impl PermissionsData {
    pub fn from_json(v: &Value) -> Self {
        Self {
            available: v.get("available").and_then(Value::as_bool).unwrap_or(false),
            trust: v.get("trust").and_then(Value::as_str).unwrap_or("").to_string(),
            label: v.get("label").and_then(Value::as_str).unwrap_or("").to_string(),
            summary: v.get("summary").and_then(Value::as_str).unwrap_or("").to_string(),
            editable: v.get("editable").and_then(Value::as_bool).unwrap_or(false),
            has_changes: v.get("hasChanges").and_then(Value::as_bool).unwrap_or(false),
            items: v
                .get("items")
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .map(|p| PermItem {
                            key: p.get("key").and_then(Value::as_str).unwrap_or("").to_string(),
                            title: p.get("title").and_then(Value::as_str).unwrap_or("").to_string(),
                            detail: p.get("detail").and_then(Value::as_str).unwrap_or("").to_string(),
                            active: p.get("active").and_then(Value::as_bool).unwrap_or(false),
                            editable: p.get("editable").and_then(Value::as_bool).unwrap_or(false),
                        })
                        .collect()
                })
                .unwrap_or_default(),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct AppDetail {
    pub item: AppItem,
    pub developer: String,
    pub description: String,
    pub version: String,
    pub age_label: String,
    pub installed_bytes: u64,
    pub download: u64,
    pub popularity: u64,
    pub license: String,
    pub web: String,
    pub donate_url: String,
    pub bugs_url: String,
    pub runtime_eol: bool,
    pub insecure_notice: String,
    pub installed: Option<AppItem>,
    pub captures: Vec<ShotItem>,
    pub versions: Vec<VersionNote>,
    pub permissions: Option<PermissionsData>,
    pub similar: Vec<AppItem>,
}

impl AppDetail {
    pub fn from_json(v: &Value) -> Option<Self> {
        let item = AppItem::from_json(v)?;
        Some(Self {
            item,
            developer: v.get("developer").and_then(Value::as_str).unwrap_or("").to_string(),
            description: v.get("description").and_then(Value::as_str).unwrap_or("").to_string(),
            version: v.get("version").and_then(Value::as_str).unwrap_or("").to_string(),
            age_label: v.get("age").and_then(|a| a.get("label")).and_then(Value::as_str).unwrap_or("").to_string(),
            installed_bytes: v.get("installedBytes").and_then(Value::as_u64).unwrap_or(0),
            download: v.get("download").and_then(Value::as_u64).unwrap_or(0),
            popularity: v.get("popularity").and_then(Value::as_u64).unwrap_or(0),
            license: v.get("license").and_then(Value::as_str).unwrap_or("").to_string(),
            web: v.get("web").and_then(Value::as_str).unwrap_or("").to_string(),
            donate_url: v.get("donateUrl").and_then(Value::as_str).unwrap_or("").to_string(),
            bugs_url: v.get("bugsUrl").and_then(Value::as_str).unwrap_or("").to_string(),
            runtime_eol: v.get("runtimeEol").and_then(Value::as_bool).unwrap_or(false),
            insecure_notice: v.get("insecureNotice").and_then(Value::as_str).unwrap_or("").to_string(),
            installed: v.get("installed").and_then(AppItem::from_json),
            captures: v
                .get("captures")
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .map(|s| ShotItem {
                            thumb: s.get("thumb").and_then(Value::as_str).unwrap_or("").to_string(),
                            full: s.get("full").and_then(Value::as_str).unwrap_or("").to_string(),
                            caption: s.get("caption").and_then(Value::as_str).unwrap_or("").to_string(),
                        })
                        .collect()
                })
                .unwrap_or_default(),
            versions: v
                .get("versions")
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .map(|ver| VersionNote {
                            version: ver.get("version").and_then(Value::as_str).unwrap_or("").to_string(),
                            date: ver.get("date").and_then(Value::as_i64).unwrap_or(0),
                            notes: ver.get("notes").and_then(Value::as_str).unwrap_or("").to_string(),
                        })
                        .collect()
                })
                .unwrap_or_default(),
            permissions: v.get("permissions").map(PermissionsData::from_json),
            similar: v
                .get("similar")
                .and_then(Value::as_array)
                .map(|a| a.iter().filter_map(AppItem::from_json).collect())
                .unwrap_or_default(),
        })
    }
}

#[derive(Debug, Clone, Default)]
pub struct UpdateItem {
    pub id: String,
    pub name: String,
    pub icon: String,
    pub origin: String,
    pub current_version: String,
    pub fresh_version: String,
    pub download: u64,
    pub news: String,
}

impl UpdateItem {
    pub fn from_json(v: &Value) -> Option<Self> {
        let id = v.get("id").and_then(Value::as_str)?.to_string();
        Some(Self {
            name: v.get("name").and_then(Value::as_str).unwrap_or(&id).to_string(),
            id,
            icon: v.get("icon").and_then(Value::as_str).unwrap_or("").to_string(),
            origin: v.get("origin").and_then(Value::as_str).unwrap_or("flathub").to_string(),
            current_version: v.get("currentVersion").and_then(Value::as_str).unwrap_or("").to_string(),
            fresh_version: v.get("freshVersion").and_then(Value::as_str).unwrap_or("").to_string(),
            download: v.get("download").and_then(Value::as_u64).unwrap_or(0),
            news: v.get("news").and_then(Value::as_str).unwrap_or("").to_string(),
        })
    }
}

#[derive(Debug, Clone, Default)]
pub struct JobItem {
    pub job_id: u64,
    pub id: String,
    pub name: String,
    pub icon: String,
    pub op: String,
    pub state: String,
    pub progress: f64,
    pub speed: u64,
    pub remaining: i64,
    pub error: String,
    pub can_retry: bool,
}

impl JobItem {
    pub fn from_json(v: &Value) -> Self {
        Self {
            job_id: v.get("jobId").and_then(Value::as_u64).unwrap_or(0),
            id: v.get("id").and_then(Value::as_str).unwrap_or("").to_string(),
            name: v.get("name").and_then(Value::as_str).unwrap_or("").to_string(),
            icon: v.get("icon").and_then(Value::as_str).unwrap_or("").to_string(),
            op: v.get("op").and_then(Value::as_str).unwrap_or("").to_string(),
            state: v.get("state").and_then(Value::as_str).unwrap_or("").to_string(),
            progress: v.get("progress").and_then(Value::as_f64).unwrap_or(-1.0),
            speed: v.get("speed").and_then(Value::as_u64).unwrap_or(0),
            remaining: v.get("remaining").and_then(Value::as_i64).unwrap_or(0),
            error: v.get("error").and_then(Value::as_str).unwrap_or("").to_string(),
            can_retry: v.get("requestDetail").is_some_and(|x| !x.is_null()),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct QueueData {
    pub current: Option<JobItem>,
    pub pendings: Vec<JobItem>,
    pub history: Vec<JobItem>,
}

impl QueueData {
    pub fn from_json(v: &Value) -> Self {
        Self {
            current: v.get("current").filter(|x| x.is_object()).map(JobItem::from_json),
            pendings: v
                .get("pendings")
                .and_then(Value::as_array)
                .map(|a| a.iter().map(JobItem::from_json).collect())
                .unwrap_or_default(),
            history: v
                .get("history")
                .and_then(Value::as_array)
                .map(|a| a.iter().map(JobItem::from_json).collect())
                .unwrap_or_default(),
        }
    }

    pub fn active_count(&self) -> usize {
        usize::from(self.current.is_some()) + self.pendings.len()
    }
}

#[derive(Debug, Clone)]
pub struct RemoteItem {
    pub name: String,
    pub title: String,
    pub url: String,
    pub scope: String,
    pub disabled: bool,
}

impl RemoteItem {
    pub fn from_json(v: &Value) -> Self {
        let name = v.get("name").and_then(Value::as_str).unwrap_or("").to_string();
        Self {
            title: v.get("title").and_then(Value::as_str).filter(|s| !s.is_empty()).unwrap_or(&name).to_string(),
            name,
            url: v.get("url").and_then(Value::as_str).unwrap_or("").to_string(),
            scope: v.get("scope").and_then(Value::as_str).unwrap_or("user").to_string(),
            disabled: v.get("disabled").and_then(Value::as_bool).unwrap_or(false),
        }
    }
}

#[derive(Debug, Clone)]
pub struct VersionCommit {
    pub commit: String,
    pub subject: String,
    pub date: String,
}

#[derive(Debug, Clone, Default)]
pub struct EquivalenceInfo {
    pub title: String,
    pub explanation: String,
    pub included_app: String,
    pub name_included: String,
}

#[derive(Debug, Clone, Default)]
pub struct SearchResult {
    pub corrected: String,
    pub equivalence: Option<EquivalenceInfo>,
    pub items: Vec<AppItem>,
    pub total: usize,
}

impl SearchResult {
    pub fn from_json(v: &Value) -> Self {
        let equivalence = v.get("equivalence").filter(|x| x.is_object()).map(|e| EquivalenceInfo {
            title: e.get("title").and_then(Value::as_str).unwrap_or("").to_string(),
            explanation: e.get("explanation").and_then(Value::as_str).unwrap_or("").to_string(),
            included_app: e.get("includedApp").and_then(Value::as_str).unwrap_or("").to_string(),
            name_included: e.get("nameIncluded").and_then(Value::as_str).unwrap_or("").to_string(),
        });
        Self {
            corrected: v.get("corrected").and_then(Value::as_str).unwrap_or("").to_string(),
            equivalence,
            items: v
                .get("items")
                .and_then(Value::as_array)
                .map(|a| a.iter().filter_map(AppItem::from_json).collect())
                .unwrap_or_default(),
            total: v.get("total").and_then(Value::as_u64).unwrap_or(0) as usize,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct FileInspection {
    pub path: String,
    pub size: u64,
    pub supported: bool,
    pub kind: String,
    pub id: String,
    pub name: String,
    pub version: String,
    pub summary: String,
    pub icon: String,
    pub fresh_remote: bool,
    pub remote_url: String,
    pub name_remote: String,
    pub reason: String,
    pub equivalence_note: String,
    pub alternatives: Vec<AppItem>,
}

impl FileInspection {
    pub fn from_json(v: &Value) -> Self {
        Self {
            path: v.get("path").and_then(Value::as_str).unwrap_or("").to_string(),
            size: v.get("size").and_then(Value::as_u64).unwrap_or(0),
            supported: v.get("supported").and_then(Value::as_bool).unwrap_or(false),
            kind: v.get("kind").and_then(Value::as_str).unwrap_or("").to_string(),
            id: v.get("id").and_then(Value::as_str).unwrap_or("").to_string(),
            name: v.get("name").and_then(Value::as_str).unwrap_or("").to_string(),
            version: v.get("version").and_then(Value::as_str).unwrap_or("").to_string(),
            summary: v.get("summary").and_then(Value::as_str).unwrap_or("").to_string(),
            icon: v.get("icon").and_then(Value::as_str).unwrap_or("").to_string(),
            fresh_remote: v.get("freshRemote").and_then(Value::as_bool).unwrap_or(false),
            remote_url: v.get("remoteUrl").and_then(Value::as_str).unwrap_or("").to_string(),
            name_remote: v.get("nameRemote").and_then(Value::as_str).unwrap_or("").to_string(),
            reason: v.get("reason").and_then(Value::as_str).unwrap_or("").to_string(),
            equivalence_note: v.get("equivalenceNote").and_then(Value::as_str).unwrap_or("").to_string(),
            alternatives: v
                .get("alternatives")
                .and_then(Value::as_array)
                .map(|a| a.iter().filter_map(AppItem::from_json).collect())
                .unwrap_or_default(),
        }
    }
}

pub fn local_image_if_path(url: &str) -> Option<&str> {
    let clean = url.strip_prefix("file://").unwrap_or(url);
    if clean.starts_with('/') && Path::new(clean).is_file() {
        Some(clean)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_store_values_via_blood() {
        assert_eq!(human_size(0), "");
        assert_eq!(human_size(1536), "1.5 KB");
        assert_eq!(blood::store_short_num(25_400, false), "25K");
        assert!(short_license("LicenseRef-proprietary").len() > 3);
        let cols = starter_collections_json();
        assert_eq!(cols.as_array().unwrap().len(), 7);
    }

    #[test]
    fn parses_detail_and_queue_json() {
        let q = QueueData::from_json(&json!({
            "current": {"jobId": 1, "id": "org.gimp.GIMP", "name": "GIMP", "op": "install", "state": "ongoing", "progress": 50.0},
            "pendings": [{"jobId": 2, "id": "org.videolan.VLC", "name": "VLC", "op": "update", "state": "in_queue"}],
            "history": []
        }));
        assert_eq!(q.active_count(), 2);
        assert_eq!(q.current.unwrap().name, "GIMP");
    }
}
