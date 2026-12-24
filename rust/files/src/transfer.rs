use super::*;
use std::collections::HashSet;
pub fn single(p: &Path) -> PathBuf {
    if !exists(p) {
        return p.into();
    }
    let n = p.file_name().unwrap_or_default().as_bytes();
    let mut k = p.file_stem().unwrap_or_default().len();
    if n[..k].ends_with(b".tar") {
        k -= 4
    }
    for i in 1.. {
        let tag = if i == 1 {
            t(" (copy)").into()
        } else {
            tr!(" (copy {i})", i = i)
        };
        let d = p.with_file_name(OsString::from_vec(
            [&n[..k], tag.as_bytes(), &n[k..]].concat(),
        ));
        if !exists(&d) {
            return d;
        }
    }
    unreachable!()
}
fn conflicts(a: &[PathBuf]) -> Result<V> {
    let [op, d, src @ ..] = a else {
        bail!("{}", t("nothing to paste"))
    };
    let mut v = vec![];
    for p in src {
        let dst = d.join(p.file_name().context(t("invalid name"))?);
        if !exists(&dst) {
            continue;
        }
        let same = equal(p, &dst);
        if same && op != Path::new("copy") {
            continue;
        }
        let info = |p: &Path| match p.symlink_metadata() {
            Ok(m) => json!({"size":if p.is_dir(){-1}else{m.len() as i64},"mtime":date(&m)}),
            _ => json!({"size":-1,"mtime":0}),
        };
        v.push(json!({"src":path(p),"name":name(p),"isDir":p.is_dir(),"same":same,"have":info(&dst),"new":info(p)}))
    }
    Ok(ok(json!({"conflicts":v})))
}
fn equal(p: &Path, d: &Path) -> bool {
    p == d
        || p.canonicalize()
            .is_ok_and(|r| d.canonicalize().is_ok_and(|t| t == r))
}
fn several(a: &[PathBuf]) -> Result<V> {
    ensure!(
        !a.is_empty() && a.len().is_multiple_of(2),
        "usage: renamemany <path> <name>…"
    );
    let mut plan = vec![];
    let mut destinations = HashSet::new();
    for par in a.as_chunks::<2>().0 {
        let p = &par[0];
        let n = par[1].to_str().unwrap_or("").trim();
        ensure!(valid(n), "{}", tr!("invalid name: \"{n}\"", n = n));
        let d = p.with_file_name(n);
        if *p == d {
            continue;
        }
        ensure!(
            destinations.insert(d.clone()),
            "{}",
            t("two items would end up with the same name")
        );
        let tmp = tempfile::tempdir_in(parent(p))?.keep();
        fs::remove_dir(&tmp)?;
        plan.push((p, tmp, d))
    }
    for (_, _, d) in &plan {
        ensure!(
            !exists(d) || plan.iter().any(|(p, _, _)| *p == d),
            "{}",
            tr!("\"{n}\" already exists", n = name(d))
        )
    }
    let mut half = 0;
    let mut pairs = vec![];
    let r = (|| -> io::Result<()> {
        for (p, tmp, _) in &plan {
            relocate(p, tmp)?;
            half += 1
        }
        for (p, tmp, d) in &plan {
            relocate(tmp, d)?;
            pairs.push([path(d), path(p)])
        }
        Ok(())
    })();
    if let Err(e) = r {
        for (p, tmp, _) in &plan[pairs.len()..half] {
            let _ = relocate(tmp, p);
        }
        return Ok(resp(false, error(&e.into()), json!({"pairs":pairs})));
    }
    let n = pairs.len();
    Ok(resp(
        true,
        if n == 0 {
            t("nothing to change").into()
        } else if n == 1 {
            tr!("{n} item renamed", n = n)
        } else {
            tr!("{n} items renamed", n = n)
        },
        json!({"pairs":pairs}),
    ))
}
struct Progress {
    cancel: Arc<AtomicBool>,
    total: u64,
    done: u64,
    n: usize,
    howmany: usize,
    start: u64,
    size: u64,
    d: String,
    f: String,
    r: bool,
    last: Instant,
}
impl Progress {
    fn new() -> Result<Self> {
        Ok(Self {
            cancel: cancel()?,
            total: 0,
            done: 0,
            n: 0,
            howmany: 0,
            start: 0,
            size: 0,
            d: String::new(),
            f: String::new(),
            r: false,
            last: Instant::now(),
        })
    }
    fn check(&self) -> Result<()> {
        ensure!(!self.cancel.load(Ordering::Relaxed), "{}", t("cancelled"));
        Ok(())
    }
    fn say(&mut self, force: bool) {
        if force || self.last.elapsed().as_millis() >= 120 {
            self.last = Instant::now();
            eprintln!(
                "{}",
                json!({"p":self.done,"t":self.total,"n":self.n,"of":self.howmany,"f":self.f,"d":self.d,"dp":self.done-self.start,"dt":self.size,"r":self.r})
            )
        }
    }
    fn measure(&self, p: &Path) -> Result<u64> {
        self.check()?;
        let m = p.symlink_metadata()?;
        if m.is_dir() {
            let mut n = 0;
            for e in fs::read_dir(p)? {
                n += self.measure(&e?.path())?
            }
            Ok(n)
        } else {
            Ok(if m.is_file() { m.len() } else { 0 })
        }
    }
    fn copy(&mut self, p: &Path, d: &Path) -> Result<()> {
        self.check()?;
        let m = p.symlink_metadata()?;
        if m.is_symlink() {
            std::os::unix::fs::symlink(fs::read_link(p)?, d)?;
            let ts = [
                rustix::fs::Timespec {
                    tv_sec: m.atime(),
                    tv_nsec: m.atime_nsec(),
                },
                rustix::fs::Timespec {
                    tv_sec: m.mtime(),
                    tv_nsec: m.mtime_nsec(),
                },
            ];
            rustix::fs::utimensat(
                CWD,
                d,
                &rustix::fs::Timestamps {
                    last_access: ts[0],
                    last_modification: ts[1],
                },
                rustix::fs::AtFlags::SYMLINK_NOFOLLOW,
            )?;
            return Ok(());
        }
        let f = if m.is_dir() {
            fs::create_dir(d)?;
            for e in fs::read_dir(p)? {
                let e = e?;
                self.copy(&e.path(), &d.join(e.file_name()))?
            }
            File::open(d)?
        } else {
            ensure!(m.is_file(), "{}", t("unsupported file type"));
            self.f = name(p);
            let mut input = File::open(p)?;
            let mut output = File::create_new(d)?;
            let mut quick = true;
            let mut buf = Vec::new();
            loop {
                self.check()?;
                let n = if quick {
                    match rustix::fs::copy_file_range(&input, None, &output, None, 1 << 20) {
                        Ok(n) => n,
                        Err(_) => {
                            quick = false;
                            buf.resize(1 << 20, 0);
                            continue;
                        }
                    }
                } else {
                    let n = input.read(&mut buf)?;
                    output.write_all(&buf[..n])?;
                    n
                };
                if n == 0 {
                    break;
                }
                self.done += n as u64;
                self.say(false)
            }
            ensure!(
                output.metadata()?.len() == m.len(),
                "{}",
                t("file changed while copying")
            );
            output.sync_data()?;
            output
        };
        f.set_permissions(fs::Permissions::from_mode(m.mode() & 0o1777))?;
        f.set_times(
            fs::FileTimes::new()
                .set_accessed(m.accessed()?)
                .set_modified(m.modified()?),
        )?;
        Ok(())
    }
    /// What was at the destination goes to the trash; returns where it ended up.
    fn pass(&mut self, p: &Path, d: &Path, mov: bool, heavy: bool) -> Result<Option<PathBuf>> {
        self.check()?;
        let tmp = if heavy {
            let tmp = tempfile::tempdir_in(parent(d))?;
            self.copy(p, &tmp.path().join("datum"))?;
            Some(tmp)
        } else {
            None
        };
        self.check()?;
        let origin = tmp
            .as_ref()
            .map(|t| t.path().join("datum"))
            .unwrap_or_else(|| p.into());
        let before = if self.r { Some(trash::throw(d)?) } else { None };
        if let Err(e) = relocate(&origin, d) {
            if self.r {
                let _ = trash::undo(d);
            }
            return Err(e.into());
        }
        if mov && heavy {
            delete(p)?
        }
        Ok(before)
    }
}
fn undo(a: &[PathBuf]) -> Result<V> {
    ensure!(
        !a.is_empty() && a.len().is_multiple_of(2),
        "usage: unmove <now> <before>…"
    );
    let mut pr = Progress::new()?;
    let mut back = vec![];
    let mut bad = vec![];
    for par in a.as_chunks::<2>().0 {
        let (p, d) = (&par[0], &par[1]);
        let r = (|| -> Result<()> {
            ensure!(exists(p), "{}", t("no longer where it was left"));
            ensure!(
                !exists(d),
                "{}",
                t("another item with that name already exists")
            );
            ensure!(parent(d).is_dir(), "{}", t("its folder no longer exists"));
            pr.pass(
                p,
                d,
                true,
                p.symlink_metadata()?.dev() != parent(d).metadata()?.dev(),
            )?;
            Ok(())
        })();
        match r {
            Ok(()) => back.push(path(d)),
            Err(e) => bad.push(format!("{}: {}", name(d), error(&e))),
        }
    }
    Ok(returned(back, bad, false))
}
pub fn returned(back: Vec<String>, bad: Vec<String>, of_trash: bool) -> V {
    let n = back.len();
    let mut msg = if of_trash {
        if n == 1 {
            tr!("{n} item restored from Trash", n = n)
        } else {
            tr!("{n} items restored from Trash", n = n)
        }
    } else if n == 1 {
        tr!("{n} item moved back", n = n)
    } else {
        tr!("{n} items moved back", n = n)
    };
    if !bad.is_empty() {
        msg += &format!(" · {}", bad[..bad.len().min(3)].join("; "))
    }
    resp(
        bad.is_empty(),
        msg,
        json!({"path":back.first().cloned().unwrap_or_default()}),
    )
}
pub fn order(op: &str, mut a: &[PathBuf]) -> Result<V> {
    match op {
        "unmove" => return undo(a),
        "renamemany" => return several(a),
        "conflicts" => return conflicts(a),
        _ => (),
    }
    let dup = op == "duplicate";
    let mut pr = Progress::new()?;
    let mut pol = V::Null;
    if !dup
        && let Some(j) = a
            .first()
            .and_then(|p| p.to_str())
            .and_then(|t| t.strip_prefix("--policy="))
    {
        pol = serde_json::from_str(j)?;
        a = &a[1..]
    }
    if !dup {
        ensure!(a.len() >= 2, "{}", t("nothing to paste"));
        ensure!(
            a[0].is_dir(),
            "{}",
            tr!(
                "Destination folder does not exist: {path}",
                path = a[0].display()
            )
        )
    }
    let mut plan = vec![];
    let mut bad = vec![];
    let mut skip = 0;
    for p in &a[usize::from(!dup)..] {
        if pr.cancel.load(Ordering::Relaxed) {
            break;
        }
        let dest = if dup { parent(p) } else { &a[0] };
        let r = (|| -> Result<()> {
            let m = p.symlink_metadata()?;
            let real = dest.canonicalize()?;
            ensure!(
                !m.is_dir() || !real.starts_with(p.canonicalize()?),
                "{}",
                t("cannot move a folder into itself")
            );
            let same = m.dev() == dest.metadata()?.dev();
            let mov = op == "move" || op == "auto" && same;
            if mov && parent(p).canonicalize()? == real {
                return Ok(());
            }
            let d = dest.join(p.file_name().context(t("invalid name"))?);
            let choice = p.to_str().and_then(|n| pol.get(n)).unwrap_or(&V::Null);
            if choice == "skip" && exists(&d) {
                skip += 1;
                return Ok(());
            }
            if choice == "replace" && d.is_dir() && !d.is_symlink() && !equal(p, &d) {
                ensure!(
                    !parent(p).canonicalize()?.starts_with(d.canonicalize()?),
                    "{}",
                    t("cannot replace a folder with its contents")
                );
            }
            let heavy = !mov || !same;
            let size = if heavy { pr.measure(p)? } else { 0 };
            pr.total += size;
            plan.push((p, d, mov, heavy, size, choice == "replace"));
            Ok(())
        })();
        if let Err(e) = r {
            bad.push(format!("{}: {}", name(p), error(&e)))
        }
    }
    pr.howmany = plan.len();
    if !dup && pr.total > 0 {
        if let Some((free, _)) = space(&a[0])
            && pr.total > free
        {
            return Ok(resp(
                false,
                tr!(
                    "Not enough space: {needs} needed, {free} free",
                    needs = disks::size(pr.total),
                    free = disks::size(free)
                ),
                json!({"nospace":true}),
            ));
        }
        pr.say(true)
    }
    let (mut made, mut pairs, mut replaced, mut at) = (vec![], vec![], vec![], vec![]);
    for (p, d, mov, heavy, size, replace) in plan {
        pr.r = replace && exists(&d) && !equal(p, &d);
        let d = if pr.r { d } else { single(&d) };
        pr.start = pr.done;
        pr.size = size;
        pr.f = name(p);
        pr.d = if size > 0 { path(&d) } else { String::new() };
        pr.say(size > 0);
        match pr.pass(p, &d, mov, heavy) {
            Ok(before) => {
                if let Some(before) = before {
                    replaced.push(path(&d));
                    at.push(path(&before))
                }
                if mov {
                    pairs.push([path(&d), path(p)])
                } else {
                    made.push(path(&d))
                }
            }
            Err(e) => {
                if pr.cancel.load(Ordering::Relaxed) {
                    break;
                }
                bad.push(format!("{}: {}", name(p), error(&e)))
            }
        }
        pr.n += 1;
        pr.say(pr.total > 0)
    }
    let n = made.len() + pairs.len();
    let failures = bad[..bad.len().min(3)].join("; ");
    if dup {
        ensure!(bad.is_empty(), "{failures}");
        return Ok(resp(
            true,
            if n == 1 {
                tr!("{n} item duplicated", n = n)
            } else {
                tr!("{n} items duplicated", n = n)
            },
            json!({"made":made,"path":made.first().cloned().unwrap_or_default()}),
        ));
    }
    let mut v = json!({"made":made,"pairs":pairs,"done":n,"replaced":replaced,"at":at});
    if pr.cancel.load(Ordering::Relaxed) {
        v["cancelled"] = json!(true);
        let msg = if op == "copy" {
            if n > 0 {
                tr!(
                    "Copy cancelled · {n} of {total} already done",
                    n = n,
                    total = pr.howmany
                )
            } else {
                t("Copy cancelled").into()
            }
        } else if n > 0 {
            tr!(
                "Move cancelled · {n} of {total} already done",
                n = n,
                total = pr.howmany
            )
        } else {
            t("Move cancelled").into()
        };
        return Ok(resp(false, msg, v));
    }
    let r = replaced.len();
    let k = n - r;
    let copy = !made.is_empty() || op == "copy";
    let mut parts = vec![];
    if !made.is_empty() && !pairs.is_empty() {
        let mov_s = if pairs.len() == 1 {
            tr!("{n} item moved", n = pairs.len())
        } else {
            tr!("{n} items moved", n = pairs.len())
        };
        let cop_s = if made.len() == 1 {
            tr!("{n} item copied", n = made.len())
        } else {
            tr!("{n} items copied", n = made.len())
        };
        parts.push(format!("{mov_s} · {cop_s}"))
    } else if k > 0 || r == 0 {
        parts.push(if copy {
            if k == 1 {
                tr!("{k} item copied", k = k)
            } else {
                tr!("{k} items copied", k = k)
            }
        } else if k == 1 {
            tr!("{k} item moved", k = k)
        } else {
            tr!("{k} items moved", k = k)
        })
    }
    if r > 0 {
        parts.push(if r == 1 {
            tr!("{r} item replaced (previous version is in Trash)", r = r)
        } else {
            tr!("{r} items replaced (previous version is in Trash)", r = r)
        })
    }
    if skip > 0 {
        parts.push(if skip == 1 {
            tr!("{skip} item skipped", skip = skip)
        } else {
            tr!("{skip} items skipped", skip = skip)
        })
    }
    if !bad.is_empty() {
        parts.push(failures)
    }
    Ok(resp(bad.is_empty(), parts.join(" · "), v))
}
