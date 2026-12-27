//! Global shortcuts (`org.kde.KGlobalAccel`, `kglobalshortcutsrc`, and `base/nakar-shortcuts.desktop`).
use super::*;
use std::collections::BTreeMap;
use zbus::blocking::{Connection, Proxy};

#[derive(Clone)]
struct Shortcut {
    component: String,
    group: String,
    action: String,
    label: String,
    keys: String,
    default_keys: String,
    command: String,
    custom: bool,
}

/// The shortcuts that repeat while held down: they are described in the same `.desktop`, but outside its `Actions`,
/// and `nakar service` is the one that registers them.
pub const HELD: &str = "nakar-keys";
const PRESSED: &str = "nakar-shortcuts.desktop";

/// (action, name, Qt key codes) of the ones that repeat.
pub fn held() -> Vec<(String, String, Vec<i32>)> {
    load_nakar_desktop()
        .into_iter()
        .filter(|a| a.component == HELD)
        .map(|a| (a.action, a.label, codes(&a.default_keys)))
        .collect()
}

fn own_json_path() -> PathBuf {
    config::config_dir().join("nakar/shortcuts-own.json")
}

fn load_own() -> Vec<Shortcut> {
    let Ok(txt) = fs::read_to_string(own_json_path()) else {
        return Vec::new();
    };
    let Ok(v) = serde_json::from_str::<V>(&txt) else {
        return Vec::new();
    };
    v.as_array()
        .into_iter()
        .flatten()
        .filter_map(|item| {
            let action = item["action"].as_str()?.to_string();
            let label = item["label"].as_str().unwrap_or(&action).to_string();
            let command = item["command"].as_str().unwrap_or("").to_string();
            let keys = item["keys"].as_str().unwrap_or("").to_string();
            Some(Shortcut {
                component: "nakar-own".into(),
                group: "Atajos propios".into(), // untranslated
                action,
                label,
                keys,
                default_keys: String::new(),
                command,
                custom: true,
            })
        })
        .collect()
}

fn save_own(items: &[Shortcut]) -> Result<()> {
    let arr: Vec<V> = items
        .iter()
        .map(|a| {
            json!({
                "action": a.action,
                "label": a.label,
                "command": a.command,
                "keys": a.keys,
            })
        })
        .collect();
    config::write_atomic(
        &own_json_path(),
        serde_json::to_string_pretty(&arr)?.as_bytes(),
    )
}

fn nakar_shortcuts_path() -> Option<PathBuf> {
    let mut cands = Vec::new();
    if let Ok(d) = env::var("NAKAR_DATA")
        && !d.is_empty()
    {
        cands.push(PathBuf::from(d).join("base/nakar-shortcuts.desktop"));
    }
    cands.push(PathBuf::from("base/nakar-shortcuts.desktop"));
    cands.push(PathBuf::from("../base/nakar-shortcuts.desktop"));
    cands.push(PathBuf::from("../../base/nakar-shortcuts.desktop"));
    if let Ok(exe) = env::current_exe()
        && let Some(p) = exe.parent().and_then(Path::parent)
    {
        cands.push(p.join("share/kglobalaccel/nakar-shortcuts.desktop"));
    }
    cands.into_iter().find(|p| p.is_file())
}

fn load_nakar_desktop() -> Vec<Shortcut> {
    let txt = nakar_shortcuts_path()
        .and_then(|p| fs::read_to_string(p).ok())
        .unwrap_or_default();
    parse_desktop(&txt)
}

