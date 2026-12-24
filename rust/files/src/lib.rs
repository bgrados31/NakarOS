//! Engine of Files (`nakar files`). Normal output contains a single JSON response.
mod disks;
mod glance;
mod manager;
mod parse;
mod picker;
mod programs;
mod recent;
mod search;
mod thumbnails;
mod transfer;
mod trash;
use anyhow::{Context, Result, bail, ensure};
use nakar_language::{t, tr};
use rustix::fs::{CWD, RenameFlags, renameat_with};
use serde_json::{Value as V, json};
use std::{
    env,
    ffi::OsString,
    fs::{self, File, Metadata},
    io::{self, Read, Write},
    os::unix::{
        ffi::{OsStrExt, OsStringExt},
        fs::{MetadataExt, PermissionsExt},
    },
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};
pub use {glance::base as package_name, transfer::single, trash::throw};
fn resp(ok: bool, msg: impl ToString, mut v: V) -> V {
    v["ok"] = json!(ok);
    v["msg"] = json!(msg.to_string());
    v
}
fn ok(v: V) -> V {
    resp(true, "", v)
}
fn error(e: &anyhow::Error) -> String {
    let Some(code) = e.downcast_ref::<io::Error>().and_then(|e| e.raw_os_error()) else {
        return e.to_string();
    };
    match code {
        1 | 13 => t("no permission"),
        17 => t("already exists"),
        2 => t("does not exist"),
        28 => t("no space left on disk"),
        30 => t("drive is read-only"),
        36 => t("name is too long"),
        39 => t("folder is not empty"),
        21 => t("is a folder"),
        20 => t("not a folder"),
        16 => t("is in use"),
        _ => return e.to_string(),
    }
    .into()
}
fn path(p: &Path) -> String {
    p.to_string_lossy().into_owned()
}
pub fn name(p: &Path) -> String {
    p.file_name()
        .unwrap_or(p.as_os_str())
        .to_string_lossy()
        .into_owned()
}
pub fn parent(p: &Path) -> &Path {
    p.parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."))
}
fn ext(p: &Path) -> String {
    p.extension()
        .unwrap_or_default()
        .to_string_lossy()
        .to_lowercase()
}
pub fn exists(p: &Path) -> bool {
    p.symlink_metadata().is_ok()
}
pub fn relocate(p: &Path, d: &Path) -> io::Result<()> {
    Ok(renameat_with(CWD, p, CWD, d, RenameFlags::NOREPLACE)?)
}
fn delete(p: &Path) -> io::Result<()> {
    if p.symlink_metadata()?.is_dir() {
        fs::remove_dir_all(p)
    } else {
        fs::remove_file(p)
    }
}
fn children(p: &Path) -> impl Iterator<Item = PathBuf> + use<> {
    fs::read_dir(p)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
}
fn save(p: &Path, b: &[u8]) -> Result<()> {
    fs::create_dir_all(parent(p))?;
    let mut t = tempfile::NamedTempFile::new_in(parent(p))?;
    t.write_all(b)?;
    t.persist(p)?;
    Ok(())
}
fn date(m: &Metadata) -> i64 {
    m.mtime() * 1000 + m.mtime_nsec() / 1000000
}
fn uri(p: &Path, wide: bool) -> String {
    let mut u = "file://".to_owned();
    for &b in p.as_os_str().as_bytes() {
        if b.is_ascii_alphanumeric()
            || b"/-_.~".contains(&b)
            || wide && b";,:@&=+$!*'()".contains(&b)
        {
            u.push(b as char)
        } else {
            u.push_str(&format!("%{b:02X}"))
        }
    }
    u
}
fn decode(t: &str) -> PathBuf {
    OsString::from_vec(percent_encoding::percent_decode_str(t).collect()).into()
}
pub fn cancel() -> Result<Arc<AtomicBool>> {
    let c = Arc::new(AtomicBool::new(false));
    signal_hook::flag::register(libc::SIGTERM, c.clone())?;
    Ok(c)
}
pub fn space(p: &Path) -> Option<(u64, u64)> {
    let st = rustix::fs::statvfs(p).ok()?;
    Some((st.f_bavail * st.f_frsize, st.f_blocks * st.f_frsize))
}
fn valid(n: &str) -> bool {
    !matches!(n, "" | "." | "..") && !n.contains('/')
}
fn create(op: &str, a: &[String], p: &Path) -> Result<V> {
    let tpl = op == "fromtemplate";
    let dir = op == "mkdir";
    let ren = op == "rename";
    let base = if ren {
        p.parent().unwrap_or(Path::new(""))
    } else {
        p
    };
    let template = Path::new(a.get(1).map_or("", String::as_str));
    if ren {
        ensure!(a.len() == 2, "usage: rename <path> <name>")
    }
    if tpl {
        ensure!(
            template.is_file(),
            "usage: fromtemplate <folder> <template> [name]"
        )
    }
    let given = a.get(if tpl { 2 } else { 1 }).map(|n| n.trim());
    let n = match given {
        Some(n) if !n.is_empty() => n.to_owned(),
        _ if ren => bail!("{}", t("invalid name")),
        _ if tpl => name(template),
        _ if dir => t("New folder").into(),
        _ => t("New document.txt").into(),
    };
    ensure!(valid(&n), "{}", t("invalid name"));
    let mut d = base.join(&n);
    let mut i = 2;
    while exists(&d) {
        ensure!(
            dir && given.is_none() || tpl && given.unwrap_or("").is_empty(),
            "{}",
            tr!("\"{n}\" already exists", n = n)
        );
        let k = if tpl {
            Path::new(&n).file_stem().unwrap().len()
        } else {
            n.len()
        };
        d = base.join(format!("{} {i}{}", &n[..k], &n[k..]));
        i += 1
    }
    let msg = if ren {
        relocate(p, &d)?;
        tr!("renamed to \"{n}\"", n = n)
    } else if dir {
        fs::create_dir(&d)?;
        tr!("folder \"{n}\" created", n = name(&d))
    } else if tpl {
        let mut t = tempfile::NamedTempFile::new_in(base)?;
        io::copy(&mut File::open(template)?, &mut t)?;
        t.persist_noclobber(&d)?;
        tr!("\"{n}\" created", n = name(&d))
    } else {
        File::create_new(&d)?;
        tr!("file \"{n}\" created", n = n)
    };
    Ok(resp(true, msg, json!({"path":d})))
}
fn bookmark(a: &[String]) -> Result<V> {
    ensure!(
        a.len() == 2 && matches!(a[0].as_str(), "add" | "remove"),
        "usage: bookmark add|remove <path>"
    );
    let p = normalize(Path::new(&a[1]));
    let n = name(&p);
    let u = uri(&p, false);
    let f = glib::user_config_dir().join("gtk-3.0/bookmarks");
    let txt = match fs::read_to_string(&f) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => String::new(),
        v => v?,
    };
    let mut lines: Vec<_> = txt.lines().filter(|l| !l.trim().is_empty()).collect();
    let equal = |l: &&str| l.split(' ').next() == Some(&u);
    let added = a[0] == "add";
    if added {
        if lines.iter().any(equal) {
            return Ok(resp(
                true,
                tr!("\"{n}\" is already in bookmarks", n = n),
                json!({}),
            ));
        }
        lines.push(&u);
    } else {
        lines.retain(|l| !equal(l));
    }
    save(
        &f,
        lines
            .iter()
            .map(|l| format!("{l}\n"))
            .collect::<String>()
            .as_bytes(),
    )?;
    Ok(resp(
        true,
        if added {
            tr!("\"{n}\" added to bookmarks", n = n)
        } else {
            tr!("\"{n}\" removed from bookmarks", n = n)
        },
        json!({}),
    ))
}
fn execute(op: &str, raw: &[OsString]) -> Result<V> {
    let paths: Vec<_> = raw.iter().map(PathBuf::from).collect();
    if matches!(
        op,
        "copy" | "move" | "auto" | "duplicate" | "conflicts" | "unmove" | "renamemany"
    ) {
        return transfer::order(op, &paths);
    }
    if matches!(
        op,
        "delete" | "trash" | "untrash" | "empty" | "restore" | "trashinfo" | "deltrash"
    ) {
        return trash::order(op, &paths);
    }
    let a = raw
        .iter()
        .map(|x| x.to_str().context(t("invalid name")).map(str::to_owned))
        .collect::<Result<Vec<_>>>()?;
    let p = paths.first().map_or(Path::new(""), PathBuf::as_path);
    match op {
        "" => bail!("{}", t("missing operation")),
        "mkdir" | "touch" | "rename" | "fromtemplate" => create(op, &a, p),
        "bookmark" => bookmark(&a),
        "chmod" => {
            ensure!(
                a.len() == 2
                    && (3..=4).contains(&a[1].len())
                    && a[1].bytes().all(|b| matches!(b, b'0'..=b'7')),
                "usage: chmod <path> <octal mode>"
            );
            fs::set_permissions(
                p,
                fs::Permissions::from_mode(u32::from_str_radix(&a[1], 8)?),
            )?;
            Ok(resp(
                true,
                t("permissions updated"),
                json!({"mode":p.metadata()?.mode()&0o7777}),
            ))
        }
        "recent" => Ok(recent::files(&a)),
        "big" | "same" => parse::order(p, op == "same"),
        "drives" | "mount" | "eject" => disks::order(op, &a),
        "apps" | "defaultapp" | "openwith" | "open" => programs::order(op, &a),
        "peek" | "extract" | "compress" | "thumbs" | "shrink" => glance::order(op, &a, p),
        _ => search::order(op, &a, p),
    }
}
pub fn main(args: Vec<OsString>) -> i32 {
    let op = args.get(1).and_then(|x| x.to_str()).unwrap_or("");
    let a = args.get(2..).unwrap_or_default();
    if args.first().is_some_and(|s| s == "recent") {
        return match recent::order(op, a) {
            Ok(()) => 0,
            Err(e) => {
                eprintln!("{e}");
                1
            }
        };
    }
    if matches!(op, "manager" | "picker") {
        return match manager::serve(op == "picker") {
            Ok(()) => 0,
            Err(e) => {
                eprintln!("{e}");
                1
            }
        };
    }
    let r = execute(op, a).unwrap_or_else(|e| resp(false, error(&e), json!({})));
    println!("{r}");
    i32::from(r["ok"] != true)
}
fn normalize(p: &Path) -> PathBuf {
    let mut d = PathBuf::new();
    for c in p.components() {
        match c {
            std::path::Component::ParentDir => {
                if d.ends_with("..") || !d.pop() && !d.is_absolute() {
                    d.push("..")
                }
            }
            std::path::Component::CurDir => (),
            _ => d.push(c),
        }
    }
    d
}
