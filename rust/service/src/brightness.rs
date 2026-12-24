//! Built-in screen brightness control and watching via sysfs + logind.
use super::*;
use inotify::{Inotify, WatchMask};
use std::{
    ffi::CString,
    fs::File,
    io::{Read, Seek, SeekFrom},
    os::fd::AsRawFd,
    os::unix::ffi::OsStrExt,
    path::Path,
    sync::Condvar,
};
use zbus::zvariant::OwnedObjectPath;

const LOGIN1: &str = "org.freedesktop.login1";
const LOGIN1_PATH: &str = "/org/freedesktop/login1";
const LOGIN1_MGR: &str = "org.freedesktop.login1.Manager";
const LOGIN1_SESSION: &str = "org.freedesktop.login1.Session";
const SESSION_AUTO: &str = "/org/freedesktop/login1/session/auto";
const SYSFS_MAGIC: u64 = 0x6265_6572;

#[derive(Clone)]
struct Backlight {
    name: String,
    dir: PathBuf,
    current_path: PathBuf,
    max: u32,
}

impl Backlight {
    fn read_level(&self) -> Option<f64> {
        let raw: u32 = fs::read_to_string(&self.current_path)
            .ok()?
            .trim()
            .parse()
            .ok()?;
        Some((raw as f64 / self.max as f64).clamp(0.0, 1.0))
    }

    fn min_raw(&self) -> u32 {
        ((self.max as f64 * 0.01).ceil() as u32)
            .max(1)
            .min(self.max)
    }

    fn level_to_raw(&self, level: f64) -> u32 {
        let clamped = level.clamp(0.01, 1.0);
        ((clamped * self.max as f64).round() as u32).clamp(self.min_raw(), self.max)
    }
}

fn backlight_dir() -> PathBuf {
    env::var_os("NAKAR_BACKLIGHT_DIR")
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/sys/class/backlight"))
}

fn find_backlight() -> Option<Backlight> {
    let base = backlight_dir();
    let entries = fs::read_dir(&base).ok()?;
    let mut best: Option<(u8, String, Backlight)> = None;
    for entry in entries.flatten() {
        let dir = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        let Ok(max) = fs::read_to_string(dir.join("max_brightness"))
            .ok()
            .and_then(|s| s.trim().parse::<u32>().ok())
            .ok_or(())
        else {
            continue;
        };
        if max == 0 {
            continue;
        }
        let current_path = if dir.join("actual_brightness").exists() {
            dir.join("actual_brightness")
        } else if dir.join("brightness").exists() {
            dir.join("brightness")
        } else {
            continue;
        };
        let rank = match fs::read_to_string(dir.join("type"))
            .unwrap_or_default()
            .trim()
        {
            "firmware" => 0,
            "platform" => 1,
            "raw" => 2,
            _ => 3,
        };
        let cand = Backlight {
            name: name.clone(),
            dir,
            current_path,
            max,
        };
        let better = match &best {
            None => true,
            Some((r, n, _)) => (rank, &name) < (*r, n),
        };
        if better {
            best = Some((rank, name, cand));
        }
    }
    best.map(|(_, _, b)| b)
}

fn is_sysfs(path: &Path) -> bool {
    let Ok(cpath) = CString::new(path.as_os_str().as_bytes()) else {
        return false;
    };
    let mut stat: libc::statfs = unsafe { std::mem::zeroed() };
    if unsafe { libc::statfs(cpath.as_ptr(), &mut stat) } != 0 {
        return false;
    }
    stat.f_type as u64 == SYSFS_MAGIC
}

fn publish_dev(dev: &Backlight, topic: &Topic) {
    if let Some(level) = dev.read_level() {
        topic.publish(json!({"present": true, "level": level}));
    }
}

fn set_logind(bus: &Connection, name: &str, value: u32) -> Result<()> {
    let session_path: String = Proxy::new(bus, LOGIN1, LOGIN1_PATH, LOGIN1_MGR)
        .and_then(|m| m.call::<_, _, OwnedObjectPath>("GetSessionByPID", &(std::process::id(),)))
        .map(|p| p.to_string())
        .unwrap_or_else(|_| SESSION_AUTO.to_string());
    Proxy::new(bus, LOGIN1, session_path.as_str(), LOGIN1_SESSION)?
        .call::<_, _, ()>("SetBrightness", &("backlight", name, value))?;
    Ok(())
}

pub(super) struct Controller {
    dev: Option<Backlight>,
    has_system: bool,
    pending: Arc<(Mutex<Option<u32>>, Condvar)>,
}

