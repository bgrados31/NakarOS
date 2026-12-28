use super::*;
use std::{
    collections::{HashMap, HashSet},
    os::unix::process::CommandExt,
    sync::LazyLock,
};
fn data() -> Vec<PathBuf> {
    let mut v = vec![glib::user_data_dir()];
    v.extend(glib::system_data_dirs());
    v.push("/var/lib/flatpak/exports/share".into());
    v.push(glib::home_dir().join(".local/share/flatpak/exports/share"));
    v
}
static GLOBS: LazyLock<Vec<(u32, String, String)>> = LazyLock::new(|| {
    let mut v = vec![];
    for d in data() {
        for l in fs::read_to_string(d.join("mime/globs2"))
            .unwrap_or_default()
            .lines()
        {
            let mut it = l.split(':');
            if let (Some(w), Some(t), Some(g)) =
                (it.next().and_then(|x| x.parse().ok()), it.next(), it.next())
            {
                v.push((w, t.to_owned(), g.to_owned()))
            }
        }
    }
    v.sort_by_key(|x| std::cmp::Reverse((x.0, x.2.len())));
    v
});
pub fn globs(t: &str) -> Vec<String> {
    GLOBS
        .iter()
        .filter(|(_, kind, _)| {
            kind == t || t.strip_suffix('*').is_some_and(|p| kind.starts_with(p))
        })
        .map(|x| x.2.clone())
        .collect()
}
pub fn kind(p: &Path) -> String {
    if p.is_dir() {
        return "inode/directory".into();
    }
    if p.is_symlink() && !p.exists() {
        return "inode/symlink".into();
    }
    let n = name(p).to_lowercase();
    for (_, t, g) in GLOBS.iter() {
        if g.strip_prefix('*').map_or_else(
            || g.eq_ignore_ascii_case(&n),
            |s| n.ends_with(&s.to_lowercase()),
        ) {
            return t.clone();
        }
    }
    let mut buf = [0; 4096];
    let b = if p.is_file() {
        File::open(p)
            .and_then(|mut f| f.read(&mut buf))
            .unwrap_or(0)
    } else {
        0
    };
    let b = &buf[..b];
    match ext(p).as_str() {
        "txt" | "log" => "text/plain",
        "jpg" | "jpeg" => "image/jpeg",
        "png" => "image/png",
        "pdf" => "application/pdf",
        "mp4" => "video/mp4",
        "mp3" => "audio/mpeg",
        "zip" => "application/zip",
        "json" => "application/json",
        _ if b.starts_with(b"%PDF-") => "application/pdf",
        _ if b.starts_with(b"\x89PNG") => "image/png",
        _ if b.starts_with(b"\xff\xd8\xff") => "image/jpeg",
        _ if b.starts_with(b"PK\x03\x04") => "application/zip",
        _ if !b.is_empty() && !b.contains(&0) && std::str::from_utf8(b).is_ok() => "text/plain",
        _ => "application/octet-stream",
    }
    .into()
}
fn read(p: &Path, group: &str) -> HashMap<String, String> {
    let mut v = HashMap::new();
    let mut inside = false;
    for l in fs::read_to_string(p)
        .unwrap_or_default()
        .lines()
        .map(str::trim)
    {
        if l.starts_with('[') {
            inside = l == group
        } else if inside && let Some((k, x)) = l.split_once('=') {
            v.insert(k.trim().to_owned(), x.trim().to_owned());
        }
    }
    v
}
fn desktops() -> HashMap<String, PathBuf> {
    let mut v = HashMap::new();
    for dir in data() {
        let base = dir.join("applications");
        let mut stack = vec![base.clone()];
        while let Some(d) = stack.pop() {
            for p in children(&d) {
                if p.is_dir() && !p.is_symlink() {
                    stack.push(p)
                } else if ext(&p) == "desktop" && p.is_file() {
                    let id = path(p.strip_prefix(&base).unwrap()).replace('/', "-");
                    v.entry(id).or_insert(p);
                }
            }
        }
    }
    v
}
fn apps(t: &str, files: &HashMap<String, PathBuf>, show: bool) -> Vec<V> {
    let mut dirs = vec![glib::user_config_dir()];
    dirs.extend(glib::system_config_dirs());
    dirs.extend(data().iter().map(|d| d.join("applications")));
    let mut ids = vec![];
    let mut preferred = vec![];
    let mut excluded = HashSet::new();
    for d in dirs {
        let mut lists = vec![];
        for de in env::var("XDG_CURRENT_DESKTOP")
            .unwrap_or_default()
            .split(':')
            .filter(|s| !s.is_empty())
        {
            lists.push(d.join(format!("{}-mimeapps.list", de.to_lowercase())))
        }
        lists.push(d.join("mimeapps.list"));
        lists.push(d.join("mimeinfo.cache"));
        for f in lists {
            if !f.is_file() {
                continue;
            }
            // untranslated: from here
            for group in [
                "[Default Applications]",
                "[Added Associations]",
                "[Removed Associations]",
                "[MIME Cache]",
            ] {
                if let Some(x) = read(&f, group).get(t) {
                    for id in x.split(';').filter(|id| !id.is_empty()) {
                        if excluded.contains(id) {
                            continue;
                        }
                        match group {
                            "[Default Applications]" => preferred.push(id.to_owned()),
                            "[Removed Associations]" => {
                                excluded.insert(id.to_owned());
                            }
                            _ => ids.push(id.to_owned()),
                        }
                    }
                }
            }
            // untranslated: to here
        }
    }
    let mut seen = HashSet::new();
    let mut v = vec![];
    for id in preferred.into_iter().chain(ids) {
        if !seen.insert(id.clone()) {
            continue;
        }
        let Some(f) = files.get(&id) else { continue };
        let x = read(f, "[Desktop Entry]"); // untranslated
        if x.get("Hidden").is_some_and(|x| x == "true")
            || show && x.get("NoDisplay").is_some_and(|x| x == "true")
        {
            continue;
        }
        if let Some(n) = nakar_language::field("Name", |c| x.get(c).map(|n| n.to_string())) {
            v.push(json!({"id":id,"name":n,"default":v.is_empty()}))
        }
    }
    v
}
fn set(t: &str, id: &str) -> Result<()> {
    let p = glib::user_config_dir().join("mimeapps.list");
    let txt = if p.exists() {
        fs::read_to_string(&p)?
    } else {
        String::new()
    };
    let mut out = String::new();
    let mut inside = false;
    let mut written = false;
    for l in txt.lines() {
        if l.starts_with('[') {
            inside = l.trim() == "[Default Applications]"; // untranslated
            if inside {
                out += &format!("{l}\n{t}={id};\n");
                written = true;
                continue;
            }
        }
        if inside && l.split_once('=').is_some_and(|x| x.0.trim() == t) {
            continue;
        }
        out += l;
        out.push('\n')
    }
    if !written {
        out += &format!("[Default Applications]\n{t}={id};\n") // untranslated
    }
    save(&p, out.as_bytes())
}
fn launch(c: &mut Command) -> Result<()> {
    c.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    // The child detaches before running the application.
    unsafe {
        c.pre_exec(|| {
            if libc::setsid() < 0 {
                Err(io::Error::last_os_error())
            } else {
                Ok(())
            }
        });
    }
    c.spawn()?;
    Ok(())
}
fn open(f: &Path, paths: &[String]) -> Result<()> {
    let x = read(f, "[Desktop Entry]"); // untranslated
    let cmd = x.get("Exec").context(t("app not found"))?;
    let tokens = glib::shell_parse_argv(cmd)?;
    ensure!(
        tokens
            .first()
            .is_some_and(|t| !t.as_bytes().starts_with(b"%")),
        "{}",
        t("invalid app command")
    );
    if paths.len() > 1 && tokens.iter().any(|x| x == "%f" || x == "%u") {
        for p in paths {
            open(f, std::slice::from_ref(p))?
        }
        return Ok(());
    }
    let mut args = vec![];
    for t in tokens {
        match t.to_string_lossy().as_ref() {
            "%f" | "%F" => args.extend(paths.iter().cloned()),
            "%u" | "%U" => args.extend(paths.iter().map(|p| uri(Path::new(p), false))),
            "%i" => {
                if let Some(icon) = x.get("Icon") {
                    args.extend(["--icon".into(), icon.clone()])
                }
            }
            "%c" => args.push(x.get("Name").cloned().unwrap_or_default()),
            "%k" => args.push(path(f)),
            "%d" | "%D" | "%n" | "%N" | "%v" | "%m" => (),
            t => args.push(t.replace("%%", "%")),
        }
    }
    ensure!(!args.is_empty(), "{}", t("app not found"));
    if x.get("Terminal").is_some_and(|s| s == "true") {
        args.splice(..0, nakar_terminal());
    }
    let mut c = Command::new(&args[0]);
    c.args(&args[1..]);
    if let Some(dir) = x.get("Path").filter(|x| !x.is_empty()) {
        c.current_dir(dir);
    }
    launch(&mut c)
}
/// What opens a program inside a terminal: `nakar terminal -e` knows which one the person uses.
pub fn nakar_terminal() -> [String; 3] {
    let nakar = env::var("NAKAR_BIN").unwrap_or_else(|_| "nakar".into());
    [nakar, "terminal".into(), "-e".into()]
}
pub fn order(op: &str, a: &[String]) -> Result<V> {
    let files = desktops();
    match op {
        "apps" => Ok(ok(
            json!({"apps":a.first().map(|p|apps(&kind(Path::new(p)),&files,true)).unwrap_or_default()}),
        )),
        "defaultapp" => {
            ensure!(
                a.len() == 2 && Path::new(&a[1]).is_file(),
                "{}",
                t("file doesn't exist")
            );
            let mime = kind(Path::new(&a[1]));
            ensure!(
                apps(&mime, &files, true).iter().any(|x| x["id"] == a[0]),
                "{}",
                t("app is not available for this file")
            );
            ensure!(
                mime != "application/octet-stream",
                "{}",
                t("could not identify file type")
            );
            set(&mime, &a[0]).context(t("could not change default app"))?;
            Ok(resp(true, t("default app updated"), json!({})))
        }
        "openwith" => {
            ensure!(a.len() > 1, "usage: openwith <id> <path>...");
            open(files.get(&a[0]).context(t("app not found"))?, &a[1..])?;
            Ok(ok(json!({})))
        }
        _ => {
            ensure!(!a.is_empty(), "{}", t("missing file"));
            for arg in a {
                let p = std::path::absolute(arg)?;
                ensure!(p.exists(), "{}", t("file doesn't exist"));
                let n = name(&p);
                let e = ext(&p);
                if matches!(e.as_str(), "desktop" | "appimage") {
                    if rustix::fs::access(&p, rustix::fs::Access::EXEC_OK).is_err() {
                        return Ok(resp(
                            false,
                            tr!("\"{n}\" does not have execute permission", n = n),
                            json!({"noexec":true}),
                        ));
                    }
                    if e == "desktop" {
                        open(&p, &[])?
                    } else {
                        launch(&mut Command::new(&p))?
                    }
                } else {
                    let list = apps(&kind(&p), &files, false);
                    let Some(id) = list.first().and_then(|x| x["id"].as_str()) else {
                        return Ok(resp(
                            false,
                            tr!("No app available to open \"{n}\"", n = n),
                            json!({"noapp":true}),
                        ));
                    };
                    open(&files[id], &[path(&p)])?;
                }
                let _ = recent::add(&p, "nakar-files");
            }
            Ok(ok(json!({})))
        }
    }
}
