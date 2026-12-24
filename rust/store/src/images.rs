//! Bounded disk cache (150 MB, LRU) for icons and screenshots fetched only when viewed.
use crate::{
    catalog::offline_mode,
    model::{cache_dir, failure},
};
use anyhow::Result;
use nakar_language::t;
use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::Command,
    time::SystemTime,
};

const MAX_CACHE_IMAGES: u64 = 150 * 1024 * 1024;
const MAX_IMG_SIZE: &str = "15728640"; // 15 MB per image as a safe limit

pub fn dir_images() -> PathBuf {
    cache_dir().join("images")
}

fn is_valid_image(bytes: &[u8]) -> Option<&'static str> {
    if bytes.len() < 8 {
        return None;
    }
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Some("png");
    }
    if bytes.starts_with(&[0xff, 0xd8, 0xff]) {
        return Some("jpg");
    }
    if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return Some("webp");
    }
    if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        return Some("gif");
    }
    let head = std::str::from_utf8(&bytes[..bytes.len().min(256)]).unwrap_or("");
    let t = head.trim_start();
    if t.starts_with("<svg") || (t.starts_with("<?xml") && t.contains("<svg")) {
        return Some("svg");
    }
    None
}

fn evict_if_full(dir: &Path) {
    let Ok(rd) = fs::read_dir(dir) else { return };
    let mut files: Vec<(SystemTime, u64, PathBuf)> = Vec::new();
    let mut total = 0u64;
    for e in rd.flatten() {
        let p = e.path();
        if let Ok(m) = fs::metadata(&p)
            && m.is_file()
        {
            let sz = m.len();
            total = total.saturating_add(sz);
            let ts = m.modified().unwrap_or(SystemTime::UNIX_EPOCH);
            files.push((ts, sz, p));
        }
    }
    if total <= MAX_CACHE_IMAGES {
        return;
    }
    files.sort_by_key(|(ts, _, _)| *ts);
    let target = MAX_CACHE_IMAGES * 8 / 10;
    for (_, sz, p) in files {
        if total <= target {
            break;
        }
        if fs::remove_file(&p).is_ok() {
            total = total.saturating_sub(sz);
        }
    }
}

/// Returns the local path of an image (downloading it into the bounded cache if needed).
pub fn obtain_image(url: &str) -> Result<String> {
    let u = url.trim();
    if u.is_empty() {
        return Err(failure("input", t("Image URL is missing")));
    }
    // If it is already an existing local path, return it directly
    if let Some(local) = u.strip_prefix("file://") {
        let p = Path::new(local);
        if p.is_file() {
            return Ok(local.to_string());
        }
    } else if u.starts_with('/') {
        let p = Path::new(u);
        if p.is_file() {
            return Ok(u.to_string());
        }
        return Err(failure("not_found", t("That local image does not exist")));
    }

    if !u.starts_with("https://") && !u.starts_with("http://") {
        return Err(failure("input", t("Invalid image URL")));
    }

    let dir = dir_images();
    fs::create_dir_all(&dir)?;
    let _ = fs::set_permissions(&dir, fs::Permissions::from_mode(0o700));
    let key = format!("{:x}", md5::compute(u.as_bytes()));

    // Check if it is already cached with any valid extension
    for ext in ["png", "jpg", "webp", "svg", "gif"] {
        let cand = dir.join(format!("{key}.{ext}"));
        if cand.is_file() {
            return Ok(cand.to_string_lossy().into_owned());
        }
    }

    if offline_mode() {
        return Err(failure("network", t("Offline: cannot download image")));
    }

    let tmp = dir.join(format!("{key}.tmp.{}", std::process::id()));
    let out = Command::new("curl")
        .args([
            "-fsSL",
            "--max-time",
            "15",
            "--connect-timeout",
            "6",
            "--max-filesize",
            MAX_IMG_SIZE,
            "-A",
            "nakar",
            "-o",
        ])
        .arg(&tmp)
        .arg(u)
        .output();

    let ok = out.is_ok_and(|o| o.status.success());
    if !ok {
        let _ = fs::remove_file(&tmp);
        return Err(failure("network", t("Could not download the image")));
    }

    let head = fs::read(&tmp).unwrap_or_default();
    let Some(ext) = is_valid_image(&head) else {
        let _ = fs::remove_file(&tmp);
        return Err(failure(
            "corrupt",
            t("The downloaded file is not a valid image"),
        ));
    };
    let dest = dir.join(format!("{key}.{ext}"));
    let _ = fs::set_permissions(&tmp, fs::Permissions::from_mode(0o600));
    fs::rename(&tmp, &dest)?;
    evict_if_full(&dir);
    Ok(dest.to_string_lossy().into_owned())
}
