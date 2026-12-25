//! Computer info, disk space usage by category (in batches and cancelable), and safe cleanup.
use super::*;
use nakar_files::space;
use std::{
    collections::{HashMap, HashSet},
    os::unix::fs::MetadataExt,
    process::Command,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};
use zbus::{
    blocking::{Connection, Proxy},
    zvariant::{OwnedObjectPath, OwnedValue},
};

fn read_trim(p: &str) -> String {
    fs::read_to_string(p)
        .map(|s| s.trim().to_string())
        .unwrap_or_default()
}

fn read_cpu() -> (String, usize) {
    let txt = fs::read_to_string("/proc/cpuinfo").unwrap_or_default();
    let mut model = String::new();
    let mut cores = 0usize;
    for l in txt.lines() {
        if l.starts_with("processor") {
            cores += 1;
        } else if model.is_empty()
            && l.starts_with("model name") // untranslated
            && let Some((_, v)) = l.split_once(':')
        {
            model = v.trim().to_string();
        }
    }
    (model, cores.max(1))
}

fn read_ram_mb(field: &str) -> u64 {
    let txt = fs::read_to_string("/proc/meminfo").unwrap_or_default();
    for l in txt.lines() {
        if let Some(rest) = l.strip_prefix(field) {
            let kb: u64 = rest
                .split_whitespace()
                .next()
                .and_then(|s| s.parse().ok())
                .unwrap_or(0);
            return kb / 1024;
        }
    }
    0
}

fn read_os() -> String {
    let txt = fs::read_to_string("/etc/os-release").unwrap_or_default();
    for l in txt.lines() {
        if let Some(v) = l.strip_prefix("PRETTY_NAME=") {
            return v.trim_matches('"').to_string();
        }
    }
    "NakarOS".to_string()
}

fn read_gpus() -> Vec<String> {
    let mut out = Vec::new();
    let Ok(rd) = fs::read_dir("/sys/class/drm") else {
        return out;
    };
    for e in rd.flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        if !name.starts_with("card") || name.contains('-') {
            continue;
        }
        let dev = e.path().join("device");
        let vendor = fs::read_to_string(dev.join("vendor"))
            .unwrap_or_default()
            .trim()
            .to_lowercase();
        let driver = fs::read_link(dev.join("driver"))
            .ok()
            .and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
            .unwrap_or_default();
        let mark = match vendor.as_str() {
            "0x1002" => "AMD",
            "0x8086" => "Intel",
            "0x10de" => "NVIDIA",
            _ => "GPU",
        };
        out.push(if driver.is_empty() {
            format!("{mark} ({name})")
        } else {
            format!("{mark} ({driver})")
        });
    }
    out.sort();
    out
}

pub fn read_battery() -> V {
    let dir = env::var_os("NAKAR_POWER_SUPPLY_DIR")
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/sys/class/power_supply"));
    let Ok(rd) = fs::read_dir(&dir) else {
        return json!({"present": false});
    };
    let mut entries: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
    entries.sort();
    for p in entries {
        if read_trim(&p.join("type").to_string_lossy()) != "Battery" {
            continue;
        }
        let full: f64 = read_trim(&p.join("energy_full").to_string_lossy())
            .parse()
            .or_else(|_| read_trim(&p.join("charge_full").to_string_lossy()).parse())
            .unwrap_or(0.0);
        let design: f64 = read_trim(&p.join("energy_full_design").to_string_lossy())
            .parse()
            .or_else(|_| read_trim(&p.join("charge_full_design").to_string_lossy()).parse())
            .unwrap_or(0.0);
        let health = if design > 0.0 {
            Some(((full / design) * 100.0).clamp(0.0, 100.0).round() as u32)
        } else {
            None
        };
        let cycles: Option<u64> = read_trim(&p.join("cycle_count").to_string_lossy())
            .parse()
            .ok();
        let percent: u32 = read_trim(&p.join("capacity").to_string_lossy())
            .parse()
            .unwrap_or(0);
        let status = read_trim(&p.join("status").to_string_lossy());
        let watts: Option<f64> = read_trim(&p.join("power_now").to_string_lossy())
            .parse::<f64>()
            .ok()
            .map(|uw| (uw / 1_000_000.0 * 10.0).round() / 10.0);
        return json!({
            "present": true,
            "percent": percent,
            "health": health,
            "cycles": cycles,
            "status": status,
            "watts": watts,
        });
    }
    json!({"present": false})
}

