//! Default applications (`mimeapps.list`) and autostart (`autostart`).
use super::*;
use std::{
    collections::{BTreeMap, HashMap},
    process::Command,
};

const FAMILIES: &[(&str, &[&str])] = &[
    (
        "browser",
        &[
            "x-scheme-handler/http",
            "x-scheme-handler/https",
            "text/html",
        ],
    ),
    ("mail", &["x-scheme-handler/mailto"]),
    ("music", &["audio/mpeg", "audio/flac", "audio/ogg"]),
    ("video", &["video/mp4", "video/x-matroska", "video/webm"]),
    ("photos", &["image/jpeg", "image/png", "image/webp"]),
    ("pdf", &["application/pdf"]),
    ("text", &["text/plain"]),
    (
        "packages",
        &[
            "application/zip",
            "application/x-7z-compressed",
            "application/x-tar",
            "application/gzip",
        ],
    ),
    ("folders", &["inode/directory"]),
    ("files", &["inode/directory"]),
];

struct DesktopApp {
    id: String,
    name: String,
    icon: String,
    mimes: Vec<String>,
}

fn dirs_apps() -> Vec<PathBuf> {
    let mut dirs = vec![config::data_dir().join("applications")];
    if let Ok(xdg) = env::var("XDG_DATA_DIRS") {
        for d in xdg.split(':').filter(|s| !s.is_empty()) {
            dirs.push(PathBuf::from(d).join("applications"));
        }
    }
    dirs
}

fn read_desktop_file(p: &Path) -> Option<DesktopApp> {
    let id = p.file_name()?.to_string_lossy().into_owned();
    let txt = fs::read_to_string(p).ok()?;
    let mut in_main = false;
    let name = nakar_language::field_at(&txt, "Desktop Entry", "Name")?; // untranslated
    let mut icon = String::new();
    let mut mimes = Vec::new();
    let mut hidden = false;

    for raw in txt.lines() {
        let l = raw.trim();
        if l.starts_with('[') && l.ends_with(']') {
            in_main = l == "[Desktop Entry]"; // untranslated
            continue;
        }
        if !in_main {
            continue;
        }
        if let Some(v) = l.strip_prefix("Icon=") {
            icon = v.trim().to_string();
        } else if let Some(v) = l.strip_prefix("MimeType=") {
            mimes = v
                .split(';')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(ToString::to_string)
                .collect();
        } else if let Some(v) = l.strip_prefix("Hidden=")
            && v.trim() == "true"
        {
            hidden = true;
        }
    }
    if hidden {
        return None;
    }
    Some(DesktopApp {
        id,
        name,
        icon,
        mimes,
    })
}

fn scan_apps() -> HashMap<String, DesktopApp> {
    let mut map = HashMap::new();
    for dir in dirs_apps() {
        let Ok(rd) = fs::read_dir(dir) else { continue };
        for e in rd.flatten() {
            let p = e.path();
            if p.extension().is_some_and(|x| x == "desktop")
                && let Some(app) = read_desktop_file(&p)
            {
                map.entry(app.id.clone()).or_insert(app);
            }
        }
    }
    map
}

fn mimeapps_path() -> PathBuf {
    config::config_dir().join("mimeapps.list")
}

fn search_mime_in_system(mime: &str) -> Option<String> {
    let xdg = env::var("XDG_CONFIG_DIRS").unwrap_or_else(|_| "/etc/xdg".into());
    for dir in xdg
        .split(':')
        .filter(|d| !d.is_empty())
        .map(PathBuf::from)
        .chain(dirs_apps())
    {
        let p = dir.join("mimeapps.list");
        if p.is_file()
            && let Some(v) = config::ini_get(&p, "Default Applications", mime) // untranslated
            && let Some(first) = v.split(';').find(|s| !s.trim().is_empty())
        {
            return Some(first.trim().to_string());
        }
    }
    None
}

fn default_nakar(family: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match family {
        "photos" => Some(("org.nakar.gallery.desktop", t("Gallery"), "image-x-generic")),
        "video" => Some(("org.nakar.gallery.desktop", t("Gallery"), "video-x-generic")),
        "pdf" | "text" => Some((
            "org.nakar.documents.desktop",
            t("Documents"),
            "application-pdf",
        )),
        "packages" => Some((
            "org.nakar.packages.desktop",
            t("Archives"),
            "application-zip",
        )),
        "folders" | "files" => Some(("org.nakar.files.desktop", t("Files"), "system-file-manager")),
        "music" => Some(("org.nakar.music.desktop", t("Music"), "audio-x-generic")),
        _ => None,
    }
}

