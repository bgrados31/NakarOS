//! Themes, wallpapers and lock screens, one's own and the published ones: `nakar desktop gallery list|previews|get|publish|…`.
//!
//! The public gallery is a list published next to its files, with no server of its own and no accounts to look at it. Nothing is asked until the person
//! opens it. What it says about a theme is checked again here: its size, its fingerprint and whether it carries code.
use super::{
    creator::{id_fresh, id_valid, valid_name},
    pack::{self, Kind, part_valid},
    themes::{config_dir, write_atomic},
    widgets::{read_json, words},
};
use anyhow::{Context, Result, bail, ensure};
use nakar_language::{of_data, t};
use serde_json::{Value as V, json};
use std::{
    collections::HashSet,
    env, fs,
    io::Read,
    path::{Path, PathBuf},
    process::Command,
    time::Duration,
};

const ADDRESS: &str = "https://bgrados31.github.io/NakarOS-themes";
const UPLOAD: &str = "https://github.com/bgrados31/NakarOS-themes/issues/new";
/// The list is asked for again after this long
const FRESH: Duration = Duration::from_secs(3600);
/// The most the upload page accepts in one file
const MOST: u64 = 25_000_000;

fn address() -> String {
    env::var("NAKAR_GALLERY")
        .ok()
        .filter(|a| !a.is_empty())
        .unwrap_or_else(|| ADDRESS.into())
}
/// A folder of what can be asked for again.
pub(super) fn cache(what: &str) -> PathBuf {
    env::var_os("XDG_CACHE_HOME")
        .filter(|v| !v.is_empty())
        .map_or_else(|| glib::home_dir().join(".cache"), PathBuf::from)
        .join("nakar")
        .join(what)
}
fn store() -> PathBuf {
    cache("gallery")
}
fn curl() -> Command {
    let mut c = Command::new("curl");
    c.args([
        "-fsSL",
        "--connect-timeout",
        "10",
        "--proto",
        "=https,file",
        "--proto-redir",
        "=https",
    ]);
    c.args(["--speed-limit", "200", "--speed-time", "30"]);
    c
}

/// A place inside the gallery, never outside it.
pub(super) fn inside(p: &V) -> bool {
    p.as_str().is_some_and(|p| {
        p.split('/').all(|x| {
            !x.is_empty()
                && !x.starts_with(['.', '-'])
                && x.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
        })
    })
}
fn sound(x: &V) -> bool {
    described(x) && inside(&x["file"])
}
/// What is told of a piece, wherever it is published.
pub(super) fn described(x: &V) -> bool {
    x["id"].as_str().is_some_and(id_valid)
        && x["name"].as_str().is_some_and(|n| !n.trim().is_empty())
        && x["version"].as_u64().is_some()
        && x["size"].as_u64().is_some()
        && x["code"].is_boolean()
        && x["sha256"]
            .as_str()
            .is_some_and(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit()))
        && inside(&x["preview"])
        && (x["previewNight"].is_null() || inside(&x["previewNight"]))
        && match x["kind"].as_str().and_then(Kind::of) {
            Some(Kind::Theme) => x["lightColors"].is_object() && x["darkColors"].is_object(),
            Some(Kind::Wallpaper) => true,
            Some(Kind::Lock) => style(&x["style"]),
            None => false,
        }
}

/// How a lock screen looks, only data: where the clock goes, how big, how dark the photo and whether there is a card.
pub(super) fn style(v: &V) -> bool {
    let one = |v: &V, of: &[&str]| v.is_null() || v.as_str().is_some_and(|s| of.contains(&s));
    let number =
        |v: &V, a: f64, b: f64| v.is_null() || v.as_f64().is_some_and(|n| (a..=b).contains(&n));
    let c = &v["clock"];
    v.is_object()
        && (c.is_null() || c.is_object())
        && one(&c["place"], &["center", "top", "left", "corner"])
        && number(&c["size"], 0.6, 1.8)
        && (c["stack"].is_null() || c["stack"].is_boolean())
        && one(&c["color"], &["white", "accent"])
        && number(&v["veil"], 0.0, 0.8)
        && one(&v["card"], &["card", "bare"])
}
fn valid(v: &V) -> Result<Vec<V>> {
    ensure!(
        v["api"] == 1,
        t("The gallery needs a newer version of NakarOS")
    );
    let l = v["items"]
        .as_array()
        .context(t("The gallery can’t be read"))?;
    Ok(l.iter().filter(|x| sound(x)).cloned().collect())
}

