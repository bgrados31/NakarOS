//! Notifications: Do Not Disturb mode (manual and scheduled), position, lock screen, and per-app rules.
use super::*;
use std::collections::BTreeMap;

fn notif_json_path() -> PathBuf {
    config::config_dir().join("nakar/notifications.json")
}

fn notices_state_path() -> PathBuf {
    config::state_dir().join("nakar/notices")
}

fn defaults() -> V {
    json!({
        "dnd": false,
        "scheduleEnabled": false,
        "scheduleFrom": "22:00",
        "scheduleTo": "08:00",
        "dndFullscreen": true,
        "dndMirroring": true,
        "position": "topRight",
        "timeoutSec": 5,
        "showOnLock": "hidden",
        "sounds": true,
        "appRules": {},
    })
}

fn validate_hhmm(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 5
        && b[2] == b':'
        && b.iter()
            .enumerate()
            .all(|(i, x)| i == 2 || x.is_ascii_digit())
        && &s[..2] < "24"
        && &s[3..] < "60"
}

fn read_raw() -> V {
    let def = defaults();
    let mut cur = fs::read_to_string(notif_json_path())
        .ok()
        .and_then(|s| serde_json::from_str::<V>(&s).ok())
        .filter(V::is_object)
        .unwrap_or_else(|| def.clone());
    for (k, v) in def.as_object().unwrap() {
        if cur.get(k).is_none() {
            cur[k] = v.clone();
        }
    }
    // Sync with live desktop state if `$XDG_STATE_HOME/nakar/notices` exists
    if let Ok(txt) = fs::read_to_string(notices_state_path())
        && let Ok(av) = serde_json::from_str::<V>(&txt)
        && let Some(q) = av["quiet"].as_bool()
    {
        cur["dnd"] = json!(q);
    }
    cur
}

fn list_apps_notif(rules: &V) -> Vec<V> {
    let mut map: BTreeMap<String, (String, String)> = BTreeMap::new();
    let mut dirs = vec![config::data_dir().join("applications")];
    if let Ok(xdg) = env::var("XDG_DATA_DIRS") {
        for d in xdg.split(':').filter(|s| !s.is_empty()) {
            dirs.push(PathBuf::from(d).join("applications"));
        }
    }
    for dir in dirs {
        let Ok(rd) = fs::read_dir(dir) else { continue };
        for e in rd.flatten() {
            let p = e.path();
            if p.extension().is_none_or(|x| x != "desktop") {
                continue;
            }
            let Ok(txt) = fs::read_to_string(&p) else {
                continue;
            };
            let id = p
                .file_stem()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_default();
            if id.is_empty() || map.contains_key(&id) {
                continue;
            }
            let mut in_main = false;
            let name = nakar_language::field_at(&txt, "Desktop Entry", "Name"); // untranslated
            let mut icon = String::new();
            let mut no_display = false;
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
                    icon = v.trim().into();
                } else if l == "NoDisplay=true" || l == "Hidden=true" {
                    no_display = true;
                }
            }
            if let Some(name) = name.filter(|_| !no_display) {
                map.insert(id, (name, icon));
            }
        }
    }
    if let Some(obj) = rules.as_object() {
        for id in obj.keys() {
            map.entry(id.clone())
                .or_insert_with(|| (id.clone(), String::new()));
        }
    }
    let mut apps: Vec<V> = map
        .into_iter()
        .map(|(id, (name, icon))| {
            let r = &rules[&id];
            json!({
                "id": id,
                "name": name,
                "icon": icon,
                "enabled": r["enabled"].as_bool().unwrap_or(true),
                "sound": r["sound"].as_bool().unwrap_or(true),
                "onLock": r["onLock"].as_bool().unwrap_or(true),
            })
        })
        .collect();
    apps.sort_by(|a, b| {
        a["name"]
            .as_str()
            .unwrap_or("")
            .to_lowercase()
            .cmp(&b["name"].as_str().unwrap_or("").to_lowercase())
    });
    apps
}

