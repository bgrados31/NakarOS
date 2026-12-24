//! Privacy: real per-app permissions via `org.freedesktop.impl.portal.PermissionStore`
//! (camera, microphone, and location), real input mute (`pactl`), live detection via
//! PipeWire/PulseAudio and GeoClue2, and real recent-files history control (`gtk-recent-files-enabled`).
use super::*;
use std::{
    collections::{BTreeMap, BTreeSet},
    process::Command,
};
use zbus::{
    blocking::{Connection, Proxy},
    zvariant::OwnedValue,
};

const PORTAL_DEST: &str = "org.freedesktop.impl.portal.PermissionStore";
const PORTAL_PATH: &str = "/org/freedesktop/impl/portal/PermissionStore";
const PORTAL_IFACE: &str = "org.freedesktop.impl.portal.PermissionStore";

fn gtk_settings_paths() -> [PathBuf; 2] {
    let cfg = config::config_dir();
    [
        cfg.join("gtk-3.0/settings.ini"),
        cfg.join("gtk-4.0/settings.ini"),
    ]
}

fn enabled_recent() -> bool {
    for p in gtk_settings_paths() {
        if let Some(v) = config::ini_get(&p, "Settings", "gtk-recent-files-enabled") {
            let low = v.trim().to_ascii_lowercase();
            return !matches!(low.as_str(), "0" | "false" | "no");
        }
    }
    true
}

fn save_enabled_recent(enabled: bool) -> Result<()> {
    let val = if enabled { "1" } else { "0" };
    for p in gtk_settings_paths() {
        config::ini_patch(
            &p,
            &[("Settings", "gtk-recent-files-enabled", Some(val.into()))],
        )?;
    }
    Ok(())
}

fn audio_disabled() -> bool {
    let p = env::var("PULSE_SERVER").unwrap_or_default();
    let pw = env::var("PIPEWIRE_REMOTE").unwrap_or_default();
    p.contains("/nonexistent") && pw.contains("/nonexistent")
}

/// Detects apps currently recording from the microphone in PipeWire/PulseAudio (`pactl list source-outputs`).
fn apps_recording_mic() -> Vec<String> {
    if audio_disabled() {
        return Vec::new();
    }
    let Ok(out) = Command::new("pactl")
        .args(["-f", "json", "list", "source-outputs"])
        .output()
    else {
        return Vec::new();
    };
    if !out.status.success() {
        return Vec::new();
    }
    let Ok(v) = serde_json::from_slice::<V>(&out.stdout) else {
        return Vec::new();
    };
    let mut apps = BTreeSet::new();
    for item in v.as_array().into_iter().flatten() {
        if item["corked"].as_bool() == Some(true) {
            continue;
        }
        let props = &item["properties"];
        let name = props["application.name"]
            .as_str()
            .or_else(|| props["application.process.binary"].as_str())
            .or_else(|| props["media.name"].as_str())
            .unwrap_or("")
            .trim();
        if !name.is_empty() && !name.eq_ignore_ascii_case("pipewire") {
            apps.insert(name.to_string());
        }
    }
    apps.into_iter().collect()
}

/// Detects apps currently using the camera (PipeWire `Video/Source` clients or `/dev/video*` excluding daemons).
fn apps_using_camera() -> Vec<String> {
    let mut apps = BTreeSet::new();
    // 1. Try PipeWire (`pw-dump`) if not disabled
    if !audio_disabled()
        && let Ok(out) = Command::new("pw-dump").output()
        && out.status.success()
        && let Ok(arr) = serde_json::from_slice::<Vec<V>>(&out.stdout)
    {
        let mut video_sources = BTreeSet::new();
        let mut clients: BTreeMap<u64, String> = BTreeMap::new();
        let mut node_client: BTreeMap<u64, u64> = BTreeMap::new();
        for obj in &arr {
            let id = obj["id"].as_u64().unwrap_or(0);
            let ty = obj["type"].as_str().unwrap_or("");
            let props = &obj["info"]["props"];
            if ty.ends_with("Client") {
                if let Some(n) = props["application.name"]
                    .as_str()
                    .or_else(|| props["application.process.binary"].as_str())
                {
                    clients.insert(id, n.to_string());
                }
            } else if ty.ends_with("Node") {
                if props["media.class"].as_str() == Some("Video/Source") {
                    video_sources.insert(id);
                }
                if let Some(cid) = props["client.id"].as_u64() {
                    node_client.insert(id, cid);
                }
            }
        }
        for obj in &arr {
            if obj["type"].as_str().is_some_and(|t| t.ends_with("Link"))
                && obj["info"]["state"].as_str() == Some("active")
            {
                let out_node = obj["info"]["output-node-id"].as_u64().unwrap_or(0);
                let in_node = obj["info"]["input-node-id"].as_u64().unwrap_or(0);
                if video_sources.contains(&out_node)
                    && let Some(cid) = node_client.get(&in_node)
                    && let Some(name) = clients.get(cid)
                    && !matches!(name.as_str(), "pipewire" | "wireplumber")
                {
                    apps.insert(name.clone());
                }
            }
        }
    }

    // 2. Supplement with processes directly opening `/dev/video*` (excluding pipewire/wireplumber)
    if let Ok(rd) = fs::read_dir("/proc") {
        for e in rd.flatten() {
            let fname = e.file_name();
            let Some(pid_s) = fname.to_str() else {
                continue;
            };
            if !pid_s.bytes().all(|b| b.is_ascii_digit()) {
                continue;
            }
            let Ok(fds) = fs::read_dir(e.path().join("fd")) else {
                continue;
            };
            let mut uses = false;
            for f in fds.flatten() {
                if let Ok(target) = fs::read_link(f.path())
                    && target.to_string_lossy().starts_with("/dev/video")
                {
                    uses = true;
                    break;
                }
            }
            if uses && let Ok(comm) = fs::read_to_string(e.path().join("comm")) {
                let name = comm.trim();
                if !name.is_empty() && !matches!(name, "pipewire" | "wireplumber") {
                    apps.insert(name.to_string());
                }
            }
        }
    }

    apps.into_iter().collect()
}

