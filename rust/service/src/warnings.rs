//! What is worth warning about and nothing announces by itself: a processor that stays too hot and a disk running out of space.
//! Looked at every half minute, and only while somebody is subscribed.
use super::Topic;
use serde_json::{Value as Json, json};
use std::{
    ffi::CString,
    fs, mem,
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::Duration,
};

const EVERY: Duration = Duration::from_secs(30);
/// Two readings in a row this hot: the processor is slowing itself down. It is over when it cools to `COOL`.
const HOT: i64 = 95;
const COOL: i64 = 85;
/// Out of how many readings the disks are looked at: every quarter of an hour
const DISKS: u32 = 30;

#[derive(Default, Clone)]
pub(super) struct Warnings {
    pub(super) topic: Topic,
    on: Arc<AtomicBool>,
}
impl Warnings {
    pub(super) fn wake(&self) {
        if self.on.swap(true, Ordering::SeqCst) {
            return;
        }
        let me = self.clone();
        thread::spawn(move || {
            let sensor = nakar_settings::sensor(&PathBuf::from("/"));
            let (mut heat, mut disks, mut turn) = (Heat::default(), Vec::new(), 0u32);
            loop {
                let degrees = sensor
                    .as_ref()
                    .and_then(|p| fs::read_to_string(p).ok())
                    .and_then(|s| s.trim().parse::<i64>().ok())
                    .map_or(0, |m| m / 1000);
                if turn.is_multiple_of(DISKS) {
                    disks = measure(&["/", "/home"], &disks);
                }
                turn = turn.wrapping_add(1);
                let list: Vec<Json> = disks
                    .iter()
                    .filter(|d| d.level > 0)
                    .map(Disk::tell)
                    .collect();
                me.topic
                    .publish(json!({"present": true, "hot": heat.sample(degrees), "disks": list}));
                thread::sleep(EVERY);
                if me.topic.0.lock().unwrap().1.is_empty() {
                    me.on.store(false, Ordering::SeqCst);
                    // Somebody may have come just now, thinking it was still looking
                    if me.topic.0.lock().unwrap().1.is_empty() || me.on.swap(true, Ordering::SeqCst)
                    {
                        return;
                    }
                }
            }
        });
    }
}

#[derive(Default)]
struct Heat {
    seen: bool,
    told: i64,
}
impl Heat {
    /// The degrees it had when it was noticed, until it cools down; 0 if there is nothing to say
    fn sample(&mut self, degrees: i64) -> i64 {
        if degrees >= HOT {
            if self.seen && self.told == 0 {
                self.told = degrees;
            }
            self.seen = true;
        } else {
            self.seen = false;
            if degrees < COOL {
                self.told = 0;
            }
        }
        self.told
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Disk {
    path: String,
    id: u64,
    free: u64,
    size: u64,
    /// 10 or 5: less than that much is free, in hundredths; 0, plenty
    level: u8,
}
impl Disk {
    fn tell(&self) -> Json {
        json!({"path": self.path, "free": self.free, "size": self.size, "level": self.level})
    }
}
/// It gets worse at once, but it is over only with 15 % free, so that it does not come and go
fn level(free: u64, size: u64, before: u8) -> u8 {
    let part = free as f64 * 100.0 / size.max(1) as f64;
    match part {
        p if p < 5.0 => 5,
        p if p < 10.0 && before != 5 => 10,
        p if p <= 15.0 => before,
        _ => 0,
    }
}
fn measure(paths: &[&str], before: &[Disk]) -> Vec<Disk> {
    let mut out: Vec<Disk> = Vec::new();
    for path in paths {
        let Some((id, free, size)) = space(path) else {
            continue;
        };
        // Two folders of the same disk are told once
        if size == 0
            || out
                .iter()
                .any(|d| d.id == id || (d.free, d.size) == (free, size))
        {
            continue;
        }
        let was = before.iter().find(|d| d.path == *path);
        let now = level(free, size, was.map_or(0, |d| d.level));
        // While nothing changes it says the same numbers: a warning is not a meter
        match was {
            Some(d) if d.level == now && now > 0 => out.push(d.clone()),
            _ => out.push(Disk {
                path: (*path).into(),
                id,
                free,
                size,
                level: now,
            }),
        }
    }
    out
}
fn space(path: &str) -> Option<(u64, u64, u64)> {
    let path = CString::new(path).ok()?;
    // SAFETY: a plain structure that the system fills in; the path ends in zero.
    unsafe {
        let mut s: libc::statvfs = mem::zeroed();
        (libc::statvfs(path.as_ptr(), &mut s) == 0)
            .then(|| (s.f_fsid, s.f_bavail * s.f_frsize, s.f_blocks * s.f_frsize))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heat_is_told_when_it_lasts_and_until_it_cools() {
        let mut h = Heat::default();
        let said: Vec<i64> = [96, 80, 97, 98, 99, 90, 84, 96]
            .iter()
            .map(|d| h.sample(*d))
            .collect();
        assert_eq!(said, [0, 0, 0, 98, 98, 98, 0, 0]);
    }
    #[test]
    fn a_disk_is_told_at_ten_and_five_and_over_at_fifteen() {
        let mut before = 0;
        let said: Vec<u8> = [20, 12, 9, 12, 4, 8, 14, 16, 12]
            .iter()
            .map(|p| {
                before = level(*p, 100, before);
                before
            })
            .collect();
        assert_eq!(said, [0, 0, 10, 10, 5, 5, 5, 0, 0]);
    }
    #[test]
    fn the_same_disk_is_not_told_twice() {
        assert_eq!(measure(&["/", "/", "/nonexistent"], &[]).len(), 1);
    }
}
