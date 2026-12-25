//! Widget catalog and what each theme includes. A widget is a folder with `NAME.qml` and `widget.json`; some are NakarOS's (`nakar:`),
//! shared (`common:`), or from a theme (`theme:ID/`), which any other theme can use without copying it.
//! What the user changes is saved per theme in `~/.config/nakar/widgets.json`; untouched ones stay as the theme ships them.
use super::themes::{config_dir, data_dir, discover_themes, resolve_active_theme, write_atomic};
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Map, Value as V, json};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

fn file() -> PathBuf {
    config_dir().join("nakar/widgets.json")
}

pub(super) fn read_json(p: &Path) -> Option<V> {
    serde_json::from_str::<V>(&fs::read_to_string(p).ok()?)
        .ok()
        .filter(V::is_object)
}

fn saved() -> V {
    read_json(&file())
        .filter(|v| v["themes"].is_object())
        .unwrap_or_else(|| json!({"themes": {}}))
}

fn valid_name(n: &str) -> bool {
    n.starts_with(|c: char| c.is_ascii_uppercase())
        && n.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// What a theme says in the person's language: its `languages/es.json`, as `nakar.theme.text()` reads it.
pub(super) fn words(theme: &Path) -> V {
    let file = format!("languages/{}.json", nakar_language::locale());
    read_json(&theme.join(file)).unwrap_or_default()
}

/// A widget in that folder: `NAME/NAME.qml` with its manifest, or loose `NAME.qml` without one.
fn entry(dir: &Path, name: &str, usage: &str, words: &V) -> Option<V> {
    let say = |t: &str| {
        let own = words[t].as_str().or_else(|| words[t][""].as_str());
        own.map_or_else(|| nakar_language::of_data(t), String::from)
    };
    let folder = dir.join(name);
    let loose = !folder.join(format!("{name}.qml")).is_file();
    if loose && !dir.join(format!("{name}.qml")).is_file() {
        return None;
    }
    let f = read_json(&folder.join("widget.json")).unwrap_or_else(|| json!({}));
    let text = |k: &str| f[k].as_str().map(say).unwrap_or_default();
    let mut options = f["options"].as_array().cloned().unwrap_or_default();
    for o in &mut options {
        if let Some(l) = o["label"].as_str().map(say) {
            o["label"] = json!(l);
        }
        for c in o["choices"].as_array_mut().into_iter().flatten() {
            if let Some(l) = c["label"].as_str().map(say) {
                c["label"] = json!(l);
            }
        }
    }
    let preview = folder.join("preview.png");
    let measure = |k: &str, d: u64| f[k].as_u64().unwrap_or(d);
    Some(json!({
        "use": usage,
        "name": if f["name"].is_string() { text("name") } else { name.to_string() },
        "description": text("description"),
        "icon": f["icon"].as_str().unwrap_or("window"),
        "width": measure("width", 300).clamp(80, 1600),
        "height": measure("height", 160).clamp(40, 900),
        "options": options,
        "preview": if preview.is_file() { format!("file://{}", preview.display()) } else { String::new() },
    }))
}

fn in_folder(dir: &Path, prefix: &str, words: &V) -> Vec<V> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let n = e.file_name().into_string().ok()?;
            Some(n.strip_suffix(".qml").unwrap_or(&n).to_string())
        })
        .filter(|n| valid_name(n))
        .collect();
    names.sort();
    names.dedup();
    names
        .iter()
        .filter_map(|n| entry(dir, n, &format!("{prefix}{n}"), words))
        .collect()
}

/// `widgets/Mio.qml`, as a theme writes it in `theme.json`, is `theme:ID/Mio` to everyone else.
fn normal(usage: &str, theme: &str) -> String {
    match usage
        .strip_prefix("widgets/")
        .and_then(|r| r.strip_suffix(".qml"))
    {
        Some(n) => format!("theme:{theme}/{n}"),
        None => usage.to_string(),
    }
}

fn catalog(themes: &[V]) -> Vec<V> {
    let mut all = Vec::new();
    if let Ok(d) = super::data() {
        all.extend(in_folder(&d.join("base/widgets"), "nakar:", &V::Null));
    }
    all.extend(in_folder(
        &data_dir().join("nakar/widgets"),
        "common:",
        &V::Null,
    ));
    for w in &mut all {
        w["global"] = json!(true);
        w["owner"] = json!("");
    }
    for t in themes {
        let (Some(id), Some(path)) = (t["id"].as_str(), t["path"].as_str()) else {
            continue;
        };
        for mut w in in_folder(
            &Path::new(path).join("widgets"),
            &format!("theme:{id}/"),
            &words(Path::new(path)),
        ) {
            w["global"] = json!(false);
            w["owner"] = json!(id);
            w["ownerName"] = t["name"].clone();
            all.push(w);
        }
    }
    all
}

