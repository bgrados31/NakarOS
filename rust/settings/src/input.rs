//! Keyboard (`kxkbrc`/`kcminputrc`), mouse, and touchpad (`org.kde.KWin.InputDevice` + `kcminputrc`).
use super::*;
use zbus::blocking::{Connection, Proxy};

fn layouts_es() -> Vec<(&'static str, &'static str)> {
    vec![
        ("es", t("Spanish")),
        ("latam", t("Spanish (Latin America)")),
        ("us", t("English (United States)")),
        ("gb", t("English (United Kingdom)")),
        ("pt", t("Portuguese")),
        ("br", t("Portuguese (Brazil)")),
        ("fr", t("French")),
        ("de", t("German")),
        ("it", t("Italian")),
        ("jp", t("Japanese")),
        ("ru", t("Russian")),
    ]
}

pub fn layouts_available() -> Vec<V> {
    // Try to read evdev.xml if available; otherwise use the translated catalog.
    let cands = [
        env::var("XKB_CONFIG_ROOT")
            .ok()
            .map(|r| PathBuf::from(r).join("rules/evdev.xml")),
        Some(PathBuf::from(
            "/run/current-system/sw/share/X11/xkb/rules/evdev.xml",
        )),
        // Where NixOS leaves it
        Some(PathBuf::from("/etc/X11/xkb/rules/evdev.xml")),
        Some(PathBuf::from("/usr/share/X11/xkb/rules/evdev.xml")),
    ];
    let mut map_es: std::collections::HashMap<&str, &str> = layouts_es().into_iter().collect();
    // The list starts by saying how it is written (a DTD), which is refused unless asked for: without it there are no variants
    for path in cands.into_iter().flatten() {
        if let Ok(xml) = fs::read_to_string(&path)
            && let Ok(doc) = roxmltree::Document::parse_with_options(
                &xml,
                roxmltree::ParsingOptions {
                    allow_dtd: true,
                    ..Default::default()
                },
            )
        {
            let mut list = Vec::new();
            for lay in doc.descendants().filter(|n| n.has_tag_name("layout")) {
                let Some(ci) = lay.children().find(|n| n.has_tag_name("configItem")) else {
                    continue;
                };
                let code = ci
                    .children()
                    .find(|n| n.has_tag_name("name"))
                    .and_then(|n| n.text())
                    .unwrap_or("")
                    .trim();
                let desc = ci
                    .children()
                    .find(|n| n.has_tag_name("description"))
                    .and_then(|n| n.text())
                    .unwrap_or(code)
                    .trim();
                if code.is_empty() {
                    continue;
                }
                let name = map_es.remove(code).unwrap_or(desc);
                let mut variants = Vec::new();
                if let Some(vl) = lay.children().find(|n| n.has_tag_name("variantList")) {
                    for var in vl.children().filter(|n| n.has_tag_name("variant")) {
                        if let Some(vci) = var.children().find(|n| n.has_tag_name("configItem")) {
                            let vc = vci
                                .children()
                                .find(|n| n.has_tag_name("name"))
                                .and_then(|n| n.text())
                                .unwrap_or("");
                            let vd = vci
                                .children()
                                .find(|n| n.has_tag_name("description"))
                                .and_then(|n| n.text())
                                .unwrap_or(vc);
                            if !vc.is_empty() {
                                variants.push(json!({"id": vc, "name": vd}));
                            }
                        }
                    }
                }
                list.push(json!({"id": code, "name": name, "variants": variants}));
            }
            if !list.is_empty() {
                return list;
            }
        }
    }
    // Fallback to XKB evdev.lst / base.lst if evdev.xml is not present
    let lst_cands = [
        env::var("XKB_CONFIG_ROOT")
            .ok()
            .map(|r| PathBuf::from(r).join("rules/evdev.lst")),
        Some(PathBuf::from(
            "/run/current-system/sw/share/X11/xkb/rules/evdev.lst",
        )),
        Some(PathBuf::from("/etc/X11/xkb/rules/evdev.lst")),
        Some(PathBuf::from("/usr/share/X11/xkb/rules/evdev.lst")),
        Some(PathBuf::from("/usr/share/X11/xkb/rules/base.lst")),
    ];
    for path in lst_cands.into_iter().flatten() {
        if let Ok(txt) = fs::read_to_string(&path) {
            let mut in_layout = false;
            let mut list = Vec::new();
            for raw in txt.lines() {
                let l = raw.trim();
                if l.starts_with("! ") {
                    in_layout = l == "! layout"; // untranslated
                    continue;
                }
                if !in_layout || l.is_empty() {
                    continue;
                }
                if let Some((code, desc)) = l.split_once(char::is_whitespace) {
                    let c = code.trim();
                    let d = desc.trim();
                    if !c.is_empty() {
                        let name = map_es.remove(c).unwrap_or(d);
                        list.push(json!({"id": c, "name": name, "variants": []}));
                    }
                }
            }
            if !list.is_empty() {
                return list;
            }
        }
    }
    layouts_es()
        .into_iter()
        .map(|(id, name)| json!({"id": id, "name": name, "variants": []}))
        .collect()
}

