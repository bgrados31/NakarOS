//! Direct reading of `/proc` and `/sys` for computer status and its last-minute history.
use nakar_language::t;
use serde::Serialize;
use std::{collections::VecDeque, ffi::CString, fs, path::Path, time::Instant};

const MAX_HISTORY: usize = 30; // 30 muestras × 2 s = 1 minuto

#[derive(Debug, Clone, Serialize)]
pub struct MachineState {
    pub cpu: InfoCpu,
    pub memory: InfoMemory,
    pub disk: InfoDisk,
    pub network: InfoRed,
    pub graphics: Option<InfoGraphics>,
    pub temperature: Option<InfoTemperature>,
    pub battery: Option<InfoBattery>,
    pub lit_seg: u64,
    pub history: History,
}

#[derive(Debug, Clone, Serialize)]
pub struct InfoCpu {
    pub usage: f64,
    /// The same, one by one.
    pub each: Vec<f64>,
    pub model: String,
    pub cores: usize,
    pub frequency_mhz: u64,
    pub load: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct InfoMemory {
    pub usage_pct: f64,
    pub used: u64,
    pub total: u64,
    pub free: u64,
    pub cache: u64,
    pub swap_used: u64,
    pub swap_total: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct InfoDisk {
    pub reading_bps: u64,
    pub writing_bps: u64,
    pub total_bps: u64,
    pub used_space: u64,
    pub space_total: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct InfoRed {
    pub descent_bps: u64,
    pub upload_bps: u64,
    pub total_bps: u64,
    pub iface: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct InfoGraphics {
    pub name: String,
    pub usage: Option<f64>,
    pub vram_used: Option<u64>,
    pub vram_total: Option<u64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct InfoTemperature {
    pub cpu_c: f64,
    pub maximum_c: f64,
    pub sensor: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct InfoBattery {
    pub level: u64,
    pub state: String,
    pub loading: bool,
    pub watts: Option<f64>,
    pub remaining_minutes: Option<u64>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct History {
    pub cpu: Vec<f64>,
    pub memory: Vec<f64>,
    pub disk: Vec<u64>,
    pub network: Vec<u64>,
    pub graphics: Vec<f64>,
}

#[derive(Debug, Default)]
pub struct MonitorMachine {
    model_cpu: Option<String>,
    cores: usize,
    ant_cpu_total: u64,
    ant_cpu_idle: u64,
    ant_each: Vec<(u64, u64)>,
    ant_disk_lec: u64,
    ant_disk_esc: u64,
    ant_network_rx: u64,
    ant_network_tx: u64,
    ant_instant: Option<Instant>,
    hist_cpu: VecDeque<f64>,
    hist_mem: VecDeque<f64>,
    hist_disk: VecDeque<u64>,
    hist_red: VecDeque<u64>,
    hist_gpu: VecDeque<f64>,
}

impl MonitorMachine {
    pub fn sample(&mut self, root: &Path) -> (MachineState, u64, usize) {
        let now = Instant::now();
        let dt = self
            .ant_instant
            .map(|t| now.duration_since(t).as_secs_f64().max(0.1))
            .unwrap_or(0.0);
        self.ant_instant = Some(now);

        if self.model_cpu.is_none() {
            let (model, cores) = read_cpuinfo(root);
            self.model_cpu = Some(model);
            self.cores = cores.max(1);
        }

        let (total_jiffies, idle_jiffies) = read_stat_cpu(root);
        let delta_total = total_jiffies.saturating_sub(self.ant_cpu_total);
        let delta_idle = idle_jiffies.saturating_sub(self.ant_cpu_idle);
        let cpu_usage = if self.ant_cpu_total > 0 && delta_total > 0 {
            ((delta_total.saturating_sub(delta_idle)) as f64 / delta_total as f64 * 100.0)
                .clamp(0.0, 100.0)
        } else {
            0.0
        };
        self.ant_cpu_total = total_jiffies;
        self.ant_cpu_idle = idle_jiffies;

        let now_each = read_stat_each(root);
        let each = if self.ant_each.len() == now_each.len() {
            now_each
                .iter()
                .zip(&self.ant_each)
                .map(|(n, a)| {
                    let (all, idle) = (n.0.saturating_sub(a.0), n.1.saturating_sub(a.1));
                    if all == 0 {
                        0.0
                    } else {
                        round_1(all.saturating_sub(idle) as f64 / all as f64 * 100.0)
                    }
                })
                .collect()
        } else {
            vec![0.0; now_each.len()]
        };
        self.ant_each = now_each;

        let cpu = InfoCpu {
            usage: round_1(cpu_usage),
            each,
            model: self.model_cpu.clone().unwrap_or_default(),
            cores: self.cores,
            frequency_mhz: read_frequency_mhz(root),
            load: read_loadavg(root),
        };

        let memory = read_memory(root);

        let (lec_bytes, esc_bytes) = read_diskstats(root);
        let (lec_bps, esc_bps) = if dt > 0.0 && (self.ant_disk_lec > 0 || self.ant_disk_esc > 0) {
            (
                (lec_bytes.saturating_sub(self.ant_disk_lec) as f64 / dt) as u64,
                (esc_bytes.saturating_sub(self.ant_disk_esc) as f64 / dt) as u64,
            )
        } else {
            (0, 0)
        };
        self.ant_disk_lec = lec_bytes;
        self.ant_disk_esc = esc_bytes;
        let (used_space, space_total) = read_root_space(root);
        let disk = InfoDisk {
            reading_bps: lec_bps,
            writing_bps: esc_bps,
            total_bps: lec_bps.saturating_add(esc_bps),
            used_space,
            space_total,
        };

        let (rx_bytes, tx_bytes, iface) = read_net_dev(root);
        let (baj_bps, sub_bps) = if dt > 0.0 && (self.ant_network_rx > 0 || self.ant_network_tx > 0)
        {
            (
                (rx_bytes.saturating_sub(self.ant_network_rx) as f64 / dt) as u64,
                (tx_bytes.saturating_sub(self.ant_network_tx) as f64 / dt) as u64,
            )
        } else {
            (0, 0)
        };
        self.ant_network_rx = rx_bytes;
        self.ant_network_tx = tx_bytes;
        let network = InfoRed {
            descent_bps: baj_bps,
            upload_bps: sub_bps,
            total_bps: baj_bps.saturating_add(sub_bps),
            iface,
        };

        let graphics = read_graphics(root);
        let temperature = read_temperature(root);
        let battery = read_battery(root);
        let lit_seg = read_uptime(root);

        push(&mut self.hist_cpu, cpu.usage);
        push(&mut self.hist_mem, memory.usage_pct);
        push(&mut self.hist_disk, disk.total_bps);
        push(&mut self.hist_red, network.total_bps);
        push(
            &mut self.hist_gpu,
            graphics.as_ref().and_then(|g| g.usage).unwrap_or(0.0),
        );

        let state = MachineState {
            cpu,
            memory,
            disk,
            network,
            graphics,
            temperature,
            battery,
            lit_seg,
            history: History {
                cpu: self.hist_cpu.iter().copied().collect(),
                memory: self.hist_mem.iter().copied().collect(),
                disk: self.hist_disk.iter().copied().collect(),
                network: self.hist_red.iter().copied().collect(),
                graphics: self.hist_gpu.iter().copied().collect(),
            },
        };
        (state, delta_total, self.cores)
    }
}

impl MonitorMachine {
    /// The last point of the graphics card, when who knows it are the programs.
    pub fn told_graphics(&mut self, usage: f64) {
        if let Some(last) = self.hist_gpu.back_mut() {
            *last = round_1(usage);
        }
    }
    pub fn graphics_until_now(&self) -> Vec<f64> {
        self.hist_gpu.iter().copied().collect()
    }
}

fn push<T>(queue: &mut VecDeque<T>, val: T) {
    if queue.len() >= MAX_HISTORY {
        queue.pop_front();
    }
    queue.push_back(val);
}

fn round_1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

pub fn read_stat_cpu(root: &Path) -> (u64, u64) {
    let Ok(txt) = fs::read_to_string(root.join("proc/stat")) else {
        return (0, 0);
    };
    let Some(line) = txt.lines().find(|l| l.starts_with("cpu ")) else {
        return (0, 0);
    };
    of_line(line)
}

/// Everything and what it rested, of a line of `/proc/stat`.
fn of_line(line: &str) -> (u64, u64) {
    let nums: Vec<u64> = line
        .split_whitespace()
        .skip(1)
        .filter_map(|s| s.parse::<u64>().ok())
        .collect();
    if nums.len() < 4 {
        return (0, 0);
    }
    let total: u64 = nums.iter().sum();
    let idle = nums[3].saturating_add(*nums.get(4).unwrap_or(&0));
    (total, idle)
}

fn read_stat_each(root: &Path) -> Vec<(u64, u64)> {
    fs::read_to_string(root.join("proc/stat"))
        .unwrap_or_default()
        .lines()
        .filter(|l| l.starts_with("cpu") && !l.starts_with("cpu "))
        .map(of_line)
        .collect()
}

fn read_cpuinfo(root: &Path) -> (String, usize) {
    let Ok(txt) = fs::read_to_string(root.join("proc/cpuinfo")) else {
        return (t("Processor").to_string(), 1);
    };
    let mut model = String::new();
    let mut cores = 0usize;
    for l in txt.lines() {
        if l.starts_with("processor") {
            cores += 1;
        } else if model.is_empty()
            && let Some(v) = l
                .strip_prefix("model name") // untranslated
                .or_else(|| l.strip_prefix("Model"))
            && let Some((_, right)) = v.split_once(':')
        {
            model = right
                .trim()
                .replace("(R)", "")
                .replace("(TM)", "")
                .replace("CPU ", "")
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");
        }
    }
    if model.is_empty() {
        model = t("Processor").to_string();
    }
    (model, cores.max(1))
}

fn read_frequency_mhz(root: &Path) -> u64 {
    let cpu_dir = root.join("sys/devices/system/cpu");
    let mut sum = 0u64;
    let mut n = 0u64;
    if let Ok(rd) = fs::read_dir(&cpu_dir) {
        for e in rd.flatten() {
            let name = e.file_name();
            let s = name.to_string_lossy();
            if let Some(rest) = s.strip_prefix("cpu")
                && !rest.is_empty()
                && rest.chars().all(|c| c.is_ascii_digit())
                && let Ok(khz) = fs::read_to_string(e.path().join("cpufreq/scaling_cur_freq"))
                && let Ok(v) = khz.trim().parse::<u64>()
            {
                sum += v / 1000;
                n += 1;
            }
        }
    }
    if let Some(media) = sum.checked_div(n) {
        return media;
    }
    if let Ok(txt) = fs::read_to_string(root.join("proc/cpuinfo")) {
        for l in txt.lines() {
            if l.starts_with("cpu MHz") // untranslated
                && let Some((_, right)) = l.split_once(':')
                && let Ok(v) = right.trim().parse::<f64>()
            {
                return v.round() as u64;
            }
        }
    }
    0
}

fn read_loadavg(root: &Path) -> String {
    let Ok(txt) = fs::read_to_string(root.join("proc/loadavg")) else {
        return String::new();
    };
    txt.split_whitespace()
        .take(3)
        .collect::<Vec<_>>()
        .join("  ")
}

fn read_uptime(root: &Path) -> u64 {
    fs::read_to_string(root.join("proc/uptime"))
        .ok()
        .and_then(|s| s.split_whitespace().next()?.parse::<f64>().ok())
        .map(|v| v.max(0.0) as u64)
        .unwrap_or(0)
}

fn read_memory(root: &Path) -> InfoMemory {
    let Ok(txt) = fs::read_to_string(root.join("proc/meminfo")) else {
        return InfoMemory {
            usage_pct: 0.0,
            used: 0,
            total: 0,
            free: 0,
            cache: 0,
            swap_used: 0,
            swap_total: 0,
        };
    };
    let mut total = 0u64;
    let mut avail = 0u64;
    let mut free = 0u64;
    let mut cached = 0u64;
    let mut buffers = 0u64;
    let mut swap_total = 0u64;
    let mut swap_free = 0u64;
    for l in txt.lines() {
        let Some((k, rest)) = l.split_once(':') else {
            continue;
        };
        let kb = rest
            .split_whitespace()
            .next()
            .and_then(|v| v.parse::<u64>().ok())
            .unwrap_or(0);
        let bytes = kb.saturating_mul(1024);
        match k {
            "MemTotal" => total = bytes,
            "MemAvailable" => avail = bytes,
            "MemFree" => free = bytes,
            "Cached" => cached = bytes,
            "Buffers" => buffers = bytes,
            "SwapTotal" => swap_total = bytes,
            "SwapFree" => swap_free = bytes,
            _ => {}
        }
    }
    let available = if avail > 0 {
        avail
    } else {
        free.saturating_add(cached).saturating_add(buffers)
    };
    let used = total.saturating_sub(available);
    let usage_pct = if total > 0 {
        round_1((used as f64 / total as f64 * 100.0).clamp(0.0, 100.0))
    } else {
        0.0
    };
    InfoMemory {
        usage_pct,
        used,
        total,
        free: available,
        cache: cached.saturating_add(buffers),
        swap_used: swap_total.saturating_sub(swap_free),
        swap_total,
    }
}

fn is_base_disk(label: &str) -> bool {
    if label.starts_with("loop")
        || label.starts_with("ram")
        || label.starts_with("zram")
        || label.starts_with("dm-")
        || label.starts_with("sr")
    {
        return false;
    }
    if let Some(rest) = label.strip_prefix("nvme") {
        // nvme0n1 yes, nvme0n1p1 no
        return !rest.contains('p');
    }
    if let Some(rest) = label.strip_prefix("mmcblk") {
        return !rest.contains('p');
    }
    if label.starts_with("sd") || label.starts_with("vd") || label.starts_with("hd") {
        return label
            .chars()
            .last()
            .is_some_and(|c| c.is_ascii_alphabetic());
    }
    false
}

fn read_diskstats(root: &Path) -> (u64, u64) {
    let Ok(txt) = fs::read_to_string(root.join("proc/diskstats")) else {
        return (0, 0);
    };
    let mut lec_sec = 0u64;
    let mut esc_sec = 0u64;
    for l in txt.lines() {
        let cols: Vec<&str> = l.split_whitespace().collect();
        if cols.len() < 10 {
            continue;
        }
        if !is_base_disk(cols[2]) {
            continue;
        }
        lec_sec = lec_sec.saturating_add(cols[5].parse::<u64>().unwrap_or(0));
        esc_sec = esc_sec.saturating_add(cols[9].parse::<u64>().unwrap_or(0));
    }
    (lec_sec.saturating_mul(512), esc_sec.saturating_mul(512))
}

fn read_root_space(root: &Path) -> (u64, u64) {
    // In tests with a fake root, allows simulating space with `statvfs.json`
    if root != Path::new("/") {
        if let Ok(txt) = fs::read_to_string(root.join("statvfs.json"))
            && let Ok(v) = serde_json::from_str::<serde_json::Value>(&txt)
        {
            return (
                v["used"].as_u64().unwrap_or(0),
                v["total"].as_u64().unwrap_or(0),
            );
        }
        return (0, 0);
    }
    let Ok(cpath) = CString::new("/") else {
        return (0, 0);
    };
    let mut st: libc::statvfs = unsafe { std::mem::zeroed() };
    if unsafe { libc::statvfs(cpath.as_ptr(), &mut st) } != 0 {
        return (0, 0);
    }
    let frsize = st.f_frsize;
    let total = st.f_blocks.saturating_mul(frsize);
    let unused = st.f_bavail.saturating_mul(frsize);
    (total.saturating_sub(unused), total)
}

fn read_net_dev(root: &Path) -> (u64, u64, String) {
    let Ok(txt) = fs::read_to_string(root.join("proc/net/dev")) else {
        return (0, 0, String::new());
    };
    let mut rx_total = 0u64;
    let mut tx_total = 0u64;
    let mut best_iface = String::new();
    let mut best_traffic = 0u64;
    for l in txt.lines().skip(2) {
        let Some((iface_raw, data)) = l.split_once(':') else {
            continue;
        };
        let iface = iface_raw.trim();
        if iface == "lo"
            || iface.starts_with("docker")
            || iface.starts_with("veth")
            || iface.starts_with("br-")
        {
            continue;
        }
        let cols: Vec<&str> = data.split_whitespace().collect();
        if cols.len() < 10 {
            continue;
        }
        let rx = cols[0].parse::<u64>().unwrap_or(0);
        let tx = cols[8].parse::<u64>().unwrap_or(0);
        rx_total = rx_total.saturating_add(rx);
        tx_total = tx_total.saturating_add(tx);
        let sum = rx.saturating_add(tx);
        if sum >= best_traffic {
            best_traffic = sum;
            best_iface = iface.to_string();
        }
    }
    (rx_total, tx_total, best_iface)
}

fn read_graphics(root: &Path) -> Option<InfoGraphics> {
    let drm = root.join("sys/class/drm");
    let rd = fs::read_dir(&drm).ok()?;
    let mut inputs: Vec<_> = rd.flatten().collect();
    inputs.sort_by_key(|e| e.file_name());
    for e in inputs {
        let name = e.file_name();
        let s = name.to_string_lossy();
        if !s.starts_with("card") || s.contains('-') {
            continue;
        }
        let dev = e.path().join("device");
        if !dev.exists() {
            continue;
        }
        let vendor = fs::read_to_string(dev.join("vendor"))
            .unwrap_or_default()
            .trim()
            .to_ascii_lowercase();
        let label = match vendor.as_str() {
            "0x1002" => "AMD Radeon".to_string(),
            "0x8086" => "Intel Graphics".to_string(), // untranslated
            "0x10de" => "NVIDIA".to_string(),
            _ => t("Graphics").to_string(),
        };
        let usage = fs::read_to_string(dev.join("gpu_busy_percent"))
            .ok()
            .and_then(|v| v.trim().parse::<f64>().ok())
            .map(round_1);
        let vram_used = fs::read_to_string(dev.join("mem_info_vram_used"))
            .ok()
            .and_then(|v| v.trim().parse::<u64>().ok());
        let vram_total = fs::read_to_string(dev.join("mem_info_vram_total"))
            .ok()
            .and_then(|v| v.trim().parse::<u64>().ok());
        return Some(InfoGraphics {
            name: label,
            usage,
            vram_used,
            vram_total,
        });
    }
    None
}

fn read_temperature(root: &Path) -> Option<InfoTemperature> {
    let mut cpu_c: Option<(f64, String)> = None;
    let mut max_c: f64 = 0.0;
    let mut max_sensor = String::new();

    if let Ok(rd) = fs::read_dir(root.join("sys/class/hwmon")) {
        for e in rd.flatten() {
            let p = e.path();
            let label = fs::read_to_string(p.join("name"))
                .unwrap_or_default()
                .trim()
                .to_string();
            let Ok(sub) = fs::read_dir(&p) else { continue };
            for f in sub.flatten() {
                let fnm = f.file_name();
                let fs_str = fnm.to_string_lossy();
                if !fs_str.starts_with("temp") || !fs_str.ends_with("_input") {
                    continue;
                }
                let Ok(raw) = fs::read_to_string(f.path()) else {
                    continue;
                };
                let Ok(mc) = raw.trim().parse::<f64>() else {
                    continue;
                };
                let c = round_1(mc / 1000.0);
                if !(0.0..=150.0).contains(&c) {
                    continue;
                }
                if c > max_c {
                    max_c = c;
                    max_sensor = label.clone();
                }
                if matches!(
                    label.as_str(),
                    "k10temp" | "coretemp" | "zenpower" | "cpu_thermal"
                ) && cpu_c.as_ref().is_none_or(|(prev, _)| c > *prev)
                {
                    cpu_c = Some((c, label.clone()));
                }
            }
        }
    }

    if cpu_c.is_none()
        && max_c == 0.0
        && let Ok(rd) = fs::read_dir(root.join("sys/class/thermal"))
    {
        for e in rd.flatten() {
            let p = e.path();
            if let Ok(raw) = fs::read_to_string(p.join("temp"))
                && let Ok(mc) = raw.trim().parse::<f64>()
            {
                let c = round_1(mc / 1000.0);
                if (0.0..=150.0).contains(&c) && c > max_c {
                    max_c = c;
                    max_sensor = fs::read_to_string(p.join("type"))
                        .unwrap_or_default()
                        .trim()
                        .to_string();
                }
            }
        }
    }

    if let Some((c, sensor)) = cpu_c {
        Some(InfoTemperature {
            cpu_c: c,
            maximum_c: max_c.max(c),
            sensor,
        })
    } else if max_c > 0.0 {
        Some(InfoTemperature {
            cpu_c: max_c,
            maximum_c: max_c,
            sensor: max_sensor,
        })
    } else {
        None
    }
}

fn read_battery(root: &Path) -> Option<InfoBattery> {
    let rd = fs::read_dir(root.join("sys/class/power_supply")).ok()?;
    for e in rd.flatten() {
        let p = e.path();
        let kind = fs::read_to_string(p.join("type")).unwrap_or_default();
        if kind.trim() != "Battery" {
            continue;
        }
        let level = fs::read_to_string(p.join("capacity"))
            .ok()
            .and_then(|v| v.trim().parse::<u64>().ok())?;
        let state_raw = fs::read_to_string(p.join("status"))
            .unwrap_or_default()
            .trim()
            .to_string();
        let loading = state_raw == "Charging";
        let state = match state_raw.as_str() {
            "Charging" => t("Charging"),
            "Discharging" => t("On battery"),
            "Full" => t("Full"),
            "Not charging" => t("Connected"), // untranslated
            _ => t("On battery"),
        };
        let power_uw = fs::read_to_string(p.join("power_now"))
            .ok()
            .and_then(|v| v.trim().parse::<u64>().ok())
            .or_else(|| {
                let curr = fs::read_to_string(p.join("current_now"))
                    .ok()?
                    .trim()
                    .parse::<u64>()
                    .ok()?;
                let volt = fs::read_to_string(p.join("voltage_now"))
                    .ok()?
                    .trim()
                    .parse::<u64>()
                    .ok()?;
                Some(curr.saturating_mul(volt) / 1_000_000)
            });
        let watts = power_uw
            .filter(|&w| w > 0)
            .map(|w| round_1(w as f64 / 1_000_000.0));

        let energy_now = fs::read_to_string(p.join("energy_now"))
            .ok()
            .and_then(|v| v.trim().parse::<u64>().ok());
        let energy_full = fs::read_to_string(p.join("energy_full"))
            .ok()
            .and_then(|v| v.trim().parse::<u64>().ok());
        let remaining_minutes = match (power_uw, energy_now, energy_full) {
            (Some(pw), Some(en), Some(ef)) if pw > 100_000 => {
                if loading && ef > en {
                    Some(((ef - en) as f64 / pw as f64 * 60.0).round() as u64)
                } else if state_raw == "Discharging" && en > 0 {
                    Some((en as f64 / pw as f64 * 60.0).round() as u64)
                } else {
                    None
                }
            }
            _ => None,
        };

        return Some(InfoBattery {
            level: level.min(100),
            state: state.to_string(),
            loading,
            watts,
            remaining_minutes,
        });
    }
    None
}
