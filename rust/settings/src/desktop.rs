//! Desktop and bar: bar and dock position and size, what each zone does, and desktop icons.
//! Schema for `~/.config/nakar/desktop.json` watched by the desktop (`base/` and `themes/`).
use super::*;

fn desktop_json_path() -> PathBuf {
    config::config_dir().join("nakar/desktop.json")
}

fn defaults() -> V {
    json!({
        "bar": {
            "visible": true,
            "edge": "top",
            "size": 50,
            "autoHide": false,
            "blend": true,
            "zones": {
                "left": "window",
                "center": "today",
                "right": "control"
            }
        },
        "dock": {
            "visible": true,
            "edge": "bottom",
            "size": 78,
            "autoHide": false,
            "yields": true,
            "showRunning": true,
            "magnify": false
        },
        "desktop": {
            "clickAction": "menu",
            "showIcons": false,
            "wheelSwitchDesktop": true
        }
    })
}

fn calculate_modified(v: &V, def: &V) -> Vec<&'static str> {
    let mut m = Vec::new();
    if v["bar"] != def["bar"] {
        m.push("bar");
    }
    if v["dock"] != def["dock"] {
        m.push("dock");
    }
    if v["desktop"] != def["desktop"] {
        m.push("desktop");
    }
    m
}

pub fn read() -> Result<V> {
    let def = defaults();
    let saved = fs::read_to_string(desktop_json_path())
        .ok()
        .and_then(|s| serde_json::from_str::<V>(&s).ok())
        .filter(V::is_object);

    let mut cur = def.clone();
    if let Some(sv) = saved {
        for k in ["bar", "dock", "desktop"] {
            if sv.get(k).is_some_and(V::is_object) {
                cur[k] = sv[k].clone();
            }
        }
    }
    cur["modified"] = json!(calculate_modified(&cur, &def));
    Ok(cur)
}

pub fn apply(opt: &V) -> Result<V> {
    let mut cur = read()?;
    cur.as_object_mut().map(|m| m.remove("modified"));

    if let Some(bar) = opt.get("bar").and_then(V::as_object) {
        if let Some(v) = bar.get("visible").and_then(V::as_bool) {
            cur["bar"]["visible"] = json!(v);
        }
        if let Some(e) = bar.get("edge").and_then(V::as_str)
            && matches!(e, "top" | "bottom")
        {
            cur["bar"]["edge"] = json!(e);
        }
        if let Some(s) = bar.get("size").and_then(V::as_u64) {
            cur["bar"]["size"] = json!(s.clamp(34, 72));
        }
        if let Some(ah) = bar.get("autoHide").and_then(V::as_bool) {
            cur["bar"]["autoHide"] = json!(ah);
        }
        if let Some(b) = bar.get("blend").and_then(V::as_bool) {
            cur["bar"]["blend"] = json!(b);
        }
        if let Some(zones) = bar.get("zones").and_then(V::as_object) {
            for z in ["left", "center", "right"] {
                if let Some(act) = zones.get(z).and_then(V::as_str)
                    && matches!(
                        act,
                        "window"
                            | "today"
                            | "control"
                            | "startup"
                            | "clipboard"
                            | "capture"
                            | "nothing"
                    )
                {
                    cur["bar"]["zones"][z] = json!(act);
                }
            }
        }
    }

    if let Some(dock) = opt.get("dock").and_then(V::as_object) {
        if let Some(v) = dock.get("visible").and_then(V::as_bool) {
            cur["dock"]["visible"] = json!(v);
        }
        if let Some(e) = dock.get("edge").and_then(V::as_str)
            && matches!(e, "bottom" | "left" | "right")
        {
            cur["dock"]["edge"] = json!(e);
        }
        if let Some(s) = dock.get("size").and_then(V::as_u64) {
            cur["dock"]["size"] = json!(s.clamp(48, 104));
        }
        if let Some(ah) = dock.get("autoHide").and_then(V::as_bool) {
            cur["dock"]["autoHide"] = json!(ah);
        }
        if let Some(y) = dock.get("yields").and_then(V::as_bool) {
            cur["dock"]["yields"] = json!(y);
        }
        if let Some(sr) = dock.get("showRunning").and_then(V::as_bool) {
            cur["dock"]["showRunning"] = json!(sr);
        }
        if let Some(mg) = dock.get("magnify").and_then(V::as_bool) {
            cur["dock"]["magnify"] = json!(mg);
        }
    }

    if let Some(desk) = opt.get("desktop").and_then(V::as_object) {
        if let Some(c) = desk.get("clickAction").and_then(V::as_str)
            && matches!(c, "menu" | "launcher" | "none")
        {
            cur["desktop"]["clickAction"] = json!(c);
        }
        if let Some(si) = desk.get("showIcons").and_then(V::as_bool) {
            cur["desktop"]["showIcons"] = json!(si);
        }
        if let Some(ws) = desk.get("wheelSwitchDesktop").and_then(V::as_bool) {
            cur["desktop"]["wheelSwitchDesktop"] = json!(ws);
        }
    }

    config::write_atomic(
        &desktop_json_path(),
        serde_json::to_string_pretty(&cur)?.as_bytes(),
    )?;
    let mut data = read()?;
    data["ok"] = json!(true);
    Ok(data)
}

pub fn restore() -> Result<V> {
    let def = defaults();
    config::write_atomic(
        &desktop_json_path(),
        serde_json::to_string_pretty(&def)?.as_bytes(),
    )?;
    let mut data = read()?;
    data["ok"] = json!(true);
    Ok(data)
}