fn devices_kwin(session: Option<&Connection>) -> (Vec<V>, Vec<V>, Vec<V>, Vec<V>) {
    let mut mice = Vec::new();
    let mut touchpads = Vec::new();
    let mut touchscreens = Vec::new();
    let mut tablets = Vec::new();
    let Some(bus) = session else {
        return (mice, touchpads, touchscreens, tablets);
    };
    let Ok(mgr) = Proxy::new(
        bus,
        "org.kde.KWin",
        "/org/kde/KWin/InputDevice",
        "org.kde.KWin.InputDeviceManager",
    ) else {
        return (mice, touchpads, touchscreens, tablets);
    };
    let Ok(names) = mgr.get_property::<Vec<String>>("devicesSysNames") else {
        return (mice, touchpads, touchscreens, tablets);
    };
    for sys in names {
        let path = format!("/org/kde/KWin/InputDevice/{sys}");
        let Ok(dev) = Proxy::new(
            bus,
            "org.kde.KWin",
            path.as_str(),
            "org.kde.KWin.InputDevice",
        ) else {
            continue;
        };
        let dname = dev
            .get_property::<String>("name")
            .unwrap_or_else(|_| sys.clone());
        let is_touch = dev.get_property::<bool>("touch").unwrap_or(false);
        let is_tablet = dev.get_property::<bool>("tabletTool").unwrap_or(false)
            || dev.get_property::<bool>("tabletPad").unwrap_or(false);
        if is_tablet {
            tablets.push(json!({
                "id": sys,
                "name": dname,
                "output": dev.get_property::<String>("outputName").unwrap_or_default(),
            }));
            continue;
        }
        if is_touch {
            touchscreens.push(json!({
                "id": sys,
                "name": dname,
                "enabled": dev.get_property::<bool>("enabled").unwrap_or(true),
                "output": dev.get_property::<String>("outputName").unwrap_or_default(),
            }));
            continue;
        }
        let pointer = dev.get_property::<bool>("pointer").unwrap_or(false);
        if !pointer {
            continue;
        }
        let touchpad = dev.get_property::<bool>("touchpad").unwrap_or(false);
        let item = json!({
            "id": sys,
            "name": dname,
            "speed": dev.get_property::<f64>("pointerAcceleration").unwrap_or(0.0),
            "flat": dev.get_property::<bool>("pointerAccelerationProfileFlat").unwrap_or(false),
            "leftHanded": dev.get_property::<bool>("leftHanded").unwrap_or(false),
            "naturalScroll": dev.get_property::<bool>("naturalScroll").unwrap_or(false),
            "tapToClick": dev.get_property::<bool>("tapToClick").unwrap_or(true),
            "disableWhileTyping": dev.get_property::<bool>("disableWhileTyping").unwrap_or(true),
        });
        if touchpad {
            touchpads.push(item);
        } else {
            mice.push(item);
        }
    }
    (mice, touchpads, touchscreens, tablets)
}