/// The published list, and whether it had to be the saved one.
fn list(refresh: bool) -> Result<(Vec<V>, bool)> {
    let at = store().join("index.json");
    let saved = || -> Result<Vec<V>> { valid(&serde_json::from_slice(&fs::read(&at)?)?) };
    let recent = fs::metadata(&at)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|m| m.elapsed().ok())
        .is_some_and(|e| e < FRESH);
    if recent
        && !refresh
        && let Ok(l) = saved()
    {
        return Ok((l, false));
    }
    fs::create_dir_all(store())?;
    let fresh = tempfile::Builder::new()
        .prefix(".index-")
        .tempfile_in(store())?;
    let came = curl()
        .args(["--max-time", "20", "--max-filesize", "4000000", "-o"])
        .arg(fresh.path())
        .arg(format!("{}/index.json", address()))
        .output()
        .is_ok_and(|o| o.status.success());
    if came {
        let l = valid(
            &serde_json::from_slice(&fs::read(fresh.path())?)
                .context(t("The gallery can’t be read"))?,
        )?;
        fresh.persist(&at).map_err(|e| e.error)?;
        return Ok((l, false));
    }
    let l = saved().map_err(|_| {
        anyhow::anyhow!(t(
            "The gallery can’t be reached. Check your internet connection"
        ))
    })?;
    Ok((l, true))
}

/// The two photos of a theme: where each one is published and where it is kept.
pub(super) fn photos(x: &V, dir: &Path) -> Vec<(&'static str, String, PathBuf)> {
    ["preview", "previewNight"]
        .into_iter()
        .filter_map(|k| {
            let from = x[k].as_str()?;
            let ext = Path::new(from)
                .extension()?
                .to_str()
                .filter(|e| ["jpg", "webp", "png"].contains(e))?;
            let name = format!(
                "{}-{}-{}-{k}.{ext}",
                x["kind"].as_str()?,
                x["id"].as_str()?,
                x["sha256"].as_str()?.get(..12)?
            );
            Some((k, from.to_string(), dir.join(name)))
        })
        .collect()
}

/// Something that came from others and is here: what it is, how they call it, its version, its folder here and whether it includes code.
pub(super) type Had = (Kind, String, u64, String, bool);
/// The user's own of that kind: its id and its manifest.
fn own(kind: Kind) -> Vec<(String, V)> {
    let mut l: Vec<_> = fs::read_dir(kind.dir())
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let id = e.file_name().into_string().ok().filter(|n| id_valid(n))?;
            Some((id, kind.read(&e.path()).ok()?))
        })
        .collect();
    l.sort_by(|a, b| a.0.cmp(&b.0));
    l
}
pub(super) fn own_dir(kind: Kind, id: &str) -> Result<PathBuf> {
    let d = kind.dir().join(id);
    ensure!(
        id_valid(id) && d.join(kind.manifest()).is_file(),
        t("That’s not one of yours")
    );
    Ok(d)
}
/// Which of mine came from the gallery, or from that friend: its kind, its id there, its version and its id here.
pub(super) fn mine(friend: Option<&str>) -> Vec<Had> {
    Kind::ALL
        .into_iter()
        .flat_map(|k| own(k).into_iter().map(move |(id, v)| (k, id, v)))
        .filter_map(|(k, id, v)| {
            let g = &v["gallery"];
            if g["friend"].as_str() != friend {
                return None;
            }
            Some((
                k,
                g["id"].as_str()?.into(),
                g["version"].as_u64()?,
                id,
                g["code"] == true,
            ))
        })
        .collect()
}

