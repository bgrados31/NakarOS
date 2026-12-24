//! NakarOS versions (`releases/`, `scripts/release.sh`): each one is published with its sources, what changes, the exact
//! system underneath it was tried on, and its programs already made, so no computer has to compile them.
// untranslated: from here
use super::*;
use std::thread::sleep;

/// Always the newest one.
const ADDRESS: &str = "https://github.com/bgrados31/NakarOS/releases/latest/download";
/// How much of the bar the download of the pieces takes.
const PIECES: f64 = 0.35;

pub fn address() -> String {
    std::env::var("NAKAR_RELEASES").unwrap_or_else(|_| ADDRESS.into())
}

/// "0.2.0", to compare. Anything else is not a version.
pub fn numbers(v: &str) -> Option<[u64; 3]> {
    let mut n = v.split('.').map(|p| {
        p.bytes()
            .all(|b| b.is_ascii_digit())
            .then(|| p.parse().ok())
            .flatten()
    });
    let all = [n.next()??, n.next()??, n.next()??];
    n.next().is_none().then_some(all)
}

pub fn newer(this: &str, than: &str) -> bool {
    match (numbers(this), numbers(than)) {
        (Some(a), Some(b)) => a > b,
        // Installed before there were versions
        (Some(_), None) => true,
        _ => false,
    }
}

/// Whether anything between one version and the newest has to be known before saying yes.
fn important(news: &V, from: &str) -> bool {
    news["history"].as_array().is_some_and(|h| {
        h.iter()
            .any(|r| r["important"] == true && newer(r["version"].as_str().unwrap_or(""), from))
    })
}

/// What the newest one brings, in a sentence, by language.
fn summary(news: &V) -> V {
    let text = news["history"][0]["text"].as_object();
    text.into_iter()
        .flatten()
        .map(|(l, t)| (l.clone(), t["summary"].clone()))
        .collect::<serde_json::Map<_, _>>()
        .into()
}

/// A file of the version: its name cannot lead anywhere else.
fn part<'a>(news: &'a V, which: &str) -> Result<(&'a str, &'a str, u64)> {
    let v = &news[which];
    let (file, sum) = (
        v["file"].as_str().unwrap_or(""),
        v["sha256"].as_str().unwrap_or(""),
    );
    let clean = |c: char| c.is_ascii_alphanumeric() || "._-".contains(c);
    ensure!(
        !file.is_empty() && !file.starts_with('.') && file.chars().all(clean) && sum.len() == 64,
        "The published version is not complete: {which}"
    );
    Ok((file, sum, v["size"].as_u64().unwrap_or(0)))
}

impl Place {
    /// Checks without downloading anything else. If it cannot, what was known stays.
    pub fn look(&self) -> Result<()> {
        // Something is being prepared, or waits for the restart: nothing to add
        let Some(_lock) = self.lock(false)? else {
            return Ok(());
        };
        let known = self.known();
        if known["state"] == "ready" {
            return Ok(());
        }
        self.points(json!({"state": "checking"}));
        let de = label(&self.current()?);
        match self.news() {
            Ok(news) => self.finishes(self.offer(&news, &de)),
            Err(e) => {
                eprintln!("nakar update: {e:#}");
                let mut same = if known.is_object() && known["state"] == "available" {
                    known
                } else {
                    json!({"state": "idle", "to": de, "version": self.number()})
                };
                same["offline"] = json!(true);
                self.finishes(same);
            }
        }
        Ok(())
    }

    fn known(&self) -> V {
        fs::read(&self.now)
            .ok()
            .and_then(|t| serde_json::from_slice(&t).ok())
            .unwrap_or(V::Null)
    }

    fn offer(&self, news: &V, de: &str) -> V {
        let to = news["version"].as_str().unwrap_or("");
        if newer(to, de) {
            json!({"state": "available", "from": de, "to": to, "important": important(news, de), "summary": summary(news)})
        } else {
            json!({"state": "idle", "to": de, "version": self.number()})
        }
    }

