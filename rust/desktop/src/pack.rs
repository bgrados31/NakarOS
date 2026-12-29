//! The file a theme, a wallpaper or a lock screen travels in: `.nakartheme` or `.zip`, the same content in two wrappings.
//!
//! What a theme takes from a built-in one is written down by name instead of being copied, so a theme that only changes colors and
//! wallpaper weighs little, carries no code and gets the improvements of whoever receives it.
use super::{
    creator::{FIXED, id_fresh, id_valid, valid_name},
    themes::{data_dir, write_atomic},
};
use anyhow::{Context, Result, ensure};
use nakar_language::t;
use serde_json::{Value as V, json};
use std::{
    collections::BTreeSet,
    ffi::OsString,
    fs,
    io::Read,
    os::unix::fs::symlink,
    path::{Path, PathBuf},
    process::Command,
};

/// Maximum size of an imported theme once unpacked
const LIMIT: u64 = 600 << 20;
/// Files that only get shown. Anything else can run, so it counts as code.
const SHOWN: &[&str] = &[
    "json", "jpg", "jpeg", "png", "webp", "mp4", "webm", "ttf", "otf", "txt", "md",
];

/// What can be shared. Each one is a folder with its manifest, among the others of its kind.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Kind {
    Theme,
    Wallpaper,
    Lock,
}
impl Kind {
    pub const ALL: [Self; 3] = [Self::Theme, Self::Wallpaper, Self::Lock];
    pub fn name(self) -> &'static str {
        match self {
            Self::Theme => "theme",
            Self::Wallpaper => "wallpaper",
            Self::Lock => "lock",
        }
    }
    pub fn of(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.name() == s)
    }
    pub fn manifest(self) -> &'static str {
        match self {
            Self::Theme => "theme.json",
            Self::Wallpaper => "wallpaper.json",
            Self::Lock => "lock.json",
        }
    }
    pub fn dir(self) -> PathBuf {
        data_dir().join("nakar").join(match self {
            Self::Theme => "themes",
            Self::Wallpaper => "wallpapers",
            Self::Lock => "locks",
        })
    }
    pub fn read(self, d: &Path) -> Result<V> {
        let wrong = || t("Couldn't read what is inside");
        let v: V = serde_json::from_slice(&fs::read(d.join(self.manifest()))?).context(wrong())?;
        ensure!(v.is_object(), wrong());
        Ok(v)
    }
    pub fn save(self, d: &Path, v: &V) -> Result<()> {
        write_atomic(
            &d.join(self.manifest()),
            (serde_json::to_string_pretty(v)? + "\n").as_bytes(),
        )
    }
    /// Wallpapers and lock screens only have data and images: what doesn't fit isn't opened.
    fn sound(self, d: &Path, v: &V) -> Result<()> {
        let image = |k: &str| {
            v[k].as_str().is_some_and(|f| {
                part_valid(f)
                    && d.join(f).is_file()
                    && [".jpg", ".png", ".webp"].iter().any(|e| f.ends_with(e))
            })
        };
        let ok = match self {
            Self::Theme => true,
            Self::Wallpaper => image("day") && (v["night"].is_null() || image("night")),
            Self::Lock => {
                super::gallery::style(v)
                    && ["day", "night"].iter().all(|k| v[*k].is_null() || image(k))
            }
        };
        ensure!(
            ok,
            t("That file has something that doesn’t fit, so it wasn’t opened")
        );
        Ok(())
    }
}

fn names(d: &Path) -> Result<BTreeSet<OsString>> {
    Ok(fs::read_dir(d)?.flatten().map(|e| e.file_name()).collect())
}
/// Same content, whether through a symlink or as a copy.
fn same(a: &Path, b: &Path) -> bool {
    let (Ok(a), Ok(b)) = (fs::canonicalize(a), fs::canonicalize(b)) else {
        return false;
    };
    if a == b {
        return true;
    }
    if a.is_dir() && b.is_dir() {
        return match (names(&a), names(&b)) {
            (Ok(x), Ok(y)) => x == y && x.iter().all(|n| same(&a.join(n), &b.join(n))),
            _ => false,
        };
    }
    let size = |p: &Path| fs::metadata(p).map(|m| m.len()).ok();
    a.is_file()
        && b.is_file()
        && size(&a) == size(&b)
        && matches!((fs::read(&a), fs::read(&b)), (Ok(x), Ok(y)) if x == y)
}