fn show(refresh: bool) -> Result<V> {
    let (mut l, offline) = list(refresh)?;
    dress(&mut l, &store().join("previews"), &mine(None));
    Ok(json!({"ok": true, "offline": offline, "items": l}))
}
/// Notes in each one where its photos are and whether it is already here.
pub(super) fn dress(l: &mut [V], dir: &Path, have: &[Had]) {
    for x in l {
        let photos = photos(x, dir);
        for (k, _, at) in photos {
            x[k] = json!(if at.is_file() {
                at.to_string_lossy().into_owned()
            } else {
                String::new()
            });
        }
        // Only the files of the card: the rest of the program calls these two "wallpaper"
        x["wallpaper"] = x["preview"].clone();
        x["wallpaperNight"] = x["previewNight"].clone();
        let had = have
            .iter()
            .find(|(k, g, ..)| x["kind"] == k.name() && x["id"] == g.as_str());
        x["mine"] = had.map_or(V::Null, |h| json!(h.3));
        x["have"] = had.map_or(V::Null, |h| json!(h.2));
        x["haveCode"] = json!(had.is_some_and(|h| h.4));
        x["newer"] = json!(had.is_some_and(|h| x["version"].as_u64() > Some(h.2)));
    }
}

/// Brings the photos that are missing and forgets the ones of themes that are gone.
fn previews() -> Result<V> {
    let (l, _) = list(false)?;
    let dir = store().join("previews");
    fs::create_dir_all(&dir)?;
    let all: Vec<_> = l.iter().flat_map(|x| photos(x, &dir)).collect();
    let keep: HashSet<_> = all.iter().map(|p| p.2.clone()).collect();
    for e in fs::read_dir(&dir)?.flatten() {
        if !keep.contains(&e.path()) {
            let _ = fs::remove_file(e.path());
        }
    }
    let missing: Vec<_> = all.iter().filter(|p| !p.2.is_file()).collect();
    for some in missing.chunks(40) {
        let work = tempfile::Builder::new().prefix(".come-").tempdir_in(&dir)?;
        let mut c = curl();
        c.args([
            "-Z",
            "--parallel-max",
            "6",
            "--max-time",
            "60",
            "--max-filesize",
            "3000000",
        ]);
        for (i, p) in some.iter().enumerate() {
            c.arg("-o")
                .arg(work.path().join(i.to_string()))
                .arg(format!("{}/{}", address(), p.1));
        }
        c.output()?;
        // Each one counts on its own: one that did not arrive does not take the others with it
        for (i, p) in some.iter().enumerate() {
            let from = work.path().join(i.to_string());
            if fs::metadata(&from).is_ok_and(|m| m.len() > 0) {
                fs::rename(from, &p.2)?;
            }
        }
    }
    show(false)
}

fn get(kind: Kind, id: &str) -> Result<V> {
    let (l, _) = list(false)?;
    let x = l
        .iter()
        .find(|x| x["kind"] == kind.name() && x["id"] == id)
        .context(t("That’s no longer in the gallery"))?;
    fs::create_dir_all(store())?;
    let f = tempfile::Builder::new()
        .prefix(".theme-")
        .tempfile_in(store())?;
    let size = x["size"].as_u64().unwrap_or(0);
    let out = curl()
        .args(["--max-filesize", &size.to_string(), "-o"])
        .arg(f.path())
        .arg(format!(
            "{}/{}",
            address(),
            x["file"].as_str().unwrap_or("")
        ))
        .output()?;
    ensure!(
        out.status.success(),
        t("It couldn’t be downloaded. Try again")
    );
    receive(kind, x, f.path(), None)
}
fn arrived(x: &V, f: &Path) -> Result<pack::Unpacked> {
    ensure!(
        fs::metadata(f)?.len() == x["size"].as_u64().unwrap_or(0) && x["sha256"] == pack::sum(f)?,
        t("It didn’t arrive whole, so it wasn’t opened. Try again")
    );
    pack::unpack(f)
}
/// Something of mine that comes back from the cloud: with its own name and as if it had never left.
pub(super) fn back(kind: Kind, x: &V, f: &Path) -> Result<V> {
    let theme = arrived(x, f)?;
    ensure!(
        theme.kind == kind,
        t("It doesn’t match what the gallery lists, so it wasn’t opened")
    );
    let id = theme.keep_as(x["id"].as_str().unwrap_or(""))?;
    one(kind, &id)
}
/// Opens what arrived, only if it is what was told of it, and leaves it among mine.
pub(super) fn receive(kind: Kind, x: &V, f: &Path, friend: Option<&str>) -> Result<V> {
    let id = x["id"].as_str().unwrap_or("");
    let theme = arrived(x, f)?;
    ensure!(
        theme.kind == kind && (!theme.code || x["code"] == true),
        t("It doesn’t match what the gallery lists, so it wasn’t opened")
    );
    let have = mine(friend);
    let before = have
        .iter()
        .find(|(k, g, ..)| *k == kind && g.as_str() == id)
        .map(|h| h.3.as_str());
    let mut mark = json!({"id": id, "version": x["version"], "code": theme.code});
    if let Some(f) = friend {
        mark["friend"] = json!(f);
    }
    let here = theme.keep(Some((&mark, before)))?;
    if kind == Kind::Lock && in_use(&here) {
        put_lock(&here)?;
    }
    one(kind, &here)
}
fn one(kind: Kind, id: &str) -> Result<V> {
    let d = own_dir(kind, id)?;
    let v = kind.read(&d)?;
    Ok(json!({"ok": true, "kind": kind.name(), "id": id, "path": d, "name": v["name"]}))
}

