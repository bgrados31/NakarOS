//! How busy the computer is: processor, memory and the temperature of the processor. Measured every two seconds and only while
//! somebody is subscribed; otherwise there is not even a thread.
use super::Topic;
use serde_json::{Value as Json, json};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::Duration,
};

const EVERY: Duration = Duration::from_secs(2);

#[derive(Default, Clone)]
pub(super) struct Load {
    pub(super) topic: Topic,
    on: Arc<AtomicBool>,
}
impl Load {
    /// Someone is about to look: starts measuring, unless it is doing so already.
    pub(super) fn wake(&self) {
        if self.on.swap(true, Ordering::SeqCst) {
            return;
        }
        let me = self.clone();
        thread::spawn(move || {
            let mut meter = Meter::new(PathBuf::from("/"));
            meter.sample();
            // The first reading needs two moments to compare
            thread::sleep(Duration::from_millis(200));
            loop {
                me.topic.publish(meter.sample());
                thread::sleep(EVERY);
                if me.topic.0.lock().unwrap().1.is_empty() {
                    me.on.store(false, Ordering::SeqCst);
                    // Somebody may have come just now, thinking it was still measuring
                    if me.topic.0.lock().unwrap().1.is_empty() || me.on.swap(true, Ordering::SeqCst)
                    {
                        return;
                    }
                }
            }
        });
    }
}

struct Meter {
    root: PathBuf,
    before: (u64, u64),
    sensor: Option<PathBuf>,
}
impl Meter {
    fn new(root: PathBuf) -> Self {
        let sensor = sensor(&root);
        Self {
            root,
            before: (0, 0),
            sensor,
        }
    }
    fn sample(&mut self) -> Json {
        let read = |p: &str| fs::read_to_string(self.root.join(p)).unwrap_or_default();
        let now = processor(&read("proc/stat"));
        let (all, idle) = (
            now.0.saturating_sub(self.before.0),
            now.1.saturating_sub(self.before.1),
        );
        self.before = now;
        let cpu = if all > 0 {
            1.0 - idle.min(all) as f64 / all as f64
        } else {
            0.0
        };
        let degrees = self
            .sensor
            .as_ref()
            .and_then(|p| fs::read_to_string(p).ok())
            .and_then(|s| s.trim().parse::<f64>().ok())
            .map_or(0, |m| (m / 1000.0).round() as i64);
        json!({"present": now.0 > 0, "cpu": percent(cpu), "memory": percent(memory(&read("proc/meminfo"))), "temperature": degrees})
    }
}
/// Whole hundredths: a change nobody can see does not repaint anything
fn percent(v: f64) -> f64 {
    (v.clamp(0.0, 1.0) * 100.0).round() / 100.0
}
/// All the time of the processor, and the part of it doing nothing
fn processor(stat: &str) -> (u64, u64) {
    let times: Vec<u64> = stat
        .lines()
        .next()
        .unwrap_or("")
        .split_whitespace()
        .skip(1)
        .filter_map(|n| n.parse().ok())
        .collect();
    if times.len() < 5 {
        return (0, 0);
    }
    // The last two (guests) are already counted in the first ones
    (times.iter().take(8).sum(), times[3] + times[4])
}
fn memory(info: &str) -> f64 {
    let field = |name: &str| {
        info.lines()
            .find_map(|l| l.strip_prefix(name))
            .and_then(|l| l.split_whitespace().next())
            .and_then(|n| n.parse::<f64>().ok())
            .unwrap_or(0.0)
    };
    let total = field("MemTotal:");
    if total > 0.0 {
        1.0 - field("MemAvailable:") / total
    } else {
        0.0
    }
}
/// The sensor of the processor: its number changes from one start to the next, and asking all of them could wake a sleeping card.
pub(super) fn sensor(root: &Path) -> Option<PathBuf> {
    let named = |dir: &str, file: &str, names: &[&str]| {
        fs::read_dir(root.join(dir))
            .ok()?
            .flatten()
            .map(|e| e.path())
            .find(|p| fs::read_to_string(p.join(file)).is_ok_and(|n| names.contains(&n.trim())))
    };
    named(
        "sys/class/hwmon",
        "name",
        &["k10temp", "coretemp", "zenpower", "cpu_thermal"],
    )
    .map(|p| p.join("temp1_input"))
    .or_else(|| {
        named(
            "sys/class/thermal",
            "type",
            &["x86_pkg_temp", "cpu-thermal", "acpitz"],
        )
        .map(|p| p.join("temp"))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn says_how_busy_it_is_between_two_moments() {
        let root = std::env::temp_dir().join(format!("nakar-load-{}", std::process::id()));
        for (file, text) in [
            ("proc/stat", "cpu  100 0 100 800 0 0 0 0 50 0\ncpu0 1 1\n"),
            (
                "proc/meminfo",
                "MemTotal: 1000 kB\nMemFree: 1 kB\nMemAvailable: 250 kB\n",
            ),
            ("sys/class/hwmon/hwmon0/name", "amdgpu\n"),
            ("sys/class/hwmon/hwmon0/temp1_input", "90000\n"),
            ("sys/class/hwmon/hwmon3/name", "k10temp\n"),
            ("sys/class/hwmon/hwmon3/temp1_input", "48600\n"),
        ] {
            let p = root.join(file);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, text).unwrap();
        }
        let mut meter = Meter::new(root.clone());
        meter.sample();
        fs::write(root.join("proc/stat"), "cpu  130 0 100 870 0 0 0 0 60 0\n").unwrap();
        assert_eq!(
            meter.sample(),
            json!({"present": true, "cpu": 0.3, "memory": 0.75, "temperature": 49})
        );
        let _ = fs::remove_dir_all(root);
    }
    #[test]
    fn a_computer_that_says_nothing_is_not_an_error() {
        let mut meter = Meter::new(PathBuf::from("/nonexistent"));
        assert_eq!(meter.sample()["present"], false);
        assert_eq!(meter.sample()["temperature"], 0);
    }
}
