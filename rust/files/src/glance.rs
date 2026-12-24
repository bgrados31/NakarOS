use super::*;
use crate::transfer::single;
pub fn base(p: &Path) -> String {
    let n = name(p);
    let lower = n.to_lowercase();
    for e in [
        ".tar.gz",
        ".tar.xz",
        ".tar.bz2",
        ".tar.zst",
        ".tar.lz4",
        ".tar.lzma",
    ] {
        if lower.ends_with(e) && n.len() > e.len() {
            return n[..n.len() - e.len()].into();
        }
    }
    p.file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}
fn compress(p: &Path, a: &[String]) -> Result<V> {
    ensure!(a.len() > 1, "{}", t("nothing to compress"));
    let n = if a.len() == 2 {
        base(Path::new(&a[1]))
    } else {
        t("Archive").into()
    };
    let d = single(&p.join(format!("{n}.zip")));
    let tmp = tempfile::Builder::new().suffix(".zip").tempfile_in(p)?;
    let mut c = Command::new("bsdtar");
    c.args(["-a", "-cf"]).arg(tmp.path());
    for f in &a[1..] {
        let f = std::path::absolute(f)?;
        c.arg("-C")
            .arg(parent(&f))
            .arg(Path::new(".").join(f.file_name().context(t("invalid name"))?));
    }
    let r = c
        .output()
        .context(t("bsdtar (libarchive) is required to compress"))?;
    ensure!(
        r.status.success(),
        "{}",
        String::from_utf8_lossy(&r.stderr)
            .lines()
            .last()
            .unwrap_or(t("could not compress"))
    );
    tmp.persist_noclobber(&d)?;
    Ok(resp(
        true,
        tr!("compressed to \"{n}\"", n = name(&d)),
        json!({"path":d}),
    ))
}
fn extract(p: &Path, here: bool) -> Result<V> {
    ensure!(p.is_file(), "{}", t("file doesn't exist"));
    let dir = parent(p);
    let src = std::path::absolute(p)?;
    let mut locked = false;
    let mut msg = t("no extraction tool found (bsdtar, 7z)").to_owned();
    let key = env::var_os("NAKAR_KEY").filter(|s| !s.is_empty());
    let engines = if key.is_some() {
        ["7z", "7za", "bsdtar", "unzip"]
    } else {
        ["bsdtar", "7z", "7za", "unzip"]
    };
    for app in engines {
        let tmp = tempfile::tempdir_in(dir)?;
        let mut c = Command::new(app);
        c.env_remove("NAKAR_KEY")
            .current_dir(tmp.path())
            .stdin(Stdio::null());
        // Tools must not open the terminal to ask for a password.
        use std::os::unix::process::CommandExt;
        unsafe {
            c.pre_exec(|| {
                if libc::setsid() < 0 {
                    Err(io::Error::last_os_error())
                } else {
                    Ok(())
                }
            });
        }
        let input = key.as_ref().filter(|_| matches!(app, "7z" | "7za"));
        match app {
            "bsdtar" => {
                // An ephemeral value prevents libarchive from asking for the password again without a terminal.
                c.arg("--passphrase")
                    .arg(tmp.path().file_name().unwrap())
                    .arg("-xf")
                    .arg(&src);
            }
            "unzip" if ext(p) == "zip" => {
                c.args(["-q", "-o"]).arg(&src);
            }
            "unzip" => continue,
            _ => {
                c.args(["x", "-y", "-bso0", "-bsp0"]);
                if input.is_none() {
                    c.arg("-p");
                }
                c.arg(&src);
            }
        }
        let r = if let Some(key) = input {
            // Without -p, 7z reads one line from stdin. The secret never enters the child's
            // environment, argument list, or error messages.
            let Ok(mut h) = c
                .stdin(Stdio::piped())
                .stderr(Stdio::piped())
                .stdout(Stdio::piped())
                .spawn()
            else {
                continue;
            };
            if let Some(mut input) = h.stdin.take() {
                let _ = input
                    .write_all(key.as_bytes())
                    .and_then(|_| input.write_all(b"\n"));
            }
            h.wait_with_output()?
        } else {
            let Ok(r) = c.output() else { continue };
            r
        };
        let items: Vec<_> = children(tmp.path()).collect();
        if r.status.success() && !items.is_empty() {
            let (from, d) = if here && items.len() == 1 {
                (&*items[0], single(&dir.join(items[0].file_name().unwrap())))
            } else {
                (tmp.path(), single(&dir.join(base(p))))
            };
            relocate(from, &d)?;
            return Ok(resp(
                true,
                tr!("extracted to \"{n}\"", n = name(&d)),
                json!({"path":d}),
            ));
        }
        let text = String::from_utf8_lossy(&[r.stderr.clone(), r.stdout].concat()).to_lowercase();
        locked |= ["password", "passphrase", "encrypted"]
            .iter()
            .any(|x| text.contains(x));
        if locked && matches!(app, "7z" | "7za") {
            break;
        }
        msg = String::from_utf8_lossy(&r.stderr)
            .lines()
            .last()
            .unwrap_or(t("could not extract"))
            .to_owned()
    }
    if locked {
        return Ok(resp(
            false,
            if key.is_some() {
                t("wrong password")
            } else {
                t("password protected")
            },
            json!({"locked":true}),
        ));
    }
    bail!("{}", tr!("could not extract: {msg}", msg = msg))
}
/// First page, rendered by Documents in another process: a broken PDF does not bring anything down.
/// Returns how many pages it has.
pub fn pdf(p: &Path, d: &Path, side: &str) -> Result<usize> {
    let nakar =
        std::env::var_os("NAKAR_BIN").map_or_else(std::env::current_exe, |b| Ok(b.into()))?;
    let r = Command::new(nakar)
        .args(["documents", "cover"])
        .arg(std::path::absolute(p)?)
        .args([side, "--a"])
        .arg(d)
        .output()?;
    ensure!(
        r.status.success() && d.is_file(),
        "{}",
        t("could not read PDF")
    );
    let said: V = serde_json::from_slice(&r.stdout).unwrap_or_default();
    Ok(said["pages"].as_u64().unwrap_or(0) as usize)
}
fn peek(p: &Path, archive: bool) -> Result<V> {
    if p.is_dir() {
        let v: Vec<_> = fs::read_dir(p)?.flatten().collect();
        return Ok(ok(
            json!({"kind":"dir","count":v.len(),"hidden":v.iter().filter(|e|e.file_name().as_bytes().starts_with(b".")).count()}),
        ));
    }
    let m = p.metadata()?;
    ensure!(m.is_file(), "{}", t("not a file"));
    if ext(p) == "pdf" {
        let dir = glib::user_cache_dir().join("nakar/glance");
        fs::create_dir_all(&dir)?;
        let key = md5::compute(format!(
            "{}\0{}\0{}",
            p.display(),
            m.mtime() as i128 * 1000000000 + m.mtime_nsec() as i128,
            m.len()
        ));
        // the filename has the page count appended
        let key = format!("{key:x}-");
        let done = children(&dir).find(|f| {
            f.file_name()
                .is_some_and(|n| n.as_bytes().starts_with(key.as_bytes()))
        });
        let d = match done {
            Some(d) => d,
            None => {
                let tmp = tempfile::tempdir_in(&dir)?;
                let f = tmp.path().join("p.png");
                let pages = pdf(p, &f, "1600").context(t("could not read PDF"))?;
                let d = dir.join(format!("{key}{pages}.png"));
                fs::rename(f, &d)?;
                d
            }
        };
        let pages = d
            .file_stem()
            .and_then(|n| n.to_str()?.rsplit('-').next()?.parse::<usize>().ok())
            .unwrap_or(0);
        let mut old: Vec<_> = children(&dir).filter(|f| ext(f) == "png").collect();
        old.sort_by_cached_key(|f| std::cmp::Reverse(f.metadata().and_then(|m| m.modified()).ok()));
        for f in old.iter().skip(200) {
            let _ = fs::remove_file(f);
        }
        return Ok(ok(json!({"kind":"pdf","image":d,"pages":pages})));
    }
    if archive {
        for (c, args) in [("bsdtar", &["-tf"][..]), ("7z", &["l", "-ba", "-p"][..])] {
            let Ok(r) = Command::new(c)
                .args(args)
                .arg(std::path::absolute(p)?)
                .stdin(Stdio::null())
                .output()
            else {
                continue;
            };
            let text = String::from_utf8_lossy(&r.stdout);
            if !r.status.success() {
                if c == "7z"
                    && format!("{text}{}", String::from_utf8_lossy(&r.stderr))
                        .to_lowercase()
                        .contains("password")
                {
                    return Ok(ok(
                        json!({"kind":"archive","items":[],"count":0,"locked":true}),
                    ));
                }
                continue;
            }
            let mut v: Vec<_> = text
                .lines()
                .filter_map(|l| if c == "7z" { l.get(53..) } else { Some(l) })
                .filter(|l| !l.is_empty())
                .collect();
            if !v.is_empty() {
                let n = v.len();
                v.truncate(500);
                return Ok(ok(json!({"kind":"archive","items":v,"count":n})));
            }
        }
    }
    let mut b = vec![];
    File::open(p)?.take(65536).read_to_end(&mut b)?;
    if b.contains(&0) {
        return Ok(ok(json!({"kind":"none"})));
    }
    Ok(ok(
        json!({"kind":"text","text":String::from_utf8_lossy(&b),"truncated":m.len()>b.len() as u64}),
    ))
}
pub fn order(op: &str, a: &[String], p: &Path) -> Result<V> {
    match op {
        "compress" => compress(p, a),
        "extract" => extract(p, a.get(1).is_some_and(|x| x == "here")),
        "peek" => {
            ensure!(!a.is_empty(), "{}", t("missing file"));
            Ok(peek(p,a.get(1).is_some_and(|x|x=="archive")).unwrap_or_else(|e|resp(false,error(&e),json!({"kind":if p.is_dir(){"dir"}else if p.exists()&&ext(p)=="pdf"{"pdf"}else{"none"}}))))
        }
        _ => crate::thumbnails::order(op, a),
    }
}
