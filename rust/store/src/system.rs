//! Computer state and programs included with NakarOS (read-only, without touching the system).
use crate::{
    model::{AppInstalled, now_secs},
    state::{DiskState, evaluate_unused},
};
use nakar_language::t;
use std::{
    collections::{HashMap, HashSet},
    env, fs,
    os::unix::fs::MetadataExt,
    path::{Path, PathBuf},
};

/// Free space in bytes on the destination where user programs are installed.
pub fn free_space(dir: &Path) -> u64 {
    if let Ok(v) = env::var("NAKAR_STORE_SPACE_FREE")
        && let Ok(n) = v.parse::<u64>()
    {
        return n;
    }
    let mut probe = dir.to_path_buf();
    while !probe.exists() {
        let Some(p) = probe.parent() else { break };
        probe = p.to_path_buf();
    }
    nakar_files::space(&probe).map_or(u64::MAX, |(avail, _)| avail)
}

/// Checks whether the current connection is metered (mobile data) via NetworkManager on D-Bus.
/// If there is no system bus (like in isolated tests), returns `false` without error.
pub fn metered_connection() -> bool {
    if let Ok(v) = env::var("NAKAR_STORE_METERED") {
        return v == "1" || v.eq_ignore_ascii_case("true");
    }
    if env::var("DBUS_SYSTEM_BUS_ADDRESS").is_ok_and(|a| a.contains("/nonexistent")) {
        return false;
    }
    let Ok(conn) = zbus::blocking::Connection::system() else {
        return false;
    };
    let Ok(proxy) = zbus::blocking::Proxy::new(
        &conn,
        "org.freedesktop.NetworkManager",
        "/org/freedesktop/NetworkManager",
        "org.freedesktop.NetworkManager",
    ) else {
        return false;
    };
    // 1 = Yes, 3 = GuessYes in the NetworkManager API
    matches!(proxy.get_property::<u32>("Metered"), Ok(1 | 3))
}

/// Checks whether the computer is plugged in (for automatic updates).
pub fn is_plugged() -> bool {
    if let Ok(v) = env::var("NAKAR_STORE_AC") {
        return v == "1" || v.eq_ignore_ascii_case("true");
    }
    let ps = Path::new("/sys/class/power_supply");
    let Ok(rd) = fs::read_dir(ps) else {
        return true; // desktop without battery
    };
    let mut has_battery = false;
    for e in rd.flatten() {
        let p = e.path();
        let kind = fs::read_to_string(p.join("type")).unwrap_or_default();
        let t = kind.trim();
        if t.eq_ignore_ascii_case("Battery") {
            has_battery = true;
            let st = fs::read_to_string(p.join("status")).unwrap_or_default();
            // untranslated: from here
            if matches!(st.trim(), "Charging" | "Full" | "Not charging") {
                // untranslated: to here
                return true;
            }
        } else if t.eq_ignore_ascii_case("Mains") || t.eq_ignore_ascii_case("USB") {
            let on = fs::read_to_string(p.join("online")).unwrap_or_default();
            if on.trim() == "1" {
                return true;
            }
        }
    }
    !has_battery
}

#[derive(Default)]
struct DesktopMini {
    name: String,
    summary: String,
    icon: String,
    category: String,
    hidden: bool,
    executable: String,
}

