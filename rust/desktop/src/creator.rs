//! The theme creator: `nakar desktop themes create|read|edit|palette|colors|export|import|delete`.
//!
//! A new theme comes from another. It symlinks parts from built-in themes so it gets their improvements with each version; it only owns
//! `theme.json` and whatever is added to it. Built-in themes are never modified.
use super::{
    color,
    themes::{data_dir, write_atomic},
};
use anyhow::{Context, Result, bail, ensure};
use nakar_language::{t, tr};
use serde_json::{Map, Value as V, json};
use std::{
    fs,
    io::Read,
    os::unix::fs::symlink,
    path::{Path, PathBuf},
    process::Command,
};

/// Where the latest system version always lives: a link to the store would break when old generations are cleaned.
const FIXED: &str = "/run/current-system/sw/share/nakar/themes";
const COLORS: &[&str] = &[
    "surface", "raised", "text", "muted", "accent", "onAccent", "line",
];
/// Maximum size of an imported theme once unpacked
const LIMIT: u64 = 600 << 20;

fn my_dir() -> PathBuf {
    data_dir().join("nakar/themes")
}
fn id_valid(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 60
        && s.as_bytes()[0].is_ascii_lowercase()
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}
fn at(id: &str) -> Result<PathBuf> {
    ensure!(id_valid(id), tr!("There is no theme “{id}”", id = id));
    let factory = super::data().ok().map(|d| d.join("themes").join(id));
    [Some(my_dir().join(id)), factory]
        .into_iter()
        .flatten()
        .find(|d| d.join("theme.json").is_file())
        .with_context(|| tr!("There is no theme “{id}”", id = id))
}
fn own_dir(id: &str) -> Result<PathBuf> {
    let d = at(id)?;
    ensure!(
        d.starts_with(my_dir()),
        t("Built-in themes can’t be changed. Create one based on it")
    );
    Ok(d)
}
fn entry(d: &Path) -> Result<V> {
    let v: V = serde_json::from_slice(&fs::read(d.join("theme.json"))?)
        .context(t("Couldn't read theme.json"))?;
    ensure!(v.is_object(), t("Couldn't read theme.json"));
    Ok(v)
}
fn save(d: &Path, v: &V) -> Result<()> {
    write_atomic(
        &d.join("theme.json"),
        (serde_json::to_string_pretty(v)? + "\n").as_bytes(),
    )
}

/// "Mi tema ñ 2" → `mi-theme-n-2`, without overwriting any existing one.
fn id_fresh(name: &str) -> String {
    let mut s = String::new();
    for c in name.to_lowercase().chars() {
        let c = match c {
            'á' | 'à' | 'ä' | 'â' => 'a',
            'é' | 'è' | 'ë' | 'ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' => 'o',
            'ú' | 'ù' | 'ü' | 'û' => 'u',
            'ñ' => 'n',
            c if c.is_ascii_alphanumeric() => c,
            _ => '-',
        };
        if c != '-' || !s.ends_with('-') {
            s.push(c);
        }
    }
    let s: String = s.trim_matches('-').chars().take(40).collect();
    let s = if s.starts_with(|c: char| c.is_ascii_lowercase()) {
        s
    } else {
        format!("theme-{s}").trim_end_matches('-').to_string()
    };
    let busy = |x: &str| at(x).is_ok() || my_dir().join(x).exists();
    let mut id = s.clone();
    let mut n = 2;
    while busy(&id) {
        id = format!("{s}-{n}");
        n += 1;
    }
    id
}
fn valid_name(n: &str) -> Result<String> {
    let n = n.trim();
    ensure!(
        (1..=40).contains(&n.chars().count()) && !n.chars().any(char::is_control),
        t("The theme name must be 1 to 40 characters long")
    );
    Ok(n.to_string())
}

