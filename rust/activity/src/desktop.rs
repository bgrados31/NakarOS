//! Resolving real application names and icons from `.desktop` files.
use std::{
    collections::HashMap,
    env, fs,
    path::{Path, PathBuf},
};

#[derive(Debug, Clone)]
pub struct AppInfo {
    pub id: String,
    pub name: String,
    pub icon: String,
    /// What starts it, without the places for files.
    pub exec: String,
    /// Hidden from the menu: it is a system component, not something the user opens.
    pub hidden: bool,
}

#[derive(Debug, Default)]
pub struct AppIndex {
    by_id: HashMap<String, AppInfo>,
    by_exec: HashMap<String, AppInfo>,
    by_wm: HashMap<String, AppInfo>,
}

/// Strips typical NixOS prefixes/suffixes and wrappers (`.firefox-wrapped` -> `firefox`).
/// The kernel truncates names to 15 letters: `.quickshell-wra` is also `quickshell`.
pub fn clean_binary(raw: &str) -> String {
    let base = raw.rsplit('/').next().unwrap_or(raw).trim();
    let clean = if let Some(hidden) = base.strip_prefix('.') {
        (2..="-wrapped".len())
            .rev()
            .find_map(|n| hidden.strip_suffix(&"-wrapped"[..n])) // untranslated
            .unwrap_or(hidden)
    } else {
        ["-wrapped", "-wrapper", "-bin"]
            .iter()
            .find_map(|s| base.strip_suffix(s))
            .unwrap_or(base)
    };
    clean.to_ascii_lowercase()
}

fn extract_binary_exec(exec: &str) -> Option<String> {
    for tok in exec.split_whitespace() {
        let t = tok.trim_matches('"').trim_matches('\'');
        if t.is_empty() || t.starts_with('%') || t.contains('=') {
            continue;
        }
        let base = clean_binary(t);
        if matches!(
            base.as_str(),
            "env" | "sh" | "bash" | "dash" | "flatpak" | "nix" | "sudo"
        ) {
            continue;
        }
        return Some(base);
    }
    None
}

fn read_desktop(path: &Path) -> Option<(AppInfo, Option<String>, Option<String>)> {
    let txt = fs::read_to_string(path).ok()?;
    let stem = path.file_stem()?.to_string_lossy().into_owned();
    let mut en_principal = false;
    let name = nakar_language::field_at(&txt, "Desktop Entry", "Name"); // untranslated
    let mut hidden = false;
    let mut icon = String::new();
    let mut exec = String::new();
    let mut wm = String::new();
    let mut kind = String::new();

    for raw in txt.lines() {
        let l = raw.trim();
        if l.starts_with('[') && l.ends_with(']') {
            en_principal = l == "[Desktop Entry]"; // untranslated
            continue;
        }
        if !en_principal {
            continue;
        }
        if let Some(v) = l.strip_prefix("Type=") {
            kind = v.trim().to_string();
        } else if l == "NoDisplay=true" || l == "Hidden=true" {
            hidden = true;
        } else if let Some(v) = l.strip_prefix("Icon=") {
            icon = v.trim().to_string();
        } else if let Some(v) = l.strip_prefix("Exec=") {
            exec = v.trim().to_string();
        } else if let Some(v) = l.strip_prefix("StartupWMClass=") {
            wm = v.trim().to_ascii_lowercase();
        }
    }
    if !kind.is_empty() && kind != "Application" {
        return None;
    }
    let exec_key = extract_binary_exec(&exec);
    let exec = exec
        .split_whitespace()
        .filter(|w| !(w.len() == 2 && w.starts_with('%')))
        .collect::<Vec<_>>()
        .join(" ");
    let wm_key = if wm.is_empty() { None } else { Some(wm) };
    let info = AppInfo {
        name: name.unwrap_or_else(|| stem.clone()),
        id: stem,
        icon,
        exec,
        hidden,
    };
    Some((info, exec_key, wm_key))
}

fn folders_desktop() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Ok(xdg) = env::var("XDG_DATA_DIRS") {
        for d in xdg.split(':').filter(|s| !s.is_empty()) {
            dirs.push(PathBuf::from(d).join("applications"));
        }
    }
    for fixed in [
        "/run/current-system/sw/share/applications",
        "/usr/share/applications",
        "/usr/local/share/applications",
    ] {
        let p = PathBuf::from(fixed);
        if !dirs.contains(&p) {
            dirs.push(p);
        }
    }
    if let Ok(home) = env::var("HOME") {
        dirs.push(PathBuf::from(home).join(".local/share/applications"));
    }
    if let Ok(data) = env::var("NAKAR_DATA") {
        let apps_dir = PathBuf::from(data).join("apps");
        if let Ok(rd) = fs::read_dir(apps_dir) {
            for e in rd.flatten() {
                if e.path().is_dir() {
                    dirs.push(e.path());
                }
            }
        }
    }
    dirs
}

/// The first match wins, unless it is hidden and another visible menu entry arrives.
fn put(map: &mut HashMap<String, AppInfo>, key: String, info: &AppInfo) {
    if map.get(&key).is_none_or(|ya| ya.hidden && !info.hidden) {
        map.insert(key, info.clone());
    }
}

