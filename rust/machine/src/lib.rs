//! Hardware detection and graphics tier selection for NakarOS (`nakar machine`).
//!
//! Reads only files from `/sys/class/drm`, `/sys/class/power_supply`, and `/proc`
//! (or the path given with `--root DIR`), without spawning external programs and never
//! failing on incomplete data.

pub mod graphics;
pub mod names;

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;

const GIB: u64 = 1024 * 1024 * 1024;
/// Minimum RAM threshold to avoid considering the computer very tight on memory (4 GiB).
const MINIMUM_RAM_MB: u64 = 4096;
/// RAM threshold to consider an integrated GPU comfortable (14 GiB usable,
/// covers 16 GiB computers even after reserving up to 2 GiB of UMA for the GPU).
const SPARE_RAM_MB: u64 = 14 * 1024;
/// VRAM threshold to distinguish in `amdgpu` between APU reserved memory (UMA,
/// usually 512 MiB–2 GiB) and dedicated discrete GPU memory (>= 4 GiB).
const AMD_VRAM_DEDICATED_BYTES: u64 = 3 * GIB;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum FamilyGpu {
    Integrated,
    Dedicated,
    Virtual,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    Complete,
    Balanced,
    Light,
}

impl Level {
    fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "complete" => Some(Self::Complete),
            "balanced" => Some(Self::Balanced),
            "light" => Some(Self::Light),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Gpu {
    pub node: String,
    pub manufacturer: String,
    pub controller: String,
    pub family: FamilyGpu,
    pub boot: bool,
    /// Where it is plugged in, "0000:01:00.0", and its vendor and model numbers.
    #[serde(skip)]
    pub slot: String,
    #[serde(skip)]
    pub ids: (u16, u16),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MachineReport {
    pub gpus: Vec<Gpu>,
    pub desktop: Option<String>,
    pub games: Option<String>,
    pub ram_mb: u64,
    pub cores: usize,
    pub battery: bool,
    pub level: Level,
    pub reason: String,
}

#[derive(Debug, Default, Clone)]
pub struct Environment {
    pub nakar_level: Option<String>,
    pub xdg_state_home: Option<PathBuf>,
    pub home: Option<PathBuf>,
    pub libgl_software: bool,
}

impl Environment {
    pub fn from_process() -> Self {
        let libgl_software = env::var("LIBGL_ALWAYS_SOFTWARE")
            .map(|v| is_true(&v))
            .unwrap_or(false);
        Self {
            nakar_level: env::var("NAKAR_LEVEL").ok(),
            xdg_state_home: env::var_os("XDG_STATE_HOME")
                .filter(|v| !v.is_empty())
                .map(PathBuf::from),
            home: env::var_os("HOME")
                .filter(|v| !v.is_empty())
                .map(PathBuf::from),
            libgl_software,
        }
    }

    fn level_state_path(&self) -> Option<PathBuf> {
        if let Some(dir) = &self.xdg_state_home {
            return Some(dir.join("nakar").join("level"));
        }
        self.home
            .as_ref()
            .map(|h| h.join(".local").join("state").join("nakar").join("level"))
    }
}

struct InternalGpuInfo {
    gpu: Gpu,
    vram_bytes: Option<u64>,
}

/// Entry point for `nakar machine [--root DIR]`.
/// Always prints one JSON line and exits 0.
pub fn main(args: &[String]) -> i32 {
    let root = extract_root(args);
    let report = detect(&root);
    match serde_json::to_string(&report) {
        Ok(line) => println!("{line}"),
        Err(_) => {
            println!(
                "{{\"gpus\":[],\"desktop\":null,\"games\":null,\"ram_mb\":0,\"cores\":0,\"battery\":false,\"level\":\"light\",\"reason\":\"error serializing the report\"}}"
            );
        }
    }
    0
}

fn extract_root(args: &[String]) -> PathBuf {
    let mut i = 0;
    while i < args.len() {
        let arg = &args[i];
        if arg == "--root" {
            if let Some(next) = args.get(i + 1)
                && !next.is_empty()
            {
                return PathBuf::from(next);
            }
        } else if let Some(value) = arg.strip_prefix("--root=")
            && !value.is_empty()
        {
            return PathBuf::from(value);
        }
        i += 1;
    }
    PathBuf::from("/")
}

pub fn detect(root: &Path) -> MachineReport {
    detect_with_environment(root, &Environment::from_process())
}

pub fn detect_with_environment(root: &Path, ent: &Environment) -> MachineReport {
    let infos = read_gpus(root);
    let ram_mb = read_ram_mb(root);
    let cores = read_cores(root);
    let battery = read_battery(root);

    let (desktop, games) = choose_gpus(&infos, battery);
    let (level, reason) = choose_level(&infos, desktop.as_deref(), ram_mb, cores, ent);

    MachineReport {
        gpus: infos.into_iter().map(|i| i.gpu).collect(),
        desktop,
        games,
        ram_mb,
        cores,
        battery,
        level,
        reason,
    }
}

fn is_true(v: &str) -> bool {
    matches!(
        v.trim().to_ascii_lowercase().as_str(),
        "1" | "true" | "yes" | "si" | "sí" | "on" // untranslated
    )
}

fn read_text(path: &Path) -> Option<String> {
    fs::read_to_string(path).ok().map(|s| s.trim().to_string())
}

fn parse_hex_u_16(s: &str) -> Option<u16> {
    let clean = s
        .trim()
        .strip_prefix("0x")
        .or_else(|| s.trim().strip_prefix("0X"))
        .unwrap_or_else(|| s.trim());
    u16::from_str_radix(clean, 16).ok()
}

fn parse_u_64(s: &str) -> Option<u64> {
    s.trim().parse::<u64>().ok()
}

fn card_index(name: &str) -> Option<u32> {
    let rest = name.strip_prefix("card")?;
    if rest.is_empty() || !rest.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    rest.parse::<u32>().ok()
}

fn read_gpus(root: &Path) -> Vec<InternalGpuInfo> {
    let drm = root.join("sys/class/drm");
    let Ok(inputs) = fs::read_dir(&drm) else {
        return Vec::new();
    };

    let mut cards: Vec<(u32, String, PathBuf)> = Vec::new();
    for input in inputs.flatten() {
        let name = input.file_name().to_string_lossy().into_owned();
        if let Some(idx) = card_index(&name) {
            cards.push((idx, name, input.path()));
        }
    }
    cards.sort_by_key(|(idx, _, _)| *idx);

    cards
        .into_iter()
        .map(|(_, node, path_card)| parse_gpu(node, &path_card))
        .collect()
}

struct Uevent {
    driver: Option<String>,
    pci_slot: Option<String>,
    vendor_id: Option<u16>,
    device_id: Option<u16>,
}

fn read_uevent(path: &Path) -> Uevent {
    let mut u = Uevent {
        driver: None,
        pci_slot: None,
        vendor_id: None,
        device_id: None,
    };
    let Ok(text) = fs::read_to_string(path) else {
        return u;
    };
    for line in text.lines() {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let value = value.trim();
        if value.is_empty() {
            continue;
        }
        match key.trim() {
            "DRIVER" => u.driver = Some(value.to_string()),
            "PCI_SLOT_NAME" => u.pci_slot = Some(value.to_string()),
            "PCI_ID" => {
                if let Some((v, d)) = value.split_once(':') {
                    u.vendor_id = parse_hex_u_16(v);
                    u.device_id = parse_hex_u_16(d);
                }
            }
            _ => {}
        }
    }
    u
}

fn seems_slot_pci(s: &str) -> bool {
    // Formato habitual: 0000:00:02.0 (12 caracteres)
    let parts: Vec<&str> = s.split(':').collect();
    if parts.len() != 3 {
        return false;
    }
    let (dom, bus, dev_fn) = (parts[0], parts[1], parts[2]);
    let Some((dev, func)) = dev_fn.split_once('.') else {
        return false;
    };
    !dom.is_empty()
        && dom.bytes().all(|b| b.is_ascii_hexdigit())
        && bus.len() == 2
        && bus.bytes().all(|b| b.is_ascii_hexdigit())
        && dev.len() == 2
        && dev.bytes().all(|b| b.is_ascii_hexdigit())
        && !func.is_empty()
        && func.bytes().all(|b| b.is_ascii_hexdigit())
}

fn extract_bus_pci(slot: &str) -> Option<u8> {
    let mut parts = slot.split(':');
    let _dom = parts.next()?;
    let bus = parts.next()?;
    u8::from_str_radix(bus, 16).ok()
}

fn extract_slot_dev_fn(slot: &str) -> Option<(u8, u8)> {
    let mut parts = slot.split(':');
    let _dom = parts.next()?;
    let bus = u8::from_str_radix(parts.next()?, 16).ok()?;
    let dev_fn = parts.next()?;
    let (dev, _) = dev_fn.split_once('.')?;
    let dev = u8::from_str_radix(dev, 16).ok()?;
    Some((bus, dev))
}

fn read_controller(dev_dir: &Path, uevent: &Uevent) -> String {
    if let Some(drv) = &uevent.driver {
        return drv.clone();
    }
    if let Ok(destination) = fs::read_link(dev_dir.join("driver"))
        && let Some(name) = destination.file_name().and_then(|n| n.to_str())
        && !name.is_empty()
    {
        return name.to_string();
    }
    if let Some(text) = read_text(&dev_dir.join("driver"))
        && !text.is_empty()
    {
        return text;
    }
    "unknown".to_string()
}

fn manufacturer_by_vendor(vendor: Option<u16>, controller: &str) -> String {
    if let Some(v) = vendor {
        return match v {
            0x8086 => "intel",
            0x1002 | 0x1022 => "amd",
            0x10de => "nvidia",
            0x1af4 => "virtio",
            0x15ad => "vmware",
            0x1b36 => "qemu",
            0x1234 => "bochs",
            0x1013 => "cirrus",
            0x1414 => "microsoft",
            0x80ee => "virtualbox",
            _ => "unknown",
        }
        .to_string();
    }
    let drv = controller.to_ascii_lowercase();
    if drv == "i915" || drv == "xe" {
        "intel"
    } else if drv == "amdgpu" || drv == "radeon" {
        "amd"
    } else if drv == "nvidia" || drv == "nouveau" || drv == "nova" {
        "nvidia"
    } else if drv.starts_with("virtio") {
        "virtio"
    } else if drv == "vmwgfx" {
        "vmware"
    } else if drv == "qxl" {
        "qemu"
    } else if drv.starts_with("bochs") {
        "bochs"
    } else if drv == "simpledrm" || drv == "simple-framebuffer" {
        "simpledrm"
    } else {
        "unknown"
    }
    .to_string()
}

fn is_virtual_controller(controller: &str) -> bool {
    let drv = controller.to_ascii_lowercase();
    drv == "simpledrm"
        || drv == "simple-framebuffer"
        || drv.starts_with("virtio")
        || drv == "qxl"
        || drv == "vmwgfx"
        || drv == "bochs"
        || drv.starts_with("bochs-")
        || drv.starts_with("bochs_")
        || drv == "cirrus"
        || drv == "vgem"
        || drv == "vkms"
        || drv == "vboxvideo"
        || drv == "hyperv_drm"
        || drv == "xen-drmfront"
}

fn es_vendor_virtual(vendor: Option<u16>) -> bool {
    matches!(
        vendor,
        Some(0x1af4 | 0x15ad | 0x1b36 | 0x1234 | 0x1013 | 0x80ee | 0x1414)
    )
}

fn is_dedicated_intel(
    device_id: Option<u16>,
    pci_slot: Option<&str>,
    vram_bytes: Option<u64>,
) -> bool {
    // IDs PCI conocidos de tarjetas dedicadas Intel:
    // - DG1: 0x4905..=0x4909
    // - Arc Alchemist (DG2 / serie A y Pro A): 0x5690..=0x56c2
    // - Arc Battlemage (BMG / serie B): 0xe200..=0xe223
    // - Data Center GPU Flex / Max: 0x0bd0..=0x0bdf
    if let Some(id) = device_id
        && matches!(
            id,
            0x4905..=0x4909 | 0x5690..=0x56c2 | 0xe200..=0xe223 | 0x0bd0..=0x0bdf
        )
    {
        return true;
    }
    // Intel integrated GPUs live on root bus 00:02.x; any Intel behind a
    // PCIe bridge (bus other than 00) is a dedicated card (Arc / DG).
    if let Some(slot) = pci_slot
        && let Some((bus, dev)) = extract_slot_dev_fn(slot)
        && (bus != 0 || dev != 2)
    {
        return true;
    }
    if let Some(vram) = vram_bytes
        && vram >= 2 * GIB
    {
        return true;
    }
    false
}

fn is_known_amd_apu(device_id: Option<u16>) -> bool {
    // PCI IDs of integrated GPUs in AMD Ryzen APUs (Zen 1 to Zen 5):
    // Raven/Picasso, Renoir/Lucienne, Cezanne/Barcelo (M3504YA = 0x15e7),
    // Van Gogh, Rembrandt, Mendocino, Raphael, Phoenix/Hawk Point,
    // Strix Point/Halo, and Granite Ridge.
    matches!(
        device_id,
        Some(
            0x15dd // Raven
            | 0x15d8 // Picasso
            | 0x1636 // Renoir
            | 0x164c // Lucienne
            | 0x1638 // Cezanne
            | 0x15e7 // Barcelo (ASUS Vivobook M3504YA)
            | 0x163f // Van Gogh
            | 0x1681 // Rembrandt
            | 0x1506 // Mendocino
            | 0x164e // Raphael (Ryzen 7000 iGPU)
            | 0x15bf // Phoenix 1
            | 0x15c8 // Phoenix 2
            | 0x150e // Strix Point
            | 0x1586 // Strix Halo
            | 0x13c0 // Granite Ridge (Ryzen 9000 iGPU)
        )
    )
}

fn has_internal_amd_bridge(path_sysfs: &str) -> bool {
    // On AMD Ryzen SoCs, the iGPU hangs off the internal GPP bridge 00:08.1 or 00:08.2
    // (e.g. .../0000:00:08.1/0000:04:00.0), whereas a dGPU uses an
    // external PCIe port (00:01.x, 00:02.x, 00:03.x).
    path_sysfs.contains(":00:08.1/") || path_sysfs.contains(":00:08.2/")
}

fn classify_amd(
    device_id: Option<u16>,
    pci_slot: Option<&str>,
    path_sysfs: &str,
    vram_bytes: Option<u64>,
    vis_vram_bytes: Option<u64>,
) -> FamilyGpu {
    // 1. If there is dedicated VRAM not visible to the CPU (vis_vram < vram), it is definitely discrete.
    if let (Some(vram), Some(vis)) = (vram_bytes, vis_vram_bytes)
        && vram > 0
        && vis < vram
    {
        return FamilyGpu::Dedicated;
    }
    // 2. If it lives directly on root bus 00 (classic APUs), it is integrated.
    if let Some(slot) = pci_slot
        && extract_bus_pci(slot) == Some(0)
    {
        return FamilyGpu::Integrated;
    }
    // 3. If the PCI ID matches a known AMD APU or hangs off the internal
    //    00:08.1 / 00:08.2 SoC bridge, it is integrated (even if the BIOS reserves 4 GiB of UMA).
    if is_known_amd_apu(device_id) {
        return FamilyGpu::Integrated;
    }
    if has_internal_amd_bridge(path_sysfs) {
        return FamilyGpu::Integrated;
    }
    // 4. Main signal when `amdgpu` exposes `mem_info_vram_total`:
    //    APUs reserve a small UMA (512 MiB–2 GiB), while modern discrete GPUs
    //    have >= 4 GiB (3 GiB threshold).
    if let Some(vram) = vram_bytes {
        return if vram >= AMD_VRAM_DEDICATED_BYTES {
            FamilyGpu::Dedicated
        } else {
            FamilyGpu::Integrated
        };
    }
    // 5. Without VRAM data or a known ID: if on an external PCIe bus (> 0),
    //    assume discrete; with unknown bus, conservatively assume integrated.
    if let Some(slot) = pci_slot
        && let Some(bus) = extract_bus_pci(slot)
        && bus > 0
    {
        return FamilyGpu::Dedicated;
    }
    FamilyGpu::Integrated
}

#[allow(clippy::too_many_arguments)]
fn classify_gpu(
    manufacturer: &str,
    controller: &str,
    vendor_id: Option<u16>,
    device_id: Option<u16>,
    pci_slot: Option<&str>,
    path_sysfs: &str,
    vram_bytes: Option<u64>,
    vis_vram_bytes: Option<u64>,
) -> FamilyGpu {
    if is_virtual_controller(controller) || es_vendor_virtual(vendor_id) {
        return FamilyGpu::Virtual;
    }
    match manufacturer {
        "nvidia" => FamilyGpu::Dedicated,
        "intel" => {
            if is_dedicated_intel(device_id, pci_slot, vram_bytes) {
                FamilyGpu::Dedicated
            } else {
                FamilyGpu::Integrated
            }
        }
        "amd" => classify_amd(device_id, pci_slot, path_sysfs, vram_bytes, vis_vram_bytes),
        _ => FamilyGpu::Virtual,
    }
}

fn parse_gpu(node: String, path_card: &Path) -> InternalGpuInfo {
    let dev_dir = path_card.join("device");
    let uevent = read_uevent(&dev_dir.join("uevent"));

    let controller = read_controller(&dev_dir, &uevent);
    let vendor_id = read_text(&dev_dir.join("vendor"))
        .and_then(|s| parse_hex_u_16(&s))
        .or(uevent.vendor_id);
    let device_id = read_text(&dev_dir.join("device"))
        .and_then(|s| parse_hex_u_16(&s))
        .or(uevent.device_id);
    let boot = read_text(&dev_dir.join("boot_vga"))
        .map(|s| s == "1")
        .unwrap_or(false);

    let vram_bytes = read_text(&dev_dir.join("mem_info_vram_total"))
        .or_else(|| read_text(&dev_dir.join("lmem_total_bytes")))
        .and_then(|s| parse_u_64(&s));
    let vis_vram_bytes =
        read_text(&dev_dir.join("mem_info_vis_vram_total")).and_then(|s| parse_u_64(&s));

    let path_real_card = fs::read_link(path_card)
        .ok()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default();
    let path_real_dev = fs::canonicalize(&dev_dir)
        .or_else(|_| fs::read_link(&dev_dir))
        .ok()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default();
    let path_sysfs = format!("{path_real_card} {path_real_dev}");

    let pci_slot = uevent.pci_slot.or_else(|| {
        fs::read_link(&dev_dir)
            .ok()
            .and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
            .filter(|s| seems_slot_pci(s))
    });

    let manufacturer = manufacturer_by_vendor(vendor_id, &controller);
    let family = classify_gpu(
        &manufacturer,
        &controller,
        vendor_id,
        device_id,
        pci_slot.as_deref(),
        &path_sysfs,
        vram_bytes,
        vis_vram_bytes,
    );

    InternalGpuInfo {
        gpu: Gpu {
            node,
            manufacturer,
            controller,
            family,
            boot,
            slot: pci_slot.unwrap_or_default(),
            ids: (vendor_id.unwrap_or(0), device_id.unwrap_or(0)),
        },
        vram_bytes,
    }
}

fn read_ram_mb(root: &Path) -> u64 {
    let Ok(text) = fs::read_to_string(root.join("proc/meminfo")) else {
        return 0;
    };
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("MemTotal:") {
            let mut parts = rest.split_whitespace();
            if let Some(num) = parts.next().and_then(|n| n.parse::<u64>().ok()) {
                let unit = parts.next().unwrap_or("kB");
                return match unit {
                    "kB" | "KB" => num / 1024,
                    "mB" | "MB" => num,
                    "B" => num / (1024 * 1024),
                    _ => num / 1024,
                };
            }
        }
    }
    0
}

fn read_cores(root: &Path) -> usize {
    if let Ok(text) = fs::read_to_string(root.join("proc/cpuinfo")) {
        let count = text
            .lines()
            .filter(|l| {
                let l = l.trim_start();
                l.starts_with("processor") && l["processor".len()..].trim_start().starts_with(':')
            })
            .count();
        if count > 0 {
            return count;
        }
    }
    // Fallback if /proc/cpuinfo is missing: count /sys/devices/system/cpu/cpuN
    let Ok(inputs) = fs::read_dir(root.join("sys/devices/system/cpu")) else {
        return 0;
    };
    inputs
        .flatten()
        .filter(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            name.strip_prefix("cpu")
                .is_some_and(|r| !r.is_empty() && r.bytes().all(|b| b.is_ascii_digit()))
        })
        .count()
}