pub fn defaults_read() -> Result<V> {
    let apps = scan_apps();
    let mime_file = mimeapps_path();
    let mut out = serde_json::Map::new();

    for &(family, mimes) in FAMILIES {
        let explicit = config::ini_get(&mime_file, "Default Applications", mimes[0]) // untranslated
            .unwrap_or_default()
            .split(';')
            .next()
            .unwrap_or("")
            .trim()
            .to_string();
        let mut options: Vec<V> = apps
            .values()
            .filter(|a| mimes.iter().any(|m| a.mimes.iter().any(|am| am == m)))
            .map(|a| json!({"id": a.id, "name": a.name, "icon": a.icon}))
            .collect();
        if let Some((nid, nname, nicon)) = default_nakar(family)
            && !options.iter().any(|o| o["id"].as_str() == Some(nid))
        {
            options.push(json!({"id": nid, "name": nname, "icon": nicon}));
        }
        options.sort_by(|a, b| a["name"].as_str().cmp(&b["name"].as_str()));

        let resolved = if !explicit.is_empty() {
            explicit.clone()
        } else if let Some(sys) = search_mime_in_system(mimes[0]) {
            sys
        } else if let Some((nid, _, _)) = default_nakar(family) {
            nid.to_string()
        } else {
            options
                .first()
                .and_then(|o| o["id"].as_str())
                .unwrap_or("")
                .to_string()
        };

        let (cur_name, cur_icon) = if let Some(a) = apps.get(&resolved) {
            (a.name.clone(), a.icon.clone())
        } else if let Some((_, nname, nicon)) =
            default_nakar(family).filter(|(nid, _, _)| *nid == resolved)
        {
            (nname.to_string(), nicon.to_string())
        } else if let Some(o) = options
            .iter()
            .find(|o| o["id"].as_str() == Some(resolved.as_str()))
        {
            (
                o["name"].as_str().unwrap_or(&resolved).to_string(),
                o["icon"].as_str().unwrap_or("").to_string(),
            )
        } else {
            (
                resolved.trim_end_matches(".desktop").to_string(),
                String::new(),
            )
        };

        out.insert(
            family.to_string(),
            json!({
                "current": resolved,
                "currentName": cur_name,
                "currentIcon": cur_icon,
                "options": options,
            }),
        );
    }

    let term_explicit = config::ini_get(
        &config::config_dir().join("kdeglobals"),
        "General",
        "TerminalApplication",
    )
    .unwrap_or_default();
    let term_cands = [
        "org.nakar.terminal.desktop",
        "kitty.desktop",
        "org.kde.konsole.desktop",
        "foot.desktop",
        "Alacritty.desktop",
        "alacritty.desktop",
        "org.wezfurlong.wezterm.desktop",
        "org.gnome.Console.desktop",
        "xterm.desktop",
    ];
    let mut term_opts: Vec<V> = term_cands
        .iter()
        .filter_map(|id| apps.get(*id))
        .map(|a| json!({"id": a.id, "name": a.name, "icon": a.icon}))
        .collect();
    term_opts.sort_by(|a, b| a["name"].as_str().cmp(&b["name"].as_str()));
    let term_cur = if !term_explicit.is_empty() {
        term_explicit
    } else if apps.contains_key(term_cands[0]) {
        term_cands[0].to_string()
    } else {
        term_opts
            .first()
            .and_then(|o| o["id"].as_str())
            .unwrap_or("kitty")
            .to_string()
    };
    let (term_name, term_icon) = if let Some(a) = apps.get(&term_cur) {
        (a.name.clone(), a.icon.clone())
    } else {
        (
            term_cur.trim_end_matches(".desktop").to_string(),
            "utilities-terminal".to_string(),
        )
    };
    out.insert(
        "terminal".into(),
        json!({
            "current": term_cur,
            "currentName": term_name,
            "currentIcon": term_icon,
            "options": term_opts,
        }),
    );

    Ok(json!({"defaults": out}))
}