fn parse_desktop(txt: &str) -> Vec<Shortcut> {
    let actions: Vec<&str> = txt
        .lines()
        .find_map(|l| l.strip_prefix("Actions="))
        .map(|l| l.split(';').collect())
        .unwrap_or_default();
    let mut out = Vec::new();
    let mut cur_action = String::new();
    let mut cur_name = String::new();
    let mut cur_keys = String::new();

    let flush =
        |out: &mut Vec<Shortcut>, act: &mut String, name: &mut String, keys: &mut String| {
            if !act.is_empty() {
                out.push(Shortcut {
                    component: if actions.contains(&act.as_str()) {
                        PRESSED
                    } else {
                        HELD
                    }
                    .into(),
                    group: "NakarOS".into(),
                    action: act.clone(),
                    label: if name.is_empty() {
                        act.clone()
                    } else {
                        name.clone()
                    },
                    keys: keys.clone(),
                    default_keys: keys.clone(),
                    command: String::new(),
                    custom: false,
                });
            }
            act.clear();
            name.clear();
            keys.clear();
        };

    for raw in txt.lines() {
        let l = raw.trim();
        if l.starts_with('[') && l.ends_with(']') {
            flush(&mut out, &mut cur_action, &mut cur_name, &mut cur_keys);
            if let Some(rest) = l
                .strip_prefix("[Desktop Action ") // untranslated
                .and_then(|s| s.strip_suffix(']'))
            {
                cur_action = rest.trim().to_string();
            }
            continue;
        }
        if cur_action.is_empty() {
            continue;
        }
        if let Some(v) = l.strip_prefix("Name=") {
            cur_name = v.trim().to_string();
        } else if let Some(v) = l.strip_prefix("X-KDE-Shortcuts=") {
            // Keys are comma-separated here without spaces
            cur_keys = v.trim().split(',').collect::<Vec<_>>().join(", ");
        }
    }
    flush(&mut out, &mut cur_action, &mut cur_name, &mut cur_keys);
    out
}

fn normalize_group(raw: &str) -> String {
    // untranslated: from here
    match raw {
        "NakarOS" => "NakarOS".into(),
        "Atajos propios" | "Tus atajos" => t("Your shortcuts").into(),
        "KDE Keyboard Layout Switcher" | "Teclado" => "Teclado".into(),
        "KWin" | "kwin" | "Ventanas" => "Ventanas".into(),
        "ksmserver" | "Sesión" | "Gestión de energía" | "org_kde_powerdevil" | "Sistema" => {
            "Sistema".into()
        }
        "plasmashell" | "Gestor de actividades" | "Escritorio" | "Escritorios" => {
            "Escritorios".into()
        }
        "Controlador multimedia" | "Volumen del sonido" | "mediacontrol" | "kmix" => {
            t("Sound & media").into()
        }
        "kaccess" | "Accesibilidad" => "Accesibilidad".into(),
        other => other.into(),
    }
    // untranslated: to here
}

fn seems_english_kde(desc: &str) -> bool {
    let prefixes = [
        "Switch ",
        "Walk ",
        "Show ",
        "Toggle ",
        "Window ",
        "Move ",
        "Activate ",
        "Cycle ",
        "Increase ",
        "Decrease ",
        "Quick Tile ", // untranslated
        "Kill ",
        "Suspend ",
        "Hibernate",
        "Lock ",
        "Log Out", // untranslated
        "Reboot",
        "Shut Down", // untranslated
        "MoveZoom",
    ];
    prefixes.iter().any(|p| desc.starts_with(p))
}

