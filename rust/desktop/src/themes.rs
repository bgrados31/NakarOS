//! Theme catalog and wallpaper rotation for the reusable gallery (`ThemeGallery.qml`), desktop, and Settings.
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value as V, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs,
    io::{self, Read},
    path::{Path, PathBuf},
};

pub(super) fn config_dir() -> PathBuf {
    env::var_os("XDG_CONFIG_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| glib::home_dir().join(".config"))
}

/// What the desktop and the apps write in. They are made before anything opens: whoever watches a file in a folder that does not exist
/// yet never hears of it, and in the first session the changes would not show until signing in again.
pub(super) fn make_folders() {
    let state = env::var_os("XDG_STATE_HOME")
        .filter(|v| !v.is_empty())
        .map_or_else(|| glib::home_dir().join(".local/state"), PathBuf::from);
    for d in [config_dir(), state] {
        let _ = fs::create_dir_all(d.join("nakar"));
    }
}

pub(super) fn data_dir() -> PathBuf {
    env::var_os("XDG_DATA_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| glib::home_dir().join(".local/share"))
}

pub(super) fn write_atomic(dest: &Path, bytes: &[u8]) -> Result<()> {
    if let Some(dir) = dest.parent() {
        fs::create_dir_all(dir)?;
    }
    let tmp = tempfile::Builder::new()
        .prefix(".nakar-")
        .tempfile_in(dest.parent().unwrap_or(Path::new("/tmp")))?;
    fs::write(tmp.path(), bytes)?;
    tmp.persist(dest).map_err(|e| e.error)?;
    Ok(())
}

/// The screens a theme can fill at certain moments, in the order they are seen. `boot` and what remains after leaving (`off`) are drawn before
/// or after the desktop (`screens.rs`); the rest, by `base/Moments.qml`.
const MOMENTS: [&str; 4] = ["boot", "enter", "reload", "leave"];

fn moments_path() -> PathBuf {
    config_dir().join("nakar/moments.json")
}

/// `{"off": {"theme": ["leave"]}}`: what the person turned off.
fn moments_off() -> V {
    fs::read_to_string(moments_path())
        .ok()
        .and_then(|s| serde_json::from_str::<V>(&s).ok())
        .filter(|v| v["off"].is_object())
        .unwrap_or_else(|| json!({"off": {}}))
}

fn moments_of(raw: &V, id: &str, off: &V) -> Vec<V> {
    MOMENTS
        .iter()
        .filter(|k| {
            let m = &raw["moments"];
            match **k {
                "boot" => m["boot"].is_object(),
                "leave" => m["leave"].is_string() || m["off"].is_object(),
                k => m[k].is_string(),
            }
        })
        .map(|k| {
            let hushed = off["off"][id]
                .as_array()
                .is_some_and(|a| a.iter().any(|x| x == k));
            json!({"kind": k, "on": !hushed})
        })
        .collect()
}

/// `moment ID KIND on|off`
fn moment(id: &str, kind: &str, how: &str) -> Result<V> {
    ensure!(
        super::creator::id_valid(id) && MOMENTS.contains(&kind) && ["on", "off"].contains(&how),
        "Usage: nakar desktop themes moment ID boot|enter|reload|leave on|off"
    );
    let mut all = moments_off();
    let mut list: Vec<V> = all["off"][id].as_array().cloned().unwrap_or_default();
    list.retain(|x| x != kind);
    if how == "off" {
        list.push(json!(kind));
    }
    if let Some(o) = all["off"].as_object_mut() {
        if list.is_empty() {
            o.remove(id);
        } else {
            o.insert(id.into(), json!(list));
        }
    }
    write_atomic(
        &moments_path(),
        serde_json::to_string_pretty(&all)?.as_bytes(),
    )?;
    Ok(json!({"ok": true, "id": id, "off": list}))
}

pub(super) fn read_theme(dir: &Path) -> Option<V> {
    let raw: V = serde_json::from_str(&fs::read_to_string(dir.join("theme.json")).ok()?).ok()?;
    let id = dir.file_name()?.to_string_lossy().into_owned();
    // Ours are translated; the names a person gives to their own are theirs.
    let own = dir.starts_with(data_dir().join("nakar/themes"));
    let named = |s: &str| {
        if own {
            s.to_owned()
        } else {
            nakar_language::of_data(s)
        }
    };
    let name = named(raw["name"].as_str().unwrap_or(&id));
    let shape = raw["apps"]["shape"].as_str().unwrap_or("round");
    let angular = shape == "angular";
    let resolve = |rel: &str| -> String {
        if rel.is_empty() {
            return String::new();
        }
        let p = dir.join(rel);
        if p.exists() {
            format!("file://{}", p.to_string_lossy())
        } else {
            String::new()
        }
    };
    let light = {
        let c = &raw["colors"];
        json!({
            "surface": c["surface"].as_str().unwrap_or("#eef8f5"),
            "raised": c["raised"].as_str().unwrap_or("#ffffff"),
            "text": c["text"].as_str().unwrap_or("#07262f"),
            "muted": c["muted"].as_str().unwrap_or("#41626b"),
            "accent": c["accent"].as_str().unwrap_or("#ff6b4a"),
        })
    };
    let has_dark = raw.get("dark").is_some_and(V::is_object);
    let dark = if has_dark {
        let c = &raw["dark"]["colors"];
        json!({
            "surface": c["surface"].as_str().unwrap_or("#000000"),
            "raised": c["raised"].as_str().unwrap_or("#1c1c1f"),
            "text": c["text"].as_str().unwrap_or("#f4f4f5"),
            "muted": c["muted"].as_str().unwrap_or("#a3a3aa"),
            "accent": c["accent"].as_str().unwrap_or("#eceae4"),
        })
    } else {
        light.clone()
    };
    let mut wallpapers = Vec::new();
    for w in raw["wallpapers"].as_array().into_iter().flatten() {
        let wid = w["id"].as_str().unwrap_or("");
        if wid.is_empty() {
            continue;
        }
        let day_rel = w["day"].as_str().unwrap_or("");
        let night_rel = w["night"].as_str().unwrap_or(day_rel);
        let still_rel = |r: &str| {
            if r.ends_with(".mp4") || r.ends_with(".webm") {
                format!(
                    "{}.jpg",
                    r.trim_end_matches(".mp4").trim_end_matches(".webm")
                )
            } else {
                r.to_string()
            }
        };
        wallpapers.push(json!({
            "id": wid,
            "name": named(w["name"].as_str().unwrap_or(wid)),
            "day": resolve(&still_rel(day_rel)),
            "night": resolve(&still_rel(night_rel)),
        }));
    }
    Some(json!({
        "id": id,
        "name": name,
        "path": dir.to_string_lossy(),
        "own": own,
        "author": raw["author"].as_str().unwrap_or(""),
        "about": raw["about"].as_str().unwrap_or(""),
        "gallery": raw["gallery"]["id"].as_str().unwrap_or(""),
        "angular": angular,
        "radius": raw["radius"].as_u64().unwrap_or(if angular { 0 } else { 18 }),
        "hasDark": has_dark,
        "lightColors": light,
        "darkColors": dark,
        "wallpaper": resolve(raw["wallpaper"].as_str().unwrap_or("")),
        "wallpaperNight": resolve(raw["dark"]["wallpaper"].as_str().unwrap_or(raw["wallpaper"].as_str().unwrap_or(""))),
        "wallpapers": wallpapers,
        "moments": moments_of(&raw, &id, &moments_off()),
        "supports": raw["supports"].as_array().cloned().unwrap_or_default(),
    }))
}

pub(super) fn discover_themes() -> Vec<V> {
    let mut dirs = Vec::new();
    if let Ok(data) = super::data() {
        dirs.push(data.join("themes"));
    }
    dirs.push(data_dir().join("nakar/themes"));
    let mut found = Vec::new();
    for base in dirs {
        if let Ok(rd) = fs::read_dir(base) {
            for e in rd.flatten() {
                let p = e.path();
                if p.is_dir() && p.join("theme.json").is_file() {
                    found.push(p);
                }
            }
        }
    }
    if let Ok(extra) = env::var("NAKAR_THEMES_EXTRA") {
        for s in extra.split(':').filter(|x| !x.is_empty()) {
            let p = PathBuf::from(s);
            if p.join("theme.json").is_file() {
                found.push(p);
            }
        }
    }
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for d in found {
        let key = fs::canonicalize(&d)
            .unwrap_or_else(|_| d.clone())
            .to_string_lossy()
            .into_owned();
        if seen.insert(key)
            && let Some(meta) = read_theme(&d)
        {
            out.push(meta);
        }
    }
    out.sort_by(|a, b| a["name"].as_str().cmp(&b["name"].as_str()));
    out
}

pub(super) fn resolve_active_theme(saved: Option<&str>, themes: &[V]) -> String {
    if let Some(val) = saved.map(str::trim).filter(|s| !s.is_empty()) {
        if !val.contains('/') {
            if let Some(found) = themes.iter().find(|t| t["id"].as_str() == Some(val))
                && let Some(p) = found["path"].as_str()
            {
                return p.to_string();
            }
        } else if Path::new(val).join("theme.json").is_file() {
            return val.to_string();
        }
    }
    themes
        .iter()
        .find(|t| t["id"].as_str() == Some("tide"))
        .or_else(|| themes.first())
        .and_then(|t| t["path"].as_str())
        .unwrap_or("")
        .to_string()
}

fn value_to_save(path_or_id: &str, dir_factory: Option<&Path>) -> Result<(String, PathBuf)> {
    let p = if !path_or_id.contains('/') {
        let mut candidate = dir_factory
            .map(|d| d.join(path_or_id))
            .filter(|c| c.join("theme.json").is_file());
        if candidate.is_none() {
            let usr = data_dir().join("nakar/themes").join(path_or_id);
            if usr.join("theme.json").is_file() {
                candidate = Some(usr);
            }
        }
        candidate.with_context(|| {
            nakar_language::tr!("Couldn't find the “{name}” theme", name = path_or_id)
        })?
    } else {
        PathBuf::from(path_or_id)
    };
    ensure!(
        p.join("theme.json").is_file(),
        nakar_language::t("That folder does not contain a valid NakarOS theme")
    );
    let p_canon = fs::canonicalize(&p).unwrap_or_else(|_| p.clone());
    if let Some(fab) = dir_factory
        && let Ok(fab_canon) = fs::canonicalize(fab)
        && p_canon.parent() == Some(fab_canon.as_path())
        && let Some(id) = p_canon.file_name().and_then(|n| n.to_str())
    {
        return Ok((id.to_string(), p_canon));
    }
    Ok((p.to_string_lossy().into_owned(), p))
}

pub fn order(args: &[String]) -> Result<()> {
    let Some((op, rest)) = args.split_first() else {
        bail!(
            "Usage: nakar desktop themes list|apply|rotation|moment|screens|create|read|edit|palette|colors|export|inspect|import|delete"
        );
    };
    match op.as_str() {
        "list" => {
            let st = super::state()?;
            let themes = discover_themes();
            let raw_saved = fs::read_to_string(st.join("theme")).ok();
            let active = resolve_active_theme(raw_saved.as_deref(), &themes);
            let mode = fs::read_to_string(st.join("mode"))
                .ok()
                .and_then(|s| serde_json::from_str::<V>(&s).ok())
                .filter(V::is_object)
                .unwrap_or_else(|| json!({"mode": "light", "night": "19:00", "day": "06:30"}));
            let now = fs::read_to_string(st.join("mode-now"))
                .ok()
                .map(|s| s.trim().to_string())
                .unwrap_or_else(|| "light".into());
            let wp = fs::read_to_string(st.join("wallpaper"))
                .ok()
                .map(|s| s.trim().to_string())
                .unwrap_or_default();
            let ap_path = config_dir().join("nakar/appearance.json");
            let ap = fs::read_to_string(ap_path)
                .ok()
                .and_then(|s| serde_json::from_str::<V>(&s).ok())
                .filter(V::is_object)
                .unwrap_or_else(|| json!({}));
            println!(
                "{}",
                json!({
                    "ok": true,
                    "activeTheme": active,
                    "themes": themes,
                    "mode": mode["mode"].as_str().unwrap_or("light"),
                    "dark": now == "dark",
                    "night": mode["night"].as_str().unwrap_or("19:00"),
                    "day": mode["day"].as_str().unwrap_or("06:30"),
                    "wallpaper": wp,
                    "rotateEnabled": ap["rotateEnabled"].as_bool().unwrap_or(false),
                    "rotateMinutes": ap["rotateMinutes"].as_u64().unwrap_or(30),
                    "rotateDir": ap["rotateDir"].as_str().unwrap_or(""),
                })
            );
        }
        "apply" => {
            let [path] = rest else {
                bail!("Usage: nakar desktop themes apply ID|FOLDER");
            };
            let factory = super::data().ok().map(|d| d.join("themes"));
            let (saved, resolved) = value_to_save(path, factory.as_deref())?;
            let st = super::state()?;
            write_atomic(&st.join("theme"), saved.as_bytes())
                .context(nakar_language::t("Couldn't save active theme"))?;
            // If the newly applied theme draws its own lock screen, clear a stale built-in `nakar:*` selection so the theme's lock screen activates
            if let Ok(raw) = fs::read_to_string(resolved.join("theme.json"))
                && let Ok(v) = serde_json::from_str::<V>(&raw)
                && v["lock"]["view"].is_string()
            {
                let lf = config_dir().join("nakar/lock.json");
                if let Ok(txt) = fs::read_to_string(&lf)
                    && let Ok(cur) = serde_json::from_str::<V>(&txt)
                    && cur["id"].as_str().is_some_and(|id| id.starts_with("nakar:"))
                {
                    let _ = write_atomic(&lf, b"{}\n");
                }
            }
            super::mode::notify();
            println!(
                "{}",
                json!({
                    "ok": true,
                    "saved": saved,
                    "activeTheme": resolved.to_string_lossy()
                })
            );
        }
        "moment" => {
            let [id, kind, how] = rest else {
                bail!("Usage: nakar desktop themes moment ID boot|enter|reload|leave on|off");
            };
            println!("{}", moment(id, kind, how)?);
        }
        // The desktop asks for it whenever the theme or what is turned off changes
        "screens" => {
            let st = super::state()?;
            let saved = fs::read_to_string(st.join("theme")).ok();
            let dir = PathBuf::from(resolve_active_theme(saved.as_deref(), &discover_themes()));
            let raw: V = serde_json::from_str(&fs::read_to_string(dir.join("theme.json"))?)?;
            let id = dir.file_name().unwrap_or_default().to_string_lossy();
            let off: Vec<String> = moments_off()["off"][id.as_ref()]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|x| x.as_str().map(str::to_owned))
                .collect();
            println!("{}", super::screens::offer(&dir, &raw, &off)?);
        }
        "screens-check" => {
            let [dir] = rest else {
                bail!("Usage: nakar desktop themes screens-check FOLDER");
            };
            let raw: V =
                serde_json::from_str(&fs::read_to_string(Path::new(dir).join("theme.json"))?)?;
            super::screens::check(&raw, Path::new(dir))?;
            println!("{}", json!({"ok": true}));
        }
        "screens-keep" => {
            let [who] = rest else {
                bail!("Usage: nakar desktop themes screens-keep PERSON");
            };
            super::screens::keep(who)?;
        }
        "screens-left" => {
            let [picture] = rest else {
                bail!("Usage: nakar desktop themes screens-left PICTURE");
            };
            println!("{}", super::screens::left(Path::new(picture))?);
        }
        "screens-clear-left" => {
            super::screens::clear_left()?;
        }
        "rotation" => {
            let ap_path = config_dir().join("nakar/appearance.json");
            let mut ap = fs::read_to_string(&ap_path)
                .ok()
                .and_then(|s| serde_json::from_str::<V>(&s).ok())
                .filter(V::is_object)
                .unwrap_or_else(|| {
                    json!({
                        "fontSize": 10,
                        "fontScale": 1.0,
                        "transparency": true,
                        "rotateEnabled": false,
                        "rotateMinutes": 30,
                        "rotateDir": ""
                    })
                });
            let mut it = rest.iter();
            while let Some(a) = it.next() {
                match a.as_str() {
                    "--on" => ap["rotateEnabled"] = json!(true),
                    "--off" => ap["rotateEnabled"] = json!(false),
                    "--minutes" => {
                        if let Some(m) = it.next().and_then(|v| v.parse::<u64>().ok()) {
                            ap["rotateMinutes"] = json!(m.clamp(1, 1440));
                        }
                    }
                    "--folder" => {
                        if let Some(d) = it.next() {
                            ap["rotateDir"] = json!(d.trim());
                        }
                    }
                    _ => {}
                }
            }
            write_atomic(&ap_path, serde_json::to_string_pretty(&ap)?.as_bytes())?;
            println!(
                "{}",
                json!({
                    "ok": true,
                    "rotateEnabled": ap["rotateEnabled"],
                    "rotateMinutes": ap["rotateMinutes"],
                    "rotateDir": ap["rotateDir"]
                })
            );
        }
        _ => match super::creator::order(op, rest)? {
            Some(v) => println!("{v}"),
            None => bail!(
                "{}",
                nakar_language::tr!("Unknown theme command: {op}", op = op)
            ),
        },
    }
    Ok(())
}

/// Updates `[Greeter][LnF][General]` in `$XDG_CONFIG_HOME/kscreenlockerrc` reading JSON from stdin.
/// Single atomic write, only if content changed and never passing through a shell.
pub fn lock_look() -> Result<()> {
    let mut raw = String::new();
    io::stdin().read_to_string(&mut raw)?;
    let obj: BTreeMap<String, V> =
        serde_json::from_str(&raw).context(nakar_language::t("Invalid lock screen JSON"))?;
    let path = config_dir().join("kscreenlockerrc");
    let mut changed = update_ini_group(&path, "[Greeter][LnF][General]", &obj)?;
    if let Some(wp) = obj
        .get("wallpaper")
        .and_then(V::as_str)
        .filter(|s| !s.is_empty())
    {
        let mut g = BTreeMap::new();
        g.insert("WallpaperPlugin".into(), json!("org.kde.image"));
        changed |= update_ini_group(&path, "[Greeter]", &g)?;
        let mut wg = BTreeMap::new();
        wg.insert("Image".into(), json!(wp));
        changed |= update_ini_group(&path, "[Greeter][Wallpaper][org.kde.image][General]", &wg)?;
    }
    // The one of the theme can also be the one for signing in
    super::mode::notify();
    println!("{}", json!({"ok": true, "changed": changed}));
    Ok(())
}

fn escape_kconfig(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for (i, ch) in s.chars().enumerate() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            ' ' if i == 0 => out.push_str("\\s"),
            _ => out.push(ch),
        }
    }
    out
}