pub fn defaults_apply(opt: &V) -> Result<V> {
    let mime_file = mimeapps_path();
    let mut edits: Vec<(&str, &str, Option<String>)> = Vec::new();
    let family = opt["class"].as_str().unwrap_or("");
    let app = opt["app"].as_str().unwrap_or("").trim();

    if family == "terminal" {
        ensure!(!app.is_empty(), failure("input", t("Missing app")));
        config::ini_patch(
            &config::config_dir().join("kdeglobals"),
            &[("General", "TerminalApplication", Some(app.to_string()))],
        )?;
        return Ok(json!({"ok": true, "class": "terminal", "app": app}));
    }

    let Some((_, mimes)) = FAMILIES.iter().find(|(c, _)| *c == family) else {
        bail!(failure("input", t("Unrecognized app category")));
    };
    ensure!(!app.is_empty(), failure("input", t("Missing app")));
    for &m in *mimes {
        edits.push(("Default Applications", m, Some(app.to_string()))); // untranslated
    }
    config::ini_patch(&mime_file, &edits)?;
    Ok(json!({"ok": true, "class": family, "app": app}))
}

pub fn open_with(opt: &V) -> Result<V> {
    let mime = opt["mime"]
        .as_str()
        .filter(|s| !s.is_empty())
        .ok_or_else(|| failure("input", t("Missing MIME type")))?;
    if let Some(app) = opt["app"].as_str().filter(|s| !s.is_empty()) {
        config::ini_patch(
            &mimeapps_path(),
            &[("Default Applications", mime, Some(app.to_string()))], // untranslated
        )?;
        return Ok(json!({"ok": true, "mime": mime, "app": app}));
    }
    let apps = scan_apps();
    let current =
        config::ini_get(&mimeapps_path(), "Default Applications", mime).unwrap_or_default(); // untranslated
    let mut options: Vec<V> = apps
        .values()
        .filter(|a| a.mimes.iter().any(|m| m == mime))
        .map(|a| json!({"id": a.id, "name": a.name, "icon": a.icon}))
        .collect();
    options.sort_by(|a, b| a["name"].as_str().cmp(&b["name"].as_str()));
    Ok(json!({"mime": mime, "current": current, "options": options}))
}

fn parse_autostart(p: &Path, system: bool) -> Option<V> {
    let id = p.file_name()?.to_string_lossy().into_owned();
    let txt = fs::read_to_string(p).ok()?;
    let mut in_main = false;
    let name = nakar_language::field_at(&txt, "Desktop Entry", "Name"); // untranslated
    let name = name.unwrap_or_default();
    let mut exec = String::new();
    let mut icon = String::new();
    let mut hidden = false;
    for raw in txt.lines() {
        let l = raw.trim();
        if l.starts_with('[') && l.ends_with(']') {
            in_main = l == "[Desktop Entry]"; // untranslated
            continue;
        }
        if !in_main {
            continue;
        }
        if let Some(v) = l.strip_prefix("Exec=") {
            exec = v.trim().to_string();
        } else if let Some(v) = l.strip_prefix("Icon=") {
            icon = v.trim().to_string();
        } else if let Some(v) = l.strip_prefix("Hidden=") {
            hidden = v.trim() == "true";
        }
    }
    let low_id = id.to_ascii_lowercase();
    let low_exec = exec.to_ascii_lowercase();
    let internal = system
        || [
            "at-spi",
            "baloo",
            "gmenudbusmenuproxy",
            "plasma",
            "kaccess",
            "kded",
            "polkit",
            "geoclue",
            "xdg-user-dirs",
            "spice-vdagent",
            "org.kde.",
            "klipper",
            "ksmserver",
            "powerdevil",
            "xembedsniproxy",
            "kalendarac",
            "akonadi",
            "orca-autostart",
        ]
        .iter()
        .any(|p| low_id.contains(p) || low_exec.contains(p));
    Some(json!({
        "id": id,
        "name": if name.is_empty() { id.trim_end_matches(".desktop").to_string() } else { name },
        "exec": exec,
        "icon": icon,
        "enabled": !hidden,
        "system": system,
        "internal": internal,
    }))
}