/// A theme's widgets: the ones it ships, with user changes overlaid, plus any added ones.
fn from_theme(theme: &V, chosen: &V, cat: &BTreeMap<String, V>) -> Vec<V> {
    let id = theme["id"].as_str().unwrap_or("");
    let path = theme["path"].as_str().unwrap_or("");
    let brings = read_json(&Path::new(path).join("theme.json"))
        .and_then(|t| t["widgets"].as_array().cloned())
        .unwrap_or_default();
    let mut output: Vec<V> = Vec::new();
    for mut w in brings {
        let Some(usage) = w["use"].as_str().map(|u| normal(u, id)) else {
            continue;
        };
        w["use"] = json!(usage);
        w["enabled"] = json!(true);
        w["fromTheme"] = json!(true);
        output.push(w);
    }
    for (usage, changes) in chosen.as_object().into_iter().flatten() {
        let Some(c) = changes.as_object() else {
            continue;
        };
        match output.iter_mut().find(|w| w["use"] == json!(usage)) {
            Some(w) => {
                w["changed"] = json!(true);
                for (k, v) in c {
                    w[k] = v.clone();
                }
            }
            None => {
                let mut w = V::Object(c.clone());
                w["use"] = json!(usage);
                output.push(w);
            }
        }
    }
    for w in &mut output {
        let f = cat.get(w["use"].as_str().unwrap_or(""));
        w["missing"] = json!(f.is_none());
        for k in ["width", "height"] {
            if !w[k].is_u64() {
                w[k] = f.map_or(json!(200), |f| f[k].clone());
            }
        }
        if !w["enabled"].is_boolean() {
            w["enabled"] = json!(true);
        }
    }
    output
}

/// Keeps only what can be changed, within bounds.
fn clean(changes: &V) -> Result<Map<String, V>> {
    let mut s = Map::new();
    for (k, v) in changes
        .as_object()
        .context(nakar_language::t("Expected a JSON object"))?
    {
        let valid = match k.as_str() {
            "enabled" | "above" => v.is_boolean(),
            "x" => matches!(v.as_str(), Some("left" | "center" | "right")),
            "y" => matches!(v.as_str(), Some("top" | "center" | "bottom")),
            "dx" | "dy" => v.as_i64().is_some_and(|n| n.abs() <= 8000),
            "margin" => v.as_u64().is_some_and(|n| n <= 200),
            "width" => v.as_u64().is_some_and(|n| (80..=1600).contains(&n)),
            "height" => v.as_u64().is_some_and(|n| (40..=900).contains(&n)),
            "options" => v.is_object(),
            _ => false,
        };
        ensure!(
            valid,
            "{}",
            nakar_language::tr!("Invalid value for “{key}”: {value}", key = k, value = v)
        );
        s.insert(k.clone(), v.clone());
    }
    Ok(s)
}

fn save(v: &V) -> Result<()> {
    write_atomic(&file(), serde_json::to_string_pretty(v)?.as_bytes())
}

pub fn order(args: &[String]) -> Result<()> {
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let themes = discover_themes();
    let exists = |id: &str| themes.iter().any(|t| t["id"] == json!(id));
    let mut st = saved();
    match args[..] {
        ["list"] => {}
        ["put", theme, usage, changes] => {
            ensure!(
                exists(theme),
                "{}",
                nakar_language::tr!("Couldn't find the “{name}” theme", name = theme)
            );
            let cat = catalog(&themes);
            let f = cat
                .iter()
                .find(|w| w["use"] == json!(usage))
                .with_context(|| {
                    nakar_language::tr!("There is no “{name}” widget", name = usage)
                })?;
            let changes = clean(&serde_json::from_str(changes)?)?;
            let before = st["themes"][theme][usage].as_object().cloned();
            let index = cat.iter().map(key).collect();
            let brings = themes
                .iter()
                .find(|t| t["id"] == json!(theme))
                .is_some_and(|t| {
                    from_theme(t, &json!({}), &index)
                        .iter()
                        .any(|w| w["use"] == json!(usage))
                });
            // One not shipped by the theme is saved in full: the desktop does not need to look up its size
            let mut w = before.unwrap_or_else(|| match brings {
                true => Map::new(),
                false => json!({"enabled": true, "x": "right", "y": "top", "width": f["width"], "height": f["height"]})
                    .as_object()
                    .cloned()
                    .unwrap_or_default(),
            });
            w.extend(changes);
            st["themes"][theme][usage] = V::Object(w);
            save(&st)?;
        }
        ["remove", theme, usage] => {
            if let Some(t) = st["themes"][theme].as_object_mut() {
                t.remove(usage);
                save(&st)?;
            }
        }
        ["restore", theme] => {
            if let Some(t) = st["themes"].as_object_mut() {
                t.remove(theme);
                save(&st)?;
            }
        }
        _ => bail!(
            "Usage: nakar desktop widgets list | put THEME WIDGET JSON | remove THEME WIDGET | restore THEME"
        ),
    }
    let cat = catalog(&themes);
    let index: BTreeMap<String, V> = cat.iter().map(key).collect();
    let saved = super::state()
        .ok()
        .and_then(|d| fs::read_to_string(d.join("theme")).ok());
    let active = resolve_active_theme(saved.as_deref(), &themes);
    let list: Vec<V> = themes
        .iter()
        .map(|t| {
            let id = t["id"].as_str().unwrap_or("");
            json!({"id": id, "name": t["name"], "path": t["path"], "active": t["path"] == json!(active), "moments": t["moments"], "widgets": from_theme(t, &st["themes"][id], &index)})
        })
        .collect();
    println!("{}", json!({"ok": true, "catalog": cat, "themes": list}));
    Ok(())
}

