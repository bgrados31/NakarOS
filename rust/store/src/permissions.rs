//! Translates Flatpak permissions into plain words, computes trust, and manages overrides.
use crate::model::{PermissionItem, SummaryPermissions, failure};
use anyhow::Result;
use nakar_language::{t, tr};
use serde_json::Value;
use std::{
    collections::{BTreeMap, HashMap},
    process::Command,
};

#[derive(Default, Clone, Debug)]
pub struct RawPermissions {
    pub shared: Vec<String>,
    pub sockets: Vec<String>,
    pub devices: Vec<String>,
    pub filesystems: Vec<String>,
    pub session_bus_talk: Vec<String>,
    pub session_bus_own: Vec<String>,
    pub system_bus_talk: Vec<String>,
}

/// Permissions the user can safely toggle from the card.
fn editables() -> [(
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
); 10] {
    [
        (
            "share:network",
            "network",
            t("Internet access"),
            t("Can connect to the internet and your local network"),
            "low",
        ),
        (
            "fs:home",
            "files",
            t("Your entire home folder"),
            t("Can view and modify all files in your home folder"),
            "high",
        ),
        (
            "fs:xdg-download",
            "files",
            t("Downloads folder"),
            t("Can read and save files in your Downloads folder"),
            "medium",
        ),
        (
            "fs:xdg-documents",
            "files",
            t("Documents folder"),
            t("Can read and save files in your Documents folder"),
            "medium",
        ),
        (
            "fs:xdg-pictures",
            "files",
            t("Pictures folder"),
            t("Can read and save photos in your Pictures folder"),
            "medium",
        ),
        (
            "fs:xdg-music",
            "files",
            t("Music folder"),
            t("Can read and save audio in your Music folder"),
            "low",
        ),
        (
            "fs:xdg-videos",
            "files",
            t("Videos folder"),
            t("Can read and save videos in your Videos folder"),
            "low",
        ),
        (
            "socket:pulseaudio",
            "devices",
            t("Sound & microphone"),
            t("Can play audio and use the microphone"),
            "low",
        ),
        (
            "device:dri",
            "devices",
            t("Graphics acceleration (GPU)"),
            t("Uses the graphics card for faster rendering"),
            "low",
        ),
        (
            "device:all",
            "devices",
            t("Connected devices"),
            t("Can use cameras, controllers, printers, and USB devices"),
            "medium",
        ),
    ]
}

/// Parses the INI format returned by `flatpak info --show-permissions` and `flatpak override --user --show`.
pub fn parse_ini(text: &str) -> RawPermissions {
    let mut out = RawPermissions::default();
    let mut sec = "";
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            sec = &line[1..line.len() - 1];
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        let k = k.trim();
        let v = v.trim();
        match sec {
            "Context" => {
                let vals = v
                    .split(';')
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(str::to_string);
                match k {
                    "shared" => out.shared.extend(vals),
                    "sockets" => out.sockets.extend(vals),
                    "devices" => out.devices.extend(vals),
                    "filesystems" => out.filesystems.extend(vals),
                    _ => {}
                }
            }
            // untranslated: from here
            "Session Bus Policy" => match v {
                "talk" => out.session_bus_talk.push(k.into()),
                "own" => out.session_bus_own.push(k.into()),
                "none" => out.session_bus_talk.push(format!("!{k}")),
                _ => {}
            },
            "System Bus Policy" => match v {
                "talk" => out.system_bus_talk.push(k.into()),
                "none" => out.system_bus_talk.push(format!("!{k}")),
                _ => {}
            },
            // untranslated: to here
            _ => {}
        }
    }
    out
}

