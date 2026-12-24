//! Watcher `exits` (replaces `kills.py`): which window closed and how its process ended.
//!
//! `kills.py` queried Hyprland. Here windows arrive on stdin, one JSON line per
//! event with the same names and data: `{"ev":"closewindow","data":"a1","clients":[...],"monitors":[...]}`.
//! `clients` accompanies `start` and `openwindow`; `monitors`, `closewindow`. Output matches `kills.py`.
//! Does not poll on a timer: sleeps on stdin and one pidfd per process.

use std::collections::{HashMap, HashSet};
use std::io::{self, Write};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd, RawFd};
use std::rc::Rc;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

const PIDFD_INFO_EXIT: u64 = 1 << 3;
/// `_IOWR(PIDFS_IOCTL_MAGIC, 11, struct pidfd_info v0)`, Linux 6.15 or later.
const PIDFD_GET_INFO: u64 = (3 << 30) | (64 << 16) | (0xFF << 8) | 11;
const FATALES: [i32; 8] = [
    libc::SIGSEGV,
    libc::SIGABRT,
    libc::SIGBUS,
    libc::SIGILL,
    libc::SIGFPE,
    libc::SIGTRAP,
    libc::SIGSYS,
    libc::SIGKILL,
];
const FROM_SYSTEM: [&str; 5] = [
    "xdg-desktop-portal",
    "polkit",
    "zenity",
    "org.kde.polkit",
    "pinentry",
];
/// How long a process may take to exit after its window closes (a crash ends with it).
const DELAY: Duration = Duration::from_millis(150);
/// An exited process has an exit code once its parent reaps it.
const COLLECTED: Duration = Duration::from_millis(300);
/// One crash per process, even if it had multiple windows.
const ONE_FALL: Duration = Duration::from_secs(5);

struct Window {
    family: String,
    title: String,
    pid: i32,
    desktop: i64,
    desktop_name: String,
    floating: bool,
    screen: String,
    order: u64,
    process: Option<Rc<OwnedFd>>,
}

struct Pending {
    occurrence: Value,
    pid: i32,
    process: Rc<OwnedFd>,
    upto: Instant,
    finished: Option<Instant>,
}

#[derive(Default)]
struct Watcher {
    windows: HashMap<String, Window>,
    /// Addresses, most recently used first.
    focus: Vec<String>,
    pendings: Vec<Pending>,
    falls: HashMap<i32, Instant>,
    previews: u64,
}

pub fn main(_args: &[String]) -> i32 {
    if !crate::die_with_parent() {
        return 0;
    }
    match Watcher::default().execute() {
        Ok(()) => 0,
        Err(_) => 1,
    }
}

fn address(text: &str) -> String {
    let t = text.to_lowercase();
    t.strip_prefix("0x").map(str::to_owned).unwrap_or(t)
}

fn text(v: &Value, key: &str) -> String {
    v[key].as_str().unwrap_or_default().to_owned()
}

fn open_pidfd(pid: i32) -> Option<Rc<OwnedFd>> {
    // SAFETY: pidfd_open returns a new descriptor that becomes ours.
    unsafe {
        let fd = libc::syscall(libc::SYS_pidfd_open, pid, 0) as RawFd;
        (fd >= 0).then(|| Rc::new(OwnedFd::from_raw_fd(fd)))
    }
}

/// Process exit status once it has terminated and been reaped by its parent.
fn output_state(fd: &OwnedFd) -> Option<i32> {
    let mut info = [0u64; 8];
    info[0] = PIDFD_INFO_EXIT;
    // SAFETY: the kernel writes at most the 64 bytes declared by the request.
    let r = unsafe { libc::ioctl(fd.as_raw_fd(), PIDFD_GET_INFO as _, info.as_mut_ptr()) };
    (r == 0 && info[0] & PIDFD_INFO_EXIT != 0).then_some((info[7] >> 32) as u32 as i32)
}

/// Waits for any descriptor to have data. `None` sleeps indefinitely.
fn wait(fds: &[RawFd], limit: Option<Duration>) -> io::Result<Vec<bool>> {
    let mut list: Vec<libc::pollfd> = fds
        .iter()
        .map(|&fd| libc::pollfd {
            fd,
            events: libc::POLLIN,
            revents: 0,
        })
        .collect();
    // Round up so we do not wake up just before the deadline.
    let ms = limit.map_or(-1, |d| d.as_micros().div_ceil(1000) as i32);
    // SAFETY: `list` lives for the entire call.
    let r = unsafe { libc::poll(list.as_mut_ptr(), list.len() as _, ms) };
    if r < 0 {
        let e = io::Error::last_os_error();
        if e.kind() != io::ErrorKind::Interrupted {
            return Err(e);
        }
    }
    Ok(list.iter().map(|p| r > 0 && p.revents != 0).collect())
}