/// The keyboard chosen when installing: (layouts, variants). KWin uses it until the person picks another in Settings.
fn installed_layout() -> (String, String) {
    let file = env::var("NAKAR_XORG_KEYBOARD")
        .unwrap_or_else(|_| "/etc/X11/xorg.conf.d/00-keyboard.conf".into());
    let text = fs::read_to_string(file).unwrap_or_default();
    let option = |name: &str| {
        text.lines().find_map(|l| {
            let mut parts = l
                .trim()
                .strip_prefix("Option")?
                .split('"')
                .skip(1)
                .step_by(2);
            (parts.next()? == name).then(|| parts.next().unwrap_or_default().to_string())
        })
    };
    let layout = option("XkbLayout").filter(|l| !l.is_empty());
    match layout {
        Some(l) => (l, option("XkbVariant").unwrap_or_default()),
        None => ("es".into(), String::new()),
    }
}

pub fn read(session: Option<&Connection>) -> Result<V> {
    let cfg = config::config_dir();
    let kxkb = cfg.join("kxkbrc");
    let kcm = cfg.join("kcminputrc");

    let (own_layout, own_variant) = installed_layout();
    let chosen = config::ini_get(&kxkb, "Layout", "LayoutList");
    let variant_list = match &chosen {
        Some(_) => config::ini_get(&kxkb, "Layout", "VariantList").unwrap_or_default(),
        None => own_variant,
    };
    let layouts: Vec<String> = chosen
        .unwrap_or_else(|| own_layout.clone())
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
        .collect();
    let variants: Vec<String> = variant_list
        .split(',')
        .map(|s| s.trim().to_string())
        .collect();
    let repeat_rate: u32 = config::ini_get(&kcm, "Keyboard", "RepeatRate")
        .and_then(|s| s.parse().ok())
        .unwrap_or(25);
    let repeat_delay: u32 = config::ini_get(&kcm, "Keyboard", "RepeatDelay")
        .and_then(|s| s.parse().ok())
        .unwrap_or(600);
    let numlock = match config::ini_get(&kcm, "Keyboard", "NumLock").as_deref() {
        Some("0") => "on",
        Some("1") => "off",
        _ => "keep",
    };

    let mouse_speed: f64 = config::ini_get(&kcm, "Mouse", "XLbInptPointerAcceleration")
        .and_then(|s| s.parse().ok())
        .unwrap_or(0.0);
    let mouse_flat =
        config::ini_get(&kcm, "Mouse", "XLbInptAccelProfileFlat").is_some_and(|s| s == "true");
    let mouse_left =
        config::ini_get(&kcm, "Mouse", "XLbInptLeftHanded").is_some_and(|s| s == "true");
    let mouse_natural =
        config::ini_get(&kcm, "Mouse", "XLbInptNaturalScroll").is_some_and(|s| s == "true");

    let tp_tap = config::ini_get(&kcm, "Touchpad", "tapToClick").is_none_or(|s| s != "false");
    let tp_dwt =
        config::ini_get(&kcm, "Touchpad", "disableWhileTyping").is_none_or(|s| s != "false");
    let tp_natural =
        config::ini_get(&kcm, "Touchpad", "naturalScroll").is_none_or(|s| s != "false");
    let tp_speed: f64 = config::ini_get(&kcm, "Touchpad", "pointerAcceleration")
        .and_then(|s| s.parse().ok())
        .unwrap_or(0.0);

    let compose_key = config::ini_get(&kxkb, "Layout", "Options")
        .unwrap_or_default()
        .split(',')
        .map(str::trim)
        .find(|s| s.starts_with("compose:"))
        .unwrap_or("")
        .to_string();

    let tp_two_finger =
        config::ini_get(&kcm, "Touchpad", "scrollTwoFinger").is_none_or(|s| s != "false");
    let tp_click_method = config::ini_get(&kcm, "Touchpad", "clickMethod")
        .filter(|s| matches!(s.as_str(), "areas" | "clickfinger"))
        .unwrap_or_else(|| "clickfinger".into());

    let ts_enabled = config::ini_get(&kcm, "TouchScreen", "enabled").is_none_or(|s| s != "false");
    let tablet_left = config::ini_get(&kcm, "Tablet", "leftHanded").is_some_and(|s| s == "true");
    let tablet_mode = config::ini_get(&kcm, "Tablet", "areaMode")
        .filter(|s| matches!(s.as_str(), "full" | "proportional"))
        .unwrap_or_else(|| "proportional".into());

    let (mice, touchpads, touchscreens, tablets) = devices_kwin(session);

    let mut modified = Vec::new();
    if layouts.join(",") != own_layout
        || repeat_rate != 25
        || repeat_delay != 600
        || numlock != "keep"
        || !compose_key.is_empty()
    {
        modified.push("keyboard");
    }
    if mouse_speed.abs() > 0.01 || mouse_flat || mouse_left || mouse_natural {
        modified.push("mouse");
    }
    if tp_speed.abs() > 0.01
        || !tp_tap
        || !tp_dwt
        || !tp_natural
        || !tp_two_finger
        || tp_click_method != "clickfinger"
    {
        modified.push("touchpad");
    }

    Ok(json!({
        "keyboard": {
            "layouts": layouts,
            "variants": variants,
            "repeatRate": repeat_rate,
            "repeatDelay": repeat_delay,
            "numLock": numlock,
            "composeKey": compose_key,
            "available": layouts_available(),
        },
        "mouse": {
            "speed": mouse_speed,
            "flat": mouse_flat,
            "leftHanded": mouse_left,
            "naturalScroll": mouse_natural,
            "devices": mice,
        },
        "touchpad": {
            "present": !touchpads.is_empty(),
            "speed": tp_speed,
            "tapToClick": tp_tap,
            "disableWhileTyping": tp_dwt,
            "naturalScroll": tp_natural,
            "twoFingerScroll": tp_two_finger,
            "clickMethod": tp_click_method,
            "devices": touchpads,
        },
        "touchscreen": {
            "present": !touchscreens.is_empty(),
            "enabled": ts_enabled,
            "devices": touchscreens,
        },
        "tablet": {
            "present": !tablets.is_empty(),
            "leftHanded": tablet_left,
            "areaMode": tablet_mode,
            "devices": tablets,
        },
        "modified": modified,
    }))
}