fn dirs_autostart_system() -> Vec<PathBuf> {
    if let Ok(d) = env::var("NAKAR_AUTOSTART_SYS") {
        return d
            .split(':')
            .filter(|s| !s.is_empty())
            .map(PathBuf::from)
            .collect();
    }
    let mut dirs = vec![PathBuf::from("/etc/xdg/autostart")];
    if let Ok(xdg) = env::var("XDG_CONFIG_DIRS") {
        for d in xdg.split(':').filter(|s| !s.is_empty()) {
            dirs.push(PathBuf::from(d).join("autostart"));
        }
    }
    dirs
}

pub fn startup_read() -> Result<V> {
    let mut items: BTreeMap<String, V> = BTreeMap::new();
    for dir in dirs_autostart_system() {
        let Ok(rd) = fs::read_dir(dir) else { continue };
        for e in rd.flatten() {
            let p = e.path();
            if p.extension().is_some_and(|x| x == "desktop")
                && let Some(item) = parse_autostart(&p, true)
            {
                items.insert(item["id"].as_str().unwrap_or("").to_string(), item);
            }
        }
    }
    let user_dir = config::config_dir().join("autostart");
    if let Ok(rd) = fs::read_dir(&user_dir) {
        for e in rd.flatten() {
            let p = e.path();
            if p.extension().is_some_and(|x| x == "desktop")
                && let Some(mut item) = parse_autostart(&p, false)
            {
                let id = item["id"].as_str().unwrap_or("").to_string();
                if let Some(sys) = items.get(&id) {
                    item["system"] = json!(true);
                    if item["name"].as_str().unwrap_or("").is_empty() {
                        item["name"] = sys["name"].clone();
                    }
                    if item["exec"].as_str().unwrap_or("").is_empty() {
                        item["exec"] = sys["exec"].clone();
                    }
                }
                items.insert(id, item);
            }
        }
    }
    Ok(json!({"items": items.into_values().collect::<Vec<_>>()}))
}

pub fn action_startup(opt: &V) -> Result<V> {
    if opt.get("add").is_none() && opt.get("id").is_none() {
        let mut r = startup_read()?;
        r["ok"] = json!(true);
        return Ok(r);
    }
    let user_dir = config::config_dir().join("autostart");
    fs::create_dir_all(&user_dir)?;

    if let Some(name) = opt["add"]["name"].as_str() {
        let exec = opt["add"]["exec"]
            .as_str()
            .filter(|s| !s.is_empty())
            .ok_or_else(|| failure("input", t("Missing command")))?;
        let safe_id: String = name
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() {
                    c.to_ascii_lowercase()
                } else {
                    '-'
                }
            })
            .collect();
        let id = format!("{}.desktop", safe_id.trim_matches('-'));
        let path = user_dir.join(&id);
        let content =
            // untranslated
            format!("[Desktop Entry]\nType=Application\nName={name}\nExec={exec}\nHidden=false\n");
        config::write_atomic(&path, content.as_bytes())?;
        return Ok(json!({"ok": true, "id": id}));
    }

    let id = opt["id"]
        .as_str()
        .filter(|s| !s.is_empty() && !s.contains('/') && !s.contains(".."))
        .ok_or_else(|| failure("input", t("Invalid startup ID")))?;
    let user_file = user_dir.join(id);
    let is_system = dirs_autostart_system().iter().any(|d| d.join(id).is_file());

    if opt["remove"] == true {
        if is_system {
            // Never deletes system entries: creates a user override with Hidden=true.
            config::ini_patch(
                &user_file,
                &[
                    ("Desktop Entry", "Type", Some("Application".into())), // untranslated
                    ("Desktop Entry", "Hidden", Some("true".into())),      // untranslated
                ],
            )?;
        } else if user_file.exists() {
            fs::remove_file(&user_file)?;
        }
        return Ok(json!({"ok": true, "id": id}));
    }

    if let Some(enabled) = opt["enabled"].as_bool() {
        if is_system && enabled && user_file.exists() {
            // If it was only a Hidden=true override, restore the system entry.
            config::ini_patch(
                &user_file,
                &[("Desktop Entry", "Hidden", Some("false".into()))], // untranslated
            )?;
        } else {
            config::ini_patch(
                &user_file,
                &[
                    ("Desktop Entry", "Type", Some("Application".into())), // untranslated
                    ("Desktop Entry", "Hidden", Some((!enabled).to_string())), // untranslated
                ],
            )?;
        }
        return Ok(json!({"ok": true, "id": id, "enabled": enabled}));
    }

    startup_read()
}