/// The lock screens that come with NakarOS, one file each.
fn factory() -> Vec<(String, V)> {
    let Ok(d) = super::data().map(|d| d.join("lock/styles")) else {
        return vec![];
    };
    let mut l: Vec<_> = fs::read_dir(d)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let id = e.path().file_stem()?.to_str()?.to_string();
            let v: V = serde_json::from_slice(&fs::read(e.path()).ok()?).ok()?;
            (id_valid(&id) && style(&v)).then_some((id, v))
        })
        .collect();
    l.sort_by_key(|(id, v)| (v["order"].as_u64().unwrap_or(99), id.clone()));
    l
}
fn lock_file() -> PathBuf {
    config_dir().join("nakar/lock.json")
}
fn lock_now() -> V {
    fs::read(lock_file())
        .ok()
        .and_then(|t| serde_json::from_slice(&t).ok())
        .filter(style)
        .unwrap_or_else(|| json!({}))
}
/// The lock screens drawn by the theme in use (`lock` in its theme.json), as `theme:ID`. The first one is what is seen if nothing was chosen.
fn of_theme(d: &Path) -> Vec<V> {
    let raw = read_json(&d.join("theme.json")).unwrap_or_default();
    if !raw["lock"]["view"].is_string() {
        return vec![];
    }
    let said = words(d);
    let say = |v: &V| {
        let s = v.as_str().unwrap_or("");
        let own = said[s].as_str().or_else(|| said[s][""].as_str());
        own.unwrap_or(s).to_string()
    };
    let one = |c: &V| {
        let photo = c["picture"]
            .as_str()
            .map(|p| d.join(p))
            .filter(|p| p.is_file());
        json!({"id": format!("theme:{}", c["id"].as_str().unwrap_or("")), "own": false, "name": say(&c["name"]), "about": say(&c["about"]),
               "author": say(&raw["name"]), "day": photo})
    };
    match raw["lock"]["choices"].as_array().filter(|l| !l.is_empty()) {
        Some(l) => l.iter().map(one).collect(),
        None => vec![one(
            &json!({"name": raw["name"], "picture": raw["wallpaper"]}),
        )],
    }
}
pub(super) fn theme_folder() -> Option<PathBuf> {
    let raw = fs::read_to_string(super::state().ok()?.join("theme")).ok()?;
    let d = raw.trim();
    if d.is_empty() {
        return None;
    }
    let p = PathBuf::from(d);
    if p.is_absolute() {
        return Some(p);
    }
    let resolved = super::themes::resolve_active_theme(Some(d), &super::themes::discover_themes());
    (!resolved.is_empty()).then(|| PathBuf::from(resolved))
}
fn theme_now() -> Vec<V> {
    theme_folder().map(|d| of_theme(&d)).unwrap_or_default()
}
/// Which of the theme's is in use, without the `theme:`; none if it is one of the others.
pub(super) fn lock_choice() -> Option<String> {
    let all = theme_now();
    let id = lock_now()["id"].as_str().map(String::from);
    if id.as_ref().is_some_and(|id| !id.starts_with("theme:")) {
        return None;
    }
    let one = all.iter().find(|l| l["id"].as_str() == id.as_deref());
    Some(
        one.or(all.first())?["id"]
            .as_str()?
            .strip_prefix("theme:")?
            .to_string(),
    )
}
fn in_use(id: &str) -> bool {
    lock_now()["id"] == format!("own:{id}")
}
/// Its photos, with their full path, or nothing where there is none.
fn images(d: &Path, v: &V) -> [Option<String>; 2] {
    ["day", "night"].map(|k| {
        let f = v[k].as_str().filter(|f| part_valid(f))?;
        Some(d.join(f))
            .filter(|p| p.is_file())
            .map(|p| p.to_string_lossy().into_owned())
    })
}
/// Uses a lock screen: one's own by its id, or a built-in one as `nakar:ID`. The desktop reads this file and passes it on.
fn put_lock(which: &str) -> Result<V> {
    let (id, v, photos) = if which.starts_with("theme:") {
        ensure!(
            theme_now().iter().any(|l| l["id"] == which),
            t("That lock screen is not here")
        );
        (which.to_string(), json!({}), [None, None])
    } else if let Some(f) = which.strip_prefix("nakar:") {
        let (_, v) = factory()
            .into_iter()
            .find(|(id, _)| id == f)
            .context(t("That lock screen is not here"))?;
        (which.to_string(), v, [None, None])
    } else {
        let d = own_dir(Kind::Lock, which)?;
        let v = Kind::Lock.read(&d)?;
        ensure!(style(&v), t("That lock screen is not here"));
        let photos = images(&d, &v);
        (format!("own:{which}"), v, photos)
    };
    let now = json!({"id": id, "clock": v["clock"], "veil": v["veil"], "card": v["card"], "day": photos[0], "night": photos[1]});
    write_atomic(
        &lock_file(),
        (serde_json::to_string_pretty(&now)? + "\n").as_bytes(),
    )?;
    Ok(json!({"ok": true, "lock": now}))
}

