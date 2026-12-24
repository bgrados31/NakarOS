//! Watcher `keys` (replaces `lock-watch.py`).
//!
//! Prints `caps <0|1>` or `num <0|1>` on every real Caps Lock or
//! Num Lock press for `Alerts.qml`.
//!
//! Note on compositors (Hyprland / KWin):
//! - Key reading does not call Hyprland: it reads `/dev/input/event*` directly
//!   with standard `evdev` ioctls (skipping RustDesk / uinput virtual keyboards)
//!   and waits for events with `poll()`, rescanning devices at most every 5 s.
//! - The part assuming compositor feedback is isolated in `wait_led()`:
//!   queries `/sys/class/leds/*::{capslock,numlock}/brightness` up to 400 ms after
//!   the press to reflect the state updated by the active compositor
//!   (previously Hyprland; in NakarOS, KWin).

use std::collections::HashMap;
use std::env;
use std::ffi::CString;
use std::fs;
use std::io::{self, Write};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

const EV_KEY: u16 = 1;
const KEY_CAPSLOCK: u16 = 58;
const KEY_NUMLOCK: u16 = 69;

const LED_WAIT: Duration = Duration::from_millis(400);
const LED_POLL: Duration = Duration::from_millis(10);
const RESCAN: Duration = Duration::from_secs(5);

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct InputEvent {
    tv_sec: libc::c_long,
    tv_usec: libc::c_long,
    type_: u16,
    code: u16,
    value: i32,
}

const fn ioc_read(kind: u8, nr: u8, size: usize) -> libc::c_ulong {
    ((2u64 << 30) | ((size as u64) << 16) | ((kind as u64) << 8) | (nr as u64)) as libc::c_ulong
}

const EVIOCGNAME_256: libc::c_ulong = ioc_read(b'E', 0x06, 256);
const EVIOCGBIT_KEY_96: libc::c_ulong = ioc_read(b'E', 0x20 + EV_KEY as u8, 96);

struct ConfigKeys {
    dir_dev: PathBuf,
    dir_leds: PathBuf,
    fake_mode: bool,
}

impl ConfigKeys {
    fn from_environment() -> Self {
        let dir_dev_env = env::var_os("NAKAR_KEYS_DEV").filter(|v| !v.is_empty());
        let dir_leds_env = env::var_os("NAKAR_KEYS_LEDS").filter(|v| !v.is_empty());
        Self {
            fake_mode: dir_dev_env.is_some(),
            dir_dev: dir_dev_env
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("/dev/input")),
            dir_leds: dir_leds_env
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("/sys/class/leds")),
        }
    }
}

pub fn main(_args: &[String]) -> i32 {
    if !crate::die_with_parent() {
        return 0;
    }

    let cfg = ConfigKeys::from_environment();
    let mut opened: HashMap<PathBuf, OwnedFd> = HashMap::new();
    let mut last_scan: Option<Instant> = None;
    let mut out = io::stdout().lock();

    loop {
        if last_scan.is_none_or(|t| t.elapsed() >= RESCAN) {
            last_scan = Some(Instant::now());
            for path in search_keyboards(&cfg) {
                if opened.contains_key(&path) {
                    continue;
                }
                if let Some(fd) = open_nonblocking(&path) {
                    opened.insert(path, fd);
                }
            }
        }

        if opened.is_empty() {
            thread::sleep(RESCAN);
            continue;
        }

        let paths_fds: Vec<(PathBuf, libc::c_int)> = opened
            .iter()
            .map(|(p, fd)| (p.clone(), fd.as_raw_fd()))
            .collect();
        let mut pfds: Vec<libc::pollfd> = paths_fds
            .iter()
            .map(|(_, fd)| libc::pollfd {
                fd: *fd,
                events: libc::POLLIN,
                revents: 0,
            })
            .collect();

        // SAFETY: pfds has a valid length and timeout in milliseconds.
        let rc = unsafe {
            libc::poll(
                pfds.as_mut_ptr(),
                pfds.len() as libc::nfds_t,
                RESCAN.as_millis() as libc::c_int,
            )
        };
        if rc < 0 {
            let err = io::Error::last_os_error();
            if err.kind() == io::ErrorKind::Interrupted {
                continue;
            }
            return 0;
        }

        let mut close: Vec<PathBuf> = Vec::new();
        for (idx, pfd) in pfds.iter().enumerate() {
            if (pfd.revents & (libc::POLLERR | libc::POLLNVAL)) != 0 {
                close.push(paths_fds[idx].0.clone());
                continue;
            }
            if (pfd.revents & libc::POLLIN) == 0 {
                continue;
            }
            let polled = read_events(pfd.fd);
            for ev in polled {
                if ev.type_ == EV_KEY && ev.value == 1 {
                    let key = match ev.code {
                        KEY_CAPSLOCK => Some(("caps", "capslock")),
                        KEY_NUMLOCK => Some(("num", "numlock")),
                        _ => None,
                    };
                    if let Some((name, led)) = key {
                        let before = led_lit(&cfg.dir_leds, led);
                        let state = wait_led(&cfg.dir_leds, led, before);
                        if writeln!(out, "{name} {state}").is_err() || out.flush().is_err() {
                            return 0;
                        }
                    }
                }
            }
        }

        for path in close {
            opened.remove(&path);
        }
        opened.retain(|path, _| path.exists());
    }
}

/// Compositor-coupled part: waits up to `LED_WAIT` for the compositor
/// (Hyprland / KWin) to update `/sys/class/leds/*::<led>/brightness`.
fn wait_led(dir_leds: &Path, led: &str, before: u8) -> u8 {
    let limit = Instant::now() + LED_WAIT;
    while Instant::now() < limit {
        let now = led_lit(dir_leds, led);
        if now != before {
            return now;
        }
        thread::sleep(LED_POLL);
    }
    led_lit(dir_leds, led)
}