pub fn read() -> Result<V> {
    let mut cur = read_raw();
    let def = defaults();
    let mut modified = Vec::new();
    for k in [
        "dnd",
        "scheduleEnabled",
        "scheduleFrom",
        "scheduleTo",
        "dndFullscreen",
        "dndMirroring",
        "position",
        "timeoutSec",
        "showOnLock",
        "sounds",
    ] {
        if cur[k] != def[k] {
            modified.push(k);
        }
    }
    if cur["appRules"].as_object().is_some_and(|m| !m.is_empty()) {
        modified.push("apps");
    }
    cur["apps"] = json!(list_apps_notif(&cur["appRules"]));
    cur["modified"] = json!(modified);
    Ok(cur)
}

pub fn apply(opt: &V) -> Result<V> {
    let mut cur = read_raw();

    if let Some(d) = opt["dnd"].as_bool() {
        cur["dnd"] = json!(d);
        let av_path = notices_state_path();
        let mut av = fs::read_to_string(&av_path)
            .ok()
            .and_then(|s| serde_json::from_str::<V>(&s).ok())
            .filter(V::is_object)
            .unwrap_or_else(|| json!({}));
        av["quiet"] = json!(d);
        let _ = config::write_atomic(&av_path, av.to_string().as_bytes());
    }
    if let Some(se) = opt["scheduleEnabled"].as_bool() {
        cur["scheduleEnabled"] = json!(se);
    }
    if let Some(sf) = opt["scheduleFrom"].as_str() {
        ensure!(
            validate_hhmm(sf),
            failure("input", t("Use HH:MM format for start time"))
        );
        cur["scheduleFrom"] = json!(sf);
    }
    if let Some(st) = opt["scheduleTo"].as_str() {
        ensure!(
            validate_hhmm(st),
            failure("input", t("Use HH:MM format for end time"))
        );
        cur["scheduleTo"] = json!(st);
    }
    if let Some(df) = opt["dndFullscreen"].as_bool() {
        cur["dndFullscreen"] = json!(df);
    }
    if let Some(dm) = opt["dndMirroring"].as_bool() {
        cur["dndMirroring"] = json!(dm);
    }
    if let Some(pos) = opt["position"].as_str() {
        ensure!(
            matches!(
                pos,
                "topLeft" | "topRight" | "topCenter" | "bottomRight" | "bottomLeft"
            ),
            failure("input", t("Invalid notification position"))
        );
        cur["position"] = json!(pos);
    }
    if let Some(t) = opt["timeoutSec"].as_u64() {
        cur["timeoutSec"] = json!(t.clamp(2, 20));
    }
    if let Some(sl) = opt["showOnLock"].as_str() {
        ensure!(
            matches!(sl, "full" | "hidden" | "off"),
            failure("input", t("Invalid lock screen option"))
        );
        cur["showOnLock"] = json!(sl);
    }
    if let Some(s) = opt["sounds"].as_bool() {
        cur["sounds"] = json!(s);
    }
    if let Some(app) = opt.get("app").and_then(V::as_object)
        && let Some(id) = app.get("id").and_then(V::as_str).filter(|s| !s.is_empty())
    {
        if !cur["appRules"].is_object() {
            cur["appRules"] = json!({});
        }
        let mut entry = cur["appRules"]
            .get(id)
            .cloned()
            .filter(V::is_object)
            .unwrap_or_else(|| json!({"enabled": true, "sound": true, "onLock": true}));
        for k in ["enabled", "sound", "onLock", "popup"] {
            if let Some(b) = app.get(k).and_then(V::as_bool) {
                entry[k] = json!(b);
            }
        }
        if entry["enabled"] == true
            && entry["sound"] == true
            && entry["onLock"] == true
            && entry["popup"] != false
        {
            cur["appRules"].as_object_mut().map(|m| m.remove(id));
        } else {
            cur["appRules"][id] = entry;
        }
    }

    config::write_atomic(
        &notif_json_path(),
        serde_json::to_string_pretty(&cur)?.as_bytes(),
    )?;
    let mut data = read()?;
    data["ok"] = json!(true);
    Ok(data)
}

pub fn restore() -> Result<V> {
    let def = defaults();
    config::write_atomic(
        &notif_json_path(),
        serde_json::to_string_pretty(&def)?.as_bytes(),
    )?;
    let av_path = notices_state_path();
    let _ = config::write_atomic(&av_path, b"{\"quiet\":false}");
    let mut data = read()?;
    data["ok"] = json!(true);
    Ok(data)
}