pub fn disks_health(system: Option<&Connection>) -> Vec<V> {
    let Some(bus) = system else {
        return Vec::new();
    };
    let Ok(p) = Proxy::new(
        bus,
        "org.freedesktop.UDisks2",
        "/org/freedesktop/UDisks2",
        "org.freedesktop.DBus.ObjectManager",
    ) else {
        return Vec::new();
    };
    type ObjMap = HashMap<OwnedObjectPath, HashMap<String, HashMap<String, OwnedValue>>>;
    let Ok(objs) = p.call::<_, _, ObjMap>("GetManagedObjects", &()) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for (path, ifaces) in objs {
        let Some(drv) = ifaces.get("org.freedesktop.UDisks2.Drive") else {
            continue;
        };
        let model = drv
            .get("Model")
            .and_then(|v| String::try_from(v.clone()).ok())
            .unwrap_or_default();
        let size = drv
            .get("Size")
            .and_then(|v| u64::try_from(v.clone()).ok())
            .unwrap_or(0);
        let removable = drv
            .get("Removable")
            .and_then(|v| bool::try_from(v.clone()).ok())
            .unwrap_or(false);
        let rot = drv
            .get("RotationRate")
            .and_then(|v| i32::try_from(v.clone()).ok())
            .unwrap_or(0);
        let mut temp_c: Option<i64> = None;
        let mut failing = false;
        let mut hours: Option<u64> = None;
        let mut wear: Option<u8> = None;
        let mut smart_ok = false;

        if let Some(ata) = ifaces.get("org.freedesktop.UDisks2.Drive.Ata") {
            let en = ata
                .get("SmartEnabled")
                .and_then(|v| bool::try_from(v.clone()).ok())
                .unwrap_or(false);
            if en {
                smart_ok = true;
                failing = ata
                    .get("SmartFailing")
                    .and_then(|v| bool::try_from(v.clone()).ok())
                    .unwrap_or(false);
                if let Some(k) = ata
                    .get("SmartTemperature")
                    .and_then(|v| f64::try_from(v.clone()).ok())
                    .filter(|k| *k > 200.0)
                {
                    temp_c = Some((k - 273.15).round() as i64);
                }
                if let Some(sec) = ata
                    .get("SmartPowerOnSeconds")
                    .and_then(|v| u64::try_from(v.clone()).ok())
                    .filter(|s| *s > 0)
                {
                    hours = Some(sec / 3600);
                }
            }
        }
        if let Some(nvme) = ifaces.get("org.freedesktop.UDisks2.NVMe.Controller") {
            smart_ok = true;
            if let Some(k) = nvme
                .get("SmartTemperature")
                .and_then(|v| u16::try_from(v.clone()).ok())
                .filter(|k| *k > 200)
            {
                temp_c = Some(i64::from(k) - 273);
            }
            if let Some(w) = nvme
                .get("SmartCriticalWarning")
                .and_then(|v| Vec::<String>::try_from(v.clone()).ok())
                && !w.is_empty()
            {
                failing = true;
            }
            if let Some(u) = nvme
                .get("SmartPercentageUsed")
                .and_then(|v| u8::try_from(v.clone()).ok())
            {
                wear = Some(u);
            }
        }
        let health = if failing {
            "failing"
        } else if wear.is_some_and(|w| w >= 85) || temp_c.is_some_and(|t| t >= 65) {
            "warn"
        } else if smart_ok {
            "good"
        } else {
            "unknown"
        };
        out.push(json!({
            "id": path.as_str(),
            "model": if model.is_empty() { "Disco" } else { model.as_str() },
            "size": size,
            "removable": removable,
            "ssd": rot == 0,
            "tempC": temp_c,
            "health": health,
            "powerOnHours": hours,
            "wearPercent": wear,
        }));
    }
    out.sort_by(|a, b| a["model"].as_str().cmp(&b["model"].as_str()));
    out
}