fn load_all() -> Vec<Shortcut> {
    let mut map: BTreeMap<(String, String), Shortcut> = BTreeMap::new();
    for a in load_nakar_desktop() {
        map.insert((a.component.clone(), a.action.clone()), a);
    }
    for a in load_own() {
        map.insert((a.component.clone(), a.action.clone()), a);
    }

    let rc = config::config_dir().join("kglobalshortcutsrc");
    if let Ok(txt) = fs::read_to_string(&rc) {
        let mut comp = String::new();
        let mut group_name = String::new();
        for raw in txt.lines() {
            let l = raw.trim();
            if l.starts_with('[') && l.ends_with(']') {
                let raw_sec = &l[1..l.len() - 1];
                comp = raw_sec
                    .strip_prefix("services][")
                    .unwrap_or(raw_sec)
                    .to_string();
                group_name = comp.clone();
                continue;
            }
            if comp.is_empty()
                || comp.ends_with("][Global Shortcuts]") // untranslated
                || comp.contains("][")
                || l.starts_with('#')
            {
                continue;
            }
            let Some((k, v)) = l.split_once('=') else {
                continue;
            };
            let key = k.trim();
            if key == "_k_friendly_name" {
                group_name = normalize_group(v.trim());
                continue;
            }
            // Until 0.1.4 the ones that repeat were with the others: what remains written there is nobody's
            if comp == PRESSED && map.contains_key(&(HELD.to_string(), key.to_string())) {
                continue;
            }
            let group_label = normalize_group(&group_name);
            let parts = keys::separate(v);
            let clean = |i: usize| {
                let s = parts.get(i).map_or("", String::as_str);
                keys::list(&s.replace('\t', ", "))
                    .into_iter()
                    .filter(|t| {
                        !t.eq_ignore_ascii_case("screensaver")
                            && !t.eq_ignore_ascii_case("none")
                            && !t.is_empty()
                    })
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            let (active, def) = (clean(0), clean(1));
            let raw_desc = parts
                .get(2)
                .map(|d| d.trim())
                .filter(|d| !d.is_empty())
                .unwrap_or(key);
            let desc = match raw_desc {
                "Switch to Next Keyboard Layout" => t("Switch to next keyboard layout"), // untranslated
                "Switch to Last-Used Keyboard Layout" => t("Switch to last-used keyboard layout"), // untranslated
                "Lock Session" => t("Lock session"), // untranslated
                "Window Maximize" => t("Maximize window"), // untranslated
                "Window Close" => t("Close window"), // untranslated
                "Window Minimize" => t("Minimize window"), // untranslated
                // untranslated: from here
                _ => match key {
                    "Switch to Next Keyboard Layout" => t("Switch to next keyboard layout"),
                    "Switch to Last-Used Keyboard Layout" => {
                        t("Switch to last-used keyboard layout")
                    }
                    "Lock Session" => t("Lock session"),
                    _ => raw_desc,
                },
                // untranslated: to here
            };

            let entry = map
                .entry((comp.clone(), key.to_string()))
                .or_insert_with(|| Shortcut {
                    component: comp.clone(),
                    group: group_label,
                    action: key.to_string(),
                    label: desc.to_string(),
                    keys: String::new(),
                    default_keys: def.clone(),
                    command: String::new(),
                    custom: false,
                });
            entry.keys = active;
            if entry.default_keys.is_empty() {
                entry.default_keys = def;
            }
        }
    }

    map.into_values().collect()
}

pub fn read() -> Result<V> {
    let all = load_all();
    let mut grouped: BTreeMap<String, Vec<V>> = BTreeMap::new();
    let mut modified = Vec::new();
    for a in all {
        if !a.custom && !a.component.contains("nakar") && seems_english_kde(&a.label) {
            continue;
        }
        let is_mod = a.custom || (!a.default_keys.is_empty() && a.keys != a.default_keys);
        if is_mod {
            modified.push(format!("{}:{}", a.component, a.action));
        }
        grouped.entry(a.group.clone()).or_default().push(json!({
            "component": a.component,
            "action": a.action,
            "label": a.label,
            "keys": a.keys,
            "defaultKeys": a.default_keys,
            "command": a.command,
            "custom": a.custom,
            "modified": is_mod,
        }));
    }
    let mut groups: Vec<V> = grouped
        .into_iter()
        .map(|(name, items)| json!({"name": name, "items": items}))
        .collect();
    // NakarOS groups and custom shortcuts first
    groups.sort_by_key(|g| {
        let n = g["name"].as_str().unwrap_or("");
        if n.contains("Nakar") {
            0
        } else if n.contains("own") || n.contains("Mis ") {
            1
        } else {
            2
        }
    });
    Ok(json!({"groups": groups, "modified": modified}))
}

/// Qt key codes for a list of combinations; empty if no keys remain.
fn codes(keys: &str) -> Vec<i32> {
    keys::list(keys)
        .iter()
        .filter_map(|k| keys::code(k))
        .collect()
}

/// Apply immediately: KWin holds shortcuts in memory and would otherwise overwrite with its own.
/// That is why this always runs before writing the file: anything KWin writes meanwhile will already be the new value.
fn notify_kglobalaccel(session: Option<&Connection>, a: &Shortcut, keys: &str) {
    let codes = codes(keys);
    // Any key unknown here stays in the file: KWin will read it on session start
    let (Some(bus), true) = (session, codes.len() == keys::list(keys).len()) else {
        return;
    };
    if let Ok(p) = Proxy::new(
        bus,
        "org.kde.kglobalaccel",
        "/kglobalaccel",
        "org.kde.KGlobalAccel",
    ) {
        let id = [&a.component, &a.action, &a.group, &a.label].map(String::as_str);
        // Each QKeySequence travels as four consecutive keys; only the first is used here
        let list: Vec<(Vec<i32>,)> = codes.into_iter().map(|c| (vec![c, 0, 0, 0],)).collect();
        let _ = p.call::<_, _, ()>("setForeignShortcutKeys", &(id.as_slice(), list));
    }
}

/// The section and value of an action in `kglobalshortcutsrc`.
fn input_rc(a: &Shortcut, keys: &str) -> (String, String) {
    let text = |k: &str| match keys::list(k).join("\t") {
        s if s.is_empty() => "none".to_string(),
        s => s,
    };
    if a.component.ends_with(".desktop") {
        // App shortcuts only store active keys: defaults live in their .desktop file
        let sec = format!("services][{}", a.component);
        (sec, keys::join(&[&text(keys)]))
    } else {
        let val = keys::join(&[&text(keys), &text(&a.default_keys), &a.label]);
        (a.component.clone(), val)
    }
}

pub fn change(opt: &V, session: Option<&Connection>) -> Result<V> {
    let component = opt["component"]
        .as_str()
        .filter(|s| !s.is_empty())
        .ok_or_else(|| failure("input", t("Missing shortcut component")))?;
    let action = opt["action"]
        .as_str()
        .filter(|s| !s.is_empty())
        .ok_or_else(|| failure("input", t("Missing shortcut action")))?;
    let keys = opt["keys"].as_str().unwrap_or("").trim();

    let all = load_all();
    let target = all
        .iter()
        .find(|a| a.component == component && a.action == action)
        .cloned()
        .unwrap_or_else(|| Shortcut {
            component: component.into(),
            group: component.into(),
            action: action.into(),
            label: action.into(),
            keys: String::new(),
            default_keys: String::new(),
            command: String::new(),
            custom: component == "nakar-own",
        });

    let wanted = codes(keys);
    ensure!(
        wanted.len() == keys::list(keys).len(),
        failure("input", t("That key combination cannot be used"))
    );
    let force = opt["force"].as_bool().unwrap_or(false);
    let rc = config::config_dir().join("kglobalshortcutsrc");
    if !wanted.is_empty() {
        for other in &all {
            if other.component == component && other.action == action {
                continue;
            }
            if codes(&other.keys).iter().any(|k| wanted.contains(k)) {
                if !force {
                    return Ok(json!({
                        "ok": false,
                        "error": nakar_language::tr!("“{name}” already uses that shortcut", name = other.label),
                        "code": "busy",
                        "owner": {
                            "component": other.component,
                            "action": other.action,
                            "label": other.label,
                        }
                    }));
                }
                let (osec, oval) = input_rc(other, "");
                notify_kglobalaccel(session, other, "");
                config::ini_patch(&rc, &[(osec.as_str(), other.action.as_str(), Some(oval))])?;
                if other.custom {
                    let mut own = load_own();
                    for p in &mut own {
                        if p.action == other.action {
                            p.keys.clear();
                        }
                    }
                    let _ = save_own(&own);
                }
            }
        }
    }

    let (section, val) = input_rc(&target, keys);
    notify_kglobalaccel(session, &target, keys);
    config::ini_patch(&rc, &[(section.as_str(), action, Some(val))])?;
    if target.custom {
        let mut own = load_own();
        for p in &mut own {
            if p.action == action {
                p.keys = keys.to_string();
            }
        }
        save_own(&own)?;
    }

    Ok(json!({
        "ok": true,
        "component": component,
        "action": action,
        "keys": keys,
    }))
}

pub fn create(opt: &V, session: Option<&Connection>) -> Result<V> {
    let label = opt["label"]
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| failure("input", t("Enter a name for the shortcut")))?;
    let command = opt["command"]
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| failure("input", t("Specify the app or command the shortcut runs")))?;
    let keys = opt["keys"].as_str().unwrap_or("").trim();
    if !keys.is_empty() {
        let wanted = codes(keys);
        ensure!(
            wanted.len() == keys::list(keys).len(),
            failure("input", t("That key combination cannot be used"))
        );
    }

    let slug: String = label
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect();
    let base = slug.trim_matches('-');
    let base = if base.is_empty() { "shortcut" } else { base };

    let mut own = load_own();
    let mut action = base.to_string();
    let mut idx = 2usize;
    while own.iter().any(|p| p.action == action) {
        action = format!("{base}-{idx}");
        idx += 1;
    }

    let fresh = Shortcut {
        component: "nakar-own".into(),
        group: "Atajos propios".into(), // untranslated
        action: action.clone(),
        label: label.to_string(),
        keys: String::new(),
        default_keys: String::new(),
        command: command.to_string(),
        custom: true,
    };
    own.push(fresh);
    save_own(&own)?;

    if !keys.is_empty() {
        let res = change(
            &json!({
                "component": "nakar-own",
                "action": action,
                "keys": keys,
                "force": opt["force"] == true,
            }),
            session,
        )?;
        if res["ok"] == false {
            own.retain(|p| p.action != action);
            let _ = save_own(&own);
            return Ok(res);
        }
    }

    let mut data = read()?;
    data["ok"] = json!(true);
    data["action"] = json!(action);
    Ok(data)
}