impl Controller {
    pub(super) fn start(system: Option<&Connection>, topic: Topic) -> Self {
        let dev = find_backlight();
        let pending = Arc::new((Mutex::new(None::<u32>), Condvar::new()));
        match &dev {
            None => topic.publish(json!({"present": false, "level": 0.0})),
            Some(d) => {
                publish_dev(d, &topic);
                let watch_dev = d.clone();
                let watch_topic = topic.clone();
                thread::spawn(move || watch_changes(watch_dev, watch_topic));
                if let Some(bus) = system.cloned() {
                    let apply_dev = d.clone();
                    let apply_topic = topic.clone();
                    let apply_pending = pending.clone();
                    thread::spawn(move || apply_loop(bus, apply_dev, apply_topic, apply_pending));
                }
            }
        }
        Self {
            dev,
            has_system: system.is_some(),
            pending,
        }
    }

    pub(super) fn set(&self, a: &Json) -> Result<()> {
        let Some(dev) = &self.dev else {
            return Err(UserError(
                nakar_language::t("No display supports brightness control").into(),
            )
            .into());
        };
        if !self.has_system {
            return Err(UserError(nakar_language::t("System bus is unavailable").into()).into());
        }
        let level = a
            .get("level")
            .and_then(Json::as_f64)
            .filter(|v| v.is_finite())
            .ok_or_else(|| UserError(nakar_language::t("Invalid brightness level").into()))?;
        let raw = dev.level_to_raw(level);
        let (lock, cvar) = &*self.pending;
        *lock.lock().unwrap() = Some(raw);
        cvar.notify_one();
        Ok(())
    }

    pub(super) fn current_level(&self) -> Option<f64> {
        self.dev.as_ref()?.read_level()
    }

    pub(super) fn set_level(&self, level: f64) {
        if let Some(dev) = &self.dev
            && self.has_system
            && level.is_finite()
        {
            let raw = dev.level_to_raw(level);
            let (lock, cvar) = &*self.pending;
            *lock.lock().unwrap() = Some(raw);
            cvar.notify_one();
        }
    }
}

fn apply_loop(
    bus: Connection,
    dev: Backlight,
    topic: Topic,
    pending: Arc<(Mutex<Option<u32>>, Condvar)>,
) {
    let (lock, cvar) = &*pending;
    loop {
        let first = {
            let mut g = lock.lock().unwrap();
            while g.is_none() {
                g = cvar.wait(g).unwrap();
            }
            g.take()
        };
        if first.is_none() {
            continue;
        }
        // Batches bursts while dragging the slider: waits a moment and applies the last value.
        thread::sleep(Duration::from_millis(20));
        let target = lock.lock().unwrap().take().or(first).unwrap();
        let _ = set_logind(&bus, &dev.name, target);
        publish_dev(&dev, &topic);
    }
}

fn watch_changes(dev: Backlight, topic: Topic) {
    if is_sysfs(&dev.current_path) {
        let Ok(mut file) = File::open(&dev.current_path) else {
            return;
        };
        let mut buf = String::new();
        let _ = file.read_to_string(&mut buf);
        let mut pfd = libc::pollfd {
            fd: file.as_raw_fd(),
            events: libc::POLLPRI | libc::POLLERR,
            revents: 0,
        };
        loop {
            let r = unsafe { libc::poll(&mut pfd, 1, -1) };
            if r < 0 {
                let err = io::Error::last_os_error();
                if err.kind() == io::ErrorKind::Interrupted {
                    continue;
                }
                return;
            }
            if pfd.revents & (libc::POLLPRI | libc::POLLERR) != 0 {
                let _ = file.seek(SeekFrom::Start(0));
                buf.clear();
                if file.read_to_string(&mut buf).is_ok()
                    && let Ok(raw) = buf.trim().parse::<u32>()
                {
                    let level = (raw as f64 / dev.max as f64).clamp(0.0, 1.0);
                    topic.publish(json!({"present": true, "level": level}));
                }
            }
        }
    } else {
        // On regular files (tmpfs tests), inotify notifies without periodic polling.
        let Ok(mut watch) = Inotify::init() else {
            return;
        };
        if watch
            .watches()
            .add(
                &dev.dir,
                WatchMask::CLOSE_WRITE | WatchMask::MODIFY | WatchMask::MOVED_TO,
            )
            .is_err()
        {
            return;
        }
        let target_name = dev.current_path.file_name().map(ToOwned::to_owned);
        let mut buf = [0u8; 4096];
        loop {
            let Ok(events) = watch.read_events_blocking(&mut buf) else {
                return;
            };
            if events
                .into_iter()
                .any(|e| e.name.is_none() || e.name.map(ToOwned::to_owned) == target_name)
            {
                publish_dev(&dev, &topic);
            }
        }
    }
}