fn read_battery(root: &Path) -> bool {
    let Ok(inputs) = fs::read_dir(root.join("sys/class/power_supply")) else {
        return false;
    };
    for input in inputs.flatten() {
        let dir = input.path();
        let kind = read_text(&dir.join("type")).unwrap_or_default();
        if !kind.eq_ignore_ascii_case("Battery") {
            continue;
        }
        // Ignore peripheral batteries (mouse, keyboard, Bluetooth headphones).
        if let Some(scope) = read_text(&dir.join("scope"))
            && scope.eq_ignore_ascii_case("Device")
        {
            continue;
        }
        if let Some(present) = read_text(&dir.join("present"))
            && present == "0"
        {
            continue;
        }
        return true;
    }
    false
}

fn choose_gpus(infos: &[InternalGpuInfo], battery: bool) -> (Option<String>, Option<String>) {
    let integrated: Vec<&InternalGpuInfo> = infos
        .iter()
        .filter(|i| i.gpu.family == FamilyGpu::Integrated)
        .collect();
    let dedicated: Vec<&InternalGpuInfo> = infos
        .iter()
        .filter(|i| i.gpu.family == FamilyGpu::Dedicated)
        .collect();

    let best_integrated = integrated
        .iter()
        .find(|i| i.gpu.boot)
        .or_else(|| integrated.first())
        .copied();
    let best_dedicated = dedicated
        .iter()
        .max_by_key(|i| (i.vram_bytes.unwrap_or(0), i.gpu.boot))
        .copied();

    match (best_integrated, best_dedicated) {
        (Some(igpu), Some(dgpu)) => {
            if battery {
                // Hybrid laptop: desktop on the integrated GPU to save battery,
                // games on the discrete GPU.
                (Some(igpu.gpu.node.clone()), Some(dgpu.gpu.node.clone()))
            } else {
                // Desktop with integrated and discrete GPUs: no battery to save, both
                // run on the discrete GPU.
                (Some(dgpu.gpu.node.clone()), Some(dgpu.gpu.node.clone()))
            }
        }
        (Some(igpu), None) => (Some(igpu.gpu.node.clone()), Some(igpu.gpu.node.clone())),
        (None, Some(dgpu)) => (Some(dgpu.gpu.node.clone()), Some(dgpu.gpu.node.clone())),
        (None, None) => (None, None),
    }
}

