//! Reading `/proc`, grouping by application, and protecting essential session processes.
use crate::{
    desktop::{AppIndex, capitalize, clean_binary},
    launch,
    usage::MonitorUsage,
};
use nakar_language::t;
use serde::Serialize;
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    fs,
    path::Path,
    time::Instant,
};

#[derive(Debug, Clone, Serialize)]
pub struct Process {
    pub pid: i32,
    pub name: String,
    pub comm: String,
    pub health: String,
    pub cpu: f64,
    pub mem: u64,
    pub disk_bps: u64,
    pub net_bps: u64,
    pub gpu: f64,
    pub threads: u32,
    /// What started it, and for how many seconds it has been open.
    pub command: String,
    pub open_seg: u64,
    pub uid: u32,
    pub guarded: bool,
    pub reason: String,
    pub without_response: bool,
    pub asking_force: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct GroupApp {
    pub id: String,
    pub name: String,
    pub icon: String,
    pub is_app: bool,
    /// Runs behind the desktop: only shown with "Show system".
    pub internal: bool,
    pub cpu: f64,
    pub mem: u64,
    pub disk_bps: u64,
    pub net_bps: u64,
    pub gpu: f64,
    /// `low`, `normal` or `high`; empty if it has no place of its own where to change it.
    pub priority: String,
    #[serde(skip)]
    pub units: Vec<String>,
    pub amount: usize,
    pub guarded: bool,
    pub reason: String,
    pub without_response: bool,
    pub asking_force: bool,
    pub pids_closable: Vec<i32>,
    pub processes: Vec<Process>,
}

#[derive(Debug)]
struct AntProc {
    ticks: u64,
    io_bytes: u64,
    waiting_d: u8,
}

#[derive(Debug)]
pub struct MonitorProcesses {
    pub index: AppIndex,
    pub mi_uid: u32,
    pub mi_pid: i32,
    page_size: u64,
    ant: HashMap<(i32, u64), AntProc>,
    ant_instant: Option<Instant>,
    /// PIDs we sent SIGTERM to and when, to offer "Force quit" if they are still alive.
    sent_term: HashMap<i32, Instant>,
    usage: MonitorUsage,
    /// Whether the graphics card tells who uses it.
    pub shared_card: bool,
    /// The units of each group, to change its priority.
    pub units: HashMap<String, Vec<String>>,
}

impl MonitorProcesses {
    pub fn new(index: AppIndex, mi_uid: u32, mi_pid: i32) -> Self {
        let ps = unsafe { libc::sysconf(libc::_SC_PAGESIZE) };
        Self {
            index,
            mi_uid,
            mi_pid,
            page_size: if ps > 0 { ps as u64 } else { 4096 },
            ant: HashMap::new(),
            ant_instant: None,
            sent_term: HashMap::new(),
            usage: MonitorUsage::default(),
            shared_card: false,
            units: HashMap::new(),
        }
    }

    pub fn register_term(&mut self, pids: &[i32]) {
        let now = Instant::now();
        for &pid in pids {
            self.sent_term.entry(pid).or_insert(now);
        }
    }

    pub fn clean_term(&mut self, pids: &[i32]) {
        for pid in pids {
            self.sent_term.remove(pid);
        }
    }

    /// Checks whether a real PID can be closed by the current user.
    pub fn protection_reason_pid(&self, root: &Path, pid: i32) -> Option<String> {
        let p = root.join("proc").join(pid.to_string());
        let stat_txt = fs::read_to_string(p.join("stat")).ok()?;
        let stat = parse_stat(&stat_txt)?;
        let (uid, _) = read_status(&p);
        let cmdline = read_cmdline(&p);
        classify_protection(
            pid,
            stat.ppid,
            uid,
            &stat.comm,
            &cmdline,
            self.mi_uid,
            self.mi_pid,
        )
    }

