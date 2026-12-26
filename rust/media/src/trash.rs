use super::*;
use anyhow::{Context, bail};
use nakar_language::t;
use rustix::fs::{
    AtFlags, CWD, Mode, OFlags, RenameFlags, StatxFlags, fchmod, openat, renameat_with, statx,
};
use std::{
    io::{self, Write},
    os::unix::fs::{DirBuilderExt, MetadataExt},
    time::SystemTime,
};

fn absolute(p: &Path) -> Result<PathBuf> {
    Ok(folder(p)
        .canonicalize()?
        .join(p.file_name().context(t("Invalid path"))?))
}
fn mount(p: &Path) -> io::Result<u64> {
    Ok(statx(CWD, p, AtFlags::empty(), StatxFlags::MNT_ID)?.stx_mnt_id)
}
fn private(dir: &Path) -> Result<()> {
    if let Err(e) = fs::DirBuilder::new().mode(0o700).create(dir)
        && e.kind() != io::ErrorKind::AlreadyExists
    {
        return Err(e.into());
    }
    let m = dir.symlink_metadata()?;
    ensure!(
        m.is_dir() && m.uid() == rustix::process::getuid().as_raw(),
        t("The Trash folder is a link or belongs to another user")
    );
    if m.mode() & 0o077 != 0 {
        // Other programs create it open to everyone: it is one's own, so it gets closed. Where that fails (a USB stick without
        // permissions) the whole disk is just as open, and refusing would only leave it without a trash.
        let flags = OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC;
        let d = openat(CWD, dir, flags, Mode::empty())?;
        let _ = fchmod(&d, Mode::RWXU);
    }
    Ok(())
}
struct Trash {
    dir: PathBuf,
    origin: PathBuf,
}
impl Trash {
    fn locations(p: &Path) -> Result<Vec<Self>> {
        let data = glib::user_data_dir();
        let mut root = folder(p);
        let id = mount(root)?;
        let house = data
            .ancestors()
            .find(|p| p.exists())
            .context(t("No data directory"))?;
        if mount(house)? == id {
            fs::create_dir_all(&data)?;
            return Ok(vec![Self {
                dir: data.join("Trash"),
                origin: p.to_owned(),
            }]);
        }
        while let Some(parent) = root.parent()
            && mount(parent)? == id
        {
            root = parent;
        }
        let origin = p.strip_prefix(root)?.to_owned();
        let uid = rustix::process::getuid().as_raw();
        let common = root.join(".Trash");
        let mut options = Vec::new();
        if common
            .symlink_metadata()
            .is_ok_and(|m| m.is_dir() && m.mode() & 0o1000 != 0)
        {
            options.push(Self {
                dir: common.join(uid.to_string()),
                origin: origin.clone(),
            });
        }
        options.push(Self {
            dir: root.join(format!(".Trash-{uid}")),
            origin,
        });
        Ok(options)
    }
    fn prepare(&self, p: &Path) -> Result<()> {
        ensure!(
            !p.starts_with(&self.dir) && !self.dir.starts_with(p),
            t("Path is inside Trash")
        );
        private(&self.dir)?;
        private(&self.dir.join("files"))?;
        private(&self.dir.join("info"))
    }
    fn open(p: &Path) -> Result<Self> {
        let mut last = None;
        for t in Self::locations(p)? {
            match t.prepare(p) {
                Ok(()) => return Ok(t),
                Err(e) => last = Some(e),
            }
        }
        Err(last.context(t("Trash not available"))?)
    }
    fn save(&self, p: &Path, keep_copy: bool) -> Result<PathBuf> {
        let info = self.dir.join("info");
        let mut entry = tempfile::NamedTempFile::new_in(&info)?;
        let date = glib::DateTime::now_local()?.format("%Y-%m-%dT%H:%M:%S")?;
        let original = glib::uri_escape_string(
            self.origin.to_str().context(t("Invalid path"))?,
            Some("/"),
            false,
        );
        // untranslated
        writeln!(entry, "[Trash Info]\nPath={original}\nDeletionDate={date}")?;
        entry.as_file().sync_all()?;
        let mut name = p.file_name().unwrap().to_string_lossy().into_owned();
        while name.len() > 220 {
            name.pop();
        }
        for i in 0u64.. {
            let n = if i == 0 {
                name.clone()
            } else {
                format!("{name}.{i}")
            };
            let destination = self.dir.join("files").join(&n);
            let log = info.join(format!("{n}.trashinfo"));
            if destination.symlink_metadata().is_ok() {
                continue;
            }
            match entry.persist_noclobber(&log) {
                Ok(_) => (),
                Err(e) if e.error.kind() == io::ErrorKind::AlreadyExists => {
                    entry = e.file;
                    continue;
                }
                Err(e) => return Err(e.into()),
            }
            let result = if keep_copy {
                backup(p, &destination)
            } else {
                relocate(p, &destination)
            };
            if let Err(e) = result {
                let _ = fs::remove_file(log);
                return Err(e.into());
            }
            return Ok(destination);
        }
        unreachable!()
    }
    fn search(
        &self,
        p: &Path,
        candidates: &mut Vec<(String, SystemTime, PathBuf, PathBuf)>,
    ) -> Result<()> {
        for e in fs::read_dir(self.dir.join("info"))?.flatten() {
            let entry = e.path();
            if entry.extension().is_none_or(|s| s != "trashinfo") || !e.file_type()?.is_file() {
                continue;
            }
            let Ok(text) = fs::read_to_string(&entry) else {
                continue;
            };
            let value = |k: &str| text.lines().find_map(|s| s.strip_prefix(k));
            let Some(path) = value("Path=") else { continue };
            // untranslated: from here
            if !text.starts_with("[Trash Info]\n") {
                // untranslated: to here
                continue;
            }
            let original = percent_encoding::percent_decode_str(path).decode_utf8_lossy();
            let original = Path::new(original.as_ref());
            if original != self.origin
                && !(self.origin.is_absolute()
                    && original.is_relative()
                    && folder(&self.dir).join(original) == p)
            {
                continue;
            }
            let Some(date) = value("DeletionDate=") else {
                continue;
            };
            let file = self.dir.join("files").join(entry.file_stem().unwrap());
            if file.symlink_metadata().is_ok() {
                candidates.push((date.to_owned(), e.metadata()?.modified()?, entry, file));
            }
        }
        Ok(())
    }
    fn restore(p: &Path) -> Result<()> {
        if p.symlink_metadata().is_ok() {
            return Err(io::Error::from(io::ErrorKind::AlreadyExists).into());
        }
        let mut candidates = vec![];
        for t in Self::locations(p)? {
            if t.dir.is_dir() && t.prepare(p).is_ok() {
                t.search(p, &mut candidates)?;
            }
        }
        let (_, _, entry, file) = candidates.into_iter().max().context(t("Not in Trash"))?;
        relocate(&file, p)?;
        fs::remove_file(entry)?;
        Ok(())
    }
}
fn relocate(de: &Path, a: &Path) -> io::Result<()> {
    Ok(renameat_with(CWD, de, CWD, a, RenameFlags::NOREPLACE)?)
}
fn backup(p: &Path, destination: &Path) -> io::Result<()> {
    match fs::hard_link(p, destination) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => Err(e),
        Err(_) => {
            let t = tempfile::NamedTempFile::new_in(folder(destination))?;
            fs::copy(p, t.path())?;
            t.as_file().set_modified(p.metadata()?.modified()?)?;
            t.persist_noclobber(destination)?;
            Ok(())
        }
    }
}

