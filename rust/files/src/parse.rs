use super::*;
use std::collections::{HashMap, HashSet};
struct Analysis {
    dev: u64,
    seen: HashSet<(u64, u64)>,
    n: u64,
    t: u64,
    last: Instant,
    cancel: Arc<AtomicBool>,
    duplicates: bool,
    sizes: HashMap<u64, Vec<PathBuf>>,
}
impl Analysis {
    fn progress(&mut self, force: bool) -> Result<()> {
        if force || self.last.elapsed().as_millis() >= 120 {
            eprintln!("{}", json!({"n":self.n,"t":self.t}));
            self.last = Instant::now()
        }
        ensure!(!self.cancel.load(Ordering::Relaxed), "cancelled");
        Ok(())
    }
    fn visit(&mut self, p: &Path) -> Result<()> {
        self.progress(false)?;
        let Ok(m) = p.symlink_metadata() else {
            return Ok(());
        };
        if m.dev() != self.dev
            || m.is_symlink()
            || self.duplicates && name(p).starts_with('.')
            || !self.seen.insert((m.dev(), m.ino()))
        {
            return Ok(());
        }
        if m.is_dir() {
            for f in children(p) {
                self.visit(&f)?
            }
        } else if m.is_file() {
            self.n += 1;
            self.t += m.len();
            if self.duplicates && m.len() != 0 {
                self.sizes.entry(m.len()).or_default().push(p.into())
            }
        }
        Ok(())
    }
    fn fingerprint(&mut self, p: &Path, complete: bool) -> Result<md5::Digest> {
        let mut f = File::open(p)?;
        let mut b = vec![0u8; if complete { 131072 } else { 4096 }];
        let mut h = md5::Context::new();
        loop {
            self.progress(false)?;
            let n = f.read(&mut b)?;
            h.consume(&b[..n]);
            if n == 0 || !complete {
                break;
            }
        }
        Ok(h.finalize())
    }
    fn equal(&mut self, a: &Path, b: &Path) -> Result<bool> {
        let mut a = File::open(a)?;
        let mut b = File::open(b)?;
        let mut x = vec![0; 131072];
        let mut y = vec![0; 131072];
        loop {
            self.progress(false)?;
            let n = a.read(&mut x)?;
            if n == 0 {
                return Ok(b.read(&mut y)? == 0);
            }
            b.read_exact(&mut y[..n])?;
            if x[..n] != y[..n] {
                return Ok(false);
            }
        }
    }
    fn groups(&mut self) -> Result<V> {
        let mut groups = vec![];
        for (size, paths) in std::mem::take(&mut self.sizes) {
            if paths.len() < 2 {
                continue;
            }
            let mut lists = vec![paths];
            for complete in [false, true] {
                let mut sig = vec![];
                for list in lists {
                    let mut map: HashMap<_, Vec<_>> = HashMap::new();
                    for p in list {
                        self.progress(false)?;
                        if let Ok(h) = self.fingerprint(&p, complete) {
                            map.entry(h).or_default().push(p)
                        }
                    }
                    sig.extend(map.into_values().filter(|v| v.len() > 1))
                }
                lists = sig
            }
            // A matching hash only selects candidates. Before offering
            // to delete files, their bytes are also compared.
            for mut list in lists {
                let first = list[0].clone();
                list.retain(|p| p == &first || self.equal(&first, p).unwrap_or(false));
                self.progress(false)?;
                if list.len() < 2 {
                    continue;
                }
                list.sort();
                let waste = (list.len() - 1) as u64 * size;
                groups.push((
                    waste,
                    json!({"size":size,"paths":list.iter().map(|p|path(p)).collect::<Vec<_>>()}),
                ))
            }
        }
        groups.sort_by_key(|(w, _)| std::cmp::Reverse(*w));
        groups.truncate(200);
        Ok(ok(
            json!({"waste":groups.iter().map(|x|x.0).sum::<u64>(),"groups":groups.into_iter().map(|x|x.1).collect::<Vec<_>>()}),
        ))
    }
    fn traverse(&mut self, p: &Path) -> Result<V> {
        self.progress(true)?;
        let mut items = vec![];
        for f in fs::read_dir(p)?.flatten() {
            let f = f.path();
            let (n, t) = (self.n, self.t);
            self.visit(&f)?;
            if !self.duplicates
                && let Ok(m) = f.symlink_metadata()
                && m.dev() == self.dev
                && !m.is_symlink()
            {
                items.push(
                    json!({"path":path(&f),"dir":m.is_dir(),"size":self.t-t,"count":self.n-n}),
                )
            }
        }
        let v = if self.duplicates {
            self.groups()?
        } else {
            items.sort_by_key(|x| std::cmp::Reverse(x["size"].as_u64()));
            ok(json!({"items":items,"size":self.t,"free":space(p).map_or(0,|x|x.0)}))
        };
        self.progress(true)?;
        Ok(v)
    }
}
pub fn order(p: &Path, duplicates: bool) -> Result<V> {
    let mut a = Analysis {
        dev: p.metadata()?.dev(),
        seen: HashSet::new(),
        n: 0,
        t: 0,
        last: Instant::now(),
        cancel: cancel()?,
        duplicates,
        sizes: HashMap::new(),
    };
    match a.traverse(p) {
        Err(_) if a.cancel.load(Ordering::Relaxed) => {
            Ok(resp(false, t("Scan cancelled"), json!({"cancelled":true})))
        }
        r => r,
    }
}