pub fn apply(opt: &V, session: Option<&Connection>) -> Result<V> {
    let cfg = config::config_dir();
    let kxkb = cfg.join("kxkbrc");
    let kcm = cfg.join("kcminputrc");

    let mut kb_edits: Vec<(&str, &str, Option<String>)> = Vec::new();
    let mut kcm_edits: Vec<(&str, &str, Option<String>)> = Vec::new();

    if let Some(kb) = opt.get("keyboard").and_then(V::as_object) {
        if let Some(arr) = kb.get("layouts").and_then(V::as_array) {
            let list: Vec<&str> = arr.iter().filter_map(V::as_str).collect();
            if !list.is_empty() {
                kb_edits.push(("Layout", "Use", Some("true".into())));
                kb_edits.push(("Layout", "LayoutList", Some(list.join(","))));
            }
        }
        if let Some(arr) = kb.get("variants").and_then(V::as_array) {
            let list: Vec<&str> = arr.iter().filter_map(V::as_str).collect();
            kb_edits.push(("Layout", "VariantList", Some(list.join(","))));
        }
        if let Some(r) = kb.get("repeatRate").and_then(V::as_u64) {
            kcm_edits.push(("Keyboard", "RepeatRate", Some(r.clamp(1, 100).to_string())));
        }
        if let Some(d) = kb.get("repeatDelay").and_then(V::as_u64) {
            kcm_edits.push((
                "Keyboard",
                "RepeatDelay",
                Some(d.clamp(100, 2000).to_string()),
            ));
        }
        if let Some(nl) = kb.get("numLock").and_then(V::as_str) {
            let v = match nl {
                "on" => "0",
                "off" => "1",
                _ => "2",
            };
            kcm_edits.push(("Keyboard", "NumLock", Some(v.to_string())));
        }
        if let Some(ck) = kb.get("composeKey").and_then(V::as_str) {
            let existing = config::ini_get(&kxkb, "Layout", "Options").unwrap_or_default();
            let mut opts: Vec<String> = existing
                .split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty() && !s.starts_with("compose:"))
                .map(ToString::to_string)
                .collect();
            if !ck.is_empty() {
                opts.push(ck.to_string());
            }
            kb_edits.push(("Layout", "ResetOldOptions", Some("true".into())));
            kb_edits.push(("Layout", "Options", Some(opts.join(","))));
        }
    }

    if let Some(m) = opt.get("mouse").and_then(V::as_object) {
        if let Some(s) = m.get("speed").and_then(V::as_f64) {
            kcm_edits.push((
                "Mouse",
                "XLbInptPointerAcceleration",
                Some(format!("{:.2}", s.clamp(-1.0, 1.0))),
            ));
        }
        if let Some(f) = m.get("flat").and_then(V::as_bool) {
            kcm_edits.push(("Mouse", "XLbInptAccelProfileFlat", Some(f.to_string())));
        }
        if let Some(l) = m.get("leftHanded").and_then(V::as_bool) {
            kcm_edits.push(("Mouse", "XLbInptLeftHanded", Some(l.to_string())));
        }
        if let Some(n) = m.get("naturalScroll").and_then(V::as_bool) {
            kcm_edits.push(("Mouse", "XLbInptNaturalScroll", Some(n.to_string())));
        }
        apply_devices_dbus(session, Kind::Mouse, m);
    }

    if let Some(tp) = opt.get("touchpad").and_then(V::as_object) {
        if let Some(s) = tp.get("speed").and_then(V::as_f64) {
            kcm_edits.push((
                "Touchpad",
                "pointerAcceleration",
                Some(format!("{:.2}", s.clamp(-1.0, 1.0))),
            ));
        }
        if let Some(t) = tp.get("tapToClick").and_then(V::as_bool) {
            kcm_edits.push(("Touchpad", "tapToClick", Some(t.to_string())));
        }
        if let Some(d) = tp.get("disableWhileTyping").and_then(V::as_bool) {
            kcm_edits.push(("Touchpad", "disableWhileTyping", Some(d.to_string())));
        }
        if let Some(n) = tp.get("naturalScroll").and_then(V::as_bool) {
            kcm_edits.push(("Touchpad", "naturalScroll", Some(n.to_string())));
        }
        if let Some(tf) = tp.get("twoFingerScroll").and_then(V::as_bool) {
            kcm_edits.push(("Touchpad", "scrollTwoFinger", Some(tf.to_string())));
        }
        if let Some(cm) = tp.get("clickMethod").and_then(V::as_str)
            && matches!(cm, "areas" | "clickfinger")
        {
            kcm_edits.push(("Touchpad", "clickMethod", Some(cm.to_string())));
        }
        apply_devices_dbus(session, Kind::Touchpad, tp);
    }

    if let Some(ts) = opt.get("touchscreen").and_then(V::as_object)
        && let Some(en) = ts.get("enabled").and_then(V::as_bool)
    {
        kcm_edits.push(("TouchScreen", "enabled", Some(en.to_string())));
        apply_devices_dbus(session, Kind::Touchscreen, ts);
    }

    if let Some(tb) = opt.get("tablet").and_then(V::as_object) {
        if let Some(lh) = tb.get("leftHanded").and_then(V::as_bool) {
            kcm_edits.push(("Tablet", "leftHanded", Some(lh.to_string())));
            apply_devices_dbus(session, Kind::Tablet, tb);
        }
        if let Some(am) = tb.get("areaMode").and_then(V::as_str)
            && matches!(am, "full" | "proportional")
        {
            kcm_edits.push(("Tablet", "areaMode", Some(am.to_string())));
        }
    }

    // A mouse plugged in tomorrow starts like the ones of today
    for (from, to) in [
        ("Mouse", "Libinput][Defaults][Pointer"),
        ("Touchpad", "Libinput][Defaults][Touchpad"),
    ] {
        let Some(group) = opt.get(from.to_lowercase().as_str()).and_then(V::as_object) else {
            continue;
        };
        for (key, name) in [
            ("leftHanded", "LeftHanded"),
            ("naturalScroll", "NaturalScroll"),
            ("tapToClick", "TapToClick"),
            ("disableWhileTyping", "DisableWhileTyping"),
        ] {
            if let Some(on) = group.get(key).and_then(V::as_bool) {
                kcm_edits.push((to, name, Some(on.to_string())));
            }
        }
        if let Some(s) = group.get("speed").and_then(V::as_f64) {
            let s = format!("{:.3}", s.clamp(-1.0, 1.0));
            kcm_edits.push((to, "PointerAcceleration", Some(s)));
        }
        if let Some(flat) = group.get("flat").and_then(V::as_bool) {
            let profile = if flat { "1" } else { "2" };
            kcm_edits.push((to, "PointerAccelerationProfile", Some(profile.into())));
        }
    }
    config::ini_tell(session, &kxkb, &kb_edits)?;
    config::ini_tell(session, &kcm, &kcm_edits)?;

    // Notifies KWin and the layout manager to apply immediately.
    if let Some(bus) = session {
        if let Ok(p) = Proxy::new(bus, "org.kde.KWin", "/KWin", "org.kde.KWin") {
            let _ = p.call::<_, _, ()>("reconfigure", &());
        }
        if !kb_edits.is_empty()
            && let Ok(p) = Proxy::new(
                bus,
                "org.kde.keyboard",
                "/Layouts",
                "org.kde.KeyboardLayouts",
            )
        {
            let _ = p.call::<_, _, ()>("reloadConfig", &());
        }
    }

    let mut data = read(session)?;
    data["ok"] = json!(true);
    Ok(data)
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Mouse,
    Touchpad,
    Touchscreen,
    Tablet,
}

