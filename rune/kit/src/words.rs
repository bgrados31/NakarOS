//! What is read on screen, in the person's language: the same files as the rest of NakarOS (languages/*.json), with the English as the key.
use serde_json::{Map, Value};
use std::{env, fs, path::PathBuf, sync::{OnceLock, RwLock}};

static TABLE: OnceLock<RwLock<Map<String, Value>>> = OnceLock::new();

fn load_for(code: &str) -> Map<String, Value> {
    let folder = env::var_os("NAKAR_LANGUAGES").map_or_else(|| PathBuf::from("/run/current-system/sw/share/nakar/languages"), PathBuf::from);
    let whole = code.split(['.', '@']).next().unwrap_or("").replace('_', "-");
    if whole == "en" || whole.starts_with("en-") || whole.is_empty() {
        return Map::new();
    }
    let short = whole.split('-').next().unwrap_or("").to_owned();
    [whole, short].iter().filter(|n| !n.is_empty())
        .find_map(|n| serde_json::from_slice(&fs::read(folder.join(format!("{n}.json"))).ok()?).ok())
        .unwrap_or_default()
}

fn table() -> &'static RwLock<Map<String, Value>> {
    TABLE.get_or_init(|| {
        let wants = ["LC_ALL", "LC_MESSAGES", "LANG"].into_iter().find_map(|v| env::var(v).ok().filter(|v| !v.is_empty())).unwrap_or_default();
        RwLock::new(load_for(&wants))
    })
}

/// Switches the active translation table at runtime (used by the Installer language step).
pub fn switch(code: &str) {
    let next = load_for(code);
    if let Ok(mut guard) = table().write() {
        *guard = next;
    }
}

/// `how` tells apart two texts that are the same in English.
pub fn said(text: &str, how: &str) -> String {
    let Ok(guard) = table().read() else { return text.to_owned(); };
    match guard.get(text) {
        Some(Value::String(s)) if !s.is_empty() => s.clone(),
        Some(Value::Object(o)) => o.get(how).or_else(|| o.get("")).and_then(Value::as_str).unwrap_or(text).to_owned(),
        _ => text.to_owned(),
    }
}
pub fn say(text: &str) -> String { said(text, "") }
/// With %1, %2… replaced.
pub fn fill(text: &str, with: &[&str]) -> String {
    let mut out = say(text);
    for (i, w) in with.iter().enumerate() { out = out.replace(&format!("%{}", i + 1), w); }
    out
}
/// Context-disambiguated `fill` (like `qsTr(text, how).arg(...)`).
pub fn fill_said(text: &str, how: &str, with: &[&str]) -> String {
    let mut out = said(text, how);
    for (i, w) in with.iter().enumerate() { out = out.replace(&format!("%{}", i + 1), w); }
    out
}
pub fn percent(v: f32) -> String { fill("%1%", &[&format!("{}", (v * 100.0).round() as i32)]) }

/// Small letters and no accents, to look inside a list.
pub fn fold(s: &str) -> String {
    s.to_lowercase().chars().map(|c| match c {
        'á' | 'à' | 'ä' | 'â' => 'a', 'é' | 'è' | 'ê' => 'e', 'í' | 'ì' => 'i', 'ó' | 'ò' | 'ö' => 'o', 'ú' | 'ù' | 'ü' => 'u', 'ñ' => 'n', _ => c,
    }).collect()
}