fn factory() -> Result<PathBuf> {
    Ok(super::data()?.join("themes"))
}
/// Which built-in theme it takes the most from, and what.
pub(super) fn borrowed(d: &Path) -> Option<(String, Vec<String>)> {
    let mine = names(d).ok()?;
    fs::read_dir(factory().ok()?)
        .ok()?
        .flatten()
        .filter(|e| e.path().join("theme.json").is_file())
        .map(|e| {
            let list = mine
                .iter()
                .filter(|n| *n != "theme.json" && same(&d.join(n), &e.path().join(n)))
                .filter_map(|n| n.to_str().map(String::from))
                .filter(|n| part_valid(n))
                .collect::<Vec<_>>();
            (e.file_name().to_string_lossy().into_owned(), list)
        })
        .filter(|(_, l)| !l.is_empty())
        .max_by_key(|(_, l)| l.len())
}
pub(super) fn part_valid(n: &str) -> bool {
    !n.starts_with(['.', '-'])
        && n.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
}

/// The version of this NakarOS, or nothing where it is not installed.
fn own_version() -> String {
    let dir = std::env::var_os("NAKAR_VERSIONS_DIR")
        .filter(|d| !d.is_empty())
        .map_or_else(|| PathBuf::from("/etc/nakar"), PathBuf::from);
    fs::read_to_string(dir.join("version")).unwrap_or_default()
}
/// Whether `own` is `needed` or later. Without one of the two there is nothing to compare.
fn reaches(own: &str, needed: &str) -> bool {
    let number = |v: &str| {
        v.trim()
            .split('.')
            .map(|n| n.parse::<u32>().ok())
            .collect::<Option<Vec<_>>>()
    };
    match (number(own), number(needed)) {
        (Some(o), Some(n)) => o >= n,
        _ => true,
    }
}

/// Leaves in a folder what travels of the theme in `d`, as links, for as long as `with` lasts.
pub(super) fn staged(
    kind: Kind,
    d: &Path,
    id: &str,
    with: impl FnOnce(&Path) -> Result<()>,
) -> Result<()> {
    fs::create_dir_all(kind.dir())?;
    let work = tempfile::Builder::new()
        .prefix(".pack-")
        .tempdir_in(kind.dir())?;
    let root = work.path().join(id);
    fs::create_dir(&root)?;
    let mut v = kind.read(d)?;
    if let Some(o) = v.as_object_mut() {
        o.remove("gallery");
    }
    let mut left = BTreeSet::new();
    if kind == Kind::Theme
        && let Some((from, list)) = borrowed(d)
    {
        left = list.iter().cloned().collect();
        // Versions that don't know about parts say so instead of opening it halfway
        v["api"] = json!(2);
        v["parts"] = json!({"from": from, "list": list});
    }
    if kind == Kind::Theme && v["pack"]["needs"].is_string() {
        // The versions before this one refuse it by its number, with a message, instead of drawing it halfway
        v["api"] = json!(3);
    }
    // Its workshop: what made the theme and whoever wears it has no use for
    left.extend(
        v["pack"]["without"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|n| n.as_str().map(String::from)),
    );
    kind.save(&root, &v)?;
    for n in names(d)? {
        let s = n.to_string_lossy();
        if n != kind.manifest() && !s.starts_with('.') && s != "__pycache__" && !left.contains(&*s)
        {
            symlink(fs::canonicalize(d.join(&n))?, root.join(&n))?;
        }
    }
    with(&root)
}
/// Saves the theme in `d` as `to`. The ending chooses the wrapping.
pub(super) fn pack(kind: Kind, d: &Path, id: &str, to: &Path) -> Result<()> {
    ensure!(to.is_absolute(), t("Choose where to save it"));
    staged(kind, d, id, |root| wrap(root, id, to))
}
fn wrap(root: &Path, id: &str, to: &Path) -> Result<()> {
    let zip = to
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("zip"));
    let ok = Command::new("bsdtar")
        // With real files, not symlinks: it must open on another computer
        .args(["-c", "-L"])
        .args(if zip {
            &["--format", "zip"][..]
        } else {
            &["--zstd"][..]
        })
        .arg("-f")
        .arg(to)
        .arg("-C")
        .arg(root.parent().context("folder")?)
        .arg(id)
        .status()?
        .success();
    ensure!(ok, t("Couldn’t save the file"));
    Ok(())
}

/// A theme taken out of its file, still set apart from the others.
pub(super) struct Unpacked {
    pub kind: Kind,
    root: PathBuf,
    data: V,
    /// It carries something that can run, not only colors, images and fonts
    pub code: bool,
    work: tempfile::TempDir,
}