/// Changes it right now on the devices that are plugged in. KWin remembers it for each one.
fn apply_devices_dbus(session: Option<&Connection>, kind: Kind, vals: &serde_json::Map<String, V>) {
    let Some(bus) = session else { return };
    let Ok(mgr) = Proxy::new(
        bus,
        "org.kde.KWin",
        "/org/kde/KWin/InputDevice",
        "org.kde.KWin.InputDeviceManager",
    ) else {
        return;
    };
    let Ok(names) = mgr.get_property::<Vec<String>>("devicesSysNames") else {
        return;
    };
    let target_id = vals.get("device").and_then(V::as_str);
    for sys in names {
        if let Some(id) = target_id
            && id != sys
        {
            continue;
        }
        let path = format!("/org/kde/KWin/InputDevice/{sys}");
        let Ok(dev) = Proxy::new(
            bus,
            "org.kde.KWin",
            path.as_str(),
            "org.kde.KWin.InputDevice",
        ) else {
            continue;
        };
        let is = |name: &str| dev.get_property::<bool>(name).unwrap_or(false);
        let this = if is("tabletTool") || is("tabletPad") {
            Kind::Tablet
        } else if is("touch") {
            Kind::Touchscreen
        } else if is("touchpad") {
            Kind::Touchpad
        } else if is("pointer") {
            Kind::Mouse
        } else {
            continue;
        };
        if this != kind {
            continue;
        }
        if kind == Kind::Touchscreen {
            if let Some(on) = vals.get("enabled").and_then(V::as_bool) {
                let _ = dev.set_property("enabled", on);
            }
            continue;
        }
        if let Some(s) = vals.get("speed").and_then(V::as_f64) {
            let _ = dev.set_property("pointerAcceleration", s.clamp(-1.0, 1.0));
        }
        if let Some(f) = vals.get("flat").and_then(V::as_bool) {
            let _ = dev.set_property("pointerAccelerationProfileFlat", f);
        }
        if let Some(l) = vals.get("leftHanded").and_then(V::as_bool) {
            let _ = dev.set_property("leftHanded", l);
        }
        if let Some(n) = vals.get("naturalScroll").and_then(V::as_bool) {
            let _ = dev.set_property("naturalScroll", n);
        }
        if let Some(t) = vals.get("tapToClick").and_then(V::as_bool) {
            let _ = dev.set_property("tapToClick", t);
        }
        if let Some(d) = vals.get("disableWhileTyping").and_then(V::as_bool) {
            let _ = dev.set_property("disableWhileTyping", d);
        }
    }
}

pub fn restore(session: Option<&Connection>) -> Result<V> {
    let (layout, variant) = installed_layout();
    apply(
        &json!({
            "keyboard": {
                "layouts": layout.split(',').collect::<Vec<_>>(),
                "variants": variant.split(',').collect::<Vec<_>>(),
                "repeatRate": 25,
                "repeatDelay": 600,
                "numLock": "keep",
                "composeKey": "",
            },
            "mouse": {
                "speed": 0.0,
                "flat": false,
                "leftHanded": false,
                "naturalScroll": false,
            },
            "touchpad": {
                "speed": 0.0,
                "tapToClick": true,
                "disableWhileTyping": true,
                "naturalScroll": true,
                "twoFingerScroll": true,
                "clickMethod": "clickfinger",
            },
        }),
        session,
    )
}
