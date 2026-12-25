//! Windows and virtual desktops in KWin 6 (`kwinrc` + `org.kde.KWin.reconfigure`):
//! tiling, hot corners (`[ElectricBorders]` + `[Effect-overview]`), virtual desktops, and behavior.
//! Always reads directly from `kwinrc` without a parallel JSON layer.
use super::*;
use std::collections::BTreeSet;
use zbus::blocking::{Connection, Proxy};

fn kwinrc_path() -> PathBuf {
    config::config_dir().join("kwinrc")
}

/// Numeric `KWin::ElectricBorder` codes used by `[Effect-overview] BorderActivate`.
const CORNERS: [(&str, &str, u8); 4] = [
    ("topLeft", "TopLeft", 7),
    ("topRight", "TopRight", 1),
    ("bottomLeft", "BottomLeft", 5),
    ("bottomRight", "BottomRight", 3),
];

fn corner_from_kwin(v: Option<String>) -> &'static str {
    match v.as_deref() {
        Some("ShowDesktop") => "showDesktop",
        Some("LockScreen") => "lock",
        Some("KRunner") => "krunner",
        Some("ActivityManager") => "activities",
        Some("ApplicationLauncherView") => "launcher",
        _ => "none",
    }
}

fn corner_to_kwin(v: &str) -> &'static str {
    match v {
        "showDesktop" => "ShowDesktop",
        "lock" => "LockScreen",
        "krunner" => "KRunner",
        "activities" => "ActivityManager",
        "launcher" => "ApplicationLauncherView",
        _ => "None",
    }
}

fn read_overview_borders(rc: &Path) -> BTreeSet<u8> {
    config::ini_get(rc, "Effect-overview", "BorderActivate")
        .unwrap_or_default()
        .split(',')
        .filter_map(|s| s.trim().parse::<u8>().ok())
        .collect()
}

pub fn read() -> Result<V> {
    let rc = kwinrc_path();

    let tile_on =
        config::ini_get(&rc, "Windows", "ElectricBorderTiling").is_none_or(|s| s != "false");
    let tile_max =
        config::ini_get(&rc, "Windows", "ElectricBorderMaximize").is_none_or(|s| s != "false");
    let snap_zone: u64 = config::ini_get(&rc, "Windows", "BorderSnapZone")
        .and_then(|s| s.parse().ok())
        .unwrap_or(10);

    let overview_borders = read_overview_borders(&rc);
    let mut corners_obj = serde_json::Map::new();
    for (js_k, kwin_k, border_id) in CORNERS {
        let act = if overview_borders.contains(&border_id) {
            "overview"
        } else {
            corner_from_kwin(config::ini_get(&rc, "ElectricBorders", kwin_k))
        };
        corners_obj.insert(js_k.to_string(), json!(act));
    }
    let corners = V::Object(corners_obj);

    let desk_count: u64 = config::ini_get(&rc, "Desktops", "Number")
        .and_then(|s| s.parse().ok())
        .unwrap_or(2)
        .clamp(1, 12);
    let desk_rows: u64 = config::ini_get(&rc, "Desktops", "Rows")
        .and_then(|s| s.parse().ok())
        .unwrap_or(1)
        .clamp(1, 4);
    let mut desk_names = Vec::new();
    for i in 1..=desk_count {
        let name = config::ini_get(&rc, "Desktops", &format!("Name_{i}"))
            .unwrap_or_else(|| format!("Escritorio {i}"));
        desk_names.push(name);
    }

    let focus = match config::ini_get(&rc, "Windows", "FocusPolicy").as_deref() {
        Some("FocusFollowsMouse") => "hover",
        Some("FocusUnderMouse") => "strictHover",
        _ => "click",
    };
    let dbl_click = match config::ini_get(&rc, "Windows", "TitlebarDoubleClickCommand").as_deref() {
        Some("Minimize") => "minimize",
        Some("Lower") => "lower",
        Some("Nothing") => "none",
        _ => "maximize",
    };
    let placement = match config::ini_get(&rc, "Windows", "Placement").as_deref() {
        Some("Centered") => "centered",
        Some("Maximizing") => "maximized",
        _ => "smart",
    };
    let raise_on_click = config::ini_get(&rc, "Windows", "ClickRaise").is_none_or(|s| s != "false");

    let mut modified = Vec::new();
    if !tile_on || !tile_max || snap_zone != 10 {
        modified.push("tiling");
    }
    if corners["topLeft"] != "none"
        || corners["topRight"] != "none"
        || corners["bottomLeft"] != "none"
        || corners["bottomRight"] != "none"
    {
        modified.push("corners");
    }
    if desk_count != 2 || desk_rows != 1 {
        modified.push("desktops");
    }
    if focus != "click" || dbl_click != "maximize" || placement != "smart" || !raise_on_click {
        modified.push("behavior");
    }

    Ok(json!({
        "tiling": {
            "enabled": tile_on,
            "maximizeOnTop": tile_max,
            "snapZone": snap_zone,
        },
        "corners": corners,
        "desktops": {
            "count": desk_count,
            "rows": desk_rows,
            "names": desk_names,
        },
        "behavior": {
            "focusPolicy": focus,
            "titlebarDoubleClick": dbl_click,
            "placement": placement,
            "raiseOnClick": raise_on_click,
        },
        "modified": modified,
    }))
}

