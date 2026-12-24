//! Shared utilities: lifecycle, caching, safe traversal, and inotify watching.

use std::collections::HashSet;
use std::env;
use std::fs;
use std::io::{self, Write};
use std::os::fd::AsRawFd;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, UNIX_EPOCH};

use inotify::{Inotify, WatchMask};
use serde::Serialize;

/// Sets `PR_SET_PDEATHSIG = SIGTERM`. Returns `false` if the parent has already exited.
pub(crate) fn die_with_parent() -> bool {
    // SAFETY: standard Linux/POSIX calls with no shared state.
    unsafe {
        let parent = libc::getppid();
        let _ = libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM, 0, 0, 0);
        libc::getppid() == parent
    }
}

/// Ignores `SIGPIPE` so writing to a closed stdout returns an error and exits cleanly.
pub(crate) fn ignore_sigpipe() {
    // SAFETY: ignoring SIGPIPE is safe in Rust processes.
    unsafe {
        libc::signal(libc::SIGPIPE, libc::SIG_IGN);
    }
}

/// Lowers the CPU priority of the background thread/process.
pub(crate) fn lower_priority() {
    // SAFETY: `nice` is standard POSIX.
    unsafe {
        let _ = libc::nice(10);
    }
}

/// Conservative thread count for background work (half of cores, max 4).
pub(crate) fn background_threads() -> usize {
    let n = std::thread::available_parallelism()
        .map(usize::from)
        .unwrap_or(2);
    (n / 2).clamp(1, 4)
}

pub(crate) fn dir_cache() -> PathBuf {
    if let Some(xdg) = env::var_os("XDG_CACHE_HOME").filter(|v| !v.is_empty()) {
        return PathBuf::from(xdg).join("nakar");
    }
    glib::user_cache_dir().join("nakar")
}

pub(crate) fn dir_home() -> PathBuf {
    if let Some(h) = env::var_os("HOME").filter(|v| !v.is_empty()) {
        return PathBuf::from(h);
    }
    glib::home_dir()
}

pub(crate) fn extension(p: &Path) -> String {
    p.extension()
        .unwrap_or_default()
        .to_string_lossy()
        .to_ascii_lowercase()
}

pub(crate) fn mtime_ms(meta: &fs::Metadata) -> i64 {
    meta.modified()
        .ok()
        .and_then(|t| {
            t.duration_since(UNIX_EPOCH)
                .ok()
                .map(|d| d.as_millis() as i64)
                .or_else(|| {
                    UNIX_EPOCH
                        .duration_since(t)
                        .ok()
                        .map(|d| -(d.as_millis() as i64))
                })
        })
        .unwrap_or(0)
}

pub(crate) fn atime_secs(meta: &fs::Metadata) -> i64 {
    meta.atime()
}

pub(crate) fn write_line_json<T: Serialize>(value: &T) -> io::Result<()> {
    let mut out = io::stdout().lock();
    serde_json::to_writer(&mut out, value)?;
    out.write_all(b"\n")?;
    out.flush()
}

/// Atomic write in the same directory via temporary file + `rename`.
pub(crate) fn save_atomic(destination: &Path, data: &[u8]) -> io::Result<()> {
    if let Some(parent) = destination.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)?;
    }
    let dir = destination.parent().unwrap_or_else(|| Path::new("."));
    let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
    tmp.write_all(data)?;
    tmp.flush()?;
    tmp.persist(destination).map_err(|e| e.error)?;
    Ok(())
}

/// File found while walking root directories.
pub(crate) struct Found {
    pub path: PathBuf,
    pub size: u64,
    pub mtime: i64,
}

