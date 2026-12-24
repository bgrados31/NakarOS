//! Appearance: themes with live preview, light/dark/automatic, wallpaper and rotation,
//! font size, cursor theme and size, animations, and transparency.
use super::*;
use std::collections::BTreeSet;
use std::process::{Command, Stdio};
use zbus::blocking::{Connection, Proxy};

fn appearance_json_path() -> PathBuf {
    config::config_dir().join("nakar/appearance.json")
}

fn state_nakar() -> PathBuf {
    config::state_dir().join("nakar")
}

fn data_dir() -> PathBuf {
    if let Ok(d) = env::var("NAKAR_DATA")
        && !d.is_empty()
    {
        return PathBuf::from(d);
    }
    PathBuf::from(".")
}

fn read_prefs_appearance() -> V {
    let def = json!({
        "fontSize": 10,
        "fontScale": 1.0,
        "transparency": true,
        "rotateEnabled": false,
        "rotateMinutes": 30,
        "rotateDir": "",
    });
    let Ok(txt) = fs::read_to_string(appearance_json_path()) else {
        return def;
    };
    let Ok(mut v) = serde_json::from_str::<V>(&txt) else {
        return def;
    };
    if !v.is_object() {
        return def;
    }
    for (k, dv) in def.as_object().unwrap() {
        if v.get(k).is_none() {
            v[k] = dv.clone();
        }
    }
    v
}