fn copy(de: &Path, a: &Path) -> Result<()> {
    let ok = Command::new("cp")
        .args(["-rL", "--no-preserve=mode,ownership", "--"])
        .arg(de)
        .arg(a)
        .status()?
        .success();
    ensure!(ok, t("Couldn’t copy the theme"));
    Ok(())
}

fn create(base: &str, name: &str) -> Result<V> {
    let (de, name) = (at(base)?, valid_name(name)?);
    let id = id_fresh(&name);
    let place = my_dir().join(&id);
    fs::create_dir_all(my_dir())?;
    let work = my_dir().join(format!(".{id}"));
    let _ = fs::remove_dir_all(&work);
    fs::create_dir(&work)?;
    let fixed = Path::new(FIXED).join(base);
    let done = (|| -> Result<()> {
        let mut v = entry(&de)?;
        for e in fs::read_dir(&de)?.flatten() {
            let n = e.file_name();
            if n == "theme.json" {
                continue;
            }
            // From the system, a symlink; from another user theme, a copy: so deleting one does not break the other
            if !de.starts_with(my_dir()) && fixed.join(&n).exists() {
                symlink(fixed.join(&n), work.join(&n))?;
            } else {
                copy(&e.path(), &work.join(&n))?;
            }
        }
        v["name"] = json!(name);
        save(&work, &v)?;
        Ok(fs::rename(&work, &place)?)
    })();
    if done.is_err() {
        let _ = fs::remove_dir_all(&work);
    }
    done?;
    read(&id)
}

/// What the creator shows and lets you change.
fn read(id: &str) -> Result<V> {
    let d = at(id)?;
    let v = entry(&d)?;
    let path = |r: &V| {
        r.as_str()
            .filter(|r| !r.is_empty())
            .map(|r| d.join(r).to_string_lossy().into_owned())
    };
    Ok(json!({
        "ok": true, "id": id, "path": d, "own": d.starts_with(my_dir()), "all": v,
        "name": v["name"], "font": v["font"], "radius": v["radius"], "colors": v["colors"],
        "windows": v.get("windows").cloned().unwrap_or(json!({})),
        "mascot": {"look": v["mascot"]["look"], "color": v["mascot"]["color"]},
        "wallpaper": path(&v["wallpaper"]),
        "dark": v.get("dark").map(|n| json!({"colors": n["colors"], "wallpaper": path(&n["wallpaper"]), "windows": n["windows"]})),
    }))
}

fn in_use(id: &str, d: &Path) -> Result<bool> {
    let active = fs::read_to_string(super::state()?.join("theme")).unwrap_or_default();
    Ok(active.trim() == id || Path::new(active.trim()) == d)
}

fn colors(v: &V) -> Result<Map<String, V>> {
    let o = v.as_object().context(t("The colors can’t be read"))?;
    for (k, c) in o {
        ensure!(
            COLORS.contains(&k.as_str()) && c.as_str().and_then(color::read).is_some(),
            tr!("Invalid color: {k}", k = k)
        );
    }
    Ok(o.clone())
}
fn number(v: &V, a: f64, b: f64) -> bool {
    v.is_null() || v.as_f64().is_some_and(|n| (a..=b).contains(&n))
}
/// Same rules as `base/Theme.qml`: an invalid value would prevent the whole theme from loading.
fn windows(v: &V) -> bool {
    let ink = |c: &V| {
        c.is_null()
            || c.as_str().is_some_and(|c| {
                ["accent", "line", "text", "muted"].contains(&c) || color::read(c).is_some()
            })
    };
    v.as_object().is_some_and(|o| {
        o.keys()
            .all(|k| ["radius", "border", "shadow", "title", "buttons"].contains(&k.as_str()))
    }) && match v["radius"].as_array() {
        Some(l) => l.len() == 4 && l.iter().all(|r| !r.is_null() && number(r, 0.0, 40.0)),
        None => number(&v["radius"], 0.0, 40.0),
    } && number(&v["shadow"], 0.0, 2.0)
        && number(&v["buttons"], 0.0, 15.0)
        && number(&v["border"]["width"], 0.0, 4.0)
        && ink(&v["border"]["color"])
        && ink(&v["border"]["inactive"])
        && number(&v["title"]["height"], 34.0, 56.0)
        && (v["title"]["align"].is_null()
            || v["title"]["align"] == "left"
            || v["title"]["align"] == "center")
}