impl Watcher {
    fn learn(&mut self, clients: &Value) {
        let mut fresh: Vec<(i64, String)> = Vec::new();
        for c in clients.as_array().into_iter().flatten() {
            let a = address(c["address"].as_str().unwrap_or_default());
            if a.is_empty() || self.windows.contains_key(&a) || c["mapped"] == false {
                continue;
            }
            self.previews += 1;
            let pid = c["pid"].as_i64().unwrap_or(0) as i32;
            let mut family = text(c, "class");
            if family.is_empty() {
                family = text(c, "initialClass");
            }
            let process = (pid > 0)
                .then(|| {
                    self.windows
                        .values()
                        .find(|v| v.pid == pid)
                        .and_then(|v| v.process.clone())
                        .or_else(|| open_pidfd(pid))
                })
                .flatten();
            self.windows.insert(
                a.clone(),
                Window {
                    family,
                    title: text(c, "title"),
                    pid,
                    desktop: c["workspace"]["id"].as_i64().unwrap_or(0),
                    desktop_name: text(&c["workspace"], "name"),
                    floating: c["floating"] == true,
                    screen: text(c, "screen"),
                    order: self.previews,
                    process,
                },
            );
            fresh.push((c["focusHistoryID"].as_i64().unwrap_or(1 << 30), a));
        }
        fresh.sort_by_key(|n| n.0);
        for (history, a) in fresh {
            if self.focus.contains(&a) {
                continue;
            }
            if history == 0 {
                self.focus.insert(0, a);
            } else {
                self.focus.push(a);
            }
        }
    }

    fn leaves(&mut self, a: &str, monitors: &Value) -> io::Result<()> {
        let window = self.windows.remove(a);
        let mut ahead = Vec::new();
        if let Some(i) = self.focus.iter().position(|f| f == a) {
            ahead = self.focus[..i].to_vec();
            self.focus.remove(i);
        }
        let Some(w) = window else { return Ok(()) };
        // A dialog floats over another window of its app that stays open.
        let dialog = w.floating
            && self
                .windows
                .values()
                .any(|o| o.pid == w.pid && (!o.floating || o.order < w.order));
        let family = w.family.to_lowercase();
        if (w.family.is_empty() && w.title.is_empty())
            || dialog
            || FROM_SYSTEM.iter().any(|s| family.starts_with(s))
        {
            return Ok(());
        }
        let (screen, hidden) = at(&w, monitors);
        let ahead: Vec<Value> = ahead
            .iter()
            .filter_map(|b| self.windows.get(b))
            .filter(|o| o.desktop > 0 || o.desktop_name.starts_with("special:scratch"))
            .map(|o| json!({"cls": o.family, "title": o.title}))
            .collect();
        let occurrence = json!({"t": "close", "cls": w.family, "title": w.title, "mon": screen,
            "unseen": hidden, "sig": 0, "ahead": ahead});
        match w.process {
            None => count(&occurrence),
            Some(process) => {
                self.pendings.push(Pending {
                    occurrence,
                    pid: w.pid,
                    process,
                    upto: Instant::now() + DELAY,
                    finished: None,
                });
                Ok(())
            }
        }
    }

    /// Counts closures whose process has already exited (crashed or not) or is still alive past the timeout.
    fn resolve(&mut self) -> io::Result<()> {
        let now = Instant::now();
        for mut p in std::mem::take(&mut self.pendings) {
            if p.finished.is_none() && wait(&[p.process.as_raw_fd()], Some(Duration::ZERO))?[0] {
                p.finished = Some(now);
            }
            let state = p.finished.and_then(|_| output_state(&p.process));
            let missing = match (state, p.finished) {
                (Some(_), _) => false,
                (None, Some(t)) => now - t < COLLECTED,
                (None, None) => now < p.upto,
            };
            if missing {
                self.pendings.push(p);
                continue;
            }
            let signal = state.map_or(0, |e| e & 0x7F);
            if FATALES.contains(&signal) {
                let repeated = self.falls.get(&p.pid).is_some_and(|t| now - *t < ONE_FALL);
                if repeated {
                    continue;
                }
                self.falls.insert(p.pid, now);
                p.occurrence["t"] = "crash".into();
                p.occurrence["sig"] = signal.into();
            }
            count(&p.occurrence)?;
        }
        self.falls.retain(|_, t| now - *t < ONE_FALL);
        Ok(())
    }

