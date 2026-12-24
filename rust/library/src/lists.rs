//! Song playlists in `.m3u8` format inside `<Music>/Listas`.
//!
//! No name (like `../x`, `a/b`, `.` or empty) can escape that folder.

use std::ffi::CString;
use std::fs;
use std::path::{Component, Path, PathBuf};

use serde::Serialize;

use crate::common;
use crate::music;

#[derive(Serialize)]
struct InfoList {
    name: String,
    path: String,
    count: usize,
    mtime: i64,
}

#[derive(Serialize)]
struct ListsOutput {
    lists: Vec<InfoList>,
}

#[derive(Serialize)]
struct ListOutput {
    items: Vec<String>,
    missing: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct PublicListInfo {
    pub name: String,
    pub path: String,
    pub items: Vec<String>,
    pub mtime: i64,
}

/// Loads `.m3u8` playlists from `<Music>/Listas` with resolved paths.
pub fn load_local_lists() -> Vec<PublicListInfo> {
    let base = dir_lists();
    let mut output = Vec::new();
    let Ok(inputs) = fs::read_dir(&base) else {
        return output;
    };
    for e in inputs.flatten() {
        let list_path = e.path();
        if !e.file_type().is_ok_and(|t| t.is_file()) || common::extension(&list_path) != "m3u8" {
            continue;
        }
        let Ok(meta) = e.metadata() else { continue };
        let Ok(text) = fs::read_to_string(&list_path) else {
            continue;
        };
        let name = list_path
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        let mut items = Vec::new();
        for line in text.lines() {
            let l = line.trim();
            if l.is_empty() || l.starts_with('#') {
                continue;
            }
            let p = Path::new(l);
            let resolved = if p.is_absolute() {
                p.to_path_buf()
            } else {
                normalize_path(&base.join(p))
            };
            if resolved.is_file() {
                let final_p = fs::canonicalize(&resolved).unwrap_or(resolved);
                items.push(final_p.to_string_lossy().into_owned());
            }
        }
        output.push(PublicListInfo {
            name,
            path: list_path.to_string_lossy().into_owned(),
            items,
            mtime: common::mtime_ms(&meta),
        });
    }
    output.sort_by(|a, b| b.mtime.cmp(&a.mtime).then_with(|| a.name.cmp(&b.name)));
    output
}

fn dir_lists() -> PathBuf {
    music::main_music_folder().join("Listas")
}

/// Validates the playlist name and returns `(clean_name, path_m_3_u_8)` inside `dir_lists`.
fn safe_path(name: &str) -> Option<(String, PathBuf)> {
    let clean = name
        .trim()
        .strip_suffix(".m3u8")
        .unwrap_or_else(|| name.trim());
    if clean.is_empty()
        || clean == "."
        || clean == ".."
        || clean.contains(['/', '\\', '\0', '\n', '\r'])
    {
        return None;
    }
    let base = dir_lists();
    let file = format!("{clean}.m3u8");
    let list_path = base.join(&file);
    if list_path.parent() != Some(base.as_path())
        || list_path.file_name().and_then(|n| n.to_str()) != Some(file.as_str())
    {
        return None;
    }
    Some((clean.to_string(), list_path))
}

pub fn list() -> i32 {
    let base = dir_lists();
    let mut lists = Vec::new();
    if let Ok(inputs) = fs::read_dir(&base) {
        for e in inputs.flatten() {
            let list_path = e.path();
            if !e.file_type().is_ok_and(|t| t.is_file()) || common::extension(&list_path) != "m3u8"
            {
                continue;
            }
            let Ok(meta) = e.metadata() else { continue };
            let name = list_path
                .file_stem()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_default();
            let count = fs::read_to_string(&list_path)
                .map(|txt| {
                    txt.lines()
                        .map(str::trim)
                        .filter(|l| !l.is_empty() && !l.starts_with('#'))
                        .count()
                })
                .unwrap_or(0);
            lists.push(InfoList {
                name,
                path: list_path.to_string_lossy().into_owned(),
                count,
                mtime: common::mtime_ms(&meta),
            });
        }
    }
    lists.sort_by(|a, b| b.mtime.cmp(&a.mtime).then_with(|| a.name.cmp(&b.name)));
    let _ = common::write_line_json(&ListsOutput { lists });
    0
}

pub fn read(args: &[String]) -> i32 {
    let Some(name) = args.first() else {
        eprintln!("Usage: nakar library list NAME");
        return 2;
    };
    let Some((_, list_path)) = safe_path(name) else {
        eprintln!("Invalid list name");
        return 1;
    };
    let Ok(text) = fs::read_to_string(&list_path) else {
        eprintln!("The list does not exist");
        return 1;
    };
    let base = dir_lists();
    let mut items = Vec::new();
    let mut missing = 0usize;

    for line in text.lines() {
        let l = line.trim();
        if l.is_empty() || l.starts_with('#') {
            continue;
        }
        let p = Path::new(l);
        let resolved = if p.is_absolute() {
            p.to_path_buf()
        } else {
            normalize_path(&base.join(p))
        };
        if resolved.is_file() {
            let final_p = fs::canonicalize(&resolved).unwrap_or(resolved);
            items.push(final_p.to_string_lossy().into_owned());
        } else {
            missing += 1;
        }
    }

    let _ = common::write_line_json(&ListOutput { items, missing });
    0
}

pub fn save(args: &[String]) -> i32 {
    let Some((name, paths)) = args.split_first() else {
        eprintln!("Usage: nakar library list-save NAME FILE…");
        return 2;
    };
    let Some((_, destination)) = safe_path(name) else {
        eprintln!("Invalid list name");
        return 1;
    };

    let base = dir_lists();
    let music_root = music::main_music_folder();
    let mut content = String::from("#EXTM3U\n");
    for r in paths {
        let line = relativize_if_can(Path::new(r), &base, &music_root);
        content.push_str(&line);
        content.push('\n');
    }

    if let Err(e) = common::save_atomic(&destination, content.as_bytes()) {
        eprintln!("Could not save the list: {e}");
        return 1;
    }
    0
}

pub fn delete(args: &[String]) -> i32 {
    let Some(name) = args.first() else {
        eprintln!("Usage: nakar library list-delete NAME");
        return 2;
    };
    let Some((_, list_path)) = safe_path(name) else {
        eprintln!("Invalid list name");
        return 1;
    };
    if !list_path.is_file() {
        eprintln!("The list does not exist");
        return 1;
    }
    if let Err(e) = nakar_media::move_to_trash(&list_path) {
        eprintln!("Could not move it to the trash: {e}");
        return 1;
    }
    0
}

pub fn rename(args: &[String]) -> i32 {
    let [old, fresh] = args else {
        eprintln!("Usage: nakar library list-name OLD NEW");
        return 2;
    };
    let (Some((_, orig)), Some((_, dest))) = (safe_path(old), safe_path(fresh)) else {
        eprintln!("Invalid list name");
        return 1;
    };
    if !orig.is_file() {
        eprintln!("The original list does not exist");
        return 1;
    }
    if dest.symlink_metadata().is_ok() {
        eprintln!("There is already a list with that name");
        return 1;
    }

    let Ok(c_orig) = CString::new(orig.as_os_str().as_encoded_bytes()) else {
        return 1;
    };
    let Ok(c_dest) = CString::new(dest.as_os_str().as_encoded_bytes()) else {
        return 1;
    };
    // SAFETY: `renameat2` with `RENAME_NOREPLACE` atomically avoids overwriting another playlist.
    let rc = unsafe {
        libc::renameat2(
            libc::AT_FDCWD,
            c_orig.as_ptr(),
            libc::AT_FDCWD,
            c_dest.as_ptr(),
            libc::RENAME_NOREPLACE,
        )
    };
    if rc != 0 {
        eprintln!("Could not rename the list");
        return 1;
    }
    0
}

fn relativize_if_can(list_path: &Path, base_lists: &Path, music_root: &Path) -> String {
    let abs = if list_path.is_absolute() {
        list_path.to_path_buf()
    } else {
        std::env::current_dir()
            .map(|cwd| cwd.join(list_path))
            .unwrap_or_else(|_| list_path.to_path_buf())
    };
    let abs_norm = normalize_path(&abs);
    let base_norm = normalize_path(base_lists);
    let root_norm = normalize_path(music_root);

    // If the song is inside Music, write a relative path to Music/Listas.
    if let Ok(rel_to_lists) = abs_norm.strip_prefix(&base_norm) {
        return rel_to_lists.to_string_lossy().into_owned();
    }
    if let Ok(rel_to_music) = abs_norm.strip_prefix(&root_norm) {
        return Path::new("..")
            .join(rel_to_music)
            .to_string_lossy()
            .into_owned();
    }
    abs_norm.to_string_lossy().into_owned()
}

fn normalize_path(p: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in p.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_dangerous_names() {
        for bad in ["", ".", "..", "../x", "a/b", "x\\y", "foo\nbar", "   "] {
            assert!(safe_path(bad).is_none(), "should reject {bad:?}");
        }
        assert!(safe_path("Favorites").is_some());
        assert!(safe_path("Favoritas.m3u8").is_some());
    }
}