fn led_lit(dir_leds: &Path, led: &str) -> u8 {
    let suffix = format!("::{led}");
    let Ok(inputs) = fs::read_dir(dir_leds) else {
        return 0;
    };
    for input in inputs.flatten() {
        let name = input.file_name().to_string_lossy().into_owned();
        if !name.ends_with(&suffix) {
            continue;
        }
        if let Ok(text) = fs::read_to_string(input.path().join("brightness"))
            && text.trim().parse::<i32>().unwrap_or(0) > 0
        {
            return 1;
        }
    }
    0
}

fn search_keyboards(cfg: &ConfigKeys) -> Vec<PathBuf> {
    if cfg.fake_mode {
        // Optional counter to verify that typing does not force continuous rescans.
        if let Ok(mut f) = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(cfg.dir_dev.join("scans"))
        {
            let _ = writeln!(f, "x");
        }
    }

    let Ok(inputs) = fs::read_dir(&cfg.dir_dev) else {
        return Vec::new();
    };
    let mut candidates: Vec<PathBuf> = inputs
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.file_name().and_then(|n| n.to_str()).is_some_and(|n| {
                n.starts_with("event")
                    && n["event".len()..].bytes().all(|b| b.is_ascii_digit())
                    && n.len() > "event".len()
            })
        })
        .collect();
    candidates.sort();

    let mut out = Vec::new();
    for path in candidates {
        if is_valid_keyboard(&path, cfg.fake_mode) {
            out.push(path);
        }
    }
    out
}

fn is_valid_keyboard(path: &Path, fake_mode: bool) -> bool {
    if fake_mode {
        let name = fs::read_to_string(format!("{}.name", path.display()))
            .unwrap_or_else(|_| "Teclado QA".to_string()) // untranslated
            .to_ascii_lowercase();
        return !name.contains("rustdesk") && !name.contains("uinput");
    }

    let Some(fd) = open_nonblocking(path) else {
        return false;
    };
    let mut name_buf = [0u8; 256];
    // SAFETY: EVIOCGNAME writes at most 256 bytes into name_buf.
    let rc_name =
        unsafe { libc::ioctl(fd.as_raw_fd(), EVIOCGNAME_256 as _, name_buf.as_mut_ptr()) };
    if rc_name >= 0 {
        let end = name_buf
            .iter()
            .position(|&b| b == 0)
            .unwrap_or(name_buf.len());
        let name = String::from_utf8_lossy(&name_buf[..end]).to_ascii_lowercase();
        if name.contains("rustdesk") || name.contains("uinput") {
            return false;
        }
    }

    let mut bits = [0u8; 96];
    // SAFETY: EVIOCGBIT(EV_KEY, 96) writes at most 96 bytes into bits.
    let rc_bits = unsafe { libc::ioctl(fd.as_raw_fd(), EVIOCGBIT_KEY_96 as _, bits.as_mut_ptr()) };
    if rc_bits < 0 {
        return false;
    }
    has_key(&bits, KEY_CAPSLOCK) || has_key(&bits, KEY_NUMLOCK)
}

fn has_key(bits: &[u8], code: u16) -> bool {
    let idx = (code / 8) as usize;
    let mask = 1u8 << (code % 8);
    bits.get(idx).is_some_and(|&b| (b & mask) != 0)
}

fn open_nonblocking(path: &Path) -> Option<OwnedFd> {
    let c_path = CString::new(path.as_os_str().as_encoded_bytes()).ok()?;
    // SAFETY: non-blocking read-only open with O_CLOEXEC.
    let fd = unsafe {
        libc::open(
            c_path.as_ptr(),
            libc::O_RDONLY | libc::O_NONBLOCK | libc::O_CLOEXEC,
        )
    };
    if fd < 0 {
        None
    } else {
        // SAFETY: freshly opened and valid fd.
        Some(unsafe { OwnedFd::from_raw_fd(fd) })
    }
}

fn read_events(fd: libc::c_int) -> Vec<InputEvent> {
    let mut out = Vec::new();
    let size = std::mem::size_of::<InputEvent>();
    let mut buf = [0u8; 64 * std::mem::size_of::<InputEvent>()];
    loop {
        // SAFETY: reading from an open descriptor into a valid buffer.
        let n = unsafe { libc::read(fd, buf.as_mut_ptr().cast::<libc::c_void>(), buf.len()) };
        if n <= 0 {
            break;
        }
        let usable = (n as usize / size) * size;
        for block in buf[..usable].chunks_exact(size) {
            // SAFETY: InputEvent is POD #[repr(C)] and block is exactly `size` bytes.
            let ev = unsafe { std::ptr::read_unaligned(block.as_ptr().cast::<InputEvent>()) };
            out.push(ev);
        }
        if (n as usize) < buf.len() {
            break;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_key_and_led_bits() {
        let mut bits = [0u8; 96];
        bits[(KEY_CAPSLOCK / 8) as usize] |= 1 << (KEY_CAPSLOCK % 8);
        assert!(has_key(&bits, KEY_CAPSLOCK));
        assert!(!has_key(&bits, KEY_NUMLOCK));

        let tmp = env::temp_dir().join(format!("nakar-leds-{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(tmp.join("input3::capslock")).expect("dir led");
        fs::write(tmp.join("input3::capslock/brightness"), "1\n").expect("led");
        assert_eq!(led_lit(&tmp, "capslock"), 1);
        assert_eq!(led_lit(&tmp, "numlock"), 0);
        let _ = fs::remove_dir_all(&tmp);
    }
}