fn code(d: &Path, v: &V) -> Result<bool> {
    fn runs(d: &Path) -> Result<bool> {
        for e in fs::read_dir(d)?.flatten() {
            let p = e.path();
            if e.file_type()?.is_dir() {
                if runs(&p)? {
                    return Ok(true);
                }
            } else if !p
                .extension()
                .and_then(|x| x.to_str())
                .is_some_and(|x| SHOWN.contains(&x.to_lowercase().as_str()))
            {
                return Ok(true);
            }
        }
        Ok(false)
    }
    // The menu entries a theme adds to Files are commands
    let orders = |v: &V| {
        v["apps"]["fileActions"]
            .as_array()
            .is_some_and(|l| !l.is_empty())
    };
    Ok(orders(v) || orders(&v["dark"]) || runs(d)?)
}

/// Opens the file and checks that it writes nothing outside its folder and brings no symlinks.
pub(super) fn unpack(f: &Path) -> Result<Unpacked> {
    let list = Command::new("bsdtar").arg("-tvf").arg(f).output()?;
    ensure!(
        list.status.success(),
        t("That file isn’t a theme, a wallpaper or a lock screen")
    );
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
    let base = data_dir().join("nakar");
    fs::create_dir_all(&base)?;
    let work = tempfile::Builder::new()
        .prefix(".imports-")
        .tempdir_in(base)?;
    let ok = Command::new("bsdtar")
        .args([
            "-x",
            // With today's date: what is kept from the version before has to know that this one is another
            "-m",
            "--no-same-owner",
            "--no-same-permissions",
            "--no-acls",
            "--no-xattrs",
            "-f",
        ])
        .arg(f)
        .arg("-C")
        .arg(work.path())
        .stderr(std::process::Stdio::null())
        .status()?
        .success();
    ensure!(
        ok,
        t("That file has something that doesn’t fit, so it wasn’t opened")
    );
    // Its folder, or everything loose
    let (root, kind) = std::iter::once(work.path().to_path_buf())
        .chain(
            fs::read_dir(work.path())?
                .flatten()
                .map(|e| e.path())
                .filter(|p| p.is_dir()),
        )
        .find_map(|p| {
            let k = Kind::ALL
                .into_iter()
                .find(|k| p.join(k.manifest()).is_file())?;
            Some((p, k))
        })
        .context(t("That file isn’t a theme, a wallpaper or a lock screen"))?;
    let data = kind.read(&root)?;
    ensure!(
        data["api"] == 1 || (kind == Kind::Theme && (data["api"] == 2 || data["api"] == 3)),
        t("That theme is for another version of NakarOS and can’t be used here")
    );
    ensure!(
        reaches(&own_version(), data["pack"]["needs"].as_str().unwrap_or("")),
        t("That theme needs a newer version of NakarOS")
    );
    valid_name(data["name"].as_str().unwrap_or(""))?;
    let code = code(&root, &data)?;
    ensure!(
        kind == Kind::Theme || !code,
        t("That file has something that doesn’t fit, so it wasn’t opened")
    );
    kind.sound(&root, &data)?;
    Ok(Unpacked {
        kind,
        root,
        data,
        code,
        work,
    })
}

impl Unpacked {
    pub(super) fn about(&self) -> V {
        json!({"ok": true, "kind": self.kind.name(), "name": self.data["name"], "author": self.data["author"], "about": self.data["about"], "code": self.code})
    }

    /// Puts back what it takes from a built-in theme.
    fn completes(&mut self) -> Result<()> {
        let parts = self.data["parts"].take();
        if let Some(o) = self.data.as_object_mut() {
            o.remove("parts");
            o.remove("gallery");
        }
        self.data["api"] = json!(1);
        let from = parts["from"].as_str().unwrap_or("");
        for n in parts["list"].as_array().into_iter().flatten() {
            let n = n.as_str().filter(|n| part_valid(n) && id_valid(from));
            let n = n.context(t("That file isn’t a theme, a wallpaper or a lock screen"))?;
            let place = self.root.join(n);
            let source = factory()?.join(from).join(n);
            ensure!(
                source.exists(),
                t("That theme needs a newer version of NakarOS")
            );
            ensure!(
                !place.exists(),
                t("That file isn’t a theme, a wallpaper or a lock screen")
            );
            let fixed = Path::new(FIXED).join(from).join(n);
            if fixed.exists() {
                symlink(fixed, place)?;
            } else {
                super::creator::copy(&source, &place)?;
            }
        }
        self.kind.save(&self.root, &self.data)
    }

