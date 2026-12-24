//! What Nako does for the user: `nakar errand | downloads | memories | bottle`. Each replies with one JSON line,
//! `{"ok": true, …}` or `{"ok": false, "error": "…"}`. None modifies or deletes an existing file: output is written separately and
//! can be undone.
mod bottle;
mod downloads;
mod errand;
mod memories;

use anyhow::{Context, Result};
use nakar_language::t;
use serde_json::{Value as V, json};
use std::{
    env, fs,
    io::Write,
    os::unix::fs::{DirBuilderExt, PermissionsExt},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

pub use bottle::main as bottle;
pub use downloads::main as downloads;
pub use errand::main as errand;
pub use memories::main as memories;

fn answers(done: Result<V>) -> i32 {
    match done {
        Ok(mut v) => {
            v["ok"] = json!(true);
            println!("{v}");
            0
        }
        Err(e) => {
            println!("{}", json!({"ok": false, "error": format!("{e}")}));
            1
        }
    }
}

fn house() -> Result<PathBuf> {
    env::home_dir().context(t("Home folder not found"))
}

/// A user folder inside `nakar/`: `XDG_DATA_HOME`, `.local/share`.
fn folder(variable: &str, yes_or_no: &str) -> Result<PathBuf> {
    Ok(env::var_os(variable)
        .filter(|v| !v.is_empty())
        .map_or_else(
            || house().map(|h| h.join(yes_or_no)),
            |v| Ok(PathBuf::from(v)),
        )?
        .join("nakar"))
}
fn data() -> Result<PathBuf> {
    folder("XDG_DATA_HOME", ".local/share")
}
fn state() -> Result<PathBuf> {
    folder("XDG_STATE_HOME", ".local/state")
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64)
}

/// Private to the user: nobody else can see the folder or file. If power is lost, the previous version remains.
fn writes(path: &Path, what: &[u8]) -> Result<()> {
    let dir = path.parent().context(t("Couldn't save"))?;
    if !dir.is_dir() {
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(dir)?;
    }
    let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
    tmp.as_file()
        .set_permissions(fs::Permissions::from_mode(0o600))?;
    tmp.write_all(what)?;
    tmp.as_file().sync_all()?;
    tmp.persist(path)?;
    Ok(())
}

/// The same name if free, otherwise "name (2)".
fn free(p: &Path) -> PathBuf {
    let has = |p: &Path| p.symlink_metadata().is_ok();
    if !has(p) {
        return p.into();
    }
    let name = p
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    let cut = name
        .strip_suffix(".gz")
        .or_else(|| name.strip_suffix(".xz"))
        .and_then(|n| n.strip_suffix(".tar"))
        .map(str::len)
        .or_else(|| name.rfind('.').filter(|i| *i > 0))
        .unwrap_or(name.len());
    let (trunk, ext) = name.split_at(cut);
    (2..)
        .map(|n| p.with_file_name(format!("{trunk} ({n}){ext}")))
        .find(|p| !has(p))
        .unwrap_or_else(|| p.into())
}

fn extension(p: &Path) -> String {
    p.extension()
        .unwrap_or_default()
        .to_string_lossy()
        .to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn never_overwrites_what_is_there() {
        let d = tempfile::tempdir().unwrap();
        let p = |n: &str| d.path().join(n);
        assert_eq!(free(&p("a.jpg")), p("a.jpg"));
        for n in ["a.jpg", "b", "c.tar.gz", ".hidden"] {
            fs::write(p(n), "").unwrap();
        }
        fs::write(p("a (2).jpg"), "").unwrap();
        assert_eq!(free(&p("a.jpg")), p("a (3).jpg"));
        assert_eq!(free(&p("b")), p("b (2)"));
        assert_eq!(free(&p("c.tar.gz")), p("c (2).tar.gz"));
        assert_eq!(free(&p(".hidden")), p(".hidden (2)"));
    }
}