fn detect_live_usage(system: Option<&Connection>) -> V {
    if let Ok(mock) = env::var("NAKAR_PRIVACY_MOCK")
        && let Ok(v) = serde_json::from_str::<V>(&mock)
    {
        return v;
    }

    let camera = apps_using_camera();
    let mic = apps_recording_mic();
    let mut location: Vec<String> = Vec::new();
    if let Some(bus) = system
        && let Ok(p) = Proxy::new(
            bus,
            "org.freedesktop.GeoClue2",
            "/org/freedesktop/GeoClue2/Manager",
            "org.freedesktop.GeoClue2.Manager",
        )
        && p.get_property::<bool>("InUse").unwrap_or(false)
    {
        location.push(t("Location service active").into());
    }

    json!({
        "camera": camera,
        "mic": mic,
        "location": location,
    })
}

fn portal_table_id(resource: &str) -> Result<(&'static str, &'static str)> {
    match resource {
        "camera" => Ok(("devices", "camera")),
        "microphone" | "mic" => Ok(("devices", "microphone")),
        "location" => Ok(("location", "location")),
        _ => bail!(failure(
            "input",
            t("Unrecognized privacy resource (use camera, microphone, or location)")
        )),
    }
}

fn allowed_permission(resource: &str, perms: &[String]) -> bool {
    let first = perms.first().map(|s| s.as_str()).unwrap_or("");
    if resource == "location" {
        !matches!(first.to_ascii_uppercase().as_str(), "NONE" | "NO" | "")
    } else {
        matches!(first.to_ascii_lowercase().as_str(), "yes" | "true" | "1")
    }
}

fn read_portal_table(proxy: &Proxy<'_>, resource: &str) -> Option<Vec<V>> {
    let (table, id) = portal_table_id(resource).ok()?;
    let res: zbus::Result<(BTreeMap<String, Vec<String>>, OwnedValue)> =
        proxy.call("Lookup", &(table, id));
    match res {
        Ok((map, _)) => Some(
            map.into_iter()
                .map(|(app, perms)| {
                    json!({
                        "app": app,
                        "allowed": allowed_permission(resource, &perms),
                        "raw": perms,
                    })
                })
                .collect(),
        ),
        Err(zbus::Error::MethodError(name, _, _)) if name.as_str().contains("NotFound") => {
            Some(Vec::new())
        }
        Err(_) => None,
    }
}

fn read_permissions_portal(session: Option<&Connection>) -> (bool, V) {
    let empty = json!({
        "camera": [],
        "microphone": [],
        "location": [],
    });
    let Some(bus) = session else {
        return (false, empty);
    };
    let Ok(proxy) = Proxy::new(bus, PORTAL_DEST, PORTAL_PATH, PORTAL_IFACE) else {
        return (false, empty);
    };
    let camera = read_portal_table(&proxy, "camera");
    let mic = read_portal_table(&proxy, "microphone");
    let loc = read_portal_table(&proxy, "location");
    let available = camera.is_some() || mic.is_some() || loc.is_some();
    (
        available,
        json!({
            "camera": camera.unwrap_or_default(),
            "microphone": mic.unwrap_or_default(),
            "location": loc.unwrap_or_default(),
        }),
    )
}