/// Copies a user's photo into the theme and returns its name inside it.
fn put_photo(d: &Path, photo: &str) -> Result<String> {
    let f = Path::new(photo.strip_prefix("file://").unwrap_or(photo));
    let ext = f
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_lowercase)
        .map(|e| if e == "jpeg" { "jpg".into() } else { e })
        .filter(|e| ["jpg", "png", "webp"].contains(&e.as_str()))
        .context(t("The wallpaper must be a JPG, PNG or WebP image"))?;
    ensure!(
        f.is_absolute() && f.is_file(),
        t("That image can’t be found")
    );
    // In its own folder: "fondos" may be a symlink to the built-in theme
    let place = d.join("own");
    fs::create_dir_all(&place)?;
    let mut n = 1;
    while place.join(format!("background-{n}.{ext}")).exists() {
        n += 1;
    }
    fs::copy(f, place.join(format!("background-{n}.{ext}")))?;
    Ok(format!("own/background-{n}.{ext}"))
}

fn joins(a: &mut V, b: &V) {
    match (a.as_object_mut(), b.as_object()) {
        (Some(x), Some(y)) => {
            for (k, v) in y {
                if v.is_null() {
                    x.remove(k);
                } else if v.is_object() {
                    joins(x.entry(k.clone()).or_insert(json!({})), v);
                } else {
                    x.insert(k.clone(), v.clone());
                }
            }
        }
        _ => *a = b.clone(),
    }
}

/// Applies only what is provided. `accent` rebuilds all colors from one; `colors` changes the ones listed.
fn edit(id: &str, m: &V) -> Result<V> {
    let d = own_dir(id)?;
    let mut v = entry(&d)?;
    let Some(o) = m.as_object() else {
        bail!(t("The changes can’t be read"));
    };
    for (k, x) in o {
        match k.as_str() {
            // For undo: the entire theme.json, exactly as returned by `read`
            "all" => {
                ensure!(
                    x["api"] == 1 && x["name"].is_string(),
                    t("The changes can’t be read")
                );
                v = x.clone();
            }
            "name" => v["name"] = json!(valid_name(x.as_str().unwrap_or(""))?),
            "font" => {
                let f = x.as_str().unwrap_or("").trim();
                ensure!(
                    !f.is_empty() && f.len() < 80 && !f.chars().any(char::is_control),
                    t("Invalid font")
                );
                v["font"] = json!(f);
            }
            "radius" => {
                ensure!(!x.is_null() && number(x, 0.0, 40.0), t("Invalid radius"));
                v["radius"] = x.clone();
            }
            "accent" => {
                let p = x
                    .as_str()
                    .and_then(color::palette)
                    .with_context(|| tr!("Invalid color: {k}", k = "accent"))?;
                // App colors that followed the previous color are also dropped
                for r in ["/apps/colors", "/dark/apps/colors"] {
                    if let Some(c) = v.pointer_mut(r).and_then(V::as_object_mut) {
                        c.retain(|k, _| ["danger", "teal", "gold", "violet"].contains(&k.as_str()));
                    }
                }
                joins(&mut v, &p);
            }
            "colors" => joins(&mut v, &json!({"colors": colors(x)?})),
            "windows" => {
                ensure!(windows(x), t("The window shape is not valid"));
                v["windows"] = x.clone();
                // What is chosen here applies day and night
                if let Some(n) = v["dark"].as_object_mut() {
                    n.remove("windows");
                }
            }
            "mascot" => {
                for (k, x) in x.as_object().into_iter().flatten() {
                    let valid = match (k.as_str(), x.as_str()) {
                        ("look", Some("soft" | "pixel")) => true,
                        ("color", Some(s)) => {
                            ["theme", "coral", "pearl", "mint", "lilac", "honey"].contains(&s)
                                || color::read(s).is_some()
                        }
                        _ => false,
                    };
                    ensure!(valid, t("Invalid mascot"));
                    v["mascot"][k] = x.clone();
                }
            }
            "wallpaper" => {
                let f = put_photo(&d, x.as_str().unwrap_or(""))?;
                background(&mut v, &f, false);
            }
            "dark" => {
                for (k, x) in x.as_object().into_iter().flatten() {
                    match k.as_str() {
                        "colors" => {
                            joins(&mut v, &json!({"dark": {"colors": colors(x)?}}));
                        }
                        "wallpaper" => {
                            let f = put_photo(&d, x.as_str().unwrap_or(""))?;
                            background(&mut v, &f, true);
                        }
                        _ => bail!(tr!("That can’t be changed: {k}", k = k)),
                    }
                }
            }
            _ => bail!(tr!("That can’t be changed: {k}", k = k)),
        }
    }
    save(&d, &v)?;
    // If another wallpaper was showing, the one just set would not be visible
    if (o.contains_key("wallpaper") || m["dark"]["wallpaper"].is_string()) && in_use(id, &d)? {
        write_atomic(&super::state()?.join("wallpaper"), b"theme:own")?;
    }
    read(id)
}

