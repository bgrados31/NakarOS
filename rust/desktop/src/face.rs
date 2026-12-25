//! The theme's drawing of the lock (`lock` in its theme.json), also for signing in.
//!
//! The sign-in screen belongs to everybody: whatever is drawn there is next to everyone's password. So a theme never gets there by itself. The
//! person asks for it, an administrator says yes with their password, and what stays is a copy that only root writes (`nakar-face@.service`):
//! changing the theme afterwards changes nothing there.
use super::{
    gallery::{lock_choice, theme_folder},
    themes::{config_dir, write_atomic},
    widgets::{read_json, words},
};
use anyhow::{Context, Result, bail, ensure};
use nakar_language::t;
use serde_json::{Map, Value as V, json};
use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::Command,
};

const PLACE: &str = "/var/lib/nakar/faces";
const MOST_FILES: usize = 400;
const MOST_BYTES: u64 = 48 << 20;
const MOST_TOTAL: u64 = 96 << 20;
const KINDS: [&str; 12] = [
    "qml", "js", "png", "jpg", "webp", "svg", "mp4", "webm", "ttf", "otf", "qsb", "json",
];

/// `lock/art/v.png`: inside, without hidden names, and only what a drawing is made of.
fn part_ok(p: &str) -> bool {
    let parts: Vec<_> = p.split('/').collect();
    let last = parts[parts.len() - 1];
    parts.len() <= 6
        && parts.iter().all(|x| {
            !x.is_empty()
                && !x.starts_with('.')
                && x.len() <= 80
                && x.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
        })
        && (last == "qmldir"
            || last
                .rsplit_once('.')
                .is_some_and(|(_, k)| KINDS.contains(&k)))
}

fn place() -> PathBuf {
    std::env::var_os("NAKAR_FACES_DIR").map_or_else(|| PLACE.into(), PathBuf::from)
}
fn person() -> Result<String> {
    glib::user_name().into_string().ok().context("USER")
}
fn wish() -> PathBuf {
    config_dir().join("nakar/login-face")
}

/// Everything in `dir/sub`, as `sub/…`.
fn walk(dir: &Path, sub: &str, out: &mut Vec<String>) -> Result<()> {
    for e in fs::read_dir(dir.join(sub))? {
        let e = e?;
        let p = format!("{sub}/{}", e.file_name().to_string_lossy());
        let m = fs::metadata(e.path())?;
        if m.is_dir() {
            walk(dir, &p, out)?;
        } else if part_ok(&p) {
            out.push(p);
        }
        ensure!(out.len() <= MOST_FILES, "> {MOST_FILES}");
    }
    Ok(())
}

/// What goes there: the view, the folder `lock/` and the fonts of the theme. And its texts for this screen, in every language it speaks.
fn gather(dir: &Path) -> Result<V> {
    let raw = read_json(&dir.join("theme.json")).context("theme.json")?;
    let view = raw["lock"]["view"]
        .as_str()
        .filter(|v| part_ok(v) && !v.contains('/'))
        .context(t("This theme does not draw the lock screen"))?;
    let mut files = vec![view.to_string()];
    if dir.join("lock").is_dir() {
        walk(dir, "lock", &mut files)?;
    }
    files.retain(|f| !f.starts_with("lock/previews/"));
    for f in raw["fonts"].as_array().into_iter().flatten() {
        files.extend(f.as_str().filter(|f| part_ok(f)).map(String::from));
    }
    files.sort();
    files.dedup();
    let said: Map<String, V> = words(dir)
        .as_object()
        .into_iter()
        .flatten()
        .filter_map(|(k, v)| Some((k.clone(), v["lock"].as_str()?.into())))
        .collect();
    Ok(
        json!({"view": view, "theme": dir.file_name().unwrap_or_default().to_string_lossy(), "words": said, "files": files}),
    )
}

/// Which style this person sees when signing in, or none: they asked for it, the copy is of the theme they wear and it is what they chose.
pub(super) fn choice() -> Option<String> {
    if !wish().exists() {
        return None;
    }
    let there = read_json(&place().join(person().ok()?).join("face.json"))?;
    let dir = theme_folder()?;
    (dir.file_name()?.to_str()? == there["theme"].as_str()?)
        .then(lock_choice)
        .flatten()
}

fn on() -> Result<V> {
    let dir = theme_folder().context(t("This theme does not draw the lock screen"))?;
    let all = gather(&dir)?;
    let run = std::env::var_os("XDG_RUNTIME_DIR").context("XDG_RUNTIME_DIR")?;
    let room = PathBuf::from(run).join("nakar-face");
    let _ = fs::remove_dir_all(&room);
    fs::create_dir(&room)?;
    fs::set_permissions(&room, fs::Permissions::from_mode(0o700))?;
    for (n, f) in all["files"].as_array().into_iter().flatten().enumerate() {
        fs::copy(dir.join(f.as_str().unwrap_or("")), room.join(n.to_string()))
            .with_context(|| f.to_string())?;
    }
    fs::write(room.join("face.json"), serde_json::to_vec(&all)?)?;
    // Whoever administers the computer is asked for their password here
    let done = Command::new("systemctl")
        .arg("start")
        .arg(format!("nakar-face@{}.service", person()?))
        .output()?;
    let _ = fs::remove_dir_all(&room);
    ensure!(
        done.status.success(),
        t("The sign-in screen was not changed")
    );
    write_atomic(&wish(), b"")?;
    super::mode::notify();
    show()
}