fn read_theme_meta(dir: &Path) -> Option<V> {
    let tj = dir.join("theme.json");
    let raw: V = serde_json::from_str(&fs::read_to_string(&tj).ok()?).ok()?;
    let id = dir.file_name()?.to_string_lossy().into_owned();
    // Ours are translated; the names a person gives to their own are theirs.
    let own = dir.starts_with(config::data_dir().join("nakar/themes"));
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
    let face = raw["apps"]["face"]
        .as_str()
        .unwrap_or(if angular { "tactical" } else { "nacre" });

    let resolve_asset = |rel: &str| -> String {
        if rel.is_empty() {
            String::new()
        } else {
            let p = dir.join(rel);
            if p.exists() {
                p.to_string_lossy().into_owned()
            } else {
                String::new()
            }
        }
    };

    let light_colors = if angular {
        let ac = &raw["apps"]["colors"];
        json!({
            "surface": ac["nav"].as_str().unwrap_or("#0f1925"),
            "raised": ac["panel"].as_str().unwrap_or("#141a24"),
            "text": ac["cream"].as_str().unwrap_or("#ece8e1"),
            "muted": ac["muted"].as_str().unwrap_or("#8b8e94"),
            "accent": ac["network"].as_str().unwrap_or("#ff4655"),
            "teal": ac["teal"].as_str().unwrap_or("#4ff0c4"),
        })
    } else {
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
    let dark_colors = if has_dark {
        let c = &raw["dark"]["colors"];
        json!({
            "surface": c["surface"].as_str().unwrap_or("#000000"),
            "raised": c["raised"].as_str().unwrap_or("#1c1c1f"),
            "text": c["text"].as_str().unwrap_or("#f4f4f5"),
            "muted": c["muted"].as_str().unwrap_or("#a3a3aa"),
            "accent": c["accent"].as_str().unwrap_or("#ff7d5e"),
        })
    } else {
        light_colors.clone()
    };

    let mut wallpapers = Vec::new();
    for w in raw["wallpapers"].as_array().into_iter().flatten() {
        let wid = w["id"].as_str().unwrap_or("");
        if wid.is_empty() {
            continue;
        }
        let day = resolve_asset(w["day"].as_str().unwrap_or(""));
        let night = resolve_asset(w["night"].as_str().unwrap_or(""));
        wallpapers.push(json!({
            "id": wid,
            "name": named(w["name"].as_str().unwrap_or(wid)),
            "day": day,
            "night": night,
            "video": day.ends_with(".mp4") || day.ends_with(".webm"),
        }));
    }

    let wp_day = resolve_asset(raw["wallpaper"].as_str().unwrap_or(""));
    let wp_night = resolve_asset(raw["dark"]["wallpaper"].as_str().unwrap_or(""));

    Some(json!({
        "id": id,
        "path": dir.to_string_lossy(),
        "name": name,
        "face": face,
        "angular": angular,
        "radius": raw["radius"].as_u64().unwrap_or(if angular { 0 } else { 18 }),
        "font": raw["apps"]["font"].as_str().or_else(|| raw["font"].as_str()).unwrap_or("Figtree"),
        "fontTitle": raw["apps"]["fontTitle"].as_str().unwrap_or("Nakar"),
        "hasDark": has_dark,
        "lightColors": light_colors,
        "darkColors": dark_colors,
        "wallpaper": wp_day,
        "wallpaperNight": wp_night,
        "wallpapers": wallpapers,
    }))
}

fn discover_themes() -> Vec<V> {
    let mut dirs = Vec::new();
    let d1 = data_dir().join("themes");
    let d2 = config::data_dir().join("nakar/themes");
    for base in [d1, d2] {
        if let Ok(rd) = fs::read_dir(base) {
            for e in rd.flatten() {
                let p = e.path();
                if p.is_dir() && p.join("theme.json").is_file() {
                    dirs.push(p);
                }
            }
        }
    }
    if let Ok(extra) = env::var("NAKAR_THEMES_EXTRA") {
        for p in extra.split(':').filter(|s| !s.is_empty()) {
            let pb = PathBuf::from(p);
            if pb.join("theme.json").is_file() {
                dirs.push(pb);
            }
        }
    }
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for d in dirs {
        let key = fs::canonicalize(&d)
            .unwrap_or_else(|_| d.clone())
            .to_string_lossy()
            .into_owned();
        if seen.insert(key)
            && let Some(meta) = read_theme_meta(&d)
        {
            out.push(meta);
        }
    }
    out.sort_by(|a, b| a["name"].as_str().cmp(&b["name"].as_str()));
    out
}

fn cursor_theme_name(dir: &Path, id: &str) -> String {
    let idx = dir.join("index.theme");
    if let Ok(txt) = fs::read_to_string(&idx) {
        let name = nakar_language::field_at(&txt, "Icon Theme", "Name"); // untranslated
        if let Some(name) = name {
            return match name.as_str() {
                "Breeze" => t("Breeze").to_string(),
                _ => name,
            };
        }
    }
    match id {
        "breeze_cursors" | "Breeze_Snow" | "Breeze_Light" => t("Breeze").to_string(),
        _ => id.replace('_', " "),
    }
}

fn discover_cursors() -> (Vec<String>, serde_json::Map<String, V>) {
    let mut map = std::collections::BTreeMap::new();
    let mut roots = vec![
        config::data_dir().join("icons"),
        config::home_dir().join(".icons"),
        PathBuf::from("/run/current-system/sw/share/icons"),
        PathBuf::from("/usr/share/icons"),
    ];
    if let Ok(xp) = env::var("XCURSOR_PATH") {
        for p in xp.split(':').filter(|s| !s.is_empty()) {
            roots.push(PathBuf::from(p));
        }
    }
    for r in roots {
        let Ok(rd) = fs::read_dir(r) else { continue };
        for e in rd.flatten() {
            let p = e.path();
            if p.join("cursors").is_dir()
                && let Some(id) = p.file_name().and_then(|n| n.to_str())
            {
                map.entry(id.to_string())
                    .or_insert_with(|| cursor_theme_name(&p, id));
            }
        }
    }
    if map.is_empty() {
        map.insert("breeze_cursors".into(), t("Breeze").into());
        map.insert("Adwaita".into(), "Adwaita".into());
    }
    let ids: Vec<String> = map.keys().cloned().collect();
    let mut names = serde_json::Map::new();
    for (k, v) in map {
        names.insert(k, json!(v));
    }
    (ids, names)
}

fn read_mode() -> V {
    let p = state_nakar().join("mode");
    let def = json!({"mode": "light", "night": "19:00", "day": "06:30"});
    let mut m: V = fs::read_to_string(&p)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .filter(V::is_object)
        .unwrap_or(def);
    let now = fs::read_to_string(state_nakar().join("mode-now"))
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| s == "light" || s == "dark")
        .unwrap_or_else(|| {
            if m["mode"].as_str() == Some("dark") {
                "dark".into()
            } else {
                "light".into()
            }
        });
    m["now"] = json!(now);
    m
}

/// The program itself, for what another part of it already knows how to do.
fn nakar() -> Option<PathBuf> {
    env::var_os("NAKAR_BIN").map(PathBuf::from).or_else(|| {
        env::current_exe()
            .ok()
            .filter(|p| p.file_name().is_some_and(|n| n == "nakar"))
    })
}