/// What is on this computer: my wallpapers, the lock screens, and which one is in use.
fn local() -> Result<V> {
    let card = |id: String, d: &Path, v: &V| {
        let [day, night] = images(d, v);
        json!({"id": id, "own": true, "name": v["name"], "author": v["author"], "about": v["about"], "gallery": v["gallery"]["id"],
               "day": day, "night": night, "style": {"clock": v["clock"], "veil": v["veil"], "card": v["card"]}})
    };
    let mine = |k: Kind| {
        own(k)
            .into_iter()
            .map(move |(id, v)| card(id.clone(), &k.dir().join(id), &v))
    };
    let drawn = theme_now();
    let first = drawn
        .first()
        .map_or("nakar:classic", |l| l["id"].as_str().unwrap_or(""))
        .to_string();
    let there = |id: &str| !id.starts_with("theme:") || drawn.iter().any(|l| l["id"] == id);
    let chosen = lock_now()["id"]
        .as_str()
        .filter(|id| there(id))
        .map(|s| s.trim_start_matches("own:").to_string());
    let lock = chosen.unwrap_or(first);
    let locks: Vec<V> = drawn
        .into_iter()
        .chain(factory().into_iter()
        .map(|(id, v)| {
            json!({"id": format!("nakar:{id}"), "own": false, "name": of_data(v["name"].as_str().unwrap_or(&id)),
                   "about": of_data(v["about"].as_str().unwrap_or("")),
                   "style": {"clock": v["clock"], "veil": v["veil"], "card": v["card"]}})
        }))
        .chain(mine(Kind::Lock))
        .collect();
    let background = fs::read_to_string(super::state()?.join("wallpaper")).unwrap_or_default();
    Ok(
        json!({"ok": true, "wallpapers": mine(Kind::Wallpaper).collect::<Vec<_>>(), "locks": locks, "lock": lock, "background": background.trim()}),
    )
}

