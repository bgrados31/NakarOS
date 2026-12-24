//! Shared types, XDG paths, stable errors, and common Store utilities.
use nakar_language::t;
use serde::{Deserialize, Serialize};
use std::{
    env, fs, io,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(Debug)]
pub struct Failure(pub &'static str, pub String);

impl std::fmt::Display for Failure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.1)
    }
}
impl std::error::Error for Failure {}

pub fn failure(code: &'static str, msg: impl Into<String>) -> anyhow::Error {
    Failure(code, msg.into()).into()
}

pub fn now_secs() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64)
}

pub fn home_dir() -> PathBuf {
    env::var_os("HOME")
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/"))
}

pub fn cache_dir() -> PathBuf {
    let base = env::var_os("XDG_CACHE_HOME")
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| home_dir().join(".cache"));
    base.join("nakar/store")
}

pub fn state_dir() -> PathBuf {
    let base = env::var_os("XDG_STATE_HOME")
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| home_dir().join(".local/state"));
    base.join("nakar/store")
}

pub fn data_dir() -> PathBuf {
    let base = env::var_os("XDG_DATA_HOME")
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| home_dir().join(".local/share"));
    base.join("nakar/store")
}

pub fn xdg_data_home() -> PathBuf {
    env::var_os("XDG_DATA_HOME")
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| home_dir().join(".local/share"))
}

pub fn runtime_dir() -> PathBuf {
    let base = env::var_os("XDG_RUNTIME_DIR")
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(env::temp_dir);
    base.join("nakar")
}

pub fn flatpak_user_dir() -> PathBuf {
    env::var_os("FLATPAK_USER_DIR")
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| xdg_data_home().join("flatpak"))
}

/// Atomic write with private permissions (0600) to avoid corrupt state on power loss.
pub fn write_atomic(path: &Path, data: &[u8]) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
        let _ = fs::set_permissions(parent, fs::Permissions::from_mode(0o700));
    }
    let tmp = path.with_extension(format!("tmp.{}", std::process::id()));
    fs::write(&tmp, data)?;
    let _ = fs::set_permissions(&tmp, fs::Permissions::from_mode(0o600));
    fs::rename(&tmp, path)?;
    Ok(())
}

/// Accent-free lowercase folding, fast for Spanish and English search.
pub fn fold(s: &str) -> String {
    if s.is_ascii() {
        return s.to_ascii_lowercase();
    }
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            'á' | 'à' | 'ä' | 'â' | 'ã' | 'å' | 'Á' | 'À' | 'Ä' | 'Â' | 'Ã' | 'Å' => {
                out.push('a')
            }
            'é' | 'è' | 'ë' | 'ê' | 'É' | 'È' | 'Ë' | 'Ê' => out.push('e'),
            'í' | 'ì' | 'ï' | 'î' | 'Í' | 'Ì' | 'Ï' | 'Î' => out.push('i'),
            'ó' | 'ò' | 'ö' | 'ô' | 'õ' | 'ø' | 'Ó' | 'Ò' | 'Ö' | 'Ô' | 'Õ' | 'Ø' => {
                out.push('o')
            }
            'ú' | 'ù' | 'ü' | 'û' | 'Ú' | 'Ù' | 'Ü' | 'Û' => out.push('u'),
            'ñ' | 'Ñ' => out.push('n'),
            'ç' | 'Ç' => out.push('c'),
            'ý' | 'ÿ' | 'Ý' | 'Ÿ' => out.push('y'),
            '\u{0300}'..='\u{036f}' => {}
            _ => {
                for lc in c.to_lowercase() {
                    out.push(lc);
                }
            }
        }
    }
    out
}