// The original name still points to the previous version until the final rename.
pub fn substitute(p: &Path, fresh: &Path, date: Option<SystemTime>) -> Result<i32> {
    let p = absolute(p)?;
    let m = p.symlink_metadata()?;
    ensure!(m.is_file(), "{}", t("Expected a regular file"));
    let f = fs::File::open(fresh)?;
    ensure!(f.metadata()?.len() > 0, "{}", t("Incomplete file"));
    if let Some(t) = date {
        f.set_modified(t)?;
    }
    f.set_permissions(m.permissions())?;
    f.sync_all()?;
    let mut code = 0;
    if let Err(e) = Trash::open(&p).and_then(|t| t.save(&p, true)) {
        if date.is_none() {
            return Err(e);
        }
        let previous = p.with_file_name(format!(
            "{}_anterior.{}",
            p.file_stem().unwrap().to_string_lossy(),
            extension(&p)
        ));
        backup(&p, &previous)?;
        code = 5;
    }
    fs::rename(fresh, p)?;
    Ok(code)
}
pub fn throw(p: &Path) -> Result<PathBuf> {
    let p = absolute(p)?;
    Trash::open(&p)?.save(&p, false)
}

fn execute(op: &str, p: &Path) -> Result<()> {
    let p = absolute(p)?;
    match op {
        "put" => println!("{}", path(&Trash::open(&p)?.save(&p, false)?)),
        "undo" => Trash::restore(&p)?,
        _ => bail!("{}", t("Invalid command")),
    }
    Ok(())
}
pub fn order(args: &[String]) -> i32 {
    let Some((op, files)) = args.split_first() else {
        return 2;
    };
    if files.is_empty() || !(op == "put" || op == "undo" && files.len() == 1) {
        return 2;
    }
    let mut code = 0;
    for p in files {
        if let Err(e) = execute(op, Path::new(p)) {
            eprintln!("Trash: {e}");
            code = if e
                .downcast_ref::<io::Error>()
                .is_some_and(|e| e.kind() == io::ErrorKind::AlreadyExists)
            {
                4
            } else {
                1
            };
        }
    }
    code
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::{PermissionsExt, symlink};

    #[test]
    fn an_open_trash_gets_closed_and_works() {
        let w = tempfile::tempdir().unwrap();
        let t = Trash {
            dir: w.path().join("Trash"),
            origin: w.path().join("it"),
        };
        for d in ["", "files", "info"] {
            let d = t.dir.join(d);
            fs::create_dir(&d).unwrap();
            fs::set_permissions(&d, fs::Permissions::from_mode(0o755)).unwrap();
        }
        fs::write(&t.origin, "x").unwrap();
        t.prepare(&t.origin).unwrap();
        let there = t.save(&t.origin, false).unwrap();
        assert!(there.is_file() && !t.origin.exists());
        for d in ["", "files", "info"] {
            assert_eq!(t.dir.join(d).metadata().unwrap().mode() & 0o777, 0o700);
        }
    }
    #[test]
    fn a_link_is_not_the_trash() {
        let w = tempfile::tempdir().unwrap();
        let (real, link) = (w.path().join("real"), w.path().join("Trash"));
        fs::create_dir(&real).unwrap();
        fs::set_permissions(&real, fs::Permissions::from_mode(0o755)).unwrap();
        symlink(&real, &link).unwrap();
        assert!(private(&link).is_err());
        assert_eq!(real.metadata().unwrap().mode() & 0o777, 0o755);
    }
}
