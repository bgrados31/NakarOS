use super::*;
fn command(op: &str, p: &Path) -> Result<String> {
    let r = Command::new(env::current_exe()?)
        .args(["trash", op])
        .arg(p)
        .output()?;
    ensure!(
        r.status.success(),
        "{}",
        String::from_utf8_lossy(&r.stderr).trim()
    );
    let t = String::from_utf8(r.stdout)?;
    let t = t.trim_end_matches('\n');
    Ok(if t.starts_with('"') {
        serde_json::from_str(t)?
    } else {
        t.into()
    })
}
fn update(p: &Path, high: bool) -> Result<()> {
    let base = parent(parent(p));
    let f = base.join("directorysizes");
    if !p.is_dir() && !f.exists() {
        return Ok(());
    }
    let lock = File::open(base)?;
    lock.lock()?;
    let n = uri(Path::new(&name(p)), false)[7..].to_owned();
    let mut txt = String::new();
    for l in fs::read_to_string(&f).unwrap_or_default().lines() {
        if l.split_whitespace().nth(2) != Some(&n) {
            txt += l;
            txt.push('\n')
        }
    }
    if high && p.symlink_metadata()?.is_dir() {
        let m = base
            .join("info")
            .join(format!("{}.trashinfo", name(p)))
            .metadata()?;
        let size = search::info(p, usize::MAX).0;
        txt += &format!("{size} {} {n}\n", m.mtime())
    }
    save(&f, txt.as_bytes())
}
/// Returns where it ended up inside the trash.
pub fn throw(p: &Path) -> Result<PathBuf> {
    p.symlink_metadata()?;
    // Shared session memory is not a storage device.
    ensure!(
        !parent(p).canonicalize()?.starts_with("/dev/shm"),
        "nosupport"
    );
    ensure!(p.to_str().is_some(), "{}", t("invalid name"));
    let d = PathBuf::from(command("put", p)?);
    let _ = update(&d, true);
    Ok(d)
}
pub fn undo(p: &Path) -> Result<()> {
    ensure!(
        !exists(p),
        "{}",
        t("another item with that name already exists")
    );
    command("undo", p)?;
    Ok(())
}
struct Entry {
    p: PathBuf,
    orig: PathBuf,
    date: String,
    log: PathBuf,
}
fn list() -> Vec<Entry> {
    let mut dirs = vec![(glib::user_data_dir().join("Trash"), glib::user_data_dir())];
    let uid = rustix::process::getuid().as_raw();
    for (_, root_dir) in disks::mounts() {
        let r = PathBuf::from(root_dir);
        if r.starts_with("/dev") || r.starts_with("/proc") || r.starts_with("/sys") {
            continue;
        }
        dirs.push((r.join(format!(".Trash-{uid}")), r.clone()));
        let common = r.join(".Trash");
        if common
            .symlink_metadata()
            .is_ok_and(|m| m.is_dir() && m.mode() & 0o1000 != 0)
        {
            dirs.push((common.join(uid.to_string()), r))
        }
    }
    let mut v = vec![];
    for (base, root) in dirs {
        if ![base.clone(), base.join("info"), base.join("files")]
            .iter()
            .all(|d| {
                d.symlink_metadata()
                    .is_ok_and(|m| m.is_dir() && m.uid() == uid)
            })
        {
            continue;
        }
        for log in children(&base.join("info")) {
            if ext(&log) != "trashinfo" || !log.symlink_metadata().is_ok_and(|m| m.is_file()) {
                continue;
            }
            let Some(n) = log.file_stem().filter(|n| valid(&n.to_string_lossy())) else {
                continue;
            };
            let p = base.join("files").join(n);
            if !exists(&p) {
                continue;
            }
            let Ok(t) = fs::read_to_string(&log) else {
                continue;
            };
            let field = |k: &str| t.lines().find_map(|l| l.strip_prefix(k));
            let Some(o) = field("Path=") else { continue };
            let orig = decode(o);
            if orig
                .components()
                .any(|c| c == std::path::Component::ParentDir)
            {
                continue;
            }
            if orig.as_os_str().is_empty()
                || (orig.is_absolute()
                    && base != glib::user_data_dir().join("Trash")
                    && !orig.starts_with(&root))
            {
                continue;
            }
            let orig = root.join(orig);
            let date = field("DeletionDate=").unwrap_or("").to_owned();
            v.push(Entry { p, orig, date, log })
        }
    }
    v.sort_by_cached_key(|f| {
        std::cmp::Reverse((
            f.date.clone(),
            f.log.metadata().and_then(|m| m.modified()).ok(),
        ))
    });
    v
}
pub fn order(op: &str, a: &[PathBuf]) -> Result<V> {
    let mut bad = vec![];
    let mut back = vec![];
    let mut ns = vec![];
    let mut at = vec![];
    if matches!(op, "trash" | "delete") {
        for p in a {
            let r = if op == "delete" {
                delete(p).map_err(Into::into)
            } else {
                throw(p).map(|d| at.push(path(&d)))
            };
            match r {
                Ok(()) => back.push(path(p)),
                Err(e)
                    if op == "trash"
                        && (e.to_string() == "nosupport"
                            || exists(p)
                                && parent(p).metadata()?.dev()
                                    != glib::user_data_dir()
                                        .metadata()
                                        .map(|m| m.dev())
                                        .unwrap_or(0)) =>
                {
                    ns.push(path(p))
                }
                // Why, and not only which one: it is what lets the person do something about it
                Err(e) => bad.push(format!("{}: {}", name(p), error(&e))),
            }
        }
        let n = back.len();
        bad.truncate(3);
        if op == "delete" {
            return Ok(if bad.is_empty() {
                resp(
                    true,
                    if n == 1 {
                        tr!("{n} item permanently deleted", n = n)
                    } else {
                        tr!("{n} items permanently deleted", n = n)
                    },
                    json!({}),
                )
            } else {
                resp(
                    false,
                    tr!("{n} deleted · {bad}", n = n, bad = bad.join("; ")),
                    json!({}),
                )
            });
        }
        let msg = if bad.is_empty() {
            if n == 1 {
                tr!("{n} item moved to Trash", n = n)
            } else {
                tr!("{n} items moved to Trash", n = n)
            }
        } else if n == 0 {
            tr!("Could not move to Trash · {bad}", bad = bad.join("; "))
        } else if n == 1 {
            tr!(
                "{n} item moved to Trash · failed: {bad}",
                n = n,
                bad = bad.join("; ")
            )
        } else {
            tr!(
                "{n} items moved to Trash · failed: {bad}",
                n = n,
                bad = bad.join("; ")
            )
        };
        return Ok(resp(
            bad.is_empty() && ns.is_empty(),
            msg,
            json!({"nosupport":ns,"trashed":back,"at":at}),
        ));
    }
    let mut v = list();
    if op == "trashinfo" {
        let mut items = vec![];
        let mut total = 0;
        for f in v {
            let Ok(m) = f.p.symlink_metadata() else {
                continue;
            };
            let size = if m.is_dir() {
                search::info(&f.p, usize::MAX).0
            } else {
                m.len()
            };
            total += size;
            items.push(json!({"name":name(&f.p),"path":path(&f.p),"orig":path(&f.orig),"when":glib::DateTime::from_iso8601(&f.date,Some(&glib::TimeZone::local())).map_or(0,|d|d.to_unix()*1000),"mtime":date(&m),"size":size,"dir":m.is_dir()}))
        }
        return Ok(ok(json!({"items":items,"size":total})));
    }
    let all = if op == "empty" {
        v.iter().map(|f| f.p.clone()).collect()
    } else {
        a.to_vec()
    };
    for n in all {
        let r = (|| -> Result<()> {
            let i = v
                .iter()
                .position(|f| match op {
                    "untrash" => {
                        f.p == n
                            || f.orig == n
                            || parent(&n)
                                .canonicalize()
                                .is_ok_and(|p| p.join(n.file_name().unwrap_or_default()) == f.orig)
                    }
                    "empty" => f.p == n,
                    _ => n == f.p || n == Path::new(f.p.file_name().unwrap()),
                })
                .context(t("no longer in Trash"))?;
            let f = v.remove(i);
            if op == "empty" || op == "deltrash" {
                delete(&f.p)?
            } else {
                ensure!(
                    !exists(&f.orig),
                    "{}",
                    t("another item with that name already exists")
                );
                fs::create_dir_all(parent(&f.orig))?;
                relocate(&f.p, &f.orig)?
            }
            fs::remove_file(&f.log)?;
            let _ = update(&f.p, false);
            back.push(path(&f.orig));
            Ok(())
        })();
        if let Err(e) = r {
            bad.push(format!("{}: {}", name(&n), error(&e)))
        }
    }
    if op == "untrash" {
        return Ok(transfer::returned(back, bad, true));
    }
    let n = back.len();
    let msg = if !bad.is_empty() {
        let list = bad[..bad.len().min(3)].join(", ");
        if op == "restore" {
            tr!("could not restore: {list}", list = list)
        } else {
            tr!("could not delete: {list}", list = list)
        }
    } else if op == "empty" {
        t("Trash emptied").into()
    } else if op == "restore" {
        if n == 1 {
            tr!("{n} item restored", n = n)
        } else {
            tr!("{n} items restored", n = n)
        }
    } else if n == 1 {
        tr!("{n} item deleted", n = n)
    } else {
        tr!("{n} items deleted", n = n)
    };
    Ok(resp(
        bad.is_empty(),
        msg,
        if op == "restore" {
            json!({"made":back,"path":back.first().cloned().unwrap_or_default()})
        } else {
            json!({})
        },
    ))
}