pub fn read() -> Result<V> {
    let themes = discover_themes();
    let active_theme = fs::read_to_string(state_nakar().join("theme"))
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| {
            themes
                .first()
                .and_then(|t| t["path"].as_str())
                .unwrap_or("")
                .to_string()
        });

    let mode = read_mode();
    let wallpaper = fs::read_to_string(state_nakar().join("wallpaper"))
        .ok()
        .map(|s| s.trim().to_string())
        .unwrap_or_default();
    let level = fs::read_to_string(state_nakar().join("level"))
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| matches!(s.as_str(), "complete" | "balanced" | "light"))
        .unwrap_or_else(|| "auto".into());

    let prefs = read_prefs_appearance();
    let cfg = config::config_dir();
    let kcm = cfg.join("kcminputrc");
    let kde = cfg.join("kdeglobals");

    let cursor_theme =
        config::ini_get(&kcm, "Mouse", "cursorTheme").unwrap_or_else(|| "breeze_cursors".into());
    let cursor_size: u32 = config::ini_get(&kcm, "Mouse", "cursorSize")
        .and_then(|s| s.parse().ok())
        .unwrap_or(24);
    let anim_factor: f64 = config::ini_get(&kde, "KDE", "AnimationDurationFactor")
        .and_then(|s| s.parse().ok())
        .unwrap_or(1.0);

    let font_size = prefs["fontSize"].as_u64().unwrap_or(10);
    let font_scale = prefs["fontScale"].as_f64().unwrap_or(1.0);
    let transparency = prefs["transparency"].as_bool().unwrap_or(true);
    let rotate_on = prefs["rotateEnabled"].as_bool().unwrap_or(false);

    let mut modified = Vec::new();
    if mode["mode"].as_str() != Some("light") {
        modified.push("mode");
    }
    if !wallpaper.is_empty() {
        modified.push("wallpaper");
    }
    if rotate_on {
        modified.push("rotate");
    }
    if font_size != 10 || (font_scale - 1.0).abs() > 0.01 {
        modified.push("fontSize");
    }
    if cursor_size != 24 || cursor_theme != "breeze_cursors" {
        modified.push("cursor");
    }
    if (anim_factor - 1.0).abs() > 0.01 || level != "auto" {
        modified.push("animations");
    }
    if !transparency {
        modified.push("transparency");
    }

    let (cursor_ids, cursor_names) = discover_cursors();

    Ok(json!({
        "activeTheme": active_theme,
        "themes": themes,
        "mode": mode,
        "wallpaper": wallpaper,
        "rotateEnabled": rotate_on,
        "rotateMinutes": prefs["rotateMinutes"].as_u64().unwrap_or(30),
        "rotateDir": prefs["rotateDir"].as_str().unwrap_or(""),
        "fontSize": font_size,
        "fontScale": font_scale,
        "cursorTheme": cursor_theme,
        "cursorSize": cursor_size,
        "cursorThemes": cursor_ids,
        "cursorThemeNames": cursor_names,
        "animationFactor": anim_factor,
        "level": level,
        "transparency": transparency,
        "modified": modified,
    }))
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

