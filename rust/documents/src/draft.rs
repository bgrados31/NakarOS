//! Local drafts of unsaved changes (`~/.local/state/nakar/documents/<hash>.json`).
//! Stores operation groups atomically (0700 folder, 0600 file), copies referenced images
//! alongside so it does not depend on the original path, and cleans up drafts older than 30 days.
use super::*;
use serde::{Deserialize, Serialize};
use std::{
    io::Write,
    os::unix::fs::PermissionsExt,
    time::{Duration, SystemTime},
};

const MAX_DRAFT_AGE: Duration = Duration::from_secs(30 * 86_400);

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Draft {
    pub path: PathBuf,
    pub size: u64,
    pub mtime: i64,
    pub groups: Vec<Vec<V>>,
    #[serde(default)]
    pub redo: Vec<Vec<V>>,
    #[serde(default)]
    pub has_base: bool,
}

pub fn state_root() -> PathBuf {
    let base = env::var_os("XDG_STATE_HOME")
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| home_dir().join(".local/state"));
    base.join("nakar/documents")
}

fn path_key(path: &Path) -> String {
    let real = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    format!("{:x}", md5::compute(real.as_os_str().as_encoded_bytes()))
}

pub fn draft_path(path: &Path) -> PathBuf {
    state_root().join(format!("{}.json", path_key(path)))
}

pub fn dir_assets(path: &Path) -> PathBuf {
    state_root().join(format!("{}.assets", path_key(path)))
}

pub fn path_base(path: &Path) -> PathBuf {
    state_root().join(format!("{}.base.pdf", path_key(path)))
}

/// Deletes drafts and asset folders untouched for more than 30 days.
pub fn clean_old() {
    let root = state_root();
    let Ok(rd) = fs::read_dir(&root) else { return };
    let now = SystemTime::now();
    for e in rd.flatten() {
        let p = e.path();
        let Ok(m) = fs::metadata(&p) else { continue };
        let Ok(mt) = m.modified() else { continue };
        if now.duration_since(mt).is_ok_and(|d| d > MAX_DRAFT_AGE) {
            if p.is_dir() {
                let _ = fs::remove_dir_all(&p);
            } else {
                let _ = fs::remove_file(&p);
            }
        }
    }
}

/// Copies images used by `image` or `insert` operations next to the draft so
/// they keep working even if the user moves or deletes the original file.
pub fn prepare_assets(doc_path: &Path, groups: &[Vec<V>]) -> Vec<Vec<V>> {
    let assets_dir = dir_assets(doc_path);
    let mut out = groups.to_vec();
    let mut idx = 0usize;
    for grp in &mut out {
        for op in grp {
            let kind = op["op"].as_str().unwrap_or("");
            if (kind == "image" || kind == "insert")
                && let Some(p_str) = op["path"].as_str()
            {
                let src = Path::new(p_str);
                if src.starts_with(&assets_dir) {
                    continue;
                }
                if src.is_file() && fs::create_dir_all(&assets_dir).is_ok() {
                    let _ = fs::set_permissions(&assets_dir, fs::Permissions::from_mode(0o700));
                    let ext = src
                        .extension()
                        .and_then(|e| e.to_str())
                        .filter(|e| !e.is_empty() && e.len() <= 8)
                        .unwrap_or("bin");
                    let digest = format!("{:x}", md5::compute(p_str.as_bytes()));
                    let dst = assets_dir.join(format!("{idx}_{digest}.{ext}"));
                    idx += 1;
                    if dst.is_file() || fs::copy(src, &dst).is_ok() {
                        let _ = fs::set_permissions(&dst, fs::Permissions::from_mode(0o600));
                        op["path"] = json!(dst);
                    }
                }
            }
        }
    }
    out
}

pub fn save(
    doc_path: &Path,
    size: u64,
    mtime: i64,
    groups: &[Vec<V>],
    redo: &[Vec<V>],
    base_file: Option<&fs::File>,
) {
    if groups.is_empty() && redo.is_empty() && base_file.is_none() {
        delete(doc_path);
        return;
    }
    let root = state_root();
    if fs::create_dir_all(&root).is_err() {
        return;
    }
    let _ = fs::set_permissions(&root, fs::Permissions::from_mode(0o700));

    let mut has_base = false;
    let base_dst = path_base(doc_path);
    if let Some(bf) = base_file {
        if let Ok(mut src) = bf.try_clone() {
            use std::io::{Read, Seek, SeekFrom};
            if src.seek(SeekFrom::Start(0)).is_ok() {
                let mut buf = Vec::new();
                if src.read_to_end(&mut buf).is_ok()
                    && let Ok(mut tmp) = tempfile::NamedTempFile::new_in(&root)
                {
                    let _ = fs::set_permissions(tmp.path(), fs::Permissions::from_mode(0o600));
                    if tmp.write_all(&buf).is_ok()
                        && tmp.as_file().sync_all().is_ok()
                        && tmp.persist(&base_dst).is_ok()
                    {
                        has_base = true;
                    }
                }
            }
        }
    } else {
        let _ = fs::remove_file(&base_dst);
    }

    let groups_safe = prepare_assets(doc_path, groups);
    let redo_safe = prepare_assets(doc_path, redo);
    let data = Draft {
        path: doc_path.to_path_buf(),
        size,
        mtime,
        groups: groups_safe,
        redo: redo_safe,
        has_base,
    };
    let Ok(bytes) = serde_json::to_vec(&data) else {
        return;
    };
    let Ok(mut tmp) = tempfile::NamedTempFile::new_in(&root) else {
        return;
    };
    let _ = fs::set_permissions(tmp.path(), fs::Permissions::from_mode(0o600));
    if tmp.write_all(&bytes).is_err() || tmp.as_file().sync_all().is_err() {
        return;
    }
    let _ = tmp.persist(draft_path(doc_path));
}

pub fn load(doc_path: &Path) -> Option<Draft> {
    let p = draft_path(doc_path);
    let bytes = fs::read(&p).ok()?;
    serde_json::from_slice(&bytes).ok()
}

pub fn setaside(doc_path: &Path) {
    let p = draft_path(doc_path);
    if p.exists() {
        let dest = state_root().join(format!("{}.apartado.json", path_key(doc_path)));
        let _ = fs::rename(&p, &dest);
    }
}

pub fn delete(doc_path: &Path) {
    let _ = fs::remove_file(draft_path(doc_path));
    let _ = fs::remove_file(path_base(doc_path));
    let _ = fs::remove_dir_all(dir_assets(doc_path));
}