/// Walks `roots` (each with its max depth) respecting gallery exclusions
/// (hidden files, projects with `.git`, `node_modules`, `__pycache__`) and avoiding symlink
/// loops and duplicate files by `(dev, ino)`.
/// Returns `(found_files, dirs_visited)`.
pub(crate) fn scan_roots(
    roots: &[(PathBuf, u8)],
    filter_gallery: bool,
    accepts_ext: impl Fn(&str) -> bool,
) -> (Vec<Found>, Vec<PathBuf>) {
    let mut dirs_seen: HashSet<(u64, u64)> = HashSet::new();
    let mut seen_files: HashSet<(u64, u64)> = HashSet::new();
    let mut found = Vec::new();
    let mut dirs_ok = Vec::new();

    for (root, level) in roots {
        if !root.exists() {
            continue;
        }
        traverse(
            root,
            *level,
            filter_gallery,
            &accepts_ext,
            &mut dirs_seen,
            &mut seen_files,
            &mut found,
            &mut dirs_ok,
        );
    }

    (found, dirs_ok)
}

#[allow(clippy::too_many_arguments)]
fn traverse(
    dir: &Path,
    level: u8,
    filter_gallery: bool,
    accepts_ext: &impl Fn(&str) -> bool,
    dirs_seen: &mut HashSet<(u64, u64)>,
    seen_files: &mut HashSet<(u64, u64)>,
    found: &mut Vec<Found>,
    dirs_ok: &mut Vec<PathBuf>,
) {
    let Ok(meta_dir) = fs::metadata(dir) else {
        return;
    };
    if !meta_dir.is_dir() || !dirs_seen.insert((meta_dir.dev(), meta_dir.ino())) {
        return;
    }
    if filter_gallery && dir.join(".git").symlink_metadata().is_ok() {
        return;
    }
    let Ok(inputs) = fs::read_dir(dir) else {
        return;
    };
    dirs_ok.push(dir.to_path_buf());

    for input in inputs.flatten() {
        let name = input.file_name();
        if name.as_encoded_bytes().starts_with(b".") {
            continue;
        }
        let path = input.path();
        let Ok(kind) = input.file_type() else {
            continue;
        };
        if kind.is_dir() {
            if level > 0 && !(filter_gallery && (name == "node_modules" || name == "__pycache__")) {
                traverse(
                    &path,
                    level - 1,
                    filter_gallery,
                    accepts_ext,
                    dirs_seen,
                    seen_files,
                    found,
                    dirs_ok,
                );
            }
            continue;
        }
        if kind.is_symlink() {
            let Ok(meta) = fs::metadata(&path) else {
                continue;
            };
            if meta.is_dir() {
                if level > 0
                    && !(filter_gallery && (name == "node_modules" || name == "__pycache__"))
                {
                    traverse(
                        &path,
                        level - 1,
                        filter_gallery,
                        accepts_ext,
                        dirs_seen,
                        seen_files,
                        found,
                        dirs_ok,
                    );
                }
            } else if meta.is_file()
                && accepts_ext(&extension(&path))
                && seen_files.insert((meta.dev(), meta.ino()))
            {
                found.push(Found {
                    path,
                    size: meta.len(),
                    mtime: mtime_ms(&meta),
                });
            }
            continue;
        }
        if kind.is_file() && accepts_ext(&extension(&path)) {
            let Ok(meta) = input.metadata() else {
                continue;
            };
            if seen_files.insert((meta.dev(), meta.ino())) {
                found.push(Found {
                    path,
                    size: meta.len(),
                    mtime: mtime_ms(&meta),
                });
            }
        }
    }
}

/// Recursive `inotify` watcher that coalesces events for `debounce` (400 ms).
pub(crate) struct Watchman {
    ino: Inotify,
    watched: HashSet<(u64, u64)>,
}

impl Watchman {
    pub fn new() -> io::Result<Self> {
        Ok(Self {
            ino: Inotify::init()?,
            watched: HashSet::new(),
        })
    }

    /// Watches directories not yet watched and reports if any were added: anything saved in them
    /// between the scan and now did not emit an event, so another scan is needed.
    pub fn register_dirs(&mut self, dirs: &[PathBuf]) -> bool {
        // no MODIFY: a long download would fire on every chunk; CLOSE_WRITE arrives when finished
        let mask = WatchMask::CREATE
            | WatchMask::DELETE
            | WatchMask::CLOSE_WRITE
            | WatchMask::MOVED_FROM
            | WatchMask::MOVED_TO
            | WatchMask::DELETE_SELF
            | WatchMask::MOVE_SELF;
        let mut fresh = false;
        for d in dirs {
            let Ok(meta) = fs::metadata(d) else {
                continue;
            };
            if meta.is_dir() && self.watched.insert((meta.dev(), meta.ino())) {
                fresh |= self.ino.watches().add(d, mask).is_ok();
            }
        }
        fresh
    }