pub fn disks() -> Vec<V> {
    let txt = fs::read_to_string("/proc/mounts").unwrap_or_default();
    let mut seen_dev = HashSet::new();
    let mut out = Vec::new();
    for line in txt.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 3 {
            continue;
        }
        let (dev, mount, fstype) = (parts[0], parts[1], parts[2]);
        if !dev.starts_with("/dev/") || matches!(fstype, "squashfs" | "tmpfs" | "devtmpfs") {
            continue;
        }
        if !seen_dev.insert(dev.to_string()) {
            continue;
        }
        if let Some((free, total)) = space(Path::new(mount))
            && total > 0
        {
            out.push(json!({
                "device": dev,
                "mount": mount,
                "fs": fstype,
                "total": total,
                "used": total.saturating_sub(free),
                "free": free,
            }));
        }
    }
    out
}

/// The sensor of the processor: its number changes from one start to the next, and asking all of them could wake a sleeping card.
pub fn sensor(root: &Path) -> Option<PathBuf> {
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

fn degrees() -> Option<i64> {
    let text = fs::read_to_string(sensor(Path::new("/"))?).ok()?;
    Some((text.trim().parse::<f64>().ok()? / 1000.0).round() as i64)
}

pub fn read() -> Result<V> {
    let hostname = {
        let h = read_trim("/proc/sys/kernel/hostname");
        if h.is_empty() { "nakar".into() } else { h }
    };
    let vendor = read_trim("/sys/devices/virtual/dmi/id/sys_vendor");
    let product = read_trim("/sys/devices/virtual/dmi/id/product_name");
    let model = format!("{vendor} {product}").trim().to_string();
    let (cpu, cores) = read_cpu();

    Ok(json!({
        "hostname": hostname,
        "model": model,
        "cpu": cpu,
        "cores": cores,
        "ramMb": read_ram_mb("MemTotal:"),
        "ramFreeMb": read_ram_mb("MemAvailable:"),
        "temperature": degrees(),
        "uptime": read_trim("/proc/uptime").split('.').next().and_then(|s| s.parse::<u64>().ok()),
        "gpus": read_gpus(),
        "os": read_os(),
        "kernel": read_trim("/proc/sys/kernel/osrelease"),
        "battery": read_battery(),
        "disks": disks(),
    }))
}

fn sum_tree(root: &Path, cancel: &AtomicBool) -> Result<(u64, u64)> {
    if !root.exists() {
        return Ok((0, 0));
    }
    let mut bytes = 0u64;
    let mut files = 0u64;
    let mut seen_inodes: HashSet<(u64, u64)> = HashSet::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        if cancel.load(Ordering::Relaxed) {
            bail!(failure("cancelled", t("Storage analysis canceled")));
        }
        let Ok(rd) = fs::read_dir(&dir) else { continue };
        for e in rd.flatten() {
            if cancel.load(Ordering::Relaxed) {
                bail!(failure("cancelled", t("Storage analysis canceled")));
            }
            let p = e.path();
            let Ok(m) = fs::symlink_metadata(&p) else {
                continue;
            };
            if m.file_type().is_symlink() {
                continue;
            }
            if m.is_dir() {
                if seen_inodes.insert((m.dev(), m.ino())) {
                    stack.push(p);
                }
            } else if m.is_file() {
                bytes = bytes.saturating_add(m.len());
                files += 1;
            }
        }
    }
    Ok((bytes, files))
}