pub(super) fn update_ini_group(
    path: &Path,
    header: &str,
    vals: &BTreeMap<String, V>,
) -> Result<bool> {
    let original = match fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) if e.kind() == io::ErrorKind::NotFound => String::new(),
        Err(e) => {
            return Err(e).with_context(|| {
                nakar_language::tr!(
                    "Couldn't read {path} without losing its content",
                    path = path.display()
                )
            });
        }
    };

    let mut target_kv: Vec<(String, String)> = Vec::new();
    for (k, v) in vals {
        let raw = match v {
            V::String(x) => x.clone(),
            V::Bool(b) => b.to_string(),
            V::Number(n) => n.to_string(),
            _ => continue,
        };
        target_kv.push((k.clone(), escape_kconfig(&raw)));
    }

    // Keeps comments, blank lines, and unknown keys intact
    let mut out_lines: Vec<String> = Vec::new();
    let mut in_target = false;
    let mut found_group = false;
    let mut written_keys: BTreeSet<String> = BTreeSet::new();

    let flush_missing =
        |out: &mut Vec<String>, target: &[(String, String)], written: &mut BTreeSet<String>| {
            for (k, v) in target {
                if written.insert(k.clone()) {
                    out.push(format!("{k}={v}"));
                }
            }
        };

    for line in original.lines() {
        let t = line.trim();
        if t.starts_with('[') && t.ends_with(']') {
            if in_target {
                flush_missing(&mut out_lines, &target_kv, &mut written_keys);
            }
            in_target = t == header;
            if in_target {
                found_group = true;
            }
            out_lines.push(line.to_string());
            continue;
        }
        if in_target
            && !t.is_empty()
            && !t.starts_with('#')
            && !t.starts_with(';')
            && let Some((k, _)) = line.split_once('=')
        {
            let kt = k.trim();
            if let Some((_, new_v)) = target_kv.iter().find(|(tk, _)| tk == kt) {
                if written_keys.insert(kt.to_string()) {
                    out_lines.push(format!("{kt}={new_v}"));
                }
                continue;
            }
        }
        out_lines.push(line.to_string());
    }

    if in_target {
        flush_missing(&mut out_lines, &target_kv, &mut written_keys);
    } else if !found_group {
        if !out_lines.is_empty() && !out_lines.last().is_some_and(|l| l.is_empty()) {
            out_lines.push(String::new());
        }
        out_lines.push(header.to_string());
        flush_missing(&mut out_lines, &target_kv, &mut written_keys);
    }

    let mut out = out_lines.join("\n");
    if !out.is_empty() {
        out.push('\n');
    }
    if out == original {
        return Ok(false);
    }
    write_atomic(path, out.as_bytes())?;
    Ok(true)
}