    fn occurrence(&mut self, line: &[u8]) -> io::Result<()> {
        let Ok(s) = serde_json::from_slice::<Value>(line) else {
            return Ok(());
        };
        let data = s["data"].as_str().unwrap_or_default();
        let (a, rest) = data.split_once(',').unwrap_or((data, ""));
        let a = address(a);
        match s["ev"].as_str().unwrap_or_default() {
            "start" | "openwindow" => self.learn(&s["clients"]),
            "closewindow" => self.leaves(&a, &s["monitors"])?,
            "activewindowv2" if self.windows.contains_key(&a) => {
                self.focus.retain(|f| *f != a);
                self.focus.insert(0, a);
            }
            other => {
                let Some(w) = self.windows.get_mut(&a) else {
                    return Ok(());
                };
                match other {
                    "movewindowv2" => {
                        let (id, name) = rest.split_once(',').unwrap_or((rest, ""));
                        w.desktop = id.parse().unwrap_or(0);
                        w.desktop_name = name.to_owned();
                    }
                    "windowtitlev2" => w.title = rest.to_owned(),
                    "changefloatingmode" => w.floating = rest.trim() == "1",
                    "screen" => w.screen = rest.to_owned(),
                    _ => {}
                }
            }
        }
        Ok(())
    }

    fn execute(&mut self) -> io::Result<()> {
        let mut queue: Vec<u8> = Vec::new();
        let mut chunk = [0u8; 65536];
        loop {
            let now = Instant::now();
            let mut fds = vec![libc::STDIN_FILENO];
            let mut limit: Option<Duration> = None;
            for p in &self.pendings {
                // Exited but not reaped: the pidfd is already ready, so we can only check again.
                let deadline = match p.finished {
                    Some(t) => (t + COLLECTED)
                        .saturating_duration_since(now)
                        .min(Duration::from_millis(20)),
                    None => {
                        fds.push(p.process.as_raw_fd());
                        p.upto.saturating_duration_since(now)
                    }
                };
                limit = Some(limit.map_or(deadline, |l| l.min(deadline)));
            }
            if wait(&fds, limit)?[0] {
                // SAFETY: the buffer is ours and bounded to its size.
                let n = unsafe {
                    libc::read(libc::STDIN_FILENO, chunk.as_mut_ptr().cast(), chunk.len())
                };
                if n == 0 {
                    return Ok(());
                }
                if n < 0 {
                    let e = io::Error::last_os_error();
                    if e.kind() == io::ErrorKind::Interrupted {
                        continue;
                    }
                    return Err(e);
                }
                queue.extend_from_slice(&chunk[..n as usize]);
                while let Some(end) = queue.iter().position(|b| *b == b'\n') {
                    let line: Vec<u8> = queue.drain(..=end).collect();
                    self.occurrence(&line)?;
                }
            }
            if !self.pendings.is_empty() {
                self.resolve()?;
            }
        }
    }
}

/// The screen where it was (or the focused one) and whether its desktop was not visible.
fn at(w: &Window, monitors: &Value) -> (String, bool) {
    let mut visible = HashSet::new();
    let (mut name, mut with_focus) = (String::new(), String::new());
    for m in monitors.as_array().into_iter().flatten() {
        let active = m["activeWorkspace"]["id"].as_i64().unwrap_or(0);
        let special = m["specialWorkspace"]["id"].as_i64().unwrap_or(0);
        visible.insert(active);
        if special != 0 {
            visible.insert(special);
        }
        if w.desktop == active || w.desktop == special {
            name = text(m, "name");
        }
        if m["focused"] == true {
            with_focus = text(m, "name");
        }
    }
    let hidden = !visible.contains(&w.desktop);
    // In KWin all screens share desktops: the window's reported screen wins.
    if !hidden && !w.screen.is_empty() {
        name.clone_from(&w.screen);
    }
    (if name.is_empty() { with_focus } else { name }, hidden)
}

fn count(occurrence: &Value) -> io::Result<()> {
    let mut output = io::stdout().lock();
    writeln!(output, "{occurrence}")?;
    output.flush()
}