/// Calculates disk space usage by category emitting batches `{"chunk": ...}` and honoring `cancel`.
pub fn space_show(cancel: &Arc<AtomicBool>, emit_rounds: bool, req_id: Option<&V>) -> Result<V> {
    let home = config::home_dir();
    let data = config::data_dir();
    let cache = config::cache_dir();

    let categories: Vec<(&str, Vec<PathBuf>)> = vec![
        (
            "documents",
            vec![home.join("Documentos"), home.join("Documents")],
        ),
        ("photos", vec![home.join("Imágenes"), home.join("Pictures")]), // untranslated
        ("videos", vec![home.join("Vídeos"), home.join("Videos")]),     // untranslated
        ("music", vec![home.join("Música"), home.join("Music")]),       // untranslated
        (
            "downloads",
            vec![home.join("Descargas"), home.join("Downloads")],
        ),
        (
            "apps",
            vec![data.join("applications"), data.join("flatpak")],
        ),
        ("trash", vec![data.join("Trash/files")]),
        (
            "caches",
            vec![
                cache.join("nakar/thumbnails"),
                cache.join("thumbnails"),
                cache.join("nakar/packages-view"),
            ],
        ),
    ];

    let mut items = Vec::new();
    for (key, dirs) in categories {
        let mut total_b = 0u64;
        let mut total_f = 0u64;
        let mut seen_dir = HashSet::new();
        for d in dirs {
            if seen_dir.insert(d.clone()) {
                let (b, f) = sum_tree(&d, cancel)?;
                total_b = total_b.saturating_add(b);
                total_f = total_f.saturating_add(f);
            }
        }
        let item = json!({"key": key, "bytes": total_b, "files": total_f});
        if emit_rounds {
            let mut msg = json!({"chunk": item});
            if let Some(id_v) = req_id {
                msg["id"] = id_v.clone();
            }
            emit(msg)?;
        }
        items.push(item);
    }

    let (old_gens, old_gens_bytes) = system::generations_summary();
    let gen_item = json!({"key": "generations", "bytes": old_gens_bytes, "files": old_gens});
    if emit_rounds && old_gens > 0 {
        let mut msg = json!({"chunk": gen_item});
        if let Some(id_v) = req_id {
            msg["id"] = id_v.clone();
        }
        emit(msg)?;
    }
    if old_gens > 0 {
        items.push(gen_item);
    }

    let cache_path = config::state_dir().join("nakar/storage-cache.json");
    if let Ok(bytes) = serde_json::to_vec(&items) {
        let _ = config::write_atomic(&cache_path, &bytes);
    }

    Ok(json!({
        "ok": true,
        "disks": disks(),
        "categories": items,
        "oldGenerations": old_gens,
    }))
}

fn delete_content(dir: &Path) -> u64 {
    if !dir.is_dir() {
        return 0;
    }
    let mut freed = 0u64;
    let Ok(rd) = fs::read_dir(dir) else { return 0 };
    for e in rd.flatten() {
        let p = e.path();
        let Ok(m) = fs::symlink_metadata(&p) else {
            continue;
        };
        if m.is_dir() {
            freed = freed.saturating_add(delete_content(&p));
            let _ = fs::remove_dir(&p);
        } else {
            freed = freed.saturating_add(m.len());
            let _ = fs::remove_file(&p);
        }
    }
    freed
}