    /// What the newest version says about itself, kept for Settings to show it.
    fn news(&self) -> Result<V> {
        fs::create_dir_all(&self.store)?;
        let at = self.store.join("release.json");
        let fresh = self.store.join("release.fresh");
        self.brings("release.json", &fresh, |_| {})?;
        let text = fs::read(&fresh)?;
        ensure!(text.len() < 1 << 20, "Too long to be a version");
        let news: V = serde_json::from_slice(&text).context("release.json")?;
        ensure!(
            numbers(news["version"].as_str().unwrap_or("")).is_some(),
            "The published version has no number"
        );
        fs::rename(&fresh, &at)?;
        Ok(news)
    }

    fn brings(&self, file: &str, to: &Path, mut each: impl FnMut(u64)) -> Result<()> {
        let mut child = self
            .order("curl")
            .args(["-fsSL", "--retry", "3", "--connect-timeout", "15"])
            .args(["--proto", "=https,file", "--proto-redir", "=https"])
            .args(["--speed-limit", "200", "--speed-time", "60", "-o"])
            .arg(to)
            .arg(format!("{}/{file}", self.address))
            .stdin(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .context("curl")?;
        while child.try_wait()?.is_none() {
            each(fs::metadata(to).map_or(0, |m| m.len()));
            sleep(Duration::from_millis(400));
        }
        let out = child.wait_with_output()?;
        ensure!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr).trim()
        );
        Ok(())
    }

    /// Downloads one of its files and checks that it is the one that was published.
    fn file(&self, news: &V, which: &str, each: impl FnMut(u64)) -> Result<PathBuf> {
        let (file, sum, _) = part(news, which)?;
        let to = self.store.join("next").join(which);
        self.brings(file, &to, each)?;
        let said = self
            .order("sha256sum")
            .arg(&to)
            .output()
            .context("sha256sum")?;
        let said = String::from_utf8_lossy(&said.stdout).into_owned();
        ensure!(
            said.split_whitespace().next() == Some(sum),
            "{file} did not arrive whole"
        );
        Ok(to)
    }

    fn unpacks(&self, file: &Path, to: &Path) -> Result<()> {
        let _ = fs::remove_dir_all(to);
        fs::create_dir_all(to)?;
        runs(
            self.order("tar")
                .args(["--no-same-owner", "--no-same-permissions", "-xf"])
                .arg(file)
                .arg("-C")
                .arg(to),
        )
    }

    /// The newest version, ready for the next restart.
    pub fn search(&self) -> Result<()> {
        let _lock = self.lock(true)?;
        self.points(json!({"state": "checking"}));
        let before = self.current()?;
        let de = label(&before);
        // What Settings and Nako have been showing: what the person said yes to
        let shown = fs::read(self.store.join("release.json"))
            .ok()
            .and_then(|t| serde_json::from_slice::<V>(&t).ok())
            .map(|v| v["version"].clone());
        let news = self
            .news()
            .context("The new version could not be looked up")?;
        let to = news["version"].as_str().unwrap_or("").to_owned();
        let unseen = important(&news, &de) && shown != Some(json!(to));
        if !newer(&to, &de) || unseen {
            self.finishes(self.offer(&news, &de));
            return Ok(());
        }
        let next = self.store.join("next");
        let _ = fs::remove_dir_all(&next);
        fs::create_dir_all(&next)?;
        let r = self.brought(&news, &before, &de, &to);
        let _ = fs::remove_dir_all(&next);
        r
    }

    fn brought(&self, news: &V, before: &Path, de: &str, to: &str) -> Result<()> {
        let sources = self.file(news, "sources", |_| {})?;
        let fresh = self.sources.with_extension("fresh");
        self.unpacks(&sources, &fresh)?;
        ensure!(
            fresh.join("nix/nakaros.nix").is_file()
                && fs::read_to_string(fresh.join("VERSION")).is_ok_and(|v| v.trim() == to),
            "The sources of the new version are not complete"
        );
        // Its programs, already made. Without them it would still work, compiling them here
        let (_, _, size) = part(news, "pieces")?;
        let pack = self.file(news, "pieces", |done| {
            let share = PIECES * done as f64 / size.max(1) as f64;
            self.points(json!({"state": "downloading", "from": de, "to": to, "percent": (share.min(PIECES) * 100.0) as u64}));
        })?;
        let pieces = self.store.join("next/made");
        self.unpacks(&pack, &pieces)?;
        fs::remove_file(&pack)?;

        let old = self.sources.with_extension("before");
        let base = self.base_moves(&news["nixpkgs"])?;
        let _ = fs::remove_dir_all(&old);
        fs::rename(&self.sources, &old)?;
        let r = fs::rename(&fresh, &self.sources)
            .map_err(Into::into)
            .and_then(|()| self.build(de, Some((to, &pieces))))
            .and_then(|n| self.put(&n, before, de));
        if r.is_err() {
            // Everything goes back to matching the system that is running
            let _ = fs::remove_dir_all(&fresh);
            let _ = fs::rename(&self.sources, &fresh);
            fs::rename(&old, &self.sources)?;
            let _ = fs::remove_dir_all(&fresh);
            if let Some(address) = base {
                let _ = runs(self.order("nix-channel").arg("--rollback"));
                if !address.is_empty() {
                    let _ = runs(self.order("nix-channel").args(["--add", &address, "nixos"]));
                }
            }
        }
        r
    }

    /// The system underneath becomes the one this version was tried on. Returns where the previous one came from, if it changed.
    fn base_moves(&self, base: &V) -> Result<Option<String>> {
        let (revision, address) = (
            base["revision"].as_str().unwrap_or(""),
            base["url"].as_str().unwrap_or(""),
        );
        ensure!(
            revision.len() == 40 && address.starts_with("https://"),
            "The published version does not say what it stands on"
        );
        let marker = self.store.join("base");
        let here = || {
            fs::canonicalize(&self.channels)
                .map(|p| p.display().to_string())
                .unwrap_or_default()
        };
        // The archives do not always say what they are: it is written down along with where it was left
        let noted = fs::read_to_string(&marker)
            .ok()
            .and_then(|t| {
                t.trim()
                    .split_once(' ')
                    .map(|(r, at)| (r.to_owned(), at.to_owned()))
            })
            .filter(|(_, at)| *at == here())
            .map(|(r, _)| r);
        let now = noted.or_else(|| fs::read_to_string(self.channels.join(".git-revision")).ok());
        if now.is_some_and(|n| n.trim() == revision) {
            return Ok(None);
        }
        let list = self
            .order("nix-channel")
            .arg("--list")
            .output()
            .context("nix-channel")?;
        let before = String::from_utf8_lossy(&list.stdout)
            .lines()
            .find_map(|l| l.strip_prefix("nixos ").map(|a| a.trim().to_owned()))
            .unwrap_or_default();
        runs(self.order("nix-channel").args(["--add", address, "nixos"]))?;
        if let Err(e) = runs(self.order("nix-channel").args(["--update", "nixos"])) {
            if !before.is_empty() {
                let _ = runs(self.order("nix-channel").args(["--add", &before, "nixos"]));
            }
            return Err(e);
        }
        write(&marker, &format!("{revision} {}\n", here()))?;
        Ok(Some(before))
    }
}

/// How the bar moves while Nix works: after the pieces, if there were any.
pub fn along(percent: Option<u64>, pieces: bool) -> Option<u64> {
    if !pieces {
        return percent;
    }
    let from = PIECES * 100.0;
    Some((from + (100.0 - from) * percent.unwrap_or(0) as f64 / 100.0) as u64)
}
// untranslated: to here