fn show() -> Result<V> {
    Ok(json!({"ok": true, "on": choice().is_some(), "can": lock_choice().is_some()}))
}

pub(super) fn order(args: &[String]) -> Result<()> {
    let list: Vec<&str> = args.iter().map(String::as_str).collect();
    let said = match list[..] {
        [] | ["show"] => show()?,
        ["on"] => on()?,
        ["off"] => {
            if wish().exists() {
                fs::remove_file(wish())?;
            }
            super::mode::notify();
            show()?
        }
        ["keep", who] => {
            let uid = super::screens::uid_of(who)?;
            let people = std::env::var_os("NAKAR_PEOPLE_DIR")
                .map_or_else(|| "/run/user".into(), PathBuf::from);
            let room = people.join(uid.to_string()).join("nakar-face");
            keep_from(&room, uid, &place(), who)?;
            json!({"ok": true})
        }
        _ => bail!("Usage: nakar desktop login-face [show|on|off]"),
    };
    println!("{said}");
    Ok(())
}

// ── the system's side: nothing of what is in the room is believed ──

fn keep_from(room: &Path, uid: u32, place: &Path, who: &str) -> Result<()> {
    let read = |f: &str, most| super::screens::theirs(&room.join(f), uid, most);
    let all: V = serde_json::from_slice(&read("face.json", 1 << 20)?)?;
    let files: Vec<&str> = all["files"]
        .as_array()
        .context("files")?
        .iter()
        .filter_map(V::as_str)
        .collect();
    let view = all["view"].as_str().unwrap_or("");
    let theme = all["theme"].as_str().unwrap_or("");
    ensure!(
        files.len() <= MOST_FILES
            && files.iter().all(|f| part_ok(f))
            && files.contains(&view)
            && !theme.is_empty()
            && theme.len() <= 80,
        "files"
    );
    fs::create_dir_all(place)?;
    let (new, to) = (place.join(format!(".{who}.new")), place.join(who));
    let _ = fs::remove_dir_all(&new);
    fs::create_dir(&new)?;
    let mut total = 0;
    for (n, f) in files.iter().enumerate() {
        let b = read(&n.to_string(), MOST_BYTES)?;
        total += b.len() as u64;
        ensure!(total <= MOST_TOTAL, "> {} MB", MOST_TOTAL >> 20);
        let p = new.join(f);
        fs::create_dir_all(p.parent().context("files")?)?;
        fs::write(p, b)?;
    }
    let words: Map<String, V> = all["words"]
        .as_object()
        .into_iter()
        .flatten()
        .filter(|(_, v)| v.is_string())
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    fs::write(
        new.join("face.json"),
        serde_json::to_vec(&json!({"view": view, "theme": theme, "words": words}))?,
    )?;
    let _ = fs::remove_dir_all(&to);
    fs::rename(&new, &to)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_a_drawing_is_made_of() {
        for ok in ["Lock.qml", "lock/art/v.png", "lock/qmldir", "fonts/A-B.ttf"] {
            assert!(part_ok(ok), "{ok}");
        }
        for bad in [
            "",
            "/etc/x.qml",
            "../x.qml",
            "lock/../x.qml",
            "lock/.x.qml",
            "lock/run.sh",
            "lock//a.js",
            "a/b/c/d/e/f/g.js",
            "lock/ñ.js",
        ] {
            assert!(!part_ok(bad), "{bad}");
        }
    }

    #[test]
    fn the_copy_is_whole_and_only_of_what_was_declared() {
        let d = tempfile::tempdir().unwrap();
        let (theme, room, place) = (
            d.path().join("dawn"),
            d.path().join("room"),
            d.path().join("faces"),
        );
        for p in [
            theme.join("lock/previews"),
            theme.join("languages"),
            room.clone(),
        ] {
            fs::create_dir_all(p).unwrap();
        }
        let put = |f: &str, t: &str| fs::write(theme.join(f), t).unwrap();
        put(
            "theme.json",
            r#"{"lock": {"view": "Lock.qml"}, "fonts": []}"#,
        );
        put("Lock.qml", "Item {}");
        put("lock/A.qml", "A");
        put("lock/notes.txt", "no");
        put("lock/previews/a.png", "no");
        let all = gather(&theme).unwrap();
        assert_eq!(all["files"], json!(["Lock.qml", "lock/A.qml"]));
        fs::write(room.join("face.json"), all.to_string()).unwrap();
        fs::write(room.join("0"), "Item {}").unwrap();
        let uid = rustix::process::getuid().as_raw();
        assert!(
            keep_from(&room, uid, &place, "ana").is_err(),
            "one is missing"
        );
        assert!(!place.join("ana").exists());
        std::os::unix::fs::symlink("/etc/passwd", room.join("1")).unwrap();
        assert!(keep_from(&room, uid, &place, "ana").is_err(), "nor a link");
        fs::remove_file(room.join("1")).unwrap();
        fs::write(room.join("1"), "A").unwrap();
        keep_from(&room, uid, &place, "ana").unwrap();
        assert_eq!(
            fs::read_to_string(place.join("ana/lock/A.qml")).unwrap(),
            "A"
        );
        fs::write(
            room.join("face.json"),
            json!({"view": "Lock.qml", "theme": "x", "files": ["Lock.qml", "../../a.qml"]})
                .to_string(),
        )
        .unwrap();
        assert!(keep_from(&room, uid, &place, "ana").is_err());
        assert!(place.join("ana/Lock.qml").exists(), "what was there stays");
    }
}