/// Makes one from the person's photos and choices.
fn create(kind: Kind, m: &V) -> Result<V> {
    ensure!(kind != Kind::Theme, "Usage: nakar desktop themes create");
    let name = valid_name(m["name"].as_str().unwrap_or(""))?;
    let mut v = json!({"api": 1, "name": name});
    if kind == Kind::Lock {
        ensure!(style(m), t("The changes can’t be read"));
        for k in ["clock", "veil", "card"] {
            if !m[k].is_null() {
                v[k] = m[k].clone();
            }
        }
    }
    fs::create_dir_all(kind.dir())?;
    let work = tempfile::Builder::new()
        .prefix(".new-")
        .tempdir_in(kind.dir())?;
    let root = work.path().join("it");
    fs::create_dir(&root)?;
    for k in ["day", "night"] {
        let Some(f) = m[k].as_str().filter(|f| !f.is_empty()) else {
            continue;
        };
        let f = Path::new(f.strip_prefix("file://").unwrap_or(f));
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
        let to = format!("{k}.{ext}");
        super::photo::copy(f, &root.join(&to))?;
        v[k] = json!(to);
    }
    ensure!(
        kind == Kind::Lock || v["day"].is_string(),
        t("That image can’t be found")
    );
    kind.save(&root, &v)?;
    let id = id_fresh(kind, &name);
    fs::rename(&root, kind.dir().join(&id))?;
    one(kind, &id)
}

fn delete(kind: Kind, id: &str) -> Result<V> {
    let d = own_dir(kind, id)?;
    let used = match kind {
        Kind::Lock => in_use(id),
        Kind::Wallpaper => {
            let now = fs::read_to_string(super::state()?.join("wallpaper")).unwrap_or_default();
            now.trim() == format!("set:{id}")
        }
        Kind::Theme => bail!("Usage: nakar desktop themes delete"),
    };
    ensure!(
        !used,
        t("You’re using it. Switch to another one before deleting it")
    );
    nakar_files::throw(&d)?;
    Ok(json!({"ok": true}))
}

fn encoded(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b if b.is_ascii_alphanumeric() || b"-._~".contains(&b) => char::from(b).to_string(),
            b => format!("%{b:02X}"),
        })
        .collect()
}
/// Takes out of its photos where and when they were taken. What comes from a built-in theme stays as it is, or it would no longer be recognized as such.
pub(super) fn bare(kind: Kind, d: &Path) -> Result<()> {
    let left = match kind {
        Kind::Theme => pack::borrowed(d).map_or(vec![], |b| b.1),
        _ => vec![],
    };
    super::photo::clean_all(d, &left)
}
/// Leaves the theme ready to upload and says where. The person uploads it: nothing leaves this computer from here.
fn publish(kind: Kind, id: &str, m: &V) -> Result<V> {
    let d = own_dir(kind, id)?;
    let clean = |k: &str, most: usize, problem: &str| -> Result<String> {
        let s = m[k].as_str().unwrap_or("").trim().to_string();
        ensure!(
            (1..=most).contains(&s.chars().count()) && !s.chars().any(char::is_control),
            "{problem}"
        );
        Ok(s)
    };
    let author = clean(
        "author",
        40,
        t("Write the name you want to sign with, up to 40 characters"),
    )?;
    let about = clean("about", 200, t("Describe it in up to 200 characters"))?;
    let mut v = kind.read(&d)?;
    v["author"] = json!(author);
    v["about"] = json!(about);
    kind.save(&d, &v)?;
    bare(kind, &d)?;
    let to = pack::downloads().join(format!("{id}.zip"));
    pack::pack(kind, &d, id, &to)?;
    let size = fs::metadata(&to)?.len();
    if size > MOST {
        fs::remove_file(&to)?;
        bail!(t(
            "It’s over 25 MB, the most the gallery accepts. Try a lighter image"
        ));
    }
    let code = pack::unpack(&to)?.code;
    let name = v["name"].as_str().unwrap_or(id);
    Ok(json!({
        "ok": true, "path": to, "size": size, "code": code,
        "url": format!("{UPLOAD}?template=share.yml&title={}", encoded(name)),
    }))
}

pub(super) fn answers() -> Result<V> {
    let mut s = String::new();
    std::io::stdin().take(1 << 16).read_to_string(&mut s)?;
    serde_json::from_str(&s).context(t("The changes can’t be read"))
}