    /// Leaves it among the user's own. `gallery` notes where it came from, and takes the place of the previous version.
    pub(super) fn keep(mut self, gallery: Option<(&V, Option<&str>)>) -> Result<String> {
        self.completes()?;
        let mut id = id_fresh(self.kind, self.data["name"].as_str().unwrap_or(""));
        if let Some((mark, before)) = gallery {
            self.data["gallery"] = mark.clone();
            self.kind.save(&self.root, &self.data)?;
            if let Some(b) = before {
                // To the trash, in case the person had changed something
                let old = self.kind.dir().join(b);
                if nakar_files::throw(&old).is_err() {
                    // Without a trash it waits here, out of the lists, until the next version: no update gets stuck for it
                    let aside = self.kind.dir().join(".before");
                    fs::create_dir_all(&aside)?;
                    let aside = aside.join(b);
                    match fs::remove_dir_all(&aside) {
                        Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e.into()),
                        _ => fs::rename(&old, &aside)?,
                    }
                }
                id = b.to_string();
            }
        }
        self.place(&id)?;
        Ok(id)
    }
    /// The same, with the name it already had.
    pub(super) fn keep_as(mut self, id: &str) -> Result<String> {
        ensure!(
            id_valid(id) && !self.kind.dir().join(id).exists(),
            t("It’s already on this computer")
        );
        self.completes()?;
        self.place(id)?;
        Ok(id.to_string())
    }
    fn place(&self, id: &str) -> Result<()> {
        let place = self.kind.dir().join(id);
        fs::create_dir_all(self.kind.dir())?;
        if self.root == self.work.path() {
            fs::create_dir(&place)?;
            for e in fs::read_dir(&self.root)?.flatten() {
                fs::rename(e.path(), place.join(e.file_name()))?;
            }
        } else {
            fs::rename(&self.root, &place)?;
        }
        Ok(())
    }
}

/// The fingerprint of a file, to compare it with the published one.
pub(super) fn sum(f: &Path) -> Result<String> {
    let mut c = glib::Checksum::new(glib::ChecksumType::Sha256).context("sha256")?;
    let mut f = fs::File::open(f)?;
    let mut b = vec![0; 1 << 16];
    loop {
        let n = f.read(&mut b)?;
        if n == 0 {
            break;
        }
        c.update(&b[..n]);
    }
    c.string().context("sha256")
}

/// Where downloads go, or the home folder if there is none.
pub(super) fn downloads() -> PathBuf {
    glib::user_special_dir(glib::UserDirectory::Downloads)
        .filter(|d| d.is_dir())
        .unwrap_or_else(|| {
            data_dir()
                .ancestors()
                .nth(2)
                .map_or_else(glib::home_dir, Path::to_path_buf)
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_is_shown_is_not_code() {
        let d = tempfile::tempdir().unwrap();
        fs::create_dir(d.path().join("own")).unwrap();
        fs::write(d.path().join("theme.json"), "{}").unwrap();
        fs::write(d.path().join("own/background-1.JPG"), "x").unwrap();
        assert!(!code(d.path(), &json!({})).unwrap());
        assert!(!code(d.path(), &json!({"apps": {"fileActions": []}})).unwrap());
        assert!(
            code(
                d.path(),
                &json!({"apps": {"fileActions": [{"run": ["sh"]}]}})
            )
            .unwrap()
        );
        for hidden in ["own/Bar.qml", "own/run", "own/a.svg"] {
            fs::write(d.path().join(hidden), "x").unwrap();
            assert!(code(d.path(), &json!({})).unwrap(), "{hidden}");
            fs::remove_file(d.path().join(hidden)).unwrap();
        }
    }

    #[test]
    fn a_theme_says_from_which_version() {
        assert!(reaches("0.1.3\n", "0.1.3") && reaches("0.2.0", "0.1.10"));
        assert!(!reaches("0.1.9", "0.1.10") && !reaches("0.1.2", "0.1.3"));
        assert!(reaches("", "0.1.3") && reaches("0.1.3", ""));
    }

    #[test]
    fn a_part_never_leaves_its_folder() {
        for ok in ["Islands.qml", "fonts", "crystal.frag.qsb"] {
            assert!(part_valid(ok), "{ok}");
        }
        for bad in ["..", "../x", "a/b", ".git", "-rf", "a b"] {
            assert!(!part_valid(bad), "{bad}");
        }
    }

    #[test]
    fn the_fingerprint_is_the_usual_one() {
        let d = tempfile::tempdir().unwrap();
        fs::write(d.path().join("a"), "abc").unwrap();
        assert_eq!(
            sum(&d.path().join("a")).unwrap(),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }
}
