//! Watcher `protector` (replaces `saver-files.py`).
//!
//! Lists local media files for the screensaver (`SaverMedia.qml`) and
//! generates sample/thumbnail frames with `ffmpeg` without following symlinks.
//!
//! Usage: `nakar watcher protector <mode> <directory> [action] [names_json]`

use std::collections::HashSet;
use std::fs;
use std::io::{self, Read, Write};
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use serde::Serialize;

const TIMEOUT_FFMPEG: Duration = Duration::from_secs(4);

#[derive(Serialize)]
struct LibraryInput {
    name: String,
    url: String,
}

#[derive(Serialize)]
struct Sample {
    folder: String,
    mode: String,
    count: usize,
    sample: String,
}

pub fn main(args: &[String]) -> i32 {
    let (Some(mode), Some(directory)) = (args.first(), args.get(1)) else {
        eprintln!("Usage: nakar watcher protector <mode> <directory> [action] [names_json]");
        return 1;
    };
    let action = args.get(2).map(String::as_str).unwrap_or("");
    let names: Vec<String> = args
        .get(3)
        .and_then(|s| serde_json::from_str::<Vec<String>>(s).ok())
        .unwrap_or_default();
    let wanted: HashSet<&str> = names.iter().map(String::as_str).collect();

    let mut files = list_files(mode, Path::new(directory), &wanted);
    let mut out = io::stdout().lock();

    if action == "--library" {
        files.sort_by(|a, b| {
            let na = file_name(a).to_lowercase();
            let nb = file_name(b).to_lowercase();
            na.cmp(&nb)
        });
        let list: Vec<LibraryInput> = files
            .iter()
            .map(|p| LibraryInput {
                name: file_name(p),
                url: if mode == "video" {
                    String::new()
                } else {
                    path_to_uri(p)
                },
            })
            .collect();
        let _ = write_json(&mut out, &list);
    } else if action == "--thumbs" && mode == "video" && !names.is_empty() && names.len() <= 8 {
        for path in &files {
            let item = LibraryInput {
                name: file_name(path),
                url: frame(path, "480:270"),
            };
            if write_json(&mut out, &item).is_err() {
                return 0;
            }
        }
    } else if action == "--sample" {
        let first = files.iter().min();
        let sample = match first {
            None => String::new(),
            Some(p) if mode == "video" => frame(p, "800:450"),
            Some(p) => path_to_uri(p),
        };
        let _ = write_json(
            &mut out,
            &Sample {
                folder: directory.clone(),
                mode: mode.clone(),
                count: files.len(),
                sample,
            },
        );
    } else {
        let urls: Vec<String> = files.iter().map(|p| path_to_uri(p)).collect();
        let _ = write_json(&mut out, &urls);
    }
    0
}

fn write_json<T: Serialize>(out: &mut impl Write, value: &T) -> io::Result<()> {
    serde_json::to_writer(&mut *out, value)?;
    out.write_all(b"\n")?;
    out.flush()
}

fn extensions(mode: &str) -> Option<&'static [&'static str]> {
    match mode {
        "images" => Some(&[".jpg", ".jpeg", ".png", ".webp", ".bmp", ".avif"]),
        "gif" => Some(&[".gif"]),
        "video" => Some(&[".mp4", ".webm", ".mkv", ".mov", ".m4v"]),
        _ => None,
    }
}

fn suffix_python(name: &str) -> String {
    // Same as pathlib.Path.suffix: last extension after '.', except hidden names without another dot.
    let clean = name.trim_start_matches('.');
    match clean.rfind('.') {
        Some(pos) if pos > 0 => clean[pos..].to_ascii_lowercase(),
        _ => String::new(),
    }
}