/// Sets a wallpaper and puts it first among the ones the theme offers.
fn background(v: &mut V, f: &str, night: bool) {
    if night {
        joins(v, &json!({"dark": {"wallpaper": f}}));
    } else {
        v["wallpaper"] = json!(f);
    }
    let day = v["wallpaper"].clone();
    let at_night = v["dark"]["wallpaper"].as_str().map(String::from);
    let mut list = v["wallpapers"].as_array().cloned().unwrap_or_default();
    list.retain(|w| w["id"] != "own");
    let mut w = json!({"id": "own", "name": v["name"], "day": day});
    if let Some(n) = at_night {
        w["night"] = json!(n);
    }
    list.insert(0, w);
    v["wallpapers"] = json!(list);
}

fn export(id: &str, a: &str) -> Result<V> {
    let d = at(id)?;
    let a = PathBuf::from(a);
    ensure!(a.is_absolute(), t("Choose where to save it"));
    let ok = Command::new("bsdtar")
        // With real files, not symlinks: it must open on another computer
        .args(["-c", "-L", "--zstd", "-f"])
        .arg(&a)
        .arg("-C")
        .arg(d.parent().context("theme")?)
        .arg(id)
        .status()?
        .success();
    ensure!(ok, t("Couldn’t save the theme"));
    Ok(json!({"ok": true, "path": a}))
}