/// Clears only the explicitly requested safe targets (never personal files).
pub fn space_clean(opt: &V) -> Result<V> {
    let targets: Vec<&str> = opt["targets"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(V::as_str)
        .collect();
    ensure!(
        !targets.is_empty(),
        failure(
            "input",
            t("Specify what to clean (trash, thumbnails, cache)")
        )
    );

    let data = config::data_dir();
    let cache = config::cache_dir();
    let mut freed = 0u64;
    let mut cleaned = Vec::new();

    for target in targets {
        match target {
            "trash" => {
                freed = freed.saturating_add(delete_content(&data.join("Trash/files")));
                let _ = delete_content(&data.join("Trash/info"));
                cleaned.push("trash");
            }
            "thumbnails" => {
                freed = freed.saturating_add(delete_content(&cache.join("nakar/thumbnails")));
                freed = freed.saturating_add(delete_content(&cache.join("thumbnails")));
                cleaned.push(target);
            }
            // What the graphics card and the package viewer make again on their own when they need it
            "caches" => {
                for folder in [
                    "nakar/packages-view",
                    "mesa_shader_cache",
                    "mesa_shader_cache_db",
                    "nvidia/GLCache",
                    "qtshadercache-x86_64-little_endian-lp64",
                    "qtshadercache-x86_64-little_endian-llp64",
                ] {
                    freed = freed.saturating_add(delete_content(&cache.join(folder)));
                }
                cleaned.push(target);
            }
            "packages-view" => {
                freed = freed.saturating_add(delete_content(&cache.join("nakar/packages-view")));
                cleaned.push("packages-view");
            }
            "generations" => {
                // Never deletes real generations on this computer without the explicit test binary.
                let Some(bin) = env::var_os("NAKAR_NIX_COLLECT_BIN").filter(|s| !s.is_empty())
                else {
                    bail!(failure(
                        "prepared",
                        t(
                            "To clean old system versions, run as administrator: nix-collect-garbage --delete-older-than 14d"
                        )
                    ));
                };
                let st = Command::new(bin)
                    .arg("--delete-older-than")
                    .arg("14d")
                    .status()
                    .map_err(|_| failure("tool", t("Could not run version cleanup")))?;
                ensure!(
                    st.success(),
                    failure("apply", t("Failed to clean up old versions"))
                );
                cleaned.push("generations");
            }
            _ => bail!(failure(
                "perm",
                nakar_language::tr!("“{name}” can't be cleaned from here", name = target)
            )),
        }
    }

    Ok(json!({
        "ok": true,
        "freed": freed,
        "cleaned": cleaned,
    }))
}

pub fn rename(opt: &V, system: Option<&Connection>) -> Result<V> {
    let name = opt["hostname"]
        .as_str()
        .map(str::trim)
        .filter(|s| {
            !s.is_empty()
                && s.len() <= 63
                && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
                && !s.starts_with('-')
                && !s.ends_with('-')
        })
        .ok_or_else(|| {
            failure(
                "input",
                t("Use only letters, numbers, and hyphens (no spaces or leading hyphen)"),
            )
        })?;
    if config::fixed("hostname") {
        bail!(failure(
            "managed",
            t("The name of this computer is fixed in its system configuration")
        ));
    }
    let bus = system.ok_or_else(|| failure("perm", t("hostnamed is not available")))?;
    let p = Proxy::new(
        bus,
        "org.freedesktop.hostname1",
        "/org/freedesktop/hostname1",
        "org.freedesktop.hostname1",
    )?;
    config::ask::<_, ()>(&p, "SetStaticHostname", &(name, true))
        .map_err(|_| failure("perm", t("Could not change computer name")))?;
    let mut data = read()?;
    data["ok"] = json!(true);
    data["hostname"] = json!(name);
    Ok(data)
}

/// Strips personal data from diagnostic text (username, paths, IPv4/IPv6, MAC, SSID).
pub fn anonymize_text(raw: &str, user: &str, hostname: &str, ssids: &[String]) -> String {
    let mut s = raw.to_string();
    let home = config::home_dir().to_string_lossy().into_owned();
    if home.len() > 2 {
        s = s.replace(&home, "~");
    }
    if !user.is_empty() && user != "user" {
        s = s.replace(user, "<user>");
    }
    if !hostname.is_empty() && hostname != "nakar" {
        s = s.replace(hostname, "<machine>");
    }
    for ssid in ssids {
        if ssid.len() >= 2 {
            s = s.replace(ssid, "<network-wifi>");
        }
    }
    // Redact IPv4, IPv6, and MAC addresses word by word
    let tokens: Vec<String> = s
        .split(' ')
        .map(|tok| {
            let clean =
                tok.trim_matches(|c: char| matches!(c, ',' | ';' | '(' | ')' | '[' | ']' | '"'));
            let is_mac = clean.len() == 17
                && clean.split(':').count() == 6
                && clean
                    .split(':')
                    .all(|p| p.len() == 2 && p.chars().all(|c| c.is_ascii_hexdigit()));
            if is_mac {
                return tok.replace(clean, "<mac>");
            }
            let is_ip4 = clean.parse::<std::net::Ipv4Addr>().is_ok()
                || clean
                    .split_once('/')
                    .is_some_and(|(ip, _)| ip.parse::<std::net::Ipv4Addr>().is_ok());
            if is_ip4 {
                return tok.replace(clean, "<ip>");
            }
            let is_ip6 = clean.contains(':') && clean.parse::<std::net::Ipv6Addr>().is_ok();
            if is_ip6 {
                return tok.replace(clean, "<ip6>");
            }
            tok.to_string()
        })
        .collect();
    tokens.join(" ")
}

/// Copy-ready diagnostic report without personal data.
/// What NetworkManager says of the way out, in words
fn reach(network: &V) -> &'static str {
    match network["connectivity"].as_str() {
        Some("full") => t("Internet access"),
        Some("portal") => t("It asks to sign in on a web page"),
        Some("limited") => t("Connected, without internet"),
        _ => t("Disconnected"),
    }
}