fn mic_state() -> (bool, bool) {
    if let Ok(s) = sound::read()
        && let Some(inputs) = s["inputs"].as_array()
        && let Some(def) = inputs
            .iter()
            .find(|i| i["default"] == true)
            .or_else(|| inputs.first())
    {
        return (true, def["muted"].as_bool().unwrap_or(false));
    }
    (false, false)
}

fn count_recent() -> usize {
    let xbel = config::data_dir().join("recently-used.xbel");
    let mut n = 0usize;
    if let Ok(txt) = fs::read_to_string(&xbel) {
        n += txt.matches("<bookmark ").count();
    }
    let nakar_rec = config::state_dir().join("nakar/recent.json");
    if let Ok(txt) = fs::read_to_string(&nakar_rec)
        && let Ok(v) = serde_json::from_str::<V>(&txt)
        && let Some(arr) = v.as_array()
    {
        n += arr.len();
    }
    n
}

pub fn read(session: Option<&Connection>, system: Option<&Connection>) -> Result<V> {
    let (portal_available, permissions) = read_permissions_portal(session);
    let (mic_present, mic_muted) = mic_state();
    let recent_enabled = enabled_recent();

    let mut modified = Vec::new();
    if mic_muted {
        modified.push("micMuted");
    }
    if !recent_enabled {
        modified.push("recentFilesEnabled");
    }

    Ok(json!({
        "portalAvailable": portal_available,
        "permissions": permissions,
        "micPresent": mic_present,
        "micMuted": mic_muted,
        "recentFilesEnabled": recent_enabled,
        "recentCount": count_recent(),
        "inUse": detect_live_usage(system),
        "nativeNotice": t("Native programs without a portal can't be limited one by one; muting the microphone does block it for all of them."),
        "modified": modified,
    }))
}

pub fn apply(opt: &V, session: Option<&Connection>, system: Option<&Connection>) -> Result<V> {
    if let Some(perm) = opt.get("permission").and_then(V::as_object) {
        let resource = perm.get("resource").and_then(V::as_str).ok_or_else(|| {
            failure(
                "input",
                t("Specify resource (camera, microphone, or location)"),
            )
        })?;
        let app = perm
            .get("app")
            .and_then(V::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| failure("input", t("Specify the app")))?;
        let allowed = perm
            .get("allowed")
            .and_then(V::as_bool)
            .ok_or_else(|| failure("input", t("Specify whether access is allowed")))?;
        let (table, id) = portal_table_id(resource)?;
        let bus = session
            .ok_or_else(|| failure("dbus", t("No connection to the portal permission store")))?;
        let proxy = Proxy::new(bus, PORTAL_DEST, PORTAL_PATH, PORTAL_IFACE).map_err(|_| {
            failure(
                "dbus",
                t("Could not connect to the portal permission store"),
            )
        })?;
        let vals: Vec<&str> = if resource == "location" {
            if allowed {
                vec!["EXACT", "0"]
            } else {
                vec!["NONE", "0"]
            }
        } else if allowed {
            vec!["yes"]
        } else {
            vec!["no"]
        };
        proxy
            .call::<_, _, ()>("SetPermission", &(table, true, id, app, vals))
            .map_err(|_| failure("dbus", t("Could not save portal permission")))?;
    }

    if let Some(muted) = opt.get("micMuted").and_then(V::as_bool) {
        let _ = sound::input(&json!({"muted": muted}))?;
    }

    if let Some(rec) = opt.get("recentFilesEnabled").and_then(V::as_bool) {
        save_enabled_recent(rec)?;
    }

    let mut data = read(session, system)?;
    data["ok"] = json!(true);
    Ok(data)
}

pub fn clean_recent(session: Option<&Connection>, system: Option<&Connection>) -> Result<V> {
    let xbel = config::data_dir().join("recently-used.xbel");
    let empty_xbel = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<xbel version=\"1.0\"/>\n";
    if xbel.exists() {
        config::write_atomic(&xbel, empty_xbel.as_bytes())?;
    }
    let nakar_rec = config::state_dir().join("nakar/recent.json");
    if nakar_rec.exists() {
        config::write_atomic(&nakar_rec, b"[]")?;
    }
    let mut data = read(session, system)?;
    data["ok"] = json!(true);
    data["cleared"] = json!(true);
    Ok(data)
}

/// Resets only Privacy's own settings (never touches Power lock settings).
pub fn restore(session: Option<&Connection>, system: Option<&Connection>) -> Result<V> {
    save_enabled_recent(true)?;
    let (mic_present, _) = mic_state();
    if mic_present {
        let _ = sound::input(&json!({"muted": false}));
    }
    let mut data = read(session, system)?;
    data["ok"] = json!(true);
    Ok(data)
}