pub fn clean_slug(name: &str) -> String {
    let f = fold(name);
    let mut out = String::with_capacity(f.len());
    let mut script = false;
    for b in f.bytes() {
        if b.is_ascii_alphanumeric() {
            out.push(b as char);
            script = false;
        } else if !script && !out.is_empty() {
            out.push('-');
            script = true;
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    if out.is_empty() {
        "program".into()
    } else {
        out
    }
}

/// Main catalog categories in display order.
// untranslated: from here
pub const CATEGORIES: &[(&str, &str, &str)] = &[
    ("Game", "Juegos", "gamepad"),
    ("AudioVideo", "Vídeo y sonido", "video"),
    ("Graphics", "Dibujo y diseño", "brush"),
    ("Office", "Oficina", "docs"),
    ("Network", "Internet", "globe"),
    ("Development", "Desarrollo", "code"),
    ("Education", "Estudio", "book"),
    ("Science", "Ciencia", "wand"),
    ("Utility", "Utilidades", "sliders"),
    ("System", "Sistema", "gear"),
];
// untranslated: to here

pub fn category_name(key: &str) -> &'static str {
    match key {
        "Game" => t("Games"),
        "AudioVideo" => t("Audio & video"),
        "Graphics" => t("Graphics & design"),
        "Office" => t("Office"),
        "Network" => t("Web"),
        "Development" => t("Development"),
        "Education" => t("Education"),
        "Science" => t("Science"),
        "Utility" => t("Utilities"),
        "System" => t("System"),
        _ => t("Other"),
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Capture {
    pub thumb: String,
    pub full: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub caption: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VersionNews {
    pub version: String,
    #[serde(default)]
    pub date: i64,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub notes: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgeOars {
    pub age: u8,
    pub label: String,
    #[serde(default)]
    pub reasons: Vec<String>,
}

/// Compact in-memory index entry (fast load and search < 30 ms).
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppIndex {
    pub id: String,
    pub name: String,
    pub summary: String,
    pub origin: String, // "flathub" | remoto | "nix" | "system" | "file"
    pub remote: String,
    pub category: String,
    pub categories: Vec<String>,
    pub icon: String,
    pub icon_local: String,
    #[serde(default)]
    pub cover_capture: String,
    pub developer: String,
    pub license: String,
    pub free_license: bool,
    pub verified: bool,
    #[serde(default)]
    pub verified_by: String,
    pub version: String,
    pub version_date: i64,
    #[serde(default)]
    pub age: Option<AgeOars>,
    #[serde(default)]
    pub download: u64,
    #[serde(default)]
    pub installed_bytes: u64,
    #[serde(default)]
    pub popularity: u64, // only if real data arrives; 0 = no data (not shown)
    #[serde(default)]
    pub branch: String,
    #[serde(default)]
    pub runtime: String,
    #[serde(default)]
    pub not_free: bool,
    #[serde(default)]
    pub insecure: bool,
    #[serde(default)]
    pub insecure_notice: String,
    // Pre-folded search fields to avoid repeating work on every keystroke.
    #[serde(default)]
    pub p_name: String,
    #[serde(default)]
    pub p_summary: String,
    #[serde(default)]
    pub p_kw: String,
    // Offset in `catalog-details.ndjson` to open the card in < 1 ms.
    #[serde(default)]
    pub detail_off: u64,
    #[serde(default)]
    pub detail_len: u32,
}

/// Heavy part of an app (read on demand when opening its card).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppDetailExtra {
    pub id: String,
    pub description: String,
    pub captures: Vec<Capture>,
    pub versions: Vec<VersionNews>,
    pub web: String,
    pub bugs_url: String,
    pub donate_url: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppCard {
    pub id: String,
    pub name: String,
    pub summary: String,
    pub origin: String,
    pub remote: String,
    pub category: String,
    pub name_category: String,
    pub icon: String,
    pub capture: String,
    pub developer: String,
    pub verified: bool,
    pub license: String,
    pub free_license: bool,
    pub version: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub age: Option<AgeOars>,
    pub download: u64,
    pub installed_bytes: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub popularity: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub equivalence_note: Option<String>,
    pub not_free: bool,
    pub insecure: bool,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub insecure_notice: String,
}

impl AppIndex {
    pub fn to_card(&self, note_eq: Option<String>) -> AppCard {
        AppCard {
            id: self.id.clone(),
            name: self.name.clone(),
            summary: self.summary.clone(),
            origin: self.origin.clone(),
            remote: self.remote.clone(),
            category: self.category.clone(),
            name_category: category_name(&self.category).into(),
            icon: if !self.icon_local.is_empty() {
                self.icon_local.clone()
            } else {
                self.icon.clone()
            },
            capture: self.cover_capture.clone(),
            developer: self.developer.clone(),
            verified: self.verified,
            license: self.license.clone(),
            free_license: self.free_license,
            version: self.version.clone(),
            age: self.age.clone(),
            download: self.download,
            installed_bytes: self.installed_bytes,
            popularity: (self.popularity > 0).then_some(self.popularity),
            equivalence_note: note_eq,
            not_free: self.not_free,
            insecure: self.insecure,
            insecure_notice: self.insecure_notice.clone(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInstalled {
    pub id: String,
    pub name: String,
    pub summary: String,
    pub origin: String, // "flathub" | other remote | "nix" | "system" | "file"
    pub remote: String,
    pub scope: String, // "user" | "system" | "file"
    pub version: String,
    pub icon: String,
    pub category: String,
    pub size: u64,
    pub installed_in: i64,
    pub last_usage: i64,
    pub unused: bool,
    pub days_unused: Option<i64>,
    pub guarded: bool,
    pub system_label: String,
    pub desktop: String,
    pub file_path: String,
    pub verified: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateItem {
    pub id: String,
    pub name: String,
    pub origin: String,
    pub remote: String,
    pub icon: String,
    pub current_version: String,
    pub fresh_version: String,
    pub download: u64,
    pub news: String,
    pub fresh_date: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteInfo {
    pub name: String,
    pub title: String,
    pub url: String,
    pub scope: String, // "user" | "system"
    pub disabled: bool,
    pub official: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PermissionItem {
    pub key: String,
    pub group: String, // "files" | "network" | "devices" | "system"
    pub title: String,
    pub detail: String,
    pub risk: String, // "low" | "medium" | "high" | "critical"
    pub active: bool,
    pub editable: bool,
    pub modified: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SummaryPermissions {
    pub trust: String, // "high" | "medium" | "low"
    pub label: String,
    pub summary: String,
    pub reasons: Vec<String>,
    pub items: Vec<PermissionItem>,
    pub editable: bool,
    pub has_changes: bool,
    pub available: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RequestJob {
    pub op: String, // install | remove | update | update_all | rollback | repair | file_install | file_remove | sync
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub origin: String,
    #[serde(default)]
    pub remote: String,
    #[serde(default)]
    pub icon: String,
    #[serde(default)]
    pub commit: String,
    #[serde(default)]
    pub path: String,
    #[serde(default)]
    pub delete_data: bool,
    #[serde(default)]
    pub allow_unfree: bool,
    #[serde(default)]
    pub allow_insecure: bool,
    #[serde(default)]
    pub accept_measure: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StateJob {
    pub job_id: u64,
    pub op: String,
    pub id: String,
    pub name: String,
    pub origin: String,
    pub icon: String,
    pub state: String, // "in_queue" | "ongoing" | "retrying" | "done" | "cancelled" | "error"
    pub phase: String,
    pub progress: f64,  // -1.0 indeterminado, 0.0..100.0 real
    pub speed: u64,     // bytes/s (0 if no data)
    pub remaining: u64, // seconds (0 if no data)
    pub downloaded: u64,
    pub total: u64,
    pub attempt: u8,
    pub error: String,
    pub code: String,
    pub started: i64,
    pub finished: i64,
    #[serde(default)]
    pub request_detail: Option<RequestJob>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActiveOperation {
    pub pid: u32,
    pub job_id: u64,
    pub op: String,
    pub id: String,
    pub name: String,
    pub origin: String,
    pub started: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StoreSettings {
    pub auto_update: bool,
    pub verify_daily: bool,
    pub last_check: i64,
}

impl Default for StoreSettings {
    fn default() -> Self {
        Self {
            auto_update: false,
            verify_daily: true,
            last_check: 0,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileInspection {
    pub path: String,
    pub kind: String, // flatpakref | flatpak | appimage | exe | msi | deb | rpm | desconocido
    pub supported: bool,
    pub reason: String,
    pub name: String,
    pub id: String,
    pub version: String,
    pub summary: String,
    pub icon: String,
    pub size: u64,
    pub name_remote: String,
    pub remote_url: String,
    pub fresh_remote: bool,
    pub suggested_query: String,
    pub equivalence_note: String,
    pub alternatives: Vec<AppCard>,
}