pub fn delete(opt: &V, session: Option<&Connection>) -> Result<V> {
    let action = opt["action"]
        .as_str()
        .filter(|s| !s.is_empty())
        .ok_or_else(|| failure("input", t("Missing shortcut to delete")))?;
    let mut own = load_own();
    let found = own.iter().find(|p| p.action == action).cloned();
    let Some(target) = found else {
        bail!(failure("format", t("Only custom shortcuts can be deleted")));
    };
    notify_kglobalaccel(session, &target, "");
    let rc = config::config_dir().join("kglobalshortcutsrc");
    let _ = config::ini_patch(&rc, &[("nakar-own", action, None)]);
    own.retain(|p| p.action != action);
    save_own(&own)?;
    let mut data = read()?;
    data["ok"] = json!(true);
    Ok(data)
}

pub fn remove(opt: &V, session: Option<&Connection>) -> Result<V> {
    let mut o = opt.clone();
    o["keys"] = json!("");
    change(&o, session)
}

pub fn restore(opt: &V, session: Option<&Connection>) -> Result<V> {
    let all = load_all();
    let rc = config::config_dir().join("kglobalshortcutsrc");

    if let (Some(comp), Some(act)) = (opt["component"].as_str(), opt["action"].as_str()) {
        let target = all
            .iter()
            .find(|a| a.component == comp && a.action == act)
            .ok_or_else(|| failure("format", t("Shortcut not found")))?;
        let (section, val) = input_rc(target, &target.default_keys);
        notify_kglobalaccel(session, target, &target.default_keys);
        config::ini_patch(&rc, &[(section.as_str(), act, Some(val))])?;
        return Ok(json!({"ok": true, "keys": target.default_keys}));
    }

    let mut edits: Vec<(String, String, String)> = Vec::new();
    for a in all.iter().filter(|a| a.keys != a.default_keys) {
        let (section, val) = input_rc(a, &a.default_keys);
        edits.push((section, a.action.clone(), val));
        notify_kglobalaccel(session, a, &a.default_keys);
    }
    let refs: Vec<(&str, &str, Option<String>)> = edits
        .iter()
        .map(|(c, a, v)| (c.as_str(), a.as_str(), Some(v.clone())))
        .collect();
    if !refs.is_empty() {
        config::ini_patch(&rc, &refs)?;
    }
    Ok(json!({"ok": true, "restored": edits.len()}))
}

#[test]
fn the_ones_held_down_go_apart() {
    let all = parse_desktop(
        "[Desktop Entry]\nActions=Start;\n\n[Desktop Action Start]\nName=Start\nX-KDE-Shortcuts=Meta\n\n\
         [Desktop Action VolumeUp]\nName=Volume up\nX-KDE-Shortcuts=Volume Up\n",
    );
    let seen: Vec<_> = all
        .iter()
        .map(|a| (a.component.as_str(), a.action.as_str(), codes(&a.keys)))
        .collect();
    assert_eq!(
        seen,
        [
            (PRESSED, "Start", vec![0x0100_0022]),
            (HELD, "VolumeUp", vec![0x0100_0072])
        ]
    );
}