fn flatpak_bin() -> String {
    env::var("NAKAR_FLATPAK_BIN")
        .ok()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "flatpak".into())
}

fn flatpak_overrides_dir() -> PathBuf {
    config::data_dir().join("flatpak/overrides")
}

/// Catalog of Flatpak permissions explained in plain language.
fn permissions_flatpak() -> Vec<(
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
)> {
    vec![
        (
            "network",
            "shared",
            "network",
            t("Internet access"),
            t("Can access the network and internet"),
        ),
        (
            "home",
            "filesystems",
            "home",
            t("Home folder"),
            t("Can view and save files in your home folder"),
        ),
        (
            "downloads",
            "filesystems",
            "xdg-download",
            t("Downloads folder"),
            t("Can read and save files in Downloads"),
        ),
        (
            "pictures",
            "filesystems",
            "xdg-pictures",
            t("Pictures & photos"),
            t("Can access your Pictures folder"),
        ),
        (
            "sound",
            "sockets",
            "pulseaudio",
            t("Sound & microphone"),
            t("Can play audio and use the microphone"),
        ),
        (
            "camera",
            "devices",
            "all",
            t("Camera & USB devices"),
            t("Can use webcams and connected USB devices"),
        ),
        (
            "bluetooth",
            "features",
            "bluetooth",
            t("Bluetooth"),
            t("Can connect to Bluetooth accessories"),
        ),
        (
            "gpu",
            "devices",
            "dri",
            t("Graphics acceleration"),
            t("Uses the graphics card for smooth rendering"),
        ),
    ]
}

fn list_flatpaks() -> Vec<V> {
    let mut apps = Vec::new();
    let Ok(out) = Command::new(flatpak_bin())
        .args([
            "list",
            "--app",
            "--columns=application,name,version,origin,size",
        ])
        .output()
    else {
        return apps;
    };
    if !out.status.success() {
        return apps;
    }
    for line in String::from_utf8_lossy(&out.stdout).lines() {
        let parts: Vec<&str> = line.split('\t').collect();
        if parts.len() >= 2 && !parts[0].trim().is_empty() {
            let app_id = parts[0].trim().to_string();
            let has_override = flatpak_overrides_dir().join(&app_id).is_file();
            apps.push(json!({
                "id": app_id,
                "name": parts[1].trim(),
                "version": parts.get(2).copied().unwrap_or("").trim(),
                "origin": parts.get(3).copied().unwrap_or("").trim(),
                "size": parts.get(4).copied().unwrap_or("").trim(),
                "source": "flatpak",
                "removable": true,
                "modified": has_override,
            }));
        }
    }
    apps.sort_by(|a, b| a["name"].as_str().cmp(&b["name"].as_str()));
    apps
}

fn parse_context(txt: &str) -> HashMap<String, Vec<String>> {
    let mut map: HashMap<String, Vec<String>> = HashMap::new();
    let mut in_ctx = false;
    for raw in txt.lines() {
        let l = raw.trim();
        if l.starts_with('[') && l.ends_with(']') {
            in_ctx = l == "[Context]";
            continue;
        }
        if !in_ctx {
            continue;
        }
        if let Some((k, v)) = l.split_once('=') {
            let vals: Vec<String> = v
                .split(';')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(ToString::to_string)
                .collect();
            map.insert(k.trim().to_string(), vals);
        }
    }
    map
}

fn validate_app_id(id: &str) -> bool {
    !id.is_empty()
        && !id.contains('/')
        && !id.contains("..")
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
}

pub fn permissions_read(opt: &V) -> Result<V> {
    let app_id = opt["id"]
        .as_str()
        .filter(|s| validate_app_id(s))
        .ok_or_else(|| failure("input", t("Invalid Flatpak app ID")))?;

    let base_txt = Command::new(flatpak_bin())
        .args(["info", "--show-permissions", app_id])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default();
    let base = parse_context(&base_txt);

    let ov_path = flatpak_overrides_dir().join(app_id);
    let ov_txt = fs::read_to_string(&ov_path).unwrap_or_default();
    let ov = parse_context(&ov_txt);

    let mut items = Vec::new();
    let mut modified = Vec::new();
    for (key, section, token, label, description) in permissions_flatpak() {
        let default_on = base
            .get(section)
            .is_some_and(|v| v.iter().any(|x| x == token));
        let negated = format!("!{token}");
        let mut enabled = default_on;
        let mut overridden = false;
        if let Some(vals) = ov.get(section) {
            for v in vals {
                if v == token {
                    enabled = true;
                    overridden = !default_on;
                } else if v == &negated {
                    enabled = false;
                    overridden = default_on;
                }
            }
        }
        if overridden {
            modified.push(key);
        }
        items.push(json!({
            "key": key,
            "label": label,
            "description": description,
            "enabled": enabled,
            "default": default_on,
            "modified": overridden,
        }));
    }

    Ok(json!({
        "ok": true,
        "id": app_id,
        "permissions": items,
        "modified": modified,
    }))
}