/// Opens a theme from someone else. A theme contains QML, which is code: so Settings warns first and this checks that it does not
/// write outside its folder or contain symlinks.
fn import(f: &str) -> Result<V> {
    let list = Command::new("bsdtar").args(["-tvf", f]).output()?;
    ensure!(list.status.success(), t("That file isn’t a theme"));
    let mut total = 0u64;
    for l in String::from_utf8_lossy(&list.stdout).lines() {
        ensure!(
            l.starts_with('-') || l.starts_with('d'),
            t("The theme contains something that isn’t a file, so it wasn’t opened")
        );
        total += l
            .split_whitespace()
            .nth(4)
            .and_then(|n| n.parse::<u64>().ok())
            .unwrap_or(0);
    }
    ensure!(total <= LIMIT, t("The theme is too big"));
    fs::create_dir_all(my_dir())?;
    let work = tempfile::Builder::new()
        .prefix(".imports-")
        .tempdir_in(my_dir())?;
    let ok = Command::new("bsdtar")
        .args([
            "-x",
            "--no-same-owner",
            "--no-same-permissions",
            "--no-acls",
            "--no-xattrs",
            "-f",
        ])
        .arg(f)
        .arg("-C")
        .arg(work.path())
        .status()?
        .success();
    ensure!(ok, t("That file isn’t a theme"));
    // The theme folder, or the loose theme
    let root = std::iter::once(work.path().to_path_buf())
        .chain(
            fs::read_dir(work.path())?
                .flatten()
                .map(|e| e.path())
                .filter(|p| p.is_dir()),
        )
        .find(|p| p.join("theme.json").is_file())
        .context(t("That file isn’t a theme"))?;
    let v = entry(&root)?;
    ensure!(
        v["api"] == 1,
        t("That theme is for another version of NakarOS and can’t be used here")
    );
    let name = valid_name(v["name"].as_str().unwrap_or(""))?;
    let id = id_fresh(&name);
    let place = my_dir().join(&id);
    if root == work.path() {
        fs::create_dir(&place)?;
        for e in fs::read_dir(&root)?.flatten() {
            fs::rename(e.path(), place.join(e.file_name()))?;
        }
    } else {
        fs::rename(&root, &place)?;
    }
    read(&id)
}

fn delete(id: &str) -> Result<V> {
    let d = own_dir(id)?;
    ensure!(
        !in_use(id, &d)?,
        t("This is the theme you’re using. Switch to another one before deleting it")
    );
    // To the trash: just in case
    nakar_files::throw(&d)?;
    Ok(json!({"ok": true}))
}

pub fn order(op: &str, rest: &[String]) -> Result<Option<V>> {
    let r: Vec<&str> = rest.iter().map(String::as_str).collect();
    Ok(Some(match (op, r.as_slice()) {
        ("create", [base, name]) => create(base, name)?,
        ("read", [id]) => read(id)?,
        ("edit", [id]) => {
            let mut s = String::new();
            std::io::stdin().take(1 << 16).read_to_string(&mut s)?;
            edit(
                id,
                &serde_json::from_str(&s).context(t("The changes can’t be read"))?,
            )?
        }
        ("palette", [c]) => {
            let mut p = color::palette(c).with_context(|| tr!("Invalid color: {k}", k = c))?;
            p["ok"] = json!(true);
            p
        }
        ("colors", [photo]) => {
            let f = Path::new(photo.strip_prefix("file://").unwrap_or(photo));
            json!({"ok": true, "colors": color::from_a_photo(f).context(t("That image can’t be found"))?})
        }
        ("export", [id, a]) => export(id, a)?,
        ("import", [f]) => import(f)?,
        ("delete", [id]) => delete(id)?,
        _ => return Ok(None),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_windows_work_as_in_the_theme() {
        for ok in [
            json!({}),
            json!({"radius": 12, "shadow": 0.5}),
            json!({"radius": [0, 18, 0, 18], "border": {"width": 2, "color": "accent"}, "title": {"height": 38, "align": "left"}}),
        ] {
            assert!(windows(&ok), "{ok}");
        }
        for bad in [
            json!(3),
            json!({"radius": 90}),
            json!({"radius": [1, 2]}),
            json!({"radius": [1, null, 2, 3]}),
            json!({"border": {"color": "red"}}),
            json!({"other": 1}),
            json!({"title": {"align": "right"}}),
        ] {
            assert!(!windows(&bad), "{bad}");
        }
    }

    #[test]
    fn joining_does_not_lose_the_rest() {
        let mut v = json!({"a": {"b": 1, "c": 2}, "d": 3});
        joins(&mut v, &json!({"a": {"b": 9, "c": null}, "e": {"f": 1}}));
        assert_eq!(v, json!({"a": {"b": 9}, "d": 3, "e": {"f": 1}}));
    }
}