pub fn apply(opt: &V, session: Option<&Connection>) -> Result<V> {
    let rc = kwinrc_path();
    let mut edits: Vec<(String, String, Option<String>)> = Vec::new();

    if let Some(t) = opt.get("tiling").and_then(V::as_object) {
        if let Some(en) = t.get("enabled").and_then(V::as_bool) {
            edits.push((
                "Windows".into(),
                "ElectricBorderTiling".into(),
                Some(en.to_string()),
            ));
        }
        if let Some(m) = t.get("maximizeOnTop").and_then(V::as_bool) {
            edits.push((
                "Windows".into(),
                "ElectricBorderMaximize".into(),
                Some(m.to_string()),
            ));
        }
        if let Some(sz) = t.get("snapZone").and_then(V::as_u64) {
            let v = sz.clamp(0, 32).to_string();
            edits.push(("Windows".into(), "BorderSnapZone".into(), Some(v.clone())));
            edits.push(("Windows".into(), "WindowSnapZone".into(), Some(v)));
        }
    }

    if let Some(c) = opt.get("corners").and_then(V::as_object) {
        let mut overview_borders = read_overview_borders(&rc);
        let mut overview_dirty = false;
        for (js_k, kwin_k, border_id) in CORNERS {
            if let Some(act) = c.get(js_k).and_then(V::as_str) {
                if act == "overview" {
                    edits.push(("ElectricBorders".into(), kwin_k.into(), Some("None".into())));
                    overview_borders.insert(border_id);
                    overview_dirty = true;
                } else {
                    if overview_borders.remove(&border_id) {
                        overview_dirty = true;
                    }
                    edits.push((
                        "ElectricBorders".into(),
                        kwin_k.into(),
                        Some(corner_to_kwin(act).into()),
                    ));
                }
            }
        }
        if overview_dirty {
            let val = if overview_borders.is_empty() {
                None
            } else {
                Some(
                    overview_borders
                        .iter()
                        .map(ToString::to_string)
                        .collect::<Vec<_>>()
                        .join(","),
                )
            };
            edits.push(("Effect-overview".into(), "BorderActivate".into(), val));
        }
    }

    if let Some(d) = opt.get("desktops").and_then(V::as_object) {
        if let Some(n) = d.get("count").and_then(V::as_u64) {
            edits.push((
                "Desktops".into(),
                "Number".into(),
                Some(n.clamp(1, 12).to_string()),
            ));
        }
        if let Some(r) = d.get("rows").and_then(V::as_u64) {
            edits.push((
                "Desktops".into(),
                "Rows".into(),
                Some(r.clamp(1, 4).to_string()),
            ));
        }
        if let Some(names) = d.get("names").and_then(V::as_array) {
            for (i, nv) in names.iter().enumerate() {
                if let Some(s) = nv.as_str() {
                    edits.push((
                        "Desktops".into(),
                        format!("Name_{}", i + 1),
                        Some(s.trim().to_string()),
                    ));
                }
            }
        }
    }

    if let Some(b) = opt.get("behavior").and_then(V::as_object) {
        if let Some(fp) = b.get("focusPolicy").and_then(V::as_str) {
            let v = match fp {
                "hover" => "FocusFollowsMouse",
                "strictHover" => "FocusUnderMouse",
                _ => "ClickToFocus",
            };
            edits.push(("Windows".into(), "FocusPolicy".into(), Some(v.into())));
        }
        if let Some(dc) = b.get("titlebarDoubleClick").and_then(V::as_str) {
            let v = match dc {
                "minimize" => "Minimize",
                "lower" => "Lower",
                "none" => "Nothing",
                _ => "Maximize",
            };
            edits.push((
                "Windows".into(),
                "TitlebarDoubleClickCommand".into(),
                Some(v.into()),
            ));
        }
        if let Some(pl) = b.get("placement").and_then(V::as_str) {
            let v = match pl {
                "centered" => "Centered",
                "maximized" => "Maximizing",
                _ => "MinimalOverlapping",
            };
            edits.push(("Windows".into(), "Placement".into(), Some(v.into())));
        }
        if let Some(roc) = b.get("raiseOnClick").and_then(V::as_bool) {
            edits.push(("Windows".into(), "ClickRaise".into(), Some(roc.to_string())));
        }
    }

    if !edits.is_empty() {
        let refs: Vec<(&str, &str, Option<String>)> = edits
            .iter()
            .map(|(s, k, v)| (s.as_str(), k.as_str(), v.clone()))
            .collect();
        config::ini_tell(session, &rc, &refs)?;
    }
    if let Some(bus) = session
        && let Ok(p) = Proxy::new(bus, "org.kde.KWin", "/KWin", "org.kde.KWin")
    {
        let _ = p.call::<_, _, ()>("reconfigure", &());
    }

    let mut data = read()?;
    data["ok"] = json!(true);
    Ok(data)
}

pub fn restore(session: Option<&Connection>) -> Result<V> {
    apply(
        &json!({
            "tiling": {"enabled": true, "maximizeOnTop": true, "snapZone": 10},
            "corners": {"topLeft": "none", "topRight": "none", "bottomLeft": "none", "bottomRight": "none"},
            "desktops": {"count": 2, "rows": 1, "names": ["Escritorio 1", "Escritorio 2"]},
            "behavior": {"focusPolicy": "click", "titlebarDoubleClick": "maximize", "placement": "smart", "raiseOnClick": true},
        }),
        session,
    )
}