pub fn diagnostic_show(session: Option<&Connection>, system: Option<&Connection>) -> Result<V> {
    let eq = read()?;
    let network_st = network::read(system).unwrap_or_else(|_| json!({"present": false}));
    let bt_st = bluetooth::read(system).unwrap_or_else(|_| json!({"present": false}));
    let snd_st = sound::read().unwrap_or_else(|_| json!({"present": false}));
    let sis_st =
        system::read(system).unwrap_or_else(|_| json!({"nixos": false, "generations": []}));
    let drives = disks_health(system);

    let kwin_ok = session.is_some_and(|b| {
        Proxy::new(b, "org.kde.KWin", "/KWin", "org.kde.KWin")
            .and_then(|p| p.call::<_, _, String>("supportInformation", &()))
            .is_ok()
            || Proxy::new(b, "org.kde.KWin", "/KWin", "org.kde.KWin").is_ok()
    });

    let checks = vec![
        json!({"name": t("Graphical session"), "ok": kwin_ok, "status": if kwin_ok { "ok" } else { "absent" }, "detail": if kwin_ok { t("Active") } else { t("Not detected") }}),
        json!({"name": t("Network service"), "ok": network_st["present"] == true, "status": if network_st["present"] == true { "ok" } else { "absent" }, "detail": if network_st["present"] == true { reach(&network_st) } else { t("Unavailable") }}),
        json!({"name": "Bluetooth", "ok": bt_st["present"] == true, "status": if bt_st["present"] == true { "ok" } else { "absent" }, "detail": if bt_st["present"] == true { t("Adapter present") } else { t("No adapter") }}),
        json!({"name": t("Sound"), "ok": snd_st["present"] == true, "status": if snd_st["present"] == true { "ok" } else { "absent" }, "detail": if snd_st["present"] == true { t("Active") } else { t("Unavailable") }}),
        json!({"name": t("Drive health"), "ok": !drives.iter().any(|d| d["health"] == "failing"), "status": if drives.iter().any(|d| d["health"] == "failing") { "error" } else if drives.is_empty() { "absent" } else { "ok" }, "detail": if drives.iter().any(|d| d["health"] == "failing") { t("Needs attention") } else if drives.is_empty() { t("No data") } else { t("Healthy") }}),
    ];

    let mut ssids = Vec::new();
    if let Some(s) = network_st["wifi"]["ssid"].as_str()
        && !s.is_empty()
    {
        ssids.push(s.to_string());
    }
    let user = env::var("USER").unwrap_or_default();
    let host = eq["hostname"].as_str().unwrap_or("");
    let gpus = eq["gpus"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(V::as_str)
                .collect::<Vec<_>>()
                .join(", ")
        })
        .unwrap_or_default();
    let ram_gb = (eq["ramMb"].as_u64().unwrap_or(0) as f64 / 1024.0 * 10.0).round() / 10.0;
    let disks_summary: Vec<String> = eq["disks"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|d| {
            let tot = d["total"].as_u64().unwrap_or(1).max(1);
            let free = d["free"].as_u64().unwrap_or(0);
            let pct = (free * 100) / tot;
            nakar_language::tr!(
                "{drive} ({kind}, {free}% free)",
                drive = d["mount"].as_str().unwrap_or("/"),
                kind = d["fs"].as_str().unwrap_or("?"),
                free = pct
            )
        })
        .collect();

    let disks_str = if disks_summary.is_empty() {
        "-".to_string()
    } else {
        disks_summary.join("; ")
    };
    let there = |yes: bool| if yes { t("Yes") } else { t("No") };
    let lines = [
        (
            t("System"),
            eq["os"].as_str().unwrap_or("NakarOS").to_string(),
        ),
        (
            t("Kernel"),
            eq["kernel"].as_str().unwrap_or("-").to_string(),
        ),
        (t("Model"), eq["model"].as_str().unwrap_or("-").to_string()),
        (
            t("Processor"),
            nakar_language::tr!(
                "{name} ({n} threads)",
                name = eq["cpu"].as_str().unwrap_or("-"),
                n = eq["cores"].as_u64().unwrap_or(1)
            ),
        ),
        (
            t("Memory"),
            nakar_language::decimal(format!("{ram_gb:.1} GiB")),
        ),
        (
            t("Graphics"),
            if gpus.is_empty() { "-".into() } else { gpus },
        ),
        (
            t("Saved versions"),
            sis_st["generations"]
                .as_array()
                .map_or(0, Vec::len)
                .to_string(),
        ),
        (t("Drives"), disks_str),
        (
            t("Connectivity"),
            if network_st["present"] == true {
                reach(&network_st)
            } else {
                t("no service")
            }
            .to_string(),
        ),
        ("Bluetooth", there(bt_st["present"] == true).to_string()),
        (t("Sound"), there(snd_st["present"] == true).to_string()),
    ];
    let raw_report = lines.iter().fold(
        format!("=== {} ===\n", t("NakarOS report (no personal data)")),
        |all, (what, value)| all + what + ": " + value + "\n",
    );
    let report = anonymize_text(&raw_report, &user, host, &ssids);

    Ok(json!({
        "ok": true,
        "machine": eq,
        "drives": drives,
        "checks": checks,
        "report": report,
        "hostnameManaged": config::fixed("hostname"),
    }))
}