impl AppIndex {
    /// A program of the menu by the name it has there: who it is, and what starts it.
    pub fn by_name(&self, name: &str) -> Option<(String, String)> {
        let name = name.to_lowercase();
        self.by_id
            .values()
            .filter(|i| !i.hidden && !i.exec.is_empty())
            .find(|i| i.name.to_lowercase() == name || i.id.to_lowercase() == name)
            .map(|i| (i.id.clone(), i.exec.clone()))
    }

    pub fn load() -> Self {
        Self::from(&folders_desktop())
    }

    pub fn from(folders: &[PathBuf]) -> Self {
        let mut idx = Self::default();
        for dir in folders {
            let Ok(rd) = fs::read_dir(dir) else { continue };
            for e in rd.flatten() {
                let p = e.path();
                if p.extension().is_some_and(|x| x == "desktop")
                    && let Some((info, exec_key, wm_key)) = read_desktop(&p)
                {
                    idx.by_id.insert(info.id.to_ascii_lowercase(), info.clone());
                    if let Some(wm) = wm_key {
                        put(&mut idx.by_wm, wm, &info);
                    }
                    // Do not overwrite generic "nakar" with a single sub-app
                    if let Some(ex) = exec_key.filter(|x| x != "nakar" && x != "quickshell") {
                        put(&mut idx.by_exec, ex, &info);
                    }
                }
            }
        }
        idx
    }

    /// Resolves a process to its real application if it exists in `.desktop` files or is a NakarOS app.
    pub fn resolve(
        &self,
        comm: &str,
        cmdline: &[String],
        cgroup_app: Option<&str>,
    ) -> Option<AppInfo> {
        // 1. NakarOS apps (nakar-<name>-window, quickshell .../apps/<name>/shell.qml, or nakar app <name>)
        if let Some(arg0) = cmdline.first() {
            let bin = clean_binary(arg0);
            if let Some(name_app) = bin
                .strip_prefix("nakar-")
                .and_then(|s| s.strip_suffix("-window"))
                .filter(|s| !s.is_empty())
            {
                let id = format!("org.nakar.{}", name_app.to_ascii_lowercase());
                if let Some(info) = self.by_id.get(&id) {
                    return Some(info.clone());
                }
                return Some(AppInfo {
                    id: id.clone(),
                    name: capitalize(name_app),
                    exec: String::new(),
                    icon: id,
                    hidden: false,
                });
            }
        }
        for (i, arg) in cmdline.iter().enumerate() {
            if let Some(pos) = arg.find("/apps/") {
                let rest = &arg[pos + "/apps/".len()..];
                if let Some(name_app) = rest.split('/').next().filter(|s| !s.is_empty()) {
                    let id = format!("org.nakar.{}", name_app.to_ascii_lowercase());
                    if let Some(info) = self.by_id.get(&id) {
                        return Some(info.clone());
                    }
                    return Some(AppInfo {
                        id: id.clone(),
                        name: capitalize(name_app),
                        exec: String::new(),
                        icon: id,
                        hidden: false,
                    });
                }
            }
            if arg == "app"
                && i > 0
                && clean_binary(&cmdline[0]) == "nakar"
                && let Some(name_app) = cmdline.get(i + 1)
            {
                let id = format!("org.nakar.{}", name_app.to_ascii_lowercase());
                if let Some(info) = self.by_id.get(&id) {
                    return Some(info.clone());
                }
            }
        }
        // The engine of one of them (`nakar music …`) goes with its app
        if clean_binary(comm) == "nakar"
            && let Some(sub) = cmdline.get(1)
            && let Some(info) = self.by_id.get(&format!("org.nakar.{sub}"))
        {
            return Some(info.clone());
        }

        // 2. systemd/KWin scope (e.g. app-firefox-1234.scope -> firefox)
        if let Some(cg) = cgroup_app {
            let low = cg.to_ascii_lowercase();
            if let Some(info) = self
                .by_id
                .get(&low)
                .or_else(|| self.by_wm.get(&low))
                .or_else(|| self.by_exec.get(&low))
            {
                return Some(info.clone());
            }
        }

        // 3. clean argv[0] and clean comm
        if let Some(arg0) = cmdline.first() {
            let bin = clean_binary(arg0);
            if let Some(info) = self.search_key(&bin) {
                return Some(info);
            }
        }
        let comm_clean = clean_binary(comm);
        if let Some(info) = self.search_key(&comm_clean) {
            return Some(info);
        }

        // 4. Known child processes (e.g., Web Content / Isolated Web Co -> firefox if cmdline mentions firefox)
        for arg in cmdline.iter().take(4) {
            if arg.contains("firefox")
                && let Some(info) = self.search_key("firefox")
            {
                return Some(info);
            }
            if arg.contains("chromium")
                && let Some(info) = self.search_key("chromium")
            {
                return Some(info);
            }
            if arg.contains("chrome")
                && !arg.contains("chromium")
                && let Some(info) = self.search_key("google-chrome")
            {
                return Some(info);
            }
        }
        None
    }

    fn search_key(&self, key: &str) -> Option<AppInfo> {
        if key.is_empty() {
            return None;
        }
        self.by_exec
            .get(key)
            .or_else(|| self.by_wm.get(key))
            .or_else(|| self.by_id.get(key))
            .cloned()
    }
}

pub fn capitalize(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        None => String::new(),
        Some(first) => first.to_uppercase().collect::<String>() + c.as_str(),
    }
}