pub(super) fn order(args: &[String]) -> Result<()> {
    let r: Vec<&str> = args.iter().map(String::as_str).collect();
    let kind = |k: &str| Kind::of(k).context("theme|wallpaper|lock");
    let said = match r.as_slice() {
        ["list"] => show(false)?,
        ["list", "--refresh"] => show(true)?,
        ["previews"] => previews()?,
        ["local"] => local()?,
        ["get", k, id] => get(kind(k)?, id)?,
        ["publish", k, id] => publish(kind(k)?, id, &answers()?)?,
        ["create", k] => create(kind(k)?, &answers()?)?,
        ["lock", which] => put_lock(which)?,
        ["delete", k, id] => delete(kind(k)?, id)?,
        ["inspect", f] => pack::unpack(Path::new(f))?.about(),
        ["import", f] => {
            let it = pack::unpack(Path::new(f))?;
            let k = it.kind;
            one(k, &it.keep(None)?)?
        }
        ["export", k, id, a] => {
            let k = kind(k)?;
            pack::pack(k, &own_dir(k, id)?, id, Path::new(a))?;
            json!({"ok": true, "path": a})
        }
        _ => bail!(
            "Usage: nakar desktop gallery list [--refresh]|previews|local|get KIND ID|create KIND|publish KIND ID|lock ID|export KIND ID FILE|inspect FILE|import FILE|delete KIND ID"
        ),
    };
    println!("{said}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one() -> V {
        json!({"kind": "theme", "id": "dawn", "name": "Dawn", "version": 1, "size": 9, "code": false, "sha256": "a".repeat(64),
               "file": "packs/dawn-1.nakartheme", "preview": "previews/dawn.jpg", "lightColors": {}, "darkColors": {}})
    }

    #[test]
    fn what_makes_no_sense_is_left_out() {
        assert!(sound(&one()));
        for (k, v) in [
            ("id", json!("../dawn")),
            ("file", json!("../secret")),
            ("file", json!("/etc/passwd")),
            ("file", json!("https://other.example/x")),
            ("preview", json!("a/../../b.jpg")),
            ("previewNight", json!("a b.jpg")),
            ("sha256", json!("abc")),
            ("code", json!("no")),
            ("version", json!(-1)),
            ("kind", json!("program")),
            ("lightColors", V::Null),
        ] {
            let mut x = one();
            x[k] = v.clone();
            assert!(!sound(&x), "{k}: {v}");
        }
        assert_eq!(
            valid(&json!({"api": 1, "items": [one(), {"id": "x"}]}))
                .unwrap()
                .len(),
            1
        );
        assert!(valid(&json!({"api": 2, "items": []})).is_err());
    }

    #[test]
    fn the_theme_says_which_ones_it_draws() {
        let d = tempfile::tempdir().unwrap();
        let put = |f: &str, v: V| fs::write(d.path().join(f), v.to_string()).unwrap();
        put("theme.json", json!({"name": "Dawn"}));
        assert!(of_theme(d.path()).is_empty());
        put(
            "theme.json",
            json!({"name": "Dawn", "lock": {"view": "Lock.qml"}}),
        );
        assert_eq!(of_theme(d.path())[0]["id"], "theme:");
        fs::write(d.path().join("tall.jpg"), "").unwrap();
        put(
            "theme.json",
            json!({"name": "Dawn", "lock": {"view": "Lock.qml", "choices": [{"id": "tall", "name": "Tall", "picture": "tall.jpg"}, {"id": "low", "name": "Low", "picture": "../x.jpg"}]}}),
        );
        let l = of_theme(d.path());
        assert_eq!(
            (l.len(), &l[0]["id"], &l[0]["author"]),
            (2, &json!("theme:tall"), &json!("Dawn"))
        );
        assert!(l[0]["day"].as_str().unwrap().ends_with("/tall.jpg") && l[1]["day"].is_null());
    }

    #[test]
    fn a_lock_screen_is_only_data() {
        for ok in [
            json!({}),
            json!({"clock": {"place": "corner", "size": 1.4, "stack": true, "color": "accent"}, "veil": 0.3, "card": "bare"}),
        ] {
            assert!(style(&ok), "{ok}");
        }
        for bad in [
            json!(3),
            json!({"clock": "big"}),
            json!({"clock": {"place": "../x"}}),
            json!({"clock": {"size": 40}}),
            json!({"veil": 1}),
            json!({"card": "Bar.qml"}),
        ] {
            assert!(!style(&bad), "{bad}");
        }
    }

    #[test]
    fn a_new_version_brings_new_photos() {
        let (a, mut b) = (one(), one());
        b["sha256"] = json!("b".repeat(64));
        let d = Path::new("/p");
        assert_ne!(photos(&a, d)[0].2, photos(&b, d)[0].2);
        assert_eq!(photos(&a, d).len(), 1);
    }
}