    pub fn sample(&mut self, root: &Path, delta_cpu_total: u64) -> (Vec<GroupApp>, usize) {
        let now = Instant::now();
        let dt = self
            .ant_instant
            .map(|t| now.duration_since(t).as_secs_f64().max(0.1))
            .unwrap_or(0.0);
        self.ant_instant = Some(now);

        let proc_dir = root.join("proc");
        let Ok(rd) = fs::read_dir(&proc_dir) else {
            return (Vec::new(), 0);
        };

        let mut fresh_ant = HashMap::new();
        let mut alive = HashSet::new();
        let mut groups: BTreeMap<String, GroupApp> = BTreeMap::new();
        let mut total_processes = 0usize;
        let lit = fs::read_to_string(root.join("proc/uptime"))
            .ok()
            .and_then(|s| s.split_whitespace().next()?.parse::<f64>().ok())
            .unwrap_or(0.0);
        // Who began each unit: the ones it starts share it, but it is not theirs
        let mut began: HashMap<String, (i32, String)> = HashMap::new();
        let mut mine = Vec::new();

        for e in rd.flatten() {
            let fnm = e.file_name();
            let s = fnm.to_string_lossy();
            let Ok(pid) = s.parse::<i32>() else {
                continue;
            };
            let p = e.path();
            let Ok(stat_txt) = fs::read_to_string(p.join("stat")) else {
                continue;
            };
            let Some(stat) = parse_stat(&stat_txt) else {
                continue;
            };

            total_processes += 1;
            alive.insert(pid);

            let (uid, vm_rss_bytes) = read_status(&p);
            let mem = if vm_rss_bytes > 0 {
                vm_rss_bytes
            } else {
                stat.rss.saturating_mul(self.page_size)
            };
            let cmdline = read_cmdline(&p);
            let io_bytes = read_io(&p);
            let cgroup_app = read_cgroup_app(&p);

            let key_ant = (pid, stat.starttime);
            let ticks = stat.utime.saturating_add(stat.stime);
            let (cpu, disk_bps, waiting_d) = if let Some(prev) = self.ant.get(&key_ant) {
                let d_ticks = ticks.saturating_sub(prev.ticks);
                let cpu = if delta_cpu_total > 0 {
                    (d_ticks as f64 / delta_cpu_total as f64 * 100.0).clamp(0.0, 100.0)
                } else {
                    0.0
                };
                let d_io = io_bytes.saturating_sub(prev.io_bytes);
                let bps = if dt > 0.0 && prev.io_bytes > 0 {
                    (d_io as f64 / dt) as u64
                } else {
                    0
                };
                let d_count = if stat.state == 'D' {
                    prev.waiting_d.saturating_add(1)
                } else {
                    0
                };
                (round_1(cpu), bps, d_count)
            } else {
                (0.0, 0, u8::from(stat.state == 'D'))
            };

            fresh_ant.insert(
                key_ant,
                AntProc {
                    ticks,
                    io_bytes,
                    waiting_d,
                },
            );

            let reason_opt = classify_protection(
                pid,
                stat.ppid,
                uid,
                &stat.comm,
                &cmdline,
                self.mi_uid,
                self.mi_pid,
            );
            let guarded = reason_opt.is_some();
            let reason = reason_opt.unwrap_or_default();

            let asking_force = self
                .sent_term
                .get(&pid)
                .is_some_and(|t0| now.duration_since(*t0).as_secs_f64() >= 2.0);
            let without_response =
                waiting_d >= 2 || stat.state == 'Z' || stat.state == 'T' || asking_force;

            // Group resolution (real app or clean binary)
            let unit = read_unit(&p);
            if uid == self.mi_uid {
                mine.push(pid);
            }
            let mut internal = guarded;
            let (group_key, group_name, group_icon, is_app) =
                if let Some((key, name)) = system_part(&reason) {
                    (format!("system:{key}"), name, String::new(), false)
                } else if let Some(info) =
                    self.index
                        .resolve(&stat.comm, &cmdline, cgroup_app.as_deref())
                {
                    internal = info.hidden && !info.id.starts_with("org.nakar.");
                    (
                        format!("app:{}", info.id.to_ascii_lowercase()),
                        info.name,
                        info.icon,
                        !internal,
                    )
                } else {
                    let bin = cmdline
                        .first()
                        .map(|a| clean_binary(a))
                        .filter(|s| !s.is_empty())
                        .unwrap_or_else(|| clean_binary(&stat.comm));
                    internal |= is_background(root, &unit, stat.ppid);
                    let key = format!("bin:{bin}");
                    let name = if bin.is_empty() {
                        stat.comm.clone()
                    } else {
                        capitalize(&bin)
                    };
                    (key, name, String::new(), false)
                };

            if uid == self.mi_uid
                && !guarded
                && unit.starts_with("app-")
                && let Some(c) = read_cgroup(&p)
            {
                let first = began.entry(c).or_insert((pid, group_key.clone()));
                if pid < first.0 {
                    *first = (pid, group_key.clone());
                }
            }

            let proc_item = Process {
                pid,
                name: process_name(&stat.comm, &cmdline),
                comm: stat.comm.clone(),
                health: state_name(stat.state),
                cpu,
                mem,
                disk_bps,
                net_bps: 0,
                gpu: 0.0,
                threads: stat.threads,
                command: cmdline.join(" ").chars().take(400).collect(),
                open_seg: (lit - stat.starttime as f64 / 100.0).max(0.0) as u64,
                uid,
                guarded,
                reason: reason.clone(),
                without_response,
                asking_force,
            };

            let entry = groups.entry(group_key.clone()).or_insert_with(|| GroupApp {
                id: group_key,
                name: group_name,
                icon: group_icon,
                is_app,
                internal: true,
                cpu: 0.0,
                mem: 0,
                disk_bps: 0,
                net_bps: 0,
                gpu: 0.0,
                priority: String::new(),
                units: Vec::new(),
                amount: 0,
                guarded: true,
                reason: String::new(),
                without_response: false,
                asking_force: false,
                pids_closable: Vec::new(),
                processes: Vec::new(),
            });

            entry.cpu = round_1(entry.cpu + cpu);
            entry.mem = entry.mem.saturating_add(mem);
            entry.disk_bps = entry.disk_bps.saturating_add(disk_bps);
            entry.amount += 1;
            entry.internal &= internal;
            if !guarded {
                entry.guarded = false;
                entry.pids_closable.push(pid);
            } else if entry.reason.is_empty() {
                entry.reason = reason;
            }
            if without_response {
                entry.without_response = true;
            }
            if asking_force {
                entry.asking_force = true;
            }
            entry.processes.push(proc_item);
        }

        // Remove PIDs that have already exited from SIGTERM tracking
        self.sent_term.retain(|pid, _| alive.contains(pid));
        self.ant = fresh_ant;

        for (cgroup, (_, group)) in began {
            if let Some(g) = groups.get_mut(&group) {
                g.units.push(cgroup);
            }
        }
        let (used, shared_card) = self.usage.sample(root, &mine);
        self.shared_card = shared_card;

        let mut list: Vec<GroupApp> = groups.into_values().collect();
        self.units.clear();
        for g in &mut list {
            for p in &mut g.processes {
                if let Some(u) = used.get(&p.pid) {
                    p.net_bps = u.net_bps;
                    p.gpu = u.gpu;
                    g.net_bps = g.net_bps.saturating_add(u.net_bps);
                    g.gpu = round_1((g.gpu + u.gpu).min(100.0));
                }
            }
            if let Some(first) = g.units.first() {
                g.priority = launch::level(root, first).to_owned();
                self.units.insert(g.id.clone(), g.units.clone());
            }
            if !g.guarded {
                g.reason.clear();
            }
            g.processes.sort_by(|a, b| {
                b.cpu
                    .total_cmp(&a.cpu)
                    .then_with(|| b.mem.cmp(&a.mem))
                    .then_with(|| a.pid.cmp(&b.pid))
            });
        }
        (list, total_processes)
    }
}

struct StatProc {
    comm: String,
    state: char,
    ppid: i32,
    utime: u64,
    stime: u64,
    threads: u32,
    starttime: u64,
    rss: u64,
}

fn parse_stat(txt: &str) -> Option<StatProc> {
    let i0 = txt.find('(')?;
    let i1 = txt.rfind(')')?;
    if i1 <= i0 {
        return None;
    }
    let comm = txt[i0 + 1..i1].to_string();
    let rest: Vec<&str> = txt[i1 + 2..].split_whitespace().collect();
    if rest.len() < 22 {
        return None;
    }
    let state = rest[0].chars().next().unwrap_or('S');
    let ppid = rest[1].parse::<i32>().unwrap_or(0);
    let utime = rest[11].parse::<u64>().unwrap_or(0);
    let stime = rest[12].parse::<u64>().unwrap_or(0);
    let threads = rest[17].parse::<u32>().unwrap_or(1);
    let starttime = rest[19].parse::<u64>().unwrap_or(0);
    let rss = rest[21].parse::<i64>().unwrap_or(0).max(0) as u64;
    Some(StatProc {
        comm,
        state,
        ppid,
        utime,
        stime,
        threads,
        starttime,
        rss,
    })
}

/// Bytes in memory of each of these processes, with everything it started.
pub fn memory(root: &Path, pids: &[i32]) -> Vec<(i32, u64)> {
    let mut all: HashMap<i32, (i32, u64)> = HashMap::new();
    for e in fs::read_dir(root.join("proc"))
        .into_iter()
        .flatten()
        .flatten()
    {
        let Some(pid) = e.file_name().to_str().and_then(|n| n.parse().ok()) else {
            continue;
        };
        if let Some(p) = fs::read_to_string(e.path().join("stat"))
            .ok()
            .and_then(|t| parse_stat(&t))
        {
            all.insert(pid, (p.ppid, read_status(&e.path()).1));
        }
    }
    let inside = |mut pid: i32, of: i32| {
        // as deep as there are processes, in case one ends meanwhile and its number comes back
        for _ in 0..all.len() {
            if pid == of {
                return true;
            }
            match all.get(&pid) {
                Some(&(parent, _)) if parent > 1 => pid = parent,
                _ => return false,
            }
        }
        false
    };
    pids.iter()
        .filter(|p| **p > 1)
        .map(|&of| {
            let sum = all
                .iter()
                .filter(|(p, _)| inside(**p, of))
                .map(|(_, (_, m))| m)
                .sum();
            (of, sum)
        })
        .collect()
}

fn read_status(dir: &Path) -> (u32, u64) {
    let Ok(txt) = fs::read_to_string(dir.join("status")) else {
        return (u32::MAX, 0);
    };
    let mut uid = u32::MAX;
    let mut rss = 0u64;
    for l in txt.lines() {
        if let Some(v) = l.strip_prefix("Uid:") {
            uid = v
                .split_whitespace()
                .next()
                .and_then(|s| s.parse::<u32>().ok())
                .unwrap_or(u32::MAX);
        } else if let Some(v) = l.strip_prefix("VmRSS:") {
            let kb = v
                .split_whitespace()
                .next()
                .and_then(|s| s.parse::<u64>().ok())
                .unwrap_or(0);
            rss = kb.saturating_mul(1024);
        }
    }
    (uid, rss)
}

fn read_cmdline(dir: &Path) -> Vec<String> {
    let Ok(bytes) = fs::read(dir.join("cmdline")) else {
        return Vec::new();
    };
    bytes
        .split(|&b| b == 0)
        .filter(|s| !s.is_empty())
        .map(|s| String::from_utf8_lossy(s).into_owned())
        .collect()
}

fn read_io(dir: &Path) -> u64 {
    let Ok(txt) = fs::read_to_string(dir.join("io")) else {
        return 0;
    };
    let mut r = 0u64;
    let mut w = 0u64;
    for l in txt.lines() {
        if let Some(v) = l.strip_prefix("read_bytes:") {
            r = v.trim().parse::<u64>().unwrap_or(0);
        } else if let Some(v) = l.strip_prefix("write_bytes:") {
            w = v.trim().parse::<u64>().unwrap_or(0);
        }
    }
    r.saturating_add(w)
}

fn read_cgroup_app(dir: &Path) -> Option<String> {
    let txt = fs::read_to_string(dir.join("cgroup")).ok()?;
    for l in txt.lines() {
        if let Some(idx) = l.find("/app-") {
            let seg = &l[idx + 5..];
            let unit = seg.split('/').next().unwrap_or(seg);
            let stem = unit
                .strip_suffix(".scope")
                .or_else(|| unit.strip_suffix(".service"))
                .unwrap_or(unit);
            // E.g.: "org.kde.konsole-12345" or "firefox-a1b2c3"
            let clean = match stem.rsplit_once('-') {
                Some((left, right))
                    if !left.is_empty()
                        && right.chars().all(|c| c.is_ascii_hexdigit() || c == '@') =>
                {
                    left
                }
                _ => stem,
            };
            if !clean.is_empty() {
                return Some(clean.to_string());
            }
        }
    }
    None
}

/// Where it is among the units of systemd.
fn read_cgroup(dir: &Path) -> Option<String> {
    let txt = fs::read_to_string(dir.join("cgroup")).ok()?;
    txt.lines()
        .find_map(|l| l.strip_prefix("0::"))
        .map(|p| match p.find("/app-") {
            // Up to its unit: inside there may be more
            Some(i) => {
                let end = p[i + 1..].find('/').map_or(p.len(), |n| i + 1 + n);
                let own = &p[..end];
                if own.ends_with(".slice") { p } else { own }
            }
            None => p,
        })
        .map(str::to_owned)
}

/// The systemd unit it runs in: `plasma-powerdevil.service`, `app-org.kde.konsole-20.scope`, `session-2.scope`.
fn read_unit(dir: &Path) -> String {
    fs::read_to_string(dir.join("cgroup"))
        .ok()
        .and_then(|txt| {
            txt.lines()
                .filter_map(|l| l.strip_prefix("0::"))
                .flat_map(|l| l.split('/').rev())
                .find(|p| p.ends_with(".service") || p.ends_with(".scope"))
                .map(str::to_owned)
        })
        .unwrap_or_default()
}

/// A program not shown in the menu: did the system or the user start it?
/// Helpers hang off the desktop or one of its apps; what the user opens detaches, even if it stays in its unit.
fn is_background(root: &Path, unit: &str, ppid: i32) -> bool {
    let helper = fs::read_to_string(root.join(format!("proc/{ppid}/comm")))
        .is_ok_and(|c| matches!(clean_binary(&c).as_str(), "quickshell" | "nakar"));
    helper
        || unit == "init.scope"
        || unit.starts_with("session-")
        || unit.ends_with(".service")
            && !unit.starts_with("app-")
            && unit != "nakar-desktop.service"
}

fn process_name(comm: &str, cmdline: &[String]) -> String {
    if let Some(arg0) = cmdline.first() {
        let b = clean_binary(arg0);
        if !b.is_empty() && b != "sh" && b != "bash" && b != "env" {
            return b;
        }
    }
    comm.to_string()
}

fn state_name(c: char) -> String {
    match c {
        'R' => t("Active"),
        'S' | 'I' => t("Sleeping"),
        'D' => t("No response"),
        'T' | 't' => t("Stopped"),
        'Z' => t("Blocked"),
        _ => t("Sleeping"),
    }
    .to_string()
}

/// Desktop pieces are grouped together under a name that says what they do, not the program's name.
fn system_part(reason: &str) -> Option<(&'static str, String)> {
    [
        (
            "windows",
            t("Manages windows and the desktop"),
            t("Windows"),
        ),
        ("desktop", t("The NakarOS desktop"), t("Desktop")),
        ("sound", t("Manages system audio"), t("Sound")),
        ("desktop", t("Part of the NakarOS desktop"), t("Desktop")),
        ("services", t("Essential system service"), t("Services")),
        ("core", t("Part of the system kernel"), t("System core")),
    ]
    .into_iter()
    .find(|(_, m, _)| reason == *m)
    .map(|(key, _, name)| (key, name.to_string()))
}

/// Determines whether a process is untouchable so we do not bring down the session or other users' processes.
pub fn classify_protection(
    pid: i32,
    ppid: i32,
    uid: u32,
    comm: &str,
    cmdline: &[String],
    mi_uid: u32,
    mi_pid: i32,
) -> Option<String> {
    if pid == mi_pid {
        return Some(t("This window").to_string());
    }
    if pid <= 2 || ppid == 2 {
        return Some(t("Part of the system kernel").to_string());
    }
    if uid != mi_uid {
        return Some(t("Owned by another user").to_string());
    }

    let c_low = clean_binary(comm);
    let a0_low = cmdline.first().map(|s| clean_binary(s)).unwrap_or_default();
    let names = [c_low.as_str(), a0_low.as_str()];

    if names.iter().any(|&n| {
        matches!(
            n,
            "kwin_wayland"
                | "kwin_x11"
                | "kwin_wayland_w"
                | "startplasma-way"
                | "startplasma-wayland"
                | "plasma_session"
                | "ksmserver"
                | "kded6"
                | "kglobalacceld"
                | "xwayland"
        )
    }) {
        return Some(t("Manages windows and the desktop").to_string());
    }

    if names.iter().any(|&n| {
        matches!(
            n,
            "pipewire" | "pipewire-pulse" | "wireplumber" | "pulseaudio"
        )
    }) {
        return Some(t("Manages system audio").to_string());
    }

    if names.iter().any(|&n| {
        matches!(
            n,
            "systemd"
                | "dbus-daemon"
                | "dbus-broker"
                | "dbus-broker-la"
                | "dbus-broker-launch"
                | "polkitd"
                | "xdg-desktop-por"
                | "xdg-desktop-portal"
                | "xdg-desktop-portal-kde"
                | "xdg-desktop-portal-gtk"
                | "at-spi-bus-laun"
                | "kwalletd6"
        )
    }) {
        return Some(t("Essential system service").to_string());
    }

    // NakarOS desktop or this very window in Quickshell
    if names.contains(&"quickshell") {
        let all = cmdline.join(" ");
        if all.contains("/base/shell.qml") || all.contains("base/shell.qml") {
            return Some(t("The NakarOS desktop").to_string());
        }
        if all.contains("/apps/activity/") || all.contains("apps/activity/") {
            return Some(t("This window").to_string());
        }
    }
    if names.contains(&"nakar") {
        // An app's engine (`nakar music`) closes with it; everything else holds up the desktop
        let sub = cmdline.get(1).map(String::as_str).unwrap_or("");
        if matches!(sub, "service" | "desktop" | "watcher" | "machine") {
            return Some(t("Part of the NakarOS desktop").to_string());
        }
    }

    None
}

fn round_1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}
