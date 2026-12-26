//! Atomic read and write of INI/desktop files preserving non-UTF-8 bytes, symlinks, and permissions.
use super::*;
use std::{
    ffi::CString,
    io::Write,
    os::unix::fs::{MetadataExt, PermissionsExt},
};

/// Saves the changes and gives the same notice KDE's own settings give, so that whoever has the file open (KWin, above all)
/// reads it again at once. Without it, many settings would wait for the next sign-in.
pub fn ini_tell(
    session: Option<&zbus::blocking::Connection>,
    path: &Path,
    edits: &[(&str, &str, Option<String>)],
) -> Result<()> {
    if edits.is_empty() {
        return Ok(());
    }
    ini_patch(path, edits)?;
    let (Some(bus), Some(name)) = (session, path.file_name().and_then(|n| n.to_str())) else {
        return Ok(());
    };
    let mut what: std::collections::HashMap<&str, Vec<&[u8]>> = std::collections::HashMap::new();
    for (group, key, _) in edits {
        what.entry(group).or_default().push(key.as_bytes());
    }
    let _ = bus.emit_signal(
        None::<&str>,
        format!("/{name}"),
        "org.kde.kconfig.notify", // untranslated
        "ConfigChanged",
        &(what,),
    );
    Ok(())
}

/// KWin only reads the pointer again with this old notice; without it, the new one would wait for the next sign-in.
pub fn pointer_changed(session: Option<&zbus::blocking::Connection>) {
    const POINTER: i32 = 5;
    if let Some(bus) = session {
        let _ = bus.emit_signal(
            None::<&str>,
            "/KGlobalSettings",
            "org.kde.KGlobalSettings", // untranslated
            "notifyChange",
            &(POINTER, 0i32),
        );
    }
}

pub fn home_dir() -> PathBuf {
    env::var_os("HOME")
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/"))
}

pub fn config_dir() -> PathBuf {
    env::var_os("XDG_CONFIG_HOME")
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| home_dir().join(".config"))
}

pub fn data_dir() -> PathBuf {
    env::var_os("XDG_DATA_HOME")
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| home_dir().join(".local/share"))
}

pub fn cache_dir() -> PathBuf {
    env::var_os("XDG_CACHE_HOME")
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| home_dir().join(".cache"))
}

pub fn state_dir() -> PathBuf {
    env::var_os("XDG_STATE_HOME")
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| home_dir().join(".local/state"))
}

fn is_read_only(p: &Path) -> bool {
    if p.starts_with("/nix/store") {
        return true;
    }
    if let Ok(m) = fs::metadata(p)
        && m.permissions().readonly()
    {
        return true;
    }
    if p.exists()
        && let Ok(c) = CString::new(p.as_os_str().as_encoded_bytes())
        && unsafe { libc::access(c.as_ptr(), libc::W_OK) } != 0
    {
        return true;
    }
    false
}

/// Resolves symlinks to their real target, checks permissions, and rejects read-only targets (`managed`).
pub fn resolve_destination(path: &Path) -> Result<(PathBuf, Option<u32>)> {
    let target = match fs::symlink_metadata(path) {
        Ok(m) if m.file_type().is_symlink() => fs::canonicalize(path).map_err(|_| {
            failure(
                "managed",
                t("Configuration symlink points to an unreachable target"),
            )
        })?,
        _ => path.to_path_buf(),
    };
    if is_read_only(&target) {
        bail!(failure(
            "managed",
            t("This setting is read-only (managed by Home Manager or NixOS)")
        ));
    }
    let orig_mode = fs::metadata(&target).ok().map(|m| m.mode() & 0o777);
    Ok((target, orig_mode))
}

pub fn write_atomic(path: &Path, content: &[u8]) -> Result<()> {
    let (target, orig_mode) = resolve_destination(path)?;
    if let Some(par) = target.parent() {
        fs::create_dir_all(par)?;
        if is_read_only(par) {
            bail!(failure("managed", t("Configuration folder is read-only")));
        }
    }
    let dir = target.parent().unwrap_or(Path::new("."));
    let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
    tmp.write_all(content)?;
    tmp.as_file().sync_all()?;
    if let Some(mode) = orig_mode {
        let _ = fs::set_permissions(tmp.path(), fs::Permissions::from_mode(mode));
    }
    tmp.persist(&target)?;
    Ok(())
}

fn trim_ascii(b: &[u8]) -> &[u8] {
    let start = b
        .iter()
        .position(|c| !c.is_ascii_whitespace())
        .unwrap_or(b.len());
    let end = b
        .iter()
        .rposition(|c| !c.is_ascii_whitespace())
        .map_or(start, |i| i + 1);
    &b[start..end]
}