/// Quick summary (< 30 ms) for the Home page with real notifications and their fixes.
pub fn summary_startup(session: Option<&Connection>, system: Option<&Connection>) -> Result<V> {
    let eq = read()?;
    let bat = &eq["battery"];
    let network_st = network::read(system).unwrap_or_else(|_| json!({"present": false}));
    let bt_st = bluetooth::read(system).unwrap_or_else(|_| json!({"present": false}));
    let ap_st = appearance::read().unwrap_or_else(|_| json!({}));
    let sis_st =
        system::read(system).unwrap_or_else(|_| json!({"nixos": false, "generations": []}));
    let bright = screens::read_brightness();
    let _ = session;
    let sound = sound::read().unwrap_or_else(|_| json!({}));
    let speaker = sound["outputs"]
        .as_array()
        .and_then(|l| l.iter().find(|o| o["default"] == true));

    let mut alerts = Vec::new();

    // 1. Real low disk space notification (< 15% or < 10 GiB free) ONLY on the system partition (/) or home folder (/home)
    let home_str = config::home_dir().to_string_lossy().into_owned();
    let home_mount = eq["disks"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|d| d["mount"].as_str())
        .filter(|m| *m == "/" || home_str.starts_with(&format!("{m}/")) || home_str == *m)
        .max_by_key(|m| m.len())
        .map(ToString::to_string);
    let low_disk = eq["disks"].as_array().into_iter().flatten().find(|d| {
        let mount = d["mount"].as_str().unwrap_or("");
        let relevant = mount == "/" || home_mount.as_deref() == Some(mount);
        let total = d["total"].as_u64().unwrap_or(0);
        let free = d["free"].as_u64().unwrap_or(0);
        relevant && total > 0 && (free < 10 * 1024 * 1024 * 1024 || (free * 100) / total < 15)
    });
    if let Some(d) = low_disk {
        let free_gb =
            (d["free"].as_u64().unwrap_or(0) as f64 / 1_073_741_824.0 * 10.0).round() / 10.0;
        alerts.push(json!({
            "id": "low_space",
            "level": "warn",
            "title": nakar_language::tr!("Low space on “{name}” ({free} free)", name = d["mount"].as_str().unwrap_or("/"), free = nakar_language::decimal(format!("{free_gb:.1} GiB"))),
            "detail": t("Emptying Trash or clearing caches frees up space immediately."),
            "actionLabel": t("Free up space"),
            "target": "storage:cleanup",
        }));
    }

    // 2. Real degraded (< 75% health) or low battery notification
    if bat["present"] == true {
        if let Some(health) = bat["health"].as_u64()
            && health < 75
        {
            alerts.push(json!({
                "id": "battery_wear",
                "level": "warn",
                "title": nakar_language::tr!("The battery is worn ({health}% of its original capacity)", health = health),
                "detail": t("Enabling power saver or a charge limit helps preserve battery health."),
                "actionLabel": t("View battery"),
                "target": "power:battery",
            }));
        } else if bat["percent"].as_u64().is_some_and(|p| p <= 20)
            && bat["status"].as_str() != Some("Charging")
        {
            alerts.push(json!({
                "id": "battery_low",
                "level": "warn",
                "title": nakar_language::tr!("Low battery ({level}%)", level = bat["percent"].as_u64().unwrap_or(0)),
                "detail": t("Plug in your charger or switch to power saver."),
                "actionLabel": t("Power saving"),
                "target": "power:profile",
            }));
        }
    }

    // 3. Real notification if a new version or updates are available
    if sis_st["updateAvailable"] == true {
        alerts.push(json!({
            "id": "system_update",
            "level": "info",
            "title": t("Updates available"),
            "detail": t("You can review what changes before applying anything."),
            "actionLabel": t("View updates"),
            "target": "system:versions",
        }));
    }

    Ok(json!({
        "ok": true,
        "machine": eq,
        "network": {
            "present": network_st["present"],
            "connected": network_st["wired"]["connected"] == true || network_st["wifi"]["connected"] == true,
            "kind": if network_st["wired"]["connected"] == true { "wired" } else if network_st["wifi"]["connected"] == true { "wifi" } else { "none" },
            "name": if network_st["wired"]["connected"] == true { json!("Cable") } else { network_st["wifi"]["ssid"].clone() },
            "airplane": network_st["airplane"],
        },
        "bluetooth": {
            "present": bt_st["present"],
            "powered": bt_st["powered"],
            "connectedCount": bt_st["devices"].as_array().map_or(0, |a| a.iter().filter(|d| d["connected"] == true).count()),
        },
        "appearance": {
            "mode": ap_st["mode"]["mode"],
            "modeNow": ap_st["mode"]["now"],
            "activeTheme": ap_st["activeTheme"],
        },
        "brightness": bright,
        "power": { "battery": bat },
        "sound": speaker.map_or(V::Null, |s| json!({
            "outputName": s["description"],
            "volume": s["volume"],
            "muted": s["muted"],
        })),
        "nixos": sis_st["nixos"],
        "currentGeneration": sis_st["currentGeneration"],
        "alerts": alerts,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn anonymize_removes_personal_data() {
        let txt = "Usuario lucia en pc-lucia IP 192.168.1.42/24 MAC aa:bb:cc:dd:ee:ff IPv6 fe80::1 red MiCasa5G";
        let clean = anonymize_text(txt, "lucia", "pc-lucia", &["MiCasa5G".into()]);
        assert!(!clean.contains("lucia"));
        assert!(!clean.contains("192.168.1.42"));
        assert!(!clean.contains("aa:bb:cc:dd:ee:ff"));
        assert!(!clean.contains("fe80::1"));
        assert!(!clean.contains("MiCasa5G"));
    }
}