#[test]
fn lock_look_keeps_comments_escapes_and_fails_if_not_utf_8() {
    let dir = tempfile::tempdir().unwrap();
    let rc = dir.path().join("kscreenlockerrc");
    fs::write(&rc, "# Comentario del usuario\n[Daemon]\nAutolock=true\n").unwrap();
    let mut vals = BTreeMap::new();
    vals.insert("dark".into(), json!("true"));
    vals.insert("wallpaper".into(), json!(" file:///a\\nb.jpg"));
    assert!(update_ini_group(&rc, "[Greeter][LnF][General]", &vals).unwrap());
    let txt = fs::read_to_string(&rc).unwrap();
    assert!(txt.contains("# Comentario del usuario\n[Daemon]\nAutolock=true\n"));
    assert!(txt.contains("wallpaper=\\sfile:///a\\\\nb.jpg\n"));
    // Does not rewrite when unchanged
    assert!(!update_ini_group(&rc, "[Greeter][LnF][General]", &vals).unwrap());

    // Non-UTF-8 file: must fail without deleting or overwriting
    let broken = dir.path().join("broken.rc");
    fs::write(&broken, [0xff, 0xfe, 0x00]).unwrap();
    assert!(update_ini_group(&broken, "[Greeter][LnF][General]", &vals).is_err());
    assert_eq!(fs::read(&broken).unwrap(), vec![0xff, 0xfe, 0x00]);
}