fn list_files(mode: &str, folder: &Path, wanted: &HashSet<&str>) -> Vec<PathBuf> {
    let Some(exts) = extensions(mode) else {
        return Vec::new();
    };
    if !folder.is_absolute() {
        return Vec::new();
    }
    let Ok(inputs) = fs::read_dir(folder) else {
        return Vec::new();
    };
    let mut files = Vec::new();
    for input in inputs.flatten() {
        let name = input.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }
        let suffix = suffix_python(&name);
        if !exts.contains(&suffix.as_str()) {
            continue;
        }
        if !wanted.is_empty() && !wanted.contains(name.as_str()) {
            continue;
        }
        let path = input.path();
        // symlink_metadata never follows symlinks: is_file() is false for symlinks and directories.
        if let Ok(meta) = fs::symlink_metadata(&path)
            && meta.file_type().is_file()
        {
            files.push(path);
        }
    }
    files
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// Encodes an absolute POSIX path as a `file://...` URI just like `pathlib.Path.as_uri()`.
pub(crate) fn path_to_uri(path: &Path) -> String {
    let bytes = path.as_os_str().as_bytes();
    let mut out = String::with_capacity(7 + bytes.len());
    out.push_str("file://");
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    for &b in bytes {
        let safe = b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~' | b'/');
        if safe {
            out.push(b as char);
        } else {
            out.push('%');
            out.push(HEX[(b >> 4) as usize] as char);
            out.push(HEX[(b & 0x0f) as usize] as char);
        }
    }
    out
}

fn frame(path: &Path, size: &str) -> String {
    let filter = format!("scale={size}:force_original_aspect_ratio=decrease");
    let Ok(mut child) = Command::new("ffmpeg")
        .args([
            "-nostdin",
            "-v",
            "error",
            "-protocol_whitelist",
            "file",
            "-threads",
            "1",
            "-i",
        ])
        .arg(path)
        .args([
            "-an",
            "-frames:v",
            "1",
            "-vf",
            &filter,
            "-f",
            "image2pipe",
            "-vcodec",
            "mjpeg",
            "-",
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
    else {
        return String::new();
    };

    let Some(mut stdout) = child.stdout.take() else {
        let _ = child.kill();
        let _ = child.wait();
        return String::new();
    };

    let reader = thread::spawn(move || {
        let mut buf = Vec::new();
        let _ = stdout.read_to_end(&mut buf);
        buf
    });

    let limit = Instant::now() + TIMEOUT_FFMPEG;
    let success = loop {
        match child.try_wait() {
            Ok(Some(st)) => break st.success(),
            Ok(None) => {
                if Instant::now() >= limit {
                    let _ = child.kill();
                    let _ = child.wait();
                    break false;
                }
                thread::sleep(Duration::from_millis(20));
            }
            Err(_) => {
                let _ = child.kill();
                let _ = child.wait();
                break false;
            }
        }
    };

    let image = reader.join().unwrap_or_default();
    if success && !image.is_empty() {
        format!("data:image/jpeg;base64,{}", base64_encode(&image))
    } else {
        String::new()
    }
}

fn base64_encode(data: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    let mut chunks = data.chunks_exact(3);
    for c in chunks.by_ref() {
        let n = ((c[0] as u32) << 16) | ((c[1] as u32) << 8) | (c[2] as u32);
        out.push(TABLE[((n >> 18) & 63) as usize] as char);
        out.push(TABLE[((n >> 12) & 63) as usize] as char);
        out.push(TABLE[((n >> 6) & 63) as usize] as char);
        out.push(TABLE[(n & 63) as usize] as char);
    }
    match chunks.remainder() {
        [a] => {
            let n = (*a as u32) << 16;
            out.push(TABLE[((n >> 18) & 63) as usize] as char);
            out.push(TABLE[((n >> 12) & 63) as usize] as char);
            out.push('=');
            out.push('=');
        }
        [a, b] => {
            let n = ((*a as u32) << 16) | ((*b as u32) << 8);
            out.push(TABLE[((n >> 18) & 63) as usize] as char);
            out.push(TABLE[((n >> 12) & 63) as usize] as char);
            out.push(TABLE[((n >> 6) & 63) as usize] as char);
            out.push('=');
        }
        _ => {}
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_uri_like_python_pathlib() {
        let p = Path::new("/tmp/holidays [2026]/Árbol #1 \"verano\".png");
        assert_eq!(
            path_to_uri(p),
            "file:///tmp/holidays%20%5B2026%5D/%C3%81rbol%20%231%20%22verano%22.png"
        );
    }

    #[test]
    fn encodes_base_64() {
        assert_eq!(base64_encode(b""), "");
        assert_eq!(base64_encode(b"f"), "Zg==");
        assert_eq!(base64_encode(b"fo"), "Zm8=");
        assert_eq!(base64_encode(b"foo"), "Zm9v");
        assert_eq!(base64_encode(b"foobar"), "Zm9vYmFy");
    }
}