/// Extracts raw permissions from Flathub's `/api/v2/summary/<id>` JSON.
pub fn from_summary_api(v: &Value) -> Option<RawPermissions> {
    let p = v.get("metadata")?.get("permissions")?;
    let vec_str = |k: &str| -> Vec<String> {
        p.get(k)
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(str::to_string)
            .collect()
    };
    let mut out = RawPermissions {
        shared: vec_str("shared"),
        sockets: vec_str("sockets"),
        devices: vec_str("devices"),
        filesystems: vec_str("filesystems"),
        ..Default::default()
    };
    if let Some(sb) = p.get("session-bus") {
        if let Some(a) = sb.get("talk").and_then(Value::as_array) {
            out.session_bus_talk = a
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect();
        }
        if let Some(a) = sb.get("own").and_then(Value::as_array) {
            out.session_bus_own = a
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect();
        }
    }
    if let Some(sb) = p.get("system-bus")
        && let Some(a) = sb.get("talk").and_then(Value::as_array)
    {
        out.system_bus_talk = a
            .iter()
            .filter_map(Value::as_str)
            .map(str::to_string)
            .collect();
    }
    Some(out)
}

fn apply_list(base: &[String], over: &[String]) -> (BTreeMap<String, bool>, HashMap<String, bool>) {
    let mut state: BTreeMap<String, bool> = BTreeMap::new();
    let mut modified: HashMap<String, bool> = HashMap::new();
    for item in base {
        let (neg, raw) = item
            .strip_prefix('!')
            .map_or((false, item.as_str()), |s| (true, s));
        let norm = raw.split(':').next().unwrap_or(raw).to_string();
        state.insert(raw.to_string(), !neg);
        if norm != raw {
            state.entry(norm).or_insert(!neg);
        }
    }
    for item in over {
        let (neg, raw) = item
            .strip_prefix('!')
            .map_or((false, item.as_str()), |s| (true, s));
        let norm = raw.split(':').next().unwrap_or(raw).to_string();
        state.insert(raw.to_string(), !neg);
        state.insert(norm.clone(), !neg);
        modified.insert(norm, true);
        modified.insert(raw.to_string(), true);
    }
    (state, modified)
}

fn describe_fs(raw: &str) -> (&'static str, String, String, &'static str) {
    let (path, mode) = raw.split_once(':').unwrap_or((raw, "rw"));
    let read_only = mode == "ro";
    match path {
        "host" => (
            "files",
            if read_only {
                t("Read nearly all files on device").into()
            } else {
                t("Nearly full device access").into()
            },
            if read_only {
                t("Read-only access to nearly all files on your device").into()
            } else {
                t("View and modify nearly all files on your device").into()
            },
            "high",
        ),
        "host-os" | "host-etc" => (
            "files",
            t("Read system files").into(),
            t("Can read system configuration and installed programs").into(),
            "medium",
        ),
        "home" => (
            "files",
            if read_only {
                t("Read your home folder").into()
            } else {
                t("Your entire home folder").into()
            },
            if read_only {
                t("Can view your entire home folder without modifying anything").into()
            } else {
                t("Can view and modify your entire home folder").into()
            },
            "high",
        ),
        "xdg-download" => (
            "files",
            t("Downloads folder").into(),
            if read_only {
                t("Read-only access to files in your Downloads folder").into()
            } else {
                t("View and modify files in your Downloads folder").into()
            },
            "medium",
        ),
        "xdg-documents" => (
            "files",
            t("Documents folder").into(),
            if read_only {
                t("Read-only access to files in your Documents folder").into()
            } else {
                t("View and modify files in your Documents folder").into()
            },
            "medium",
        ),
        "xdg-pictures" => (
            "files",
            t("Pictures folder").into(),
            if read_only {
                t("Read-only access to photos in your Pictures folder").into()
            } else {
                t("View and modify photos in your Pictures folder").into()
            },
            "medium",
        ),
        "xdg-music" => (
            "files",
            t("Music folder").into(),
            if read_only {
                t("Read-only access to files in your Music folder").into()
            } else {
                t("View and modify files in your Music folder").into()
            },
            "low",
        ),
        "xdg-videos" => (
            "files",
            t("Videos folder").into(),
            if read_only {
                t("Read-only access to files in your Videos folder").into()
            } else {
                t("View and modify files in your Videos folder").into()
            },
            "low",
        ),
        "xdg-desktop" => (
            "files",
            t("Desktop folder").into(),
            if read_only {
                t("Read-only access to files on your Desktop").into()
            } else {
                t("View and modify files on your Desktop").into()
            },
            "medium",
        ),
        _ => (
            "files",
            tr!("Folder {path}", path = path),
            if read_only {
                tr!("Read-only access to \"{path}\"", path = path)
            } else {
                tr!("View and modify \"{path}\"", path = path)
            },
            if path.starts_with('/') && !path.starts_with("/tmp") {
                "medium"
            } else {
                "low"
            },
        ),
    }
}