pub fn permissions_apply(opt: &V) -> Result<V> {
    let app_id = opt["id"]
        .as_str()
        .filter(|s| validate_app_id(s))
        .ok_or_else(|| failure("input", t("Invalid Flatpak app ID")))?;

    let ov_path = flatpak_overrides_dir().join(app_id);
    if opt["reset"] == true {
        if ov_path.exists() {
            fs::remove_file(&ov_path)?;
        }
        return permissions_read(&json!({"id": app_id}));
    }

    let key = opt["key"]
        .as_str()
        .ok_or_else(|| failure("input", t("Specify which permission to change")))?;
    let enabled = opt["enabled"].as_bool().ok_or_else(|| {
        failure(
            "input",
            t("Specify whether to allow or block the permission"),
        )
    })?;
    let Some((_, section, token, _, _)) = permissions_flatpak().into_iter().find(|p| p.0 == key)
    else {
        bail!(failure("input", t("Unrecognized permission")));
    };

    let existing = config::ini_get(&ov_path, "Context", section).unwrap_or_default();
    let negated = format!("!{token}");
    let mut vals: Vec<String> = existing
        .split(';')
        .map(str::trim)
        .filter(|s| !s.is_empty() && *s != token && *s != negated)
        .map(ToString::to_string)
        .collect();
    vals.push(if enabled { token.to_string() } else { negated });
    let joined = format!("{};", vals.join(";"));
    config::ini_patch(&ov_path, &[("Context", section, Some(joined))])?;

    permissions_read(&json!({"id": app_id}))
}

pub fn remove(opt: &V) -> Result<V> {
    ensure!(
        opt["confirm"] == true,
        failure("input", t("Confirmation is required to remove the app"))
    );
    let id = opt["id"]
        .as_str()
        .filter(|s| validate_app_id(s))
        .ok_or_else(|| failure("input", t("Invalid app ID")))?;
    let source = opt["source"].as_str().unwrap_or("flatpak");

    if source == "flatpak" {
        let out = Command::new(flatpak_bin())
            .args(["uninstall", "-y", id])
            .output()
            .map_err(|_| failure("tool", t("Flatpak is not available")))?;
        ensure!(
            out.status.success(),
            failure("apply", t("Could not uninstall Flatpak app"))
        );
        let ov_path = flatpak_overrides_dir().join(id);
        if ov_path.exists() {
            let _ = fs::remove_file(ov_path);
        }
    } else {
        let user_desktop = config::data_dir().join("applications").join(id);
        ensure!(
            user_desktop.is_file(),
            failure(
                "managed",
                t("System apps are removed from the system configuration")
            )
        );
        fs::remove_file(&user_desktop)?;
    }

    let mut data = read()?;
    data["ok"] = json!(true);
    Ok(data)
}

pub fn read() -> Result<V> {
    let mut r = defaults_read()?;
    let autostart = startup_read()?["items"].clone();
    let flatpaks = list_flatpaks();
    let mut modified = Vec::new();
    if mimeapps_path().is_file() {
        modified.push("defaults");
    }
    if flatpaks.iter().any(|f| f["modified"] == true) {
        modified.push("flatpaks");
    }
    r["autostart"] = autostart;
    r["flatpaks"] = json!(flatpaks);
    r["modified"] = json!(modified);
    Ok(r)
}

pub fn restore() -> Result<V> {
    let mime = mimeapps_path();
    if mime.is_file() {
        let _ = fs::remove_file(&mime);
    }
    let mut data = read()?;
    data["ok"] = json!(true);
    Ok(data)
}