    /// Waits until at least one event arrives and coalesces for `debounce_ms`.
    /// Returns `false` if it should exit (fatal error or close).
    pub fn wait_change(&mut self, debounce: Duration) -> bool {
        let mut buf = [0u8; 8192];
        let fd = self.ino.as_raw_fd();

        // 1. Wait for the first event by blocking on poll() over inotify and stdout.
        loop {
            let mut pfds = [
                libc::pollfd {
                    fd,
                    events: libc::POLLIN,
                    revents: 0,
                },
                libc::pollfd {
                    fd: libc::STDOUT_FILENO,
                    events: 0,
                    revents: 0,
                },
            ];
            // SAFETY: valid pfds array of 2 elements.
            let rc = unsafe { libc::poll(pfds.as_mut_ptr(), 2, -1) };
            if rc < 0 {
                if io::Error::last_os_error().kind() == io::ErrorKind::Interrupted {
                    continue;
                }
                return false;
            }
            if (pfds[1].revents & (libc::POLLERR | libc::POLLHUP | libc::POLLNVAL)) != 0 {
                return false;
            }
            if (pfds[0].revents & libc::POLLIN) != 0 {
                let _ = self.ino.read_events(&mut buf);
                break;
            }
        }

        // 2. Coalesce events during `debounce` (resetting if more arrive within the window).
        let mut limit = Instant::now() + debounce;
        loop {
            let now = Instant::now();
            if now >= limit {
                return true;
            }
            let rest_ms = limit.duration_since(now).as_millis().min(i32::MAX as u128) as i32;
            let mut pfds = [
                libc::pollfd {
                    fd,
                    events: libc::POLLIN,
                    revents: 0,
                },
                libc::pollfd {
                    fd: libc::STDOUT_FILENO,
                    events: 0,
                    revents: 0,
                },
            ];
            // SAFETY: valid pfds array of 2 elements.
            let rc = unsafe { libc::poll(pfds.as_mut_ptr(), 2, rest_ms) };
            if rc < 0 {
                if io::Error::last_os_error().kind() == io::ErrorKind::Interrupted {
                    continue;
                }
                return false;
            }
            if (pfds[1].revents & (libc::POLLERR | libc::POLLHUP | libc::POLLNVAL)) != 0 {
                return false;
            }
            if rc == 0 {
                return true;
            }
            if (pfds[0].revents & libc::POLLIN) != 0 {
                let _ = self.ino.read_events(&mut buf);
                limit = Instant::now() + debounce;
            }
        }
    }
}

/// Converts a calendar date (with optional `±HH:MM` timezone or local) to Unix ms.
pub(crate) fn date_to_ms(
    year: i32,
    month: i32,
    day: i32,
    hour: i32,
    min: i32,
    seg: i32,
    offset_zone: Option<&str>,
) -> Option<i64> {
    if !(1970..=2100).contains(&year)
        || !(1..=12).contains(&month)
        || !(1..=31).contains(&day)
        || !(0..=23).contains(&hour)
        || !(0..=59).contains(&min)
        || !(0..=59).contains(&seg)
    {
        return None;
    }
    let tz = match offset_zone.map(str::trim).filter(|s| !s.is_empty()) {
        Some(off) => glib::TimeZone::new(Some(off)),
        None => glib::TimeZone::local(),
    };
    let dt = glib::DateTime::new(&tz, year, month, day, hour, min, f64::from(seg)).ok()?;
    Some(dt.to_unix() * 1000)
}

/// Hexadecimal MD5 hash for cache keys.
pub(crate) fn md5_hex(data: &[u8]) -> String {
    format!("{:x}", md5::compute(data))
}