/// Builds the full permissions summary in plain words + explained trust level.
pub fn parse(
    base: &RawPermissions,
    overrides: &RawPermissions,
    verified: bool,
    runtime_eol: bool,
    editable: bool,
) -> SummaryPermissions {
    let (shared, shared_mod) = apply_list(&base.shared, &overrides.shared);
    let (sockets, sock_mod) = apply_list(&base.sockets, &overrides.sockets);
    let (devices, dev_mod) = apply_list(&base.devices, &overrides.devices);
    let (fs_map, fs_mod) = apply_list(&base.filesystems, &overrides.filesystems);
    let (sbus, _) = apply_list(&base.session_bus_talk, &overrides.session_bus_talk);
    let (sysbus, _) = apply_list(&base.system_bus_talk, &overrides.system_bus_talk);

    let mut items: Vec<PermissionItem> = Vec::new();
    let mut previews: HashMap<String, bool> = HashMap::new();

    // 1. Special/risky non-editable or critical permissions
    if fs_map.get("host").copied().unwrap_or(false) {
        let (g, t, d, r) = describe_fs("host");
        items.push(PermissionItem {
            key: "fs:host".into(),
            group: g.into(),
            title: t,
            detail: d,
            risk: r.into(),
            active: true,
            editable: false,
            modified: fs_mod.contains_key("host"),
        });
        previews.insert("fs:host".into(), true);
    }

    let has_wayland = sockets.get("wayland").copied().unwrap_or(false);
    let has_x_11 = sockets.get("x11").copied().unwrap_or(false)
        && !sockets.get("fallback-x11").copied().unwrap_or(false);
    if has_x_11 && !has_wayland {
        items.push(PermissionItem {
            key: "socket:x11".into(),
            group: "system".into(),
            title: t("Legacy display (X11)").into(),
            detail: t("Uses X11 instead of Wayland; can read what you type in other windows")
                .into(),
            risk: "height".into(),
            active: true,
            editable: false,
            modified: sock_mod.contains_key("x11"),
        });
    } else if has_wayland {
        items.push(PermissionItem {
            key: "socket:wayland".into(),
            group: "system".into(),
            title: t("Secure display (Wayland)").into(),
            detail: t("Only draws in its own window without spying on other apps").into(),
            risk: "low".into(),
            active: true,
            editable: false,
            modified: false,
        });
    }

    let escape_sandbox = sbus
        .get("org.freedesktop.Flatpak")
        .copied()
        .unwrap_or(false);
    if escape_sandbox {
        items.push(PermissionItem {
            key: "bus:flatpak".into(),
            group: "system".into(),
            title: t("Can launch programs outside the sandbox").into(),
            detail: t("Allowed to bypass the Flatpak sandbox and run commands on your device")
                .into(),
            risk: "critical".into(),
            active: true,
            editable: false,
            modified: false,
        });
    }
    if sockets.get("session-bus").copied().unwrap_or(false) {
        items.push(PermissionItem {
            key: "socket:session-bus".into(),
            group: "system".into(),
            title: t("Full access to your session").into(),
            detail: t("Can talk to any open service in your session without filtering").into(),
            risk: "height".into(),
            active: true,
            editable: false,
            modified: false,
        });
    }
    if sockets.get("system-bus").copied().unwrap_or(false) || !sysbus.is_empty() {
        let actives = sysbus.values().filter(|&&v| v).count();
        if sockets.get("system-bus").copied().unwrap_or(false) || actives > 0 {
            items.push(PermissionItem {
                key: "socket:system-bus".into(),
                group: "system".into(),
                title: t("System services").into(),
                detail: t("Talks to system services (such as network, power, or devices)").into(),
                risk: if sockets.get("system-bus").copied().unwrap_or(false) {
                    "high"
                } else {
                    "medium"
                }
                .into(),
                active: true,
                editable: false,
                modified: false,
            });
        }
    }

    // 2. Main editable permissions
    for (key, group, title, detail, risk) in editables() {
        let (active, modif) = match key.split_once(':') {
            Some(("share", k)) => (
                shared.get(k).copied().unwrap_or(false),
                shared_mod.contains_key(k),
            ),
            Some(("socket", k)) => (
                sockets.get(k).copied().unwrap_or(false),
                sock_mod.contains_key(k),
            ),
            Some(("device", k)) => (
                devices.get(k).copied().unwrap_or(false),
                dev_mod.contains_key(k),
            ),
            Some(("fs", k)) => (
                fs_map.get(k).copied().unwrap_or(false),
                fs_mod.contains_key(k),
            ),
            _ => (false, false),
        };
        // If not editable (app not yet installed), only show active permissions so we don't fill it with "no".
        // And if it sees the whole computer, saying it doesn't see a folder would be a lie.
        if !active && (!editable || key.starts_with("fs:") && previews.contains_key("fs:host")) {
            continue;
        }
        items.push(PermissionItem {
            key: key.into(),
            group: group.into(),
            title: title.into(),
            detail: detail.into(),
            risk: risk.into(),
            active,
            editable,
            modified: modif,
        });
        previews.insert(key.into(), true);
    }

    // 3. Other active custom folders (without internal gtk/xdg-run config noise)
    for (k, &on) in &fs_map {
        if !on {
            continue;
        }
        let base_k = k.split(':').next().unwrap_or(k);
        if previews.contains_key(&format!("fs:{base_k}"))
            || base_k.starts_with("xdg-config/")
            || base_k.starts_with("xdg-run/")
            || base_k.starts_with("/run/")
            || base_k == "xdg-cache"
        {
            continue;
        }
        let (g, t, d, r) = describe_fs(k);
        items.push(PermissionItem {
            key: format!("fs:{base_k}"),
            group: g.into(),
            title: t,
            detail: d,
            risk: r.into(),
            active: true,
            editable: false,
            modified: fs_mod.contains_key(base_k),
        });
        previews.insert(format!("fs:{base_k}"), true);
    }

    // 4. Honestly explained trust level
    let mut reasons: Vec<String> = Vec::new();
    let mut risk_score = 0i32;

    if verified {
        reasons.push(t("Published and verified by its own developers").into());
    } else {
        reasons.push(t("Packaged by the community (not verified by the developer)").into());
        risk_score += 1;
    }

    if escape_sandbox {
        reasons.push(t("Can run commands outside the Flatpak sandbox").into());
        risk_score += 4;
    }
    if fs_map.get("host").copied().unwrap_or(false) {
        reasons.push(t("Has access to nearly all files on your device").into());
        risk_score += 3;
    } else if fs_map.get("home").copied().unwrap_or(false) {
        reasons.push(t("Can see your entire home folder").into());
        risk_score += 2;
    }
    if sockets.get("session-bus").copied().unwrap_or(false) {
        reasons.push(t("Has unrestricted access to your session services").into());
        risk_score += 2;
    }
    if has_x_11 && !has_wayland {
        reasons
            .push(t("Uses the older X11 display system (less isolation between windows)").into());
        risk_score += 1;
    }
    if runtime_eol {
        reasons.push(t("Uses an older runtime that no longer receives security patches").into());
        risk_score += 2;
    }
    if risk_score <= 1 {
        reasons.push(t("Its permissions are well contained").into());
    }

    let (trust, label, summary) = if risk_score >= 4 {
        (
            "low",
            t("Broad device access"),
            t("Requests very broad permissions; install only if you trust it"),
        )
    } else if risk_score >= 2 {
        (
            "medium",
            t("Broad permissions"),
            t("Can access quite a few files or device features; you can adjust this"),
        )
    } else {
        (
            "high",
            if verified {
                t("Verified and sandboxed")
            } else {
                t("Well sandboxed")
            },
            t("Only accesses what it needs and runs isolated from the rest of the system"),
        )
    };

    let has_changes = !overrides.shared.is_empty()
        || !overrides.sockets.is_empty()
        || !overrides.devices.is_empty()
        || !overrides.filesystems.is_empty();

    SummaryPermissions {
        trust: trust.into(),
        label: label.into(),
        summary: summary.into(),
        reasons,
        items,
        editable,
        has_changes,
        available: true,
    }
}