#[test]
fn reads_theme_metadata() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(
        dir.path().join("theme.json"),
        r##"{"api":1,"name":"Prueba","radius":18,"colors":{"surface":"#eef8f5","raised":"#ffffff","text":"#07262f","muted":"#41626b","accent":"#ff6b4a"}}"##,
    )
    .unwrap();
    let m = read_theme(dir.path()).unwrap();
    assert_eq!(m["name"], "Prueba");
    assert_eq!(m["radius"], 18);
}

#[test]
fn a_theme_tells_its_moments_and_which_are_off() {
    let raw = json!({"moments": {"off": {}, "enter": "Hi.qml", "boot": "x"}});
    let off = json!({"off": {"mine": ["leave"], "other": ["enter"]}});
    assert_eq!(
        json!(moments_of(&raw, "mine", &off)),
        json!([{"kind": "enter", "on": true}, {"kind": "leave", "on": false}])
    );
    assert!(moments_of(&json!({}), "mine", &off).is_empty());
}

#[test]
fn built_in_theme_by_id_user_theme_by_path_and_fallback_if_gone() {
    let tmp = tempfile::tempdir().unwrap();
    let factory = tmp.path().join("factory/themes");
    let tide = factory.join("tide");
    let own = tmp.path().join("user/mi-theme");
    fs::create_dir_all(&tide).unwrap();
    fs::create_dir_all(&own).unwrap();
    let manifest = r##"{"api":1,"name":"Marea","radius":18,"colors":{"surface":"#eef8f5","raised":"#ffffff","text":"#07262f","muted":"#41626b","accent":"#ff6b4a"}}"##;
    fs::write(tide.join("theme.json"), manifest).unwrap();
    fs::write(own.join("theme.json"), manifest.replace("Marea", "Mi tema")).unwrap();

    // Built-in theme passed by path -> only its id is saved ("tide")
    let (saved_fab, _) = value_to_save(&tide.to_string_lossy(), Some(&factory)).unwrap();
    assert_eq!(saved_fab, "tide");

    // Built-in theme passed by id -> also saved as "tide"
    let (saved_id, _) = value_to_save("tide", Some(&factory)).unwrap();
    assert_eq!(saved_id, "tide");

    // User theme -> full path is saved
    let (saved_usr, _) = value_to_save(&own.to_string_lossy(), Some(&factory)).unwrap();
    assert_eq!(saved_usr, own.to_string_lossy());

    let themes = vec![read_theme(&tide).unwrap(), read_theme(&own).unwrap()];

    // Resolve id -> returns current built-in path
    assert_eq!(
        resolve_active_theme(Some("tide"), &themes),
        tide.to_string_lossy()
    );
    // Resolve valid user path -> keeps it
    assert_eq!(
        resolve_active_theme(Some(&own.to_string_lossy()), &themes),
        own.to_string_lossy()
    );
    // Old /nix/store path that no longer exists -> falls back to built-in theme cleanly
    assert_eq!(
        resolve_active_theme(
            Some("/nix/store/00000000000000000000000000000000-nakar/share/nakar/themes/tide"),
            &themes
        ),
        tide.to_string_lossy()
    );
}