pub fn apply(opt: &V, session: Option<&Connection>) -> Result<V> {
    let st_dir = state_nakar();
    fs::create_dir_all(&st_dir)?;

    if let Some(theme_path) = opt["theme"].as_str() {
        let p = Path::new(theme_path);
        ensure!(
            p.join("theme.json").is_file(),
            failure(
                "format",
                t("That folder does not contain a valid NakarOS theme")
            )
        );
        config::write_atomic(&st_dir.join("theme"), theme_path.as_bytes())?;
    }

    if let Some(m) = opt["mode"].as_str() {
        ensure!(
            matches!(m, "light" | "dark" | "auto"),
            failure(
                "input",
                t("Invalid color mode (use claro, oscuro, or auto)")
            )
        );
        let cur = read_mode();
        let night = opt["night"]
            .as_str()
            .unwrap_or_else(|| cur["night"].as_str().unwrap_or("19:00"));
        let day = opt["day"]
            .as_str()
            .unwrap_or_else(|| cur["day"].as_str().unwrap_or("06:30"));
        ensure!(
            validate_hhmm(night) && validate_hhmm(day),
            failure("input", t("Use HH:MM time format"))
        );
        let body = json!({"mode": m, "night": night, "day": day});
        config::write_atomic(&st_dir.join("mode"), body.to_string().as_bytes())?;
        // `nakar mode` sets it everywhere: the desktop, KDE and GTK programs, and the login screen
        let applied = nakar().is_some_and(|b| {
            Command::new(b)
                .args(["mode", "apply"])
                .stdout(Stdio::null())
                .status()
                .is_ok_and(|s| s.success())
        });
        if !applied && m != "auto" {
            config::write_atomic(&st_dir.join("mode-now"), m.as_bytes())?;
        }
    }

    if let Some(wp) = opt["wallpaper"].as_str() {
        if !wp.is_empty() && !wp.starts_with("theme:") && !wp.starts_with("set:") {
            ensure!(
                Path::new(wp).is_file(),
                failure("format", t("Wallpaper file not found"))
            );
        }
        config::write_atomic(&st_dir.join("wallpaper"), wp.as_bytes())?;
    }

    let mut prefs = read_prefs_appearance();
    let mut prefs_dirty = false;
    let mut kde_edits: Vec<(&str, &str, Option<String>)> = Vec::new();
    let mut kcm_edits: Vec<(&str, &str, Option<String>)> = Vec::new();
    let mut kwin_edits: Vec<(&str, &str, Option<String>)> = Vec::new();

    if let Some(fsz) = opt["fontSize"].as_u64() {
        let clamped = fsz.clamp(8, 20);
        prefs["fontSize"] = json!(clamped);
        prefs["fontScale"] = json!((clamped as f64 / 10.0 * 100.0).round() / 100.0);
        prefs_dirty = true;
        kde_edits.push((
            "General",
            "font",
            Some(format!("Figtree,{clamped},-1,5,400,0,0,0,0,0")),
        ));
    }
    if let Some(fsc) = opt["fontScale"].as_f64() {
        let clamped = fsc.clamp(0.8, 1.6);
        prefs["fontScale"] = json!((clamped * 100.0).round() / 100.0);
        prefs["fontSize"] = json!((10.0 * clamped).round() as u64);
        prefs_dirty = true;
    }
    if let Some(tr) = opt["transparency"].as_bool() {
        prefs["transparency"] = json!(tr);
        prefs_dirty = true;
        kwin_edits.push(("Plugins", "blurEnabled", Some(tr.to_string())));
    }
    if let Some(re) = opt["rotateEnabled"].as_bool() {
        prefs["rotateEnabled"] = json!(re);
        prefs_dirty = true;
    }
    if let Some(rm) = opt["rotateMinutes"].as_u64() {
        prefs["rotateMinutes"] = json!(rm.clamp(1, 1440));
        prefs_dirty = true;
    }
    if let Some(rd) = opt["rotateDir"].as_str() {
        prefs["rotateDir"] = json!(rd.trim());
        prefs_dirty = true;
    }

    if let Some(ct) = opt["cursorTheme"].as_str().filter(|s| !s.is_empty()) {
        kcm_edits.push(("Mouse", "cursorTheme", Some(ct.to_string())));
    }
    if let Some(cs) = opt["cursorSize"].as_u64() {
        kcm_edits.push(("Mouse", "cursorSize", Some(cs.clamp(16, 64).to_string())));
    }
    if let Some(af) = opt["animationFactor"].as_f64() {
        let v = af.clamp(0.0, 2.0);
        kde_edits.push(("KDE", "AnimationDurationFactor", Some(format!("{v:.2}"))));
    }
    if let Some(lvl) = opt["level"].as_str() {
        let p = st_dir.join("level");
        if lvl == "auto" {
            if p.exists() {
                let _ = fs::remove_file(&p);
            }
        } else {
            ensure!(
                matches!(lvl, "complete" | "balanced" | "light"),
                failure("input", t("Invalid visual level"))
            );
            config::write_atomic(&p, lvl.as_bytes())?;
        }
    }

    if prefs_dirty {
        config::write_atomic(
            &appearance_json_path(),
            serde_json::to_string_pretty(&prefs)?.as_bytes(),
        )?;
    }
    let cfg = config::config_dir();
    if !kde_edits.is_empty() {
        config::ini_patch(&cfg.join("kdeglobals"), &kde_edits)?;
    }
    if !kcm_edits.is_empty() {
        config::ini_patch(&cfg.join("kcminputrc"), &kcm_edits)?;
    }
    if !kwin_edits.is_empty() {
        config::ini_patch(&cfg.join("kwinrc"), &kwin_edits)?;
    }
    if (!kcm_edits.is_empty() || !kwin_edits.is_empty() || !kde_edits.is_empty())
        && let Some(bus) = session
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
            "mode": "light",
            "night": "19:00",
            "day": "06:30",
            "wallpaper": "",
            "rotateEnabled": false,
            "rotateMinutes": 30,
            "rotateDir": "",
            "fontSize": 10,
            "cursorTheme": "breeze_cursors",
            "cursorSize": 24,
            "animationFactor": 1.0,
            "level": "auto",
            "transparency": true,
        }),
        session,
    )
}