pub fn read_flatpak_permissions(id: &str) -> Result<(RawPermissions, RawPermissions)> {
    let base_out = Command::new("flatpak")
        .args(["info", "--show-permissions", id])
        .output();
    let base = match base_out {
        Ok(o) if o.status.success() => parse_ini(&String::from_utf8_lossy(&o.stdout)),
        _ => RawPermissions::default(),
    };
    let over_out = Command::new("flatpak")
        .args(["override", "--user", "--show", id])
        .output();
    let over = match over_out {
        Ok(o) if o.status.success() => parse_ini(&String::from_utf8_lossy(&o.stdout)),
        _ => RawPermissions::default(),
    };
    Ok((base, over))
}

pub fn change_override(id: &str, key: &str, active: bool) -> Result<()> {
    let flag = match key.split_once(':') {
        Some(("share", "network")) => if active {
            "--share=network"
        } else {
            "--unshare=network"
        }
        .to_string(),
        Some(("socket", "pulseaudio")) => if active {
            "--socket=pulseaudio"
        } else {
            "--nosocket=pulseaudio"
        }
        .to_string(),
        Some(("device", k)) if matches!(k, "dri" | "all") => {
            if active {
                format!("--device={k}")
            } else {
                format!("--nodevice={k}")
            }
        }
        Some(("fs", k))
            if matches!(
                k,
                "home"
                    | "xdg-download"
                    | "xdg-documents"
                    | "xdg-pictures"
                    | "xdg-music"
                    | "xdg-videos"
            ) =>
        {
            if active {
                format!("--filesystem={k}")
            } else {
                format!("--nofilesystem={k}")
            }
        }
        _ => {
            return Err(failure(
                "input",
                t("That permission cannot be changed here"),
            ));
        }
    };
    let out = Command::new("flatpak")
        .args(["override", "--user", &flag, id])
        .output()
        .map_err(|_| failure("flatpak_missing", t("Flatpak was not found on this device")))?;
    if !out.status.success() {
        let msg = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(failure(
            "failed",
            if msg.is_empty() {
                t("Could not save the permission change").into()
            } else {
                msg
            },
        ));
    }
    Ok(())
}

pub fn reset_overrides(id: &str) -> Result<()> {
    let out = Command::new("flatpak")
        .args(["override", "--user", "--reset", id])
        .output()
        .map_err(|_| failure("flatpak_missing", t("Flatpak was not found on this device")))?;
    if !out.status.success() {
        return Err(failure(
            "failed",
            t("Could not reset to default permissions"),
        ));
    }
    Ok(())
}