fn choose_level(
    infos: &[InternalGpuInfo],
    desktop: Option<&str>,
    ram_mb: u64,
    cores: usize,
    ent: &Environment,
) -> (Level, String) {
    // untranslated: from here
    // 1. The user overrides via NAKAR_LEVEL.
    if let Some(value) = &ent.nakar_level
        && let Some(level) = Level::parse(value)
    {
        return (level, "chosen by NAKAR_LEVEL variable".to_string());
    }

    // 2. The user overrides via $XDG_STATE_HOME/nakar/level.
    if let Some(path) = ent.level_state_path()
        && let Some(text) = read_text(&path)
        && let Some(first) = text.lines().find(|l| !l.trim().is_empty())
        && let Some(level) = Level::parse(first)
    {
        return (level, "chosen by state file".to_string());
    }

    // 3. Forced software rendering.
    if ent.libgl_software {
        return (
            Level::Light,
            "software rendering forced (LIBGL_ALWAYS_SOFTWARE=1)".to_string(),
        );
    }

    let has_dedicated = infos.iter().any(|i| i.gpu.family == FamilyGpu::Dedicated);
    let has_integrated = infos.iter().any(|i| i.gpu.family == FamilyGpu::Integrated);
    let has_virtual = infos.iter().any(|i| i.gpu.family == FamilyGpu::Virtual);

    // 4. No GPU with real acceleration.
    if !has_dedicated && !has_integrated {
        let reason = if has_virtual {
            "only virtual graphics without real acceleration"
        } else {
            "no usable graphics detected"
        };
        return (Level::Light, reason.to_string());
    }

    // 5. Missing memory info or the computer is very tight on memory.
    if ram_mb == 0 {
        return (
            Level::Light,
            "memory info missing; choosing the safest level".to_string(),
        );
    }
    if ram_mb < MINIMUM_RAM_MB {
        return (Level::Light, format!("low memory ({ram_mb} MB)"));
    }

    // 6. Discrete GPU.
    // What matters is the one drawing the desktop: on a dual-GPU laptop, that is usually the integrated one.
    let draws_dedicated = infos
        .iter()
        .any(|i| Some(i.gpu.node.as_str()) == desktop && i.gpu.family == FamilyGpu::Dedicated);
    if draws_dedicated {
        return (
            Level::Complete,
            "dedicated graphics with acceleration available".to_string(),
        );
    }

    // 7. Integrated GPU only.
    if cores > 0 && cores <= 2 {
        return (
            Level::Light,
            format!("low CPU ({cores} cores) and integrated graphics"),
        );
    }
    if ram_mb >= SPARE_RAM_MB && cores >= 4 {
        return (
            Level::Complete,
            format!("integrated graphics with plenty of memory ({ram_mb} MB and {cores} cores)"),
        );
    }
    (
        Level::Balanced,
        format!("standard integrated graphics ({ram_mb} MB)"),
    )
    // untranslated: to here
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static COUNTER: AtomicU64 = AtomicU64::new(0);

    fn temp_dir(name: &str) -> PathBuf {
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir = env::temp_dir().join(format!(
            "nakar-machine-test-{}-{}-{name}",
            std::process::id(),
            id
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    fn write(root: &Path, rel: &str, content: &str) {
        let path = root.join(rel);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("create parents");
        }
        fs::write(path, content).expect("write file");
    }

    fn write_proc(root: &Path, ram_mb: u64, cores: usize) {
        write(
            root,
            "proc/meminfo",
            &format!(
                "MemTotal:       {} kB\nMemFree:        1000 kB\n",
                ram_mb * 1024
            ),
        );
        let mut cpu = String::new();
        for i in 0..cores {
            cpu.push_str(&format!("processor\t: {i}\nmodel name\t: CPU\n\n"));
        }
        write(root, "proc/cpuinfo", &cpu);
    }

    fn write_battery(root: &Path) {
        write(root, "sys/class/power_supply/BAT0/type", "Battery\n");
        write(root, "sys/class/power_supply/BAT0/present", "1\n");
        write(root, "sys/class/power_supply/AC/type", "Mains\n");
    }

    #[test]
    fn hybrid_laptop_intel_iris_xe_and_nvidia() {
        let root = temp_dir("iris-nvidia");
        write_proc(&root, 24000, 16);
        write_battery(&root);

        write(&root, "sys/class/drm/card0/device/vendor", "0x10de\n");
        write(&root, "sys/class/drm/card0/device/device", "0x28e1\n");
        write(&root, "sys/class/drm/card0/device/boot_vga", "0\n");
        write(
            &root,
            "sys/class/drm/card0/device/uevent",
            "DRIVER=nvidia\nPCI_SLOT_NAME=0000:01:00.0\n",
        );

        write(&root, "sys/class/drm/card1/device/vendor", "0x8086\n");
        write(&root, "sys/class/drm/card1/device/device", "0xa7a0\n");
        write(&root, "sys/class/drm/card1/device/boot_vga", "1\n");
        write(
            &root,
            "sys/class/drm/card1/device/uevent",
            "DRIVER=i915\nPCI_SLOT_NAME=0000:00:02.0\n",
        );
        // Connector that should be ignored
        write(&root, "sys/class/drm/card1-eDP-1/status", "connected\n");

        let inf = detect_with_environment(&root, &Environment::default());
        assert_eq!(inf.gpus.len(), 2);
        assert_eq!(inf.gpus[0].node, "card0");
        assert_eq!(inf.gpus[0].manufacturer, "nvidia");
        assert_eq!(inf.gpus[0].family, FamilyGpu::Dedicated);
        assert_eq!(inf.gpus[1].node, "card1");
        assert_eq!(inf.gpus[1].manufacturer, "intel");
        assert_eq!(inf.gpus[1].family, FamilyGpu::Integrated);
        assert!(inf.gpus[1].boot);
        assert_eq!(inf.desktop.as_deref(), Some("card1"));
        assert_eq!(inf.games.as_deref(), Some("card0"));
        assert!(inf.battery);
        assert_eq!(inf.level, Level::Complete);

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn only_integrated_amd_barcelo_vivobook_m_3504_ya() {
        let root = temp_dir("amd-barcelo");
        // ASUS Vivobook M3504YA: Ryzen 5 7530U (12 threads), 16 GB RAM (~15300 MB free after UMA)
        write_proc(&root, 15300, 12);
        write_battery(&root);

        write(&root, "sys/class/drm/card0/device/vendor", "0x1002\n");
        write(&root, "sys/class/drm/card0/device/device", "0x15e7\n");
        write(&root, "sys/class/drm/card0/device/boot_vga", "1\n");
        write(
            &root,
            "sys/class/drm/card0/device/mem_info_vram_total",
            "536870912\n",
        );
        write(
            &root,
            "sys/class/drm/card0/device/mem_info_vis_vram_total",
            "536870912\n",
        );
        write(
            &root,
            "sys/class/drm/card0/device/uevent",
            "DRIVER=amdgpu\nPCI_SLOT_NAME=0000:04:00.0\n",
        );

        let inf = detect_with_environment(&root, &Environment::default());
        assert_eq!(inf.gpus.len(), 1);
        assert_eq!(inf.gpus[0].manufacturer, "amd");
        assert_eq!(inf.gpus[0].controller, "amdgpu");
        assert_eq!(inf.gpus[0].family, FamilyGpu::Integrated);
        assert_eq!(inf.desktop.as_deref(), Some("card0"));
        assert_eq!(inf.games.as_deref(), Some("card0"));
        assert_eq!(inf.level, Level::Complete);

        // With 8 GB RAM it selects balanced
        write_proc(&root, 7500, 12);
        let inf8 = detect_with_environment(&root, &Environment::default());
        assert_eq!(inf8.level, Level::Balanced);

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn tower_dedicated_amd_plus_integrated() {
        let root = temp_dir("tower-amd");
        write_proc(&root, 32000, 16);
        // No battery (but a wireless mouse with scope=Device, must be ignored)
        write(
            &root,
            "sys/class/power_supply/hidpp_battery_0/type",
            "Battery\n",
        );
        write(
            &root,
            "sys/class/power_supply/hidpp_battery_0/scope",
            "Device\n",
        );

        // card0: RX 7800 XT dedicada (16 GiB VRAM)
        write(&root, "sys/class/drm/card0/device/vendor", "0x1002\n");
        write(&root, "sys/class/drm/card0/device/device", "0x747e\n");
        write(&root, "sys/class/drm/card0/device/boot_vga", "1\n");
        write(
            &root,
            "sys/class/drm/card0/device/mem_info_vram_total",
            "17179869184\n",
        );
        write(
            &root,
            "sys/class/drm/card0/device/uevent",
            "DRIVER=amdgpu\nPCI_SLOT_NAME=0000:03:00.0\n",
        );

        // card1: Ryzen iGPU integrada (512 MiB UMA)
        write(&root, "sys/class/drm/card1/device/vendor", "0x1002\n");
        write(&root, "sys/class/drm/card1/device/device", "0x164e\n");
        write(&root, "sys/class/drm/card1/device/boot_vga", "0\n");
        write(
            &root,
            "sys/class/drm/card1/device/mem_info_vram_total",
            "536870912\n",
        );
        write(
            &root,
            "sys/class/drm/card1/device/uevent",
            "DRIVER=amdgpu\nPCI_SLOT_NAME=0000:0e:00.0\n",
        );

        let inf = detect_with_environment(&root, &Environment::default());
        assert!(!inf.battery);
        assert_eq!(inf.gpus[0].family, FamilyGpu::Dedicated);
        assert_eq!(inf.gpus[1].family, FamilyGpu::Integrated);
        assert_eq!(inf.desktop.as_deref(), Some("card0"));
        assert_eq!(inf.games.as_deref(), Some("card0"));
        assert_eq!(inf.level, Level::Complete);

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn only_integrated_intel() {
        let root = temp_dir("only-intel");
        write_proc(&root, 8192, 8);
        write_battery(&root);

        write(&root, "sys/class/drm/card0/device/vendor", "0x8086\n");
        write(&root, "sys/class/drm/card0/device/device", "0x9a49\n");
        write(&root, "sys/class/drm/card0/device/boot_vga", "1\n");
        write(
            &root,
            "sys/class/drm/card0/device/uevent",
            "DRIVER=i915\nPCI_SLOT_NAME=0000:00:02.0\n",
        );

        let inf = detect_with_environment(&root, &Environment::default());
        assert_eq!(inf.gpus.len(), 1);
        assert_eq!(inf.gpus[0].family, FamilyGpu::Integrated);
        assert_eq!(inf.desktop.as_deref(), Some("card0"));
        assert_eq!(inf.games.as_deref(), Some("card0"));
        assert_eq!(inf.level, Level::Balanced);

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn dedicated_intel_arc() {
        let root = temp_dir("intel-arc");
        write_proc(&root, 16384, 8);

        write(&root, "sys/class/drm/card0/device/vendor", "0x8086\n");
        write(&root, "sys/class/drm/card0/device/device", "0x56a0\n");
        write(&root, "sys/class/drm/card0/device/boot_vga", "1\n");
        write(
            &root,
            "sys/class/drm/card0/device/uevent",
            "DRIVER=xe\nPCI_SLOT_NAME=0000:03:00.0\n",
        );

        let inf = detect_with_environment(&root, &Environment::default());
        assert_eq!(inf.gpus.len(), 1);
        assert_eq!(inf.gpus[0].manufacturer, "intel");
        assert_eq!(inf.gpus[0].controller, "xe");
        assert_eq!(inf.gpus[0].family, FamilyGpu::Dedicated);
        assert_eq!(inf.desktop.as_deref(), Some("card0"));
        assert_eq!(inf.games.as_deref(), Some("card0"));
        assert_eq!(inf.level, Level::Complete);

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn virtual_machine_and_no_graphics() {
        for (drv, vendor) in [
            ("virtio_gpu", "0x1af4"),
            ("qxl", "0x1b36"),
            ("vmwgfx", "0x15ad"),
            ("bochs-drm", "0x1234"),
            ("simpledrm", ""),
        ] {
            let root = temp_dir(&format!("vm-{drv}"));
            write_proc(&root, 8192, 4);
            if !vendor.is_empty() {
                write(&root, "sys/class/drm/card0/device/vendor", vendor);
            }
            write(
                &root,
                "sys/class/drm/card0/device/uevent",
                &format!("DRIVER={drv}\n"),
            );
            let inf = detect_with_environment(&root, &Environment::default());
            assert_eq!(inf.gpus.len(), 1);
            assert_eq!(inf.gpus[0].family, FamilyGpu::Virtual, "drv={drv}");
            assert_eq!(inf.desktop, None);
            assert_eq!(inf.games, None);
            assert_eq!(inf.level, Level::Light);
            let _ = fs::remove_dir_all(&root);
        }

        // No GPU or /proc (missing data: never fails, safest level)
        let empty = temp_dir("sin-graphics");
        let inf = detect_with_environment(&empty, &Environment::default());
        assert!(inf.gpus.is_empty());
        assert_eq!(inf.desktop, None);
        assert_eq!(inf.games, None);
        assert_eq!(inf.level, Level::Light);
        let _ = fs::remove_dir_all(&empty);
    }

    #[test]
    fn user_and_software_controls() {
        let root = temp_dir("controls");
        write_proc(&root, 16384, 8);
        write(&root, "sys/class/drm/card0/device/vendor", "0x10de\n");
        write(
            &root,
            "sys/class/drm/card0/device/uevent",
            "DRIVER=nvidia\n",
        );

        // LIBGL_ALWAYS_SOFTWARE=1 -> ligero
        let inf_sw = detect_with_environment(
            &root,
            &Environment {
                libgl_software: true,
                ..Default::default()
            },
        );
        assert_eq!(inf_sw.level, Level::Light);

        // State file overrides automatic and software
        let state = temp_dir("state");
        write(&state, "nakar/level", "balanced\n");
        let inf_file = detect_with_environment(
            &root,
            &Environment {
                xdg_state_home: Some(state.clone()),
                libgl_software: true,
                ..Default::default()
            },
        );
        assert_eq!(inf_file.level, Level::Balanced);

        // NAKAR_LEVEL overrides the state file
        let inf_env = detect_with_environment(
            &root,
            &Environment {
                nakar_level: Some("complete".to_string()),
                xdg_state_home: Some(state.clone()),
                libgl_software: true,
                ..Default::default()
            },
        );
        assert_eq!(inf_env.level, Level::Complete);

        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&state);
    }
}