/// Reads a key from an INI section (`[Section]` or `[A][B]`) operating on bytes.
pub fn ini_get(path: &Path, section: &str, key: &str) -> Option<String> {
    let data = fs::read(path).ok()?;
    let target = format!("[{section}]");
    let target_b = target.as_bytes();
    let key_b = key.as_bytes();
    let mut in_sec = false;
    for raw in data.split(|&b| b == b'\n') {
        let line = trim_ascii(raw.strip_suffix(b"\r").unwrap_or(raw));
        if line.starts_with(b"[") && line.ends_with(b"]") {
            in_sec = line == target_b;
            continue;
        }
        if in_sec
            && let Some(eq) = line.iter().position(|&b| b == b'=')
            && trim_ascii(&line[..eq]) == key_b
        {
            return Some(String::from_utf8_lossy(trim_ascii(&line[eq + 1..])).into_owned());
        }
    }
    None
}

/// Updates or inserts several `(section, key, Option<value>)` in an INI atomically.
/// - Only `NotFound` is treated as an empty file; any other read error fails without destroying data.
/// - Works on bytes to keep non-UTF-8 lines, comments, and the rest of the sections intact.
/// - Follows symlinks and returns `code:"managed"` if the target is read-only.
pub fn ini_patch(path: &Path, edits: &[(&str, &str, Option<String>)]) -> Result<()> {
    let (target, _) = resolve_destination(path)?;
    let orig = match fs::read(&target) {
        Ok(b) => b,
        Err(e) if e.kind() == io::ErrorKind::NotFound => Vec::new(),
        Err(e) => bail!(failure(
            "perm",
            nakar_language::tr!(
                "Couldn't read “{path}”: {why}",
                path = target.display(),
                why = e
            )
        )),
    };

    let mut lines: Vec<Vec<u8>> = if orig.is_empty() {
        Vec::new()
    } else {
        let stripped = orig.strip_suffix(b"\n").unwrap_or(&orig);
        stripped
            .split(|&b| b == b'\n')
            .map(|l| l.strip_suffix(b"\r").unwrap_or(l).to_vec())
            .collect()
    };

    for (section, key, val) in edits {
        let header = format!("[{section}]");
        let header_b = header.as_bytes();
        let key_b = key.as_bytes();
        let mut sec_start: Option<usize> = None;
        let mut sec_end: usize = lines.len();
        let mut key_line: Option<usize> = None;
        let mut in_sec = false;

        for (i, raw) in lines.iter().enumerate() {
            let t = trim_ascii(raw);
            if t.starts_with(b"[") && t.ends_with(b"]") {
                if in_sec {
                    sec_end = i;
                    break;
                }
                if t == header_b {
                    in_sec = true;
                    sec_start = Some(i);
                }
                continue;
            }
            if in_sec
                && let Some(eq) = t.iter().position(|&b| b == b'=')
                && trim_ascii(&t[..eq]) == key_b
            {
                key_line = Some(i);
            }
        }

        match (val, key_line, sec_start) {
            (Some(v), Some(idx), _) => {
                lines[idx] = format!("{key}={v}").into_bytes();
            }
            (Some(v), None, Some(_)) => {
                let mut pos = sec_end;
                while pos > 0 && trim_ascii(&lines[pos - 1]).is_empty() {
                    pos -= 1;
                }
                lines.insert(pos, format!("{key}={v}").into_bytes());
            }
            (Some(v), None, None) => {
                if !lines.is_empty() && !lines.last().unwrap().is_empty() {
                    lines.push(Vec::new());
                }
                lines.push(header_b.to_vec());
                lines.push(format!("{key}={v}").into_bytes());
            }
            (None, Some(idx), _) => {
                lines.remove(idx);
            }
            (None, None, _) => {}
        }
    }

    let mut out = Vec::with_capacity(orig.len() + 128);
    for (i, l) in lines.iter().enumerate() {
        if i > 0 {
            out.push(b'\n');
        }
        out.extend_from_slice(l);
    }
    if !out.is_empty() {
        out.push(b'\n');
    }
    write_atomic(&target, &out)
}

/// Whether a file of /etc (`localtime`, `hostname`) is written in the system configuration: then it cannot be changed from here.
pub fn fixed(what: &str) -> bool {
    let etc = env::var_os("NAKAR_ETC").map_or_else(|| PathBuf::from("/etc"), PathBuf::from);
    etc.join("static").join(what).symlink_metadata().is_ok()
}

pub fn es_nixos() -> bool {
    if let Ok(v) = env::var("NAKAR_NIXOS") {
        return v == "1" || v == "true";
    }
    Path::new("/etc/NIXOS").exists()
}

/// An order that may need permission: the system can ask for the password. Without saying so, it refuses and nobody is asked.
pub fn ask<B, R>(to: &zbus::blocking::Proxy, order: &str, what: &B) -> zbus::Result<R>
where
    B: serde::ser::Serialize + zbus::zvariant::DynamicType,
    R: for<'d> zbus::zvariant::DynamicDeserialize<'d>,
{
    to.call_with_flags(
        order,
        zbus::proxy::MethodFlags::AllowInteractiveAuth.into(),
        what,
    )?
    .ok_or(zbus::Error::InvalidReply)
}