fn read_desktop(path: &Path) -> Option<DesktopMini> {
    let txt = fs::read_to_string(path).ok()?;
    let mut en_entry = false;
    let mut map: HashMap<String, String> = HashMap::new();
    for raw in txt.lines() {
        let l = raw.trim();
        if l.is_empty() || l.starts_with('#') {
            continue;
        }
        if l.starts_with('[') && l.ends_with(']') {
            en_entry = l == "[Desktop Entry]"; // untranslated
            continue;
        }
        if !en_entry {
            continue;
        }
        if let Some((k, v)) = l.split_once('=') {
            map.insert(k.trim().to_string(), v.trim().to_string());
        }
    }
    if map.get("Type").map(String::as_str) != Some("Application") {
        return None;
    }
    let hidden = map.get("NoDisplay").is_some_and(|v| v == "true")
        || map.get("Hidden").is_some_and(|v| v == "true");
    let lang = crate::catalog::user_locale();
    let pick = |k: &str| -> String {
        map.get(&format!("{k}[{lang}]"))
            .or_else(|| {
                if lang == "es" {
                    map.get(&format!("{k}[es_ES]"))
                } else {
                    None
                }
            })
            .or_else(|| map.get(k))
            .cloned()
            .unwrap_or_default()
    };
    let name = pick("Name");
    if name.is_empty() {
        return None;
    }
    let cats = map.get("Categories").cloned().unwrap_or_default();
    let category = cats
        .split(';')
        .find(|c| {
            matches!(
                *c,
                "Game"
                    | "AudioVideo"
                    | "Graphics"
                    | "Office"
                    | "Network"
                    | "Development"
                    | "Education"
                    | "Science"
                    | "Utility"
                    | "System"
            )
        })
        .unwrap_or("System")
        .to_string();
    Some(DesktopMini {
        name,
        summary: pick("Comment"),
        icon: map.get("Icon").cloned().unwrap_or_default(),
        category,
        hidden,
        executable: map.get("Exec").cloned().unwrap_or_default(),
    })
}

/// Lists programs included with the system (NakarOS / NixOS). Never uninstalled here.
pub fn system_programs(state: &DiskState) -> Vec<AppInstalled> {
    let mut folders: Vec<PathBuf> = Vec::new();
    if let Ok(v) = env::var("NAKAR_STORE_SYSTEM_APPS") {
        for p in v.split(':').filter(|s| !s.is_empty()) {
            folders.push(PathBuf::from(p));
        }
    } else if env::var("NAKAR_STORE_WITHOUT_SYSTEM").ok().as_deref() != Some("1") {
        if let Ok(d) = env::var("NAKAR_DATA") {
            let apps_dir = PathBuf::from(d).join("apps");
            if let Ok(rd) = fs::read_dir(&apps_dir) {
                for e in rd.flatten() {
                    if e.path().is_dir() {
                        folders.push(e.path());
                    }
                }
            }
        }
        folders.push(PathBuf::from("/run/current-system/sw/share/applications"));
    }

    let now = now_secs();
    let mut seen = HashSet::new();
    let mut output = Vec::new();

    for dir in folders {
        let Ok(rd) = fs::read_dir(&dir) else {
            continue;
        };
        for e in rd.flatten() {
            let p = e.path();
            if p.extension().and_then(|s| s.to_str()) != Some("desktop") {
                continue;
            }
            let Some(stem) = p.file_stem().and_then(|s| s.to_str()) else {
                continue;
            };
            let Some(d) = read_desktop(&p) else {
                continue;
            };
            if d.hidden || d.executable.is_empty() {
                continue;
            }
            let id = format!("system:{stem}");
            if !seen.insert(id.clone()) {
                continue;
            }
            let mtime = fs::metadata(&p).map_or(0, |m| m.mtime());
            let last = state.last_usage.get(&id).copied().unwrap_or(0);
            let (unused, days) = evaluate_unused(last, mtime, now);
            output.push(AppInstalled {
                id,
                name: d.name,
                summary: if d.summary.is_empty() {
                    t("Included with NakarOS").into()
                } else {
                    d.summary
                },
                origin: "system".into(),
                remote: "nakaros".into(),
                scope: "system".into(),
                version: String::new(),
                icon: d.icon,
                category: d.category,
                size: 0,
                installed_in: mtime,
                last_usage: last,
                unused,
                days_unused: days,
                guarded: true,
                system_label: t("Included with NakarOS").into(),
                desktop: p.to_string_lossy().into_owned(),
                file_path: String::new(),
                verified: true,
            });
        }
    }
    output.sort_by_key(|a| a.name.to_lowercase());
    output
}