fn key(w: &V) -> (String, V) {
    (w["use"].as_str().unwrap_or("").to_string(), w.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn theme(dir: &Path, id: &str, widgets: &str) -> V {
        let d = dir.join(id);
        fs::create_dir_all(d.join("widgets/Letters")).unwrap();
        fs::write(d.join("widgets/Letters/Letters.qml"), "").unwrap();
        fs::write(
            d.join("widgets/Letters/widget.json"),
            r#"{"name":"Letters","width":420,"height":260}"#,
        )
        .unwrap();
        fs::write(d.join("widgets/Suelto.qml"), "").unwrap();
        fs::write(d.join("widgets/minuscula.qml"), "").unwrap();
        fs::write(
            d.join("theme.json"),
            format!(r#"{{"api":1,"widgets":{widgets}}}"#),
        )
        .unwrap();
        json!({"id": id, "name": id, "path": d.to_string_lossy()})
    }

    #[test]
    fn a_theme_uses_the_widget_of_another_and_each_remembers_its_own() {
        let tmp = tempfile::tempdir().unwrap();
        let a = theme(
            tmp.path(),
            "one",
            r#"[{"use":"widgets/Suelto.qml","width":300,"height":90}]"#,
        );
        let b = theme(tmp.path(), "two", "[]");
        let mut cat = BTreeMap::new();
        for t in [&a, &b] {
            let id = t["id"].as_str().unwrap();
            for w in in_folder(
                &Path::new(t["path"].as_str().unwrap()).join("widgets"),
                &format!("theme:{id}/"),
                &V::Null,
            ) {
                let (k, v) = key(&w);
                cat.insert(k, v);
            }
        }
        assert_eq!(
            cat.keys().collect::<Vec<_>>(),
            [
                "theme:one/Letters",
                "theme:one/Suelto",
                "theme:two/Letters",
                "theme:two/Suelto"
            ]
        );

        // "dos" takes "uno"'s cards, with their default size
        let w = from_theme(&b, &json!({"theme:one/Letters": {"x": "left"}}), &cat);
        assert_eq!(
            (w.len(), &w[0]["width"], &w[0]["missing"]),
            (1, &json!(420), &json!(false))
        );
        // Hiding a theme's built-in widget does not delete it, and does not affect the other theme
        let w = from_theme(&a, &json!({"theme:one/Suelto": {"enabled": false}}), &cat);
        assert_eq!(
            (&w[0]["enabled"], &w[0]["width"], &w[0]["fromTheme"]),
            (&json!(false), &json!(300), &json!(true))
        );
        assert_eq!(from_theme(&a, &json!({}), &cat)[0]["enabled"], json!(true));
        // If the owner is no longer there, say so
        assert_eq!(
            from_theme(&b, &json!({"theme:ido/X": {}}), &cat)[0]["missing"],
            json!(true)
        );
    }

    #[test]
    fn only_the_valid_is_saved() {
        assert!(clean(&json!({"x": "left", "dx": -40, "options": {"a": 1}})).is_ok());
        for bad in [
            json!({"x": "up"}),
            json!({"width": 5}),
            json!({"use": "other"}),
            json!({"dx": 1e9}),
            json!([]),
        ] {
            assert!(clean(&bad).is_err(), "{bad}");
        }
    }
}
